//! Sinkron dengan HP lewat penghubung di akun Cloudflare milik pengguna.
//! Tiap isi dikunci di sini (AES-256-GCM) sebelum dikirim; kuncinya hanya ada di laptop dan di QR.

use crate::data::*;
use aes_gcm::{aead::{Aead, KeyInit, Payload}, Aes256Gcm};
use base64::{engine::general_purpose::{STANDARD as B64, URL_SAFE_NO_PAD as URL}, Engine};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, sync::{atomic::{AtomicBool, Ordering}, Condvar, Mutex}, time::Duration};

/// Isi yang menunggu dikirim: waktu diubah, sidik isinya, isinya (null = dihapus).
#[derive(Clone, Serialize, Deserialize)]
struct Dirty { t: i64, h: u64, v: Value }
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Link {
    key: String, pub url: String, n: u64, base: BTreeMap<String, u64>, dirty: BTreeMap<String, Dirty>, ver: String,
    /// HP yang terakhir tersambung, dan sidik berkas web yang terpasang.
    pub phone: Option<String>, deployed: u64,
}
#[derive(Clone, Default)]
pub struct Status { pub ok: Option<chrono::NaiveDateTime>, pub err: Option<String> }
struct Rec { name: String, t: i64, v: Value }

static LINK: Mutex<Option<Link>> = Mutex::new(None);
/// Yang datang dari HP, menunggu dipasang oleh jendela utama, dan nomor urut sesudahnya.
static INBOX: Mutex<Option<(Vec<Rec>, u64)>> = Mutex::new(None);
static STATUS: Mutex<Status> = Mutex::new(Status { ok: None, err: None });
/// Data terbaru dari jendela utama yang belum dibandingkan, dan nomor urut yang menunggu datanya tertulis.
static NEWS: Mutex<Option<(Data, i64)>> = Mutex::new(None);
static AFTER: Mutex<Option<u64>> = Mutex::new(None);
static KICK: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());
pub static FOCUSED: AtomicBool = AtomicBool::new(true);

const FILES: [(&str, &[u8]); 19] = [
    ("worker.js", include_bytes!("../hp/worker.js")), ("wrangler.jsonc", include_bytes!("../hp/wrangler.jsonc")), ("pasang.cmd", include_bytes!("../hp/pasang.cmd")),
    ("web/index.html", include_bytes!("../hp/web/index.html")), ("web/tema.js", include_bytes!("../hp/web/tema.js")), ("web/app.css", include_bytes!("../hp/web/app.css")), ("web/app.js", include_bytes!("../hp/web/app.js")), ("web/inti.js", include_bytes!("../hp/web/inti.js")), ("web/sinkron.js", include_bytes!("../hp/web/sinkron.js")),
    ("web/halaman.js", include_bytes!("../hp/web/halaman.js")), ("web/ikon.js", include_bytes!("../hp/web/ikon.js")), ("web/inter-500.woff2", include_bytes!("../hp/web/inter-500.woff2")), ("web/inter-700.woff2", include_bytes!("../hp/web/inter-700.woff2")),
    ("web/sw.js", include_bytes!("../hp/web/sw.js")), ("web/manifest.webmanifest", include_bytes!("../hp/web/manifest.webmanifest")), ("web/_headers", include_bytes!("../hp/web/_headers")),
    ("web/ikon-180.png", include_bytes!("../hp/web/ikon-180.png")), ("web/ikon-192.png", include_bytes!("../hp/web/ikon-192.png")), ("web/ikon-512.png", include_bytes!("../hp/web/ikon-512.png")),
];

fn fnv(b: &[u8], h: u64) -> u64 { b.iter().fold(h, |h, x| (h ^ *x as u64).wrapping_mul(0x100_0000_01b3)) }
const SEED: u64 = 0xcbf2_9ce4_8422_2325;
fn hash(v: &Value) -> u64 { fnv(v.to_string().as_bytes(), SEED) }
fn files_ver() -> u64 { FILES.iter().fold(SEED, |h, (_, b)| fnv(b, h)) }
fn now_ms() -> i64 { chrono::Utc::now().timestamp_millis() }
fn file() -> std::path::PathBuf { crate::win::local_dir().join("hp.json") }
fn folder() -> std::path::PathBuf { crate::win::local_dir().join("hp") }
fn write(l: &Link) {
    let tmp = file().with_extension("tmp");
    if std::fs::create_dir_all(crate::win::local_dir()).is_ok() && serde_json::to_vec(l).is_ok_and(|b| std::fs::write(&tmp, b).is_ok()) { let _ = std::fs::rename(tmp, file()); }
}
fn kick() { if let Ok(mut k) = KICK.0.lock() { *k = true; KICK.1.notify_all(); } }

