//! What comes from Windows: the tray icon, file windows, encryption, DNS and starting with it.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::{ERROR_SUCCESS, HLOCAL, HWND, LPARAM, LocalFree, POINT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::NetworkManagement::Dns::*;
use windows::Win32::Security::Cryptography::*;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, PCWSTR, Result, w};

pub struct Tray {
    data: NOTIFYICONDATAW,
    icons: [HICON; 2], // nothing to read, something to read
}

impl Tray {
    pub fn new(window: HWND, message: u32) -> Result<Self> {
        let size = unsafe { GetSystemMetrics(SM_CXSMICON) }.clamp(16, 64);
        let icons = [owl(size, false)?, owl(size, true)?];
        let data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: window,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: message,
            hIcon: icons[0],
            ..Default::default()
        };
        let mut tray = Tray { data, icons };
        tray.data.szTip = fixed("Eskop");
        tray.add();
        Ok(tray)
    }

    /// Also called again when the taskbar restarts, which forgets every icon.
    pub fn add(&self) {
        unsafe {
            let _ = Shell_NotifyIconW(NIM_ADD, &self.data);
        }
    }

    pub fn show(&mut self, unread: bool, tip: &str) {
        // Copies, because the fields are not aligned on 32-bit Windows.
        let shown = ({ self.data.hIcon }, { self.data.szTip });
        let new = (self.icons[unread as usize], fixed(tip));
        if new != shown {
            (self.data.hIcon, self.data.szTip) = new;
            unsafe {
                let _ = Shell_NotifyIconW(NIM_MODIFY, &self.data);
            }
        }
    }

    pub fn balloon(&self, title: &str, text: &str) {
        let mut data = self.data;
        data.uFlags = NIF_INFO;
        data.dwInfoFlags = NIIF_INFO;
        data.szInfoTitle = fixed(title);
        data.szInfo = fixed(text);
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
        }
    }

    pub fn remove(&self) {
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &self.data);
        }
    }
}

/// Text for a fixed field, cut to fit without splitting a character.
fn fixed<const N: usize>(text: &str) -> [u16; N] {
    let mut field = [0; N];
    let mut at = 0;
    for c in text.chars() {
        if at + c.len_utf16() >= N {
            break;
        }
        at += c.encode_utf16(&mut field[at..]).len();
    }
    field
}

/// The owl of `eskop.ico`, smoothed at the edges. It is gray when there is nothing to read.
fn owl(size: i32, is_colored: bool) -> Result<HICON> {
    const SUB: i32 = 4;
    let mut pixels = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let (mut sum, mut hits) = ([0; 3], 0);
            for s in 0..SUB * SUB {
                let at =
                    |p: i32, sub: i32| (p as f32 + (sub as f32 + 0.5) / SUB as f32) / size as f32;
                let Some([r, g, b]) = owl_color(at(x, s % SUB), at(y, s / SUB)) else {
                    continue;
                };
                let gray = (r * 3 + g * 6 + b) / 10;
                let color = if is_colored { [b, g, r] } else { [gray; 3] };
                sum = std::array::from_fn(|i| sum[i] + color[i]);
                hits += 1;
            }
            pixels.extend(sum.map(|part| (part / hits.max(1)) as u8));
            pixels.push((hits * 255 / (SUB * SUB)) as u8);
        }
    }
    let mask = vec![0u8; ((size + 15) / 16 * 2 * size) as usize];
    unsafe { CreateIcon(None, size, size, 1, 32, mask.as_ptr(), pixels.as_ptr()) }
}

/// Red, green and blue at a point from 0 to 1, or nothing outside of the owl.
fn owl_color(x: f32, y: f32) -> Option<[i32; 3]> {
    let side = (x - 0.5).abs(); // both sides are the same
    let is_in =
        |cx: f32, cy: f32, w: f32, h: f32| ((side - cx) / w).powi(2) + ((y - cy) / h).powi(2) < 1.0;
    let top = 0.21 - 0.67 * side * side;
    if side > 0.43 || y < top || y > 0.58 && !is_in(0.0, 0.58, 0.43, 0.38) {
        None
    } else if y > 0.53 && y < 0.72 && side < (0.72 - y) * 0.55 {
        Some([0xff, 0xc2, 0x47]) // beak
    } else if y < 0.62 - side * 1.25 {
        Some([0xc2, 0x32, 0x5c]) // forehead, which is the flap of an envelope
    } else if is_in(0.17, 0.59, 0.09, 0.09) {
        Some([0x3a, 0x16, 0x40])
    } else if is_in(0.2, 0.56, 0.18, 0.18) {
        Some([0xff, 0xf4, 0xe6])
    } else {
        Some([0xff, 0x7a, 0x59])
    }
}

