//! Kerangka aplikasi: menu kiri, simpan otomatis, urungkan, dan catat cepat.

use crate::{data::*, edit::Edit, kit::*, win};
use chrono::NaiveDate;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page { Today, Inbox, Tasks, Projects, Waits, Routines, Board, Ideas, Accounts, Schedule, Web, Settings }

const MENU: [(&str, &[(Page, &str, &str, Rgb)]); 3] = [
    ("", &[(Page::Today, fi::SUN, "Hari ini", [255, 149, 0]), (Page::Inbox, fi::TRAY, "Kotak masuk", [142, 142, 147])]),
    ("Kerjaan", &[(Page::Tasks, fi::CHECK_CIRCLE, "Tugas", [0, 122, 255]), (Page::Projects, fi::FLAG, "Proyek", [255, 69, 88]), (Page::Waits, fi::HOURGLASS_MEDIUM, "Nunggu orang", [88, 86, 214]), (Page::Routines, fi::REPEAT, "Rutinitas", [40, 175, 88])]),
    ("Konten", &[(Page::Board, fi::KANBAN, "Papan konten", [175, 82, 222]), (Page::Ideas, fi::LIGHTBULB, "Bank ide", [240, 170, 0]), (Page::Schedule, fi::CALENDAR_DOTS, "Jadwal posting", [255, 69, 88]), (Page::Accounts, fi::USER_CIRCLE, "Akun", [40, 160, 200])]),
];

pub struct Toast { pub text: String, pub undo: Option<Box<Data>>, pub until: f64, pub bad: bool }

pub struct App {
    pub d: Data,
    saved: Data,
    can_save: bool,
    pub warn: Option<String>,
    pub page: Page,
    pub today: NaiveDate,
    pub edit: Option<Edit>,
    pub edit_new: bool, pub last_id: Option<Id>,
    /// Isi sebelum diubah, untuk tahu ada yang berubah atau tidak
    pub edit_from: Option<Edit>,
    pub focus: bool,
    pub toast: Option<Toast>,
    /// Isian cepat di halaman Hari ini dan Tugas
    pub quick: String,
    pub cat: Option<Id>, pub acc: Option<Id>, pub show_done: bool, pub show_closed: bool, pub open_project: Option<Id>,
    pub find: String,
    capture: Option<String>,
    pub drag: Option<Id>,
    /// Akun yang sedang dibuka, kotak halamannya, dan (posting, tujuan) yang sedang dikerjakan
    pub photos: crate::foto::Photos,
    pub web: Option<Id>, pub web_rect: Option<Rect>, pub web_post: Option<(Id, usize)>,
    /// Posting yang jendelanya terbuka
    pub posting: Option<Id>, pub as_list: bool, pub memos: bool, pub month: Option<NaiveDate>,
}

pub fn run() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon64.png")).unwrap_or_default();
    eframe::run_native("Kerjain", eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1200.0, 780.0]).with_min_inner_size([940.0, 620.0]).with_decorations(false).with_icon(icon),
        ..Default::default()
    }, Box::new(|cc| { style(&cc.egui_ctx); win::start(cc); Ok(Box::new(App::new())) }))
}

