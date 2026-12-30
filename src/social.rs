//! Akun IG, TikTok, YouTube, dan jadwal posting. Tiap akun punya profil browser sendiri, jadi loginnya tidak tercampur
//! dan Kerjain tidak pernah melihat kata sandinya.

use crate::{data::*, edit::Edit, kit::*, pages::{scroll, tag_act, Act}, ui::{App, Page}, web, win};
use chrono::{Datelike, Duration, Months, NaiveDate, NaiveDateTime, Timelike};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Go { Home, Comments, Upload, Messages }

pub fn site_icon(s: Site) -> &'static str { match s { Site::Ig => fi::INSTAGRAM_LOGO, Site::Tt => fi::TIKTOK_LOGO, Site::Yt => fi::YOUTUBE_LOGO } }
pub fn site_color(s: Site) -> Color32 { match s { Site::Ig => Color32::from_rgb(214, 41, 118), Site::Tt => ink(), Site::Yt => Color32::from_rgb(255, 30, 40) } }
pub fn site_name(s: Site) -> &'static str { match s { Site::Ig => "Instagram", Site::Tt => "TikTok", Site::Yt => "YouTube" } }

pub fn link(s: &Social, go: Go) -> String {
    let user: String = s.user.trim().trim_start_matches('@').chars().filter(|c| c.is_ascii_alphanumeric() || ".-_".contains(*c)).collect();
    match (s.site, go) {
        (Site::Ig, Go::Messages) => "https://www.instagram.com/direct/inbox/".into(),
        // Instagram web tidak punya halaman semua komentar; profil sendiri yang paling dekat.
        (Site::Ig, Go::Comments) if !user.is_empty() => format!("https://www.instagram.com/{user}/"),
        (Site::Ig, _) => "https://www.instagram.com/".into(),
        (Site::Tt, Go::Upload) => "https://www.tiktok.com/tiktokstudio/upload".into(),
        (Site::Tt, Go::Comments) => "https://www.tiktok.com/tiktokstudio/comment".into(),
        (Site::Tt, Go::Messages) => "https://www.tiktok.com/messages".into(),
        (Site::Tt, Go::Home) => "https://www.tiktok.com/".into(),
        // Alamat YouTube Studio memuat nomor channel; `youtube.js` yang melanjutkannya ke halaman yang dituju.
        (Site::Yt, Go::Comments) => studio("comments/inbox"),
        (Site::Yt, Go::Upload) => "https://www.youtube.com/upload".into(),
        (Site::Yt, _) => "https://www.youtube.com/".into(),
    }
}
pub fn studio(to: &str) -> String { format!("https://studio.youtube.com/#kerjain={to}") }
pub fn clock(t: NaiveDateTime) -> String { format!("{:02}.{:02}", t.hour(), t.minute()) }

impl App {
    pub fn now(&self) -> NaiveDateTime { let n = chrono::Local::now().naive_local(); self.today.and_time(n.time()) }

    pub fn open_social(&mut self, id: Id, go: Go) {
        let Some(s) = self.d.socials.iter_mut().find(|s| s.id == id) else { return };
        s.opened = true;
        // Pindah akun tidak memuat ulang: halamannya kembali persis seperti ditinggalkan.
        web::open(id, &s.profile, &link(s, go), go != Go::Home);
        if self.page != Page::Web { self.go(Page::Web); }
        self.web = Some(id);
    }

