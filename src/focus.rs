//! Halaman Fokus: timer per kegiatan dan rekap jamnya.

use crate::{data::*, edit::Edit, kit::*, pages::Act, ui::{App, Page}};
use chrono::{Datelike, Duration, Months, NaiveDate, NaiveDateTime, Timelike};
use std::sync::{atomic::{AtomicI64, Ordering}, Mutex};

/// Detak terakhir selagi timer jalan. Kalau terlalu lama kosong, berarti laptop tidur atau Kerjain tertutup.
static BEAT: AtomicI64 = AtomicI64::new(0);
const GAP: i64 = 300;
/// Timer yang baru habis, menunggu diberitahukan: (mulainya, kalimatnya)
pub static DONE: Mutex<Option<(NaiveDateTime, String)>> = Mutex::new(None);

fn beat_file() -> std::path::PathBuf { dir().join("fokus-detak") }
fn set_beat(now: NaiveDateTime) { let t = now.and_utc().timestamp(); BEAT.store(t, Ordering::Relaxed); let _ = std::fs::write(beat_file(), t.to_string()); }
fn last_beat() -> Option<NaiveDateTime> { chrono::DateTime::from_timestamp(Some(BEAT.load(Ordering::Relaxed)).filter(|t| *t > 0)?, 0).map(|t| t.naive_utc()) }
/// Timer dari HP masuk: mulai detak dari sekarang.
pub fn touch() { set_beat(chrono::Local::now().naive_local()); }
/// Detak lama dari sebelum Kerjain ditutup.
pub fn wake() { if let Some(t) = std::fs::read_to_string(beat_file()).ok().and_then(|s| s.trim().parse().ok()) { BEAT.store(t, Ordering::Relaxed); } }
/// Dipanggil berkala selagi timer jalan. false = ada jeda panjang yang harus dibereskan dulu.
pub fn pulse(now: NaiveDateTime) -> bool {
    match last_beat() {
        Some(b) if (now - b).num_seconds().abs() > GAP => false,
        Some(b) if (now - b).num_seconds() < 15 => true,
        _ => { set_beat(now); true }
    }
}

impl Run {
    pub fn secs(&self, now: NaiveDateTime) -> i64 { self.acc + self.since.map_or(0, |s| (now - s).num_seconds().max(0)) }
    fn pause(&mut self, at: NaiveDateTime) { self.acc = self.secs(at); self.since = None; }
    /// Laptop sempat mati sejak `last`: hentikan di situ dan ingat berapa lama jedanya.
    fn settle(&mut self, last: NaiveDateTime, now: NaiveDateTime) {
        let Some(s) = self.since else { return };
        self.gap = (now - last.max(s)).num_seconds().max(0);
        self.pause(last.max(s));
    }
    pub fn over(&self, now: NaiveDateTime) -> bool { self.goal > 0 && self.since.is_some() && self.secs(now) >= self.goal }
}
/// Kalimat untuk timer yang waktunya habis.
pub fn done_text(d: &Data, r: &Run) -> String { format!("{}, {}", name(d, r.tag), dur(r.goal)) }
fn name(d: &Data, id: Id) -> String { get(&d.routines, Some(id)).map_or("Lainnya".into(), |t| t.name.clone()) }
fn color(d: &Data, id: Id) -> Color32 { get(&d.routines, Some(id)).map_or(muted(), |t| rgb(t.color)) }

