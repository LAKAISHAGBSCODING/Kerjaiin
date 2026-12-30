//! Warna, huruf, dan potongan tampilan yang dipakai di semua halaman. Gayanya sama dengan Rapiin.

use crate::data::{self, Id, Rgb, Tag};
use chrono::{Datelike, Duration, Months, NaiveDate};
pub use eframe::egui::{self, pos2, vec2, Align, Align2, Button, Color32, FontFamily, FontId, Layout, Margin, Rect, Response, RichText, Sense, Stroke, Ui};
pub use egui_phosphor::{fill as fi, regular as ic};
use std::sync::Arc;

static DARK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn is_dark() -> bool { DARK.load(std::sync::atomic::Ordering::Relaxed) }
/// Warna yang ikut tema: (terang, gelap).
fn duo(l: Rgb, d: Rgb) -> Color32 { rgb(if is_dark() { d } else { l }) }
pub fn ink() -> Color32 { duo([28, 28, 30], [242, 242, 247]) }
/// Teks isi yang panjang: sedikit lebih lembut dari `ink`.
pub fn soft_ink() -> Color32 { duo([72, 72, 78], [200, 200, 207]) }
pub fn muted() -> Color32 { duo([109, 109, 116], [161, 161, 170]) }
pub fn faint() -> Color32 { duo([174, 174, 184], [99, 99, 106]) }
pub fn accent() -> Color32 { duo([0, 113, 240], [64, 148, 255]) }
pub fn danger() -> Color32 { duo([214, 40, 32], [255, 105, 97]) }
pub fn green() -> Color32 { duo([30, 142, 65], [72, 199, 116]) }
pub const STAR: Color32 = Color32::from_rgb(255, 149, 0);
pub fn bg() -> Color32 { duo([242, 242, 247], [22, 22, 24]) }
pub fn side() -> Color32 { duo([249, 249, 251], [30, 30, 33]) }
/// Kartu, baris, dan jendela isian.
pub fn surface() -> Color32 { duo([255, 255, 255], [38, 38, 41]) }
/// Isian di atas kartu, dan titik kosong.
pub fn well() -> Color32 { duo([240, 240, 245], [54, 54, 58]) }
/// Baris yang sedang ditunjuk.
pub fn glow() -> Color32 { duo([246, 246, 250], [47, 47, 51]) }
pub fn fill() -> Color32 { duo([233, 233, 239], [58, 58, 62]) }
pub fn column() -> Color32 { duo([233, 233, 239], [30, 30, 33]) }
pub fn hover() -> Color32 { duo([221, 221, 229], [72, 72, 77]) }
pub fn line() -> Color32 { duo([229, 229, 234], [56, 56, 60]) }
pub fn pick() -> Color32 { duo([221, 236, 255], [24, 44, 76]) }