impl App {
    fn new() -> Self {
        let l = load();
        // Bersihkan login milik akun yang sudah dilepas. Dilewati kalau datanya sedang bermasalah.
        if l.can_save && l.note.is_none() { win::clean_profiles(&l.data.socials.iter().map(|s| s.profile.clone()).collect::<Vec<_>>()); crate::foto::clean(&l.data.socials.iter().map(|s| s.profile.clone()).chain(l.data.accounts.iter().map(|a| a.photo.clone())).collect::<Vec<_>>()); }
        let _ = win::SHARED.set(Arc::new(Mutex::new(l.data.clone())));
        App {
            // Data awal belum ada di disk, jadi dibuat berbeda supaya langsung tersimpan.
            saved: Data::default(), d: l.data, can_save: l.can_save, warn: l.note, page: Page::Today, today: chrono::Local::now().date_naive(), edit: None, edit_new: false, last_id: None, edit_from: None, focus: false,
            toast: None, quick: String::new(), cat: None, acc: None, show_done: false, show_closed: false, open_project: None, find: String::new(), capture: None, drag: None, photos: Default::default(), web: None, web_rect: None, web_post: None, posting: None, as_list: false, memos: false, month: None,
        }
    }
    pub fn say(&mut self, ctx: &egui::Context, t: impl Into<String>, undo: Option<Data>) {
        self.toast = Some(Toast { text: t.into(), undo: undo.map(Box::new), until: ctx.input(|i| i.time) + 6.0, bad: false });
    }
    pub fn start_edit(&mut self, e: Edit, new: bool) { self.edit_from = Some(e.clone()); self.edit = Some(e); self.edit_new = new; self.focus = new; }
    pub fn go(&mut self, p: Page) { self.page = p; self.find.clear(); self.quick.clear(); }

    /// Tulis hanya kalau isinya berubah.
    fn keep(&mut self, ctx: &egui::Context) {
        if self.d == self.saved || !self.can_save { return; }
        if let Some(s) = win::SHARED.get() { if let Ok(mut s) = s.lock() { *s = self.d.clone(); } }
        self.saved = self.d.clone();
        if let Err(e) = save(&self.d) {
            self.saved = Data::default(); // Dicoba lagi pada perubahan atau gambar berikutnya.
            self.toast = Some(Toast { text: e, undo: None, until: ctx.input(|i| i.time) + 6.0, bad: true });
            ctx.request_repaint_after(std::time::Duration::from_secs(5));
        }
    }

