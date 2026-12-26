//! What comes from Windows: the window, the tray icon, dates, encryption, DNS and starting with it.

mod webview;

use crate::date::Style;
use crate::i18n::Language;
use crate::theme::{self, Theme};
use crate::{APP, Start, owl, with_app};
use std::collections::BTreeSet;
use std::error::Error;
use std::num::NonZeroIsize;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
pub use webview::{Page, make_page};
use windows::Win32::Foundation::*;
use windows::Win32::Globalization::*;
use windows::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::NetworkManagement::Dns::*;
use windows::Win32::Security::Cryptography::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, PCWSTR, Result, w};
use wry::raw_window_handle::{HandleError, HasWindowHandle, Win32WindowHandle, WindowHandle};
use wry::{WebView, WebViewBuilder, WebViewBuilderExtWindows};

const WM_TRAY: u32 = WM_APP;
const WM_CATCH_UP: u32 = WM_APP + 1;
const WM_ALREADY_OPEN: u32 = WM_APP + 2;

/// After this long hidden, the page is put away to save memory.
const PUT_AWAY_TIMER: usize = 1;
const PUT_AWAY_AFTER_MS: u32 = 30_000;

const WINDOW_CLASS: PCWSTR = w!("EskopWindow");

/// Turns off what the page has no use for. While developing, tools can connect to the page.
const BROWSER_OPTIONS: &str = if cfg!(debug_assertions) {
    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --remote-debugging-port=9333"
} else {
    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection"
};

static TASKBAR_CREATED: OnceLock<u32> = OnceLock::new();

/// Shows the window and handles its messages until the person exits.
pub fn run(start: Start) -> std::result::Result<(), Box<dyn Error>> {
    unsafe {
        let _single_instance = CreateMutexW(None, false, w!("Eskop.SingleInstance"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(other) = FindWindowW(WINDOW_CLASS, None) {
                let _ = AllowSetForegroundWindow(ASFW_ANY);
                let _ = PostMessageW(Some(other), WM_ALREADY_OPEN, WPARAM(0), LPARAM(0));
            }
            return Ok(());
        }
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;

        let instance = GetModuleHandleW(None)?;
        // What shows while the page is not ready. Windows has red and blue the other way around.
        let background = theme::current(&start.config).surface.swap_bytes() >> 8;
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance.into(),
            lpszClassName: WINDOW_CLASS,
            hIcon: LoadIconW(Some(instance.into()), PCWSTR(1 as _)).unwrap_or_default(),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hbrBackground: CreateSolidBrush(COLORREF(background)),
            ..Default::default()
        });
        let _ = TASKBAR_CREATED.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        let scale = GetDpiForSystem() as i32;
        let window = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            WINDOW_CLASS,
            w!("Eskop"),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1200 * scale / 96,
            760 * scale / 96,
            None,
            None,
            Some(instance.into()),
            None,
        )?;
        crate::open(start, Window(window), Tray::new(window, WM_TRAY)?)?;

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}