// ---------- Mode samar ----------
static SAMAR: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn samar_file() -> std::path::PathBuf { data::dir().join("samar") }
/// Mode samar hanya berlaku selama halaman Hari ini yang tampil.
static HOME: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
pub fn set_home(on: bool) { HOME.store(on, std::sync::atomic::Ordering::Relaxed); }
/// Tombolnya nyala atau tidak.
pub fn samar_on() -> bool { SAMAR.load(std::sync::atomic::Ordering::Relaxed) }
/// Yang sedang digambar harus disamarkan atau tidak.
pub fn is_samar() -> bool { samar_on() && HOME.load(std::sync::atomic::Ordering::Relaxed) }
/// Diingat di berkas sendiri, jadi tidak ikut berubah oleh Urungkan atau Pulihkan cadangan.
pub fn set_samar(on: bool) {
    SAMAR.store(on, std::sync::atomic::Ordering::Relaxed);
    if on { let _ = std::fs::create_dir_all(data::dir()).and_then(|_| std::fs::write(samar_file(), "")); } else { let _ = std::fs::remove_file(samar_file()); }
}
pub fn load_samar() { SAMAR.store(samar_file().exists(), std::sync::atomic::Ordering::Relaxed); }
fn dots(s: &str) -> String { s.split_whitespace().take(3).map(|w| "\u{2022}".repeat(w.chars().count().clamp(3, 8))).collect::<Vec<_>>().join(" ") }
/// Teks milik pengguna untuk ditampilkan: apa adanya, atau titik-titik saat Mode samar.
pub fn hid(s: &str) -> String { if is_samar() { dots(s) } else { s.into() } }
/// Nama akun sosmed dan judul konten paling ramai: titik-titik di semua halaman selama Mode samar nyala, bukan hanya di Hari ini.
pub fn acc_name(s: &str) -> String { if samar_on() { dots(s) } else { s.into() } }
/// Nama yang tetap bisa dibedakan saat Mode samar: "Akun 1", "Proyek 2".
pub fn label<T: data::HasId>(v: &[T], id: Id, kind: &str, name: &str) -> String {
    if is_samar() { format!("{kind} {}", v.iter().position(|x| x.id() == id).map_or(0, |i| i + 1)) } else { name.into() }
}
pub fn shown_acc(v: &[Tag]) -> Vec<Tag> { v.iter().map(|t| Tag { name: acc_name(&t.name), ..t.clone() }).collect() }
pub fn shown(v: &[Tag], kind: &str) -> Vec<Tag> { v.iter().map(|t| Tag { name: label(v, t.id, kind, &t.name), ..t.clone() }).collect() }