/// "2 jam 15 menit"
pub fn dur(s: i64) -> String {
    let m = s / 60;
    match (m / 60, m % 60) { (0, 0) => format!("{} detik", s.max(0)), (0, m) => format!("{m} menit"), (h, 0) => format!("{h} jam"), (h, m) => format!("{h} jam {m} menit") }
}
fn brief(s: i64) -> String { let m = s / 60; match (m / 60, m % 60) { (0, m) => format!("{m}m"), (h, 0) => format!("{h}j"), (h, m) => format!("{h}j {m}m") } }
pub fn digits(s: i64) -> String { let s = s.max(0); if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{:02}:{:02}", s / 60, s % 60) } }

#[derive(Clone, Copy, PartialEq)]
pub enum Span { Day, Week, Month, Year }
impl Span {
    /// Hari pertama dan hari sesudah terakhir.
    pub fn range(self, d: NaiveDate) -> (NaiveDate, NaiveDate) {
        let m = d.with_day(1).unwrap();
        match self {
            Span::Day => (d, d + Duration::days(1)), Span::Week => (monday(d), monday(d) + Duration::days(7)),
            Span::Month => (m, m + Months::new(1)), Span::Year => { let y = m.with_month(1).unwrap(); (y, y + Months::new(12)) }
        }
    }
    pub fn step(self, d: NaiveDate, by: i32) -> NaiveDate {
        let (a, b) = self.range(d);
        if by > 0 { b } else { self.range(a - Duration::days(1)).0 }
    }
    pub fn name(self, d: NaiveDate, today: NaiveDate) -> String {
        let (a, b) = self.range(d);
        let e = b - Duration::days(1);
        let short = |d: NaiveDate| format!("{} {}", d.day(), &BULAN[d.month0() as usize][..3]);
        match self { Span::Day => near(d, today), Span::Week => format!("{} - {}", short(a), short(e)), Span::Month => format!("{} {}", BULAN[a.month0() as usize], a.year()), Span::Year => a.year().to_string() }
    }
}
/// Panah kiri, nama rentang, panah kanan. Tidak bisa melewati hari ini.
pub fn stepper(ui: &mut Ui, s: Span, at: &mut NaiveDate, today: NaiveDate) {
    ui.spacing_mut().item_spacing.x = 4.0;
    if icon_btn(ui, ic::CARET_LEFT, "", ink()).clicked() { *at = s.step(*at, -1); }
    let (r, _) = ui.allocate_exact_size(vec2(136.0, 34.0), Sense::hover());
    ui.painter().text(r.center(), Align2::CENTER_CENTER, s.name(*at, today), bold_f(14.5), ink());
    let more = s.range(*at).1 <= today;
    if icon_btn(ui, ic::CARET_RIGHT, "", if more { ink() } else { faint() }).clicked() && more { *at = s.step(*at, 1).min(today); }
}
/// Diagram batang: (label bawah, nilai, keterangan saat ditunjuk).
pub fn columns(ui: &mut Ui, h: f32, v: &[(String, f64, String)], c: Color32) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    let p = ui.painter().clone();
    let max = v.iter().map(|x| x.1).fold(0.0, f64::max);
    let w = r.width() / v.len().max(1) as f32;
    let base = r.bottom() - 20.0;
    p.hline(r.x_range(), base, Stroke::new(1.0_f32, line()));
    for (i, (t, n, tip)) in v.iter().enumerate() {
        let x = r.left() + (i as f32 + 0.5) * w;
        let bw = (w * 0.62).clamp(3.0, 34.0);
        let cell = Rect::from_min_max(pos2(x - w / 2.0, r.top()), pos2(x + w / 2.0, r.bottom()));
        let on = ui.rect_contains_pointer(cell);
        if *n > 0.0 {
            let bh = ((base - r.top() - 6.0) * (n / max) as f32).max(3.0);
            p.rect_filled(Rect::from_min_max(pos2(x - bw / 2.0, base - bh), pos2(x + bw / 2.0, base)), egui::CornerRadius { nw: 5, ne: 5, sw: 0, se: 0 }.at_most((bw / 2.0) as u8), if on { c } else { tint(c, 0.72) });
        }
        if !t.is_empty() { p.text(pos2(x, r.bottom() - 7.0), Align2::CENTER_CENTER, t, reg(11.5), muted()); }
        ui.interact(cell, ui.id().with(("batang", i)), Sense::hover()).on_hover_text(tip);
    }
}