    fn count(&self, p: Page) -> usize {
        match p {
            Page::Today => self.d.due_tasks(self.today).len() + self.d.due_contents(self.today).len() + self.d.due_posts(self.today).len(),
            Page::Schedule => self.d.posts.iter().filter(|p| !p.finished()).count(),
            Page::Inbox => self.d.inbox.len(),
            Page::Tasks => self.d.open().count(),
            Page::Projects => self.d.projects.iter().filter(|p| !p.closed).count(),
            Page::Waits => self.d.waits.iter().filter(|w| w.done.is_none()).count(),
            Page::Board => self.d.contents.iter().filter(|c| c.stage < LIVE).count(),
            _ => 0,
        }
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        let m = ui.max_rect();
        drag_area(ui, Rect::from_min_max(m.min, pos2(m.right(), m.top() + 50.0)), "seret");
        ui.add_space(12.0);
        ui.horizontal(|ui| { ui.add_space(4.0); window_buttons(ui); ui.label(bold("Kerjain").size(16.0)); });
        ui.add_space(10.0);
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.add_space(12.0);
            ui.allocate_ui_with_layout(vec2(ui.available_width(), 42.0), Layout::left_to_right(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width() - 48.0, 42.0), Sense::click());
                ui.painter().rect_filled(r, 12.0, if resp.hovered() { HOVER } else { FILL });
                ui.painter().text(pos2(r.left() + 22.0, r.center().y), Align2::CENTER_CENTER, fi::PENCIL_SIMPLE_LINE, full(18.0), ACCENT);
                ui.painter().text(pos2(r.left() + 42.0, r.center().y), Align2::LEFT_CENTER, "Catat cepat", bold_f(14.5), INK);
                if resp.on_hover_text(format!("Dari aplikasi mana pun: {}", win::HOTKEY)).clicked() { self.capture = Some(String::new()); }
                let (r, resp) = ui.allocate_exact_size(vec2(42.0, 42.0), Sense::click());
                let on = self.page == Page::Settings;
                ui.painter().rect_filled(r, 12.0, if on { ACCENT } else if resp.hovered() { HOVER } else { FILL });
                ui.painter().text(r.center(), Align2::CENTER_CENTER, fi::GEAR_SIX, full(19.0), if on { Color32::WHITE } else { MUTED });
                if resp.on_hover_text("Pengaturan").clicked() { self.go(Page::Settings); }
            });
            ui.add_space(8.0);
            ui.with_layout(Layout::top_down(Align::Min), |ui| egui::ScrollArea::vertical().id_salt("menu").auto_shrink(false).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                for (t, items) in MENU {
                    if !t.is_empty() { ui.add_space(12.0); ui.horizontal(|ui| { ui.set_height(22.0); ui.add_space(10.0); ui.label(RichText::new(t).size(12.5).color(MUTED)); }); }
                    for (p, g, n, c) in items {
                        let k = self.count(*p);
                        if self.item(ui, *p == self.page, g, n, rgb(*c), k) { self.go(*p); if *p == Page::Projects { self.open_project = None; } }
                    }
                }
                if !self.d.accounts.is_empty() {
                    ui.add_space(12.0);
                    ui.horizontal(|ui| { ui.set_height(22.0); ui.add_space(10.0); ui.label(RichText::new("Ganti akun").size(12.5).color(MUTED)); });
                    self.switcher(ui);
                }
                ui.add_space(8.0);
            }));
        });
    }
    fn item(&self, ui: &mut Ui, on: bool, g: &str, n: &str, c: Color32, k: usize) -> bool {
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 33.0), Sense::click());
        let p = ui.painter();
        if on { p.rect_filled(r, 10.0, PICK); } else if resp.hovered() { p.rect_filled(r, 10.0, FILL); }
        let b = Rect::from_center_size(pos2(r.left() + 21.0, r.center().y), vec2(26.0, 26.0));
        p.rect_filled(b, 7.0, c);
        p.text(b.center(), Align2::CENTER_CENTER, g, full(16.0), Color32::WHITE);
        p.text(pos2(r.left() + 44.0, r.center().y), Align2::LEFT_CENTER, n, if on { bold_f(14.5) } else { reg(14.5) }, INK);
        if k > 0 { p.text(pos2(r.right() - 12.0, r.center().y), Align2::RIGHT_CENTER, k, reg(13.0), MUTED); }
        resp.clicked()
    }

    fn capture_box(&mut self, ctx: &egui::Context) {
        let Some(mut s) = self.capture.take() else { return };
        let mut done = false;
        let r = modal("catat", 460.0).show(ctx, |ui| {
            ui.set_width(460.0);
            ui.label(bold("Catat cepat").size(19.0));
            ui.label(dim("Ketik dulu, dipilah nanti. Masuknya ke Kotak masuk."));
            let f = field(ui, &mut s, "Apa yang lagi kepikiran?", 460.0);
            f.request_focus();
            let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
            ui.add_space(4.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add_enabled(!s.trim().is_empty(), primary("Simpan")).clicked() || (enter && !s.trim().is_empty()) { done = true; }
                ui.label(dim("Enter untuk menyimpan"));
            });
        });
        if done {
            let id = self.d.id();
            self.d.inbox.push(Note { id, text: s.trim().into(), at: Some(self.today) });
            self.say(ctx, "Tersimpan di Kotak masuk", None);
        } else if !r.should_close() { self.capture = Some(s); }
    }

    fn toast_view(&mut self, ctx: &egui::Context) {
        let Some(t) = &self.toast else { return };
        let left = t.until - ctx.input(|i| i.time);
        if left <= 0.0 { self.toast = None; return; }
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
        let mut undo = false;
        egui::Area::new("pesan".into()).order(egui::Order::Tooltip).anchor(Align2::CENTER_BOTTOM, [116.0, -20.0]).show(ctx, |ui| {
            let sh = egui::Shadow { offset: [0, 4], blur: 18, spread: 0, color: Color32::from_black_alpha(36) };
            egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0_f32, LINE)).corner_radius(14).shadow(sh).inner_margin(Margin::symmetric(16, 6)).show(ui, |ui| ui.horizontal(|ui| {
                ui.label(RichText::new(if t.bad { ic::WARNING } else { ic::CHECK }).size(16.0).color(if t.bad { DANGER } else { GREEN }));
                ui.label(&t.text);
                if t.undo.is_some() { undo = ui.add(Button::new(bold("Urungkan").color(ACCENT)).frame(false)).clicked(); }
            }));
        });
        if undo { if let Some(d) = self.toast.take().and_then(|t| t.undo) { self.d = *d; } }
    }
}