pub fn rgb(c: Rgb) -> Color32 { Color32::from_rgb(c[0], c[1], c[2]) }
pub fn bold_f(s: f32) -> FontId { FontId::new(s, FontFamily::Name("bold".into())) }
pub fn full(s: f32) -> FontId { FontId::new(s, FontFamily::Name("fill".into())) }
pub fn reg(s: f32) -> FontId { FontId::proportional(s) }
pub fn bold(t: impl Into<String>) -> RichText { RichText::new(t).family(FontFamily::Name("bold".into())) }
pub fn dim(t: impl Into<String>) -> RichText { RichText::new(t).size(13.0).color(muted()) }
pub fn tint(c: Color32, a: f32) -> Color32 {
    // Di tema gelap campurannya ditambah sedikit supaya warnanya tetap terasa.
    let (b, a) = (surface(), if is_dark() { a * 1.5 } else { a });
    let f = |x: u8, y: u8| (y as f32 + (x as f32 - y as f32) * a) as u8;
    Color32::from_rgb(f(c.r(), b.r()), f(c.g(), b.g()), f(c.b(), b.b()))
}
fn light_of(c: Color32) -> f32 { (c.r() as f32 * 0.299 + c.g() as f32 * 0.587 + c.b() as f32 * 0.114) / 255.0 }
/// Cukup tua untuk latar bertulisan putih.
pub fn strong(c: Color32) -> Color32 {
    let l = light_of(c);
    let k = if l > 0.42 { 0.42 / l } else { 1.0 };
    Color32::from_rgb((c.r() as f32 * k) as u8, (c.g() as f32 * k) as u8, (c.b() as f32 * k) as u8)
}
/// Teks berwarna yang tetap terbaca: lebih tua di tema terang, lebih muda di tema gelap.
pub fn deep(c: Color32) -> Color32 {
    if !is_dark() { return strong(c); }
    let l = light_of(c);
    let t = if l < 0.62 { (0.62 - l) / (1.0 - l) } else { 0.0 };
    let f = |x: u8| (x as f32 + (255.0 - x as f32) * t) as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

pub fn style(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::empty();
    let mut add = |k: &str, b: &'static [u8]| { f.font_data.insert(k.into(), Arc::new(egui::FontData::from_static(b))); };
    add("ui", include_bytes!("../assets/medium.ttf"));
    add("bold", include_bytes!("../assets/bold.ttf"));
    add("ph", include_bytes!("../assets/ikon.ttf"));
    add("phf", include_bytes!("../assets/ikon-isi.ttf"));
    add("panah", include_bytes!("../assets/panah.ttf"));
    f.font_data.insert("emoji".into(), Arc::new(egui::FontData { tweak: egui::FontTweak { scale: 0.81, ..Default::default() }, ..egui::FontData::from_static(include_bytes!("../assets/emoji.ttf")) }));
    let mut base = vec!["ph".to_string()];
    if let Ok(b) = std::fs::read("C:\\Windows\\Fonts\\segoeui.ttf") {
        f.font_data.insert("segoe".into(), Arc::new(egui::FontData::from_owned(b)));
        base.push("segoe".into());
    }
    base.extend(["emoji".to_string(), "panah".into()]);
    for (fam, k) in [(FontFamily::Proportional, "ui"), (FontFamily::Name("bold".into()), "bold"), (FontFamily::Monospace, "ui")] {
        let mut v = vec![k.to_string()];
        v.extend(base.clone());
        f.families.insert(fam, v);
    }
    f.families.insert(FontFamily::Name("fill".into()), vec!["phf".into()]);
    ctx.set_fonts(f);
    look(ctx);
}
/// 0 = terang, 1 = gelap, 2 = ikut Windows. Mengembalikan true kalau berganti.
pub fn set_theme(ctx: &egui::Context, mode: u8) -> bool {
    let dark = match mode { 1 => true, 2 => ctx.system_theme() == Some(egui::Theme::Dark), _ => false };
    if dark == is_dark() { return false; }
    DARK.store(dark, std::sync::atomic::Ordering::Relaxed);
    look(ctx);
    true
}
fn look(ctx: &egui::Context) {
    // Warnanya diatur sendiri, jadi cukup satu tema egui.
    ctx.set_theme(egui::Theme::Light);
    ctx.style_mut_of(egui::Theme::Light, |s| {
        use egui::TextStyle::*;
        s.text_styles = [(Heading, bold_f(21.0)), (Body, reg(14.5)), (egui::TextStyle::Button, reg(14.5)), (Small, reg(12.5)), (Monospace, reg(13.0))].into();
        s.spacing.item_spacing = vec2(8.0, 8.0);
        s.spacing.button_padding = vec2(13.0, 6.0);
        s.spacing.interact_size.y = 34.0;
        s.spacing.menu_margin = Margin::same(8);
        s.spacing.scroll = egui::style::ScrollStyle::thin();
        s.animation_time = 0.13;
        s.interaction.selectable_labels = false;
        let v = &mut s.visuals;
        v.text_cursor.blink = false; // Kursor berkedip membuat seluruh jendela digambar ulang terus.
        for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            (w.corner_radius, w.expansion, w.bg_stroke, w.weak_bg_fill, w.bg_fill) = (10.into(), 0.0, Stroke::NONE, fill(), fill());
        }
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, line());
        v.widgets.hovered.weak_bg_fill = hover();
        v.widgets.active.weak_bg_fill = duo([205, 205, 215], [84, 84, 90]);
        v.widgets.active.expansion = -1.5;
        v.window_corner_radius = 18.into();
        v.menu_corner_radius = 14.into();
        v.window_stroke = Stroke::new(1.0_f32, line());
        v.popup_shadow = egui::Shadow { offset: [0, 6], blur: 24, spread: 0, color: Color32::from_black_alpha(28) };
        v.window_shadow = v.popup_shadow;
        v.override_text_color = Some(ink());
        v.panel_fill = bg();
        v.window_fill = surface();
        v.extreme_bg_color = well();
        v.selection.bg_fill = duo([190, 219, 255], [36, 80, 140]);
        v.selection.stroke = Stroke::new(1.5_f32, accent());
    });
}

pub fn primary(t: impl Into<String>) -> Button<'static> { Button::new(bold(t).color(Color32::WHITE)).fill(strong(accent())) }
pub fn quiet(t: &str, c: Color32) -> Button<'static> { Button::new(RichText::new(t).color(c)).frame(false) }

