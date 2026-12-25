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

/// Isi pengingat kalau jam ini waktunya dan belum pernah muncul. `last` = (tanggal, jam) terakhir.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn due_now(last: &mut Option<(chrono::NaiveDate, u32)>, now: chrono::NaiveDateTime, d: &Data) -> Option<String> {
    use chrono::Timelike;
    let key = (now.date(), now.hour());
    if *last == Some(key) || now.minute() > 4 || !d.remind.contains(&now.hour()) { return None; }
    *last = Some(key);
    d.summary(now.date())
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
    pub fn only_one() -> bool {
        unsafe {
            let m = CreateMutexW(None, false, w!("Kerjain-satu-jendela"));
            if GetLastError() == ERROR_ALREADY_EXISTS {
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
        SetTimer(h, 1, 20_000, None);
        let mut last = None;
        let mut day = chrono::Local::now().date_naive();
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            if m.message == WM_TIMER {
                let now = chrono::Local::now().date_naive();
                if now != day { day = now; if let Some(c) = CTX.get() { c.request_repaint(); } }
                let t = SHARED.get().and_then(|s| s.lock().ok().and_then(|d| due_now(&mut last, chrono::Local::now().naive_local(), &d)));
                if let Some(t) = t { balloon(h, inst, &t); }
            }
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        Ok(())
    }
    unsafe fn balloon(h: HWND, inst: HINSTANCE, text: &str) {
        let mut n = tray(h);
        n.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        n.uCallbackMessage = TRAY;
        n.hIcon = LoadIconW(inst, PCWSTR(1 as *const u16)).or_else(|_| LoadIconW(None, IDI_APPLICATION)).unwrap_or_default();
        fill(&mut n.szTip, "Kerjain");
        let _ = Shell_NotifyIconW(NIM_ADD, &n);
        n.uFlags |= NIF_INFO;
        fill(&mut n.szInfoTitle, "Hari ini masih ada");
        fill(&mut n.szInfo, text);
        let _ = Shell_NotifyIconW(NIM_MODIFY, &n);
    }
    unsafe extern "system" fn handle(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        const CLICK: u32 = WM_LBUTTONUP;
        match m {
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
    pub fn open_dir(p: &std::path::Path) { let _ = std::process::Command::new("explorer").arg(p).spawn(); }
}
#[cfg(not(windows))]
mod imp {
    use super::*;
    pub fn only_one() -> bool { true }
    pub fn start(cc: &eframe::CreationContext) { let _ = CTX.set(cc.egui_ctx.clone()); let _ = OWNER.load(Ordering::Relaxed); }
    pub fn open_dir(p: &std::path::Path) { let _ = std::process::Command::new("xdg-open").arg(p).spawn(); }
}
pub use imp::*;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pengingat_sekali_per_jam() {
        let d = Data { remind: vec![6, 12, 20], routines: vec![Default::default()], ..Default::default() };
        let day = chrono::NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
        let mut last = None;
        let mut at = |h, m| due_now(&mut last, day.and_hms_opt(h, m, 0).unwrap(), &d);
        assert!(at(5, 59).is_none());
        assert_eq!(at(6, 0).as_deref(), Some("1 rutinitas"));
        assert!(at(6, 1).is_none());
        assert!(at(12, 30).is_none());
        assert!(at(20, 0).is_some());
    }
}
