//! Warna, huruf, dan potongan tampilan yang dipakai di semua halaman. Gayanya sama dengan Rapiin.

use crate::data::{self, Id, Rgb, Tag};
use chrono::{Datelike, Duration, Months, NaiveDate};
pub use eframe::egui::{self, pos2, vec2, Align, Align2, Button, Color32, FontFamily, FontId, Layout, Margin, Rect, Response, RichText, Sense, Stroke, Ui};
pub use egui_phosphor::{fill as fi, regular as ic};
use std::sync::Arc;

pub const INK: Color32 = Color32::from_rgb(28, 28, 30);
pub const MUTED: Color32 = Color32::from_rgb(109, 109, 116);
pub const ACCENT: Color32 = Color32::from_rgb(0, 113, 240);
pub const DANGER: Color32 = Color32::from_rgb(214, 40, 32);
pub const GREEN: Color32 = Color32::from_rgb(30, 142, 65);
pub const STAR: Color32 = Color32::from_rgb(255, 149, 0);
pub const BG: Color32 = Color32::from_rgb(242, 242, 247);
pub const SIDE: Color32 = Color32::from_rgb(249, 249, 251);
pub const FILL: Color32 = Color32::from_rgb(233, 233, 239);
pub const HOVER: Color32 = Color32::from_rgb(221, 221, 229);
pub const LINE: Color32 = Color32::from_rgb(229, 229, 234);
pub const PICK: Color32 = Color32::from_rgb(221, 236, 255);

pub fn rgb(c: Rgb) -> Color32 { Color32::from_rgb(c[0], c[1], c[2]) }
pub fn bold_f(s: f32) -> FontId { FontId::new(s, FontFamily::Name("bold".into())) }
pub fn full(s: f32) -> FontId { FontId::new(s, FontFamily::Name("fill".into())) }
pub fn reg(s: f32) -> FontId { FontId::proportional(s) }
pub fn bold(t: impl Into<String>) -> RichText { RichText::new(t).family(FontFamily::Name("bold".into())) }
pub fn dim(t: impl Into<String>) -> RichText { RichText::new(t).size(13.0).color(MUTED) }
pub fn tint(c: Color32, a: f32) -> Color32 {
    let f = |x: u8| (255.0 + (x as f32 - 255.0) * a) as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}
/// Versi lebih tua supaya teks berwarna tetap terbaca di latar terang.
pub fn deep(c: Color32) -> Color32 {
    let l = (c.r() as f32 * 0.299 + c.g() as f32 * 0.587 + c.b() as f32 * 0.114) / 255.0;
    let k = if l > 0.42 { 0.42 / l } else { 1.0 };
    Color32::from_rgb((c.r() as f32 * k) as u8, (c.g() as f32 * k) as u8, (c.b() as f32 * k) as u8)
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
            (w.corner_radius, w.expansion, w.bg_stroke, w.weak_bg_fill, w.bg_fill) = (10.into(), 0.0, Stroke::NONE, FILL, FILL);
        }
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
        v.widgets.hovered.weak_bg_fill = HOVER;
        v.widgets.active.weak_bg_fill = Color32::from_rgb(205, 205, 215);
        v.widgets.active.expansion = -1.5;
        v.window_corner_radius = 18.into();
        v.menu_corner_radius = 14.into();
        v.window_stroke = Stroke::new(1.0_f32, LINE);
        v.popup_shadow = egui::Shadow { offset: [0, 6], blur: 24, spread: 0, color: Color32::from_black_alpha(28) };
        v.window_shadow = v.popup_shadow;
        v.override_text_color = Some(INK);
        v.panel_fill = BG;
        v.window_fill = Color32::WHITE;
        v.extreme_bg_color = Color32::from_rgb(240, 240, 245);
        v.selection.bg_fill = Color32::from_rgb(190, 219, 255);
        v.selection.stroke = Stroke::new(1.5_f32, ACCENT);
    });
}

pub fn primary(t: impl Into<String>) -> Button<'static> { Button::new(bold(t).color(Color32::WHITE)).fill(ACCENT) }
pub fn quiet(t: &str, c: Color32) -> Button<'static> { Button::new(RichText::new(t).color(c)).frame(false) }

/// Tombol ikon bulat kecil.
pub fn icon_btn(ui: &mut Ui, g: &str, tip: &str, c: Color32) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    if resp.hovered() { ui.painter().rect_filled(r, 10.0, FILL); }
    ui.painter().text(r.center(), Align2::CENTER_CENTER, g, reg(17.0), c);
    if tip.is_empty() { resp } else { resp.on_hover_text(tip) }
}
pub fn card() -> egui::Frame { egui::Frame::new().fill(Color32::WHITE).corner_radius(16).inner_margin(Margin::symmetric(16, 12)) }
/// Kartu berisi baris-baris; tepinya ditangani tiap baris.
pub fn group() -> egui::Frame { egui::Frame::new().fill(Color32::WHITE).corner_radius(14).inner_margin(Margin::symmetric(0, 2)) }