/// Tombol ikon bulat kecil.
pub fn icon_btn(ui: &mut Ui, g: &str, tip: &str, c: Color32) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    if resp.hovered() { ui.painter().rect_filled(r, 10.0, fill()); }
    ui.painter().text(r.center(), Align2::CENTER_CENTER, g, reg(17.0), c);
    if tip.is_empty() { resp } else { resp.on_hover_text(tip) }
}
pub fn card() -> egui::Frame { egui::Frame::new().fill(surface()).corner_radius(16).inner_margin(Margin::symmetric(16, 12)) }
/// Kartu berisi baris-baris; tepinya ditangani tiap baris.
pub fn group() -> egui::Frame { egui::Frame::new().fill(surface()).corner_radius(14).inner_margin(Margin::symmetric(0, 2)) }

pub fn section(ui: &mut Ui, t: &str, c: Color32) {
    ui.add_space(8.0);
    ui.horizontal(|ui| { ui.spacing_mut().interact_size.y = 18.0; ui.add_space(6.0); ui.label(bold(t).size(13.5).color(c)); });
}
pub fn empty(ui: &mut Ui, g: &str, t: &str, sub: &str) {
    card().show(ui, |ui| ui.vertical_centered(|ui| {
        ui.set_width(ui.available_width());
        ui.add_space(14.0);
        ui.label(RichText::new(g).font(full(30.0)).color(faint()));
        ui.label(bold(t));
        if !sub.is_empty() { ui.label(dim(sub)); }
        ui.add_space(14.0);
    }));
}

pub fn field(ui: &mut Ui, s: &mut String, hint: &str, w: f32) -> Response {
    ui.add(egui::TextEdit::singleline(s).hint_text(RichText::new(hint).color(muted())).desired_width(w - 24.0).margin(Margin::symmetric(12, 9)))
}
pub fn area(ui: &mut Ui, s: &mut String, hint: &str, rows: usize) -> Response {
    ui.add(egui::TextEdit::multiline(s).hint_text(RichText::new(hint).color(muted())).desired_width(ui.available_width() - 24.0).desired_rows(rows).margin(Margin::symmetric(12, 9)))
}

pub fn paint_tick(p: &egui::Painter, c: egui::Pos2, on: bool, col: Color32) {
    if on {
        p.circle_filled(c, 11.0, col);
        let s = Stroke::new(2.0_f32, Color32::WHITE);
        p.line_segment([c + vec2(-4.5, 0.5), c + vec2(-1.2, 3.8)], s);
        p.line_segment([c + vec2(-1.2, 3.8), c + vec2(4.8, -3.6)], s);
    } else { p.circle(c, 10.5, surface(), Stroke::new(1.5_f32, duo([178, 178, 188], [120, 120, 128]))); }
}

/// Teks satu baris, dipotong dengan titik-titik kalau kepanjangan. Mengembalikan lebarnya.
pub fn line_text(p: &egui::Painter, at: egui::Pos2, t: &str, font: FontId, c: Color32, w: f32, strike: bool) -> f32 {
    let mut job = egui::text::LayoutJob::default();
    let line = if strike { Stroke::new(1.0_f32, c) } else { Stroke::NONE };
    job.append(&t.replace('\n', " "), 0.0, egui::TextFormat { font_id: font, color: c, strikethrough: line, ..Default::default() });
    job.wrap = egui::text::TextWrapping::truncate_at_width(w.max(10.0));
    let g = p.layout_job(job);
    let s = g.size();
    p.galley(at - vec2(0.0, s.y / 2.0), g, c);
    s.x
}

#[derive(Default)]
pub struct Row<'a> {
    pub title: &'a str,
    /// Keterangan kecil di bawah judul
    pub sub: Vec<(String, Color32)>,
    pub right: Option<(String, Color32)>,
    /// (sudah, warna centang)
    pub tick: Option<(bool, Color32)>,
    pub badge: Option<(&'a str, Color32)>,
    pub star: bool, pub strike: bool, pub last: bool,
}
pub struct Hit { pub tick: bool, pub open: bool }