// ---------- Kunci
struct Key { seal: Aes256Gcm, pass: String, raw: [u8; 32] }
fn sha(parts: &[&[u8]]) -> [u8; 32] { let mut h = Sha256::new(); for p in parts { h.update(p); } h.finalize().into() }
impl Key {
    fn new(s: &str) -> Option<Key> {
        let raw: [u8; 32] = URL.decode(s).ok()?.try_into().ok()?;
        Some(Key { seal: Aes256Gcm::new(&sha(&[b"kerjain-isi", &raw]).into()), pass: URL.encode(sha(&[b"kerjain-masuk", &raw])), raw })
    }
    fn name(&self, n: &str) -> String { URL.encode(sha(&[b"kerjain-nama", &self.raw, n.as_bytes()]))[..22].into() }
    fn close(&self, k: &str, v: &Value) -> Option<String> {
        let mut iv = [0u8; 12];
        getrandom::fill(&mut iv).ok()?;
        let mut b = iv.to_vec();
        b.extend(self.seal.encrypt(&iv.into(), Payload { msg: v.to_string().as_bytes(), aad: k.as_bytes() }).ok()?);
        Some(B64.encode(b))
    }
    fn open(&self, k: &str, b: &str) -> Option<Rec> {
        let b = B64.decode(b).ok()?;
        let iv: [u8; 12] = b.get(..12)?.try_into().ok()?;
        let x: Value = serde_json::from_slice(&self.seal.decrypt(&iv.into(), Payload { msg: &b[12..], aad: k.as_bytes() }).ok()?).ok()?;
        Some(Rec { name: x["k"].as_str()?.into(), t: x["t"].as_i64().unwrap_or(0), v: x["v"].clone() })
    }
    /// Yang diketahui penghubung: cukup untuk mengenali, tidak cukup untuk membuka.
    fn print(&self) -> String { sha(&[self.pass.as_bytes()]).iter().map(|b| format!("{b:02x}")).collect() }
}

