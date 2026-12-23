// Hide the console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod date_picker;
mod icon_art;
mod icons;
mod mini;
mod notify;
mod panels;
mod phone;
mod reminders;
mod shell;
mod state;
mod store;
mod theme;
mod updates;
mod widgets;
mod window_state;

use cc_core::{seed, Db};
use dioxus::desktop::Config;
use dioxus::prelude::*;
use std::cell::RefCell;

const CSS: &str = include_str!("../assets/style.css");
const CAL_CSS: &str = include_str!("../assets/calendar.css");
const AI_CSS: &str = include_str!("../assets/assistant.css");
const DOCK_CSS: &str = include_str!("../assets/dock.css");

thread_local! {
    static BOOT_DB: RefCell<Option<Db>> = const { RefCell::new(None) };
}

fn main() {
    #[cfg(windows)]
    if let Ok(dir) = cc_core::db::default_data_dir() {
        if !single_instance::claim(&dir) {
            return;
        }
    }
    let mut db = match Db::open_default() {
        Ok(db) => db,
        Err(e) => fatal(&format!("Could not open the database.\n\n{e:#}")),
    };
    let today = cc_core::time::today();
    if let Err(e) = seed::ensure(&mut db, today) {
        eprintln!("sample data not inserted: {e:#}");
    }
    if let Err(e) = cc_core::model::routine::ensure(&mut db) {
        eprintln!("base routine not added: {e:#}");
    }
    if let Err(e) = cc_core::model::tasks::carry_over(&mut db, today) {
        eprintln!("carry-over failed: {e:#}");
    }
    if let Err(e) = cc_core::backup::auto_backup(&db, &cc_core::backup::backup_dir(&db), today) {
        eprintln!("automatic backup failed: {e:#}");
    }
    if let Some(dir) = db.path().parent() {
        notify::setup(dir);
    }
    let config = config(db.path(), theme::current(&db).bg_rgb()).with_window(window_state::builder(&db));
    BOOT_DB.with(|cell| *cell.borrow_mut() = Some(db));
    dioxus::LaunchBuilder::desktop().with_cfg(config).launch(App);
}

/// Window setup shared by the main window and the pop-out. `bg` paints the window in the
/// theme's background so there is no flash as it opens.
pub fn config(db_path: &std::path::Path, (r, g, b): theme::Rgb) -> Config {
    let webview_dir = db_path.parent().map(|p| p.join("webview")).unwrap_or_default();
    Config::new()
        .with_menu(None)
        .with_background_color((r, g, b, 255))
        .with_data_directory(webview_dir)
        .with_disable_context_menu(!cfg!(debug_assertions))
        // The native file-drop handler swallows HTML drag-and-drop (used to reorder lists).
        .with_disable_drag_drop_handler(true)
        .with_custom_head(format!("<style>{CSS}
{CAL_CSS}
{AI_CSS}
{DOCK_CSS}</style>"))
}

#[component]
fn App() -> Element {
    use_context_provider(|| {
        let db = BOOT_DB.with(|cell| cell.borrow_mut().take()).expect("database opened in main");
        store::Store::new(db)
    });
    rsx! { shell::Shell {} }
}

fn fatal(msg: &str) -> ! {
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("Rundown")
        .set_description(msg)
        .show();
    std::process::exit(1);
}

/// One copy per data folder: a second launch brings the running window to the front and
/// exits, so two copies never edit the same data with different views of it.
#[cfg(windows)]
mod single_instance {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS};

    static HELD: AtomicUsize = AtomicUsize::new(0);

    /// Let go of the data folder (before relaunching on another one).
    pub fn release() {
        let h = HELD.swap(0, Ordering::SeqCst);
        if h != 0 {
            unsafe { CloseHandle(h as _) };
        }
    }
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE};

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Claim the data folder. Returns false if another copy already holds it (and focuses
    /// that copy's window).
    pub fn claim(data_dir: &std::path::Path) -> bool {
        // FNV-1a of the folder path keeps the mutex name short and valid.
        let key = data_dir.to_string_lossy().to_lowercase();
        let hash = key.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
        let name = wide(&format!(r"Local\CommandCenter-{hash:016x}"));
        // Held until exit (or release()); Windows frees it when the process ends.
        let handle = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
        if !handle.is_null() && unsafe { GetLastError() } != ERROR_ALREADY_EXISTS {
            HELD.store(handle as usize, Ordering::SeqCst);
            return true;
        }
        if handle.is_null() {
            return true;
        }
        let title = wide(if cfg!(debug_assertions) { "Rundown (dev)" } else { "Rundown" });
        let mut hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
        if hwnd.is_null() && !cfg!(debug_assertions) {
            // A copy from before the rename (0.9.0 and earlier) holds the same data folder.
            let old = wide("Command Center");
            hwnd = unsafe { FindWindowW(std::ptr::null(), old.as_ptr()) };
        }
        if !hwnd.is_null() {
            unsafe {
                if IsIconic(hwnd) != 0 {
                    ShowWindow(hwnd, SW_RESTORE);
                }
                SetForegroundWindow(hwnd);
            }
        }
        false
    }
}

/// Start a fresh copy of the app and exit this one (after switching the data folder).
pub fn restart() -> ! {
    #[cfg(windows)]
    single_instance::release();
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).spawn();
    }
    std::process::exit(0);
}
