//! Halaman IG, TikTok, dan YouTube di dalam jendela Kerjain, memakai WebView2 bawaan Windows.
//! Tiap akun punya profil sendiri. Dipakai hanya dari thread jendela.

#[derive(Clone, PartialEq, Debug)]
pub enum Status { Loading, Ready, Failed(String) }

#[cfg(windows)]
mod imp {
    use super::Status;
    use crate::win;
    use std::cell::RefCell;
    use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
    use windows::core::{Interface, HRESULT, HSTRING, PCWSTR};
    use windows::Win32::Foundation::{HWND, RECT};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;

    /// Sebanyak ini akun yang dibiarkan hidup supaya pindahnya instan; sisanya ditutup agar RAM tidak habis.
    /// Sesi Claude lebih banyak, karena statusnya hanya terbaca selama halamannya hidup.
    const ALIVE: usize = 3;
    const ALIVE_CLAUDE: usize = 8;
    type Create = unsafe extern "system" fn(PCWSTR, PCWSTR, *mut std::ffi::c_void, *mut std::ffi::c_void) -> HRESULT;

    struct View { id: u64, profile: String, url: String, ctl: Option<ICoreWebView2Controller>, fail: Option<String>, rect: [i32; 4], seen: bool }
    #[derive(Default)]
    struct State { env: Option<ICoreWebView2Environment>, starting: bool, views: Vec<View>, mail: Vec<(u64, String)> }
    thread_local! { static ST: RefCell<State> = RefCell::default(); }

    // Panggilan COM bisa menjalankan callback di tengah jalan, jadi ST tidak pernah dipinjam selama memanggilnya.
    fn with<T>(f: impl FnOnce(&mut State) -> T) -> T { ST.with(|s| f(&mut s.borrow_mut())) }
    fn view<T>(id: u64, f: impl FnOnce(&mut View) -> T) -> Option<T> { with(|s| s.views.iter_mut().find(|v| v.id == id).map(f)) }
    fn ctl(id: u64) -> Option<ICoreWebView2Controller> { view(id, |v| v.ctl.clone()).flatten() }
    fn page(id: u64) -> Option<ICoreWebView2> { unsafe { ctl(id)?.CoreWebView2().ok() } }
    fn fail_all(e: &str) { with(|s| { s.starting = false; for v in &mut s.views { if v.ctl.is_none() { v.fail = Some(e.into()); } } }); win::repaint(); }