/// Opens a menu at the pointer and returns the place of the choice.
pub fn menu(window: HWND, choices: &[&str]) -> Option<usize> {
    unsafe {
        let menu = CreatePopupMenu().ok()?;
        for (at, text) in choices.iter().enumerate() {
            let _ = AppendMenuW(menu, MF_STRING, at + 1, &HSTRING::from(*text));
        }
        let mut at = POINT::default();
        let _ = GetCursorPos(&mut at);
        // Without this, the menu would stay open after a click somewhere else.
        let _ = SetForegroundWindow(window);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
        let choice = TrackPopupMenu(menu, flags, at.x, at.y, None, window, None).0;
        let _ = DestroyMenu(menu);
        (choice as usize).checked_sub(1)
    }
}

pub fn confirm(window: HWND, question: &str) -> bool {
    let style = MB_OKCANCEL | MB_ICONWARNING | MB_DEFBUTTON2;
    unsafe { MessageBoxW(Some(window), &HSTRING::from(question), w!("Eskop"), style) == IDOK }
}

pub fn pick_files(window: HWND) -> Vec<PathBuf> {
    let pick = || unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        dialog.SetOptions(dialog.GetOptions()? | FOS_ALLOWMULTISELECT | FOS_FORCEFILESYSTEM)?;
        dialog.Show(Some(window))?;
        let items = dialog.GetResults()?;
        (0..items.GetCount()?).map(|at| path_of(&items.GetItemAt(at)?)).collect::<Result<_>>()
    };
    pick().unwrap_or_default()
}

pub fn pick_image(window: HWND) -> Option<PathBuf> {
    let pick = || unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        let kinds = w!("*.jpg;*.jpeg;*.png;*.webp;*.gif;*.bmp");
        dialog.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: kinds, pszSpec: kinds }])?;
        dialog.Show(Some(window))?;
        path_of(&dialog.GetResult()?)
    };
    pick().ok()
}

pub fn pick_place_to_save(window: HWND, name: &str) -> Option<PathBuf> {
    let pick = || unsafe {
        let dialog: IFileSaveDialog =
            CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)?;
        dialog.SetFileName(&HSTRING::from(name))?;
        dialog.Show(Some(window))?;
        path_of(&dialog.GetResult()?)
    };
    pick().ok()
}

fn path_of(item: &IShellItem) -> Result<PathBuf> {
    unsafe {
        let name = item.GetDisplayName(SIGDN_FILESYSPATH)?;
        let path = name.to_string();
        CoTaskMemFree(Some(name.0 as *const _));
        Ok(path?.into())
    }
}

/// The names of the fonts of this PC.
pub fn fonts() -> Vec<String> {
    unsafe extern "system" fn add(
        font: *const LOGFONTW,
        _: *const TEXTMETRICW,
        _: u32,
        fonts: LPARAM,
    ) -> i32 {
        let (font, fonts) = unsafe { (&*font, &mut *(fonts.0 as *mut BTreeSet<String>)) };
        let name = String::from_utf16_lossy(&font.lfFaceName);
        let name = name.split('\0').next().unwrap_or_default();
        // Those with "@" are the same ones, for vertical text.
        if !name.starts_with('@') {
            fonts.insert(name.into());
        }
        1
    }
    let mut fonts = BTreeSet::new();
    let all = LOGFONTW { lfCharSet: DEFAULT_CHARSET, ..Default::default() };
    unsafe {
        let screen = GetDC(None);
        EnumFontFamiliesExW(screen, &all, Some(add), LPARAM(&mut fonts as *mut _ as isize), 0);
        ReleaseDC(None, screen);
    }
    fonts.into_iter().collect()
}

/// Opens a page in the browser.
pub fn open(address: &str) {
    unsafe {
        ShellExecuteW(None, w!("open"), &HSTRING::from(address), None, None, SW_SHOWNORMAL);
    }
}

/// The type that Windows gives to files with this extension.
pub fn content_type(extension: &str) -> String {
    let key = HSTRING::from(format!(".{extension}"));
    registry_text(HKEY_CLASSES_ROOT, &key, w!("Content Type"))
        .unwrap_or_else(|| "application/octet-stream".into())
}

fn registry_text(root: HKEY, key: &HSTRING, name: PCWSTR) -> Option<String> {
    let mut text = [0u16; 256];
    let mut size = size_of_val(&text) as u32;
    let data = Some(text.as_mut_ptr() as *mut _);
    let result =
        unsafe { RegGetValueW(root, key, name, RRF_RT_REG_SZ, None, data, Some(&mut size)) };
    let length = (size as usize / 2).saturating_sub(1);
    (result == ERROR_SUCCESS).then(|| String::from_utf16_lossy(&text[..length]))
}

