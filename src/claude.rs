//! Halaman Claude: claude.ai di dalam jendela, dengan sesi yang disematkan sebagai tab.

use crate::{data::*, edit::Edit, kit::*, pages::Act, ui::App, web, win};

/// Nomor halaman untuk tab Beranda; tidak akan bentrok dengan nomor data.
const HOME: Id = Id::MAX - 1;
const PROFILE: &str = "claude";
const NEW: &str = "https://claude.ai/new";

/// Rapikan link sesi; None kalau bukan alamat claude.ai.
pub fn session(url: &str) -> Option<String> {
    let u = url.trim();
    let u = u.strip_prefix("https://").or_else(|| u.strip_prefix("http://")).unwrap_or(u);
    let u = u.split(['?', '#']).next()?.trim_end_matches('/');
    let (host, path) = u.split_once('/')?;
    let ok = matches!(host, "claude.ai" | "www.claude.ai") && !path.is_empty() && path.chars().all(|c| c.is_ascii_alphanumeric() || "/-_.".contains(c));
    ok.then(|| format!("https://claude.ai/{path}"))
}
/// Alamat yang layak disematkan: satu percakapan, sesi, atau proyek.
fn pinnable(url: &str) -> Option<String> {
    session(url).filter(|u| { let p: Vec<_> = u["https://claude.ai/".len()..].split('/').collect(); p.len() >= 2 && p[1].len() >= 8 && !matches!(p[0], "settings" | "login" | "public" | "customize") })
}
fn title(t: &str) -> String {
    let t = t.trim();
    let t = [" - Claude", " | Claude", " \\ Claude", " – Claude"].iter().find_map(|s| t.strip_suffix(s)).unwrap_or(t).trim();
    if t.is_empty() || t == "Claude" { "Sesi Claude".into() } else { t.chars().take(80).collect() }
}

#[derive(serde::Deserialize)]
struct State { kerja: bool, penuh: bool, #[serde(default)] pesan: String }
/// Keadaan terakhir satu sesi; hanya di memori, tidak pernah ditulis ke disk.
pub struct Info { busy: bool, last: String }

impl App {
    /// Kabar dari halaman Claude; false kalau bukan untuk halaman ini.
    pub fn claude_mail(&mut self, id: Id, msg: &str) -> bool {
        if id != HOME && get(&self.d.pins, Some(id)).is_none() { return false; }
        let Ok(s) = serde_json::from_str::<State>(msg) else { return true };
        self.info.insert(id, Info { busy: s.kerja, last: s.pesan.chars().take(200).collect() });
        // Halaman yang baru dimuat mulai dengan daftar chat tampak; samakan lagi.
        let full = id != HOME && !self.show_list;
        if s.penuh != full { web::exec(id, &format!("window.__kj&&window.__kj.penuh({full})")); }
        true
    }
    pub fn working(&self, id: Id) -> bool { web::has(id) && self.info.get(&id).is_some_and(|i| i.busy) }
    pub fn working_count(&self) -> usize { self.d.pins.iter().filter(|p| self.working(p.id)).count() }

    /// Buka sesi (atau HOME) tanpa menampilkannya dulu.
    fn claude_open(&mut self, id: Id) {
        let url = get(&self.d.pins, Some(id)).map_or(NEW.to_string(), |p| p.url.clone());
        // Kalau di tab itu sudah pindah ke percakapan lain, kembalikan ke sesi yang disematkan.
        let moved = id != HOME && web::has(id) && web::here(id).is_some_and(|h| session(&h.0).as_deref() != Some(&url));
        web::open(id, PROFILE, &url, moved);
    }
    fn claude_go(&mut self, to: Option<Id>) { self.claude = to; if let Some(id) = to { self.claude_open(id); } }

