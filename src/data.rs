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
pub struct Project { pub id: Id, pub name: String, pub note: String, pub date: Option<NaiveDate>, pub color: Rgb, pub closed: bool }

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub enum Kind { #[default] Daily, Weekly, Goal }

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Routine {
    pub id: Id, pub name: String, pub note: String, pub kind: Kind, pub color: Rgb,
    /// Mingguan: berapa kali seminggu. Target: jumlah akhirnya.
    pub goal: u32,
    /// Target: yang sudah selesai sebelum dicatat di sini.
    pub start: u32,
    pub log: BTreeMap<NaiveDate, u32>,
}
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Wait { pub id: Id, pub who: String, pub what: String, pub due: Option<NaiveDate>, pub project: Option<Id>, pub asked: u32, pub done: Option<NaiveDate> }

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Content { pub id: Id, pub title: String, pub hook: String, pub script: String, pub account: Option<Id>, pub stage: usize, pub due: Option<NaiveDate>, pub posted: Option<NaiveDate> }

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Idea { pub id: Id, pub topic: String, pub text: String, pub hook: String, pub account: Option<Id>, pub used: Vec<NaiveDate> }

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Note { pub id: Id, pub text: String, pub at: Option<NaiveDate> }

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tag { pub id: Id, pub name: String, pub color: Rgb, /** Foto pilihan sendiri; kosong = ikut foto akun yang login */ #[serde(skip_serializing_if = "String::is_empty")] pub photo: String }

/// Catatan di dalam proyek
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Memo { pub id: Id, pub project: Id, pub title: String, pub text: String, pub at: Option<NaiveDate> }

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub enum Site { #[default] Ig, Tt }

/// Satu akun IG atau TikTok milik sebuah `Tag` di `accounts`.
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
    pub waits: Vec<Wait>, pub contents: Vec<Content>, pub ideas: Vec<Idea>, pub inbox: Vec<Note>, pub socials: Vec<Social>, pub posts: Vec<Post>, pub memos: Vec<Memo>,
    /// Jam pengingat, 0-23
    pub remind: Vec<u32>,
}

pub trait HasId { fn id(&self) -> Id; }
macro_rules! has_id { ($($t:ty),*) => { $(impl HasId for $t { fn id(&self) -> Id { self.id } })* } }
has_id!(Task, Project, Routine, Wait, Content, Idea, Note, Tag, Social, Post, Memo);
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

impl Routine {
    pub fn on(&self, d: NaiveDate) -> u32 { self.log.get(&d).copied().unwrap_or(0) }
    pub fn week(&self, d: NaiveDate) -> u32 { let m = monday(d); self.log.range(m..=m + Duration::days(6)).map(|x| x.1).sum() }
    pub fn total(&self) -> u32 { self.start + self.log.values().sum::<u32>() }
    pub fn met(&self, d: NaiveDate) -> bool {
        match self.kind { Kind::Daily => self.on(d) > 0, Kind::Weekly => self.week(d) >= self.goal.max(1), Kind::Goal => self.total() >= self.goal }
    }
    /// Hari (atau minggu) beruntun. Yang sedang berjalan belum memutus rangkaian.
    pub fn streak(&self, today: NaiveDate) -> u32 {
        let step = Duration::days(if self.kind == Kind::Weekly { 7 } else { 1 });
        let mut d = if self.met(today) { today } else { today - step };
        let mut n = 0;
        while self.met(d) && n < 5000 { n += 1; d -= step; }
        n
    }
    pub fn add(&mut self, d: NaiveDate, by: i32) {
        let n = (self.on(d) as i32 + by).max(0) as u32;
        if n == 0 { self.log.remove(&d); } else { self.log.insert(d, n); }
    }
}

impl Data {
    pub fn id(&mut self) -> Id { self.next += 1; self.next }
    /// Isi pertama kali. Kalau saat dibangun ada `pribadi/awal.json`, itu yang dipakai.
    pub fn first() -> Self { serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/awal.json"))).unwrap_or_else(|_| Self::sample()) }
    fn sample() -> Self {
        let mut d = Data { remind: vec![6, 12, 20], ..Default::default() };
        for (n, c) in [("Kuliah", 3), ("Kerja", 0), ("Pribadi", 2)] { let id = d.id(); d.cats.push(Tag { id, name: n.into(), color: COLORS[c], ..Default::default() }); }
        for (n, c) in [("Instagram", 4), ("TikTok", 6)] { let id = d.id(); d.accounts.push(Tag { id, name: n.into(), color: COLORS[c], ..Default::default() }); }
        let id = d.id();
        d.routines.push(Routine { id, name: "Olahraga".into(), goal: 1, color: COLORS[2], ..Default::default() });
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
        for (n, t) in [(self.due_tasks(today).len(), "tugas"), (self.due_posts(today).len(), "posting"), (self.due_contents(today).len(), "konten"), (self.due_waits(today).len(), "perlu ditagih"), (self.routines.iter().filter(|r| r.kind == Kind::Daily && !r.met(today)).count(), "rutinitas")] {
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
fn file() -> PathBuf { dir().join("data.json") }
pub fn backup_dir() -> PathBuf { dir().join("cadangan") }

/// Cadangan yang ada, terbaru dulu.
pub fn backups() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(backup_dir()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    v.sort_by_key(|p| std::cmp::Reverse(p.file_stem().map(|n| n.to_owned())));
    v
}
pub fn read(p: &std::path::Path) -> Option<Data> { serde_json::from_slice(&std::fs::read(p).ok()?).ok() }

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
    let ok = |data, note| Loaded { data, note, can_save: true };
    match std::fs::read(file()) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => match backups().iter().find_map(|p| read(p)) {
            Some(d) => ok(d, Some("Data utama hilang, jadi dipakai cadangan terakhir.".into())),
            None => ok(Data::first(), None),
        },
        // Jangan sampai data yang cuma sedang terkunci tertimpa data kosong.
        Err(e) => Loaded { data: Data::first(), note: Some(format!("Data tidak bisa dibuka, jadi perubahan tidak akan disimpan. Tutup lalu buka lagi. ({e})")), can_save: false },
        Ok(b) => match serde_json::from_slice(&b) {
            Ok(d) => ok(d, None),
            Err(_) => {
                let aside = dir().join(format!("data-rusak-{}.json", chrono::Local::now().format("%Y%m%d-%H%M%S")));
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
pub fn backup_now() -> Result<(), String> {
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
        assert_eq!(p("beli 2 rubik 3x3"), ("beli 2 rubik 3x3".into(), None, false, Repeat::No));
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
    fn rutinitas() {
        let mut r = Routine { kind: Kind::Daily, ..Default::default() };
        for t in [22, 23, 24] { r.add(d(2026, 12, t), 1); }
        assert_eq!(r.streak(now()), 3);
        r.add(now(), 1); assert_eq!(r.streak(now()), 4);
        r.add(now(), -1); assert_eq!(r.on(now()), 0);
        let mut g = Routine { kind: Kind::Goal, goal: 100, start: 40, ..Default::default() };
        g.add(now(), 1); g.add(now(), 1); assert_eq!(g.total(), 42);
        let mut w = Routine { kind: Kind::Weekly, goal: 2, ..Default::default() };
        w.add(d(2026, 12, 21), 1); assert!(!w.met(now())); w.add(d(2026, 12, 27), 1); assert!(w.met(now())); assert!(!w.met(d(2026, 12, 28)));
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
        assert_eq!(load().data, o);
        std::fs::write(old.join("data.json"), b"{}").unwrap();
        move_old(&old);
        assert_eq!(load().data, o);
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
        std::fs::remove_dir_all(&p).unwrap();
    }
}