// ---------- Isi yang disinkronkan
macro_rules! lists { ($m:ident) => { $m!(cats: Tag, accounts: Tag, tasks: Task, projects: Project, routines: Routine, waits: Wait, contents: Content, ideas: Idea, inbox: Note, posts: Post, memos: Memo, stints: Stint, pins: Pin, sheets: Pin) } }
fn records(d: &Data) -> BTreeMap<String, Value> {
    let mut m = BTreeMap::new();
    macro_rules! all { ($($f:ident: $t:ty),*) => { $( for x in &d.$f { if let Ok(v) = serde_json::to_value(x) { m.insert(format!("{}/{}", stringify!($f), x.id), v); } } )* } }
    lists!(all);
    // Akun hanya nama dan situsnya; tempat loginnya tidak pernah ikut.
    for s in &d.socials { m.insert(format!("socials/{}", s.id), json!({ "id": s.id, "account": s.account, "site": s.site, "user": s.user })); }
    m.insert("misc/atur".into(), json!({ "focus_min": d.focus_min, "views_at": d.views_at, "theme": d.theme }));
    m.insert("misc/run".into(), json!({ "run": d.run }));
    m
}
/// Pasang satu isi dari HP. false = tidak dikenal, jadi dilewati.
fn put_in(d: &mut Data, name: &str, v: &Value) -> bool {
    let Some((list, id)) = name.split_once('/') else { return false };
    macro_rules! all { ($($f:ident: $t:ty),*) => { match list {
        $( stringify!($f) => {
            let Ok(id) = id.parse::<Id>() else { return false };
            // Video yang dihapus dari HP juga tidak boleh kembali saat Ambil view.
            if v.is_null() && list == "contents" { let ids: Vec<String> = d.contents.iter().filter(|c| c.id == id).flat_map(|c| c.ids().cloned().collect::<Vec<_>>()).collect(); d.gone.extend(ids); }
            if v.is_null() { d.$f.retain(|x| x.id != id); return true; }
            let Ok(x) = serde_json::from_value::<$t>(v.clone()) else { return false };
            if x.id != id { return false; }
            put(&mut d.$f, x);
            true
        } )*
        _ => match name {
            "misc/atur" => { if let Some(m) = v["focus_min"].as_u64() { d.focus_min = m.min(600) as u32; } if let Some(t) = v["theme"].as_u64() { d.theme = t.min(2) as u8; } true }
            "misc/run" => {
                let Ok(r) = serde_json::from_value::<Option<Run>>(v["run"].clone()) else { return false };
                if r.as_ref().is_some_and(|r| r.since.is_some()) { crate::focus::touch(); }
                d.run = r;
                true
            }
            _ => false,
        }
    } } }
    lists!(all)
}
/// Bandingkan dengan yang terakhir sama di kedua sisi, lalu catat yang harus dikirim.
fn diff(l: &mut Link, d: &Data, t: i64) -> bool {
    // Pertama kali, atau sesudah Kerjain diperbarui: bentuk isinya bisa beda tanpa diubah siapa pun, jadi yang dari HP dimenangkan.
    let t = if l.base.is_empty() || l.ver != env!("CARGO_PKG_VERSION") { 0 } else { t };
    l.ver = env!("CARGO_PKG_VERSION").into();
    let now = records(d);
    let mut new = false;
    for (k, v) in &now {
        let h = hash(v);
        if l.base.get(k) == Some(&h) { l.dirty.remove(k); }
        else if l.dirty.get(k).is_none_or(|x| x.h != h) { l.dirty.insert(k.clone(), Dirty { t, h, v: v.clone() }); new = true; }
    }
    for k in l.base.keys().chain(l.dirty.keys()).filter(|k| !now.contains_key(*k)).cloned().collect::<Vec<_>>() {
        if !l.base.contains_key(&k) && l.dirty.get(&k).is_some_and(|x| !x.v.is_null()) { l.dirty.remove(&k); continue; }
        if l.dirty.get(&k).is_none_or(|x| !x.v.is_null()) { l.dirty.insert(k, Dirty { t, h: hash(&Value::Null), v: Value::Null }); new = true; }
    }
    new
}
fn merge(l: &mut Link, d: &mut Data, recs: Vec<Rec>) -> usize {
    let mut n = 0;
    for r in recs {
        if r.name == "hp/1" { l.phone = r.v["name"].as_str().map(String::from); continue; }
        if l.dirty.get(&r.name).is_some_and(|x| x.t > r.t) { continue; }
        if !put_in(d, &r.name, &r.v) { continue; }
        l.dirty.remove(&r.name);
        if r.v.is_null() { l.base.remove(&r.name); } else { l.base.insert(r.name, 0); }
        n += 1;
    }
    // Sidiknya diambil dari bentuk yang tersimpan di laptop, bukan dari tulisan HP.
    if n > 0 { let now = records(d); for (k, h) in l.base.iter_mut().filter(|x| *x.1 == 0) { if let Some(v) = now.get(k) { *h = hash(v); } } }
    n
}