unsafe extern "system" fn window_proc(window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_CATCH_UP => crate::catch_up(),
        WM_TRAY => match lp.0 as u32 {
            WM_RBUTTONUP | WM_CONTEXTMENU => show_tray_menu(window),
            WM_LBUTTONUP | NIN_BALLOONUSERCLICK => crate::show_window(),
            _ => {}
        },
        WM_ALREADY_OPEN => crate::show_window(),
        // Goes on in the tray.
        WM_CLOSE => unsafe {
            let _ = ShowWindow(window, SW_HIDE);
            SetTimer(Some(window), PUT_AWAY_TIMER, PUT_AWAY_AFTER_MS, None);
        },
        WM_TIMER if wp.0 == PUT_AWAY_TIMER => {
            if crate::put_page_away() {
                let _ = unsafe { KillTimer(Some(window), PUT_AWAY_TIMER) };
            }
        }
        // The page has a title bar of its own, so the one of Windows leaves its space to it.
        WM_NCCALCSIZE => unsafe {
            let area = lp.0 as *mut RECT;
            let top = (*area).top;
            DefWindowProcW(window, msg, wp, lp);
            (*area).top = top;
            if IsZoomed(window).as_bool() {
                // The edges of a maximized window are outside the screen.
                let dpi = GetDpiForWindow(window);
                (*area).top += GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi)
                    + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi);
            }
        },
        WM_SIZE => {
            let is_maximized = wp.0 as u32 == SIZE_MAXIMIZED;
            with_app(|app| app.script(&format!("showMaximized({is_maximized})")));
        }
        WM_GETMINMAXINFO => {
            let scale = unsafe { GetDpiForWindow(window) }.max(96) as i32;
            let limits = unsafe { &mut *(lp.0 as *mut MINMAXINFO) };
            limits.ptMinTrackSize = POINT { x: 760 * scale / 96, y: 480 * scale / 96 };
        }
        WM_DPICHANGED => {
            let r = unsafe { *(lp.0 as *const RECT) };
            let flags = SWP_NOZORDER | SWP_NOACTIVATE;
            let (width, height) = (r.right - r.left, r.bottom - r.top);
            let _ = unsafe { SetWindowPos(window, None, r.left, r.top, width, height, flags) };
        }
        WM_SETTINGCHANGE => {
            with_app(|app| app.restyle());
        }
        WM_DESTROY => {
            let app = APP.with(|app| app.take());
            if let Some(app) = app {
                app.tray.remove();
            }
            unsafe { PostQuitMessage(0) };
        }
        _ if Some(&msg) == TASKBAR_CREATED.get() => {
            with_app(|app| app.tray.add());
        }
        _ => return unsafe { DefWindowProcW(window, msg, wp, lp) },
    }
    LRESULT(0)
}

pub fn show_error(text: &str) {
    unsafe { MessageBoxW(None, &HSTRING::from(text), w!("Eskop"), MB_ICONERROR) };
}

#[derive(Clone)]
pub struct Window(HWND);

impl HasWindowHandle for Window {
    fn window_handle(&self) -> std::result::Result<WindowHandle<'_>, HandleError> {
        let id = NonZeroIsize::new(self.0.0 as isize).ok_or(HandleError::Unavailable)?;
        Ok(unsafe { WindowHandle::borrow_raw(Win32WindowHandle::new(id).into()) })
    }
}

impl Window {
    pub fn show(&self) {
        unsafe {
            let _ = KillTimer(Some(self.0), PUT_AWAY_TIMER);
            let command = if IsIconic(self.0).as_bool() { SW_RESTORE } else { SW_SHOW };
            let _ = ShowWindow(self.0, command);
            let _ = SetForegroundWindow(self.0);
        }
    }

    pub fn add_page(&self, page: WebViewBuilder, uses_gpu: bool) -> wry::Result<WebView> {
        let gpu = if uses_gpu { "" } else { " --disable-gpu" };
        page.with_additional_browser_args(format!("{BROWSER_OPTIONS}{gpu}"))
            .with_browser_accelerator_keys(cfg!(debug_assertions))
            .build(self)
    }

    /// What the other threads use to call the window.
    pub fn waker(&self) -> impl Fn() + Send + Sync + use<> {
        let window = self.0.0 as isize;
        move || Window(HWND(window as _)).post(WM_CATCH_UP, 0)
    }

    /// The window handles it later, when the app is free.
    fn post(&self, message: u32, what: u32) {
        let _ = unsafe { PostMessageW(Some(self.0), message, WPARAM(what as usize), LPARAM(0)) };
    }

    pub fn minimize(&self) {
        self.post(WM_SYSCOMMAND, SC_MINIMIZE);
    }

    pub fn maximize(&self) {
        self.post(WM_SYSCOMMAND, SC_MAXIMIZE);
    }

    pub fn restore(&self) {
        self.post(WM_SYSCOMMAND, SC_RESTORE);
    }

    /// The bar of the page moves the window by itself, with `app-region`.
    pub fn drag(&self) {}

    pub fn close(&self) {
        self.post(WM_CLOSE, 0);
    }