pub fn modal(id: &str, _w: f32) -> egui::Modal {
    egui::Modal::new(egui::Id::new(id)).backdrop_color(Color32::from_black_alpha(70)).frame(egui::Frame::new().fill(Color32::WHITE).corner_radius(18).inner_margin(22).shadow(egui::Shadow { offset: [0, 8], blur: 30, spread: 0, color: Color32::from_black_alpha(40) }))
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.today = std::env::var("KERJAIN_HARI").ok().and_then(|s| s.parse().ok()).unwrap_or_else(|| chrono::Local::now().date_naive());
        // Di Windows, pergantian hari diberi tahu dari win.rs, jadi jendela benar-benar diam saat tidak dipakai.
        #[cfg(not(windows))]
        ctx.request_repaint_after(std::time::Duration::from_secs(60));
        if win::CAPTURE.swap(false, Ordering::Relaxed) && self.capture.is_none() && self.edit.is_none() { self.capture = Some(String::new()); }
        if self.edit.is_none() && self.capture.is_none() && self.posting.is_none() {
            // Dibaca dari kejadiannya, supaya tetap kena walau tombolnya sudah dilepas lagi.
            let hit = |k| ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, k));
            let n = hit(egui::Key::N);
            let z = !ctx.wants_keyboard_input() && hit(egui::Key::Z);
            if n { self.capture = Some(String::new()); }
            if z { if let Some(d) = self.toast.as_mut().and_then(|t| t.undo.take()) { self.d = *d; self.toast = None; } }
        }
        for (id, m) in crate::web::mail() { self.got_profile(id, &m); }
        let f = egui::Frame::new();
        egui::SidePanel::left("menu").exact_width(232.0).resizable(false).frame(f.fill(SIDE).inner_margin(Margin::symmetric(12, 0))).show(ctx, |ui| self.sidebar(ui));
        egui::CentralPanel::default().frame(f.fill(BG).inner_margin(Margin { left: 22, right: 22, top: 0, bottom: 0 })).show(ctx, |ui| {
            let m = ui.max_rect();
            drag_area(ui, Rect::from_min_max(m.min, pos2(m.right(), m.top() + 54.0)), "seret-atas");
            ui.add_space(16.0);
            if let Some(w) = self.warn.clone() {
                egui::Frame::new().fill(Color32::from_rgb(255, 240, 224)).corner_radius(12).inner_margin(Margin::symmetric(14, 8)).show(ui, |ui| ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.add(quiet("Mengerti", ACCENT)).clicked() { self.warn = None; }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| ui.add(egui::Label::new(w).wrap()));
                    });
                }));
                ui.add_space(6.0);
            }
            self.view(ui);
        });
        self.posting_box(ctx);
        self.editor(ctx);
        self.capture_box(ctx);
        self.toast_view(ctx);
        resize_edges(ctx);
        // Halaman web selalu di atas gambar egui, jadi disembunyikan selama ada jendela isian.
        let busy = self.posting.is_some() || self.edit.is_some() || self.capture.is_some();
        let k = ctx.pixels_per_point();
        let px = |r: Rect| [r.left(), r.top(), r.right(), r.bottom()].map(|v| (v * k).round() as i32);
        let rect = self.web_rect.take().filter(|_| self.page == Page::Web && !busy);
        crate::web::place(self.web.zip(rect.map(px)));
        self.keep(ctx);
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) { crate::web::close_all(); }
}
