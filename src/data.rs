//! Isi aplikasi, cara menyimpannya, dan pembaca kalimat tugas.

use chrono::{Datelike, Duration, Months, NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

pub type Id = u64;
pub type Rgb = [u8; 3];

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub enum Repeat { #[default] No, Daily, Weekly, Monthly }

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Task {
    pub id: Id, pub title: String, pub note: String, pub due: Option<NaiveDate>, pub star: bool, pub repeat: Repeat,
    /// Tanggal asli untuk tugas bulanan, supaya tanggal 31 tidak bergeser jadi 28 selamanya.
    pub day: u32,
    pub cat: Option<Id>, pub project: Option<Id>, pub done: Option<NaiveDate>,
}
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Project { pub id: Id, pub name: String, pub note: String, pub date: Option<NaiveDate>, pub color: Rgb, pub closed: bool,
    /// Target jumlah, misalnya 100 video; 0 = tanpa target. `start` = yang sudah jadi, `account` = ditambah sendiri dari konten yang tayang di akun ini.
    pub target: u32, pub start: u32, pub account: Option<Id>, pub since: Option<NaiveDate> }

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
/// Jenis rutinitas dari versi lama. Sekarang semuanya kegiatan untuk Fokus (`Free`).
pub enum Kind { #[default] Daily, Weekly, Goal, /** Tanpa jadwal, cuma dicatat jamnya */ Free }

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Routine {
    pub id: Id, pub name: String, pub note: String, pub kind: Kind, pub color: Rgb,
    /// Mingguan: berapa kali seminggu. Target: jumlah akhirnya.
    pub goal: u32,
    /// Target: yang sudah selesai sebelum dicatat di sini.
    pub start: u32,
    pub log: BTreeMap<NaiveDate, u32>,
    /// Menit timer yang membuat harinya beres; 0 = tanpa timer.
    pub mins: u32,
    /// Target: dihitung sendiri dari konten yang tayang di akun ini, mulai tanggal `since`.
    pub account: Option<Id>, pub since: Option<NaiveDate>,
}
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Wait { pub id: Id, pub who: String, pub what: String, pub due: Option<NaiveDate>, pub project: Option<Id>, pub asked: u32, pub done: Option<NaiveDate> }

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Content { pub id: Id, pub title: String, pub hook: String, pub script: String, pub account: Option<Id>, pub stage: usize, pub due: Option<NaiveDate>, pub posted: Option<NaiveDate>, /** View di Instagram dan TikTok; None = belum diisi */ #[serde(skip_serializing_if = "Option::is_none")] pub ig: Option<u64>, #[serde(skip_serializing_if = "Option::is_none")] pub tt: Option<u64>, /** Nomor videonya di tiap situs, untuk memperbarui view */ #[serde(skip_serializing_if = "String::is_empty")] pub ig_id: String, #[serde(skip_serializing_if = "String::is_empty")] pub tt_id: String, /** Caption di tiap situs, untuk mencari pasangannya */ #[serde(skip_serializing_if = "String::is_empty")] pub ig_cap: String, #[serde(skip_serializing_if = "String::is_empty")] pub tt_cap: String, /** (suka, komentar) di tiap situs */ pub ig_react: Option<(u64, u64)>, pub tt_react: Option<(u64, u64)>, /** YouTube. Nomor videonya tidak memuat tanggal, jadi tanggalnya dicatat sendiri */ #[serde(skip_serializing_if = "Option::is_none")] pub yt: Option<u64>, #[serde(skip_serializing_if = "String::is_empty")] pub yt_id: String, #[serde(skip_serializing_if = "String::is_empty")] pub yt_cap: String, #[serde(skip_serializing_if = "Option::is_none")] pub yt_react: Option<(u64, u64)>, #[serde(skip_serializing_if = "Option::is_none")] pub yt_day: Option<NaiveDate> }
impl Content {
    pub fn views(&self) -> u64 { self.ig.unwrap_or(0) + self.tt.unwrap_or(0) + self.yt.unwrap_or(0) }
    pub fn seen(&self) -> bool { self.ig.is_some() || self.tt.is_some() || self.yt.is_some() }
    pub fn view_of(&mut self, s: Site) -> &mut Option<u64> { match s { Site::Ig => &mut self.ig, Site::Tt => &mut self.tt, Site::Yt => &mut self.yt } }
    pub fn view_on(&self, s: Site) -> Option<u64> { match s { Site::Ig => self.ig, Site::Tt => self.tt, Site::Yt => self.yt } }
    pub fn id_of(&self, s: Site) -> &str { match s { Site::Ig => &self.ig_id, Site::Tt => &self.tt_id, Site::Yt => &self.yt_id } }
    pub fn react_of(&self, s: Site) -> Option<(u64, u64)> { match s { Site::Ig => self.ig_react, Site::Tt => self.tt_react, Site::Yt => self.yt_react } }
    /// Nomor video di semua situs.
    pub fn ids(&self) -> impl Iterator<Item = &String> { [&self.ig_id, &self.tt_id, &self.yt_id].into_iter().filter(|x| !x.is_empty()) }
    /// (suka, komentar, view) dari situs yang suka dan komentarnya diketahui.
    pub fn react(&self) -> Option<(u64, u64, u64)> {
        [(self.ig_react, self.ig), (self.tt_react, self.tt), (self.yt_react, self.yt)].into_iter().filter_map(|(r, v)| r.map(|(l, c)| (l, c, v.unwrap_or(0)))).reduce(|a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2))
    }
}

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Idea { pub id: Id, pub topic: String, pub text: String, pub hook: String, pub account: Option<Id>, pub used: Vec<NaiveDate> }

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Note { pub id: Id, pub text: String, pub at: Option<NaiveDate> }

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tag { pub id: Id, pub name: String, pub color: Rgb, /** Foto pilihan sendiri; kosong = ikut foto akun yang login */ #[serde(skip_serializing_if = "String::is_empty")] pub photo: String }

/// Sesi Claude yang disematkan
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pin { pub id: Id, pub title: String, pub url: String }

/// Satu sesi fokus yang sudah selesai
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stint { pub id: Id, pub tag: Id, pub at: Option<NaiveDateTime>, pub secs: i64, pub note: String }
/// Timer yang sedang ada. `since` kosong = dijeda; `acc` = detik yang sudah terkumpul; `goal` 0 = bebas; `gap` = jeda karena laptop mati.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Run { pub tag: Id, pub begun: Option<NaiveDateTime>, pub since: Option<NaiveDateTime>, pub acc: i64, pub goal: i64, pub gap: i64, /** Dimulai dari HP, jadi laptop yang tidur tidak menghentikannya */ pub hp: bool }

/// Catatan di dalam proyek
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Memo { pub id: Id, pub project: Id, pub title: String, pub text: String, pub at: Option<NaiveDate> }

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub enum Site { #[default] Ig, Tt, Yt }
pub const SITES: [Site; 3] = [Site::Ig, Site::Tt, Site::Yt];

/// Satu akun IG, TikTok, atau YouTube milik sebuah `Tag` di `accounts`.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Social { pub id: Id, pub account: Id, pub site: Site, pub user: String, /** Nama folder profil browsernya */ pub profile: String, pub opened: bool }

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Target { pub social: Id, /** Kosong = pakai caption utama */ pub caption: String, pub done: Option<NaiveDate> }

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Post { pub id: Id, pub title: String, pub caption: String, pub files: Vec<String>, pub at: Option<NaiveDateTime>, pub targets: Vec<Target>, pub content: Option<Id> }
impl Post {
    pub fn finished(&self) -> bool { !self.targets.is_empty() && self.targets.iter().all(|t| t.done.is_some()) }
    pub fn name(&self) -> String {
        if !self.title.trim().is_empty() { return self.title.trim().into(); }
        self.caption.lines().map(str::trim).find(|l| !l.is_empty()).map(String::from).or_else(|| self.files.first().map(|f| f.rsplit(['/', '\\']).next().unwrap_or(f).into())).unwrap_or("Tanpa judul".into())
    }
    pub fn caption_for(&self, k: usize) -> String { let c = &self.targets[k].caption; if c.trim().is_empty() { self.caption.clone() } else { c.clone() } }
}

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Data {
    pub next: Id,
    pub cats: Vec<Tag>, pub accounts: Vec<Tag>, pub tasks: Vec<Task>, pub projects: Vec<Project>, pub routines: Vec<Routine>,
    pub waits: Vec<Wait>, pub contents: Vec<Content>, pub ideas: Vec<Idea>, pub inbox: Vec<Note>, pub socials: Vec<Social>, pub posts: Vec<Post>, pub memos: Vec<Memo>, pub pins: Vec<Pin>, /** File Google Sheets yang disematkan */ pub sheets: Vec<Pin>, /** Sheet dibuka di jendela terpisah, dipakai kalau Google menolak login di dalam Kerjain */ pub sheet_window: bool, /** Sheet tetap berwarna asli walau temanya gelap */ pub sheet_light: bool,
    /// Kegiatan fokus dari versi lama (sekarang jadi rutinitas), sesi yang tercatat, timer yang sedang ada, dan lama terakhir yang dipilih
    pub focuses: Vec<Tag>, pub stints: Vec<Stint>, pub run: Option<Run>, pub focus_min: u32, pub joined: bool, pub flat: bool,
    /// Kapan view terakhir diambil, dan video yang sengaja dihapus dari laporan
    pub views_at: Option<NaiveDateTime>, pub gone: Vec<String>,
    /// Jam pengingat, 0-23
    pub remind: Vec<u32>,
    /// 0 = terang, 1 = gelap, 2 = ikut Windows
    pub theme: u8,
    /// Bentuk datanya, lihat `FORM`
    pub form: u32,
}
/// Dinaikkan tiap kali bentuk data berubah sampai versi sebelumnya tidak bisa membacanya.
pub const FORM: u32 = 2;

pub trait HasId { fn id(&self) -> Id; }
macro_rules! has_id { ($($t:ty),*) => { $(impl HasId for $t { fn id(&self) -> Id { self.id } })* } }
has_id!(Task, Project, Routine, Wait, Content, Idea, Note, Tag, Social, Post, Memo, Pin, Stint);
/// Ganti yang ber-id sama, atau tambahkan.
pub fn put<T: HasId>(v: &mut Vec<T>, x: T) {
    match v.iter_mut().find(|y| y.id() == x.id()) { Some(y) => *y = x, None => v.push(x) }
}
pub fn get<T: HasId>(v: &[T], id: Option<Id>) -> Option<&T> { id.and_then(|i| v.iter().find(|x| x.id() == i)) }

pub const STAGES: [&str; 6] = ["Ide", "Naskah", "Rekam", "Edit", "Siap upload", "Tayang"];
pub const LIVE: usize = 5;
pub const BULAN: [&str; 12] = ["Januari", "Februari", "Maret", "April", "Mei", "Juni", "Juli", "Agustus", "September", "Oktober", "November", "Desember"];
pub const HARI: [&str; 7] = ["Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu", "Minggu"];

pub const BLUE: Rgb = [0, 113, 240];
pub const COLORS: [Rgb; 9] = [BLUE, [255, 149, 0], [40, 167, 80], [175, 82, 222], [255, 69, 110], [48, 160, 185], [88, 86, 214], [162, 132, 94], [142, 142, 147]];

pub fn day_name(d: NaiveDate) -> &'static str { HARI[d.weekday().num_days_from_monday() as usize] }
pub fn long(d: NaiveDate) -> String { format!("{}, {} {}", day_name(d), d.day(), BULAN[d.month0() as usize]) }
/// "Hari ini", "Besok", "Senin", atau "8 Jan"
pub fn near(d: NaiveDate, today: NaiveDate) -> String {
    match (d - today).num_days() {
        0 => "Hari ini".into(), 1 => "Besok".into(), -1 => "Kemarin".into(), 2..=6 => day_name(d).into(),
        _ => { let y = if d.year() != today.year() && (d - today).num_days().abs() > 180 { format!(" {}", d.year()) } else { String::new() }; format!("{} {}{y}", d.day(), &BULAN[d.month0() as usize][..3]) }
    }
}
/// Sama dengan `near`, untuk di tengah kalimat.
pub fn mid(d: NaiveDate, today: NaiveDate) -> String { let s = near(d, today); if (d - today).num_days().abs() <= 1 { s.to_lowercase() } else { s } }
pub fn monday(d: NaiveDate) -> NaiveDate { d - Duration::days(d.weekday().num_days_from_monday() as i64) }
fn month_day(base: NaiveDate, add: u32, day: u32) -> NaiveDate {
    let m = base.with_day(1).unwrap() + Months::new(add);
    (0..4).find_map(|k| m.with_day(day.max(1) - k.min(day.max(1) - 1))).unwrap_or(m)
}

impl Task {
    /// Tanggal berikutnya yang pasti sesudah hari ini.
    pub fn next_due(&self, today: NaiveDate) -> NaiveDate {
        let base = self.due.unwrap_or(today);
        let after = base.max(today);
        match self.repeat {
            Repeat::Weekly => { let d = (after - base).num_days(); base + Duration::days((d / 7 + 1) * 7) }
            Repeat::Monthly => { let day = if self.day > 0 { self.day } else { base.day() }; (1..).map(|i| month_day(base, i, day)).find(|d| *d > today).unwrap() }
            _ => after + Duration::days(1),
        }
    }
}

impl Data {
    pub fn id(&mut self) -> Id { self.next += 1; self.next }
    /// Isi pertama kali. Kalau saat dibangun ada `pribadi/awal.json`, itu yang dipakai.
    pub fn first() -> Self { serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/awal.json"))).unwrap_or_else(|_| Self::sample()) }
    /// Dulu Fokus punya daftar kegiatan sendiri. Digabung sekali: yang namanya sama menyatu, sisanya jadi kegiatan tanpa jadwal.
    pub fn join(&mut self) {
        if std::mem::replace(&mut self.joined, true) { return; }
        for t in std::mem::take(&mut self.focuses) {
            let same = |r: &&Routine| r.kind != Kind::Goal && r.name.trim().to_lowercase() == t.name.trim().to_lowercase();
            if let Some(id) = self.routines.iter().find(same).map(|r| r.id) {
                for s in &mut self.stints { if s.tag == t.id { s.tag = id; } }
                if let Some(r) = self.run.as_mut().filter(|r| r.tag == t.id) { r.tag = id; }
            } else { self.routines.push(Routine { id: t.id, name: t.name, color: t.color, kind: Kind::Free, goal: 1, ..Default::default() }); }
        }
    }
    /// Detik timer satu rutinitas di rentang [a, b).
    pub fn spent(&self, id: Id, a: NaiveDate, b: NaiveDate) -> i64 { self.stints.iter().filter(|s| s.tag == id && s.at.is_some_and(|t| t.date() >= a && t.date() < b)).map(|s| s.secs).sum() }
    /// Rutinitas dihapus: yang memakai timer jadi kegiatan Fokus, yang cuma dicentang jadi tugas berulang, yang bertarget jadi proyek.
    pub fn flatten(&mut self, today: NaiveDate) {
        if std::mem::replace(&mut self.flat, true) { return; }
        for r in std::mem::take(&mut self.routines) {
            let used = r.mins > 0 || self.stints.iter().any(|s| s.tag == r.id) || self.run.as_ref().is_some_and(|x| x.tag == r.id);
            let sum = r.log.values().sum::<u32>();
            match r.kind {
                Kind::Goal => {
                    let same = |p: &&mut Project| p.name.trim().to_lowercase() == r.name.trim().to_lowercase();
                    let id = r.id;
                    if self.projects.iter_mut().find(same).is_none() { self.projects.push(Project { id, name: r.name.clone(), note: r.note.clone(), color: r.color, ..Default::default() }); }
                    if let Some(p) = self.projects.iter_mut().find(same) { (p.target, p.start, p.account, p.since) = (r.goal, r.start + sum, r.account, r.since); }
                    // Jam yang pernah tercatat untuknya tetap punya nama di rekap.
                    if used { self.routines.push(Routine { id: self.next + 1, kind: Kind::Free, ..r.clone() }); self.next += 1; let new = self.next; for s in &mut self.stints { if s.tag == id { s.tag = new; } } if let Some(x) = self.run.as_mut().filter(|x| x.tag == id) { x.tag = new; } }
                }
                Kind::Daily | Kind::Weekly if !used => {
                    let week = r.kind == Kind::Weekly;
                    let m = monday(today);
                    let done = if week { r.log.range(m..=m + Duration::days(6)).map(|x| x.1).sum::<u32>() >= r.goal.max(1) } else { r.log.contains_key(&today) };
                    let due = match (week, done) { (true, false) => m + Duration::days(6), (true, true) => m + Duration::days(13), (false, false) => today, (false, true) => today + Duration::days(1) };
                    self.tasks.push(Task { id: r.id, title: r.name, note: r.note, due: Some(due), day: due.day(), repeat: if week { Repeat::Weekly } else { Repeat::Daily }, ..Default::default() });
                }
                _ => self.routines.push(Routine { kind: Kind::Free, goal: 1, mins: 0, log: Default::default(), ..r }),
            }
        }
    }
    /// Yang sudah tercapai di proyek bertarget, termasuk konten yang dihitung otomatis.
    pub fn reached(&self, p: &Project) -> u32 { p.start + p.account.map_or(0, |a| self.contents.iter().filter(|c| c.stage == LIVE && c.account == Some(a) && p.since.is_none_or(|d| c.posted.is_some_and(|x| x >= d))).count() as u32) }
    fn sample() -> Self {
        let mut d = Data { remind: vec![6, 12, 20], ..Default::default() };
        for (n, c) in [("Kuliah", 3), ("Kerja", 0), ("Pribadi", 2)] { let id = d.id(); d.cats.push(Tag { id, name: n.into(), color: COLORS[c], ..Default::default() }); }
        for (n, c) in [("Instagram", 4), ("TikTok", 6)] { let id = d.id(); d.accounts.push(Tag { id, name: n.into(), color: COLORS[c], ..Default::default() }); }
        let id = d.id();
        d.routines.push(Routine { id, name: "Belajar".into(), kind: Kind::Free, goal: 1, color: COLORS[2], ..Default::default() });
        d
    }
    /// Tandai selesai. Tugas berulang dicatat selesai lalu dijadwalkan lagi.
    pub fn finish(&mut self, id: Id, today: NaiveDate) {
        let Some(i) = self.tasks.iter().position(|t| t.id == id) else { return };
        if self.tasks[i].repeat == Repeat::No { self.tasks[i].done = Some(today); return; }
        let copy = Task { id: self.id(), done: Some(today), repeat: Repeat::No, ..self.tasks[i].clone() };
        self.tasks[i].due = Some(self.tasks[i].next_due(today));
        self.tasks.push(copy);
    }
    pub fn open(&self) -> impl Iterator<Item = &Task> { self.tasks.iter().filter(|t| t.done.is_none()) }
    pub fn due_tasks(&self, today: NaiveDate) -> Vec<&Task> {
        let mut v: Vec<_> = self.open().filter(|t| t.due.is_some_and(|d| d <= today)).collect();
        v.sort_by_key(|t| (!t.star, t.due, t.id));
        v
    }
    pub fn due_waits(&self, today: NaiveDate) -> Vec<&Wait> { self.waits.iter().filter(|w| w.done.is_none() && w.due.is_some_and(|d| d <= today)).collect() }
    pub fn due_contents(&self, today: NaiveDate) -> Vec<&Content> { self.contents.iter().filter(|c| c.stage < LIVE && c.due.is_some_and(|d| d <= today)).collect() }
    /// Posting hari ini atau yang sudah lewat tapi belum tayang.
    pub fn due_posts(&self, today: NaiveDate) -> Vec<&Post> {
        let mut v: Vec<_> = self.posts.iter().filter(|p| !p.finished() && p.at.is_some_and(|a| a.date() <= today)).collect();
        v.sort_by_key(|p| p.at);
        v
    }
    /// Kalimat pengingat; None kalau tidak ada yang perlu dikerjakan.
    pub fn summary(&self, today: NaiveDate) -> Option<String> {
        let mut p = vec![];
        for (n, t) in [(self.due_tasks(today).len(), "tugas"), (self.due_posts(today).len(), "posting"), (self.due_contents(today).len(), "konten"), (self.due_waits(today).len(), "perlu ditagih")] {
            if n > 0 { p.push(format!("{n} {t}")); }
        }
        (!p.is_empty()).then(|| p.join(", "))
    }
}

/// Baca "kirim laporan besok ! #kuliah" jadi tugas lengkap.
pub fn parse(s: &str, d: &Data, today: NaiveDate) -> Task {
    let w: Vec<&str> = s.split_whitespace().collect();
    let low: Vec<String> = w.iter().map(|x| x.trim_matches(|c| c == ',' || c == '.').to_lowercase()).collect();
    let at = |i: usize| low.get(i).map_or("", |x| x.as_str());
    let wd = |x: &str| HARI.iter().position(|h| h.to_lowercase() == x || (x == "jum'at" && *h == "Jumat"));
    let next = |k: usize| { let n = (k as i64 - today.weekday().num_days_from_monday() as i64).rem_euclid(7); today + Duration::days(if n == 0 { 7 } else { n }) };
    let mut t = Task::default();
    let mut keep = vec![];
    let mut i = 0;
    while i < w.len() {
        let x = at(i);
        let free = t.due.is_none();
        let mut used = 0;
        if x == "tiap" || x == "setiap" {
            let r = match at(i + 1) { "hari" => Some((Repeat::Daily, today)), "minggu" => Some((Repeat::Weekly, today)), "bulan" => Some((Repeat::Monthly, today)), y => wd(y).map(|k| (Repeat::Weekly, if today.weekday().num_days_from_monday() as usize == k { today } else { next(k) })) };
            if let Some((r, d)) = r { t.repeat = r; if free { t.due = Some(d); } used = 2; }
        } else if x == "!" { t.star = true; used = 1; }
        else if let Some(tag) = x.strip_prefix('#').filter(|x| !x.is_empty()) {
            let same = |n: &str| n.to_lowercase().replace(' ', "").starts_with(tag);
            if let Some(c) = d.cats.iter().find(|c| same(&c.name)) { t.cat = Some(c.id); used = 1; }
            else if let Some(p) = d.projects.iter().find(|p| !p.closed && same(&p.name)) { t.project = Some(p.id); used = 1; }
        } else if free && x == "hari" && at(i + 1) == "ini" { t.due = Some(today); used = 2; }
        else if free && x == "besok" { t.due = Some(today + Duration::days(1)); used = 1; }
        else if free && x == "lusa" { t.due = Some(today + Duration::days(2)); used = 1; }
        else if free && x == "minggu" && at(i + 1) == "depan" { t.due = Some(monday(today) + Duration::days(7)); used = 2; }
        else if let (true, Some(k)) = (free, wd(x)) {
            // "3 minggu", "per minggu", "minggu ini" bukan hari Minggu.
            let before = if i > 0 { at(i - 1) } else { "" };
            let unit = x == "minggu" && (matches!(at(i + 1), "ini" | "lalu" | "ke") || matches!(before, "per" | "se" | "satu" | "dua" | "akhir" | "sebulan") || before.parse::<u32>().is_ok());
            if !unit { t.due = Some(next(k)); used = 1; }
        } else if let (true, Some((a, b))) = (free, x.split_once('/')) {
            if let (Ok(a), Ok(b)) = (a.parse(), b.parse()) { if let Some(d) = date(a, b, today) { t.due = Some(d); used = 1; } }
        } else if let (true, Ok(a)) = (free, x.parse::<u32>()) {
            let y = at(i + 1);
            if y.len() >= 3 { if let Some(m) = BULAN.iter().position(|b| { let b = b.to_lowercase(); b == y || b[..3] == *y }) { if let Some(d) = date(a, m as u32 + 1, today) { t.due = Some(d); used = 2; } } }
        }
        if used == 0 { keep.push(w[i]); i += 1; } else { i += used; }
    }
    t.title = keep.join(" ");
    // Kalimat yang isinya cuma tanggal tetap punya judul.
    if t.title.is_empty() { return Task { title: s.trim().into(), ..Default::default() }; }
    t.day = t.due.map_or(0, |d| d.day());
    t
}
fn date(day: u32, month: u32, today: NaiveDate) -> Option<NaiveDate> {
    let d = NaiveDate::from_ymd_opt(today.year(), month, day)?;
    if d < today { NaiveDate::from_ymd_opt(today.year() + 1, month, day) } else { Some(d) }
}

// ---------- Penyimpanan ----------

pub fn dir() -> PathBuf {
    if let Some(p) = std::env::var_os("KERJAIN_DATA") { return p.into(); }
    match std::env::var_os("APPDATA") { Some(p) => PathBuf::from(p).join("Kerjain"), None => PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".kerjain") }
}
fn file() -> PathBuf { dir().join("kerjain.json") }
/// Tempat data sampai 0.18.0. Versi lama mengira data baru rusak lalu menggantinya dengan cadangan,
/// jadi sekarang di sini ada folder kosong: versi lama gagal membukanya dan tidak menyimpan apa pun.
fn old_file() -> PathBuf { dir().join("data.json") }
fn stamp() -> String { chrono::Local::now().format("%Y%m%d-%H%M%S").to_string() }
fn guard() {
    let p = old_file();
    if p.is_file() && std::fs::rename(&p, dir().join(format!("data-lama-{}.json", stamp()))).is_err() { return; }
    let _ = std::fs::create_dir_all(p);
}
/// Data dari versi sebelumnya, dipindah sekali. true = diambil dari berkas yang salah dikira rusak oleh versi lama.
fn adopt() -> Option<(Data, bool)> {
    let raw = std::fs::read(old_file()).ok()?;
    let now = read(&old_file());
    if now.as_ref().is_some_and(|d| d.flat) { return now.map(|d| (d, false)); }
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir()).ok()?.flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("data-rusak-"))).collect();
    v.sort();
    match v.iter().rev().find_map(|p| read(p)).filter(|d| d.flat) {
        Some(d) => Some((d, true)),
        None => { if now.is_none() { let _ = std::fs::write(file(), raw); } now.map(|d| (d, false)) }
    }
}
pub fn backup_dir() -> PathBuf { dir().join("cadangan") }

/// Cadangan yang ada, terbaru dulu.
pub fn backups() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(backup_dir()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    v.sort_by_key(|p| std::cmp::Reverse(p.file_stem().map(|n| n.to_owned())));
    v
}
pub fn read(p: &std::path::Path) -> Option<Data> { decode(&std::fs::read(p).ok()?) }
fn decode(b: &[u8]) -> Option<Data> { serde_json::from_slice::<Data>(b).ok().filter(|d| d.form <= FORM).map(|d| Data { form: FORM, ..d }) }

pub struct Loaded { pub data: Data, pub note: Option<String>, pub can_save: bool }
/// Versi pertama bernama Garapin; datanya disalin sekali, yang lama dibiarkan.
fn move_old(old: &std::path::Path) {
    let from = old.join("data.json");
    if dir().exists() || !from.exists() { return; }
    let tmp = dir().join("data.tmp");
    if std::fs::create_dir_all(dir()).is_ok() && std::fs::copy(from, &tmp).is_ok() { let _ = std::fs::rename(tmp, file()); }
}
pub fn load() -> Loaded {
    if let Some(p) = std::env::var_os("APPDATA").filter(|_| std::env::var_os("KERJAIN_DATA").is_none()) { move_old(&PathBuf::from(p).join("Garapin")); }
    let ok = |data: Data, note| Loaded { data: Data { form: FORM, ..data }, note, can_save: true };
    if !file().exists() {
        if let Some((d, back)) = adopt() {
            // Yang lama baru disingkirkan sesudah yang baru benar-benar tertulis.
            if let Err(e) = save(&d) { return Loaded { data: d, note: Some(e), can_save: false }; }
            guard();
            return ok(d, back.then(|| "Data yang tadi hilang sudah dikembalikan.".into()));
        }
    }
    if !file().exists() && old_file().is_file() { return Loaded { data: Data::first(), note: Some("Data tidak bisa dibuka, jadi perubahan tidak akan disimpan. Tutup lalu buka lagi.".into()), can_save: false }; }
    guard();
    match std::fs::read(file()) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => match backups().iter().find_map(|p| read(p)) {
            Some(d) => ok(d, Some("Data utama hilang, jadi dipakai cadangan terakhir.".into())),
            None => ok(Data::first(), None),
        },
        // Jangan sampai data yang cuma sedang terkunci tertimpa data kosong.
        Err(e) => Loaded { data: Data::first(), note: Some(format!("Data tidak bisa dibuka, jadi perubahan tidak akan disimpan. Tutup lalu buka lagi. ({e})")), can_save: false },
        Ok(b) => match decode(&b) {
            Some(d) => ok(d, None),
            // Tulisannya utuh, cuma tidak dikenal: dari Kerjain yang lebih baru. Jangan disentuh.
            None if serde_json::from_slice::<serde_json::Value>(&b).is_ok_and(|v| v.is_object()) => Loaded { data: Data::first(), note: Some("Datamu aman, tapi dibuat oleh Kerjain yang lebih baru dari ini. Buka Kerjain versi terbaru. Perubahan di sini tidak disimpan.".into()), can_save: false },
            None => {
                let aside = dir().join(format!("data-rusak-{}.json", stamp()));
                if std::fs::rename(file(), &aside).is_err() { return Loaded { data: Data::first(), note: Some("Data tidak terbaca, jadi perubahan tidak akan disimpan.".into()), can_save: false }; }
                match backups().iter().find_map(|p| read(p)) {
                    Some(d) => ok(d, Some("Data rusak, jadi dipakai cadangan terakhir. Berkas lamanya tetap disimpan.".into())),
                    None => ok(Data::first(), Some("Data rusak dan belum ada cadangan. Berkas lamanya tetap disimpan.".into())),
                }
            }
        },
    }
}
/// Tulis ke berkas sementara dulu, baru menggantikan yang lama, jadi mati lampu di tengah jalan tidak merusak data.
pub fn save(d: &Data) -> Result<(), String> {
    use std::io::Write;
    let run = || -> std::io::Result<()> {
        std::fs::create_dir_all(backup_dir())?;
        let today = backup_dir().join(format!("{}.json", chrono::Local::now().format("%Y-%m-%d")));
        if !today.exists() && file().exists() {
            std::fs::copy(file(), &today)?;
            for p in backups().into_iter().skip(30) { let _ = std::fs::remove_file(p); }
        }
        let tmp = dir().join("data.tmp");
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(&serde_json::to_vec_pretty(d)?)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(tmp, file())
    };
    run().map_err(|e| format!("Gagal menyimpan: {e}"))
}
/// Penyimpanan jalan di belakang supaya tampilan tidak menunggu disk. Yang disimpan selalu isi terbaru.
#[derive(Default)]
struct Queue { next: Option<Data>, busy: bool, err: Option<String> }
static QUEUE: (std::sync::Mutex<Queue>, std::sync::Condvar) = (std::sync::Mutex::new(Queue { next: None, busy: false, err: None }), std::sync::Condvar::new());
pub fn save_later(d: Data) {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| { std::thread::spawn(|| loop {
        let Ok(q) = QUEUE.0.lock() else { return };
        let Ok(mut q) = QUEUE.1.wait_while(q, |q| q.next.is_none()) else { return };
        let Some(d) = q.next.take() else { continue };
        q.busy = true;
        drop(q);
        let r = save(&d);
        let Ok(mut q) = QUEUE.0.lock() else { return };
        q.busy = false;
        if let Err(e) = r { q.err = Some(e); }
        QUEUE.1.notify_all();
    }); });
    if let Ok(mut q) = QUEUE.0.lock() { q.next = Some(d); QUEUE.1.notify_all(); }
}
/// Tunggu sampai semuanya tertulis.
pub fn flush() { if let Ok(q) = QUEUE.0.lock() { let _ = QUEUE.1.wait_timeout_while(q, std::time::Duration::from_secs(10), |q| q.busy || q.next.is_some()); } }
pub fn save_err() -> Option<String> { QUEUE.0.lock().ok()?.err.take() }
pub fn backup_now() -> Result<(), String> {
    flush();
    std::fs::copy(file(), backup_dir().join(format!("{}.json", chrono::Local::now().format("%Y-%m-%d %H.%M.%S")))).map(|_| ()).map_err(|e| format!("Gagal mencadangkan: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn d(y: i32, m: u32, t: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, t).unwrap() }
    // 25 Desember 2026 = Jumat
    fn now() -> NaiveDate { d(2026, 12, 25) }

    #[test]
    fn kalimat() {
        let mut data = Data::sample();
        data.projects.push(Project { id: 90, name: "Lomba Kampus".into(), ..Default::default() });
        let p = |s: &str| { let t = parse(s, &data, now()); (t.title, t.due, t.star, t.repeat) };
        assert_eq!(p("Kirim laporan besok !"), ("Kirim laporan".into(), Some(d(2026, 12, 26)), true, Repeat::No));
        assert_eq!(p("rapat senin"), ("rapat".into(), Some(d(2026, 12, 28)), false, Repeat::No));
        assert_eq!(p("bayar kos 5 jan").1, Some(d(2027, 1, 5)));
        assert_eq!(p("bayar kos 5/1").1, Some(d(2027, 1, 5)));
        assert_eq!(p("rekap poin tiap jumat"), ("rekap poin".into(), Some(now()), false, Repeat::Weekly));
        assert_eq!(p("target 3 minggu").1, None);
        assert_eq!(p("evaluasi minggu ini"), ("evaluasi minggu ini".into(), None, false, Repeat::No));
        assert_eq!(p("evaluasi minggu depan").1, Some(d(2026, 12, 28)));
        assert_eq!(p("main minggu").1, Some(d(2026, 12, 27)));
        assert_eq!(p("beli 2 papan 3x3"), ("beli 2 papan 3x3".into(), None, false, Repeat::No));
        assert_eq!(p("besok").0, "besok");
        assert_eq!(p("cek 31/2").1, None);
        let t = parse("cek web #ker", &data, now());
        assert_eq!(get(&data.cats, t.cat).unwrap().name, "Kerja");
        let t = parse("cari sponsor #lomba", &data, now());
        assert_eq!(get(&data.projects, t.project).unwrap().name, "Lomba Kampus");
        assert_eq!(parse("post #promo", &data, now()).title, "post #promo");
    }
    #[test]
    fn berulang() {
        let mut t = Task { due: Some(d(2026, 12, 1)), repeat: Repeat::Weekly, ..Default::default() };
        assert_eq!(t.next_due(now()), d(2026, 12, 29));
        t.due = Some(now()); assert_eq!(t.next_due(now()), d(2027, 1, 1));
        t.due = Some(d(2026, 12, 30)); assert_eq!(t.next_due(now()), d(2027, 1, 6));
        t.repeat = Repeat::Daily; t.due = Some(d(2026, 12, 1)); assert_eq!(t.next_due(now()), d(2026, 12, 26));
        let mut m = Task { due: Some(d(2027, 1, 31)), repeat: Repeat::Monthly, day: 31, ..Default::default() };
        m.due = Some(m.next_due(d(2027, 1, 31))); assert_eq!(m.due, Some(d(2027, 2, 28)));
        m.due = Some(m.next_due(d(2027, 2, 28))); assert_eq!(m.due, Some(d(2027, 3, 31)));
    }
    #[test]
    fn selesai_berulang_tersimpan() {
        let mut x = Data::sample();
        let id = x.id();
        x.tasks.push(Task { id, title: "a".into(), due: Some(now()), repeat: Repeat::Daily, ..Default::default() });
        x.finish(id, now());
        assert_eq!(x.open().count(), 1);
        assert_eq!(x.tasks.iter().filter(|t| t.done == Some(now())).count(), 1);
        assert!(x.due_tasks(now()).is_empty());
    }
    #[test]
    fn versi_lama_dipindah() {
        let day = d(2026, 12, 28); // Senin
        let at = day.and_hms_opt(9, 0, 0);
        let mut x = Data { next: 50, ..Default::default() };
        x.routines = vec![
            Routine { id: 1, name: "Membaca".into(), mins: 40, ..Default::default() },
            Routine { id: 2, name: "Laporan mingguan".into(), kind: Kind::Weekly, goal: 1, ..Default::default() },
            Routine { id: 3, name: "Seratus video".into(), kind: Kind::Goal, goal: 100, start: 3, account: Some(5), since: Some(d(2026, 12, 10)), log: [(day, 2)].into(), ..Default::default() },
        ];
        x.focuses = vec![Tag { id: 7, name: "membaca ".into(), ..Default::default() }, Tag { id: 8, name: "Ngoding".into(), color: BLUE, ..Default::default() }];
        x.stints = vec![Stint { id: 20, tag: 7, at, secs: 1500, ..Default::default() }, Stint { id: 21, tag: 8, at, secs: 600, ..Default::default() }];
        x.run = Some(Run { tag: 7, ..Default::default() });
        x.join(); x.flatten(day); x.join(); x.flatten(day);
        assert_eq!(x.routines.iter().map(|r| (r.id, r.kind)).collect::<Vec<_>>(), [(1, Kind::Free), (8, Kind::Free)]);
        assert_eq!((x.run.as_ref().unwrap().tag, x.spent(1, day, day + Duration::days(1)), x.spent(8, day, day + Duration::days(1))), (1, 1500, 600));
        assert_eq!((x.tasks.len(), x.tasks[0].repeat, x.tasks[0].due), (1, Repeat::Weekly, Some(d(2027, 1, 3))));
        for (a, p, st) in [(5, 20, LIVE), (5, 9, LIVE), (6, 20, LIVE), (5, 20, 1)] { x.contents.push(Content { account: Some(a), posted: Some(d(2026, 12, p)), stage: st, ..Default::default() }); }
        assert_eq!((x.projects.len(), x.projects[0].target, x.reached(&x.projects[0])), (1, 100, 6));
    }
    #[test]
    fn simpan_dan_pulih() {
        let p = std::env::temp_dir().join(format!("kerjain-tes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::env::set_var("KERJAIN_DATA", &p);
        // Pindahan dari nama lama
        let old = p.with_extension("lama");
        std::fs::create_dir_all(&old).unwrap();
        let mut o = Data::first();
        o.inbox.push(Note { id: 50, text: "dari versi lama".into(), at: None });
        std::fs::write(old.join("data.json"), serde_json::to_vec(&o).unwrap()).unwrap();
        move_old(&old);
        assert_eq!(load().data, Data { form: FORM, ..o.clone() });
        std::fs::write(old.join("data.json"), b"{}").unwrap();
        move_old(&old);
        assert_eq!(load().data, Data { form: FORM, ..o.clone() });
        std::fs::remove_dir_all(&old).unwrap();
        let mut x = load().data;
        save(&x).unwrap();
        x.inbox.push(Note { id: 999, text: "halo".into(), at: None });
        save(&x).unwrap();
        assert_eq!(load().data, x);
        backup_now().unwrap();
        std::fs::write(file(), b"{rusak").unwrap();
        let l = load();
        assert!(l.note.is_some() && l.can_save);
        assert_eq!(l.data, x);
        assert!(std::fs::read_dir(&p).unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with("data-rusak")));
        // Kerjain yang lebih baru sudah mengubah bentuknya: berkasnya tidak disentuh.
        let v = format!(r#"{{"form":{},"tasks":"baru"}}"#, FORM + 1);
        std::fs::write(file(), &v).unwrap();
        assert!(!load().can_save && std::fs::read_to_string(file()).unwrap() == v);
        std::fs::remove_dir_all(&p).unwrap();
        // Versi lama mengira data baru rusak, lalu menulis cadangan lama ke data.json.
        std::fs::create_dir_all(&p).unwrap();
        x.flat = true;
        std::fs::write(p.join("data-rusak-20261228-231610.json"), serde_json::to_vec(&x).unwrap()).unwrap();
        std::fs::write(old_file(), b"{\"next\":24}").unwrap();
        let l = load();
        assert!(l.data == x && l.note.is_some() && l.can_save);
        assert!(old_file().is_dir() && load().data == x && load().note.is_none());
        std::fs::remove_dir_all(&p).unwrap();
        // Pindahan biasa.
        std::fs::create_dir_all(&p).unwrap();
        std::fs::write(old_file(), serde_json::to_vec(&x).unwrap()).unwrap();
        let l = load();
        assert!(l.data == x && l.note.is_none() && file().is_file() && old_file().is_dir());
        std::fs::remove_dir_all(&p).unwrap();
    }
}