pub fn section(ui: &mut Ui, t: &str, c: Color32) {
    ui.add_space(8.0);
    ui.horizontal(|ui| { ui.spacing_mut().interact_size.y = 18.0; ui.add_space(6.0); ui.label(bold(t).size(13.5).color(c)); });
}
pub fn empty(ui: &mut Ui, g: &str, t: &str, sub: &str) {
    card().show(ui, |ui| ui.vertical_centered(|ui| {
        ui.set_width(ui.available_width());
        ui.add_space(14.0);
        ui.label(RichText::new(g).font(full(30.0)).color(Color32::from_rgb(174, 174, 184)));
        ui.label(bold(t));
        if !sub.is_empty() { ui.label(dim(sub)); }
        ui.add_space(14.0);
    }));
}

pub fn field(ui: &mut Ui, s: &mut String, hint: &str, w: f32) -> Response {
    ui.add(egui::TextEdit::singleline(s).hint_text(RichText::new(hint).color(Color32::from_rgb(142, 142, 150))).desired_width(w - 24.0).margin(Margin::symmetric(12, 9)))
}
pub fn area(ui: &mut Ui, s: &mut String, hint: &str, rows: usize) -> Response {
    ui.add(egui::TextEdit::multiline(s).hint_text(RichText::new(hint).color(Color32::from_rgb(142, 142, 150))).desired_width(ui.available_width() - 24.0).desired_rows(rows).margin(Margin::symmetric(12, 9)))
}

pub fn paint_tick(p: &egui::Painter, c: egui::Pos2, on: bool, col: Color32) {
    if on {
        p.circle_filled(c, 11.0, col);
        let s = Stroke::new(2.0_f32, Color32::WHITE);
        p.line_segment([c + vec2(-4.5, 0.5), c + vec2(-1.2, 3.8)], s);
        p.line_segment([c + vec2(-1.2, 3.8), c + vec2(4.8, -3.6)], s);
    } else { p.circle(c, 10.5, Color32::WHITE, Stroke::new(1.5_f32, Color32::from_rgb(178, 178, 188))); }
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
    let resp = ui.interact(r, id, Sense::click());
    let p = ui.painter().clone();
    if resp.hovered() { p.rect_filled(r.shrink2(vec2(4.0, 1.0)), 10.0, Color32::from_rgb(246, 246, 250)); }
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
    let w = line_text(&p, pos2(tx, y), d.title, reg(14.5), if d.strike { MUTED } else { INK }, end - tx, d.strike);
    let mut sx = x;
    for (i, (t, c)) in d.sub.iter().enumerate() {
        if i > 0 { sx += line_text(&p, pos2(sx, y + 20.0), "  ·  ", reg(12.5), MUTED, 40.0, false); }
        if end - sx < 24.0 { break; }
        sx += line_text(&p, pos2(sx, y + 20.0), t, reg(12.5), *c, end - sx, false);
    }
    if !d.last { p.hline(x..=r.right(), r.bottom(), Stroke::new(1.0_f32, LINE)); }
    let open = resp.clicked() && !tick;
    if w >= end - tx - 2.0 { resp.on_hover_text(d.title); }
    Hit { tick, open }
}

pub fn bar(ui: &mut Ui, w: f32, f: f32, c: Color32) {
    let (r, _) = ui.allocate_exact_size(vec2(w, 7.0), Sense::hover());
    ui.painter().rect_filled(r, 3.5, FILL);
    if f > 0.0 { ui.painter().rect_filled(r.with_max_x(r.left() + (r.width() * f.min(1.0)).max(7.0)), 3.5, c); }
}

/// Nilai yang mendekati tujuannya dengan lembut.
fn soft(ui: &Ui, id: egui::Id, to: f32) -> f32 { ui.ctx().animate_value_with_time(id, to, 0.14) }