/// Follows the dark mode of Windows in the title bar, as the page does by itself.
pub fn is_dark() -> bool {
    let (mut light, mut size) = (1u32, 4u32);
    let key = w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let data = Some(&mut light as *mut u32 as *mut _);
    unsafe {
        let _ = RegGetValueW(
            HKEY_CURRENT_USER,
            key,
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            data,
            Some(&mut size),
        );
    }
    light == 0
}

/// Goes on with the click that the page received, as if it was on the edge of the window.
pub fn resize_from_top(window: HWND) {
    let mut at = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut at);
        let _ = ReleaseCapture();
        let place = LPARAM(((at.y << 16) | (at.x & 0xffff)) as isize);
        let _ = PostMessageW(Some(window), WM_NCLBUTTONDOWN, WPARAM(HTTOP as usize), place);
    }
}

pub fn use_dark_title(window: HWND, dark: bool) {
    let dark = BOOL::from(dark);
    let size = size_of::<BOOL>() as u32;
    unsafe {
        let _ = DwmSetWindowAttribute(
            window,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const BOOL as *const _,
            size,
        );
    }
}

/// Only this person, on this PC, can decrypt it.
pub fn encrypt(text: &str) -> Result<Vec<u8>> {
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptProtectData(&blob(text.as_bytes()), None, None, None, None, 0, &mut out)?;
        Ok(take(out))
    }
}

pub fn decrypt(secret: &[u8]) -> Result<String> {
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(&blob(secret), None, None, None, None, 0, &mut out)?;
        Ok(String::from_utf8_lossy(&take(out)).into_owned())
    }
}

fn blob(bytes: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB { cbData: bytes.len() as u32, pbData: bytes.as_ptr() as *mut _ }
}

unsafe fn take(blob: CRYPT_INTEGER_BLOB) -> Vec<u8> {
    unsafe {
        let bytes = std::slice::from_raw_parts(blob.pbData, blob.cbData as usize).to_vec();
        LocalFree(Some(HLOCAL(blob.pbData as *mut _)));
        bytes
    }
}

pub fn random<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    let result = unsafe { BCryptGenRandom(None, &mut bytes, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    assert!(result.is_ok(), "Windows gave no random numbers");
    bytes
}

pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    let mut hash = [0; 32];
    let result = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, bytes, &mut hash) };
    assert!(result.is_ok(), "Windows could not calculate SHA-256");
    hash
}

/// The server that receives the mail of a domain.
pub fn mail_server(domain: &str) -> Option<String> {
    let mut first = std::ptr::null_mut();
    unsafe {
        let name = HSTRING::from(domain);
        let _ = DnsQuery_W(&name, DNS_TYPE_MX, DNS_QUERY_STANDARD, None, &mut first, None);
        let mut best: Option<(u16, String)> = None;
        let mut record = first as *const DNS_RECORDW;
        while let Some(r) = record.as_ref() {
            if r.wType == DNS_TYPE_MX.0 {
                let server = r.Data.MX;
                let is_better = best.as_ref().is_none_or(|(p, _)| server.wPreference < *p);
                if is_better && let Ok(name) = server.pNameExchange.to_string() {
                    best = Some((server.wPreference, name));
                }
            }
            record = r.pNext;
        }
        DnsFree(Some(first as *const _), DnsFreeRecordList);
        best.map(|(_, name)| name)
    }
}

const RUN_KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const RUN_NAME: PCWSTR = w!("Eskop");

pub fn starts_with_windows() -> bool {
    unsafe {
        RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME, RRF_RT_REG_SZ, None, None, None)
            == ERROR_SUCCESS
    }
}

/// Registers this program where it is now, or removes it from the startup list.
pub fn set_start_with_windows(on: bool, exe: &Path) -> bool {
    unsafe {
        if !on {
            return RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME) == ERROR_SUCCESS;
        }
        let value = format!("\"{}\" --hidden\0", exe.display());
        let value: Vec<u16> = value.encode_utf16().collect();
        let bytes = (value.len() * 2) as u32;
        let data = Some(value.as_ptr() as *const _);
        RegSetKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME, REG_SZ.0, data, bytes)
            == ERROR_SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_come_back() {
        let secret = encrypt("pässword").unwrap();
        assert!(!secret.windows(4).any(|w| w == b"word"));
        assert_eq!(decrypt(&secret).unwrap(), "pässword");
        assert!(decrypt(b"junk").is_err());
    }

    #[test]
    fn hashes_are_right() {
        assert_eq!(sha256(b"abc")[..4], [0xba, 0x78, 0x16, 0xbf]);
        assert_ne!(random::<16>(), random::<16>());
    }

    #[test]
    fn text_is_cut_between_characters() {
        assert_eq!(fixed::<4>("ab😀"), [b'a' as u16, b'b' as u16, 0, 0]);
    }
}