// ---------- Dipakai jendela utama
/// Banyak isi yang sudah sama dengan HP tiba-tiba tidak ada saat dibuka: datanya mundur, bukan dihapus orang.
/// Kalau begitu semuanya diambil ulang dari HP, bukan ikut dihapus di sana.
fn behind(l: &Link, d: &Data) -> bool {
    let now = records(d);
    let lost = l.base.keys().filter(|k| !now.contains_key(*k) && !l.dirty.get(*k).is_some_and(|x| x.v.is_null())).count();
    lost > 3 && lost * 10 > l.base.len()
}
/// Dipanggil sekali saat dibuka. `clean` = datanya terbaca biasa, bukan dari cadangan.
pub fn start(clean: bool, d: &Data) {
    let mut l: Link = std::fs::read(file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    if !clean || behind(&l, d) { (l.n, l.base, l.dirty) = (0, Default::default(), Default::default()); }
    *LINK.lock().unwrap() = Some(l);
    std::thread::spawn(|| loop {
        let wait = Duration::from_secs(if FOCUSED.load(Ordering::Relaxed) { 3 } else { 6 });
        if let Ok(k) = KICK.0.lock() { if let Ok((mut k, _)) = KICK.1.wait_timeout_while(k, wait, |k| !*k) { *k = false; } }
        // Beberapa perubahan beruntun dikirim sekali jalan.
        std::thread::sleep(Duration::from_millis(250));
        settle();
        let r = cycle();
        if let Ok(mut s) = STATUS.lock() {
            let was = s.err.is_some();
            match r { Ok(true) => { s.ok = Some(chrono::Local::now().naive_local()); s.err = None; } Ok(false) => {} Err(e) => s.err = Some(e) }
            if was != s.err.is_some() { crate::win::repaint(); }
        }
    });
}
pub fn status() -> Status { STATUS.lock().map(|s| s.clone()).unwrap_or_default() }
/// Untuk ditampilkan: tanpa daftar isinya, karena dipanggil tiap gambar.
pub fn link() -> Link { with(|l| Link { key: l.key.clone(), url: l.url.clone(), phone: l.phone.clone(), deployed: l.deployed, ..Default::default() }).unwrap_or_default() }
fn with<T>(f: impl FnOnce(&mut Link) -> T) -> Option<T> { LINK.lock().ok()?.as_mut().map(f) }
/// Data berubah di laptop. Dibandingkan di belakang supaya tampilan tidak menunggu.
pub fn note(d: &Data) {
    if !with(|l| l.ready()).unwrap_or(false) { return; }
    if let Ok(mut n) = NEWS.lock() { *n = Some((d.clone(), now_ms())); }
    kick();
}
fn digest() -> bool { let Some((d, t)) = NEWS.lock().ok().and_then(|mut n| n.take()) else { return false }; with(|l| { if l.ready() { diff(l, &d, t); } }); true }
/// Pasang yang datang dari HP. true = ada yang berubah. Sesudah datanya diserahkan untuk disimpan, panggil `done`.
pub fn take(d: &mut Data) -> Option<(bool, u64)> {
    let (recs, n) = INBOX.lock().ok()?.take()?;
    // Perubahan di laptop yang belum dibandingkan harus dikenali dulu, supaya tidak tertimpa.
    digest();
    let k = with(|l| merge(l, d, recs))?;
    Some((k > 0, n))
}
pub fn done(n: u64) { if let Ok(mut a) = AFTER.lock() { *a = Some(n); } kick(); }
/// Catatan sinkron ditulis sesudah datanya, jadi kalau mati di tengah jalan yang dari HP diambil lagi.
fn settle() {
    let new = digest();
    let n = AFTER.lock().ok().and_then(|mut a| a.take());
    if new || n.is_some() { flush(); with(|l| { if let Some(n) = n { l.n = n; } write(l); }); }
}

// ---------- Pemasangan
impl Link {
    pub fn ready(&self) -> bool { !self.url.is_empty() }
    pub fn stale(&self) -> bool { static V: std::sync::OnceLock<u64> = std::sync::OnceLock::new(); self.ready() && self.deployed != *V.get_or_init(files_ver) }
    pub fn code(&self) -> String { format!("{}/#{}", self.url, self.key) }
}
/// Tulis berkasnya lalu buka jendela pemasangan. `renew` = kunci baru, HP lama terputus.
pub fn install(renew: bool) -> Result<(), String> {
    let key = with(|l| {
        if l.key.is_empty() || renew {
            let mut b = [0u8; 32];
            getrandom::fill(&mut b).map_err(|e| e.to_string())?;
            *l = Link { key: URL.encode(b), ..Default::default() };
            write(l);
        }
        Ok::<_, String>(l.key.clone())
    }).ok_or("Sinkron belum siap")??;
    let print = Key::new(&key).ok_or("Kuncinya rusak")?.print();
    let run = || -> std::io::Result<()> {
        std::fs::create_dir_all(folder().join("web"))?;
        let _ = std::fs::remove_file(folder().join("hasil.json"));
        for (n, b) in FILES {
            let b = match n {
                "wrangler.jsonc" => String::from_utf8_lossy(b).replace("__KUNCI__", &print).into_bytes(),
                "web/sw.js" => String::from_utf8_lossy(b).replace("__VERSI__", &format!("{:x}", files_ver())).into_bytes(),
                "pasang.cmd" => String::from_utf8_lossy(b).replace("\r\n", "\n").replace('\n', "\r\n").into_bytes(),
                _ => b.to_vec(),
            };
            std::fs::write(folder().join(n), b)?;
        }
        Ok(())
    };
    run().map_err(|e| format!("Berkas pemasangan tidak bisa ditulis: {e}"))?;
    crate::win::run_cmd(&folder().join("pasang.cmd"))
}
/// Alamat dari hasil pemasangan; true kalau baru selesai.
pub fn installed() -> bool {
    let Ok(s) = std::fs::read_to_string(folder().join("hasil.json")) else { return false };
    let Some(u) = s.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).filter(|x| x["type"] == "deploy").find_map(|x| x["targets"].as_array()?.iter().filter_map(|t| t.as_str()).find(|t| t.contains("workers.dev") || t.starts_with("http")).map(String::from)) else { return false };
    let _ = std::fs::remove_file(folder().join("hasil.json"));
    set_url(&u)
}
pub fn set_url(u: &str) -> bool {
    let u = u.trim().trim_end_matches('/');
    let u = if u.starts_with("http") { u.to_string() } else { format!("https://{u}") };
    if !((u.starts_with("https://") || u.starts_with("http://127.0.0.1:")) && u.contains('.')) { return false; }
    with(|l| { if l.url != u { (l.n, l.base, l.dirty) = (0, Default::default(), Default::default()); } l.url = u; l.deployed = files_ver(); write(l); });
    true
}
pub fn unlink() { with(|l| { *l = Link::default(); write(l); }); if let Ok(mut s) = STATUS.lock() { *s = Status::default(); } }