/// Tab geser: latar abu, pilihan aktif putih.
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, cur: &mut T, items: &[(T, &str)], w: f32) -> bool {
    let (r, _) = ui.allocate_exact_size(vec2(w, 36.0), Sense::hover());
    let w = (w - 6.0) / items.len() as f32;
    ui.painter().rect_filled(r, 11.0, FILL);
    let id = ui.id().with(("tab", items[0].1));
    let at = items.iter().position(|x| x.0 == *cur).unwrap_or(0);
    let x = soft(ui, id.with("geser"), at as f32);
    let knob = Rect::from_min_size(r.min + vec2(3.0 + x * w, 3.0), vec2(w, 30.0));
    ui.painter().add(egui::Shadow { offset: [0, 2], blur: 6, spread: 0, color: Color32::from_black_alpha(26) }.as_shape(knob, 9.0));
    ui.painter().rect_filled(knob, 9.0, Color32::WHITE);
    let mut ch = false;
    for (i, (v, t)) in items.iter().enumerate() {
        let c = Rect::from_min_size(r.min + vec2(3.0 + i as f32 * w, 3.0), vec2(w, 30.0));
        if ui.interact(c, id.with(i), Sense::click()).clicked() && *cur != *v { *cur = *v; ch = true; }
        ui.painter().text(c.center(), Align2::CENTER_CENTER, t, if i == at { bold_f(13.5) } else { reg(13.5) }, INK);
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
            let b = Button::new(RichText::new(t).size(13.5).color(if on { Color32::WHITE } else { INK })).fill(if on { deep(c) } else { Color32::WHITE }).corner_radius(17);
            let r = ui.add(b);
            if r.clicked() { *cur = if on { None } else { v }; }
            r
        };
        one(ui, None, "Semua", ACCENT);
        for t in tags { if one(ui, Some(t.id), &t.name, rgb(t.color)).secondary_clicked() { ask = Some(Tags::Edit(t.clone())); } }
        ui.menu_button(RichText::new(ic::PENCIL_SIMPLE).size(15.0).color(MUTED), |ui| {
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
    if resp.hovered() { ui.painter().rect_filled(r, 9.0, BG); }
    let mut x = r.left() + 10.0;
    if let Some(c) = dot { ui.painter().circle_filled(pos2(x + 5.0, r.center().y), 5.0, c); x += 19.0; }
    line_text(ui.painter(), pos2(x, r.center().y), t, reg(14.5), INK, r.right() - x - 28.0, false);
    if on { ui.painter().text(pos2(r.right() - 10.0, r.center().y), Align2::RIGHT_CENTER, ic::CHECK, reg(16.0), ACCENT); }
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
            if icon_btn(ui, ic::CARET_LEFT, "Bulan sebelumnya", ACCENT).clicked() { m = m - Months::new(1); }
            let (r, _) = ui.allocate_exact_size(vec2(252.0 - 64.0, 32.0), Sense::hover());
            ui.painter().text(r.center(), Align2::CENTER_CENTER, format!("{} {}", data::BULAN[m.month0() as usize], m.year()), bold_f(14.5), INK);
            if icon_btn(ui, ic::CARET_RIGHT, "Bulan berikutnya", ACCENT).clicked() { m = m + Months::new(1); }
        });
        ui.data_mut(|d| d.insert_temp(id, m));
        let (r, _) = ui.allocate_exact_size(vec2(252.0, 22.0), Sense::hover());
        for (i, h) in data::HARI.iter().enumerate() { ui.painter().text(r.min + vec2(18.0 + i as f32 * 36.0, 11.0), Align2::CENTER_CENTER, &h[..1], reg(12.0), MUTED); }
        let first = data::monday(m);
        let (g, _) = ui.allocate_exact_size(vec2(252.0, 6.0 * 32.0), Sense::hover());
        for k in 0..42 {
            let d = first + Duration::days(k);
            if d.month() != m.month() { continue; }
            let c = Rect::from_min_size(g.min + vec2((k % 7) as f32 * 36.0, (k / 7) as f32 * 32.0), vec2(36.0, 32.0));
            let resp = ui.interact(c, id.with(k), Sense::click());
            let on = *cur == Some(d);
            if on { ui.painter().circle_filled(c.center(), 15.0, ACCENT); } else if resp.hovered() { ui.painter().circle_filled(c.center(), 15.0, FILL); }
            ui.painter().text(c.center(), Align2::CENTER_CENTER, d.day(), if d == today { bold_f(14.0) } else { reg(14.0) }, if on { Color32::WHITE } else if d == today { ACCENT } else { INK });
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
        ui.painter().text(r.left_center(), Align2::LEFT_CENTER, label, reg(13.5), MUTED);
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
        ui.painter().circle_filled(r.center(), 7.5, if focus || near { c } else { Color32::from_rgb(209, 209, 214) });
        if near { ui.painter().text(r.center(), Align2::CENTER_CENTER, g, reg(10.0), Color32::from_black_alpha(170)); }
        if resp.clicked() { ui.ctx().send_viewport_cmd(cmd); }
    }
}
/// Tepi jendela untuk mengubah ukuran, pengganti bingkai bawaan.
pub fn resize_edges(ctx: &egui::Context) {
    use egui::{viewport::ResizeDirection as D, CursorIcon as C};
    if ctx.input(|i| i.viewport().maximized.unwrap_or(false)) { return; }
    let r = ctx.screen_rect();
    ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, "tepi".into())).rect_stroke(r, 8.0, Stroke::new(1.0_f32, Color32::from_black_alpha(36)), egui::StrokeKind::Inside);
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
