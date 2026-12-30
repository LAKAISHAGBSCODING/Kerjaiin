//! Bagian khusus Windows: pintasan catat cepat, pengingat, sudut membulat, dan satu jendela saja.

use crate::data::Data;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

pub static CAPTURE: AtomicBool = AtomicBool::new(false);
pub static HOTKEY_OK: AtomicBool = AtomicBool::new(false);
static OWNER: AtomicIsize = AtomicIsize::new(0);
static CTX: OnceLock<eframe::egui::Context> = OnceLock::new();
/// Salinan data untuk pengingat, yang berjalan di belakang.
pub static SHARED: OnceLock<Arc<Mutex<Data>>> = OnceLock::new();
pub const HOTKEY: &str = "Ctrl + Alt + C";
pub const HOTKEY_SAMAR: &str = "Ctrl + Alt + H";

/// Isi pengingat kalau jam ini waktunya dan belum pernah muncul. `last` = (tanggal, jam) terakhir.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn due_now(last: &mut Option<(chrono::NaiveDate, u32)>, now: chrono::NaiveDateTime, d: &Data) -> Option<String> {
    use chrono::Timelike;
    let key = (now.date(), now.hour());
    if *last == Some(key) || now.minute() > 4 || !d.remind.contains(&now.hour()) { return None; }
    *last = Some(key);
    d.summary(now.date())
}

/// Judul posting yang jamnya sudah tiba; tiap posting cuma sekali.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn posts_now(told: &mut std::collections::HashSet<(u64, chrono::NaiveDateTime)>, now: chrono::NaiveDateTime, d: &Data) -> Vec<String> {
    d.posts.iter().filter(|p| !p.finished()).filter_map(|p| { let a = p.at?; (a <= now && told.insert((p.id, a))).then(|| p.name()) }).collect()
}

/// Folder lokal: isinya besar dan tidak perlu ikut roaming atau cadangan.
pub fn local_dir() -> std::path::PathBuf {
    if std::env::var_os("KERJAIN_DATA").is_some() { return crate::data::dir(); }
    std::env::var_os("LOCALAPPDATA").map_or_else(crate::data::dir, |p| std::path::PathBuf::from(p).join("Kerjain"))
}
pub fn web_dir() -> std::path::PathBuf { local_dir().join("webview") }
#[cfg_attr(not(windows), allow(dead_code))]
pub fn owner() -> isize { OWNER.load(Ordering::Relaxed) }
#[cfg_attr(not(windows), allow(dead_code))]
pub fn repaint() { if let Some(c) = CTX.get() { c.request_repaint(); } }

fn browser_dir() -> std::path::PathBuf { local_dir().join("browser") }
fn browser() -> Option<std::path::PathBuf> {
    if let Some(p) = std::env::var_os("KERJAIN_BROWSER") { return Some(p.into()); }
    let roots = ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"].iter().filter_map(|k| std::env::var_os(k)).map(std::path::PathBuf::from).collect::<Vec<_>>();
    ["Microsoft\\Edge\\Application\\msedge.exe", "Google\\Chrome\\Application\\chrome.exe"].iter().flat_map(|e| roots.iter().map(move |r| r.join(e))).find(|p| p.exists())
}
/// Cadangan: buka alamat di jendela Edge atau Chrome terpisah, dengan ruang login sendiri.
pub fn open_site(profile: &str, url: &str) -> Result<(), String> {
    let b = browser().ok_or("Microsoft Edge atau Google Chrome tidak ditemukan di laptop ini.")?;
    std::process::Command::new(b)
        .arg(format!("--user-data-dir={}", browser_dir().display())).arg(format!("--profile-directory={profile}"))
        .args(["--no-first-run", "--no-default-browser-check"]).arg(format!("--app={url}"))
        .spawn().map(|_| ()).map_err(|e| format!("Browser tidak bisa dibuka: {e}"))
}
/// Hapus login yang akunnya sudah tidak ada. Hanya folder buatan Kerjain (akun-...) yang disentuh.
pub fn clean_profiles(keep: &[String]) {
    for e in [browser_dir(), web_dir().join("EBWebView")].iter().flat_map(|d| std::fs::read_dir(d).into_iter().flatten().flatten()) {
        let n = e.file_name().to_string_lossy().into_owned();
        if n.starts_with("akun-") && !keep.contains(&n) && e.file_type().is_ok_and(|t| t.is_dir()) { let _ = std::fs::remove_dir_all(e.path()); }
    }
}

