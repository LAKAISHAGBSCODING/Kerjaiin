//! Memperbarui diri: kalau ada `Kerjain-baru.exe` di sebelah aplikasi, berkas itu menggantikan yang sekarang.
//! Berkas barunya dicoba dulu, dan yang lama dikembalikan kalau penggantiannya gagal.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

pub static READY: AtomicBool = AtomicBool::new(false);
static BAD: AtomicU64 = AtomicU64::new(0);
/// Jawaban `--cek`, tanda bahwa berkasnya memang Kerjain dan bisa jalan di laptop ini.
pub const CHECK: i32 = 77;

fn me() -> Option<PathBuf> { std::env::current_exe().ok() }
fn fresh(me: &Path) -> PathBuf { me.with_file_name("Kerjain-baru.exe") }
fn old() -> PathBuf { crate::win::local_dir().join("Kerjain-lama.exe") }

/// Dipanggil berkala. `last` = ukuran pada pemeriksaan sebelumnya, untuk memastikan berkasnya selesai disalin.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn look(last: &mut u64) -> bool {
    let Some(new) = me().map(|m| fresh(&m)) else { return false };
    let Ok(size) = std::fs::metadata(&new).map(|m| m.len()) else { *last = 0; READY.store(false, Ordering::Relaxed); return false };
    if READY.load(Ordering::Relaxed) { return false; }
    let same = std::mem::replace(last, size) == size && size > 0;
    // Berkas yang gagal dicoba tidak dijalankan lagi sampai diganti.
    if !same || BAD.load(Ordering::Relaxed) == size { return false; }
    let ok = !me().is_some_and(|m| twin(&m, &new)) && works(&new);
    BAD.store(if ok { 0 } else { size }, Ordering::Relaxed);
    READY.store(ok, Ordering::Relaxed);
    ok
}
/// Berkas baru yang isinya sama persis dengan yang sedang jalan tidak perlu dipasang.
fn twin(a: &Path, b: &Path) -> bool { let n = |p: &Path| std::fs::metadata(p).map(|m| m.len()).ok(); n(a).is_some() && n(a) == n(b) && std::fs::read(a).ok() == std::fs::read(b).ok() }
/// Yang dibuka justru `Kerjain-baru.exe`: taruh salinannya sebagai `Kerjain.exe`, lalu lanjut dari sana.
fn settle(me: &Path, old: &Path) -> std::io::Result<PathBuf> {
    let to = me.with_file_name("Kerjain.exe");
    if twin(me, &to) { return Ok(to); }
    if let Some(d) = old.parent() { std::fs::create_dir_all(d)?; }
    let had = to.exists();
    if had { std::fs::rename(&to, old)?; }
    std::fs::copy(me, &to).inspect_err(|_| { let _ = std::fs::remove_file(&to); if had { let _ = std::fs::rename(old, &to); } })?;
    Ok(to)
}
fn works(p: &Path) -> bool { std::process::Command::new(p).arg("--cek").status().is_ok_and(|s| s.code() == Some(CHECK)) }

fn swap(me: &Path, new: &Path, old: &Path) -> std::io::Result<()> {
    if let Some(d) = old.parent() { std::fs::create_dir_all(d)?; }
    let _ = std::fs::remove_file(old);
    // Program yang sedang jalan tidak bisa ditimpa, tapi bisa dipindah.
    std::fs::rename(me, old)?;
    std::fs::rename(new, me).inspect_err(|_| { let _ = std::fs::rename(old, me); })
}
/// Ganti berkasnya lalu jalankan yang baru. Sesudah Ok, aplikasi ini harus segera ditutup.
pub fn apply() -> Result<(), String> {
    let me = me().ok_or("Lokasi aplikasi tidak diketahui")?;
    READY.store(false, Ordering::Relaxed);
    swap(&me, &fresh(&me), &old()).map_err(|e| format!("Pembaruan gagal, versi lama tetap dipakai: {e}"))?;
    std::process::Command::new(&me).arg("--tunggu").spawn().map(|_| ()).map_err(|e| format!("Sudah diperbarui, tapi harus dibuka sendiri: {e}"))
}
/// Saat dibuka: pasang pembaruan yang sudah menunggu. true = sudah diganti, proses ini selesai.
pub fn at_start() -> bool {
    let _ = std::fs::remove_file(old());
    let Some(me) = me() else { return false };
    let new = fresh(&me);
    if me.file_name().is_some_and(|n| n.eq_ignore_ascii_case("Kerjain-baru.exe")) {
        return settle(&me, &old()).and_then(|to| std::process::Command::new(to).arg("--tunggu").spawn()).is_ok();
    }
    if !new.exists() { return false; }
    if twin(&me, &new) {
        // Sisa pemasangan; mungkin masih terkunci sebentar oleh jendela sebelumnya.
        for _ in 0..10 { if std::fs::remove_file(&new).is_ok() { break; } std::thread::sleep(std::time::Duration::from_millis(200)); }
        return false;
    }
    works(&new) && apply().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ganti_dan_kembalikan() {
        let d = std::env::temp_dir().join(format!("kerjain-ganti-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let (me, new, old) = (d.join("a.exe"), d.join("b.exe"), d.join("x/c.exe"));
        std::fs::write(&me, "lama").unwrap();
        assert!(swap(&me, &new, &old).is_err());
        assert_eq!(std::fs::read_to_string(&me).unwrap(), "lama");
        std::fs::write(&new, "baru").unwrap();
        swap(&me, &new, &old).unwrap();
        assert_eq!(std::fs::read_to_string(&me).unwrap(), "baru");
        assert!(!new.exists() && old.exists());
        // Dibuka dari berkas barunya.
        let (baru, jadi) = (d.join("Kerjain-baru.exe"), d.join("Kerjain.exe"));
        std::fs::write(&baru, "v3").unwrap(); std::fs::write(&jadi, "v2").unwrap();
        assert_eq!(settle(&baru, &old).unwrap(), jadi);
        assert!(twin(&baru, &jadi) && std::fs::read_to_string(&old).unwrap() == "v2");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