impl App {
    /// Bereskan timer sekali tiap gambar: detak, jeda karena laptop tidur, dan waktu yang habis.
    pub fn focus_tick(&mut self, ctx: &egui::Context) {
        let now = self.now();
        let Some(r) = &mut self.d.run else { return };
        if r.since.is_none() { return; }
        if !r.hp && !pulse(now) {
            let last = last_beat().unwrap_or(now);
            r.settle(last.min(now), now);
            set_beat(now);
            if !(r.goal > 0 && r.acc >= r.goal) { return self.say(ctx, format!("Timer dijeda sejak {}, waktu laptopnya mati atau tidur", crate::social::clock(last)), None); }
        }
        let r = self.d.run.clone().unwrap();
        if r.over(now) || (r.goal > 0 && r.acc >= r.goal) {
            let t = done_text(&self.d, &r);
            if let (Some(b), Ok(mut d)) = (r.begun, DONE.lock()) { *d = Some((b, t)); }
            return self.focus_stop(ctx);
        }
        let ms = 1000 - chrono::Local::now().timestamp_subsec_millis().min(999) as u64;
        ctx.request_repaint_after(std::time::Duration::from_millis(ms + 5));
    }
    /// Tulisan kecil di menu kiri selama timer ada.
    pub fn focus_badge(&self) -> Option<(String, bool)> { let r = self.d.run.as_ref()?; let s = r.secs(self.now()); Some((digits(if r.goal > 0 { r.goal - s } else { s }), r.since.is_some())) }
    /// Mulai timer. Kalau yang lain sedang jalan, yang itu dicatat dulu.
    pub fn focus_start(&mut self, ctx: &egui::Context, id: Id) {
        let now = self.now().with_nanosecond(0).unwrap();
        if self.d.run.as_ref().is_some_and(|r| r.tag == id) { self.focus_toggle(true); return self.go(Page::Focus); }
        if self.d.run.is_some() { self.focus_stop(ctx); }
        let Some(r) = get(&self.d.routines, Some(id)) else { return };
        let tag = r.id;
        set_beat(now);
        self.d.run = Some(Run { tag, begun: Some(now), since: Some(now), goal: self.d.focus_min as i64 * 60, ..Default::default() });
        self.go(Page::Focus);
    }
    pub fn focus_toggle(&mut self, on: bool) {
        let now = self.now();
        let Some(x) = self.d.run.as_mut() else { return };
        if on { if x.since.is_none() { x.since = Some(now); x.gap = 0; x.hp = false; set_beat(now); } } else { x.pause(now); }
    }
    fn focus_stop(&mut self, ctx: &egui::Context) {
        let was = self.d.clone();
        let now = self.now();
        let Some(r) = self.d.run.take() else { return };
        let s = if r.goal > 0 { r.secs(now).min(r.goal) } else { r.secs(now) };
        if s < 60 { return self.say(ctx, "Belum semenit, jadi tidak dicatat", None); }
        // Nomornya dari jam mulai, jadi kalau HP mencatat timer yang sama hasilnya tetap satu.
        let id = match r.begun { Some(b) => b.and_utc().timestamp().max(0) as Id * 1000 + 1, None => self.d.id() };
        put(&mut self.d.stints, Stint { id, tag: r.tag, at: r.begun, secs: s, note: String::new() });
        // Timer yang habis sendiri tidak diurungkan jadi jalan lagi.
        self.say(ctx, format!("Tercatat: {}, {}", hid(&name(&self.d, r.tag)), dur(s)), (r.goal == 0 || s < r.goal).then_some(was));
    }
    pub fn focus_today(&self) -> i64 { self.focus_sum(self.today, self.today + Duration::days(1)) }
    fn focus_sum(&self, a: NaiveDate, b: NaiveDate) -> i64 { self.d.stints.iter().filter(|s| s.at.is_some_and(|t| t.date() >= a && t.date() < b)).map(|s| s.secs).sum() }

