//! Halaman Sheet: Google Sheets di dalam jendela, dengan file yang sering dipakai sebagai kotak dan tab.

use crate::{data::*, edit::Edit, kit::*, pages::Act, ui::App, web, win};

/// Nomor halaman untuk daftar file Google Sheets; tidak akan bentrok dengan nomor data.
const HOME: Id = Id::MAX - 2;
const PROFILE: &str = "sheet";
const ALL: &str = "https://docs.google.com/spreadsheets/u/0/";
const HOME_TAB: &str = "Google Sheets";

/// (akun, id file) dari link Google Sheets; None kalau bukan.
fn parts(url: &str) -> Option<(Option<&str>, &str)> {
    let u = url.trim();
    let u = u.strip_prefix("https://").or_else(|| u.strip_prefix("http://")).unwrap_or(u);
    let p = u.strip_prefix("docs.google.com/spreadsheets/")?.split(['?', '#']).next()?;
    let (user, p) = match p.strip_prefix("u/") { Some(r) => { let (n, r) = r.split_once('/')?; (Some(n), r) } None => (None, p) };
    let id = p.strip_prefix("d/")?.split('/').next()?;
    let ok = id.len() >= 20 && id.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c)) && user.is_none_or(|n| !n.is_empty() && n.len() <= 2 && n.chars().all(|c| c.is_ascii_digit()));
    ok.then_some((user, id))
}
/// Rapikan link sheet. Lembar yang sedang dibuka (gid) ikut disimpan.
pub fn link(url: &str) -> Option<String> {
    let (user, id) = parts(url)?;
    let user = user.map_or(String::new(), |n| format!("u/{n}/"));
    let gid = url.split_once("gid=").map(|x| x.1.chars().take_while(|c| c.is_ascii_digit()).collect::<String>()).filter(|g| !g.is_empty()).map_or(String::new(), |g| format!("#gid={g}"));
    Some(format!("https://docs.google.com/spreadsheets/{user}d/{id}/edit{gid}"))
}
fn same(a: &str, b: &str) -> bool { matches!((parts(a), parts(b)), (Some(a), Some(b)) if a.1 == b.1) }
/// Nama file dari judul halaman; kosong kalau judulnya belum termuat.
fn title(t: &str) -> String {
    let Some(t) = [" - Google Sheets", " - Google Spreadsheet", " – Google Sheets"].iter().find_map(|s| t.trim().strip_suffix(s)) else { return String::new() };
    t.trim().chars().take(80).collect()
}
/// Google menolak login dari halaman yang ditanam di aplikasi.
fn refused(url: &str) -> bool { url.starts_with("https://accounts.google.com/") && url.split(['?', '#']).next().is_some_and(|u| u.contains("/rejected")) }

impl App {
    fn sheet_url(&self, id: Id) -> String { get(&self.d.sheets, Some(id)).map_or(ALL.into(), |p| p.url.clone()) }
    fn sheet_outside(&mut self, url: &str) { if let Err(e) = win::open_site(PROFILE, url) { self.warn = Some(e); } }
    fn sheet_open(&mut self, id: Id) {
        let url = self.sheet_url(id);
        // Kalau di tab itu sudah pindah ke file lain, kembalikan ke file yang disimpan.
        let moved = id != HOME && web::has(id) && web::here(id).is_some_and(|h| parts(&h.0).is_some() && !same(&h.0, &url));
        web::open(id, PROFILE, &url, moved);
    }
    fn sheet_go(&mut self, to: Option<Id>) {
        if let (Some(id), true) = (to, self.d.sheet_window) { let u = self.sheet_url(id); self.sheet = None; return self.sheet_outside(&u); }
        self.sheet = to;
        if let Some(id) = to { self.sheet_open(id); }
    }
    /// Menu kiri disembunyikan supaya tabelnya lebih lebar.
    pub fn sheet_wide(&self) -> bool { self.wide && self.page == crate::ui::Page::Sheet && self.sheet.is_some() }

