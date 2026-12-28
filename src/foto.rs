//! Foto profil: diterima dari halaman yang login atau dipilih sendiri, disimpan kecil di folder data.

use crate::{data, kit::*};
use std::collections::HashMap;
use std::path::PathBuf;

const SIZE: u32 = 128;
fn dir() -> PathBuf { data::dir().join("foto") }
/// Nama berkas hanya huruf, angka, dan tanda hubung.
fn path(name: &str) -> PathBuf { dir().join(format!("{}.png", name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect::<String>())) }

fn square(b: &[u8]) -> Option<image::RgbaImage> {
    let mut r = image::ImageReader::new(std::io::Cursor::new(b)).with_guessed_format().ok()?;
    let mut l = image::Limits::default();
    (l.max_image_width, l.max_image_height, l.max_alloc) = (Some(12_000), Some(12_000), Some(600 << 20));
    r.limits(l);
    let i = r.decode().ok()?;
    let s = i.width().min(i.height());
    Some(i.crop_imm((i.width() - s) / 2, (i.height() - s) / 2, s, s).resize_exact(SIZE, SIZE, image::imageops::FilterType::Triangle).to_rgba8())
}
fn unbase64(s: &str) -> Option<Vec<u8>> {
    let (mut out, mut acc, mut n) = (Vec::with_capacity(s.len() * 3 / 4), 0u32, 0);
    for c in s.bytes().filter(|c| *c != b'=') {
        let v = match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' => 62, b'/' => 63, _ => return None };
        acc = acc << 6 | v as u32;
        n += 6;
        if n >= 8 { n -= 8; out.push((acc >> n) as u8); acc &= (1 << n) - 1; }
    }
    Some(out)
}

#[derive(serde::Deserialize)]
struct Msg { user: String, photo: String }
/// Pesan dari halaman web dianggap tidak tepercaya: ukuran, nama, dan gambarnya diperiksa.
pub fn read(msg: &str) -> Option<(String, Option<Vec<u8>>)> {
    if msg.len() > 400_000 { return None; }
    let m: Msg = serde_json::from_str(msg).ok()?;
    let ok = !m.user.is_empty() && m.user.len() <= 40 && m.user.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_');
    Some((if ok { m.user } else { String::new() }, m.photo.strip_prefix("data:image/png;base64,").and_then(unbase64)))
}

#[derive(Default)]
pub struct Photos { tex: HashMap<String, Option<egui::TextureHandle>> }
impl Photos {
    pub fn put(&mut self, name: &str, bytes: &[u8]) -> bool {
        let Some(i) = square(bytes) else { return false };
        let mut b = vec![];
        if i.write_to(&mut std::io::Cursor::new(&mut b), image::ImageFormat::Png).is_err() { return false; }
        // Foto yang sama tidak perlu ditulis ulang tiap kali halamannya dibuka.
        if std::fs::read(path(name)).is_ok_and(|old| old == b) { return true; }
        let ok = std::fs::create_dir_all(dir()).and_then(|_| std::fs::write(path(name), b)).is_ok();
        self.tex.remove(name);
        ok
    }
    fn get(&mut self, ctx: &egui::Context, name: &str) -> Option<egui::TextureId> {
        self.tex.entry(name.into()).or_insert_with(|| {
            let i = square(&std::fs::read(path(name)).ok()?)?;
            let c = egui::ColorImage::from_rgba_unmultiplied([SIZE as usize; 2], &i);
            Some(ctx.load_texture(name, c, egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR }))
        }).as_ref().map(|t| t.id())
    }
    /// Gambar foto bulat dari nama pertama yang punya foto; false kalau tidak ada.
    pub fn paint(&mut self, ui: &Ui, r: Rect, names: &[&str]) -> bool {
        if is_samar() { return false; }
        let Some(t) = names.iter().filter(|n| !n.is_empty()).find_map(|n| self.get(ui.ctx(), n)) else { return false };
        let round = (r.width() / 2.0) as u8;
        ui.painter().rect_filled(r, round, Color32::WHITE);
        egui::Image::new((t, r.size())).corner_radius(round).paint_at(ui, r);
        ui.painter().circle_stroke(r.center(), r.width() / 2.0, Stroke::new(1.0_f32, Color32::from_black_alpha(24)));
        true
    }
}
/// Hapus foto yang akunnya sudah tidak ada.
pub fn clean(keep: &[String]) {
    for e in std::fs::read_dir(dir()).into_iter().flatten().flatten() {
        let n = e.file_name().to_string_lossy().trim_end_matches(".png").to_string();
        if !keep.contains(&n) { let _ = std::fs::remove_file(e.path()); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pesan_dari_halaman() {
        assert_eq!(unbase64("aGFsbw==").unwrap(), b"halo");
        assert_eq!(unbase64("aGFsb3M=").unwrap(), b"halos");
        assert!(unbase64("a b").is_none());
        assert_eq!(read(r#"{"user":"contoh.x","photo":""}"#), Some(("contoh.x".into(), None)));
        assert_eq!(read(r#"{"user":"../jahat","photo":"data:image/png;base64,aGFsbw=="}"#), Some((String::new(), Some(b"halo".to_vec()))));
        assert!(read("bukan json").is_none());
        assert!(square(b"bukan gambar").is_none());
        assert!(path("../../x/y").ends_with("foto/xy.png"));
        let mut b = vec![];
        image::RgbaImage::new(300, 200).write_to(&mut std::io::Cursor::new(&mut b), image::ImageFormat::Png).unwrap();
        assert_eq!(square(&b).unwrap().dimensions(), (128, 128));
    }
}