// ---------- Jaringan
#[derive(Deserialize)]
struct Page { isi: Vec<Raw>, n: u64, lagi: bool }
#[derive(Deserialize)]
struct Raw { k: String, b: String }

fn call(url: &str, pass: &str, body: Option<String>) -> Result<String, String> {
    match http(url, pass, body.as_deref())? {
        (200, b) => Ok(b), (401, _) => Err("Kuncinya tidak cocok dengan yang terpasang. Tekan Pasang ulang.".into()),
        (429, _) => Err("Jatah gratis hari ini habis, dicoba lagi nanti.".into()), (c, _) => Err(format!("Penghubung menjawab {c}")),
    }
}
/// Ok(false) = belum disambungkan.
fn cycle() -> Result<bool, String> {
    let l = LINK.lock().ok().and_then(|l| l.clone()).unwrap_or_default();
    let Some(key) = Key::new(&l.key).filter(|_| l.ready()) else { return Ok(false) };
    if INBOX.lock().is_ok_and(|i| i.is_some()) || NEWS.lock().is_ok_and(|n| n.is_some()) || AFTER.lock().is_ok_and(|a| a.is_some()) { crate::win::repaint(); return Ok(true); }
    let api = format!("{}/api/isi", l.url);
    let (mut n, mut recs) = (l.n, vec![]);
    loop {
        let p: Page = serde_json::from_str(&call(&format!("{api}?dari={n}"), &key.pass, None)?).map_err(|_| "Jawaban penghubung tidak terbaca".to_string())?;
        for r in &p.isi { if let Some(x) = key.open(&r.k, &r.b) {
            // Yang barusan dikirim dari sini juga ikut terbaca; tidak perlu dipasang lagi.
            if x.name != "hp/1" && l.base.get(&x.name).copied() == (!x.v.is_null()).then(|| hash(&x.v)) { continue; }
            recs.push(x);
        } }
        n = p.n;
        if !p.lagi { break; }
    }
    if !recs.is_empty() { if let Ok(mut i) = INBOX.lock() { *i = Some((recs, n)); } crate::win::repaint(); return Ok(true); }
    if n != l.n { with(|l| { l.n = n; write(l); }); }
    let out: Vec<(String, Dirty)> = with(|l| l.dirty.iter().map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_default();
    for part in out.chunks(100) {
        let isi: Vec<Value> = part.iter().filter_map(|(name, x)| { let k = key.name(name); Some(json!({ "b": key.close(&k, &json!({ "k": name, "t": x.t, "v": x.v }))?, "k": k })) }).collect();
        call(&api, &key.pass, Some(json!({ "isi": isi }).to_string()))?;
        with(|l| {
            for (name, x) in part {
                if x.v.is_null() { l.base.remove(name); } else { l.base.insert(name.clone(), x.h); }
                if l.dirty.get(name).is_some_and(|y| y.h == x.h) { l.dirty.remove(name); }
            }
            write(l);
        });
    }
    Ok(true)
}

#[cfg(not(windows))]
fn http(url: &str, pass: &str, body: Option<&str>) -> Result<(u32, String), String> {
    use std::io::Write;
    let mut c = std::process::Command::new("curl");
    c.args(["-s", "--noproxy", "localhost,127.0.0.1", "-m", "15", "-w", "\n%{http_code}", "-H", &format!("authorization: Bearer {pass}"), url]);
    if body.is_some() { c.args(["-H", "content-type: application/json", "--data-binary", "@-"]).stdin(std::process::Stdio::piped()); }
    let mut p = c.stdout(std::process::Stdio::piped()).spawn().map_err(|e| e.to_string())?;
    if let (Some(b), Some(mut i)) = (body, p.stdin.take()) { let _ = i.write_all(b.as_bytes()); }
    let s = String::from_utf8_lossy(&p.wait_with_output().map_err(|e| e.to_string())?.stdout).into_owned();
    let (b, c) = s.rsplit_once('\n').unwrap_or(("", "0"));
    match c.parse() { Ok(0) | Err(_) => Err("Tidak ada internet".into()), Ok(c) => Ok((c, b.into())) }
}
#[cfg(windows)]
fn http(url: &str, pass: &str, body: Option<&str>) -> Result<(u32, String), String> {
    use windows::{core::{w, HSTRING, PCWSTR}, Win32::Networking::WinHttp::*};
    struct H(*mut core::ffi::c_void);
    impl Drop for H { fn drop(&mut self) { if !self.0.is_null() { unsafe { let _ = WinHttpCloseHandle(self.0); } } } }
    let off = |_| "Tidak ada internet".to_string();
    let ok = |h: *mut core::ffi::c_void| if h.is_null() { Err("Tidak ada internet".to_string()) } else { Ok(H(h)) };
    let (tls, rest) = match url.split_once("://") { Some(("https", r)) => (true, r), Some((_, r)) => (false, r), None => return Err("Alamatnya salah".into()) };
    let (host, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
    let (host, port) = host.split_once(':').map_or((host, if tls { 443 } else { 80 }), |(h, p)| (h, p.parse().unwrap_or(80)));
    unsafe {
        let s = ok(WinHttpOpen(w!("Kerjain"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0))?;
        let _ = WinHttpSetTimeouts(s.0, 8000, 8000, 15000, 15000);
        let c = ok(WinHttpConnect(s.0, &HSTRING::from(host), port, 0))?;
        let r = ok(WinHttpOpenRequest(c.0, if body.is_some() { w!("POST") } else { w!("GET") }, &HSTRING::from(path), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), if tls { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) }))?;
        let head: Vec<u16> = format!("Authorization: Bearer {pass}\r\nContent-Type: application/json\r\n").encode_utf16().collect();
        let b = body.unwrap_or("").as_bytes();
        WinHttpSendRequest(r.0, Some(&head), (!b.is_empty()).then_some(b.as_ptr() as *const _), b.len() as u32, b.len() as u32, 0).map_err(off)?;
        WinHttpReceiveResponse(r.0, std::ptr::null_mut()).map_err(off)?;
        let (mut code, mut len) = (0u32, 4u32);
        WinHttpQueryHeaders(r.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&mut code as *mut u32 as *mut _), &mut len, std::ptr::null_mut()).map_err(off)?;
        let mut out = vec![];
        loop {
            let mut buf = [0u8; 16384];
            let mut got = 0u32;
            WinHttpReadData(r.0, buf.as_mut_ptr() as *mut _, buf.len() as u32, &mut got).map_err(off)?;
            if got == 0 { break; }
            out.extend_from_slice(&buf[..got as usize]);
            if out.len() > 80_000_000 { return Err("Jawabannya terlalu besar".into()); }
        }
        Ok((code, String::from_utf8_lossy(&out).into_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rec(name: &str, t: i64, v: Value) -> Rec { Rec { name: name.into(), t, v } }
    #[test]
    fn kunci_bolak_balik() {
        let k = Key::new(&URL.encode([7u8; 32])).unwrap();
        let n = k.name("tasks/1");
        let b = k.close(&n, &json!({ "k": "tasks/1", "t": 5, "v": { "title": "é 🔥" } })).unwrap();
        let r = k.open(&n, &b).unwrap();
        assert_eq!((r.name.as_str(), r.t, r.v["title"].as_str()), ("tasks/1", 5, Some("é 🔥")));
        // Isi yang dipindah ke nama lain atau dibuka kunci lain ditolak.
        assert!(k.open(&k.name("tasks/2"), &b).is_none() && Key::new(&URL.encode([8u8; 32])).unwrap().open(&n, &b).is_none());
        assert!(Key::new("pendek").is_none());
    }
    #[test]
    fn beda_dan_gabung() {
        let task = |id, t: &str| Task { id, title: t.into(), ..Default::default() };
        let mut d = Data { tasks: vec![task(1, "satu"), task(2, "dua")], socials: vec![Social { id: 9, profile: "rahasia".into(), user: "aku".into(), ..Default::default() }], ..Default::default() };
        let mut l = Link::default();
        assert!(diff(&mut l, &d, 100));
        assert!(!serde_json::to_string(&l.dirty).unwrap().contains("rahasia"));
        assert_eq!(l.dirty["tasks/1"].t, 0); // Kirim pertama mengalah.
        // Anggap semuanya terkirim.
        for (k, x) in std::mem::take(&mut l.dirty) { l.base.insert(k, x.h); }
        assert!(!diff(&mut l, &d, 200) && l.dirty.is_empty());
        // Laptop mengubah tugas 1 dan menghapus tugas 2.
        d.tasks[0].title = "satu baru".into(); d.tasks.remove(1);
        assert!(diff(&mut l, &d, 300));
        assert!(l.dirty.len() == 2 && l.dirty["tasks/2"].v.is_null() && l.dirty["tasks/1"].t == 300);
        // HP mengubah tugas 1 lebih dulu (kalah), tugas 2 belakangan (menang, jadi hidup lagi), dan menambah tugas 3.
        let n = merge(&mut l, &mut d, vec![rec("tasks/1", 250, json!({ "id": 1, "title": "dari hp" })), rec("tasks/2", 350, json!({ "id": 2, "title": "dua hp" })), rec("tasks/3", 1, json!({ "id": 3, "title": "tiga" })), rec("tasks/4", 1, json!({ "id": 5 })), rec("aneh/1", 1, json!({}))]);
        assert_eq!((n, d.tasks.iter().map(|t| t.title.as_str()).collect::<Vec<_>>()), (2, vec!["satu baru", "dua hp", "tiga"]));
        assert!(!diff(&mut l, &d, 400) && l.dirty.keys().collect::<Vec<_>>() == ["tasks/1"]);
        // Dihapus di HP.
        merge(&mut l, &mut d, vec![rec("tasks/3", 500, Value::Null)]);
        assert!(d.tasks.len() == 2 && !diff(&mut l, &d, 600));
        // Dibuka dengan data lama: jangan dikira semuanya dihapus.
        for i in 0..20 { d.tasks.push(task(50 + i, "x")); }
        diff(&mut l, &d, 700);
        for (k, x) in std::mem::take(&mut l.dirty) { l.base.insert(k, x.h); }
        assert!(!behind(&l, &d) && behind(&l, &Data::default()));
        d.tasks.pop(); assert!(!behind(&l, &d));
    }
}