    /// Goes on with the click that the page received, as if it was on the edge of the window.
    pub fn resize_from_top(&self) {
        let mut at = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut at);
            let _ = ReleaseCapture();
            let place = LPARAM(((at.y << 16) | (at.x & 0xffff)) as isize);
            let _ = PostMessageW(Some(self.0), WM_NCLBUTTONDOWN, WPARAM(HTTOP as usize), place);
        }
    }

    pub fn is_maximized(&self) -> bool {
        unsafe { IsZoomed(self.0) }.as_bool()
    }

    pub fn is_in_front(&self) -> bool {
        unsafe { GetForegroundWindow() == self.0 }
    }

    /// For the edges, which Windows draws.
    pub fn follow_theme(&self, theme: &Theme) {
        let dark = BOOL::from(theme.is_dark);
        let size = size_of::<BOOL>() as u32;
        let data = &dark as *const BOOL as *const _;
        unsafe {
            let _ = DwmSetWindowAttribute(self.0, DWMWA_USE_IMMERSIVE_DARK_MODE, data, size);
        }
    }

    pub fn quit(&self) {
        let _ = unsafe { DestroyWindow(self.0) };
    }

    pub fn confirm(&self, question: &str) -> bool {
        let style = MB_OKCANCEL | MB_ICONWARNING | MB_DEFBUTTON2;
        let question = HSTRING::from(question);
        unsafe { MessageBoxW(Some(self.0), &question, w!("Eskop"), style) == IDOK }
    }

    pub fn pick_files(&self) -> Vec<PathBuf> {
        let pick = || unsafe {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            dialog.SetOptions(dialog.GetOptions()? | FOS_ALLOWMULTISELECT | FOS_FORCEFILESYSTEM)?;
            dialog.Show(Some(self.0))?;
            let items = dialog.GetResults()?;
            (0..items.GetCount()?).map(|at| path_of(&items.GetItemAt(at)?)).collect::<Result<_>>()
        };
        pick().unwrap_or_default()
    }

    pub fn pick_image(&self) -> Option<PathBuf> {
        let pick = || unsafe {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            let kinds = w!("*.jpg;*.jpeg;*.png;*.webp;*.gif;*.bmp");
            dialog.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: kinds, pszSpec: kinds }])?;
            dialog.Show(Some(self.0))?;
            path_of(&dialog.GetResult()?)
        };
        pick().ok()
    }

    pub fn pick_place_to_save(&self, name: &str) -> Option<PathBuf> {
        let pick = || unsafe {
            let dialog: IFileSaveDialog =
                CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)?;
            dialog.SetFileName(&HSTRING::from(name))?;
            dialog.Show(Some(self.0))?;
            path_of(&dialog.GetResult()?)
        };
        pick().ok()
    }
}

pub struct Tray {
    data: NOTIFYICONDATAW,
    icons: [HICON; 2], // nothing to read, something to read
    choices: [&'static str; 3],
}

impl Tray {
    pub fn new(window: HWND, message: u32) -> Result<Self> {
        let size = unsafe { GetSystemMetrics(SM_CXSMICON) }.clamp(16, 64);
        let icons = [icon(size, false)?, icon(size, true)?];
        let data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: window,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: message,
            hIcon: icons[0],
            ..Default::default()
        };
        let mut tray = Tray { data, icons, choices: [""; 3] };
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