    pub fn claude_page(&mut self, ui: &mut Ui, acts: &mut Vec<Act>) {
        if self.claude.is_some_and(|i| i != HOME && get(&self.d.pins, Some(i)).is_none()) { self.claude = None; }
        let Some(id) = self.claude else { return self.claude_grid(ui, acts) };
        if !web::has(id) { self.claude_open(id); }
        let here = web::here(id);
        let link = here.as_ref().and_then(|h| pinnable(&h.0));
        let fresh = link.filter(|u| !self.d.pins.iter().any(|p| p.url == *u));
        let (mut outside, mut to, mut list) = (false, None, false);
        // Satu baris saja, supaya sesinya dapat ruang sebanyak mungkin.
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            if icon_btn(ui, ic::ARROW_LEFT, "", ink()).clicked() { web::back(id); }
            if icon_btn(ui, ic::ARROW_CLOCKWISE, "", ink()).clicked() { web::reload(id); }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icon_btn(ui, ic::ARROW_SQUARE_OUT, "", muted()).clicked() { outside = true; }
                if id != HOME && icon_btn(ui, ic::SIDEBAR_SIMPLE, "", if self.show_list { accent() } else { muted() }).clicked() { list = true; }
                if let Some(u) = &fresh {
                    if ui.add(primary(format!("{}  Sematkan", ic::PUSH_PIN))).clicked() {
                        let new = self.d.id();
                        self.d.pins.push(Pin { id: new, title: title(here.as_ref().map_or("", |h| &h.1)), url: u.clone() });
                        if id == HOME {
                            // Halamannya sudah terbuka, jadi cukup dipindah ke tab barunya.
                            web::rename(id, new);
                            if let Some(b) = self.info.remove(&id) { self.info.insert(new, b); }
                            web::exec(new, &format!("window.__kj&&window.__kj.penuh({})", !self.show_list));
                        }
                        to = Some(Some(new));
                    }
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| egui::ScrollArea::horizontal().id_salt("tab-claude").auto_shrink([false, true]).show(ui, |ui| ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if self.claude_tab(ui, "Semua sesi", false, false).0 { to = Some(None); }
                    for p in &self.d.pins {
                        let on = id == p.id;
                        let (hit, pen) = self.claude_tab(ui, &label(&self.d.pins, p.id, "Sesi", &p.title), on, self.working(p.id));
                        if pen { acts.push(Act::Edit(Edit::Pin(p.clone()))); } else if hit { to = Some(Some(p.id)); }
                    }
                    if self.claude_tab(ui, "claude.ai", id == HOME, false).0 { to = Some(Some(HOME)); }
                })));
            });
        });
        if list {
            self.show_list ^= true;
            for p in &self.d.pins { web::exec(p.id, &format!("window.__kj&&window.__kj.penuh({})", !self.show_list)); }
        }
        if let Some(v) = to { self.claude_go(v); }
        let Some(id) = self.claude else { return };
        if self.web_body(ui, id, fi::CHAT_CIRCLE_DOTS, "Claude") { outside = true; }
        if outside {
            let u = web::here(id).and_then(|h| session(&h.0)).or_else(|| get(&self.d.pins, self.claude).map(|p| p.url.clone())).unwrap_or(NEW.into());
            if let Err(e) = win::open_site(PROFILE, &u) { self.warn = Some(e); }
        }
    }
    /// (diklik, minta diubah)
    pub fn claude_tab(&self, ui: &mut Ui, t: &str, on: bool, busy: bool) -> (bool, bool) {
        let font = if on { bold_f(13.5) } else { reg(13.5) };
        let g = ui.painter().layout_no_wrap(t.into(), font.clone(), ink()).size().x.min(170.0);
        let dot = if busy { 14.0 } else { 0.0 };
        let edit = on && !matches!(t, "claude.ai" | "Google Sheets");
        let (r, resp) = ui.allocate_exact_size(vec2(g + 28.0 + dot + if edit { 24.0 } else { 0.0 }, 32.0), Sense::click());
        ui.painter().rect_filled(r, 16.0, if on { accent() } else if resp.hovered() { hover() } else { surface() });
        if busy { ui.painter().circle_filled(pos2(r.left() + 17.0, r.center().y), 4.0, if on { Color32::WHITE } else { STAR }); }
        line_text(ui.painter(), pos2(r.left() + 14.0 + dot, r.center().y), t, font, if on { Color32::WHITE } else { ink() }, g + 1.0, false);
        let mut pen = false;
        if edit {
            let b = Rect::from_center_size(pos2(r.right() - 18.0, r.center().y), vec2(24.0, 24.0));
            let q = ui.interact(b, resp.id.with("ubah"), Sense::click());
            if q.hovered() { ui.painter().circle_filled(b.center(), 12.0, Color32::from_white_alpha(50)); }
            ui.painter().text(b.center(), Align2::CENTER_CENTER, ic::PENCIL_SIMPLE, reg(14.0), Color32::WHITE);
            pen = q.clicked();
        }
        (resp.clicked(), pen)
    }
    /// Kotak satu sesi: ikon berwarna, judul, potongan pesan terakhir, dan tanda kalau sedang bekerja. (dibuka, minta diubah)
    fn claude_card(&self, ui: &mut Ui, p: &Pin, c: Color32, w: f32) -> (bool, bool) {
        let busy = self.working(p.id);
        let (r, resp) = ui.allocate_exact_size(vec2(w, 118.0), Sense::click());
        let near = ui.rect_contains_pointer(r);
        let q = ui.painter().clone();
        q.rect_filled(r, 16.0, tint(c, 0.07));
        if busy { q.rect_stroke(r, 16.0, Stroke::new(1.5_f32, STAR), egui::StrokeKind::Inside); } else { q.rect_stroke(r, 16.0, Stroke::new(1.0_f32, tint(c, if near { 0.45 } else { 0.18 })), egui::StrokeKind::Inside); }
        let b = Rect::from_min_size(r.min + vec2(14.0, 14.0), vec2(36.0, 36.0));
        q.rect_filled(b, 10.5, c);
        let icon = match p.url.split('/').nth(3) { Some("project") => fi::FOLDER, Some("code") => fi::CODE, _ => fi::CHAT_CIRCLE_DOTS };
        q.text(b.center(), Align2::CENTER_CENTER, icon, full(20.0), Color32::WHITE);
        let x = b.right() + 11.0;
        line_text(&q, pos2(x, b.center().y - 8.5), &label(&self.d.pins, p.id, "Sesi", &p.title), bold_f(15.0), ink(), r.right() - x - 48.0, false);
        if busy {
            q.circle_filled(pos2(x + 4.5, b.center().y + 10.0), 4.5, STAR);
            q.text(pos2(x + 15.0, b.center().y + 10.0), Align2::LEFT_CENTER, "Lagi kerja", reg(12.5), deep(STAR));
        } else {
            q.text(pos2(x, b.center().y + 10.0), Align2::LEFT_CENTER, match icon { fi::FOLDER => "Proyek", fi::CODE => "Claude Code", _ => "Percakapan" }, reg(12.5), deep(c));
        }
        let last = self.info.get(&p.id).filter(|_| web::has(p.id)).map_or("", |i| &i.last);
        let mut job = egui::text::LayoutJob::simple(if last.is_empty() { "Klik untuk membuka".into() } else { last.into() }, reg(13.0), if last.is_empty() { muted() } else { soft_ink() }, w - 30.0);
        job.wrap.max_rows = 2;
        q.galley(pos2(r.left() + 15.0, b.bottom() + 13.0), q.layout_job(job), ink());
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
    /// Semua sesi sebagai kotak. Yang sedang bekerja diberi tanda; yang diam dibiarkan polos.
    fn claude_grid(&mut self, ui: &mut Ui, acts: &mut Vec<Act>) {
        let n = self.working_count();
        let sub = if self.d.pins.is_empty() { String::new() } else if n > 0 { format!("{n} sesi lagi kerja") } else { "Tidak ada yang lagi kerja".into() };
        let mut to = None;
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(bold("Claude").size(28.0));
                if !sub.is_empty() { ui.label(RichText::new(sub).size(14.0).color(muted())); }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(primary("Buka claude.ai")).clicked() { to = Some(HOME); }
                if ui.add(Button::new(format!("{}  Tambah lewat link", ic::LINK)).fill(surface())).clicked() { acts.push(Act::New(Edit::Pin(Pin::default()))); }
            });
        });
        ui.add_space(8.0);
        // Dimuat satu per satu di belakang, supaya statusnya terbaca tanpa membuat laptop tersendat.
        let waiting = self.d.pins.iter().any(|p| web::has(p.id) && web::status(p.id) == web::Status::Loading);
        if !waiting { if let Some(i) = self.d.pins.iter().take(8).find(|p| !web::has(p.id)).map(|p| p.id) { self.claude_open(i); ui.ctx().request_repaint(); } }
        crate::pages::scroll("sesi").show(ui, |ui| {
            if self.d.pins.is_empty() { return empty(ui, fi::CHAT_CIRCLE_DOTS, "Belum ada sesi", "Buka claude.ai, masuk ke satu percakapan, lalu tekan Sematkan."); }
            let n = ((ui.available_width() + 12.0) / 270.0).floor().max(1.0) as usize;
            let w = (ui.available_width() - 12.0 * (n - 1) as f32) / n as f32;
            ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
            for (row, line) in self.d.pins.chunks(n).enumerate() { ui.horizontal(|ui| for (k, p) in line.iter().enumerate() {
                let (open, edit) = self.claude_card(ui, p, rgb(COLORS[(row * n + k) % COLORS.len()]), w);
                if edit { acts.push(Act::Edit(Edit::Pin(p.clone()))); } else if open { to = Some(p.id); }
            }); }
            ui.add_space(70.0);
        });
        if to.is_some() { self.claude_go(to); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn link_sesi() {
        assert_eq!(session("claude.ai/chat/abc-123?x=1#y").as_deref(), Some("https://claude.ai/chat/abc-123"));
        assert_eq!(session("https://claude.ai/code/session_01AbC/").as_deref(), Some("https://claude.ai/code/session_01AbC"));
        for u in ["https://claude.ai.jahat.id/chat/a", "https://jahat.id/claude.ai/chat", "javascript:alert(1)", "https://claude.ai/", "https://claude.ai/chat/a\" b"] { assert_eq!(session(u), None, "{u}"); }
        assert!(pinnable("https://claude.ai/chat/12345678-aaaa").is_some());
        for u in ["https://claude.ai/new", "https://claude.ai/recents", "https://claude.ai/settings/profile", "https://claude.ai/login/callback1"] { assert!(pinnable(u).is_none(), "{u}"); }
        assert_eq!(title("Rencana lomba - Claude"), "Rencana lomba");
        assert_eq!(title("Claude"), "Sesi Claude");
    }
}
