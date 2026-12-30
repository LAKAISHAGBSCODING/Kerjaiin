//! Kerangka aplikasi: menu kiri, simpan otomatis, urungkan, dan catat cepat.

use crate::{data::*, edit::Edit, focus::Span, kit::*, update, win};
use chrono::NaiveDate;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page { Today, Inbox, Tasks, Projects, Waits, Board, Ideas, Accounts, Schedule, Web, Claude, Sheet, Focus, Settings }

const MENU: [(&str, &[(Page, &str, &str, Rgb)]); 3] = [
    ("", &[(Page::Today, fi::SUN, "Hari ini", [255, 149, 0]), (Page::Inbox, fi::TRAY, "Kotak masuk", [142, 142, 147]), (Page::Claude, fi::CHAT_CIRCLE_DOTS, "Claude", [204, 112, 82]), (Page::Sheet, fi::TABLE, "Sheet", [24, 150, 90]), (Page::Focus, fi::TIMER, "Fokus", [88, 86, 214])]),
    ("Kerjaan", &[(Page::Tasks, fi::CHECK_CIRCLE, "Tugas", [0, 122, 255]), (Page::Projects, fi::FLAG, "Proyek", [255, 69, 88]), (Page::Waits, fi::HOURGLASS_MEDIUM, "Nunggu orang", [88, 86, 214])]),
    ("Konten", &[(Page::Board, fi::KANBAN, "Papan konten", [175, 82, 222]), (Page::Ideas, fi::LIGHTBULB, "Bank ide", [240, 170, 0]), (Page::Schedule, fi::CALENDAR_DOTS, "Jadwal posting", [255, 69, 88]), (Page::Accounts, fi::USER_CIRCLE, "Akun", [40, 160, 200])]),
];

pub struct Toast { pub text: String, pub undo: Option<Box<Data>>, pub until: f64, pub bad: bool }

