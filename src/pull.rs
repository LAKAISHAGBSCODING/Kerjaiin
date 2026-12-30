//! Mengambil view dari halaman profil sendiri yang dibuka di dalam Kerjain.

use crate::{data::*, kit::*, social::site_name, ui::{App, Page}, web};
use chrono::{DateTime, Local, NaiveDate, NaiveDateTime};
use std::time::{Duration, Instant};

const NO_TITLE: &str = "Reel Instagram";
/// Satu putaran pengambilan: akun yang antre, yang sedang dibuka, dan hasilnya.
pub struct Pull { ids: Vec<Id>, k: usize, since: Instant, got: Option<Instant>, /** Terakhir digeser, video paling lama yang sudah terbaca, dan batas awal yang dicari */ moved: Instant, oldest: Option<NaiveDate>, from: NaiveDate, day: NaiveDate, new: usize, upd: usize, fail: Vec<String>, /** Keterangan halaman yang belum terbaca */ why: String, /** View sudah selesai, sekarang membaca caption di kisi profil */ caps: bool, /** Tab Shorts di YouTube Studio terbaca; sesudahnya tab Video */ first: bool, /** Video TikTok yang suka dan komentarnya sudah terbaca di putaran ini */ liked: Vec<String>, /** Akun yang suka dan komentarnya tidak terbaca */ mute: Vec<String>, /** Halaman yang sudah terbuka sebelumnya, jadi tidak ditutup */ had: Vec<Id>, was: Data }

