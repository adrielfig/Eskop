//! Finds out whether there is a newer version of the app, and installs it where that is possible.

use crate::shared::{Event, Shared};
use crate::shell;
use std::path::Path;
use std::time::Duration;
use ureq::http::Response;
use ureq::{Body, ResponseExt};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const RELEASES: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/releases");
pub const DOWNLOAD_PAGE: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/latest");

/// Elsewhere, the programs belong to the system, and only the person can install them.
pub const CAN_INSTALL: bool = cfg!(windows);

const PROGRAM: &str = if cfg!(target_arch = "x86_64") {
    "Eskop-x64.exe"
} else if cfg!(target_arch = "aarch64") {
    "Eskop-arm64.exe"
} else {
    "Eskop-x86.exe"
};

/// The number of the newest version, or None if it is this one.
pub fn newer() -> Result<Option<String>, String> {
    Ok(Some(latest()?).filter(|latest| numbers(latest) > numbers(VERSION)))
}

/// Looks from time to time, while the person allows it.
pub fn follow(shared: &Shared, exe: &Path) {
    let _ = std::fs::remove_file(exe.with_extension("old"));
    let mut known = VERSION.to_string();
    loop {
        if shared.config().auto_update {
            match latest() {
                Ok(version) if numbers(&version) > numbers(&known) => {
                    let installed = if CAN_INSTALL { install(&version, exe) } else { Ok(false) };
                    let is_installed = installed.unwrap_or_else(|e| {
                        shared.log(&format!("installing the update: {e}"));
                        false
                    });
                    known = version.clone();
                    shared.send(Event::NewVersion { version, is_installed });
                }
                Ok(_) => {}
                Err(e) => shared.log(&format!("looking for updates: {e}")),
            }
        }
        std::thread::sleep(Duration::from_secs(3 * 60 * 60));
    }
}

/// The page leads to the one of the newest version, whose address ends with the number. The API of
/// GitHub also tells it, but refuses who shares an address of the internet with many people.
fn latest() -> Result<String, String> {
    let page = get(DOWNLOAD_PAGE)?;
    let (_, version) = page.get_uri().path().rsplit_once("/v").ok_or("there are no versions")?;
    Ok(version.into())
}

fn get(address: &str) -> Result<Response<Body>, String> {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(120)))
        .tls_config(crate::oauth::tls())
        .build();
    ureq::Agent::new_with_config(config).get(address).call().map_err(|e| e.to_string())
}

/// Puts the new program in the place of this one, which goes on until it is closed.
fn install(version: &str, exe: &Path) -> Result<bool, String> {
    let download = |name: &str| {
        let file = get(&format!("{RELEASES}/download/v{version}/{name}"))?;
        let contents = file.into_body().into_with_config().limit(100_000_000).read_to_vec();
        contents.map_err(|e| e.to_string())
    };
    let hashes = download("SHA256SUMS")?;
    let program = download(PROGRAM)?;
    let hash: String = shell::sha256(&program).iter().map(|b| format!("{b:02x}")).collect();
    if !has_hash(&String::from_utf8_lossy(&hashes), PROGRAM, &hash) {
        return Err("the download is damaged".into());
    }
    replace(exe, &program).map_err(|e| e.to_string())?;
    Ok(true)
}

/// Each line has the hash and the name of a file, as `sha256sum` writes them.
fn has_hash(hashes: &str, name: &str, hash: &str) -> bool {
    let mut files = hashes.lines().filter_map(|line| line.split_once(' '));
    files.any(|(its_hash, file)| its_hash == hash && file.trim_start_matches([' ', '*']) == name)
}

/// Windows does not let a program that is open be written, but lets it have another name.
fn replace(exe: &Path, contents: &[u8]) -> std::io::Result<()> {
    let (new, old) = (exe.with_extension("new"), exe.with_extension("old"));
    std::fs::write(&new, contents)?;
    std::fs::rename(exe, &old)?;
    std::fs::rename(&new, exe).inspect_err(|_| {
        let _ = std::fs::rename(&old, exe);
    })
}

fn numbers(version: &str) -> Vec<u32> {
    version.split('.').map(|n| n.parse().unwrap_or(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared_as_numbers() {
        assert!(numbers("0.10.0") > numbers("0.9.2"));
        assert!(numbers("1.0.0") > numbers("0.10.0"));
        assert!(numbers("0.1.0") == numbers("0.1.0"));
    }

    #[test]
    fn only_the_right_hash_is_accepted() {
        let hashes = "aa11 *Eskop-x64.exe\nbb22  Eskop-x86.exe\n";
        assert!(has_hash(hashes, "Eskop-x64.exe", "aa11"));
        assert!(has_hash(hashes, "Eskop-x86.exe", "bb22"));
        assert!(!has_hash(hashes, "Eskop-x64.exe", "bb22"));
        assert!(!has_hash("", "Eskop-x64.exe", ""));
    }

    #[test]
    fn the_new_program_takes_the_place_of_the_old() {
        let folder = std::env::temp_dir().join(format!("eskop-update-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let exe = folder.join("eskop.exe");
        std::fs::write(&exe, "old").unwrap();
        replace(&exe, b"new").unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), b"new");
        assert_eq!(std::fs::read(exe.with_extension("old")).unwrap(), b"old");
        assert!(!exe.with_extension("new").exists());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