pub struct App {
    pub d: Data,
    saved: Data,
    pub can_save: bool,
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
    pub web: Option<Id>, pub claude: Option<Id>, pub sheet: Option<Id>, pub wide: bool, /** Rentang rekap jam di Fokus; Laporan konten: dibuka atau tidak dan rentangnya */ pub fspan: Span, pub fday: NaiveDate, pub hp_wait: bool, pub hp_url: String, pub hp_qr: bool, pub report: bool, pub pull: Option<crate::pull::Pull>, pub rspan: Span, pub rday: NaiveDate, pub info: std::collections::HashMap<Id, crate::claude::Info>, pub show_list: bool,  pub web_rect: Option<(Id, Rect)>, pub web_post: Option<(Id, usize)>,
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
        load_samar();
        crate::focus::wake();
        let mut l = load();
        l.data.join();
        l.data.flatten(chrono::Local::now().date_naive());
        if l.can_save { crate::sync::start(l.note.is_none(), &l.data); }
        // Bersihkan login milik akun yang sudah dilepas. Dilewati kalau datanya sedang bermasalah.
        if l.can_save && l.note.is_none() { win::clean_profiles(&l.data.socials.iter().map(|s| s.profile.clone()).collect::<Vec<_>>()); crate::foto::clean(&l.data.socials.iter().map(|s| s.profile.clone()).chain(l.data.accounts.iter().map(|a| a.photo.clone())).collect::<Vec<_>>()); }
        let _ = win::SHARED.set(Arc::new(Mutex::new(l.data.clone())));
        App {
            // Data awal belum ada di disk, jadi dibuat berbeda supaya langsung tersimpan.
            saved: Data::default(), d: l.data, can_save: l.can_save, warn: l.note, page: Page::Today, today: chrono::Local::now().date_naive(), edit: None, edit_new: false, last_id: None, edit_from: None, focus: false,
            toast: None, quick: String::new(), cat: None, acc: None, show_done: false, show_closed: false, open_project: None, find: String::new(), capture: None, drag: None, photos: Default::default(), web: None, claude: None, sheet: None, wide: false, fspan: Span::Month, fday: chrono::Local::now().date_naive(), hp_wait: false, hp_url: String::new(), hp_qr: false, report: false, pull: None, rspan: Span::Month, rday: chrono::Local::now().date_naive(), info: Default::default(), show_list: false,  web_rect: None, web_post: None, posting: None, as_list: false, memos: false, month: None,
        }
    }
    pub fn say(&mut self, ctx: &egui::Context, t: impl Into<String>, undo: Option<Data>) {
        self.toast = Some(Toast { text: t.into(), undo: undo.map(Box::new), until: ctx.input(|i| i.time) + 6.0, bad: false });
    }
    pub fn start_edit(&mut self, e: Edit, new: bool) {
        self.edit_from = Some(e.clone()); self.edit = Some(e); self.edit_new = new; self.focus = new; }
    fn renew(&mut self, ctx: &egui::Context) {
        self.keep();
        flush();
        match update::apply() { Ok(()) => ctx.send_viewport_cmd(egui::ViewportCommand::Close), Err(e) => self.warn = Some(e) }
    }
    pub fn go(&mut self, p: Page) { (self.fday, self.rday) = (self.today, self.today); set_home(p == Page::Today); self.page = p; self.find.clear(); self.quick.clear(); }

    /// Tulis hanya kalau isinya berubah.
    fn keep(&mut self) {
        if self.d == self.saved || !self.can_save { return; }
        if let Some(s) = win::SHARED.get() { if let Ok(mut s) = s.lock() { *s = self.d.clone(); } }
        self.saved = self.d.clone();
        save_later(self.d.clone());
        crate::sync::note(&self.d);
    }
    /// Kabar dari penyimpanan di belakang.
    fn check_save(&mut self, ctx: &egui::Context) {
        if let Some(e) = save_err() {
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
            Page::Claude => self.working_count(),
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
        ui.horizontal(|ui| { ui.add_space(4.0); window_buttons(ui); ui.label(bold("Kerjain").size(16.0));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let on = samar_on();
                let (r, resp) = ui.allocate_exact_size(vec2(32.0, 28.0), Sense::click());
                if on || resp.hovered() { ui.painter().rect_filled(r, 9.0, if on { accent() } else { fill() }); }
                ui.painter().text(r.center(), Align2::CENTER_CENTER, if on { ic::EYE_SLASH } else { ic::EYE }, reg(17.0), if on { Color32::WHITE } else { muted() });
                if resp.on_hover_text(if on { "Matikan Mode samar" } else { "Mode samar" }).clicked() { set_samar(!on); }
            });
        });
        ui.add_space(10.0);
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.add_space(12.0);
            ui.allocate_ui_with_layout(vec2(ui.available_width(), 42.0), Layout::left_to_right(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width() - 48.0, 42.0), Sense::click());
                ui.painter().rect_filled(r, 12.0, if resp.hovered() { hover() } else { fill() });
                ui.painter().text(pos2(r.left() + 22.0, r.center().y), Align2::CENTER_CENTER, fi::PENCIL_SIMPLE_LINE, full(18.0), accent());
                ui.painter().text(pos2(r.left() + 42.0, r.center().y), Align2::LEFT_CENTER, "Catat cepat", bold_f(14.5), ink());
                if resp.on_hover_text(format!("Dari aplikasi mana pun: {}", win::HOTKEY)).clicked() { self.capture = Some(String::new()); }
                let (r, resp) = ui.allocate_exact_size(vec2(42.0, 42.0), Sense::click());
                let on = self.page == Page::Settings;
                ui.painter().rect_filled(r, 12.0, if on { accent() } else if resp.hovered() { hover() } else { fill() });
                ui.painter().text(r.center(), Align2::CENTER_CENTER, fi::GEAR_SIX, full(19.0), if on { Color32::WHITE } else { muted() });
                if resp.on_hover_text("Pengaturan").clicked() { self.go(Page::Settings); }
            });
            ui.add_space(8.0);
            ui.with_layout(Layout::top_down(Align::Min), |ui| egui::ScrollArea::vertical().id_salt("menu").auto_shrink(false).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                for (t, items) in MENU {
                    if !t.is_empty() { ui.add_space(7.0); ui.horizontal(|ui| { ui.set_height(22.0); ui.add_space(10.0); ui.label(RichText::new(t).size(12.5).color(muted())); }); }
                    for (p, g, n, c) in items {
                        let k = match self.count(*p) { 0 => String::new(), k => k.to_string() };
                        let (k, live) = if *p == Page::Focus { self.focus_badge().unwrap_or_default() } else { (k, false) };
                        if self.item(ui, *p == self.page, g, n, rgb(*c), &k, live) { self.go(*p); if *p == Page::Projects { self.open_project = None; } if *p == Page::Claude { self.claude = None; } if *p == Page::Sheet { self.sheet = None; } }
                    }
                }
                if !self.d.accounts.is_empty() {
                    ui.add_space(7.0);
                    ui.horizontal(|ui| { ui.set_height(22.0); ui.add_space(10.0); ui.label(RichText::new("Ganti akun").size(12.5).color(muted())); });
                    self.switcher(ui);
                }
                ui.add_space(2.0);
            }));
        });
    }
    fn item(&self, ui: &mut Ui, on: bool, g: &str, n: &str, c: Color32, k: &str, live: bool) -> bool {
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 31.0), Sense::click());
        let p = ui.painter();
        if on { p.rect_filled(r, 10.0, pick()); } else if resp.hovered() { p.rect_filled(r, 10.0, fill()); }
        let b = Rect::from_center_size(pos2(r.left() + 21.0, r.center().y), vec2(26.0, 26.0));
        p.rect_filled(b, 7.0, c);
        p.text(b.center(), Align2::CENTER_CENTER, g, full(16.0), Color32::WHITE);
        p.text(pos2(r.left() + 44.0, r.center().y), Align2::LEFT_CENTER, n, if on { bold_f(14.5) } else { reg(14.5) }, ink());
        if !k.is_empty() { p.text(pos2(r.right() - 12.0, r.center().y), Align2::RIGHT_CENTER, k, if live { bold_f(13.0) } else { reg(13.0) }, if live { accent() } else { muted() }); }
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
            egui::Frame::new().fill(surface()).stroke(Stroke::new(1.0_f32, line())).corner_radius(14).shadow(sh).inner_margin(Margin::symmetric(16, 6)).show(ui, |ui| ui.horizontal(|ui| {
                ui.label(RichText::new(if t.bad { ic::WARNING } else { ic::CHECK }).size(16.0).color(if t.bad { danger() } else { green() }));
                ui.label(&t.text);
                if t.undo.is_some() { undo = ui.add(Button::new(bold("Urungkan").color(accent())).frame(false)).clicked(); }
            }));
        });
        if undo { if let Some(d) = self.toast.take().and_then(|t| t.undo) { self.d = *d; } }
    }
}