    /// Halaman satu akun: bar tipis di atas, sisanya situsnya. Kotaknya disimpan untuk dipasang di akhir gambar.
    pub fn web_page(&mut self, ui: &mut Ui) {
        let Some(s) = get(&self.d.socials, self.web).cloned() else { self.go(Page::Accounts); return };
        let (mut go, mut outside) = (None, false);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            if icon_btn(ui, ic::ARROW_LEFT, "", ink()).clicked() { web::back(s.id); }
            if icon_btn(ui, ic::ARROW_CLOCKWISE, "", ink()).clicked() { web::reload(s.id); }
            ui.add_space(4.0);
            ui.label(RichText::new(site_icon(s.site)).font(full(20.0)).color(site_color(s.site)));
            let (r, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
            if !self.photos.paint(ui, r, &[&s.profile]) { ui.painter().circle_filled(r.center(), 5.0, get(&self.d.accounts, Some(s.account)).map_or(muted(), |a| rgb(a.color))); }
            ui.label(bold(self.social_name(&s)).size(15.5));
            ui.add_space(8.0);
            for (t, g) in [("Beranda", None), ("Komentar", Some(Go::Comments)), ("Pesan", Some(Go::Messages)), ("Upload", Some(Go::Upload))] {
                if s.site == Site::Yt && g == Some(Go::Messages) { continue; }
                if ui.add(Button::new(RichText::new(t).size(13.5)).corner_radius(17)).clicked() { go = Some(g.unwrap_or(Go::Home)); }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| if ui.add(quiet(&format!("{}  Jendela terpisah", ic::ARROW_SQUARE_OUT), muted())).clicked() { outside = true; });
        });
        if let Some(g) = go { web::open(s.id, &s.profile, &link(&s, g), true); }
        self.pull_bar(ui);
        self.posting_bar(ui, s.id);
        if self.web_body(ui, s.id, site_icon(s.site), site_name(s.site)) { outside = true; }
        if outside { if let Err(e) = win::open_site(&s.profile, &link(&s, Go::Home)) { self.warn = Some(e); } }
    }
    /// Kotak halaman web beserta keadaan memuat dan gagalnya; true = minta dibuka di jendela terpisah.
    pub fn web_body(&mut self, ui: &mut Ui, id: Id, icon: &str, name: &str) -> bool {
        let mut outside = false;
        let st = web::status(id);
        if let web::Status::Failed(e) = &st {
            ui.add_space(10.0);
            empty(ui, fi::WARNING_CIRCLE, e, "Tetap bisa dipakai lewat jendela terpisah.");
            ui.horizontal(|ui| {
                if ui.add(primary("Coba lagi")).clicked() { web::reload(id); }
                if ui.button("Buka di jendela terpisah").clicked() { outside = true; }
            });
        } else if st == web::Status::Loading {
            ui.add_space(10.0);
            empty(ui, icon, &format!("Membuka {}...", name), "");
        }
        // Sisakan tepi untuk mengubah ukuran jendela, dan tempat untuk pesan di bawah.
        let r = ui.ctx().screen_rect();
        let low = if self.toast.is_some() { 66.0 } else { 6.0 };
        self.web_rect = Some((id, Rect::from_min_max(pos2(if self.sheet_wide() { 6.0 } else { 233.0 }, ui.cursor().top() + 2.0), pos2(r.right() - 6.0, r.bottom() - low))));
        outside
    }
    /// Pengantar posting di atas halaman upload.
    fn posting_bar(&mut self, ui: &mut Ui, social: Id) {
        let Some((id, k)) = self.web_post else { return };
        let Some(p) = get(&self.d.posts, Some(id)).filter(|p| p.targets.get(k).is_some_and(|t| t.social == social)).cloned() else { return };
        let (mut close, mut done) = (false, false);
        egui::Frame::new().fill(pick()).corner_radius(12).inner_margin(Margin::symmetric(12, 5)).show(ui, |ui| ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icon_btn(ui, ic::X, "", muted()).clicked() { close = true; }
                if ui.add(primary("Sudah tayang")).clicked() { done = true; }
                if !p.files.is_empty() && ui.add(Button::new("Tunjukkan berkas").fill(surface())).clicked() { if let Some(f) = p.files.iter().find(|f| std::path::Path::new(f).exists()) { win::show_file(f); } }
                if ui.add(Button::new("Salin caption").fill(surface())).clicked() { ui.ctx().copy_text(p.caption_for(k)); }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| ui.add(egui::Label::new(bold(hid(&p.name()))).truncate()));
            });
        }));
        if done { self.mark_post(ui.ctx(), id, k); }
        if close || done {
            self.web_post = None;
            // Masih ada tujuan lain: kembali ke daftarnya.
            if done && get(&self.d.posts, Some(id)).is_some_and(|p| !p.finished()) { self.posting = Some(id); }
        }
    }
    fn mark_post(&mut self, ctx: &egui::Context, id: Id, k: usize) {
        let was = self.d.clone();
        let today = self.today;
        let Some(x) = self.d.posts.iter_mut().find(|x| x.id == id) else { return };
        x.targets[k].done = if x.targets[k].done.is_some() { None } else { Some(today) };
        if x.finished() {
            if let Some(c) = x.content.and_then(|c| self.d.contents.iter_mut().find(|y| y.id == c)) { c.stage = LIVE; c.posted = Some(today); }
            else {
                // Posting yang tidak berasal dari papan tetap masuk laporan, satu per akun.
                let title: String = x.name().chars().take(80).collect();
                let mut to: Vec<Id> = x.targets.iter().filter_map(|t| get(&self.d.socials, Some(t.social))).map(|s| s.account).collect();
                to.sort(); to.dedup();
                let first = self.d.next + 1;
                if !to.is_empty() { x.content = Some(first); }
                for a in to { let n = self.d.id(); self.d.contents.push(Content { id: n, title: title.clone(), account: Some(a), stage: LIVE, posted: Some(today), ..Default::default() }); }
            }
            self.posting = None;
            self.say(ctx, "Tayang di semua akun!", Some(was));
        }
    }
    /// Klik pertama: buat ruang loginnya lalu buka halaman resminya.
    pub fn add_social(&mut self, account: Id, site: Site) {
        let id = self.d.id();
        self.d.socials.push(Social { id, account, site, profile: format!("akun-{}-{id}", chrono::Local::now().timestamp_millis()), ..Default::default() });
        self.open_social(id, Go::Home);
    }
    /// Foto dan nama pengguna dari halaman yang sudah login.
    pub fn got_profile(&mut self, id: Id, msg: &str) {
        let Some((user, photo)) = crate::foto::read(msg) else { return };
        let Some(s) = self.d.socials.iter_mut().find(|s| s.id == id) else { return };
        if s.user.trim().is_empty() && !user.is_empty() { s.user = user; }
        if let Some(b) = photo { self.photos.put(&s.profile, &b); }
    }
    /// Foto sebuah akun: pilihan sendiri, lalu IG, TikTok, dan YouTube.
    fn account_photo(&mut self, ui: &Ui, r: Rect, a: &Tag) -> bool {
        let find = |site| self.d.socials.iter().find(|s| s.account == a.id && s.site == site).map_or("", |s| &s.profile);
        self.photos.paint(ui, r, &[&a.photo, find(Site::Ig), find(Site::Tt), find(Site::Yt)])
    }
    fn social_name(&self, s: &Social) -> String {
        let n = get(&self.d.accounts, Some(s.account)).map_or("Akun".into(), |a| acc_name(&a.name));
        if samar_on() || s.user.trim().is_empty() { n } else { format!("@{}", s.user.trim().trim_start_matches('@')) }
    }

    /// Ganti akun dari menu kiri: satu klik, dari halaman mana pun.
    pub fn switcher(&mut self, ui: &mut Ui) {
        let mut open = None;
        let mut page = false;
        for a in self.d.accounts.clone() {
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
            if resp.hovered() { ui.painter().rect_filled(r, 10.0, fill()); }
            let here = self.page == Page::Web && get(&self.d.socials, self.web).is_some_and(|s| s.account == a.id);
            if here { ui.painter().rect_filled(r, 10.0, pick()); }
            if !self.account_photo(ui, Rect::from_center_size(pos2(r.left() + 17.0, r.center().y), vec2(22.0, 22.0)), &a) { ui.painter().circle_filled(pos2(r.left() + 17.0, r.center().y), 5.0, rgb(a.color)); }
            line_text(ui.painter(), pos2(r.left() + 35.0, r.center().y), &acc_name(&a.name), reg(14.0), ink(), r.width() - 35.0 - match SITES.iter().filter(|x| self.d.socials.iter().any(|s| s.account == a.id && s.site == **x)).count() { 0 => 54.0, n => 8.0 + n as f32 * 28.0 }, false);
            let mut any = false;
            for (k, site) in SITES.into_iter().rev().filter(|x| self.d.socials.iter().any(|s| s.account == a.id && s.site == *x)).enumerate() {
                let Some(s) = self.d.socials.iter().find(|s| s.account == a.id && s.site == site) else { continue };
                any = true;
                let b = Rect::from_center_size(pos2(r.right() - 18.0 - k as f32 * 28.0, r.center().y), vec2(26.0, 28.0));
                let q = ui.interact(b, ui.id().with(("ganti", s.id)), Sense::click());
                if q.hovered() || (here && self.web == Some(s.id)) { ui.painter().rect_filled(b, 8.0, surface()); }
                ui.painter().text(b.center(), Align2::CENTER_CENTER, site_icon(site), full(18.0), site_color(site));
                if q.clicked() { open = Some(s.id); }
            }
            if !any { ui.painter().text(pos2(r.right() - 12.0, r.center().y), Align2::RIGHT_CENTER, "Masuk", reg(12.5), accent()); }
            if resp.clicked() && open.is_none() { page = true; }
        }
        if let Some(id) = open { self.open_social(id, Go::Home); } else if page { self.go(Page::Accounts); }
    }

    // ---------- Akun ----------
    pub fn accounts_page(&mut self, ui: &mut Ui, acts: &mut Vec<Act>) {
        if self.header(ui, "Akun", "Masuk sekali per akun. Setelah itu tinggal klik untuk pindah.", Some("Akun baru")) { acts.push(Act::New(Edit::Account(Tag { color: BLUE, ..Default::default() }))); }
        scroll("akun").show(ui, |ui| {
            if self.d.accounts.is_empty() { empty(ui, fi::USER_CIRCLE, "Belum ada akun", "Tambahkan nama akunnya dulu, lalu masuk ke IG, TikTok, atau YouTube."); }
            for a in &self.d.accounts.clone() {
                card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
                        if !self.account_photo(ui, r, a) {
                            ui.painter().circle_filled(r.center(), 17.0, rgb(a.color));
                            ui.painter().text(r.center(), Align2::CENTER_CENTER, acc_name(&a.name).trim().chars().next().unwrap_or('?').to_uppercase().to_string(), bold_f(16.0), Color32::WHITE);
                        }
                        ui.label(bold(acc_name(&a.name)).size(15.5));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| if icon_btn(ui, ic::PENCIL_SIMPLE, "Ubah nama dan warna", muted()).clicked() { acts.push(Act::Edit(Edit::Account(a.clone()))); });
                    });
                    for site in SITES {
                        let s = self.d.socials.iter().find(|s| s.account == a.id && s.site == site);
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(vec2(34.0, 36.0), Sense::hover());
                            ui.painter().text(r.center(), Align2::CENTER_CENTER, site_icon(site), full(22.0), if s.is_some() { site_color(site) } else { faint() });
                            let (r, _) = ui.allocate_exact_size(vec2(190.0, 36.0), Sense::hover());
                            let t = s.map_or(site_name(site).to_string(), |s| if s.user.is_empty() || samar_on() { site_name(site).into() } else { self.social_name(s) });
                            line_text(ui.painter(), r.left_center(), &t, reg(14.5), if s.is_some() { ink() } else { muted() }, 186.0, false);
                            match s {
                                None => if ui.add(Button::new(bold(format!("Masuk {}", site_name(site))).color(accent())).fill(pick())).clicked() { acts.push(Act::Connect(a.id, site)); },
                                Some(s) => {
                                    if ui.add(primary("Buka")).clicked() { acts.push(Act::Social(s.id, Go::Home)); }
                                    for (g, t, go) in [(ic::CHAT_CIRCLE, "Komentar", Go::Comments), (ic::ENVELOPE_SIMPLE, "Pesan", Go::Messages), (ic::UPLOAD_SIMPLE, "Upload", Go::Upload)] {
                                        if site == Site::Yt && go == Go::Messages { continue; }
                                        if ui.button(format!("{g}  {t}")).clicked() { acts.push(Act::Social(s.id, go)); }
                                    }
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| if icon_btn(ui, ic::PENCIL_SIMPLE, "Ubah nama pengguna atau lepas akun", muted()).clicked() { acts.push(Act::Edit(Edit::Social(s.clone()))); });
                                }
                            }
                        });
                    }
                });
            }
            ui.add_space(2.0);
            ui.horizontal(|ui| { ui.add_space(6.0); ui.label(dim("Login terjadi di halaman resmi Instagram, TikTok, dan Google. Kerjain tidak melihat atau menyimpan kata sandimu.")); });
            ui.add_space(70.0);
        });
    }

    // ---------- Jadwal posting ----------
    pub fn new_post(&self, day: NaiveDate) -> Post {
        let at = if day == self.today { (self.now() + Duration::hours(1)).time().with_minute(0).unwrap() } else { chrono::NaiveTime::from_hms_opt(19, 0, 0).unwrap() };
        Post { at: day.and_hms_opt(at.hour(), 0, 0), targets: self.d.socials.iter().filter(|s| self.acc == Some(s.account)).map(|s| Target { social: s.id, ..Default::default() }).collect(), ..Default::default() }
    }
    pub fn post_row(&self, ui: &mut Ui, p: &Post, last: bool, acts: &mut Vec<Act>) {
        let now = self.now();
        let names: Vec<String> = p.targets.iter().filter_map(|t| get(&self.d.socials, Some(t.social)).map(|s| format!("{} {}", if s.site == Site::Ig { "IG" } else { site_name(s.site) }, self.social_name(s)))).collect();
        let first = p.targets.iter().find_map(|t| get(&self.d.socials, Some(t.social)));
        let c = first.and_then(|s| get(&self.d.accounts, Some(s.account))).map_or(muted(), |a| rgb(a.color));
        let at = p.at.unwrap_or(now);
        let late = !p.finished() && at < now;
        let n = p.targets.iter().filter(|t| t.done.is_some()).count();
        let mut sub = vec![(names.join(", "), deep(c))];
        if !p.finished() && n > 0 { sub.insert(0, (format!("{n} dari {} sudah tayang", p.targets.len()), green())); }
        let t = format!("{}, {}", near(at.date(), self.today), clock(at));
        let title = hid(&p.name());
        if row(ui, ("posting", p.id), Row { title: &title, sub, badge: Some((first.map_or(fi::PAPER_PLANE_TILT, |s| site_icon(s.site)), c)), right: Some((t, if late { danger() } else if at.date() == self.today { accent() } else { muted() })), strike: p.finished(), last, ..Default::default() }).open {
            acts.push(if p.finished() { Act::Edit(Edit::Post(p.clone())) } else { Act::Posting(p.id) });
        }
    }
    pub fn schedule_page(&mut self, ui: &mut Ui, acts: &mut Vec<Act>) {
        if self.header(ui, "Jadwal posting", "", Some("Jadwalkan posting")) { acts.push(Act::New(Edit::Post(self.new_post(self.today)))); }
        if self.d.socials.is_empty() {
            empty(ui, fi::USER_CIRCLE, "Belum ada akun yang masuk", "Masuk ke IG, TikTok, atau YouTube dulu di halaman Akun.");
            if ui.add(primary("Ke halaman Akun")).clicked() { acts.push(Act::Go(Page::Accounts)); }
            return;
        }
        ui.horizontal(|ui| {
            segmented(ui, &mut self.as_list, &[(false, "Kalender"), (true, "Daftar")], 190.0);
            let tags = shown_acc(&self.d.accounts);
            if let Some(a) = chips(ui, &mut self.acc, &tags) { acts.push(tag_act(a, Edit::Account)); }
        });
        let mine = |p: &&Post| self.acc.is_none() || p.targets.iter().any(|t| get(&self.d.socials, Some(t.social)).is_some_and(|s| Some(s.account) == self.acc));
        let mut v: Vec<&Post> = self.d.posts.iter().filter(mine).collect();
        v.sort_by_key(|p| (p.at, p.id));
        if self.as_list {
            scroll("daftar-posting").show(ui, |ui| {
                let (done, wait): (Vec<_>, Vec<_>) = v.into_iter().partition(|p| p.finished());
                if wait.is_empty() { ui.add_space(4.0); empty(ui, fi::PAPER_PLANE_TILT, "Belum ada posting terjadwal", ""); }
                let now = self.now();
                let (late, soon): (Vec<_>, Vec<_>) = wait.into_iter().partition(|p| p.at.is_some_and(|a| a < now));
                let done: Vec<_> = done.into_iter().rev().take(30).collect();
                for (t, c, v) in [("Waktunya posting", danger(), late), ("Terjadwal", ink(), soon), ("Sudah tayang", muted(), done)] {
                    if v.is_empty() { continue; }
                    section(ui, t, c);
                    group().show(ui, |ui| { ui.spacing_mut().item_spacing.y = 0.0; for (i, p) in v.iter().enumerate() { self.post_row(ui, p, i + 1 == v.len(), acts); } });
                }
                ui.add_space(70.0);
            });
            return;
        }
        let m = self.month.unwrap_or(self.today).with_day(1).unwrap();
        let mut to = m;
        ui.horizontal(|ui| {
            ui.label(bold(format!("{} {}", BULAN[m.month0() as usize], m.year())).size(17.0));
            if icon_btn(ui, ic::CARET_LEFT, "Bulan sebelumnya", accent()).clicked() { to = m - Months::new(1); }
            if icon_btn(ui, ic::CARET_RIGHT, "Bulan berikutnya", accent()).clicked() { to = m + Months::new(1); }
            if (m.year(), m.month()) != (self.today.year(), self.today.month()) && ui.add(quiet("Hari ini", accent())).clicked() { to = self.today; }
        });
        let first = monday(m);
        let days = ((m + Months::new(1)) - first).num_days();
        let weeks = (days + 6) / 7;
        let (r, _) = ui.allocate_exact_size(ui.available_size() - vec2(0.0, 18.0), Sense::hover());
        let (w, h) = (r.width() / 7.0, (r.height() - 26.0) / weeks as f32);
        ui.painter().rect_filled(r, 16.0, surface());
        for (i, n) in HARI.iter().enumerate() { ui.painter().text(pos2(r.left() + (i as f32 + 0.5) * w, r.top() + 14.0), Align2::CENTER_CENTER, &n[..3], reg(12.0), muted()); }
        for k in 0..weeks * 7 {
            let d = first + Duration::days(k);
            let c = Rect::from_min_size(pos2(r.left() + (k % 7) as f32 * w, r.top() + 26.0 + (k / 7) as f32 * h), vec2(w, h));
            let cell = ui.interact(c, ui.id().with(("hari", k)), Sense::click());
            let p = ui.painter().clone();
            if cell.hovered() { p.rect_filled(c.shrink(2.0), 9.0, glow()); }
            p.hline(c.x_range(), c.top(), Stroke::new(1.0_f32, line()));
            let n = pos2(c.left() + 17.0, c.top() + 16.0);
            if d == self.today { p.circle_filled(n, 11.0, accent()); }
            p.text(n, Align2::CENTER_CENTER, d.day(), reg(12.5), if d == self.today { Color32::WHITE } else if d.month() == m.month() { ink() } else { faint() });
            let list: Vec<_> = v.iter().filter(|p| p.at.is_some_and(|a| a.date() == d)).collect();
            let fit = (((h - 32.0) / 23.0).floor() as usize).max(1);
            let show = if list.len() > fit { fit.saturating_sub(1).max(1) } else { list.len() };
            let mut inside = false;
            for (i, x) in list.iter().take(show).enumerate() {
                let b = Rect::from_min_size(pos2(c.left() + 5.0, c.top() + 30.0 + i as f32 * 23.0), vec2(w - 10.0, 21.0));
                let col = x.targets.iter().find_map(|t| get(&self.d.socials, Some(t.social))).and_then(|s| get(&self.d.accounts, Some(s.account))).map_or(muted(), |a| rgb(a.color));
                let q = ui.interact(b, ui.id().with(("pos", x.id)), Sense::click()).on_hover_text(hid(&x.name()));
                p.rect_filled(b, 6.0, tint(col, if q.hovered() { 0.26 } else { 0.15 }));
                line_text(&p, pos2(b.left() + 7.0, b.center().y), &format!("{} {}", clock(x.at.unwrap()), hid(&x.name())), reg(12.0), if x.finished() { muted() } else { deep(col) }, w - 24.0, x.finished());
                if q.clicked() { inside = true; acts.push(if x.finished() { Act::Edit(Edit::Post((**x).clone())) } else { Act::Posting(x.id) }); }
            }
            if list.len() > show { p.text(pos2(c.left() + 12.0, c.top() + 41.0 + show as f32 * 23.0), Align2::LEFT_CENTER, format!("+{} lagi", list.len() - show), reg(11.5), muted()); }
            if cell.clicked() && !inside { if list.len() > show { self.as_list = true; } else { acts.push(Act::New(Edit::Post(self.new_post(d)))); } }
        }
        self.month = Some(to);
    }

    /// Jendela saat waktunya posting: caption tersalin, videonya ditunjukkan, halaman upload terbuka.
    pub fn posting_box(&mut self, ctx: &egui::Context) {
        let Some(id) = self.posting else { return };
        let Some(p) = get(&self.d.posts, Some(id)).cloned() else { self.posting = None; return };
        let (mut go, mut mark, mut edit, mut close) = (None, None, false, false);
        let missing: Vec<_> = p.files.iter().filter(|f| !std::path::Path::new(f).exists()).collect();
        let r = crate::ui::modal("posting", 520.0).show(ctx, |ui| {
            ui.set_width(520.0);
            ui.add(egui::Label::new(bold(hid(&p.name())).size(19.0)).truncate());
            if let Some(a) = p.at { ui.label(dim(format!("{}, jam {}", long(a.date()), clock(a)))); }
            for f in &p.files { ui.horizontal(|ui| { ui.spacing_mut().interact_size.y = 20.0; ui.label(RichText::new(ic::FILE).color(muted())); ui.add(egui::Label::new(RichText::new(hid(&file_name(f))).size(13.5)).truncate()); }); }
            if !missing.is_empty() { ui.label(RichText::new("Ada berkas yang sudah dipindah atau dihapus. Pilih lagi lewat Ubah.").size(13.0).color(danger())); }
            ui.add_space(4.0);
            for (k, t) in p.targets.iter().enumerate() {
                let Some(s) = get(&self.d.socials, Some(t.social)) else { continue };
                egui::Frame::new().fill(bg()).corner_radius(14).inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| ui.horizontal(|ui| {
                    ui.set_width(492.0);
                    let (r, q) = ui.allocate_exact_size(vec2(26.0, 34.0), Sense::click());
                    paint_tick(ui.painter(), r.center(), t.done.is_some(), green());
                    if q.on_hover_text("Tandai sudah tayang").clicked() { mark = Some(k); }
                    ui.label(RichText::new(site_icon(s.site)).font(full(20.0)).color(site_color(s.site)));
                    ui.label(self.social_name(s));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if t.done.is_some() { ui.label(dim("Sudah tayang").color(green())); }
                        else {
                            if ui.add(primary("Posting")).on_hover_text("Salin caption, tunjukkan berkasnya, dan buka akunnya").clicked() { go = Some(k); }
                            if icon_btn(ui, ic::COPY, "Salin caption saja", muted()).clicked() { ctx.copy_text(p.caption_for(k)); }
                        }
                    });
                }));
            }
            ui.label(dim("Posting: caption tersalin, berkas ditunjukkan di Explorer, dan akunnya terbuka. Tinggal tarik berkasnya, tempel caption, lalu tekan Sudah tayang."));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("Ubah").clicked() { edit = true; }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| if ui.button("Tutup").clicked() { close = true; });
            });
        });
        if let Some(k) = go {
            ctx.copy_text(p.caption_for(k));
            if let Some(f) = p.files.iter().find(|f| std::path::Path::new(f).exists()) { win::show_file(f); }
            self.open_social(p.targets[k].social, Go::Upload);
            (self.web_post, self.posting) = (Some((id, k)), None);
            return;
        }
        if let Some(k) = mark { self.mark_post(ctx, id, k); }
        if edit { self.posting = None; self.start_edit(Edit::Post(p), false); } else if close || r.should_close() { self.posting = None; }
    }

    pub fn post_editor(&self, ui: &mut Ui, p: &mut Post, w: f32) -> Response {
        let main = area(ui, &mut p.caption, "Caption", 4);
        let drop: Vec<_> = ui.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.as_ref().map(|p| p.to_string_lossy().into_owned())).collect());
        for f in drop { if !p.files.contains(&f) { p.files.push(f); } }
        let mut out = None;
        for (i, f) in p.files.iter().enumerate() { ui.horizontal(|ui| {
            ui.label(RichText::new(ic::FILE).size(16.0).color(accent()));
            ui.allocate_ui(vec2(w - 70.0, 32.0), |ui| ui.add(egui::Label::new(hid(&file_name(f))).truncate()));
            if icon_btn(ui, ic::X, "Lepas berkas", muted()).clicked() { out = Some(i); }
        }); }
        if let Some(i) = out { p.files.remove(i); }
        ui.horizontal(|ui| {
            if ui.button(format!("{}  Pilih video atau foto", ic::PLUS)).clicked() { for f in win::pick_files() { if !p.files.contains(&f) { p.files.push(f); } } }
            ui.label(dim("atau tarik berkasnya ke sini"));
        });
        form(ui, "Waktu", |ui| {
            let now = p.at.unwrap_or(self.now());
            let mut d = Some(now.date());
            pick_date(ui, &mut d, self.today, "Hari ini");
            let (mut h, mut m) = (now.hour(), now.minute());
            let two = |n: f64, _: std::ops::RangeInclusive<usize>| format!("{n:02.0}");
            ui.add(egui::DragValue::new(&mut h).range(0..=23).speed(0.1).custom_formatter(two));
            ui.label(".");
            ui.add(egui::DragValue::new(&mut m).range(0..=59).speed(0.3).custom_formatter(two));
            p.at = d.unwrap_or(self.today).and_hms_opt(h, m, 0);
        });
        ui.label(dim("Posting ke"));
        egui::ScrollArea::vertical().id_salt("tujuan").max_height(170.0).show(ui, |ui| {
            for a in &self.d.accounts {
                let mine: Vec<_> = self.d.socials.iter().filter(|s| s.account == a.id).collect();
                if mine.is_empty() { continue; }
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(130.0, 34.0), Sense::hover());
                    ui.painter().circle_filled(pos2(r.left() + 6.0, r.center().y), 5.0, rgb(a.color));
                    line_text(ui.painter(), pos2(r.left() + 19.0, r.center().y), &acc_name(&a.name), reg(14.0), ink(), 108.0, false);
                    for s in mine {
                        let at = p.targets.iter().position(|t| t.social == s.id);
                        let c = if at.is_some() { Color32::WHITE } else { ink() };
                        let mut j = egui::text::LayoutJob::default();
                        j.append(site_icon(s.site), 0.0, egui::TextFormat { font_id: full(16.0), color: if at.is_some() { c } else { site_color(s.site) }, valign: Align::Center, ..Default::default() });
                        j.append(site_name(s.site), 7.0, egui::TextFormat { font_id: reg(13.5), color: c, valign: Align::Center, ..Default::default() });
                        if ui.add(Button::new(j).fill(if at.is_some() { accent() } else { fill() }).corner_radius(17)).clicked() { match at { Some(k) => { p.targets.remove(k); } None => p.targets.push(Target { social: s.id, ..Default::default() }) } }
                    }
                });
            }
        });
        // Caption khusus hanya masuk akal kalau tujuannya lebih dari satu.
        if p.targets.len() > 1 {
            egui::CollapsingHeader::new("Bedakan caption per akun").show(ui, |ui| egui::ScrollArea::vertical().id_salt("beda").max_height(150.0).show(ui, |ui| for t in &mut p.targets {
                let Some(s) = get(&self.d.socials, Some(t.social)) else { continue };
                ui.label(dim(format!("{} {}", site_name(s.site), self.social_name(s))));
                area(ui, &mut t.caption, "Kosongkan untuk memakai caption di atas", 2);
            }));
        }
        main
    }
}
pub fn file_name(f: &str) -> String { f.rsplit(['/', '\\']).next().unwrap_or(f).into() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alamat() {
        let s = |site, user: &str| Social { site, user: user.into(), ..Default::default() };
        assert_eq!(link(&s(Site::Ig, "@namaakun"), Go::Comments), "https://www.instagram.com/namaakun/");
        assert_eq!(link(&s(Site::Ig, "a/../b?x=1"), Go::Comments), "https://www.instagram.com/a..bx1/");
        assert_eq!(link(&s(Site::Ig, ""), Go::Comments), "https://www.instagram.com/");
        assert_eq!(link(&s(Site::Yt, ""), Go::Comments), "https://studio.youtube.com/#kerjain=comments/inbox");
        assert!(link(&s(Site::Tt, ""), Go::Upload).ends_with("/tiktokstudio/upload"));
        assert_eq!(file_name("C:\\a\\b c.mp4"), "b c.mp4");
    }
}