#[derive(serde::Deserialize)]
struct Item { id: String, n: String, #[serde(default)] t: String, /** Tanggal tayang dari halamannya; hanya YouTube */ #[serde(default)] d: Option<NaiveDate>, #[serde(default)] r: Option<(String, String)> }
#[derive(serde::Deserialize)]
struct Views { site: String, user: String, items: Vec<Item> }
#[derive(serde::Deserialize)]
struct Empty { path: String, tiles: usize, about: String }
#[derive(serde::Deserialize)]
struct EmptyMsg { empty: Empty }
#[derive(serde::Deserialize)]
struct Cap { id: String, t: String }
#[derive(serde::Deserialize)]
struct Caps { user: String, last: String, items: Vec<Cap> }
#[derive(serde::Deserialize)]
struct CapsMsg { caps: Caps }
#[derive(serde::Deserialize)]
struct Row { id: String, v: Vec<String> }
#[derive(serde::Deserialize)]
struct Rows { rows: Vec<Row> }
#[derive(serde::Deserialize)]
struct Msg { views: Views }

fn plain(u: &str) -> String { u.trim().trim_start_matches('@').to_lowercase() }
/// Waktu tayang tersimpan di dalam nomor videonya, baik di TikTok maupun Instagram.
fn aired(site: Site, id: &str) -> Option<NaiveDateTime> {
    let ms = match site {
        Site::Tt => (id.parse::<u64>().ok()? >> 32) as i64 * 1000,
        Site::Ig => {
            const ABC: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
            let n = id.bytes().take(11).try_fold(0u128, |n, c| Some(n * 64 + ABC.iter().position(|x| *x == c)? as u128))?;
            (n >> 23) as i64 + 1_314_220_021_721
        }
        Site::Yt => return None,
    };
    let t = DateTime::from_timestamp_millis(ms)?.with_timezone(&Local).naive_local();
    (t.and_utc().timestamp() > 1_400_000_000).then_some(t)
}
fn when(site: Site, i: &Item) -> Option<NaiveDateTime> { if site == Site::Yt { i.d?.and_hms_opt(12, 0, 0) } else { aired(site, &i.id) } }
/// Baris pertama caption, dipakai sebagai judul.
fn line(t: &str) -> String { t.split('\n').next().unwrap_or("").trim().chars().take(80).collect() }
/// Dua caption dianggap sama kalau kata-katanya hampir sama; emoji, tanda baca, dan tagar diabaikan.
fn alike(a: &str, b: &str) -> bool {
    let words = |s: &str, tags: bool| -> Vec<String> { s.to_lowercase().split_whitespace().filter(|w| tags || !w.starts_with('#')).flat_map(|w| w.split(|c: char| !c.is_alphanumeric()).filter(|x| !x.is_empty()).map(String::from).collect::<Vec<_>>()).take(24).collect() };
    let (mut x, mut y) = (words(a, false), words(b, false));
    if x.len() < 2 || y.len() < 2 { (x, y) = (words(a, true), words(b, true)); }
    if x.is_empty() || y.is_empty() { return false; }
    if x == y { return true; }
    // Salah satunya terpotong.
    let n = x.len().min(y.len());
    if n >= 4 && x[..n - 1] == y[..n - 1] { return true; }
    let mut rest = y.clone();
    let both = x.iter().filter(|w| rest.iter().position(|r| r == *w).map(|k| rest.swap_remove(k)).is_some()).count();
    both >= 2 && both * 20 >= (x.len() + y.len()) * 7
}
const NONE: &str = "-";
fn known(s: &str) -> bool { !s.is_empty() && s != NONE }
/// Judul dan isinya belum pernah diubah sendiri.
fn auto(c: &Content) -> bool { c.hook.is_empty() && c.script.is_empty() && (c.title == NO_TITLE || c.title == line(&c.ig_cap) || c.title == line(&c.tt_cap) || c.title == line(&c.yt_cap)) }
fn apart(a: NaiveDateTime, b: NaiveDateTime) -> i64 { (a - b).num_minutes().abs() }
const NEAR: i64 = 14 * 24 * 60;

/// Suka dan komentar yang masuk akal: tidak lebih banyak dari view-nya.
fn sane(l: u64, c: u64, view: u64) -> Option<(u64, u64)> { (l <= view.max(5) && c <= view.max(5)).then_some((l, c)) }
/// Cari kolom view di baris tabel (angkanya harus cocok dengan yang sudah dicatat); sesudahnya suka lalu komentar.
fn columns_of(v: &[String], view: u64) -> Option<(u64, u64)> {
    let n: Vec<u64> = v.iter().filter_map(|x| crate::report::count(x)).collect();
    n.windows(3).find(|w| w[0].abs_diff(view) <= (view / 8).max(3)).and_then(|w| sane(w[1], w[2], w[0]))
}
/// Pasangkan video Instagram dan TikTok di satu akun: caption yang sama dulu, sisanya yang jam tayangnya paling dekat.
fn pair(d: &mut Data, account: Id) -> usize {
    let mine = |c: &Content| c.stage == LIVE && c.account == Some(account);
    let (ti, tt) = (|c: &Content| aired(Site::Ig, &c.ig_id), |c: &Content| aired(Site::Tt, &c.tt_id));
    let same = |a: &Content, b: &Content| known(&a.ig_cap) && known(&b.tt_cap) && alike(&a.ig_cap, &b.tt_cap) && matches!((ti(a), tt(b)), (Some(x), Some(y)) if apart(x, y) <= NEAR);
    // Pasangan lama yang caption-nya ternyata beda dilepas dulu.
    let off: Vec<Id> = d.contents.iter().filter(|c| mine(c) && auto(c) && known(&c.ig_cap) && known(&c.tt_cap) && !same(c, c)).filter(|c| {
        let far = matches!((ti(c), tt(c)), (Some(x), Some(y)) if apart(x, y) > 180);
        far || d.contents.iter().any(|o| o.id != c.id && mine(o) && !same(o, o) && (same(c, o) || same(o, c)))
    }).map(|c| c.id).collect();
    for id in off {
        let new = d.id();
        let Some(c) = d.contents.iter_mut().find(|c| c.id == id) else { continue };
        let (ig_id, ig_cap, ig, ig_react) = (std::mem::take(&mut c.ig_id), std::mem::take(&mut c.ig_cap), c.ig.take(), c.ig_react.take());
        c.title = line(&c.tt_cap); c.posted = tt(c).map(|t| t.date());
        let x = Content { id: new, title: line(&ig_cap), account: Some(account), stage: LIVE, posted: aired(Site::Ig, &ig_id).map(|t| t.date()), ig, ig_id, ig_cap, ig_react, ..Default::default() };
        d.contents.push(x);
    }
    let mut pick: Vec<(bool, i64, Id, Id)> = vec![];
    for a in d.contents.iter().filter(|c| mine(c) && !c.ig_id.is_empty() && c.tt_id.is_empty()) {
        for b in d.contents.iter().filter(|c| mine(c) && !c.tt_id.is_empty() && c.ig_id.is_empty()) {
            let (Some(x), Some(y)) = (ti(a), tt(b)) else { continue };
            if !auto(a) && !auto(b) { continue; }
            let (gap, cap) = (apart(x, y), same(a, b));
            // Caption keduanya diketahui dan beda: hanya dipasangkan kalau tayangnya hampir bersamaan.
            if cap || (if known(&a.ig_cap) && known(&b.tt_cap) { gap <= 180 } else { x.date() == y.date() }) { pick.push((!cap, gap, a.id, b.id)); }
        }
    }
    pick.sort();
    let mut n = 0;
    for (_, _, a, b) in pick {
        let at = |d: &Data, id| d.contents.iter().position(|c| c.id == id);
        let (Some(i), Some(j)) = (at(d, a), at(d, b)) else { continue };
        if !d.contents[i].tt_id.is_empty() || !d.contents[j].ig_id.is_empty() { continue; }
        // Yang sudah diedit sendiri yang dipertahankan.
        let (keep, drop) = if auto(&d.contents[i]) { (j, i) } else { (i, j) };
        let x = d.contents[drop].clone();
        let c = &mut d.contents[keep];
        if keep == j { (c.ig_id, c.ig_cap, c.ig, c.ig_react) = (x.ig_id, x.ig_cap, x.ig.or(c.ig), x.ig_react); } else { (c.tt_id, c.tt_cap, c.tt, c.tt_react) = (x.tt_id, x.tt_cap, x.tt.or(c.tt), x.tt_react); }
        if c.yt_id.is_empty() { (c.yt_id, c.yt_cap, c.yt, c.yt_react, c.yt_day) = (x.yt_id, x.yt_cap, x.yt.or(c.yt), x.yt_react, x.yt_day); }
        c.posted = c.posted.min(x.posted).or(x.posted);
        d.contents.remove(drop);
        n += 1;
    }
    n + pair_yt(d, account)
}
/// Video YouTube menyatu dengan konten yang judul atau caption-nya sama. Jam tayangnya tidak diketahui, jadi tidak pernah ditebak dari tanggal saja.
fn pair_yt(d: &mut Data, account: Id) -> usize {
    let mine = |c: &Content| c.stage == LIVE && c.account == Some(account);
    let mut pick: Vec<(i64, Id, Id)> = vec![];
    for b in d.contents.iter().filter(|c| mine(c) && auto(c) && !c.yt_id.is_empty() && c.ig_id.is_empty() && c.tt_id.is_empty()) {
        for a in d.contents.iter().filter(|c| mine(c) && c.yt_id.is_empty()) {
            let (Some(x), Some(y)) = (a.posted, b.yt_day) else { continue };
            let gap = (x - y).num_days().abs();
            if gap <= 14 && [&a.title, &a.ig_cap, &a.tt_cap].iter().any(|t| known(t) && *t != NO_TITLE && alike(t, &b.yt_cap)) { pick.push((gap, a.id, b.id)); }
        }
    }
    pick.sort();
    let mut n = 0;
    for (_, a, b) in pick {
        let at = |d: &Data, id| d.contents.iter().position(|c| c.id == id);
        let (Some(i), Some(j)) = (at(d, a), at(d, b)) else { continue };
        if !d.contents[i].yt_id.is_empty() { continue; }
        let x = d.contents[j].clone();
        let c = &mut d.contents[i];
        (c.yt_id, c.yt_cap, c.yt, c.yt_react, c.yt_day) = (x.yt_id, x.yt_cap, x.yt.or(c.yt), x.yt_react, x.yt_day);
        c.posted = c.posted.min(x.posted).or(x.posted);
        d.contents.remove(j);
        n += 1;
    }
    n
}
/// Masukkan angka dari satu akun ke laporan: (konten baru, konten yang view-nya berubah).
fn merge(d: &mut Data, s: &Social, items: Vec<Item>, now: NaiveDateTime) -> (usize, usize) {
    let mut v: Vec<(NaiveDateTime, Item, u64)> = items.into_iter().filter_map(|i| { let t = when(s.site, &i)?; let n = crate::report::count(&i.n)?; (t.date() <= now.date() + chrono::Duration::days(1) && !d.gone.contains(&i.id)).then_some((t, i, n)) }).collect();
    v.sort_by_key(|x| x.0);
    let (had, mut upd) = (d.contents.len(), 0);
    for (t, i, n) in v {
        let day = t.date();
        let title = line(&i.t);
        let at = d.contents.iter().position(|c| c.id_of(s.site) == i.id).or_else(|| {
            // Yang sudah dicatat sendiri: judulnya mirip caption-nya, atau tanggalnya cocok.
            d.contents.iter().enumerate().filter(|(_, c)| c.stage == LIVE && c.account == Some(s.account) && c.ids().next().is_none())
                .filter_map(|(k, c)| { let g = (c.posted? - day).num_days().abs(); let cap = g <= 14 && alike(&c.title, &i.t); (cap || g <= 1).then_some((!cap, g, c.id, k)) }).min().map(|x| x.3)
        });
        let k = at.unwrap_or_else(|| { let id = d.id(); d.contents.push(Content { id, title: if title.is_empty() { NO_TITLE.into() } else { title.clone() }, account: Some(s.account), stage: LIVE, posted: Some(day), ..Default::default() }); d.contents.len() - 1 });
        let c = &mut d.contents[k];
        if c.title == NO_TITLE && !title.is_empty() { c.title = title; }
        if s.site == Site::Yt { c.yt_day = Some(day); }
        let (key, cap, val, re) = match s.site { Site::Ig => (&mut c.ig_id, &mut c.ig_cap, &mut c.ig, &mut c.ig_react), Site::Tt => (&mut c.tt_id, &mut c.tt_cap, &mut c.tt, &mut c.tt_react), Site::Yt => (&mut c.yt_id, &mut c.yt_cap, &mut c.yt, &mut c.yt_react) };
        if let Some(x) = i.r.and_then(|(l, k)| sane(crate::report::count(&l)?, crate::report::count(&k)?, n)) { *re = Some(x); }
        *key = i.id;
        if !i.t.is_empty() { *cap = i.t.chars().take(200).collect(); }
        // Situsnya membulatkan (12,3 rb); angka yang lebih teliti dan masih cocok tidak ditimpa.
        let keep = val.is_some_and(|o| o >= n && crate::report::brief(o) == crate::report::brief(n));
        if !keep && *val != Some(n) { *val = Some(n); if at.is_some() { upd += 1; } }
    }
    upd += pair(d, s.account);
    (d.contents.len().saturating_sub(had), upd)
}

impl App {
    /// true = pesannya memang berisi view.
    pub fn got_views(&mut self, id: Id, msg: &str) -> bool {
        if let Ok(EmptyMsg { empty: e }) = serde_json::from_str(msg) {
            if let Some(p) = self.pull.as_mut().filter(|p| p.ids[p.k] == id) { p.why = format!("halaman {}, {} video{}", e.path, e.tiles, if e.about.is_empty() { String::new() } else { format!(", {}", e.about) }); }
            return true;
        }
        if let Ok(CapsMsg { caps }) = serde_json::from_str(msg) { self.got_caps(id, caps); return true; }
        if let Ok(Rows { rows }) = serde_json::from_str(msg) { self.got_rows(id, rows); return true; }
        let Ok(m) = serde_json::from_str::<Msg>(msg) else { return false };
        let Some(s) = get(&self.d.socials, Some(id)).cloned() else { return true };
        let site = match s.site { Site::Ig => "ig", Site::Tt => "tt", Site::Yt => "yt" };
        // Profil orang lain yang sedang dilihat tidak ikut dicatat.
        // YouTube Studio hanya berisi video dari channel yang sedang login.
        if m.views.site != site || s.site != Site::Yt && (plain(&s.user).is_empty() || plain(&m.views.user) != plain(&s.user)) { return true; }
        let now = self.now();
        // Yang disematkan selalu di atas, jadi patokannya video terakhir di daftar.
        let oldest = m.views.items.last().and_then(|i| when(s.site, i)).map(|t| t.date());
        let liked: Vec<String> = m.views.items.iter().filter(|i| i.r.is_some()).map(|i| i.id.clone()).collect();
        let (new, upd) = merge(&mut self.d, &s, m.views.items, now);
        self.d.views_at = Some(now);
        if let Some(p) = self.pull.as_mut().filter(|p| p.ids[p.k] == id) { p.new += new; p.upd += upd; p.got = Some(Instant::now()); p.oldest = oldest; p.why.clear(); p.liked.extend(liked); }
        true
    }
    fn got_caps(&mut self, id: Id, m: Caps) {
        let Some(s) = get(&self.d.socials, Some(id)).cloned() else { return };
        if s.site != Site::Ig || plain(&s.user).is_empty() || plain(&m.user) != plain(&s.user) { return; }
        for i in m.items { if let Some(c) = self.d.contents.iter_mut().find(|c| c.ig_id == i.id) {
            c.ig_cap = i.t.chars().take(200).collect();
            if c.title == NO_TITLE { c.title = line(&c.ig_cap); }
        } }
        pair(&mut self.d, s.account);
        let oldest = aired(Site::Ig, &m.last).map(|t| t.date());
        if let Some(p) = self.pull.as_mut().filter(|p| p.caps && p.ids[p.k] == id) { (p.got, p.oldest) = (Some(Instant::now()), oldest); }
    }
    fn got_rows(&mut self, id: Id, rows: Vec<Row>) {
        let Some(s) = get(&self.d.socials, Some(id)).filter(|s| s.site == Site::Tt).cloned() else { return };
        let oldest = rows.last().and_then(|r| aired(Site::Tt, &r.id)).map(|t| t.date());
        let mut ok = vec![];
        for r in rows { if let Some(c) = self.d.contents.iter_mut().find(|c| c.tt_id == r.id && c.account == Some(s.account)) {
            if let Some(x) = c.tt.and_then(|v| columns_of(&r.v, v)) { c.tt_react = Some(x); ok.push(r.id); }
        } }
        if let Some(p) = self.pull.as_mut().filter(|p| p.caps && p.ids[p.k] == id) { (p.got, p.oldest) = (Some(Instant::now()), oldest); p.liked.extend(ok); p.why.clear(); }
    }
    /// Yang masih perlu dilengkapi di rentang ini: caption Reels, atau suka dan komentar TikTok.
    fn lack(&self) -> Vec<Id> {
        let Some(p) = &self.pull else { return vec![] };
        let Some(s) = get(&self.d.socials, Some(p.ids[p.k])).filter(|s| s.site != Site::Yt) else { return vec![] };
        self.d.contents.iter().filter(|c| c.account == Some(s.account) && c.posted.is_some_and(|x| x >= p.from))
            .filter(|c| if s.site == Site::Ig { !c.ig_id.is_empty() && c.ig_cap.is_empty() } else { !c.tt_id.is_empty() && !p.liked.contains(&c.tt_id) }).map(|c| c.id).collect()
    }
    pub fn pull_start(&mut self) {
        let ids: Vec<Id> = self.d.socials.iter().filter(|s| s.opened && self.acc.is_none_or(|a| a == s.account)).map(|s| s.id).collect();
        if ids.is_empty() { self.warn = Some("Belum ada akun yang login. Buka halaman Akun, lalu masuk dulu ke Instagram, TikTok, atau YouTube.".into()); return; }
        let had = ids.iter().copied().filter(|i| web::has(*i)).collect();
        self.pull = Some(Pull { ids, k: 0, since: Instant::now(), got: None, moved: Instant::now(), oldest: None, from: self.rspan.range(self.rday).0, day: self.rday, new: 0, upd: 0, fail: vec![], why: String::new(), caps: false, first: false, liked: vec![], mute: vec![], had, was: self.d.clone() });
        self.pull_open();
    }
    fn pull_open(&mut self) {
        let Some(p) = &mut self.pull else { return };
        (p.since, p.got, p.moved, p.oldest) = (Instant::now(), None, Instant::now(), None);
        (p.caps, p.first, _) = (false, false, p.why.clear());
        let Some(s) = get(&self.d.socials, Some(p.ids[p.k])).cloned() else { return };
        let u: String = plain(&s.user).chars().filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '_').collect();
        let url = match (s.site, u.is_empty()) { (Site::Yt, _) => crate::social::studio("videos/short"), (Site::Ig, false) => format!("https://www.instagram.com/{u}/reels/"), (Site::Tt, false) => format!("https://www.tiktok.com/@{u}"), (Site::Ig, _) => "https://www.instagram.com/".into(), _ => "https://www.tiktok.com/".into() };
        web::open(s.id, &s.profile, &url, true);
        if self.page != Page::Web { self.go(Page::Web); }
        self.web = Some(s.id);
    }
    /// Pindah ke akun berikutnya setelah angkanya terbaca, atau kalau terlalu lama kosong.
    pub fn pull_tick(&mut self, ctx: &egui::Context) {
        let Some(p) = &mut self.pull else { return };
        if self.page != Page::Web || self.web != Some(p.ids[p.k]) { return self.pull_end(ctx, false); }
        ctx.request_repaint_after(Duration::from_millis(500));
        let secs = Duration::from_secs;
        let yt = get(&self.d.socials, self.web).is_some_and(|s| s.site == Site::Yt);
        if yt {
            // Dua tab: Shorts lalu Video. Yang kosong cukup ditunggu sebentar sesudah halamannya tampil.
            let past = p.oldest.is_some_and(|d| d < p.from);
            let over = match p.got { Some(t) => t.elapsed() > secs(if past { 2 } else { 9 }), None => p.since.elapsed() > secs(if !p.why.is_empty() { 20 } else if p.caps { 40 } else { 75 }) } || p.since.elapsed() > secs(240);
            if !over { if p.got.is_some_and(|t| t.elapsed() > secs(1)) && !past && p.moved.elapsed() > secs(3) { p.moved = Instant::now(); web::exec(p.ids[p.k], include_str!("gulir.js")); } return; }
            if !p.caps { p.first = p.got.is_some(); return self.pull_caps(); }
            let read = p.first || p.got.is_some();
            return self.pull_next(ctx, read);
        }
        if p.caps {
            let past = p.oldest.is_some_and(|d| d < p.from);
            let over = past || match p.got { None => p.since.elapsed() > secs(45), Some(t) => t.elapsed() > secs(12) } || p.since.elapsed() > secs(180);
            if p.moved.elapsed() > secs(3) && !over { p.moved = Instant::now(); web::exec(p.ids[p.k], include_str!("gulir.js")); }
            let seen = p.got.is_some();
            let left = self.lack();
            if over || left.is_empty() {
                // Yang memang tidak ada di kisi profil tidak dicari lagi lain kali.
                if past && seen { for c in self.d.contents.iter_mut().filter(|c| left.contains(&c.id) && !c.ig_id.is_empty() && c.ig_cap.is_empty()) { c.ig_cap = NONE.into(); } }
                self.pull_next(ctx, true);
            }
            return;
        }
        let done = match p.got {
            // Halamannya kadang lama terbuka; sesudah itu berhenti kalau tidak ada video tambahan lagi.
            None => p.since.elapsed() > secs(75),
            Some(t) => t.elapsed() > secs(if p.oldest.is_some_and(|d| d < p.from) { 2 } else { 15 }) || p.since.elapsed() > secs(300),
        };
        if done {
            let read = p.got.is_some();
            if read && !self.lack().is_empty() { return self.pull_caps(); }
            return self.pull_next(ctx, read);
        }
        let Some(p) = &mut self.pull else { return };
        // Belum ada yang terbaca: halamannya mungkin butuh digeser atau pindah ke tab Reels dulu.
        let stuck = p.got.is_none() && p.since.elapsed() > secs(10) && p.moved.elapsed() > secs(8);
        if stuck || p.got.is_some_and(|t| t.elapsed() > secs(1)) && p.oldest.is_none_or(|d| d >= p.from) && p.moved.elapsed() > secs(3) { p.moved = Instant::now(); if stuck { web::exec(p.ids[p.k], include_str!("tabreels.js")); } web::exec(p.ids[p.k], include_str!("gulir.js")); }
    }
    fn pull_caps(&mut self) {
        let Some(p) = &mut self.pull else { return };
        (p.caps, p.since, p.got, p.moved, p.oldest) = (true, Instant::now(), None, Instant::now(), None);
        let Some(s) = get(&self.d.socials, Some(p.ids[p.k])) else { return };
        let url = match s.site { Site::Ig => format!("https://www.instagram.com/{}/", plain(&s.user)), Site::Tt => "https://www.tiktok.com/tiktokstudio/content".into(), Site::Yt => { p.why.clear(); crate::social::studio("videos/upload") } };
        web::open(s.id, &s.profile, &url, true);
    }
    fn pull_next(&mut self, ctx: &egui::Context, read: bool) {
        let Some(p) = &mut self.pull else { return };
        if let Some(s) = get(&self.d.socials, Some(p.ids[p.k])).filter(|_| read) {
            let mut mine = self.d.contents.iter().filter(|c| c.account == Some(s.account) && c.posted.is_some_and(|x| x >= p.from) && !c.id_of(s.site).is_empty()).peekable();
            if mine.peek().is_some() && mine.all(|c| c.react_of(s.site).is_none()) { p.mute.push(format!("{} @{}{}", site_name(s.site), acc_name(&plain(&s.user)), if p.why.is_empty() { String::new() } else { format!(" ({})", p.why) })); }
        }
        if !read {
            if let Some(s) = get(&self.d.socials, Some(p.ids[p.k])) { let why = if p.why.is_empty() { "halamannya belum terbuka".into() } else { p.why.clone() }; p.fail.push(format!("{} {} ({why})", site_name(s.site), if s.user.is_empty() { get(&self.d.accounts, Some(s.account)).map_or(String::new(), |a| acc_name(&a.name)) } else { format!("@{}", acc_name(s.user.trim_start_matches('@'))) })); }
        }
        p.k += 1;
        if p.k < p.ids.len() { return self.pull_open(); }
        p.k -= 1;
        self.pull_end(ctx, true);
    }
    fn pull_end(&mut self, ctx: &egui::Context, back: bool) {
        let Some(p) = self.pull.take() else { return };
        // Halaman yang dibuka cuma untuk ini ditutup lagi, supaya tidak memberatkan laptop.
        for i in p.ids.iter().filter(|i| !p.had.contains(i) && (back || self.web != Some(**i))) { web::close(*i); }
        if back { self.go(Page::Board); self.report = true; self.rday = p.day; }
        if !p.fail.is_empty() { self.warn = Some(format!("Belum terbaca: {}. Coba lagi setelah halamannya tampil penuh.", p.fail.join(", "))); }
        if !p.mute.is_empty() {
            let t = format!("View-nya masuk, tapi like dan komentar belum terbaca: {}.", p.mute.join(", "));
            self.warn = Some(match self.warn.take().filter(|_| !p.fail.is_empty()) { Some(w) => format!("{w} {t}"), None => t });
        }
        if p.new + p.upd > 0 { self.say(ctx, match (p.new, p.upd) { (n, 0) => format!("{n} konten baru masuk"), (0, u) => format!("{u} view diperbarui"), (n, u) => format!("{n} konten baru, {u} view diperbarui") }, Some(p.was)); }
        else if p.fail.len() < p.ids.len() && back { self.say(ctx, "View-nya sudah yang terbaru", None); }
    }
    /// Keterangan di atas halaman web selama pengambilan berjalan.
    pub fn pull_bar(&mut self, ui: &mut Ui) {
        let Some(p) = &self.pull else { return };
        let t = format!("{}, akun {} dari {}", match p.oldest { _ if p.caps => match get(&self.d.socials, Some(p.ids[p.k])).map(|s| s.site) { Some(Site::Tt) => "Membaca like dan komentar", Some(Site::Yt) => "Membaca tab Video", _ => "Mencocokkan caption" }.into(), Some(d) => format!("Sudah sampai {}", mid(d, self.today)), _ => "Menunggu halamannya terbuka".into() }, p.k + 1, p.ids.len());
        let (mut skip, mut stop) = (false, false);
        egui::Frame::new().fill(pick()).corner_radius(12).inner_margin(Margin::symmetric(14, 5)).show(ui, |ui| ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                stop = ui.add(quiet("Berhenti", danger())).clicked();
                ui.add_space(6.0);
                skip = ui.add(Button::new("Lewati").fill(surface())).clicked();
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| { ui.add(egui::Spinner::new().size(16.0).color(accent())); ui.label(bold(t)); });
            });
        }));
        if stop { self.pull_end(ui.ctx(), true); } else if skip { let read = self.pull.as_ref().is_some_and(|p| p.caps || p.got.is_some()); self.pull_next(ui.ctx(), read); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tt(t: NaiveDateTime, k: u64) -> String { (((t.and_local_timezone(Local).unwrap().timestamp() as u64) << 32) + k).to_string() }
    fn ig(t: NaiveDateTime, k: u128) -> String {
        const ABC: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let mut n = (((t.and_local_timezone(Local).unwrap().timestamp_millis() - 1_314_220_021_721) as u128) << 23) + k;
        let mut s = vec![]; for _ in 0..11 { s.push(ABC[(n % 64) as usize]); n /= 64; } s.reverse(); String::from_utf8(s).unwrap()
    }
    #[test]
    fn view_masuk_laporan() {
        let day = |d, h| chrono::NaiveDate::from_ymd_opt(2026, 12, d).unwrap().and_hms_opt(h, 0, 0).unwrap();
        let now = day(28, 20);
        let it = |id: String, n: &str, t: &str| Item { id, n: n.into(), t: t.into(), d: None, r: None };
        assert_eq!(aired(Site::Tt, &tt(day(20, 9), 7)), Some(day(20, 9)));
        assert_eq!(aired(Site::Ig, &ig(day(20, 9), 7)), Some(day(20, 9)));
        let mut d = Data::default();
        let a = Social { id: 1, account: 5, site: Site::Ig, ..Default::default() };
        let b = Social { id: 2, account: 5, site: Site::Tt, ..Default::default() };
        // Yang sudah dicatat sendiri disambungkan, bukan digandakan.
        d.next = 100;
        d.contents.push(Content { id: 50, title: "Catatanku".into(), account: Some(5), stage: LIVE, posted: Some(day(25, 0).date()), ig: Some(12345), ..Default::default() });
        let (x, y) = (ig(day(25, 8), 1), ig(day(20, 8), 2));
        assert_eq!(merge(&mut d, &a, vec![it(x.clone(), "12,3 rb", ""), it(y.clone(), "900", "")], now), (1, 0));
        assert_eq!((d.contents.len(), d.contents[0].ig, d.contents[1].title.as_str()), (2, Some(12345), NO_TITLE));
        // Video yang sama di TikTok menyatu dan memberi judulnya.
        assert_eq!(merge(&mut d, &b, vec![it(tt(day(20, 11), 3), "1.2M", "Judul dari TikTok\nbaris dua"), it(tt(day(10, 11), 4), "50", "Lama")], now), (1, 1));
        let k = d.contents.iter().position(|c| c.ig_id == y).unwrap();
        assert_eq!((d.contents.len(), d.contents[k].title.as_str(), d.contents[k].views()), (3, "Judul dari TikTok", 1_200_900));
        // Diambil lagi: hanya angkanya yang berubah. Yang pernah dihapus tidak kembali.
        d.gone.push(y.clone()); d.contents.remove(k);
        assert_eq!(merge(&mut d, &a, vec![it(x, "13K", ""), it(y, "950", ""), it("??".into(), "5", "")], now), (0, 1));
        assert_eq!((d.contents.len(), d.contents[0].ig), (2, Some(13000)));
    }
    #[test]
    fn caption_dulu_baru_jam() {
        assert!(alike("Cara daftar kelas online?? gampang banget 🔥 #kelas", "cara daftar kelas online, gampang banget"));
        assert!(alike("Hasil Akhir Turnamen Online 🔥 #lomba", "Hasil akhir Turnamen Online\n\nSelamat buat semua"));
        assert!(!alike("Hasil Daily Race November", "Tips belajar 3x3 buat pemula"));
        assert!(!alike("🔥", "🔥") && !alike("", ""));
        let at = |d, h| chrono::NaiveDate::from_ymd_opt(2026, 12, d).unwrap().and_hms_opt(h, 0, 0).unwrap();
        let now = at(28, 20);
        let it = |id: String, n: &str, t: &str| Item { id, n: n.into(), t: t.into(), d: None, r: None };
        let a = Social { id: 1, account: 5, site: Site::Ig, ..Default::default() };
        let b = Social { id: 2, account: 5, site: Site::Tt, ..Default::default() };
        let mut d = Data { next: 100, ..Default::default() };
        // Dua video sehari dengan urutan upload terbalik, dan satu yang tayang beda hari.
        let (i1, i2, i3, i4) = (ig(at(26, 8), 1), ig(at(26, 17), 2), ig(at(20, 9), 3), ig(at(10, 9), 4));
        merge(&mut d, &a, vec![it(i1.clone(), "10", ""), it(i2.clone(), "20", ""), it(i3.clone(), "30", ""), it(i4.clone(), "40", "")], now);
        merge(&mut d, &b, vec![it(tt(at(26, 9), 1), "200", "Promo akhir tahun buat kamu"), it(tt(at(26, 18), 2), "100", "Hasil akhir lomba minggu ini"), it(tt(at(23, 9), 3), "300", "Tips pilih cube pertama"), it(tt(at(10, 10), 4), "400", "Judul lain di sini")], now);
        // Tanpa caption IG, yang sehari dipasangkan menurut jam.
        assert_eq!((d.contents.len(), d.contents.iter().find(|c| c.ig_id == i1).unwrap().tt), (5, Some(200)));
        for (id, t) in [(&i1, "Hasil akhir lomba minggu ini! 🔥"), (&i2, "Promo akhir tahun buat kamu #promo"), (&i3, "Tips pilih cube pertama"), (&i4, "Sama sekali berbeda kalimatnya")] { d.contents.iter_mut().find(|c| c.ig_id == *id).unwrap().ig_cap = t.into(); }
        pair(&mut d, 5);
        let of = |id: &str| { let c = d.contents.iter().find(|c| c.ig_id == id).unwrap(); (c.ig, c.tt, c.title.clone()) };
        assert_eq!(of(&i1), (Some(10), Some(100), "Hasil akhir lomba minggu ini".into()));
        assert_eq!(of(&i2), (Some(20), Some(200), "Promo akhir tahun buat kamu".into()));
        assert_eq!(of(&i3), (Some(30), Some(300), "Tips pilih cube pertama".into()));
        // Caption beda tapi tayang berdekatan: tetap satu konten.
        assert_eq!(of(&i4).1, Some(400));
        // Diulang tidak mengubah apa-apa.
        let was = serde_json::to_string(&d.contents).unwrap();
        assert_eq!((d.contents.len(), pair(&mut d, 5)), (4, 0));
        assert_eq!(serde_json::to_string(&d.contents).unwrap(), was);
    }
    #[test]
    fn youtube_dari_studio() {
        let at = |d, h| chrono::NaiveDate::from_ymd_opt(2026, 12, d).unwrap().and_hms_opt(h, 0, 0).unwrap();
        let now = at(28, 20);
        let y = |id: &str, n: &str, t: &str, d: u32| Item { id: id.into(), n: n.into(), t: t.into(), d: chrono::NaiveDate::from_ymd_opt(2026, 12, d), r: Some(("120".into(), "8".into())) };
        let of = |site| Social { id: 1, account: 5, site, ..Default::default() };
        let mut d = Data { next: 100, ..Default::default() };
        let (i1, i2) = (ig(at(20, 8), 1), ig(at(22, 8), 2));
        merge(&mut d, &of(Site::Ig), vec![Item { id: i1.clone(), n: "10".into(), t: "Tips pilih cube pertama buat pemula #rubik".into(), d: None, r: None }, Item { id: i2, n: "20".into(), t: "".into(), d: None, r: None }], now);
        // Judul sama menyatu walau beda hari; tanggal sama saja tidak cukup.
        assert_eq!(merge(&mut d, &of(Site::Yt), vec![y("abcdefghij1", "1.204", "Tips pilih cube pertama buat pemula #shorts", 23), y("abcdefghij2", "300", "Video lain sama sekali", 22)], now).0, 1);
        assert_eq!(d.contents.len(), 3);
        let c = d.contents.iter().find(|c| c.ig_id == i1).unwrap();
        assert_eq!((c.views(), c.yt_id.as_str(), c.yt_react, c.posted), (1214, "abcdefghij1", Some((120, 8)), Some(at(20, 0).date())));
        // TikTok yang datang belakangan menyatu tanpa menghilangkan YouTube-nya.
        merge(&mut d, &of(Site::Tt), vec![Item { id: tt(at(20, 9), 1), n: "50".into(), t: "Tips pilih cube pertama buat pemula".into(), d: None, r: None }], now);
        let c = d.contents.iter().find(|c| c.ig_id == i1).unwrap();
        assert_eq!((d.contents.len(), c.views(), c.ids().count()), (3, 1264, 3));
        // Diambil lagi: angkanya saja yang berubah; yang dihapus tidak kembali; tanpa tanggal dilewati.
        d.gone.push("abcdefghij2".into()); d.contents.retain(|c| c.yt_id != "abcdefghij2");
        assert_eq!(merge(&mut d, &of(Site::Yt), vec![y("abcdefghij1", "1.300", "Tips pilih cube pertama buat pemula #shorts", 23), y("abcdefghij2", "1", "x", 22), Item { d: None, ..y("abcdefghij3", "5", "z", 1) }], now), (0, 1));
        assert_eq!(d.contents.len(), 2);
    }
    #[test]
    fn suka_dan_komentar() {
        let v = |x: &[&str]| x.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(columns_of(&v(&["1.204", "98", "7"]), 1204), Some((98, 7)));
        // Angka lain di depan (durasi, nomor urut) dilewati; view yang sudah naik sedikit tetap cocok.
        assert_eq!(columns_of(&v(&["3", "12.4K", "1,020", "0", "5"]), 12_300), Some((1020, 0)));
        assert_eq!(columns_of(&v(&["500", "98", "7"]), 1204), None);
        assert_eq!(columns_of(&v(&["100", "900", "7"]), 100), None);
        let c = Content { ig: Some(1000), ig_react: Some((40, 10)), tt: Some(5000), ..Default::default() };
        assert_eq!(c.react(), Some((40, 10, 1000)));
    }
}