/// Baris daftar ala iOS: centang atau ikon, judul, keterangan, dan garis pemisah.
pub fn row(ui: &mut Ui, key: impl std::hash::Hash, d: Row) -> Hit {
    let h = if d.sub.is_empty() { 46.0 } else { 58.0 };
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    let id = ui.id().with(key);
    if !ui.is_rect_visible(r) { return Hit { tick: false, open: false }; }
    let resp = ui.interact(r, id, Sense::click());
    let p = ui.painter().clone();
    if resp.hovered() { p.rect_filled(r.shrink2(vec2(4.0, 1.0)), 10.0, glow()); }
    let mut x = r.left() + 16.0;
    let mut tick = false;
    if let Some((on, c)) = d.tick {
        let t = ui.interact(Rect::from_center_size(pos2(x + 11.0, r.center().y), vec2(36.0, h)), id.with("centang"), Sense::click());
        tick = t.clicked();
        if t.hovered() && !on { p.circle_filled(pos2(x + 11.0, r.center().y), 14.0, tint(c, 0.18)); }
        paint_tick(&p, pos2(x + 11.0, r.center().y), on, c);
        x += 36.0;
    }
    if let Some((g, c)) = d.badge {
        let b = Rect::from_center_size(pos2(x + 15.0, r.center().y), vec2(30.0, 30.0));
        p.rect_filled(b, 8.0, c);
        p.text(b.center(), Align2::CENTER_CENTER, g, full(17.0), Color32::WHITE);
        x += 42.0;
    }
    let mut end = r.right() - 16.0;
    if let Some((t, c)) = &d.right { end = p.text(pos2(end, r.center().y), Align2::RIGHT_CENTER, t, reg(13.0), *c).left() - 10.0; }
    let y = if d.sub.is_empty() { r.center().y } else { r.center().y - 9.5 };
    let mut tx = x;
    if d.star { p.text(pos2(tx, y), Align2::LEFT_CENTER, fi::STAR, full(14.0), STAR); tx += 20.0; }
    let w = line_text(&p, pos2(tx, y), d.title, reg(14.5), if d.strike { muted() } else { ink() }, end - tx, d.strike);
    let mut sx = x;
    for (i, (t, c)) in d.sub.iter().enumerate() {
        if i > 0 { sx += line_text(&p, pos2(sx, y + 20.0), "  ·  ", reg(12.5), muted(), 40.0, false); }
        if end - sx < 24.0 { break; }
        sx += line_text(&p, pos2(sx, y + 20.0), t, reg(12.5), *c, end - sx, false);
    }
    if !d.last { p.hline(x..=r.right(), r.bottom(), Stroke::new(1.0_f32, line())); }
    let open = resp.clicked() && !tick;
    if w >= end - tx - 2.0 { resp.on_hover_text(d.title); }
    Hit { tick, open }
}

pub fn bar(ui: &mut Ui, w: f32, f: f32, c: Color32) {
    let (r, _) = ui.allocate_exact_size(vec2(w, 7.0), Sense::hover());
    ui.painter().rect_filled(r, 3.5, fill());
    if f > 0.0 { ui.painter().rect_filled(r.with_max_x(r.left() + (r.width() * f.min(1.0)).max(7.0)), 3.5, c); }
}

/// Nilai yang mendekati tujuannya dengan lembut.
fn soft(ui: &Ui, id: egui::Id, to: f32) -> f32 { ui.ctx().animate_value_with_time(id, to, 0.14) }