    /// Pemuat WebView2 dibawa di dalam exe dan ditaruh di folder data, jadi Kerjain tetap satu berkas.
    fn loader() -> std::result::Result<Create, String> {
        const DLL: &[u8] = include_bytes!("../assets/webview2/WebView2Loader.dll");
        let p = win::local_dir().join("WebView2Loader.dll");
        if std::fs::read(&p).ok().as_deref() != Some(DLL) {
            let _ = std::fs::create_dir_all(win::local_dir());
            std::fs::write(&p, DLL).map_err(|e| format!("Pemuat browser tidak bisa disimpan: {e}"))?;
        }
        unsafe {
            let m = LoadLibraryW(&HSTRING::from(p.as_os_str())).map_err(|e| format!("Pemuat browser tidak bisa dibuka: {}", e.message()))?;
            let f = GetProcAddress(m, windows::core::s!("CreateCoreWebView2EnvironmentWithOptions")).ok_or("Pemuat browser tidak cocok")?;
            Ok(std::mem::transmute::<unsafe extern "system" fn() -> isize, Create>(f))
        }
    }
    fn start_env() {
        if with(|s| std::mem::replace(&mut s.starting, true)) { return; }
        let f = match loader() { Ok(f) => f, Err(e) => return fail_all(&e) };
        let done = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(|r, env| {
            match (r, env) {
                (Ok(()), Some(env)) => {
                    with(|s| { s.env = Some(env); s.starting = false; });
                    for id in with(|s| s.views.iter().map(|v| v.id).collect::<Vec<_>>()) { make(id); }
                }
                (Err(e), _) => fail_all(&format!("Browser tidak bisa dimulai: {}", e.message())),
                _ => fail_all("Browser tidak bisa dimulai."),
            }
            Ok(())
        }));
        let dir = HSTRING::from(win::web_dir().as_os_str());
        let r = unsafe { f(PCWSTR::null(), PCWSTR(dir.as_ptr()), std::ptr::null_mut(), done.as_raw()) };
        if r.is_err() {
            // 0x80070002 = runtime tidak terpasang
            fail_all(&if r.0 as u32 == 0x8007_0002 { "Microsoft Edge WebView2 Runtime belum terpasang di laptop ini.".into() } else { format!("Browser tidak bisa dimulai: {}", r.message()) });
        }
    }
    fn make(id: u64) {
        let Some(profile) = view(id, |v| v.ctl.is_none().then(|| v.profile.clone())).flatten() else { return };
        let Some(env) = with(|s| s.env.clone()) else { return start_env() };
        let run = || -> windows::core::Result<()> { unsafe {
            let env: ICoreWebView2Environment10 = env.cast()?;
            let opt = env.CreateCoreWebView2ControllerOptions()?;
            opt.SetProfileName(&HSTRING::from(profile))?;
            let done = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |r, c| {
                match (r, c) {
                    (Ok(()), Some(c)) => ready(id, c),
                    (r, _) => { view(id, |v| v.fail = Some(format!("Halaman tidak bisa dibuat{}", r.err().map_or(String::new(), |e| format!(": {}", e.message()))))); win::repaint(); }
                }
                Ok(())
            }));
            env.CreateCoreWebView2ControllerWithOptions(HWND(win::owner() as *mut _), &opt, &done)
        } };
        if let Err(e) = run() { view(id, |v| v.fail = Some(format!("Halaman tidak bisa dibuat: {}", e.message()))); win::repaint(); }
    }
    /// Situsnya diminta memakai tema yang sama dengan aplikasi.
    unsafe fn paint(c: &ICoreWebView2Controller, dark: bool) {
        if let Ok(c) = c.cast::<ICoreWebView2Controller2>() { let v = if dark { 38 } else { 255 }; let _ = c.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: 255, R: v, G: v, B: v }); }
        if let Some(q) = c.CoreWebView2().ok().and_then(|p| p.cast::<ICoreWebView2_13>().ok()).and_then(|p| p.Profile().ok()) { let _ = q.SetPreferredColorScheme(if dark { COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK } else { COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT }); }
    }
    pub fn scheme(dark: bool) { for c in with(|s| s.views.iter().filter_map(|v| v.ctl.clone()).collect::<Vec<_>>()) { unsafe { paint(&c, dark) } } }
    fn ready(id: u64, c: ICoreWebView2Controller) {
        // Akunnya sudah ditutup selagi menunggu.
        let Some((url, r, seen, profile)) = view(id, |v| { v.ctl = Some(c.clone()); (v.url.clone(), v.rect, v.seen, v.profile.clone()) }) else { unsafe { let _ = c.Close(); } return };
        unsafe {
            let _ = c.SetBounds(RECT { left: r[0], top: r[1], right: r[2], bottom: r[3] });
            let _ = c.SetIsVisible(seen);
            if let Ok(p) = c.CoreWebView2() {
                if let Ok(s) = p.Settings() { let _ = s.SetAreDevToolsEnabled(false); let _ = s.SetIsStatusBarEnabled(false); }
                paint(&c, crate::kit::is_dark());
                let js = match profile.as_str() { "claude" => include_str!("claude.js"), "sheet" => include_str!("sheet.js"), _ => concat!(include_str!("foto.js"), "\n", include_str!("tayangan.js"), "\n", include_str!("youtube.js")) };
                let _ = p.AddScriptToExecuteOnDocumentCreated(&HSTRING::from(js), &AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(|_, _| Ok(()))));
                let mut t = Default::default();
                let own = c.clone();
                let _ = p.add_WebMessageReceived(&WebMessageReceivedEventHandler::create(Box::new(move |_, a| {
                    let Some(a) = a else { return Ok(()) };
                    let (mut from, mut msg) = (windows::core::PWSTR::null(), windows::core::PWSTR::null());
                    a.Source(&mut from)?;
                    let from = take_pwstr(from);
                    // Hanya dari situs yang memang dibuka Kerjain.
                    let host = from.strip_prefix("https://").and_then(|u| u.split('/').next()).unwrap_or("");
                    if !["instagram.com", "tiktok.com", "youtube.com", "claude.ai"].iter().any(|d| host == *d || host.strip_suffix(d).is_some_and(|x| x.ends_with('.'))) { return Ok(()); }
                    a.TryGetWebMessageAsString(&mut msg)?;
                    let msg = take_pwstr(msg);
                    // Nomornya bisa berganti saat sesi disematkan, jadi dicari lewat halamannya.
                    with(|s| if let Some(id) = s.views.iter().find(|v| v.ctl.as_ref() == Some(&own)).map(|v| v.id) { s.mail.push((id, msg)); });
                    win::repaint();
                    Ok(())
                })), &mut t);
                let own = c.clone();
                let _ = p.add_ProcessFailed(&ProcessFailedEventHandler::create(Box::new(move |_, a| {
                    let mut k = COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED;
                    if let Some(a) = a { let _ = a.ProcessFailedKind(&mut k); }
                    if k == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED {
                        // Semua halaman ikut mati; dibuat lagi saat dimuat ulang.
                        with(|s| { s.env = None; for v in &mut s.views { v.ctl = None; v.fail = Some("Browsernya berhenti mendadak.".into()); } });
                    } else if k == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED { with(|s| for v in &mut s.views { if v.ctl.as_ref() == Some(&own) { v.fail = Some("Halamannya berhenti mendadak.".into()); } }); }
                    win::repaint();
                    Ok(())
                })), &mut t);
                // Alamat atau judul berganti: tombol di atas halaman perlu digambar ulang.
                let _ = p.add_SourceChanged(&SourceChangedEventHandler::create(Box::new(|_, _| { win::repaint(); Ok(()) })), &mut t);
                let _ = p.add_DocumentTitleChanged(&DocumentTitleChangedEventHandler::create(Box::new(|_, _| { win::repaint(); Ok(()) })), &mut t);
                let _ = p.Navigate(&HSTRING::from(url));
            }
        }
        win::repaint();
    }

    /// Siapkan halaman akun ini. `go` = pindah alamat walaupun halamannya sudah terbuka.
    pub fn open(id: u64, profile: &str, url: &str, go: bool) {
        let old = with(|s| {
            let v = s.views.iter().position(|v| v.id == id).map(|k| s.views.remove(k));
            let known = v.is_some();
            s.views.push(v.unwrap_or(View { id, profile: profile.into(), url: url.into(), ctl: None, fail: None, rect: [0; 4], seen: false }));
            // Sosmed, Claude, dan Sheet dihitung sendiri-sendiri.
            let kind = |p: &str| match p { "claude" => 1, "sheet" => 2, _ => 0 };
            let max = if profile == "claude" { ALIVE_CLAUDE } else { ALIVE };
            let same = |v: &View| kind(&v.profile) == kind(profile);
            let drop = if s.views.iter().filter(|v| same(v)).count() > max { s.views.iter().position(same).map(|k| s.views.remove(k)) } else { None };
            (known, drop)
        });
        if let Some(c) = old.1.and_then(|v| v.ctl) { unsafe { let _ = c.Close(); } }
        if !old.0 { return make(id); }
        if go {
            view(id, |v| v.url = url.into());
            if let Some(p) = page(id) { unsafe { let _ = p.Navigate(&HSTRING::from(url)); } }
        }
    }
    pub fn status(id: u64) -> Status { view(id, |v| match (&v.fail, &v.ctl) { (Some(e), _) => Status::Failed(e.clone()), (_, Some(_)) => Status::Ready, _ => Status::Loading }).unwrap_or(Status::Loading) }
    /// Tampilkan satu halaman di kotak ini (piksel layar) dan sembunyikan yang lain; None = sembunyikan semua.
    pub fn place(show: Option<(u64, [i32; 4])>) {
        let todo = with(|s| s.views.iter_mut().filter_map(|v| {
            let on = show.filter(|x| x.0 == v.id && v.fail.is_none());
            let (moved, flip) = (on.is_some_and(|x| x.1 != v.rect), on.is_some() != v.seen);
            if let Some(x) = on { v.rect = x.1; }
            v.seen = on.is_some();
            (moved || flip).then(|| Some((v.ctl.clone()?, v.rect, moved, flip, v.seen, v.profile.clone()))).flatten()
        }).collect::<Vec<_>>());
        for (c, r, moved, flip, on, kind) in todo { unsafe {
            if moved { let _ = c.SetBounds(RECT { left: r[0], top: r[1], right: r[2], bottom: r[3] }); }
            if flip {
                let _ = c.SetIsVisible(on);
                // Sosmed dan Sheet dibekukan selama tersembunyi (videonya tidak ikut jalan); terbangun sendiri saat tampil. Sesi Claude tetap jalan supaya kabarnya masuk.
                if !on && kind != "claude" { if let Some(p) = c.CoreWebView2().ok().and_then(|p| p.cast::<ICoreWebView2_3>().ok()) { let _ = p.TrySuspend(&TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(())))); } }
                // Halaman yang tersembunyi diminta hemat memori, tapi tetap berjalan.
                if let Some(p) = c.CoreWebView2().ok().and_then(|p| p.cast::<ICoreWebView2_19>().ok()) { let _ = p.SetMemoryUsageTargetLevel(if on { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW }); }
                if on { let _ = c.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC); } else { let _ = SetFocus(HWND(win::owner() as *mut _)); }
            }
        } }
    }
    pub fn has(id: u64) -> bool { view(id, |_| ()).is_some() }
    /// Alamat dan judul halaman sekarang.
    pub fn here(id: u64) -> Option<(String, String)> {
        let p = page(id)?;
        let (mut u, mut t) = (windows::core::PWSTR::null(), windows::core::PWSTR::null());
        unsafe { p.Source(&mut u).ok()?; let _ = p.DocumentTitle(&mut t); }
        Some((take_pwstr(u), if t.is_null() { String::new() } else { take_pwstr(t) }))
    }
    pub fn exec(id: u64, js: &str) { if let Some(p) = page(id) { unsafe { let _ = p.ExecuteScript(&HSTRING::from(js), &ExecuteScriptCompletedHandler::create(Box::new(|_, _| Ok(())))); } } }
    pub fn rename(from: u64, to: u64) { view(from, |v| v.id = to); }
    /// Pesan dari halaman yang belum dibaca.
    pub fn mail() -> Vec<(u64, String)> { with(|s| std::mem::take(&mut s.mail)) }
    pub fn back(id: u64) { if let Some(p) = page(id) { unsafe { let _ = p.GoBack(); } } }
    pub fn reload(id: u64) {
        if let Status::Failed(_) = status(id) {
            let c = view(id, |v| { v.fail = None; v.ctl.take() }).flatten();
            if let Some(c) = c { unsafe { let _ = c.Close(); } }
            return make(id);
        }
        if let Some(p) = page(id) { unsafe { let _ = p.Reload(); } }
    }
    pub fn close(id: u64) {
        let c = with(|s| s.views.iter().position(|v| v.id == id).map(|k| s.views.remove(k))).and_then(|v| v.ctl);
        if let Some(c) = c { unsafe { let _ = c.Close(); } }
    }
    pub fn close_all() { for id in with(|s| s.views.iter().map(|v| v.id).collect::<Vec<_>>()) { close(id); } }

}