    /// The menu tells the place of the choice to `on_tray_choice`.
    pub fn show(&mut self, unread: bool, tip: &str, choices: [&'static str; 3]) {
        self.choices = choices;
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

    /// `account` is the address that received it, or empty.
    pub fn balloon(&self, title: &str, text: &str, account: &str) {
        let mut data = self.data;
        data.uFlags = NIF_INFO;
        data.dwInfoFlags = NIIF_INFO;
        data.szInfoTitle = fixed(title);
        data.szInfo = fixed(format!("{text}\n{account}").trim_end());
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

fn icon(size: i32, is_colored: bool) -> Result<HICON> {
    let blue_first = |[r, g, b, a]: [u8; 4]| [b, g, r, a];
    let pixels: Vec<u8> = owl::pixels(size, is_colored).flat_map(blue_first).collect();
    let mask = vec![0u8; ((size + 15) / 16 * 2 * size) as usize];
    unsafe { CreateIcon(None, size, size, 1, 32, mask.as_ptr(), pixels.as_ptr()) }
}

/// Opens the menu of the tray icon at the pointer.
fn show_tray_menu(window: HWND) {
    let Some(choices) = with_app(|app| app.tray.choices) else {
        return;
    };
    let choice = unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };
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
        choice as usize
    };
    if choice > 0 {
        crate::on_tray_choice(choice - 1);
    }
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

/// Windows warns before running a file that came from outside.
pub fn mark_as_downloaded(path: &Path) {
    let mark = format!("{}:Zone.Identifier", path.display());
    let _ = std::fs::write(mark, "[ZoneTransfer]\r\nZoneId=3\r\n");
}

/// The language of Windows, such as "pt-BR".
pub fn language() -> String {
    let mut name = [0u16; 85];
    let id = unsafe { GetUserDefaultUILanguage() } as u32;
    let length = unsafe { LCIDToLocaleName(id, Some(&mut name), 0) };
    String::from_utf16_lossy(&name[..(length as usize).saturating_sub(1)])
}

/// Separates the accents from the letters.
pub fn decompose(text: &str) -> String {
    let wide: Vec<u16> = text.encode_utf16().collect();
    if wide.is_empty() {
        return String::new();
    }
    let mut parts = vec![0u16; wide.len() * 4];
    let length = unsafe { FoldStringW(MAP_COMPOSITE, &wide, Some(&mut parts)) } as usize;
    String::from_utf16_lossy(if length == 0 { &wide } else { &parts[..length] })
}

/// A moment in the time zone of the PC.
pub struct Date(SYSTEMTIME);

impl Date {
    pub fn new(unix: i64) -> Self {
        // Windows counts from 1601, in steps of 100 nanoseconds.
        let ticks = ((unix + 11_644_473_600) * 10_000_000) as u64;
        let file_time =
            FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 };
        let (mut utc, mut local) = Default::default();
        unsafe {
            let _ = FileTimeToSystemTime(&file_time, &mut utc);
            let _ = SystemTimeToTzSpecificLocalTime(None, &utc, &mut local);
        }
        Date(local)
    }

    pub fn year_month_day(&self) -> (u16, u16, u16) {
        (self.0.wYear, self.0.wMonth, self.0.wDay)
    }

    pub fn day(&self, style: Style, l: &Language) -> String {
        let without_year = match l.code {
            "de" => w!("d. MMM"),
            "es" | "fr" => w!("d MMM"),
            "pt-BR" => w!("d 'de' MMM"),
            "zh-CN" | "ja" => w!("M月d日"),
            "ko" => w!("M월 d일"),
            _ => w!("MMM d"),
        };
        let (flags, format) = match style {
            Style::WithoutYear => (ENUM_DATE_FORMATS_FLAGS(0), without_year),
            Style::Short => (DATE_SHORTDATE, PCWSTR::null()),
            Style::Long => (DATE_LONGDATE, PCWSTR::null()),
        };
        let (locale, date) = (HSTRING::from(l.code), Some(&self.0 as *const _));
        let mut text = [0u16; 128];
        let length =
            unsafe { GetDateFormatEx(&locale, flags, date, format, Some(&mut text), None) };
        String::from_utf16_lossy(&text[..(length as usize).saturating_sub(1)])
    }

    /// With 12 or 24 hours, as chosen in Windows.
    pub fn time(&self) -> String {
        let mut text = [0u16; 64];
        let date = Some(&self.0 as *const _);
        let length = unsafe { GetTimeFormatEx(None, TIME_NOSECONDS, date, None, Some(&mut text)) };
        String::from_utf16_lossy(&text[..(length as usize).saturating_sub(1)])
    }
}

/// Everything stays beside the program, so that it can be carried in a folder.
pub fn data_folder(exe: &Path) -> PathBuf {
    exe.parent().unwrap_or(Path::new("")).into()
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

pub fn starts_with_computer() -> bool {
    unsafe {
        RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME, RRF_RT_REG_SZ, None, None, None)
            == ERROR_SUCCESS
    }
}

/// Registers this program where it is now, or removes it from the startup list.
pub fn set_start_with_computer(on: bool, exe: &Path) -> bool {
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