/// Tab geser: latar abu, pilihan aktif putih.
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, cur: &mut T, items: &[(T, &str)], w: f32) -> bool {
    let (r, _) = ui.allocate_exact_size(vec2(w, 36.0), Sense::hover());
    let w = (w - 6.0) / items.len() as f32;
    ui.painter().rect_filled(r, 11.0, fill());
    let id = ui.id().with(("tab", items[0].1));
    let at = items.iter().position(|x| x.0 == *cur).unwrap_or(0);
    let x = soft(ui, id.with("geser"), at as f32);
    let knob = Rect::from_min_size(r.min + vec2(3.0 + x * w, 3.0), vec2(w, 30.0));
    ui.painter().add(egui::Shadow { offset: [0, 2], blur: 6, spread: 0, color: Color32::from_black_alpha(26) }.as_shape(knob, 9.0));
    ui.painter().rect_filled(knob, 9.0, duo([255, 255, 255], [99, 99, 105]));
    let mut ch = false;
    for (i, (v, t)) in items.iter().enumerate() {
        let c = Rect::from_min_size(r.min + vec2(3.0 + i as f32 * w, 3.0), vec2(w, 30.0));
        if ui.interact(c, id.with(i), Sense::click()).clicked() && *cur != *v { *cur = *v; ch = true; }
        ui.painter().text(c.center(), Align2::CENTER_CENTER, t, if i == at { bold_f(13.5) } else { reg(13.5) }, ink());
    }
    ch
}

pub enum Tags { Edit(Tag), New }
/// Deretan pilihan bulat: "Semua" lalu tiap tag, ditutup tombol pensil untuk mengatur daftarnya.
pub fn chips(ui: &mut Ui, cur: &mut Option<Id>, tags: &[Tag]) -> Option<Tags> {
    let mut ask = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        let mut one = |ui: &mut Ui, v: Option<Id>, t: &str, c: Color32| {
            let on = *cur == v;
            let b = Button::new(RichText::new(t).size(13.5).color(if on { Color32::WHITE } else { ink() })).fill(if on { strong(c) } else { surface() }).corner_radius(17);
            let r = ui.add(b);
            if r.clicked() { *cur = if on { None } else { v }; }
            r
        };
        one(ui, None, "Semua", accent());
        for t in tags { if one(ui, Some(t.id), &t.name, rgb(t.color)).secondary_clicked() { ask = Some(Tags::Edit(t.clone())); } }
        ui.menu_button(RichText::new(ic::PENCIL_SIMPLE).size(15.0).color(muted()), |ui| {
            ui.set_width(220.0);
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.horizontal(|ui| { ui.add_space(10.0); ui.label(dim("Klik yang mau diubah")); });
            for t in tags { if menu_item(ui, Some(rgb(t.color)), &t.name, false) { ask = Some(Tags::Edit(t.clone())); } }
            if menu_item(ui, None, &format!("{}  Tambah", ic::PLUS), false) { ask = Some(Tags::New); }
        }).response.on_hover_text("Atur daftar ini");
    });
    ask
}

pub fn menu_item(ui: &mut Ui, dot: Option<Color32>, t: &str, on: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    if resp.hovered() { ui.painter().rect_filled(r, 9.0, bg()); }
    let mut x = r.left() + 10.0;
    if let Some(c) = dot { ui.painter().circle_filled(pos2(x + 5.0, r.center().y), 5.0, c); x += 19.0; }
    line_text(ui.painter(), pos2(x, r.center().y), t, reg(14.5), ink(), r.right() - x - 28.0, false);
    if on { ui.painter().text(pos2(r.right() - 10.0, r.center().y), Align2::RIGHT_CENTER, ic::CHECK, reg(16.0), accent()); }
    if resp.clicked() { ui.close_menu(); }
    resp.clicked()
}
fn drop_text(t: &str) -> RichText { RichText::new(format!("{t}  {}", ic::CARET_DOWN)) }