/// Pengganti di luar Windows, untuk mengetes tampilan. KERJAIN_WEB=gagal|memuat mengatur keadaannya.
#[cfg(not(windows))]
mod imp {
    use super::Status;
    thread_local! { static V: std::cell::RefCell<Vec<(u64, String)>> = const { std::cell::RefCell::new(vec![]) }; }
    pub fn open(id: u64, profile: &str, url: &str, go: bool) {
        eprintln!("web buka {id} {profile} {url} {go}");
        V.with_borrow_mut(|v| match v.iter_mut().find(|x| x.0 == id) { Some(x) => if go { x.1 = url.into(); }, None => v.push((id, url.into())) });
    }
    pub fn has(id: u64) -> bool { V.with_borrow(|v| v.iter().any(|x| x.0 == id)) }
    /// KERJAIN_DI = alamat pura-pura untuk halaman yang masih di /new
    pub fn here(id: u64) -> Option<(String, String)> { V.with_borrow(|v| v.iter().find(|x| x.0 == id).map(|x| (if x.1.ends_with("/new") || x.1.ends_with("/u/0/") { std::env::var("KERJAIN_DI").unwrap_or(x.1.clone()) } else { x.1.clone() }, "Rencana lomba Januari - Claude".into()))) }
    pub fn scheme(dark: bool) { eprintln!("web gelap {dark}"); }
    pub fn exec(id: u64, js: &str) { eprintln!("web skrip {id} {js}"); }
    pub fn rename(from: u64, to: u64) { eprintln!("web ganti {from} {to}"); V.with_borrow_mut(|v| for x in v { if x.0 == from { x.0 = to; if let Ok(u) = std::env::var("KERJAIN_DI") { x.1 = u; } } }); }
    pub fn status(_: u64) -> Status { match std::env::var("KERJAIN_WEB").as_deref() { Ok("gagal") => Status::Failed("Microsoft Edge WebView2 Runtime belum terpasang di laptop ini.".into()), Ok("memuat") => Status::Loading, _ => Status::Ready } }
    pub fn place(s: Option<(u64, [i32; 4])>) { thread_local! { static L: std::cell::Cell<Option<(u64, [i32; 4])>> = const { std::cell::Cell::new(None) }; } L.with(|l| if l.get() != s { l.set(s); eprintln!("web kotak {s:?}"); }); }
    pub fn mail() -> Vec<(u64, String)> { let p = crate::data::dir().join("tes-pesan.json"); let Ok(s) = std::fs::read_to_string(&p) else { return vec![] }; let _ = std::fs::remove_file(p); serde_json::from_str(&s).unwrap_or_default() }
    pub fn back(id: u64) { eprintln!("web kembali {id}"); }
    pub fn reload(id: u64) { eprintln!("web muat {id}"); }
    pub fn close(id: u64) { eprintln!("web tutup {id}"); }
    pub fn close_all() {}
}
pub use imp::*;