    pub fn focus_page(&mut self, ui: &mut Ui, acts: &mut Vec<Act>) {
        let t = self.today;
        let day = self.focus_sum(t, t + Duration::days(1));
        let sub = if day >= 60 { format!("Hari ini sudah {}.", dur(day)) } else { "Pilih kegiatannya, lalu tekan Mulai.".into() };
        let new = || Act::New(Edit::Routine(Routine { color: COLORS[self.d.routines.len() % COLORS.len()], kind: Kind::Free, goal: 1, ..Default::default() }));
        let add = new();
        if self.header(ui, "Fokus", &sub, Some("Kegiatan baru")) { acts.push(add); }
        crate::pages::scroll("fokus").show(ui, |ui| {
            if self.d.run.is_some() { self.focus_card(ui); ui.add_space(12.0); }
            if self.d.routines.is_empty() { empty(ui, fi::TIMER, "Belum ada kegiatan", "Misalnya Belajar, Kerja, atau Edit video. Jamnya tercatat tiap kamu memakai timernya."); }
            else {
                ui.horizontal(|ui| {
                    ui.add_space(6.0);
                    ui.label(bold("Lama timer").size(13.5).color(muted()));
                    segmented(ui, &mut self.d.focus_min, &[(0, "Bebas"), (25, "25 menit"), (45, "45 menit"), (60, "1 jam"), (90, "1,5 jam")], 420.0);
                });
                ui.add_space(4.0);
                let n = self.d.routines.len();
                group().show(ui, |ui| { ui.spacing_mut().item_spacing.y = 0.0; for (i, r) in self.d.routines.iter().enumerate() { self.focus_row(ui, r, i + 1 == n, acts); } });
            }
            ui.add_space(16.0);
            self.focus_recap(ui, acts);
            ui.add_space(70.0);
        });
    }
    /// Satu kegiatan: jam hari ini dan bulan ini, ubah, lalu tombol Mulai.
    fn focus_row(&self, ui: &mut Ui, r: &Routine, last: bool, acts: &mut Vec<Act>) {
        let (q, _) = ui.allocate_exact_size(vec2(ui.available_width(), 60.0), Sense::hover());
        if !ui.is_rect_visible(q) { return; }
        let t = self.today;
        let c = rgb(r.color);
        let p = ui.painter().clone();
        if !last { p.hline(q.left() + 62.0..=q.right(), q.bottom(), Stroke::new(1.0_f32, line())); }
        let live = self.d.run.as_ref().filter(|x| x.tag == r.id);
        let now = live.map_or(0, |x| x.secs(self.now()));
        let day = self.d.spent(r.id, t, t + Duration::days(1)) + now;
        let month = { let (a, b) = Span::Month.range(t); self.d.spent(r.id, a, b) } + now;
        let m = pos2(q.left() + 34.0, q.center().y);
        p.circle_filled(m, 16.0, tint(c, 0.16));
        p.text(m, Align2::CENTER_CENTER, fi::TIMER, full(17.0), deep(c));
        let right = q.right() - 16.0;
        let btn = Rect::from_min_max(pos2(right - 96.0, q.center().y - 17.0), pos2(right, q.center().y + 17.0));
        // Digambar di ui anak supaya tinggi barisnya tidak ikut tergeser.
        let mut u = ui.new_child(egui::UiBuilder::new().max_rect(btn).id_salt(("tombol", r.id)));
        let b = match live { Some(x) if x.since.is_some() => Button::new(RichText::new(format!("{}  Jeda", ic::PAUSE)).size(14.0)).fill(fill()), Some(_) => Button::new(bold("Lanjut").size(14.0).color(Color32::WHITE)).fill(strong(c)), None => Button::new(RichText::new(format!("{}  Mulai", ic::PLAY)).size(14.0).color(deep(c))).fill(tint(c, 0.16)) };
        if u.put(btn, b).clicked() { acts.push(if live.is_some_and(|x| x.since.is_some()) { Act::Pause } else { Act::Start(r.id) }); }
        let e = Rect::from_center_size(pos2(btn.left() - 26.0, q.center().y), vec2(34.0, 34.0));
        let mut u = ui.new_child(egui::UiBuilder::new().max_rect(e).id_salt(("ubah", r.id)));
        if icon_btn(&mut u, ic::PENCIL_SIMPLE, "Ubah nama dan warna", muted()).clicked() { acts.push(Act::Edit(Edit::Routine(r.clone()))); }
        let mut sub: Vec<String> = vec![];
        if day >= 60 { sub.push(format!("{} hari ini", dur(day))); }
        if month >= 60 && month != day { sub.push(format!("{} bulan ini", brief(month))); }
        if sub.is_empty() { sub.push(if r.note.is_empty() { "Belum ada catatan bulan ini".into() } else { r.note.clone() }); }
        let x = q.left() + 64.0;
        line_text(&p, pos2(x, q.center().y - 9.5), &r.name, bold_f(15.0), ink(), e.left() - 10.0 - x, false);
        line_text(&p, pos2(x, q.center().y + 10.5), &sub.join("  ·  "), reg(12.5), muted(), e.left() - 10.0 - x, false);
    }
    fn focus_card(&mut self, ui: &mut Ui) {
        let now = self.now();
        let Some(run) = self.d.run.clone() else { return };
        let c = color(&self.d, run.tag);
        egui::Frame::new().fill(tint(c, 0.08)).corner_radius(18).inner_margin(18).show(ui, |ui| ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 24.0;
            // Cincin: sisa waktu kalau ada target, atau satu putaran tiap jam kalau bebas.
            let (r, _) = ui.allocate_exact_size(vec2(138.0, 138.0), Sense::hover());
            let p = ui.painter().clone();
            let (s, goal) = (run.secs(now), run.goal);
            let f = if goal > 0 { s as f32 / goal as f32 } else { (s % 3600) as f32 / 3600.0 }.clamp(0.0, 1.0);
            p.circle_stroke(r.center(), 63.0, Stroke::new(10.0_f32, tint(c, 0.20)));
            if f > 0.0 {
                let n = (f * 120.0).ceil().max(2.0) as usize;
                let at = |k: usize| { let a = (f * k as f32 / n as f32) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2; r.center() + vec2(a.cos(), a.sin()) * 63.0 };
                p.add(egui::Shape::line((0..=n).map(at).collect(), Stroke::new(10.0_f32, c)));
                for k in [0, n] { p.circle_filled(at(k), 5.0, c); }
            }
            let show = if goal > 0 { goal - s } else { s };
            p.text(r.center() - vec2(0.0, 4.0), Align2::CENTER_CENTER, digits(show), bold_f(if show >= 3600 { 25.0 } else { 32.0 }), ink());
            p.text(r.center() + vec2(0.0, 23.0), Align2::CENTER_CENTER, if run.since.is_none() { "dijeda" } else if goal > 0 { "tersisa" } else { "bebas" }, reg(12.5), muted());
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                self.focus_running(ui, run, now);
            });
        }));
    }
    fn focus_running(&mut self, ui: &mut Ui, r: Run, now: NaiveDateTime) {
        ui.add_space(12.0);
        ui.label(bold(name(&self.d, r.tag)).size(23.0));
        let start = r.begun.map_or(String::new(), |b| format!("Mulai jam {}", crate::social::clock(b)));
        ui.label(RichText::new(if r.goal > 0 { format!("{start}, target {}", dur(r.goal)) } else { start }).size(14.0).color(muted()));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let run = r.since.is_some();
            if ui.add(primary("Selesai")).clicked() { self.focus_stop(ui.ctx()); return; }
            if ui.add(Button::new(if run { "Jeda" } else { "Lanjut" }).fill(surface())).clicked() {
                self.focus_toggle(!run);
            }
            if r.goal > 0 && ui.add(Button::new("+10 menit").fill(surface())).clicked() { self.d.run.as_mut().unwrap().goal += 600; }
            if r.gap >= 60 && !run && ui.add(Button::new(format!("Hitung juga {} tadi", dur(r.gap))).fill(surface())).clicked() {
                let x = self.d.run.as_mut().unwrap();
                x.acc += x.gap; x.gap = 0; x.since = Some(now); set_beat(now);
            }
            if ui.add(quiet("Batalkan", danger())).clicked() { let was = self.d.clone(); self.d.run = None; self.say(ui.ctx(), "Timer dibatalkan", Some(was)); }
        });
    }
    fn focus_recap(&mut self, ui: &mut Ui, acts: &mut Vec<Act>) {
        let today = self.today;
        ui.horizontal(|ui| {
            ui.label(bold("Rekap jam").size(19.0));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(Button::new("Catat manual").fill(surface())).clicked() { acts.push(Act::New(Edit::Stint(Stint { tag: self.d.stints.last().map(|s| s.tag).filter(|t| get(&self.d.routines, Some(*t)).is_some()).or(self.d.routines.first().map(|r| r.id)).unwrap_or_default(), at: Some((self.now() - Duration::hours(1)).with_second(0).unwrap().with_nanosecond(0).unwrap()), secs: 3600, ..Default::default() }))); }
                ui.add_space(8.0);
                if segmented(ui, &mut self.fspan, &[(Span::Day, "Hari"), (Span::Week, "Minggu"), (Span::Month, "Bulan"), (Span::Year, "Tahun")], 300.0) { self.fday = today; }
                ui.add_space(8.0);
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| { ui.add_space(12.0); stepper(ui, self.fspan, &mut self.fday, today); });
            });
        });
        ui.add_space(6.0);
        let (a, b) = self.fspan.range(self.fday);
        let mut v: Vec<&Stint> = self.d.stints.iter().filter(|s| s.at.is_some_and(|t| t.date() >= a && t.date() < b)).collect();
        v.sort_by_key(|s| std::cmp::Reverse((s.at, s.id)));
        if v.is_empty() { return empty(ui, fi::TIMER, "Belum ada catatan di sini", "Tiap timer yang selesai otomatis masuk ke rekap ini."); }
        let total: i64 = v.iter().map(|s| s.secs).sum();
        let mut by: Vec<(Id, i64)> = vec![];
        for s in &v { let t = if get(&self.d.routines, Some(s.tag)).is_some() { s.tag } else { 0 }; match by.iter_mut().find(|x| x.0 == t) { Some(x) => x.1 += s.secs, None => by.push((t, s.secs)) } }
        by.sort_by_key(|x| std::cmp::Reverse(x.1));
        card().show(ui, |ui| ui.horizontal_top(|ui| {
            let wide = ui.available_width();
            let left = (wide * 0.46).floor();
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(vec2(left, 10.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(left);
                ui.spacing_mut().item_spacing.y = 5.0;
                ui.label(bold(dur(total)).size(25.0));
                ui.add_space(4.0);
                for (t, s) in &by {
                    let c = color(&self.d, *t);
                    ui.horizontal(|ui| { ui.set_height(20.0); ui.label(name(&self.d, *t)); ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(bold(brief(*s)).size(14.0))); });
                    bar(ui, left, *s as f32 / by[0].1 as f32, c);
                    ui.add_space(4.0);
                }
            });
            ui.add_space(28.0);
            ui.vertical(|ui| {
                let hour = |s: i64| s as f64 / 3600.0;
                let bars: Vec<(String, f64, String)> = match self.fspan {
                    Span::Day => (0..24).map(|h| { let s: i64 = v.iter().filter(|s| s.at.is_some_and(|t| t.hour() == h)).map(|s| s.secs).sum(); (if h % 6 == 0 { format!("{h:02}") } else { String::new() }, hour(s), format!("Mulai jam {h:02}: {}", brief(s))) }).collect(),
                    Span::Year => (0..12).map(|m| { let d = a + Months::new(m); let s = self.focus_sum(d, d + Months::new(1)); (BULAN[m as usize][..3].into(), hour(s), format!("{}: {}", BULAN[m as usize], brief(s))) }).collect(),
                    _ => a.iter_days().take_while(|d| *d < b).map(|d| { let s = self.focus_sum(d, d + Duration::days(1)); let t = if self.fspan == Span::Week { day_name(d)[..3].to_string() } else if d.day() == 1 || d.day() % 5 == 0 { d.day().to_string() } else { String::new() }; (t, hour(s), format!("{}: {}", long(d), brief(s))) }).collect(),
                };
                ui.add_space(4.0);
                columns(ui, (by.len() as f32 * 41.0 + 34.0).clamp(130.0, 210.0), &bars, accent());
            });
        }));
        section(ui, "Riwayat", muted());
        let n = v.len().min(80);
        group().show(ui, |ui| { ui.spacing_mut().item_spacing.y = 0.0; for (i, s) in v[..n].iter().enumerate() {
            let t = s.at.unwrap();
            let mut sub = vec![(format!("{}, {}", near(t.date(), today), crate::social::clock(t)), muted())];
            if !s.note.is_empty() { sub.push((s.note.clone(), muted())); }
            if row(ui, ("sesi", s.id), Row { title: &name(&self.d, s.tag), sub, badge: Some((fi::TIMER, color(&self.d, s.tag))), right: Some((brief(s.secs), ink())), last: i + 1 == n, ..Default::default() }).open { acts.push(Act::Edit(Edit::Stint((*s).clone()))); }
        } });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t(h: u32, m: u32) -> NaiveDateTime { NaiveDate::from_ymd_opt(2026, 12, 28).unwrap().and_hms_opt(h, m, 0).unwrap() }
    #[test]
    fn timer() {
        let mut r = Run { tag: 1, begun: Some(t(9, 0)), since: Some(t(9, 0)), ..Default::default() };
        assert_eq!(r.secs(t(9, 30)), 1800);
        r.pause(t(9, 30));
        assert_eq!(r.secs(t(11, 0)), 1800);
        r.since = Some(t(11, 0));
        // Laptop tidur jam 11.10, dibuka lagi jam 13.00: yang dihitung cuma sampai 11.10.
        r.settle(t(11, 10), t(13, 0));
        assert_eq!((r.secs(t(14, 0)), r.gap, r.since), (2400, 6600, None));
        let r = Run { since: Some(t(9, 0)), goal: 1500, ..Default::default() };
        assert!(!r.over(t(9, 24)) && r.over(t(9, 25)));
    }
    #[test]
    fn rentang() {
        let d = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        assert_eq!(Span::Month.range(d(2026, 12, 28)), (d(2026, 12, 1), d(2027, 1, 1)));
        assert_eq!(Span::Month.step(d(2027, 1, 31), -1), d(2026, 12, 1));
        assert_eq!(Span::Week.range(d(2026, 12, 27)).0, d(2026, 12, 21));
        assert_eq!(dur(8100), "2 jam 15 menit");
        assert_eq!(digits(3725), "1:02:05");
    }
}