/// Pilih satu dari daftar; `none` = tulisan untuk tidak memilih.
pub fn choose(ui: &mut Ui, cur: &mut Option<Id>, tags: &[Tag], none: &str) {
    let now = data::get(tags, *cur);
    ui.menu_button(drop_text(now.map_or(none, |t| &t.name)), |ui| {
        ui.set_width(220.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        if menu_item(ui, None, none, cur.is_none()) { *cur = None; }
        for t in tags { if menu_item(ui, Some(rgb(t.color)), &t.name, *cur == Some(t.id)) { *cur = Some(t.id); } }
    });
}
pub fn choose_of<T: PartialEq + Copy>(ui: &mut Ui, cur: &mut T, items: &[(T, &str)]) {
    let now = items.iter().find(|x| x.0 == *cur).map_or("", |x| x.1);
    ui.menu_button(drop_text(now), |ui| {
        ui.set_width(180.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        for (v, t) in items { if menu_item(ui, None, t, v == cur) { *cur = *v; } }
    });
}

/// Pemilih tanggal: pilihan cepat dan kalender sebulan.
pub fn pick_date(ui: &mut Ui, cur: &mut Option<NaiveDate>, today: NaiveDate, none: &str) {
    let t = cur.map_or(none.to_string(), |d| data::near(d, today));
    ui.menu_button(RichText::new(format!("{}  {t}", ic::CALENDAR_BLANK)), |ui| {
        ui.set_width(252.0);
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let quick = [("Hari ini", Some(today)), ("Besok", Some(today + Duration::days(1))), ("Senin depan", Some(data::monday(today) + Duration::days(7))), (none, None)];
        for (n, d) in quick { if menu_item(ui, None, n, *cur == d) { *cur = d; } }
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(6.0);
        let id = ui.id().with("bulan");
        let mut m = ui.data(|d| d.get_temp::<NaiveDate>(id)).unwrap_or(cur.unwrap_or(today)).with_day(1).unwrap();
        ui.horizontal(|ui| {
            if icon_btn(ui, ic::CARET_LEFT, "Bulan sebelumnya", accent()).clicked() { m = m - Months::new(1); }
            let (r, _) = ui.allocate_exact_size(vec2(252.0 - 64.0, 32.0), Sense::hover());
            ui.painter().text(r.center(), Align2::CENTER_CENTER, format!("{} {}", data::BULAN[m.month0() as usize], m.year()), bold_f(14.5), ink());
            if icon_btn(ui, ic::CARET_RIGHT, "Bulan berikutnya", accent()).clicked() { m = m + Months::new(1); }
        });
        ui.data_mut(|d| d.insert_temp(id, m));
        let (r, _) = ui.allocate_exact_size(vec2(252.0, 22.0), Sense::hover());
        for (i, h) in data::HARI.iter().enumerate() { ui.painter().text(r.min + vec2(18.0 + i as f32 * 36.0, 11.0), Align2::CENTER_CENTER, &h[..1], reg(12.0), muted()); }
        let first = data::monday(m);
        let (g, _) = ui.allocate_exact_size(vec2(252.0, 6.0 * 32.0), Sense::hover());
        for k in 0..42 {
            let d = first + Duration::days(k);
            if d.month() != m.month() { continue; }
            let c = Rect::from_min_size(g.min + vec2((k % 7) as f32 * 36.0, (k / 7) as f32 * 32.0), vec2(36.0, 32.0));
            let resp = ui.interact(c, id.with(k), Sense::click());
            let on = *cur == Some(d);
            if on { ui.painter().circle_filled(c.center(), 15.0, accent()); } else if resp.hovered() { ui.painter().circle_filled(c.center(), 15.0, fill()); }
            ui.painter().text(c.center(), Align2::CENTER_CENTER, d.day(), if d == today { bold_f(14.0) } else { reg(14.0) }, if on { Color32::WHITE } else if d == today { accent() } else { ink() });
            if resp.clicked() { *cur = Some(d); ui.close_menu(); }
        }
    });
}

pub fn pick_color(ui: &mut Ui, cur: &mut Rgb) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for c in data::COLORS {
            let (r, resp) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
            if *cur == c { ui.painter().circle_stroke(r.center(), 14.0, Stroke::new(2.0_f32, rgb(c))); }
            ui.painter().circle_filled(r.center(), 10.5, rgb(c));
            if resp.clicked() { *cur = c; }
        }
    });
}
/// Baris isian: label di kiri, isinya di kanan.
pub fn form(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(96.0, 34.0), Sense::hover());
        ui.painter().text(r.left_center(), Align2::LEFT_CENTER, label, reg(13.5), muted());
        add(ui);
    });
}