pub fn modal(id: &str, _w: f32) -> egui::Modal {
    egui::Modal::new(egui::Id::new(id)).backdrop_color(Color32::from_black_alpha(70)).frame(egui::Frame::new().fill(surface()).corner_radius(18).inner_margin(22).shadow(egui::Shadow { offset: [0, 8], blur: 30, spread: 0, color: Color32::from_black_alpha(40) }))
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Ukur lama menggambar saat diuji: KERJAIN_UKUR=1
        #[cfg(not(windows))]
        if std::env::var_os("KERJAIN_UKUR").is_some() { if let Some(t) = _frame.info().cpu_usage { eprintln!("ukur {:?} {:.2} ms", self.page, t * 1000.0); } ctx.request_repaint(); }
        self.today = std::env::var("KERJAIN_HARI").ok().and_then(|s| s.parse().ok()).unwrap_or_else(|| chrono::Local::now().date_naive());
        // Di Windows, pergantian hari diberi tahu dari win.rs, jadi jendela benar-benar diam saat tidak dipakai.
        #[cfg(not(windows))]
        { crate::titip::look(); ctx.request_repaint_after(std::time::Duration::from_secs(60)); }
        if win::CAPTURE.swap(false, Ordering::Relaxed) && self.capture.is_none() && self.edit.is_none() { self.capture = Some(String::new()); }
        if self.edit.is_none() && self.capture.is_none() && self.posting.is_none() {
            // Dibaca dari kejadiannya, supaya tetap kena walau tombolnya sudah dilepas lagi.
            let hit = |k| ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, k));
            let n = hit(egui::Key::N);
            let z = !ctx.wants_keyboard_input() && hit(egui::Key::Z);
            if n { self.capture = Some(String::new()); }
            if z { if let Some(d) = self.toast.as_mut().and_then(|t| t.undo.take()) { self.d = *d; self.toast = None; } }
        }
        crate::sync::FOCUSED.store(ctx.input(|i| i.focused), Ordering::Relaxed);
        if let Some((new, n)) = crate::sync::take(&mut self.d) {
            // Urungkan memakai salinan lama, jadi yang baru datang dari HP akan ikut hilang.
            if new { if let Some(t) = &mut self.toast { t.undo = None; } self.keep(); }
            crate::sync::done(n);
        }
        self.check_save(ctx);
        self.focus_tick(ctx);
        set_home(self.page == Page::Today);
        for (id, m) in crate::web::mail() { if !self.claude_mail(id, &m) && !self.got_views(id, &m) { self.got_profile(id, &m); } }
        self.pull_tick(ctx);
        if set_theme(ctx, self.d.theme) { crate::web::scheme(is_dark()); }
        let f = egui::Frame::new();
        if !self.sheet_wide() { egui::SidePanel::left("menu").exact_width(232.0).resizable(false).frame(f.fill(side()).inner_margin(Margin::symmetric(12, 0))).show(ctx, |ui| self.sidebar(ui)); }
        egui::CentralPanel::default().frame(f.fill(bg()).inner_margin(Margin { left: 22, right: 22, top: 0, bottom: 0 })).show(ctx, |ui| {
            let m = ui.max_rect();
            drag_area(ui, Rect::from_min_max(m.min, pos2(m.right(), m.top() + 54.0)), "seret-atas");
            ui.add_space(16.0);
            if update::READY.load(Ordering::Relaxed) {
                let mut now = false;
                egui::Frame::new().fill(pick()).corner_radius(12).inner_margin(Margin::symmetric(14, 6)).show(ui, |ui| ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        now = ui.add(primary("Perbarui sekarang")).clicked();
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| ui.add(egui::Label::new("Versi baru siap. Kerjain akan terbuka lagi sendiri.").truncate()));
                    });
                }));
                ui.add_space(6.0);
                // Dipasang sendiri hanya kalau laptop sedang tidak disentuh, supaya ketikan di halaman web tidak hilang.
                let free = self.edit.is_none() && self.capture.is_none() && self.posting.is_none() && self.can_save && win::idle() >= 60;
                if now || free { self.renew(ui.ctx()); }
            }
            if let Some(w) = self.warn.clone() {
                egui::Frame::new().fill(tint(STAR, 0.14)).corner_radius(12).inner_margin(Margin::symmetric(14, 8)).show(ui, |ui| ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.add(quiet("Mengerti", accent())).clicked() { self.warn = None; }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| ui.add(egui::Label::new(w).wrap()));
                    });
                }));
                ui.add_space(6.0);
            }
            self.view(ui);
        });
        // Yang dibuka sendiri tampil apa adanya.
        set_home(false);
        self.posting_box(ctx);
        self.editor(ctx);
        set_home(self.page == Page::Today);
        self.capture_box(ctx);
        self.toast_view(ctx);
        resize_edges(ctx);
        // Halaman web selalu di atas gambar egui, jadi disembunyikan selama ada jendela isian.
        let busy = self.posting.is_some() || self.edit.is_some() || self.capture.is_some();
        let k = ctx.pixels_per_point();
        let px = |r: Rect| [r.left(), r.top(), r.right(), r.bottom()].map(|v| (v * k).round() as i32);
        let rect = self.web_rect.take().filter(|_| matches!(self.page, Page::Web | Page::Claude | Page::Sheet) && !busy);
        crate::web::place(rect.map(|(id, r)| (id, px(r))));
        self.keep();
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) { flush(); crate::web::close_all(); }
}