#[cfg(windows)]
mod imp {
    use super::*;
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::*;
    use windows::Win32::Graphics::Dwm::*;
    use windows::Win32::System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW};
    use windows::Win32::UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*};

    const TRAY: u32 = WM_APP + 1;

    /// false = sudah ada Kerjain yang terbuka; yang itu dimunculkan.
    /// Buka berkas .cmd di jendelanya sendiri.
    pub fn run_cmd(p: &std::path::Path) -> Result<(), String> {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("cmd").arg("/C").arg(p).current_dir(p.parent().unwrap_or(p)).creation_flags(0x10).spawn().map(|_| ()).map_err(|e| format!("Jendela pemasangan tidak bisa dibuka: {e}"))
    }
    pub fn only_one(wait: bool) -> bool {
        unsafe {
            let mut m = CreateMutexW(None, false, w!("Kerjain-satu-jendela"));
            let mut taken = GetLastError() == ERROR_ALREADY_EXISTS;
            for _ in 0..if wait { 75 } else { 0 } {
                if !taken { break; }
                if let Ok(h) = m { let _ = CloseHandle(h); }
                std::thread::sleep(std::time::Duration::from_millis(200));
                m = CreateMutexW(None, false, w!("Kerjain-satu-jendela"));
                taken = GetLastError() == ERROR_ALREADY_EXISTS;
            }
            if taken {
                if let Ok(h) = FindWindowW(PCWSTR::null(), w!("Kerjain")) { let _ = ShowWindow(h, SW_RESTORE); let _ = SetForegroundWindow(h); }
                return false;
            }
            std::mem::forget(m);
        }
        true
    }
    fn show() {
        let h = HWND(OWNER.load(Ordering::Relaxed) as *mut _);
        if h.0.is_null() { return; }
        unsafe { if IsIconic(h).as_bool() { let _ = ShowWindow(h, SW_RESTORE); } let _ = SetForegroundWindow(h); }
        if let Some(c) = CTX.get() { c.request_repaint(); }
    }
    pub fn start(cc: &eframe::CreationContext) {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let _ = CTX.set(cc.egui_ctx.clone());
        if let Ok(RawWindowHandle::Win32(w)) = cc.window_handle().map(|h| h.as_raw()) {
            OWNER.store(w.hwnd.get(), Ordering::Relaxed);
            let v = DWMWCP_ROUND;
            unsafe { let _ = DwmSetWindowAttribute(HWND(w.hwnd.get() as *mut _), DWMWA_WINDOW_CORNER_PREFERENCE, &v as *const _ as *const _, std::mem::size_of_val(&v) as u32); }
        }
        std::thread::spawn(|| unsafe { let _ = listen(); });
    }
    fn tray(h: HWND) -> NOTIFYICONDATAW {
        NOTIFYICONDATAW { cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32, hWnd: h, uID: 1, ..Default::default() }
    }
    fn fill(to: &mut [u16], s: &str) { let n = to.len() - 1; for (i, c) in s.encode_utf16().take(n).enumerate() { to[i] = c; } }

    unsafe fn listen() -> windows::core::Result<()> {
        let inst: HINSTANCE = GetModuleHandleW(None)?.into();
        let class = WNDCLASSW { lpfnWndProc: Some(handle), hInstance: inst, lpszClassName: w!("KerjainBelakang"), ..Default::default() };
        RegisterClassW(&class);
        let h = CreateWindowExW(WINDOW_EX_STYLE(0), w!("KerjainBelakang"), w!(""), WINDOW_STYLE(0), 0, 0, 0, 0, None, None, inst, None)?;
        HOTKEY_OK.store(RegisterHotKey(h, 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 'C' as u32).is_ok(), Ordering::Relaxed);
        let _ = RegisterHotKey(h, 2, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 'H' as u32);
        SetTimer(h, 1, 20_000, None);
        SetTimer(h, 2, 5_000, None);
        let mut rang: Option<chrono::NaiveDateTime> = None;
        let mut last = None;
        let mut size = 0;
        let mut told = Default::default();
        let mut day = chrono::Local::now().date_naive();
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            // Timer fokus dijaga dari sini, karena jendela yang diperkecil tidak menggambar.
            if m.message == WM_TIMER && m.wParam.0 == 2 {
                let now = chrono::Local::now().naive_local();
                let mut end = crate::focus::DONE.lock().ok().and_then(|mut d| d.take());
                if let Some(d) = SHARED.get().and_then(|s| s.lock().ok()) { if let Some(r) = d.run.as_ref().filter(|r| r.since.is_some()) {
                    if !r.hp && !crate::focus::pulse(now) { repaint(); } else if r.over(now) { end = r.begun.map(|b| (b, crate::focus::done_text(&d, r))); repaint(); }
                } }
                if let Some((b, t)) = end.filter(|e| rang != Some(e.0)) { rang = Some(b); balloon(h, inst, "Waktu fokus selesai", &if crate::kit::samar_on() { "Istirahat sebentar.".into() } else { t }); }
            } else if m.message == WM_TIMER {
                if crate::titip::look() | crate::update::look(&mut size) || crate::update::READY.load(Ordering::Relaxed) { repaint(); }
                let now = chrono::Local::now().date_naive();
                if now != day { day = now; if let Some(c) = CTX.get() { c.request_repaint(); } }
                let t = SHARED.get().and_then(|s| s.lock().ok().and_then(|d| due_now(&mut last, chrono::Local::now().naive_local(), &d)));
                if let Some(t) = t { balloon(h, inst, "Hari ini masih ada", &t); }
                let p = SHARED.get().and_then(|s| s.lock().ok().map(|d| posts_now(&mut told, chrono::Local::now().naive_local(), &d))).unwrap_or_default();
                if !p.is_empty() { balloon(h, inst, "Waktunya posting", &if crate::kit::samar_on() { "Ada jadwal yang sudah tiba.".into() } else { p.join("\n") }); if let Some(c) = CTX.get() { c.request_repaint(); } }
            }
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        Ok(())
    }
    unsafe fn balloon(h: HWND, inst: HINSTANCE, title: &str, text: &str) {
        let mut n = tray(h);
        n.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        n.uCallbackMessage = TRAY;
        n.hIcon = LoadIconW(inst, PCWSTR(1 as *const u16)).or_else(|_| LoadIconW(None, IDI_APPLICATION)).unwrap_or_default();
        fill(&mut n.szTip, "Kerjain");
        let _ = Shell_NotifyIconW(NIM_ADD, &n);
        n.uFlags |= NIF_INFO;
        fill(&mut n.szInfoTitle, title);
        fill(&mut n.szInfo, text);
        let _ = Shell_NotifyIconW(NIM_MODIFY, &n);
    }
    unsafe extern "system" fn handle(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        const CLICK: u32 = WM_LBUTTONUP;
        match m {
            WM_HOTKEY if w.0 == 2 => { crate::kit::set_samar(!crate::kit::samar_on()); repaint(); LRESULT(0) }
            WM_HOTKEY => { CAPTURE.store(true, Ordering::Relaxed); show(); LRESULT(0) }
            TRAY => {
                let e = l.0 as u32 & 0xffff;
                if e == NIN_BALLOONUSERCLICK || e == CLICK { show(); }
                if e == NIN_BALLOONUSERCLICK || e == NIN_BALLOONTIMEOUT || e == CLICK { let _ = Shell_NotifyIconW(NIM_DELETE, &tray(h)); }
                LRESULT(0)
            }
            _ => DefWindowProcW(h, m, w, l),
        }
    }
    /// Berapa detik laptop tidak disentuh sama sekali.
    pub fn idle() -> u64 {
        let mut i = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        unsafe { if !GetLastInputInfo(&mut i).as_bool() { return 0; } (windows::Win32::System::SystemInformation::GetTickCount().wrapping_sub(i.dwTime) / 1000) as u64 }
    }
    pub fn open_dir(p: &std::path::Path) { let _ = std::process::Command::new("explorer").arg(p).spawn(); }
    /// Buka foldernya dengan berkas ini terpilih.
    pub fn show_file(f: &str) {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("explorer").raw_arg(format!("/select,\"{f}\"")).spawn();
    }
    pub fn pick_files() -> Vec<String> {
        rfd::FileDialog::new().set_title("Pilih video atau foto").add_filter("Video dan foto", &["mp4", "mov", "m4v", "webm", "avi", "mkv", "jpg", "jpeg", "png", "webp", "heic"]).add_filter("Semua", &["*"])
            .pick_files().unwrap_or_default().into_iter().map(|p| p.to_string_lossy().into_owned()).collect()
    }
}
#[cfg(not(windows))]
mod imp {
    use super::*;
    pub fn run_cmd(p: &std::path::Path) -> Result<(), String> { eprintln!("jalankan {}", p.display()); Ok(()) }
    pub fn only_one(_: bool) -> bool { true }
    pub fn idle() -> u64 { 0 }
    pub fn start(cc: &eframe::CreationContext) { let _ = CTX.set(cc.egui_ctx.clone()); let _ = OWNER.load(Ordering::Relaxed); }
    pub fn open_dir(p: &std::path::Path) { let _ = std::process::Command::new("xdg-open").arg(p).spawn(); }
    pub fn show_file(f: &str) { eprintln!("tunjukkan {f}"); }
    pub fn pick_files() -> Vec<String> { vec![] }
}
pub use imp::*;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn posting_diingatkan_sekali() {
        use crate::data::{Post, Target};
        let at = chrono::NaiveDate::from_ymd_opt(2026, 12, 25).unwrap().and_hms_opt(19, 0, 0).unwrap();
        let mut d = Data { posts: vec![Post { id: 1, title: "a".into(), at: Some(at), targets: vec![Target::default()], ..Default::default() }], ..Default::default() };
        let mut told = Default::default();
        let min = chrono::Duration::minutes(1);
        assert!(posts_now(&mut told, at - min, &d).is_empty());
        assert_eq!(posts_now(&mut told, at, &d), ["a"]);
        assert!(posts_now(&mut told, at + min, &d).is_empty());
        d.posts[0].at = Some(at + min * 5); // dijadwalkan ulang: diingatkan lagi
        assert_eq!(posts_now(&mut told, at + min * 5, &d), ["a"]);
    }
    #[test]
    fn pengingat_sekali_per_jam() {
        let d = Data { remind: vec![6, 12, 20], tasks: vec![crate::data::Task { title: "a".into(), due: chrono::NaiveDate::from_ymd_opt(2026, 12, 25), ..Default::default() }], ..Default::default() };
        let day = chrono::NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
        let mut last = None;
        let mut at = |h, m| due_now(&mut last, day.and_hms_opt(h, m, 0).unwrap(), &d);
        assert!(at(5, 59).is_none());
        assert_eq!(at(6, 0).as_deref(), Some("1 tugas"));
        assert!(at(6, 1).is_none());
        assert!(at(12, 30).is_none());
        assert!(at(20, 0).is_some());
    }
}