pub fn drag_area(ui: &Ui, r: Rect, id: &str) {
    let resp = ui.interact(r, ui.id().with(id), Sense::click_and_drag());
    if resp.double_clicked() {
        let m = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!m));
    } else if resp.drag_started_by(egui::PointerButton::Primary) { ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag); }
}
pub fn window_buttons(ui: &mut Ui) {
    use egui::ViewportCommand as V;
    let max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
    let focus = ui.input(|i| i.viewport().focused.unwrap_or(true));
    let (all, _) = ui.allocate_exact_size(vec2(72.0, 26.0), Sense::hover());
    let near = ui.rect_contains_pointer(all);
    for (i, (c, g, tip, cmd)) in [
        (Color32::from_rgb(255, 95, 87), ic::X, "Tutup", V::Close), (Color32::from_rgb(254, 188, 46), ic::MINUS, "Kecilkan", V::Minimized(true)),
        (Color32::from_rgb(40, 200, 64), if max { ic::ARROWS_IN_SIMPLE } else { ic::ARROWS_OUT_SIMPLE }, if max { "Kembalikan ukuran" } else { "Penuhi layar" }, V::Maximized(!max)),
    ].into_iter().enumerate() {
        let r = Rect::from_min_size(all.min + vec2(i as f32 * 24.0, 0.0), vec2(24.0, 26.0));
        let resp = ui.interact(r, ui.id().with(tip), Sense::click()).on_hover_text(tip);
        ui.painter().circle_filled(r.center(), 7.5, if focus || near { c } else { duo([209, 209, 214], [84, 84, 90]) });
        if near { ui.painter().text(r.center(), Align2::CENTER_CENTER, g, reg(10.0), Color32::from_black_alpha(170)); }
        if resp.clicked() { ui.ctx().send_viewport_cmd(cmd); }
    }
}
/// Tepi jendela untuk mengubah ukuran, pengganti bingkai bawaan.
pub fn resize_edges(ctx: &egui::Context) {
    use egui::{viewport::ResizeDirection as D, CursorIcon as C};
    if ctx.input(|i| i.viewport().maximized.unwrap_or(false)) { return; }
    let r = ctx.screen_rect();
    ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, "tepi".into())).rect_stroke(r, 8.0, Stroke::new(1.0_f32, if is_dark() { Color32::from_white_alpha(30) } else { Color32::from_black_alpha(36) }), egui::StrokeKind::Inside);
    let Some(p) = ctx.input(|i| i.pointer.latest_pos()) else { return };
    let (e, k) = (5.0, 12.0);
    let (w, a, n, s) = (p.x < r.left() + e, p.x > r.right() - e, p.y < r.top() + e, p.y > r.bottom() - e);
    if !(w || a || n || s) || ctx.input(|i| i.pointer.primary_down() && !i.pointer.primary_pressed()) { return; }
    let (w, a, n, s) = (w || p.x < r.left() + k, a || p.x > r.right() - k, n || p.y < r.top() + k, s || p.y > r.bottom() - k);
    let (d, c) = match (n, s, w, a) {
        (true, _, true, _) => (D::NorthWest, C::ResizeNwSe), (true, _, _, true) => (D::NorthEast, C::ResizeNeSw),
        (_, true, true, _) => (D::SouthWest, C::ResizeNeSw), (_, true, _, true) => (D::SouthEast, C::ResizeNwSe),
        (true, ..) => (D::North, C::ResizeVertical), (_, true, ..) => (D::South, C::ResizeVertical),
        (_, _, true, _) => (D::West, C::ResizeHorizontal), _ => (D::East, C::ResizeHorizontal),
    };
    ctx.set_cursor_icon(c);
    if ctx.input(|i| i.pointer.primary_pressed()) { ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(d)); }
}

#[cfg(test)]
mod tests {
    #[test]
    fn samar_tidak_membocorkan_huruf() {
        let s = super::dots("CubeKu Open 2027 rahasia\nbaris dua");
        assert!(s.chars().all(|c| c == '\u{2022}' || c == ' '), "{s}");
        assert_eq!(s.split(' ').count(), 3);
    }
}