    pub fn sheet_page(&mut self, ui: &mut Ui, acts: &mut Vec<Act>) {
        if self.sheet.is_some_and(|i| i != HOME && get(&self.d.sheets, Some(i)).is_none()) { self.sheet = None; }
        let Some(id) = self.sheet else { return self.sheet_grid(ui, acts) };
        if !web::has(id) { self.sheet_open(id); }
        let here = web::here(id);
        // File yang ditambah lewat link diberi nama sesuai judulnya.
        if let (Some((u, t)), Some(p)) = (&here, self.d.sheets.iter_mut().find(|p| p.id == id && p.title.is_empty())) { if same(u, &p.url) { p.title = title(t); } }
        let fresh = here.as_ref().and_then(|h| link(&h.0)).filter(|u| !self.d.sheets.iter().any(|p| same(&p.url, u)));
        let (mut outside, mut to) = (false, None);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            if self.sheet_wide() { window_buttons(ui); ui.add_space(4.0); }
            if icon_btn(ui, ic::ARROW_LEFT, "", ink()).clicked() { web::back(id); }
            if icon_btn(ui, ic::ARROW_CLOCKWISE, "", ink()).clicked() { web::reload(id); }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icon_btn(ui, ic::ARROW_SQUARE_OUT, "", muted()).clicked() { outside = true; }
                if icon_btn(ui, ic::SIDEBAR_SIMPLE, "", if self.wide { muted() } else { accent() }).clicked() { self.wide ^= true; }
                if is_dark() && here.as_ref().is_some_and(|h| h.0.starts_with("https://docs.google.com/spreadsheets")) {
                    let l = self.d.sheet_light;
                    if icon_btn(ui, if l { ic::MOON } else { ic::SUN }, "", muted()).on_hover_text(if l { "Gelapkan sheet" } else { "Pakai warna asli" }).clicked() {
                        self.d.sheet_light = !l;
                        web::exec(id, &format!("window.__kjTerang&&window.__kjTerang({})", !l));
                        for p in &self.d.sheets { if p.id != id && web::has(p.id) { web::exec(p.id, &format!("window.__kjTerang&&window.__kjTerang({})", !l)); } }
                    }
                }
                if let Some(u) = &fresh {
                    if ui.add(primary(format!("{}  Sematkan", ic::PUSH_PIN))).clicked() {
                        let new = self.d.id();
                        self.d.sheets.push(Pin { id: new, title: title(here.as_ref().map_or("", |h| &h.1)), url: u.clone() });
                        // Halamannya sudah terbuka, jadi cukup dipindah ke tab barunya.
                        if id == HOME { web::rename(id, new); }
                        to = Some(Some(new));
                    }
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| egui::ScrollArea::horizontal().id_salt("tab-sheet").auto_shrink([false, true]).show(ui, |ui| ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if self.claude_tab(ui, "Semua sheet", false, false).0 { to = Some(None); }
                    if self.claude_tab(ui, HOME_TAB, id == HOME, false).0 { to = Some(Some(HOME)); }
                    for p in &self.d.sheets {
                        let (hit, pen) = self.claude_tab(ui, &label(&self.d.sheets, p.id, "Sheet", &p.title), id == p.id, false);
                        if pen { acts.push(Act::Edit(Edit::Sheet(p.clone()))); } else if hit { to = Some(Some(p.id)); }
                    }
                })));
            });
        });
        if let Some(v) = to { self.sheet_go(v); }
        let Some(id) = self.sheet else { return };
        if here.as_ref().is_some_and(|h| refused(&h.0)) {
            let mut go = false;
            egui::Frame::new().fill(tint(STAR, 0.14)).corner_radius(12).inner_margin(Margin::symmetric(14, 6)).show(ui, |ui| ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    go = ui.add(primary("Pakai jendela terpisah")).clicked();
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| ui.add(egui::Label::new("Google menolak login di sini. Sheet tetap bisa dibuka di jendela terpisah.").truncate()));
                });
            }));
            if go { self.d.sheet_window = true; web::close(id); return self.sheet_go(Some(id)); }
        }
        if self.web_body(ui, id, fi::TABLE, HOME_TAB) { outside = true; }
        if outside { let u = here.and_then(|h| link(&h.0)).unwrap_or_else(|| self.sheet_url(id)); self.sheet_outside(&u); }
    }
    /// Kotak satu file: ikon berwarna, nama, dan gambar tabel kecil. (dibuka, minta diubah)
    fn sheet_card(&self, ui: &mut Ui, p: &Pin, c: Color32, w: f32) -> (bool, bool) {
        let (r, resp) = ui.allocate_exact_size(vec2(w, 118.0), Sense::click());
        let near = ui.rect_contains_pointer(r);
        let q = ui.painter().clone();
        q.rect_filled(r, 16.0, tint(c, 0.07));
        // Tabel kecil di pojok bawah, cuma hiasan.
        let (cw, ch, g) = (((w - 30.0 - 9.0) / 4.0).floor(), 13.0, 3.0);
        for row in 0..3 { for col in 0..4 {
            let b = Rect::from_min_size(pos2(r.left() + 15.0 + col as f32 * (cw + g), r.top() + 60.0 + row as f32 * (ch + g)), vec2(cw, ch));
            q.rect_filled(b, 4.0, tint(c, if row == 0 { 0.34 } else if (row + col + p.id as usize) % 3 == 0 { 0.20 } else { 0.10 }));
        } }
        q.rect_stroke(r, 16.0, Stroke::new(1.0_f32, tint(c, if near { 0.45 } else { 0.18 })), egui::StrokeKind::Inside);
        let b = Rect::from_min_size(r.min + vec2(14.0, 14.0), vec2(36.0, 36.0));
        q.rect_filled(b, 10.5, c);
        q.text(b.center(), Align2::CENTER_CENTER, fi::TABLE, full(20.0), Color32::WHITE);
        let x = b.right() + 11.0;
        line_text(&q, pos2(x, b.center().y - 8.5), &label(&self.d.sheets, p.id, "Sheet", &p.title), bold_f(15.0), ink(), r.right() - x - 48.0, false);
        q.text(pos2(x, b.center().y + 10.0), Align2::LEFT_CENTER, if web::has(p.id) { "Masih terbuka" } else { "Klik untuk membuka" }, reg(12.5), deep(c));
        let mut edit = false;
        if near {
            let b = Rect::from_center_size(pos2(r.right() - 24.0, r.top() + 25.0), vec2(28.0, 28.0));
            let k = ui.interact(b, resp.id.with("ubah"), Sense::click());
            if k.hovered() { q.rect_filled(b, 9.0, fill()); }
            q.text(b.center(), Align2::CENTER_CENTER, ic::PENCIL_SIMPLE, reg(16.0), muted());
            edit = k.clicked();
        }
        (resp.clicked() && !edit, edit)
    }
    fn sheet_grid(&mut self, ui: &mut Ui, acts: &mut Vec<Act>) {
        let mut to = None;
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(bold("Sheet").size(28.0));
                if !self.d.sheets.is_empty() { ui.label(RichText::new(format!("{} file disematkan", self.d.sheets.len())).size(14.0).color(muted())); }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(primary("Buka Google Sheets")).clicked() { to = Some(HOME); }
                if ui.add(Button::new(format!("{}  Tambah lewat link", ic::LINK)).fill(surface())).clicked() { acts.push(Act::New(Edit::Sheet(Pin::default()))); }
            });
        });
        ui.add_space(8.0);
        if self.d.sheet_window {
            ui.horizontal(|ui| {
                ui.label(dim("Sheet dibuka di jendela terpisah."));
                if ui.add(quiet("Buka di dalam Kerjain lagi", accent())).clicked() { self.d.sheet_window = false; }
            });
            ui.add_space(4.0);
        }
        crate::pages::scroll("sheet").show(ui, |ui| {
            if self.d.sheets.is_empty() { return empty(ui, fi::TABLE, "Belum ada sheet", "Tempel link sheet yang sering kamu pakai, atau buka Google Sheets lalu tekan Sematkan."); }
            let n = ((ui.available_width() + 12.0) / 270.0).floor().max(1.0) as usize;
            let w = (ui.available_width() - 12.0 * (n - 1) as f32) / n as f32;
            ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
            for (row, line) in self.d.sheets.chunks(n).enumerate() { ui.horizontal(|ui| for (k, p) in line.iter().enumerate() {
                let (open, edit) = self.sheet_card(ui, p, rgb(COLORS[(row * n + k) % COLORS.len()]), w);
                if edit { acts.push(Act::Edit(Edit::Sheet(p.clone()))); } else if open { to = Some(p.id); }
            }); }
            ui.add_space(70.0);
        });
        if to.is_some() { self.sheet_go(to); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn link_sheet() {
        let id = "1AbCdEfGhIjKlMnOpQrStUvWxYz_0-9";
        assert_eq!(link(&format!("docs.google.com/spreadsheets/d/{id}/edit?usp=sharing")).unwrap(), format!("https://docs.google.com/spreadsheets/d/{id}/edit"));
        assert_eq!(link(&format!("https://docs.google.com/spreadsheets/u/1/d/{id}/edit?gid=12#gid=12")).unwrap(), format!("https://docs.google.com/spreadsheets/u/1/d/{id}/edit#gid=12"));
        assert!(same(&format!("https://docs.google.com/spreadsheets/d/{id}/edit#gid=5"), &format!("https://docs.google.com/spreadsheets/u/0/d/{id}/edit")));
        for u in [format!("https://docs.google.com.jahat.id/spreadsheets/d/{id}"), format!("https://jahat.id/docs.google.com/spreadsheets/d/{id}"), format!("https://docs.google.com/document/d/{id}/edit"), ALL.into(), "https://docs.google.com/spreadsheets/d/a\"b/edit".into(), "javascript:alert(1)".into()] { assert_eq!(link(&u), None, "{u}"); }
        assert_eq!(title("Rencana konten - Google Sheets"), "Rencana konten");
        assert_eq!(title("Rencana konten - Google Spreadsheet"), "Rencana konten");
        assert_eq!(title("docs.google.com"), "");
        assert!(refused("https://accounts.google.com/v3/signin/rejected?continue=x"));
        assert!(!refused("https://accounts.google.com/v3/signin/identifier?continue=rejected"));
    }
}
