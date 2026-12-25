//! Finds out whether there is a newer version of the app.

use serde::Deserialize;
use std::time::Duration;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DOWNLOAD_PAGE: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/latest");
const LATEST: &str = "https://api.github.com/repos/adrielfig/Eskop/releases/latest";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

/// The newest version, or None if it is this one.
pub fn newer() -> Result<Option<String>, String> {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .tls_config(crate::oauth::tls())
        .build();
    let mut response =
        ureq::Agent::new_with_config(config).get(LATEST).call().map_err(|e| e.to_string())?;
    let release: Release = response.body_mut().read_json().map_err(|e| e.to_string())?;
    let latest = release.tag_name.trim_start_matches('v');
    Ok((numbers(latest) > numbers(VERSION)).then(|| latest.to_string()))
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
}
