//! Jendela isian untuk menambah dan mengubah.

use crate::{data::*, kit::*, pages::repeat_name, ui::{modal, App}};
use chrono::Datelike;

#[derive(Clone, PartialEq)]
pub enum Edit { Task(Task), Project(Project), Routine(Routine), Wait(Wait), Content(Content), Idea(Idea), Account(Tag), Cat(Tag), Social(Social), Post(Post), Memo(Memo) }

impl App {
    pub fn editor(&mut self, ctx: &egui::Context) {
        let Some(mut e) = self.edit.take() else { return };
        let new = self.edit_new;
        let today = self.today;
        let focus = std::mem::take(&mut self.focus);
        let (mut save, mut del, mut quit, mut ok) = (false, false, false, false);
        let projects: Vec<Tag> = self.d.projects.iter().filter(|p| !p.closed).map(|p| Tag { id: p.id, name: p.name.clone(), color: p.color, ..Default::default() }).collect();
        const W: f32 = 480.0;
        let mut plan = false;
        let r = modal("ubah", W).show(ctx, |ui| {
            ui.set_width(W);
            let name = match &e { Edit::Task(_) => "tugas", Edit::Project(_) => "proyek", Edit::Routine(_) => "rutinitas", Edit::Wait(_) => "yang ditunggu", Edit::Content(_) => "konten", Edit::Idea(_) => "ide", Edit::Account(_) => "akun", Edit::Cat(_) => "kategori", Edit::Social(_) => "akun", Edit::Post(_) => "jadwal posting", Edit::Memo(_) => "catatan" };
            ui.label(bold(format!("{} {name}", if new { "Tambah" } else { "Ubah" })).size(19.0));
            ui.add_space(2.0);
            let main;
            match &mut e {
                Edit::Task(t) => {
                    main = field(ui, &mut t.title, "Apa yang harus dikerjakan?", W);
                    area(ui, &mut t.note, "Catatan", 3);
                    form(ui, "Tanggal", |ui| { pick_date(ui, &mut t.due, today, "Tanpa tanggal"); choose_of(ui, &mut t.repeat, &[Repeat::No, Repeat::Daily, Repeat::Weekly, Repeat::Monthly].map(|r| (r, repeat_name(r)))); });
                    form(ui, "Kategori", |ui| choose(ui, &mut t.cat, &self.d.cats, "Tanpa kategori"));
                    form(ui, "Proyek", |ui| choose(ui, &mut t.project, &projects, "Tanpa proyek"));
                    form(ui, "Penting", |ui| { let b = Button::new(RichText::new(fi::STAR).font(full(17.0)).color(if t.star { STAR } else { Color32::from_rgb(190, 190, 198) })); if ui.add(b).clicked() { t.star ^= true; } });
                }
                Edit::Project(p) => {
                    main = field(ui, &mut p.name, "Nama proyek", W);
                    area(ui, &mut p.note, "Catatan", 3);
                    form(ui, "Target", |ui| pick_date(ui, &mut p.date, today, "Tanpa tanggal"));
                    form(ui, "Warna", |ui| pick_color(ui, &mut p.color));
                    if !new { form(ui, "Status", |ui| { segmented(ui, &mut p.closed, &[(false, "Berjalan"), (true, "Ditutup")], 220.0); }); }
                }
                Edit::Routine(r) => {
                    main = field(ui, &mut r.name, "Nama rutinitas", W);
                    field(ui, &mut r.note, "Keterangan, misalnya 40-60 menit", W);
                    if segmented(ui, &mut r.kind, &[(Kind::Daily, "Tiap hari"), (Kind::Weekly, "Mingguan"), (Kind::Goal, "Target jumlah")], W) { r.goal = if r.kind == Kind::Goal { 100 } else { 1 }; }
                    match r.kind {
                        Kind::Daily => {}
                        Kind::Weekly => form(ui, "Seminggu", |ui| { ui.add(egui::DragValue::new(&mut r.goal).range(1..=7).suffix(" kali")); }),
                        Kind::Goal => {
                            form(ui, "Target", |ui| { ui.add(egui::DragValue::new(&mut r.goal).range(1..=100_000)); });
                            form(ui, "Sudah jalan", |ui| { ui.add(egui::DragValue::new(&mut r.start).range(0..=100_000)); ui.label(dim("sebelum dicatat di sini")); });
                        }
                    }
                    form(ui, "Warna", |ui| pick_color(ui, &mut r.color));
                }
                Edit::Wait(w) => {
                    main = field(ui, &mut w.who, "Nunggu siapa?", W);
                    field(ui, &mut w.what, "Nunggu apa?", W);
                    form(ui, "Tagih", |ui| pick_date(ui, &mut w.due, today, "Tidak usah diingatkan"));
                    form(ui, "Proyek", |ui| choose(ui, &mut w.project, &projects, "Tanpa proyek"));
                }
                Edit::Content(c) => {
                    main = field(ui, &mut c.title, "Judul konten", W);
                    field(ui, &mut c.hook, "Hook 3 detik pertama", W);
                    egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| area(ui, &mut c.script, "Naskah atau catatan", 6));
                    form(ui, "Akun", |ui| choose(ui, &mut c.account, &self.d.accounts, "Tanpa akun"));
                    form(ui, "Tenggat", |ui| pick_date(ui, &mut c.due, today, "Tanpa tanggal"));
                    form(ui, "Tahap", |ui| { let s: Vec<_> = STAGES.iter().enumerate().map(|(i, s)| (i, *s)).collect(); choose_of(ui, &mut c.stage, &s); });
                    if c.stage < LIVE && !self.d.socials.is_empty() { form(ui, "Posting", |ui| if ui.add_enabled(!c.title.trim().is_empty(), Button::new(format!("{}  Jadwalkan", ic::CALENDAR_BLANK))).clicked() { plan = true; }); }
                }
                Edit::Idea(i) => {
                    main = field(ui, &mut i.text, "Idenya, atau angle-nya", W);
                    field(ui, &mut i.hook, "Hook (boleh kosong)", W);
                    form(ui, "Topik", |ui| {
                        field(ui, &mut i.topic, "misalnya Rubik termurah", 236.0);
                        let mut t: Vec<&str> = self.d.ideas.iter().map(|x| x.topic.trim()).filter(|x| !x.is_empty()).collect();
                        t.sort(); t.dedup();
                        if !t.is_empty() { ui.menu_button(format!("Topik lama  {}", ic::CARET_DOWN), |ui| { ui.set_width(200.0); ui.spacing_mut().item_spacing.y = 0.0; for x in t { if menu_item(ui, None, x, i.topic == x) { i.topic = x.into(); } } }); }
                    });
                    form(ui, "Akun", |ui| choose(ui, &mut i.account, &self.d.accounts, "Semua akun"));
                    if !i.used.is_empty() { form(ui, "Dipakai", |ui| { ui.label(i.used.iter().rev().take(5).map(|d| near(*d, today)).collect::<Vec<_>>().join(", ")); }); }
                }
                Edit::Social(s) => {
                    main = field(ui, &mut s.user, "Nama pengguna, misalnya @namaakun", W);
                    ui.label(dim("Untuk label dan untuk membuka profilmu. Menghapus akun ini juga menghapus loginnya dari Kerjain saat dibuka lagi."));
                }
                Edit::Memo(m) => {
                    main = field(ui, &mut m.title, "Judul (boleh kosong)", W);
                    egui::ScrollArea::vertical().max_height(340.0).show(ui, |ui| area(ui, &mut m.text, "Tulis catatannya di sini", 14));
                }
                Edit::Post(p) => {
                    field(ui, &mut p.title, "Judul (boleh kosong)", W);
                    main = self.post_editor(ui, p, W);
                }
                Edit::Account(t) => {
                    main = field(ui, &mut t.name, "Nama", W);
                    form(ui, "Warna", |ui| pick_color(ui, &mut t.color));
                    form(ui, "Foto", |ui| {
                        if !t.photo.is_empty() { let (r, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover()); self.photos.paint(ui, r, &[&t.photo]); }
                        if ui.button("Pilih foto").clicked() { if let Some(b) = crate::win::pick_files().first().and_then(|f| std::fs::read(f).ok()) {
                            let n = format!("pilihan-{}", chrono::Local::now().timestamp_millis());
                            if self.photos.put(&n, &b) { t.photo = n; } else { self.warn = Some("Foto itu tidak bisa dibaca. Pakai JPG, PNG, atau WebP.".into()); }
                        } }
                        if t.photo.is_empty() { ui.label(dim("ikut foto akun yang login")); } else if ui.add(quiet("Ikut akun yang login", ACCENT)).clicked() { t.photo.clear(); }
                    });
                }
                Edit::Cat(t) => {
                    main = field(ui, &mut t.name, "Nama", W);
                    form(ui, "Warna", |ui| pick_color(ui, &mut t.color));
                }
            }
            ok = match &e { Edit::Task(t) => &t.title, Edit::Project(p) => &p.name, Edit::Routine(r) => &r.name, Edit::Wait(w) => &w.what, Edit::Content(c) => &c.title, Edit::Idea(i) => &i.text, Edit::Account(t) | Edit::Cat(t) => &t.name, Edit::Social(_) => "ok", Edit::Memo(m) => if m.text.trim().is_empty() { &m.title } else { &m.text }, Edit::Post(p) => if p.targets.is_empty() { "" } else { "ok" } }.trim().len() > 0;
            if focus { main.request_focus(); }
            if ok && !matches!(e, Edit::Post(_) | Edit::Memo(_)) && main.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { save = true; }
            if ok && ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter)) { save = true; }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if !new && ui.add(quiet("Hapus", DANGER)).clicked() { del = true; }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add_enabled(ok, primary("Simpan")).clicked() { save = true; }
                    if ui.button("Batal").clicked() { quit = true; }
                });
            });
        });
        if del {
            let was = self.d.clone();
            self.remove(&e);
            return self.say(ctx, "Dihapus", Some(was));
        }
        if plan {
            let Edit::Content(c) = &e else { return };
            let mut p = self.new_post(c.due.filter(|d| *d >= today).unwrap_or(today));
            (p.title, p.caption) = (c.title.clone(), c.hook.clone());
            p.targets = self.d.socials.iter().filter(|s| Some(s.account) == c.account).map(|s| Target { social: s.id, ..Default::default() }).collect();
            self.store(e);
            p.content = self.last_id;
            return self.start_edit(Edit::Post(p), true);
        }
        if save { return self.store(e); }
        if quit { return; }
        if r.should_close() {
            // Klik di luar atau Esc tidak membuang ketikan; yang membuang hanya tombol Batal.
            if ok && self.edit_from.as_ref().is_some_and(|f| *f != e) {
                let was = self.d.clone();
                self.store(e);
                self.say(ctx, "Tersimpan", Some(was));
            }
            return;
        }
        self.edit = Some(e);
    }

    fn store(&mut self, e: Edit) {
        let new = self.edit_new;
        let mut id = |i: Id| { let i = if new { self.d.id() } else { i }; self.last_id = Some(i); i };
        match e {
            Edit::Task(mut t) => { t.id = id(t.id); t.day = t.due.map_or(0, |d| d.day()); put(&mut self.d.tasks, t) }
            Edit::Project(mut p) => { p.id = id(p.id); put(&mut self.d.projects, p) }
            Edit::Routine(mut r) => { r.id = id(r.id); put(&mut self.d.routines, r) }
            Edit::Wait(mut w) => { w.id = id(w.id); put(&mut self.d.waits, w) }
            Edit::Content(mut c) => { c.id = id(c.id); if c.stage == LIVE { c.posted.get_or_insert(self.today); } else { c.posted = None; } put(&mut self.d.contents, c) }
            Edit::Idea(mut i) => { i.id = id(i.id); put(&mut self.d.ideas, i) }
            Edit::Account(mut t) => { t.id = id(t.id); put(&mut self.d.accounts, t) }
            Edit::Memo(mut m) => { m.id = id(m.id); m.at = Some(self.today); put(&mut self.d.memos, m) }
            Edit::Social(s) => put(&mut self.d.socials, s),
            Edit::Post(mut p) => { p.id = id(p.id); put(&mut self.d.posts, p) }
            Edit::Cat(mut t) => { t.id = id(t.id); put(&mut self.d.cats, t) }
        }
    }
    /// Yang menempel pada proyek, akun, atau kategori tidak ikut terhapus, cuma dilepas.
    fn remove(&mut self, e: &Edit) {
        let d = &mut self.d;
        match e {
            Edit::Task(t) => d.tasks.retain(|x| x.id != t.id),
            Edit::Project(p) => {
                d.projects.retain(|x| x.id != p.id);
                // Catatan tidak punya tempat lain, jadi ikut terhapus (masih bisa diurungkan).
                d.memos.retain(|x| x.project != p.id);
                for t in &mut d.tasks { if t.project == Some(p.id) { t.project = None; } }
                for w in &mut d.waits { if w.project == Some(p.id) { w.project = None; } }
                self.open_project = None;
            }
            Edit::Routine(r) => d.routines.retain(|x| x.id != r.id),
            Edit::Wait(w) => d.waits.retain(|x| x.id != w.id),
            Edit::Content(c) => d.contents.retain(|x| x.id != c.id),
            Edit::Idea(i) => d.ideas.retain(|x| x.id != i.id),
            Edit::Memo(m) => d.memos.retain(|x| x.id != m.id),
            Edit::Post(p) => d.posts.retain(|x| x.id != p.id),
            Edit::Social(s) => { crate::web::close(s.id); d.socials.retain(|x| x.id != s.id); for p in &mut d.posts { p.targets.retain(|t| t.social != s.id); } }
            Edit::Account(t) => {
                let gone: Vec<Id> = d.socials.iter().filter(|s| s.account == t.id).map(|s| s.id).collect();
                for g in &gone { crate::web::close(*g); }
                d.socials.retain(|s| s.account != t.id);
                for p in &mut d.posts { p.targets.retain(|x| !gone.contains(&x.social)); }
                d.accounts.retain(|x| x.id != t.id);
                for c in &mut d.contents { if c.account == Some(t.id) { c.account = None; } }
                for i in &mut d.ideas { if i.account == Some(t.id) { i.account = None; } }
                if self.acc == Some(t.id) { self.acc = None; }
            }
            Edit::Cat(t) => {
                d.cats.retain(|x| x.id != t.id);
                for x in &mut d.tasks { if x.cat == Some(t.id) { x.cat = None; } }
                if self.cat == Some(t.id) { self.cat = None; }
            }
        }
    }
}
