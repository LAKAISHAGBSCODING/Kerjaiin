//! Isi tiap halaman.

use crate::{data::*, edit::Edit, kit::*, social::Go, ui::{App, Page}, win};
use chrono::{Datelike, Duration, NaiveDate};

/// Yang diminta pengguna selagi halaman digambar; dijalankan sesudahnya.
pub enum Act {
    Finish(Id), Reopen(Id), Edit(Edit), New(Edit), Project(Id), Go(Page), Social(Id, Go), Connect(Id, Site), Posting(Id),
    Start(Id), Pause, Asked(Id), WaitDone(Id), Stage(Id, usize), UseIdea(Id), Sort(Id, u8), DropNote(Id),
}

fn due_color(d: NaiveDate, today: NaiveDate) -> Color32 { if d < today { danger() } else if d == today { accent() } else { muted() } }
fn left(d: NaiveDate, today: NaiveDate) -> String {
    match (d - today).num_days() { 0 => "hari ini".into(), 1 => "besok".into(), n if n > 0 => format!("{n} hari lagi"), n => format!("lewat {} hari", -n) }
}

impl App {
    pub fn header(&mut self, ui: &mut Ui, title: &str, sub: &str, btn: Option<&str>) -> bool {
        let mut hit = false;
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(bold(title).size(28.0));
                if !sub.is_empty() { ui.label(RichText::new(sub).size(14.0).color(muted())); }
            });
            if let Some(b) = btn { ui.with_layout(Layout::right_to_left(Align::Center), |ui| { hit = ui.add(primary(b)).clicked(); }); }
        });
        ui.add_space(8.0);
        hit
    }

    pub fn view(&mut self, ui: &mut Ui) {
        let mut acts = vec![];
        match self.page {
            Page::Today => self.today_page(ui, &mut acts),
            Page::Inbox => self.inbox_page(ui, &mut acts),
            Page::Tasks => self.tasks_page(ui, &mut acts),
            Page::Projects => self.projects_page(ui, &mut acts),
            Page::Waits => self.waits_page(ui, &mut acts),
            Page::Focus => self.focus_page(ui, &mut acts),
            Page::Board => self.board_page(ui, &mut acts),
            Page::Ideas => self.ideas_page(ui, &mut acts),
            Page::Accounts => self.accounts_page(ui, &mut acts),
            Page::Schedule => self.schedule_page(ui, &mut acts),
            Page::Claude => self.claude_page(ui, &mut acts),
            Page::Sheet => self.sheet_page(ui, &mut acts),
            Page::Web => self.web_page(ui),
            Page::Settings => self.settings_page(ui, &mut acts),
        }
        for a in acts { self.apply(ui.ctx(), a); }
    }

    fn apply(&mut self, ctx: &egui::Context, a: Act) {
        let was = self.d.clone();
        match a {
            Act::Finish(id) => {
                let rep = self.d.tasks.iter().any(|t| t.id == id && t.repeat != Repeat::No);
                self.d.finish(id, self.today);
                let next = self.d.tasks.iter().find(|t| t.id == id).and_then(|t| t.due);
                let t = match next { Some(d) if rep => format!("Selesai. Berikutnya {}", mid(d, self.today)), _ => "Selesai".into() };
                self.say(ctx, t, Some(was));
            }
            Act::Reopen(id) => { if let Some(t) = self.d.tasks.iter_mut().find(|t| t.id == id) { t.done = None; } }
            // Nama di tombol bisa sedang disamarkan; yang diubah selalu yang asli.
            Act::Edit(Edit::Account(t)) => { let t = get(&self.d.accounts, Some(t.id)).cloned().unwrap_or(t); self.start_edit(Edit::Account(t), false) }
            Act::Edit(e) => self.start_edit(e, false),
            Act::New(e) => self.start_edit(e, true),
            Act::Go(p) => self.go(p),
            Act::Social(id, go) => self.open_social(id, go),
            Act::Connect(a, s) => self.add_social(a, s),
            Act::Posting(id) => self.posting = Some(id),
            Act::Project(id) => { self.go(Page::Projects); self.open_project = Some(id); }
            Act::Pause => self.focus_toggle(false),
            Act::Start(id) => self.focus_start(ctx, id),
            Act::Asked(id) => {
                let next = self.today + Duration::days(3);
                if let Some(w) = self.d.waits.iter_mut().find(|w| w.id == id) { w.asked += 1; w.due = Some(next); }
                self.say(ctx, format!("Dicatat. Ditagih lagi {}", mid(next, self.today)), Some(was));
            }
            Act::WaitDone(id) => {
                let t = self.today;
                if let Some(w) = self.d.waits.iter_mut().find(|w| w.id == id) { w.done = if w.done.is_some() { None } else { Some(t) }; if w.done.is_some() { self.say(ctx, "Beres", Some(was)); } }
            }
            Act::Stage(id, s) => {
                let t = self.today;
                if let Some(c) = self.d.contents.iter_mut().find(|c| c.id == id) {
                    if c.stage == s { return; }
                    c.stage = s;
                    c.posted = (s == LIVE).then_some(t);
                    if s == LIVE { self.say(ctx, "Tayang!", Some(was)); }
                }
            }
            Act::UseIdea(id) => {
                let (t, n) = (self.today, self.d.id());
                if let Some(i) = self.d.ideas.iter_mut().find(|i| i.id == id) {
                    i.used.push(t);
                    let title = if i.topic.is_empty() { i.text.clone() } else { format!("{}: {}", i.topic, i.text) };
                    self.d.contents.push(Content { id: n, title, hook: i.hook.clone(), account: i.account, ..Default::default() });
                    self.say(ctx, "Masuk ke Papan konten", Some(was));
                }
            }
            Act::Sort(id, to) => {
                let Some(k) = self.d.inbox.iter().position(|n| n.id == id) else { return };
                let n = self.d.inbox.remove(k);
                let new = self.d.id();
                match to {
                    0 => { let t = parse(&n.text, &self.d, self.today); self.d.tasks.push(Task { id: new, ..t }); }
                    1 => self.d.ideas.push(Idea { id: new, text: n.text, ..Default::default() }),
                    _ => self.d.waits.push(Wait { id: new, what: n.text, due: Some(self.today + Duration::days(3)), ..Default::default() }),
                }
                self.say(ctx, ["Jadi tugas", "Masuk Bank ide", "Masuk Nunggu orang"][to.min(2) as usize], Some(was));
                // Yang ini perlu nama orangnya, jadi langsung dibuka.
                if to == 2 { if let Some(w) = self.d.waits.last().cloned() { self.start_edit(Edit::Wait(w), false); } }
            }
            Act::DropNote(id) => { self.d.inbox.retain(|n| n.id != id); self.say(ctx, "Dihapus", Some(was)); }
        }
    }

    /// Isian tugas satu baris, dengan pratinjau tanggal yang terbaca.
    fn quick_add(&mut self, ui: &mut Ui, project: Option<Id>, default_due: Option<NaiveDate>) {
        let mut t = parse(&self.quick, &self.d, self.today);
        let typed = !self.quick.trim().is_empty();
        let w = ui.available_width();
        let resp = egui::Frame::new().fill(surface()).corner_radius(14).inner_margin(Margin::symmetric(4, 3)).show(ui, |ui| {
            ui.visuals_mut().extreme_bg_color = surface();
            ui.visuals_mut().selection.stroke = Stroke::NONE;
            field(ui, &mut self.quick, "Tambah tugas, misalnya: kirim laporan besok ! #kuliah", w - 8.0)
        }).inner;
        if typed {
            if t.project.is_none() { t.project = project; }
            if t.due.is_none() { t.due = default_due; }
            ui.horizontal(|ui| {
                ui.spacing_mut().interact_size.y = 18.0;
                ui.add_space(8.0);
                let mut p = vec![];
                if let Some(d) = t.due { p.push(near(d, self.today)); }
                if t.repeat != Repeat::No { p.push(repeat_name(t.repeat).into()); }
                if t.star { p.push("Penting".into()); }
                if let Some(c) = get(&self.d.cats, t.cat) { p.push(label(&self.d.cats, c.id, "Kategori", &c.name)); }
                if let Some(c) = get(&self.d.projects, t.project) { p.push(label(&self.d.projects, c.id, "Proyek", &c.name)); }
                ui.label(dim(format!("Enter: \"{}\"{}{}", t.title, if p.is_empty() { "" } else { "  ·  " }, p.join("  ·  "))));
            });
        }
        if typed && resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            t.id = self.d.id();
            if t.day == 0 { t.day = t.due.map_or(0, |d| d.day()); }
            self.d.tasks.push(t);
            self.quick.clear();
            resp.request_focus();
        }
    }

    fn task_row(&self, ui: &mut Ui, t: &Task, last: bool, in_project: bool, acts: &mut Vec<Act>) {
        let mut sub = vec![];
        if let Some(c) = get(&self.d.cats, t.cat) { sub.push((label(&self.d.cats, c.id, "Kategori", &c.name), deep(rgb(c.color)))); }
        if !in_project { if let Some(p) = get(&self.d.projects, t.project) { sub.push((label(&self.d.projects, p.id, "Proyek", &p.name), deep(rgb(p.color)))); } }
        if t.repeat != Repeat::No { sub.push((repeat_name(t.repeat).into(), muted())); }
        if !t.note.is_empty() { sub.push((hid(&t.note), muted())); }
        let right = match t.done { Some(d) => Some((near(d, self.today), muted())), None => t.due.map(|d| (near(d, self.today), due_color(d, self.today))) };
        let h = row(ui, ("tugas", t.id), Row { title: &hid(&t.title), sub, right, tick: Some((t.done.is_some(), accent())), star: t.star && t.done.is_none(), strike: t.done.is_some(), last, ..Default::default() });
        if h.tick { acts.push(if t.done.is_some() { Act::Reopen(t.id) } else { Act::Finish(t.id) }); }
        if h.open { acts.push(Act::Edit(Edit::Task(t.clone()))); }
    }
    fn task_group(&self, ui: &mut Ui, title: &str, c: Color32, v: &[&Task], in_project: bool, acts: &mut Vec<Act>) {
        if v.is_empty() { return; }
        section(ui, title, c);
        group().show(ui, |ui| { ui.spacing_mut().item_spacing.y = 0.0; for (i, t) in v.iter().enumerate() { self.task_row(ui, t, i + 1 == v.len(), in_project, acts); } });
    }
    fn wait_row(&self, ui: &mut Ui, w: &Wait, last: bool, acts: &mut Vec<Act>) {
        let mut sub = vec![(if w.who.is_empty() { "Belum ada namanya".into() } else { hid(&w.who) }, deep(rgb([88, 86, 214])))];
        if let Some(p) = get(&self.d.projects, w.project) { sub.push((label(&self.d.projects, p.id, "Proyek", &p.name), deep(rgb(p.color)))); }
        if w.asked > 0 { sub.push((format!("sudah ditagih {}x", w.asked), muted())); }
        let due = w.due.filter(|_| w.done.is_none());
        let late = due.is_some_and(|d| d <= self.today);
        let y0 = ui.cursor().top();
        let right = match due { Some(_) if late => Some((" ".repeat(24), muted())), Some(d) => Some((format!("Tagih {}", mid(d, self.today)), muted())), None => None };
        let h = row(ui, ("nunggu", w.id), Row { title: &hid(&w.what), sub, right, tick: Some((w.done.is_some(), green())), strike: w.done.is_some(), last, ..Default::default() });
        if late {
            let r = Rect::from_min_size(pos2(ui.max_rect().right() - 118.0, y0 + 13.0), vec2(104.0, 32.0));
            let b = Button::new(RichText::new("Sudah kutagih").size(13.0).color(accent())).fill(pick()).min_size(r.size());
            ui.scope(|ui| { ui.spacing_mut().button_padding = vec2(6.0, 4.0); if ui.put(r, b).clicked() { acts.push(Act::Asked(w.id)); } });
            ui.advance_cursor_after_rect(Rect::from_min_max(pos2(ui.max_rect().left(), y0), pos2(ui.max_rect().right(), y0 + 58.0)));
        }
        if h.tick { acts.push(Act::WaitDone(w.id)); }
        if h.open { acts.push(Act::Edit(Edit::Wait(w.clone()))); }
    }

    // ---------- Hari ini ----------
    fn today_page(&mut self, ui: &mut Ui, acts: &mut Vec<Act>) {
        let t = self.today;
        let sub = self.d.summary(t).map_or("Semua beres untuk hari ini.".into(), |s| format!("Masih ada {s}."));
        self.header(ui, &long(t), &sub, None);
        scroll("hari-ini").show(ui, |ui| {
            let side = 288.0;
            let w = ui.available_width() - side - 18.0;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                ui.allocate_ui_with_layout(vec2(w, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(w);
                    self.quick_add(ui, None, Some(t));
                    self.titip_card(ui);
                    let due = self.d.due_tasks(t);
                    let (late, now): (Vec<_>, Vec<_>) = due.into_iter().partition(|x| x.due.is_some_and(|d| d < t));
                    self.task_group(ui, "Terlambat", danger(), &late, false, acts);
                    if now.is_empty() && late.is_empty() {
                        ui.add_space(6.0);
                        empty(ui, fi::CHECK_CIRCLE, "Belum ada tugas untuk hari ini", "Ketik di atas untuk menambahkan.");
                    }
                    self.task_group(ui, "Tugas", ink(), &now, false, acts);
                    let ps = self.d.due_posts(t);
                    if !ps.is_empty() {
                        section(ui, "Jadwal posting", ink());
                        group().show(ui, |ui| { ui.spacing_mut().item_spacing.y = 0.0; for (i, p) in ps.iter().enumerate() { self.post_row(ui, p, i + 1 == ps.len(), acts); } });
                    }
                    let cs = self.d.due_contents(t);
                    if !cs.is_empty() {
                        section(ui, "Konten", ink());
                        group().show(ui, |ui| { ui.spacing_mut().item_spacing.y = 0.0; for (i, c) in cs.iter().enumerate() {
                            let a = get(&self.d.accounts, c.account);
                            let mut sub = vec![(STAGES[c.stage].to_string(), muted())];
                            if let Some(a) = a { sub.insert(0, (acc_name(&a.name), deep(rgb(a.color)))); }
                            let d = c.due.unwrap_or(t);
                            if row(ui, ("konten", c.id), Row { title: &hid(&c.title), sub, badge: Some((fi::VIDEO_CAMERA, a.map_or(muted(), |a| rgb(a.color)))), right: Some((near(d, t), due_color(d, t))), last: i + 1 == cs.len(), ..Default::default() }).open { acts.push(Act::Edit(Edit::Content((*c).clone()))); }
                        } });
                    }
                    let ws = self.d.due_waits(t);
                    if !ws.is_empty() {
                        section(ui, "Perlu ditagih", ink());
                        group().show(ui, |ui| { ui.spacing_mut().item_spacing.y = 0.0; for (i, x) in ws.iter().enumerate() { self.wait_row(ui, x, i + 1 == ws.len(), acts); } });
                    }
                    let done: Vec<_> = self.d.tasks.iter().filter(|x| x.done == Some(t)).collect();
                    self.task_group(ui, &format!("Sudah selesai ({})", done.len()), muted(), &done, false, acts);
                    ui.add_space(70.0);
                });
                ui.allocate_ui_with_layout(vec2(side, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(side);
                    if !self.d.routines.is_empty() {
                        card().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let day = self.focus_today();
                            ui.horizontal(|ui| { ui.label(bold("Fokus").size(15.0)); if day >= 60 { ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(dim(format!("{} hari ini", crate::focus::dur(day))))); } });
                            for r in self.d.routines.iter().take(5) { self.focus_mini(ui, r, acts); }
                        });
                        ui.add_space(6.0);
                    }
                    let mut ps: Vec<_> = self.d.projects.iter().filter(|p| !p.closed && p.date.is_some()).collect();
                    ps.sort_by_key(|p| p.date);
                    if !ps.is_empty() {
                        card().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(bold("Hitung mundur").size(15.0));
                            for p in ps.iter().take(5) { self.count_down(ui, p, acts); }
                        });
                    }
                });
            });
        });
    }
    fn focus_mini(&self, ui: &mut Ui, r: &Routine, acts: &mut Vec<Act>) {
        let t = self.today;
        let (q, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
        let c = rgb(r.color);
        let live = self.d.run.as_ref().is_some_and(|x| x.tag == r.id);
        let day = self.d.spent(r.id, t, t + Duration::days(1));
        let p = ui.painter().clone();
        if resp.hovered() { p.rect_filled(q.expand2(vec2(8.0, 0.0)), 10.0, glow()); }
        p.circle_filled(pos2(q.left() + 7.0, q.center().y), 5.0, c);
        let sub = if live { "berjalan".into() } else if day >= 60 { crate::focus::dur(day) } else { String::new() };
        let e = p.text(pos2(q.right() - if live { 2.0 } else { 40.0 }, q.center().y), Align2::RIGHT_CENTER, sub, reg(12.5), if live { accent() } else { muted() }).left() - 8.0;
        line_text(&p, pos2(q.left() + 24.0, q.center().y), &hid(&r.name), reg(14.5), ink(), e - q.left() - 24.0, false);
        if resp.on_hover_text("Buka Fokus").clicked() { acts.push(Act::Go(Page::Focus)); }
        if !live {
            let b = Rect::from_center_size(pos2(q.right() - 15.0, q.center().y), vec2(30.0, 30.0));
            let x = ui.interact(b, ui.id().with(("mulai", r.id)), Sense::click());
            p.circle_filled(b.center(), 14.0, if x.hovered() { strong(c) } else { tint(c, 0.16) });
            p.text(b.center() + vec2(1.0, 0.0), Align2::CENTER_CENTER, fi::PLAY, full(13.0), if x.hovered() { Color32::WHITE } else { deep(c) });
            if x.on_hover_text("Mulai timer").clicked() { acts.push(Act::Start(r.id)); }
        }
    }
    fn count_down(&self, ui: &mut Ui, p: &Project, acts: &mut Vec<Act>) {
        let (q, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::click());
        if resp.hovered() { ui.painter().rect_filled(q.expand2(vec2(8.0, 0.0)), 10.0, glow()); }
        let d = p.date.unwrap_or(self.today);
        let n = (d - self.today).num_days();
        let b = Rect::from_min_size(pos2(q.left(), q.center().y - 19.0), vec2(44.0, 38.0));
        let c = if n < 0 { danger() } else { rgb(p.color) };
        ui.painter().rect_filled(b, 10.0, tint(c, 0.14));
        ui.painter().text(b.center() - vec2(0.0, 5.0), Align2::CENTER_CENTER, n.abs(), bold_f(17.0), deep(c));
        ui.painter().text(b.center() + vec2(0.0, 11.0), Align2::CENTER_CENTER, if n < 0 { "lewat" } else { "hari" }, reg(10.5), deep(c));
        line_text(ui.painter(), pos2(q.left() + 56.0, q.center().y - 8.5), &label(&self.d.projects, p.id, "Proyek", &p.name), reg(14.5), ink(), q.width() - 56.0, false);
        line_text(ui.painter(), pos2(q.left() + 56.0, q.center().y + 9.5), &format!("{} {} {}", d.day(), &BULAN[d.month0() as usize], d.year()), reg(12.5), muted(), q.width() - 56.0, false);
        if resp.clicked() { acts.push(Act::Project(p.id)); }
    }

    // ---------- Kotak masuk ----------
    fn inbox_page(&mut self, ui: &mut Ui, acts: &mut Vec<Act>) {
        self.header(ui, "Kotak masuk", "Pilah catatanmu jadi tugas, ide, atau hal yang ditunggu.", None);
        scroll("masuk").show(ui, |ui| {
            if self.d.inbox.is_empty() { return empty(ui, fi::TRAY, "Kosong", &format!("Tekan {} dari aplikasi mana pun untuk mencatat.", win::HOTKEY)); }
            for n in self.d.inbox.iter().rev() {
                card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(egui::Label::new(hid(&n.text)).wrap());
                    ui.horizontal(|ui| {
                        for (k, g, t) in [(0, ic::CHECK_CIRCLE, "Tugas"), (1, ic::LIGHTBULB, "Ide konten"), (2, ic::HOURGLASS_MEDIUM, "Nunggu orang")] { if ui.button(format!("{g}  {t}")).clicked() { acts.push(Act::Sort(n.id, k)); } }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon_btn(ui, ic::TRASH, "Hapus", muted()).clicked() { acts.push(Act::DropNote(n.id)); }
                            if let Some(d) = n.at { ui.label(dim(near(d, self.today))); }
                        });
                    });
                });
            }
            ui.add_space(70.0);
        });
    }

    // ---------- Tugas ----------
    fn tasks_page(&mut self, ui: &mut Ui, acts: &mut Vec<Act>) {
        if self.header(ui, "Tugas", "", Some("Tugas baru")) { acts.push(Act::New(Edit::Task(Task { cat: self.cat, ..Default::default() }))); }
        self.quick_add(ui, None, None);
        ui.add_space(2.0);
        let cats = shown(&self.d.cats, "Kategori");
        if let Some(a) = chips(ui, &mut self.cat, &cats) { acts.push(tag_act(a, Edit::Cat)); }
        scroll("tugas").show(ui, |ui| {
            let t = self.today;
            let mut v: Vec<_> = self.d.open().filter(|x| self.cat.is_none() || x.cat == self.cat).collect();
            v.sort_by_key(|x| (x.due.unwrap_or(NaiveDate::MAX), !x.star, x.id));
            if v.is_empty() { ui.add_space(6.0); empty(ui, fi::CHECK_CIRCLE, "Tidak ada tugas di sini", ""); }
            let part = |f: &dyn Fn(Option<i64>) -> bool| v.iter().filter(|x| f(x.due.map(|d| (d - t).num_days()))).copied().collect::<Vec<_>>();
            self.task_group(ui, "Terlambat", danger(), &part(&|n| n.is_some_and(|n| n < 0)), false, acts);
            self.task_group(ui, "Hari ini", ink(), &part(&|n| n == Some(0)), false, acts);
            self.task_group(ui, "7 hari ke depan", ink(), &part(&|n| n.is_some_and(|n| (1..=7).contains(&n))), false, acts);
            self.task_group(ui, "Nanti", ink(), &part(&|n| n.is_some_and(|n| n > 7)), false, acts);
            self.task_group(ui, "Tanpa tanggal", ink(), &part(&|n| n.is_none()), false, acts);
            let mut done: Vec<_> = self.d.tasks.iter().filter(|x| x.done.is_some() && (self.cat.is_none() || x.cat == self.cat)).collect();
            done.sort_by_key(|x| std::cmp::Reverse((x.done, x.id)));
            if !done.is_empty() {
                ui.add_space(8.0);
                if ui.add(quiet(&format!("{}  Selesai ({})", if self.show_done { ic::CARET_DOWN } else { ic::CARET_RIGHT }, done.len()), muted())).clicked() { self.show_done ^= true; }
                if self.show_done { done.truncate(50); self.task_group(ui, "50 terakhir", muted(), &done, false, acts); }
            }
            ui.add_space(70.0);
        });
    }

    // ---------- Proyek ----------
    fn projects_page(&mut self, ui: &mut Ui, acts: &mut Vec<Act>) {
        if let Some(p) = get(&self.d.projects, self.open_project).cloned() { return self.project_page(ui, p, acts); }
        if self.header(ui, "Proyek", "", Some("Proyek baru")) { acts.push(Act::New(Edit::Project(Project { color: BLUE, ..Default::default() }))); }
        scroll("proyek").show(ui, |ui| {
            let mut v: Vec<_> = self.d.projects.iter().filter(|p| !p.closed).collect();
            v.sort_by_key(|p| p.date.unwrap_or(NaiveDate::MAX));
            if v.is_empty() { empty(ui, fi::FLAG, "Belum ada proyek", "Proyek punya tanggal target dan daftar tugasnya sendiri."); }
            self.project_grid(ui, &v, acts);
            let c: Vec<_> = self.d.projects.iter().filter(|p| p.closed).collect();
            if !c.is_empty() {
                ui.add_space(8.0);
                if ui.add(quiet(&format!("{}  Sudah ditutup ({})", if self.show_closed { ic::CARET_DOWN } else { ic::CARET_RIGHT }, c.len()), muted())).clicked() { self.show_closed ^= true; }
                if self.show_closed { self.project_grid(ui, &c, acts); }
            }
            ui.add_space(70.0);
        });
    }
    fn progress(&self, id: Id) -> (usize, usize) {
        let v: Vec<_> = self.d.tasks.iter().filter(|t| t.project == Some(id)).collect();
        (v.iter().filter(|t| t.done.is_some()).count(), v.len())
    }
    /// Kemajuan yang ditampilkan: targetnya kalau ada, kalau tidak jumlah tugas yang selesai.
    fn goal_or_tasks(&self, p: &Project) -> (usize, usize, &'static str) {
        if p.target > 0 { return (self.d.reached(p) as usize, p.target as usize, if p.account.is_some() { "konten tayang" } else { "tercapai" }); }
        let (a, b) = self.progress(p.id);
        (a, b, "tugas selesai")
    }
    fn project_grid(&self, ui: &mut Ui, v: &[&Project], acts: &mut Vec<Act>) {
        let n = ((ui.available_width() + 12.0) / 300.0).floor().max(1.0) as usize;
        let w = (ui.available_width() - 12.0 * (n - 1) as f32) / n as f32;
        ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
        for line in v.chunks(n) { ui.horizontal(|ui| for p in line {
            let (r, resp) = ui.allocate_exact_size(vec2(w, 132.0), Sense::click());
            let c = rgb(p.color);
            let q = ui.painter();
            q.rect_filled(r, 16.0, if resp.hovered() { glow() } else { surface() });
            if resp.hovered() { q.rect_stroke(r, 16.0, Stroke::new(1.0_f32, hover()), egui::StrokeKind::Inside); }
            let i = Rect::from_min_size(r.min + vec2(16.0, 16.0), vec2(34.0, 34.0));
            q.rect_filled(i, 9.0, c);
            q.text(i.center(), Align2::CENTER_CENTER, fi::FLAG, full(19.0), Color32::WHITE);
            line_text(q, pos2(i.right() + 12.0, i.center().y - 8.5), &label(&self.d.projects, p.id, "Proyek", &p.name), bold_f(15.0), ink(), r.right() - i.right() - 26.0, false);
            let (t, tc) = p.date.map_or(("Tanpa tanggal".into(), muted()), |d| (left(d, self.today), if d < self.today && !p.closed { danger() } else { muted() }));
            line_text(q, pos2(i.right() + 12.0, i.center().y + 10.5), &t, reg(13.0), tc, r.right() - i.right() - 26.0, false);
            let (a, b, what) = self.goal_or_tasks(p);
            let l = Rect::from_min_size(pos2(r.left() + 16.0, r.bottom() - 26.0), vec2(w - 32.0, 7.0));
            q.text(l.left_top() - vec2(0.0, 13.0), Align2::LEFT_CENTER, if b == 0 { "Belum ada tugas".into() } else { format!("{a} dari {b} {what}") }, reg(12.5), muted());
            q.rect_filled(l, 3.5, fill());
            if a > 0 { q.rect_filled(l.with_max_x(l.left() + (l.width() * (a as f32 / b as f32).min(1.0)).max(7.0)), 3.5, c); }
            if resp.clicked() { acts.push(Act::Project(p.id)); }
        }); }
    }
    fn memo_list(&self, ui: &mut Ui, v: &[Memo], acts: &mut Vec<Act>) {
        scroll("catatan-proyek").show(ui, |ui| {
            if v.is_empty() { empty(ui, fi::NOTE_PENCIL, "Belum ada catatan", "Simpan hasil rapat, link, atau hal penting proyek ini."); }
            let n = ((ui.available_width() + 12.0) / 300.0).floor().max(1.0) as usize;
            let w = (ui.available_width() - 12.0 * (n - 1) as f32) / n as f32;
            ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
            for line in v.chunks(n) { ui.horizontal(|ui| for m in line {
                let (r, resp) = ui.allocate_exact_size(vec2(w, 160.0), Sense::click());
                let q = ui.painter();
                q.rect_filled(r, 16.0, surface());
                if resp.hovered() { q.rect_stroke(r, 16.0, Stroke::new(1.0_f32, hover()), egui::StrokeKind::Inside); }
                let mut y = r.top() + 16.0;
                if !m.title.trim().is_empty() { line_text(q, pos2(r.left() + 16.0, y + 8.0), &hid(&m.title), bold_f(15.0), ink(), w - 32.0, false); y += 25.0; }
                let mut job = egui::text::LayoutJob::simple(hid(m.text.trim()), reg(13.5), soft_ink(), w - 32.0);
                job.wrap.max_rows = ((r.bottom() - 34.0 - y) / 17.0) as usize;
                q.galley(pos2(r.left() + 16.0, y), q.layout_job(job), ink());
                if let Some(d) = m.at { q.text(pos2(r.left() + 16.0, r.bottom() - 17.0), Align2::LEFT_CENTER, near(d, self.today), reg(12.0), muted()); }
                if resp.clicked() { acts.push(Act::Edit(Edit::Memo(m.clone()))); }
            }); }
            ui.add_space(70.0);
        });
    }
    fn project_page(&mut self, ui: &mut Ui, p: Project, acts: &mut Vec<Act>) {
        if ui.add(quiet(&format!("{}  Semua proyek", ic::CARET_LEFT), accent())).clicked() { self.open_project = None; }
        let sub = p.date.map_or(String::new(), |d| format!("{} {} · {}", long(d), d.year(), left(d, self.today)));
        if self.header(ui, &label(&self.d.projects, p.id, "Proyek", &p.name), &sub, Some("Ubah proyek")) { acts.push(Act::Edit(Edit::Project(p.clone()))); }
        if p.target > 0 {
            let n = self.d.reached(&p);
            card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(bold(format!("{n} / {}", p.target)).size(22.0));
                    ui.label(dim(match get(&self.d.accounts, p.account) { _ if n >= p.target => "Tercapai!".to_string(), Some(a) => format!("{} lagi, bertambah sendiri dari konten {}", p.target - n, acc_name(&a.name)), None => format!("{} lagi", p.target - n) }));
                    if p.account.is_none() { ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.add(Button::new(RichText::new(format!("{}  Tambah satu", ic::PLUS)).color(accent())).fill(pick())).clicked() { if let Some(x) = self.d.projects.iter_mut().find(|x| x.id == p.id) { x.start += 1; } }
                        if p.start > 0 && ui.add(Button::new(ic::MINUS).fill(fill())).on_hover_text("Kurangi satu").clicked() { if let Some(x) = self.d.projects.iter_mut().find(|x| x.id == p.id) { x.start -= 1; } }
                    }); }
                });
                let w = ui.available_width();
                bar(ui, w, n as f32 / p.target as f32, rgb(p.color));
            });
        }
        let (a, b) = self.progress(p.id);
        if b > 0 { ui.horizontal(|ui| { bar(ui, 260.0, a as f32 / b as f32, rgb(p.color)); ui.label(dim(format!("{a} dari {b} selesai"))); }); }
        if !p.note.is_empty() { ui.add(egui::Label::new(RichText::new(hid(&p.note)).color(muted())).wrap()); }
        let mut ms: Vec<_> = self.d.memos.iter().filter(|m| m.project == p.id).cloned().collect();
        ms.sort_by_key(|m| std::cmp::Reverse((m.at, m.id)));
        let label = if ms.is_empty() { "Catatan".to_string() } else { format!("Catatan ({})", ms.len()) };
        ui.horizontal(|ui| {
            segmented(ui, &mut self.memos, &[(false, "Tugas"), (true, &label)], 260.0);
            if self.memos && ui.add(Button::new(RichText::new(format!("{}  Catatan baru", ic::PLUS)).color(accent())).fill(pick())).clicked() { acts.push(Act::New(Edit::Memo(Memo { project: p.id, ..Default::default() }))); }
        });
        if self.memos { return self.memo_list(ui, &ms, acts); }
        self.quick_add(ui, Some(p.id), None);
        scroll("isi-proyek").show(ui, |ui| {
            let mut v: Vec<_> = self.d.open().filter(|t| t.project == Some(p.id)).collect();
            v.sort_by_key(|x| (x.due.unwrap_or(NaiveDate::MAX), !x.star, x.id));
            if v.is_empty() { empty(ui, fi::LIST_CHECKS, "Belum ada tugas yang tersisa", "Pecah proyeknya jadi langkah kecil di isian atas."); }
            self.task_group(ui, "Tugas", ink(), &v, true, acts);
            let w: Vec<_> = self.d.waits.iter().filter(|w| w.done.is_none() && w.project == Some(p.id)).collect();
            if !w.is_empty() { section(ui, "Nunggu orang", ink()); group().show(ui, |ui| { ui.spacing_mut().item_spacing.y = 0.0; for (i, x) in w.iter().enumerate() { self.wait_row(ui, x, i + 1 == w.len(), acts); } }); }
            let done: Vec<_> = self.d.tasks.iter().filter(|t| t.project == Some(p.id) && t.done.is_some()).collect();
            self.task_group(ui, "Selesai", muted(), &done, true, acts);
            ui.add_space(70.0);
        });
    }

    // ---------- Nunggu orang ----------
    fn waits_page(&mut self, ui: &mut Ui, acts: &mut Vec<Act>) {
        if self.header(ui, "Nunggu orang", "Hal yang bolanya lagi di orang lain.", Some("Tambah")) { acts.push(Act::New(Edit::Wait(Wait { due: Some(self.today + Duration::days(3)), ..Default::default() }))); }
        scroll("nunggu").show(ui, |ui| {
            let mut v: Vec<_> = self.d.waits.iter().filter(|w| w.done.is_none()).collect();
            v.sort_by_key(|w| w.due.unwrap_or(NaiveDate::MAX));
            if v.is_empty() { return_empty(ui); }
            let (now, later): (Vec<_>, Vec<_>) = v.into_iter().partition(|w| w.due.is_some_and(|d| d <= self.today));
            let mut done: Vec<_> = self.d.waits.iter().filter(|w| w.done.is_some()).collect();
            done.sort_by_key(|w| std::cmp::Reverse(w.done));
            done.truncate(20);
            for (t, c, v) in [("Waktunya ditagih", danger(), now), ("Masih ditunggu", ink(), later), ("Sudah beres", muted(), done)] {
                if v.is_empty() { continue; }
                section(ui, t, c);
                group().show(ui, |ui| { ui.spacing_mut().item_spacing.y = 0.0; for (i, x) in v.iter().enumerate() { self.wait_row(ui, x, i + 1 == v.len(), acts); } });
            }
            ui.add_space(70.0);
        });
        fn return_empty(ui: &mut Ui) { empty(ui, fi::HOURGLASS_MEDIUM, "Tidak ada yang ditunggu", "Catat siapa, apa, dan kapan mau ditagih."); }
    }

    // ---------- Rutinitas ----------
    // ---------- Papan konten ----------
    fn board_page(&mut self, ui: &mut Ui, acts: &mut Vec<Act>) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(bold(if self.report { "Laporan konten" } else { "Papan konten" }).size(28.0));
                ui.label(RichText::new(match (self.report, self.d.views_at) { (true, Some(t)) => format!("View terakhir diambil {}, {}.", near(t.date(), self.today).to_lowercase(), crate::social::clock(t)), (true, None) => "Ambil view dari akunmu, atau isi sendiri di daftar.".into(), _ => "Tarik kartunya ke tahap berikutnya.".to_string() }).size(14.0).color(muted()));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(primary(if self.report { "Catat konten" } else { "Konten baru" })).clicked() {
                    let c = Content { account: self.acc, ..Default::default() };
                    acts.push(Act::New(Edit::Content(if self.report { Content { stage: LIVE, posted: Some(self.today), ..c } } else { c })));
                }
                ui.add_space(6.0);
                segmented(ui, &mut self.report, &[(false, "Papan"), (true, "Laporan")], 190.0);
            });
        });
        ui.add_space(8.0);
        if self.report { return self.report_page(ui, acts); }
        let tags = shown_acc(&self.d.accounts);
        if let Some(a) = chips(ui, &mut self.acc, &tags) { acts.push(tag_act(a, Edit::Account)); }
        ui.add_space(4.0);
        let gap = 8.0;
        let w = ((ui.available_width() - gap * 5.0) / 6.0).max(142.0);
        let h = ui.available_height() - 16.0;
        let mouse = ui.input(|i| i.pointer.latest_pos());
        let drop = self.drag.is_some() && ui.input(|i| i.pointer.any_released());
        let mut lift = None;
        egui::ScrollArea::horizontal().id_salt("papan").auto_shrink(false).show(ui, |ui| ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (s, name) in STAGES.iter().enumerate() {
                let mut v: Vec<_> = self.d.contents.iter().filter(|c| c.stage == s && (self.acc.is_none() || c.account == self.acc)).collect();
                if s == LIVE { v.sort_by_key(|c| std::cmp::Reverse((c.posted, c.id))); } else { v.sort_by_key(|c| (c.due.unwrap_or(NaiveDate::MAX), c.id)); }
                let n = v.len();
                v.truncate(60);
                let (r, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
                let over = self.drag.is_some() && mouse.is_some_and(|m| r.contains(m));
                ui.painter().rect_filled(r, 14.0, if over { pick() } else { column() });
                if over && drop { if let Some(id) = self.drag { acts.push(Act::Stage(id, s)); } }
                ui.painter().text(r.min + vec2(12.0, 20.0), Align2::LEFT_CENTER, name, bold_f(13.5), ink());
                ui.painter().text(pos2(r.right() - 12.0, r.top() + 20.0), Align2::RIGHT_CENTER, n, reg(13.0), muted());
                let mut c = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(r.min + vec2(6.0, 38.0), r.max - vec2(6.0, 6.0))).layout(Layout::top_down(Align::Min)).id_salt(("kolom", s)));
                egui::ScrollArea::vertical().id_salt(s).auto_shrink(false).show(&mut c, |ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    for x in v {
                        let held = self.drag == Some(x.id);
                        let (resp, next) = self.content_card(ui, x, held);
                        if resp.drag_started() { lift = Some(x.id); }
                        if next { acts.push(Act::Stage(x.id, s + 1)); } else if resp.clicked() { acts.push(Act::Edit(Edit::Content(x.clone()))); }
                    }
                });
            }
        }));
        if let (Some(c), Some(m)) = (self.drag.and_then(|i| get(&self.d.contents, Some(i))), mouse) {
            egui::Area::new("terbawa".into()).order(egui::Order::Tooltip).fixed_pos(m - vec2(w * 0.5, 20.0)).interactable(false).show(ui.ctx(), |ui| { ui.set_width(w - 12.0); self.content_card(ui, c, false); });
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        }
        if let Some(i) = lift { self.drag = Some(i); }
        if ui.input(|i| !i.pointer.any_down()) { self.drag = None; }
    }
    fn content_card(&self, ui: &mut Ui, c: &Content, held: bool) -> (Response, bool) {
        let w = ui.available_width();
        let title = if c.title.is_empty() { "(tanpa judul)".into() } else { hid(&c.title) };
        let g = ui.painter().layout(title, reg(13.5), ink(), w - 22.0);
        let a = get(&self.d.accounts, c.account);
        let h = g.size().y + 22.0 + if a.is_some() { 18.0 } else { 0.0 } + if c.due.is_some() || c.posted.is_some() { 20.0 } else { 0.0 };
        let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click_and_drag());
        let p = ui.painter().clone();
        if held { p.rect_stroke(r, 11.0, Stroke::new(1.0_f32, hover()), egui::StrokeKind::Inside); return (resp, false); }
        p.rect_filled(r, 11.0, surface());
        let mut y = r.top() + 11.0;
        if let Some(a) = a {
            p.circle_filled(pos2(r.left() + 15.0, y + 6.0), 4.0, rgb(a.color));
            line_text(&p, pos2(r.left() + 24.0, y + 6.0), &acc_name(&a.name), reg(11.5), deep(rgb(a.color)), w - 34.0, false);
            y += 18.0;
        }
        let gh = g.size().y;
        p.galley(pos2(r.left() + 11.0, y), g, ink());
        y += gh + 11.0;
        if let Some(d) = c.posted.or(c.due) { p.text(pos2(r.left() + 11.0, y), Align2::LEFT_CENTER, near(d, self.today), reg(12.0), if c.posted.is_some() { green() } else { due_color(d, self.today) }); }
        // Tombol maju satu tahap, untuk yang tidak mau menarik.
        let mut next = false;
        if c.stage < LIVE && ui.rect_contains_pointer(r) {
            let b = Rect::from_center_size(pos2(r.right() - 16.0, r.bottom() - 16.0), vec2(24.0, 24.0));
            let k = ui.interact(b, resp.id.with("maju"), Sense::click()).on_hover_text(format!("Pindah ke {}", STAGES[c.stage + 1]));
            p.circle_filled(b.center(), 12.0, if k.hovered() { accent() } else { pick() });
            p.text(b.center(), Align2::CENTER_CENTER, ic::ARROW_RIGHT, reg(13.0), if k.hovered() { Color32::WHITE } else { accent() });
            next = k.clicked();
        }
        (resp, next)
    }

    // ---------- Bank ide ----------
    fn ideas_page(&mut self, ui: &mut Ui, acts: &mut Vec<Act>) {
        if self.header(ui, "Bank ide", "Angle yang sudah dipakai turun ke bawah, jadi yang di atas selalu yang segar.", Some("Ide baru")) { acts.push(Act::New(Edit::Idea(Idea { account: self.acc, ..Default::default() }))); }
        let tags = shown_acc(&self.d.accounts);
        ui.horizontal(|ui| {
            egui::Frame::new().fill(surface()).corner_radius(11).show(ui, |ui| { ui.visuals_mut().extreme_bg_color = surface(); field(ui, &mut self.find, "Cari ide atau hook", 220.0) });
            if let Some(a) = chips(ui, &mut self.acc, &tags) { acts.push(tag_act(a, Edit::Account)); }
        });
        scroll("ide").show(ui, |ui| {
            let q = self.find.trim().to_lowercase();
            let v: Vec<_> = self.d.ideas.iter().filter(|i| (self.acc.is_none() || i.account == self.acc) && (q.is_empty() || [&i.text, &i.hook, &i.topic].iter().any(|s| s.to_lowercase().contains(&q)))).collect();
            if v.is_empty() { ui.add_space(4.0); return empty(ui, fi::LIGHTBULB, if self.d.ideas.is_empty() { "Belum ada ide" } else { "Tidak ada yang cocok" }, "Kelompokkan per topik, misalnya \"Tips pemula\"."); }
            let mut groups: Vec<(&str, Vec<&Idea>)> = vec![];
            for i in v { let k = i.topic.trim(); match groups.iter_mut().find(|g| g.0.to_lowercase() == k.to_lowercase()) { Some(g) => g.1.push(i), None => groups.push((k, vec![i])) } }
            groups.sort_by_key(|g| (g.0.is_empty(), g.0.to_lowercase()));
            for (k, mut v) in groups {
                v.sort_by_key(|i| (i.used.last().copied(), std::cmp::Reverse(i.id)));
                let fresh = v.iter().filter(|i| i.used.is_empty()).count();
                section(ui, &format!("{}  ·  {fresh} belum dipakai", if k.is_empty() { "Tanpa topik".into() } else { hid(k) }), if fresh == 0 { danger() } else { ink() });
                group().show(ui, |ui| { ui.spacing_mut().item_spacing.y = 0.0; let n = v.len(); for (j, i) in v.into_iter().enumerate() {
                    let y0 = ui.cursor().top();
                    let mut sub = vec![];
                    if let Some(a) = get(&self.d.accounts, i.account) { sub.push((acc_name(&a.name), deep(rgb(a.color)))); }
                    if !i.hook.is_empty() { sub.push((format!("Hook: {}", hid(&i.hook)), muted())); }
                    sub.push(match i.used.last() { Some(d) => (format!("dipakai {}x, terakhir {}", i.used.len(), mid(*d, self.today)), muted()), None => ("belum dipakai".into(), green()) });
                    let h = row(ui, ("ide", i.id), Row { title: &hid(&i.text), sub, right: Some((" ".repeat(26), muted())), last: j + 1 == n, ..Default::default() });
                    let r = Rect::from_min_size(pos2(ui.max_rect().right() - 124.0, y0 + 13.0), vec2(110.0, 32.0));
                    ui.scope(|ui| { ui.spacing_mut().button_padding = vec2(6.0, 4.0); if ui.put(r, Button::new(RichText::new("Jadikan konten").size(13.0).color(accent())).fill(pick()).min_size(r.size())).clicked() { acts.push(Act::UseIdea(i.id)); } });
                    ui.advance_cursor_after_rect(Rect::from_min_max(pos2(ui.max_rect().left(), y0), pos2(ui.max_rect().right(), y0 + 58.0)));
                    if h.open { acts.push(Act::Edit(Edit::Idea(i.clone()))); }
                } });
            }
            ui.add_space(70.0);
        });
    }

    // ---------- Pengaturan ----------
    /// Sambungan ke HP: pasang, QR, dan statusnya.
    fn phone_card(&mut self, ui: &mut Ui) {
        use crate::sync;
        let l = sync::link();
        ui.label(bold("Kerjain di HP").size(15.0));
        if self.hp_wait {
            ui.ctx().request_repaint_after(std::time::Duration::from_secs(2));
            if sync::installed() { self.hp_wait = false; self.hp_qr = true; sync::note(&self.d); self.say(ui.ctx(), "Terpasang. Tinggal scan QR dari HP", None); return; }
            ui.horizontal(|ui| { ui.add(egui::Spinner::new().size(16.0).color(accent())); ui.label("Menunggu pemasangan di jendela hitam selesai."); });
            ui.label(dim("Masuk ke Cloudflare di browser, cocokkan kodenya, lalu setujui. QR-nya muncul sendiri di sini."));
            ui.horizontal(|ui| {
                field(ui, &mut self.hp_url, "Atau tempel alamat ...workers.dev", 300.0);
                if ui.button("Pakai").clicked() { if sync::set_url(&self.hp_url) { self.hp_wait = false; self.hp_qr = true; sync::note(&self.d); } else { self.warn = Some("Alamatnya belum benar. Contohnya https://kerjain.nama.workers.dev".into()); } }
                if ui.add(quiet("Batal", muted())).clicked() { self.hp_wait = false; }
            });
            return;
        }
        let mut go = None;
        if !l.ready() {
            ui.label(dim("Semua halaman kerja bisa dibuka di HP dan selalu sama dengan laptop. Gratis, pakai akun Cloudflare-mu sendiri. Isinya dikunci dulu sebelum dikirim, dan login akun sosmed tidak ikut."));
            if ui.add(primary("Siapkan")).clicked() { go = Some(false); }
        } else {
            let s = sync::status();
            let (t, c) = match (&s.err, s.ok) { (Some(e), _) => (e.clone(), danger()), (_, Some(t)) => (format!("Tersambung. Terakhir disamakan jam {}.", crate::social::clock(t)), muted()), _ => ("Menyambungkan...".into(), muted()) };
            ui.label(dim(match &l.phone { Some(p) if s.err.is_none() => format!("{p} sudah dipasangkan. {t}"), _ => t }).color(c));
            if self.hp_qr || l.phone.is_none() {
                ui.horizontal(|ui| {
                    qr(ui, &l.code(), 190.0);
                    ui.add_space(8.0);
                    ui.vertical(|ui| { ui.add_space(20.0); for t in ["1. Buka kamera HP, arahkan ke QR ini.", "2. Tekan tautan yang muncul. Datanya langsung masuk.", "3. Tambahkan ke layar utama supaya seperti aplikasi."] { ui.label(t); } ui.label(dim("Siapa pun yang memindai QR ini bisa membuka datamu, jadi jangan dibagikan.")); });
                });
            }
            ui.horizontal(|ui| {
                if l.stale() && ui.add(primary("Perbarui versi HP")).clicked() { go = Some(false); }
                if l.phone.is_some() && ui.button(if self.hp_qr { "Sembunyikan QR" } else { "Tampilkan QR" }).clicked() { self.hp_qr ^= true; }
                if ui.button("Salin kode").on_hover_text("Untuk ditempel di HP kalau QR-nya tidak bisa dipindai").clicked() { ui.ctx().copy_text(l.code()); self.say(ui.ctx(), "Kode disalin", None); }
                ui.menu_button(format!("Lainnya  {}", ic::CARET_DOWN), |ui| {
                    ui.set_width(250.0);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    if menu_item(ui, None, "Pasang ulang", false) { go = Some(false); }
                    if menu_item(ui, None, "Ganti kunci (HP lama terputus)", false) { go = Some(true); }
                    if menu_item(ui, None, "Putuskan di laptop ini", false) { sync::unlink(); self.say(ui.ctx(), "Sinkron dimatikan", None); }
                });
            });
        }
        if let Some(new) = go { match sync::install(new) { Ok(()) => { self.hp_wait = true; self.hp_url.clear(); } Err(e) => self.warn = Some(e) } }
    }
    fn settings_page(&mut self, ui: &mut Ui, acts: &mut Vec<Act>) {
        self.header(ui, "Pengaturan", "", None);
        scroll("atur").show(ui, |ui| {
            card().show(ui, |ui| { ui.set_width(ui.available_width()); self.phone_card(ui); });
            {
                card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(bold("Kategori tugas").size(15.0));
                    ui.label(dim("Ketik # lalu namanya saat menambah tugas."));
                    ui.horizontal_wrapped(|ui| {
                        for x in &self.d.cats {
                            let c = rgb(x.color);
                            if ui.add(Button::new(RichText::new(label(&self.d.cats, x.id, "Kategori", &x.name)).color(deep(c))).fill(tint(c, 0.13)).corner_radius(17)).on_hover_text("Ubah").clicked() { acts.push(Act::Edit(Edit::Cat(x.clone()))); }
                        }
                        if ui.add(Button::new(RichText::new(format!("{}  Tambah", ic::PLUS)).color(accent())).corner_radius(17)).clicked() { acts.push(Act::New(Edit::Cat(Tag { color: BLUE, ..Default::default() }))); }
                    });
                });
            }
            card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(bold("Tampilan").size(15.0));
                segmented(ui, &mut self.d.theme, &[(0, "Terang"), (1, "Gelap"), (2, "Ikut Windows")], 330.0);
            });
            card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(bold("Pengingat").size(15.0));
                ui.label(dim("Muncul di pojok layar kalau masih ada yang belum selesai. Kerjain harus terbuka, boleh dikecilkan."));
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                    for h in 5..24 {
                        let on = self.d.remind.contains(&h);
                        if ui.add(Button::new(RichText::new(format!("{h:02}.00")).size(13.5).color(if on { Color32::WHITE } else { ink() })).fill(if on { accent() } else { fill() }).corner_radius(17)).clicked() { if on { self.d.remind.retain(|x| *x != h); } else { self.d.remind.push(h); self.d.remind.sort(); } }
                    }
                });
            });
            card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(bold("Mode samar").size(15.0));
                ui.label(dim(format!("Menyamarkan nama-nama di halaman Hari ini, dan nama akun di semua halaman, saat ada orang di sekitar. {} dari aplikasi mana pun, atau tombol mata di kiri atas.", win::HOTKEY_SAMAR)));
                let mut on = samar_on();
                if segmented(ui, &mut on, &[(false, "Mati"), (true, "Nyala")], 180.0) { set_samar(on); }
            });
            card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(bold("Catat cepat").size(15.0));
                let ok = !cfg!(windows) || win::HOTKEY_OK.load(std::sync::atomic::Ordering::Relaxed);
                ui.label(if ok { dim(format!("{} dari aplikasi mana pun, atau Ctrl + N di dalam Kerjain.", win::HOTKEY)) } else { dim(format!("{} sudah dipakai aplikasi lain. Pakai Ctrl + N di dalam Kerjain.", win::HOTKEY)).color(danger()) });
            });
            card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(bold("Data dan cadangan").size(15.0));
                ui.label(dim(if crate::sync::link().ready() { "Data ada di laptop ini, dan salinan terkuncinya di Cloudflare-mu untuk HP. Cadangan dibuat otomatis tiap hari, 30 terakhir disimpan." } else { "Semua data ada di laptop ini. Cadangan dibuat otomatis tiap hari kamu memakainya, 30 terakhir disimpan." }));
                ui.horizontal(|ui| {
                    if ui.button("Cadangkan sekarang").clicked() { match backup_now() { Ok(()) => self.say(ui.ctx(), "Cadangan dibuat", None), Err(e) => self.warn = Some(e) } }
                    if ui.button("Buka folder data").clicked() { win::open_dir(&dir()); }
                    ui.menu_button(format!("Pulihkan cadangan  {}", ic::CARET_DOWN), |ui| {
                        ui.set_width(230.0);
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let v = backups();
                        if v.is_empty() { ui.label(dim("Belum ada cadangan.")); }
                        for p in v.iter().take(12) {
                            let n = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                            if menu_item(ui, None, &n, false) { match read(p) {
                                Some(d) => { let was = std::mem::replace(&mut self.d, d); self.say(ui.ctx(), format!("Data {n} dipulihkan"), Some(was)); }
                                None => self.warn = Some("Cadangan itu tidak terbaca.".into()),
                            } }
                        }
                    });
                });
            });
            ui.horizontal(|ui| { ui.add_space(6.0); ui.label(dim(format!("Kerjain {}", env!("CARGO_PKG_VERSION")))); });
            ui.add_space(70.0);
        });
    }
}
fn qr(ui: &mut Ui, t: &str, w: f32) {
    let Ok(q) = qrcodegen::QrCode::encode_text(t, qrcodegen::QrCodeEcc::Medium) else { return };
    let (r, _) = ui.allocate_exact_size(vec2(w, w), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 12.0, Color32::WHITE);
    let px = 1.0 / ui.ctx().pixels_per_point();
    let k = ((w - 20.0) / q.size() as f32 / px).floor() * px;
    let o = r.center() - vec2(1.0, 1.0) * (k * q.size() as f32 / 2.0);
    let o = pos2((o.x / px).round() * px, (o.y / px).round() * px);
    // Digabung per baris supaya tidak ada celah tipis di antara kotaknya.
    for y in 0..q.size() { let mut x = 0; while x < q.size() { let a = x; while x < q.size() && q.get_module(x, y) { x += 1; } if x > a { p.rect_filled(Rect::from_min_max(o + vec2(a as f32, y as f32) * k, o + vec2(x as f32, y as f32 + 1.0) * k), 0.0, Color32::BLACK); } x += 1; } }
}
pub fn repeat_name(r: Repeat) -> &'static str { match r { Repeat::No => "Tidak berulang", Repeat::Daily => "Tiap hari", Repeat::Weekly => "Tiap minggu", Repeat::Monthly => "Tiap bulan" } }
pub fn scroll(id: &str) -> egui::ScrollArea { egui::ScrollArea::vertical().id_salt(id.to_string()).auto_shrink(false) }
pub fn tag_act(a: Tags, f: fn(Tag) -> Edit) -> Act { match a { Tags::Edit(t) => Act::Edit(f(t)), Tags::New => Act::New(f(Tag { color: BLUE, ..Default::default() })) } }
