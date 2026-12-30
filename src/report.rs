//! Laporan konten: yang sudah tayang, view-nya, dan rekap per akun.

use crate::{data::*, edit::Edit, focus::{columns, stepper, Span}, kit::*, pages::Act, ui::App};
use chrono::{Datelike, Months, NaiveDate};

/// Baca angka view: "1234", "1.234", "12,5rb", "1.2k", "1,3 jt".
pub fn count(s: &str) -> Option<u64> {
    let s: String = s.trim().to_lowercase().split_whitespace().collect();
    let (n, k) = [("ribu", 1e3), ("rb", 1e3), ("k", 1e3), ("juta", 1e6), ("jt", 1e6), ("m", 1e6)].iter().find_map(|(u, k)| s.strip_suffix(u).map(|n| (n, *k))).unwrap_or((&s, 1.0));
    if n.is_empty() || !n.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',') { return None; }
    if k == 1.0 {
        // Tanpa satuan, titik dan koma hanya pemisah ribuan.
        let p: Vec<&str> = n.split(['.', ',']).collect();
        if p.len() > 1 && (p[0].is_empty() || p[0].len() > 3 || p[1..].iter().any(|x| x.len() != 3)) { return None; }
        return p.concat().parse().ok().filter(|v| *v < 1_000_000_000_000);
    }
    n.replace(',', ".").parse::<f64>().ok().map(|v| (v * k).round() as u64).filter(|v| *v < 1_000_000_000_000)
}
/// 12345 jadi "12.345"
pub fn dotted(n: u64) -> String { let s = n.to_string(); s.chars().enumerate().flat_map(|(i, c)| ((i > 0 && (s.len() - i) % 3 == 0).then_some('.')).into_iter().chain([c])).collect() }
/// 12345 jadi "12,3 rb"
pub fn brief(n: u64) -> String {
    let f = |v: f64, u: &str| { let s = format!("{v:.1}"); format!("{} {u}", s.strip_suffix(".0").unwrap_or(&s).replace('.', ",")) };
    match n { 0..=9999 => dotted(n), 10_000..=999_949 => f(n as f64 / 1e3, "rb"), _ => f(n as f64 / 1e6, "jt") }
}
/// Suka dan komentar dibanding view: "4,8%"
fn rate((l, c, v): (u64, u64, u64)) -> Option<String> { (v > 0).then(|| format!("{:.1}%", (l + c) as f64 * 100.0 / v as f64).replace('.', ",")) }
fn reacts(v: &[&Content]) -> (usize, Option<(u64, u64, u64)>) {
    let x: Vec<_> = v.iter().filter_map(|c| c.react()).collect();
    (x.len(), x.into_iter().reduce(|a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2)))
}
/// Kotak isian view; mengembalikan nilai baru saat selesai diketik.
pub fn view_box(ui: &mut Ui, key: impl std::hash::Hash, v: Option<u64>, w: f32) -> Option<Option<u64>> {
    let id = egui::Id::new(("isian-view", key));
    let mut s = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| v.map_or(String::new(), dotted));
    let r = ui.add(egui::TextEdit::singleline(&mut s).id(id.with("isi")).hint_text(RichText::new("view").color(faint())).desired_width(w - 20.0).margin(Margin::symmetric(10, 7)).horizontal_align(Align::RIGHT));
    if r.has_focus() { ui.data_mut(|d| d.insert_temp(id, s)); return None; }
    if r.lost_focus() {
        ui.data_mut(|d| d.remove::<String>(id));
        let new = if s.trim().is_empty() { None } else { Some(count(&s)?) };
        return (new != v).then_some(new);
    }
    None
}

impl App {
    /// Konten yang tayang di rentang ini, terbaru dulu.
    fn aired(&self, a: NaiveDate, b: NaiveDate) -> Vec<&Content> {
        let mut v: Vec<&Content> = self.d.contents.iter().filter(|c| c.stage == LIVE && (self.acc.is_none() || c.account == self.acc) && c.posted.is_some_and(|d| d >= a && d < b)).collect();
        v.sort_by_key(|c| std::cmp::Reverse((c.posted, c.id)));
        v
    }
    fn report_text(&self, name: &str, v: &[&Content]) -> String {
        let sum = |v: &[&Content]| v.iter().map(|c| c.views()).sum::<u64>();
        let mut s = format!("Laporan konten {name}\n\nKonten tayang: {}\nTotal view: {}\n", v.len(), dotted(sum(v)));
        if let (_, Some(r)) = reacts(v) { s += &format!("Like: {}\nKomentar: {}\n", dotted(r.0), dotted(r.1)); if let Some(x) = rate(r) { s += &format!("Interaksi: {x} dari view\n"); } }
        for a in self.d.accounts.iter().map(|a| (Some(a.id), a.name.as_str())).chain([(None, "Tanpa akun")]) {
            let x: Vec<&Content> = v.iter().copied().filter(|c| c.account == a.0).collect();
            if x.is_empty() { continue; }
            s += &format!("\n{}: {} konten, {} view\n", a.1, x.len(), dotted(sum(&x)));
            for c in x { s += &format!("- {} ({}): {}\n", c.title, near(c.posted.unwrap(), self.today), if c.seen() { format!("{} view{}", dotted(c.views()), c.react().map_or(String::new(), |r| format!(", {} like, {} komentar", dotted(r.0), dotted(r.1)))) } else { "view belum diisi".into() }); }
        }
        s
    }
    pub fn report_page(&mut self, ui: &mut Ui, acts: &mut Vec<Act>) {
        let today = self.today;
        let (a, b) = self.rspan.range(self.rday);
        let tags = shown_acc(&self.d.accounts);
        if let Some(a) = chips(ui, &mut self.acc, &tags) { acts.push(crate::pages::tag_act(a, Edit::Account)); }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if segmented(ui, &mut self.rspan, &[(Span::Week, "Minggu"), (Span::Month, "Bulan"), (Span::Year, "Tahun")], 240.0) { self.rday = today; }
            ui.add_space(6.0);
            stepper(ui, self.rspan, &mut self.rday, today);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if ui.add(Button::new(RichText::new(format!("{}  Ambil view", ic::ARROW_CLOCKWISE)).color(accent())).fill(pick())).clicked() { self.pull_start(); }
                if ui.add(Button::new(format!("{}  Salin laporan", ic::COPY)).fill(surface())).clicked() {
                    let t = self.report_text(&self.rspan.name(self.rday, today), &self.aired(a, b));
                    ui.ctx().copy_text(t);
                    self.say(ui.ctx(), "Laporan disalin, tinggal ditempel", None);
                }
            });
        });
        ui.add_space(8.0);
        let mut set: Option<(Id, Site, Option<u64>)> = None;
        crate::pages::scroll("laporan").show(ui, |ui| {
            let v = self.aired(a, b);
            let total: u64 = v.iter().map(|c| c.views()).sum();
            let seen = v.iter().filter(|c| c.seen()).count();
            let best = v.iter().filter(|c| c.seen()).max_by_key(|c| c.views());
            let doing = self.d.contents.iter().filter(|c| c.stage < LIVE && (self.acc.is_none() || c.account == self.acc)).count();
            // Empat angka utama.
            let w = ((ui.available_width() - 30.0) / 4.0).floor();
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                for (c, g, n, t) in [
                    (rgb(COLORS[3]), fi::VIDEO_CAMERA, v.len().to_string(), format!("tayang, {doing} masih digarap")),
                    (accent(), fi::EYE, brief(total), "total view".into()),
                    (rgb(COLORS[2]), fi::CHART_BAR, if seen > 0 { brief(total / seen as u64) } else { "-".into() }, if seen < v.len() { format!("rata-rata dari {seen} konten") } else { "rata-rata per konten".into() }),
                    (STAR, fi::STAR, best.map_or("-".into(), |c| brief(c.views())), best.map_or("paling ramai".into(), |c| acc_name(&c.title))),
                ] {
                    let (r, _) = ui.allocate_exact_size(vec2(w, 84.0), Sense::hover());
                    let p = ui.painter();
                    p.rect_filled(r, 16.0, tint(c, 0.09));
                    let i = Rect::from_min_size(r.min + vec2(13.0, 13.0), vec2(30.0, 30.0));
                    p.rect_filled(i, 9.0, c);
                    p.text(i.center(), Align2::CENTER_CENTER, g, full(17.0), Color32::WHITE);
                    p.text(pos2(i.right() + 11.0, i.center().y), Align2::LEFT_CENTER, n, bold_f(22.0), ink());
                    line_text(p, pos2(r.left() + 14.0, r.bottom() - 19.0), &t, reg(12.5), muted(), w - 26.0, false);
                }
            });
            // Suka, komentar, dan interaksi, kalau sudah terbaca.
            if let (k, Some(r)) = reacts(&v) {
                ui.add_space(10.0);
                let (q, _) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), Sense::hover());
                let p = ui.painter();
                p.rect_filled(q, 16.0, surface());
                let mut x = q.left() + 16.0;
                for (g, c, n, t) in [(fi::HEART, rgb(COLORS[4]), brief(r.0), "like"), (fi::CHAT_CIRCLE, accent(), brief(r.1), "komentar"), (fi::LIGHTNING, STAR, rate(r).unwrap_or("-".into()), "interaksi dari view")] {
                    p.text(pos2(x, q.center().y), Align2::LEFT_CENTER, g, full(18.0), c);
                    let a = p.text(pos2(x + 27.0, q.center().y), Align2::LEFT_CENTER, n, bold_f(16.0), ink());
                    let b = p.text(pos2(a.right() + 7.0, q.center().y + 1.0), Align2::LEFT_CENTER, t, reg(13.0), muted());
                    x = b.right() + 34.0;
                }
                if k < v.len() { p.text(pos2(q.right() - 16.0, q.center().y), Align2::RIGHT_CENTER, format!("dari {k} konten"), reg(12.5), muted()); }
            }
            ui.add_space(12.0);
            // Per akun, dan enam bulan terakhir.
            card().show(ui, |ui| ui.horizontal_top(|ui| {
                let left = (ui.available_width() * 0.5).floor();
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.allocate_ui_with_layout(vec2(left, 10.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(left);
                    ui.spacing_mut().item_spacing.y = 5.0;
                    ui.label(bold("Per akun"));
                    let mut by: Vec<(String, Color32, usize, u64)> = self.d.accounts.iter().map(|a| (Some(a.id), acc_name(&a.name), rgb(a.color))).chain([(None, "Tanpa akun".into(), muted())])
                        .map(|(i, n, c)| { let x = v.iter().filter(|c| c.account == i); (n, c, x.clone().count(), x.map(|c| c.views()).sum()) }).filter(|x| x.2 > 0).collect();
                    by.sort_by_key(|x| std::cmp::Reverse((x.3, x.2)));
                    let max = by.iter().map(|x| x.3).max().unwrap_or(0).max(1);
                    if by.is_empty() { ui.label(dim("Belum ada yang tayang di rentang ini.")); }
                    for (n, c, k, s) in &by {
                        ui.horizontal(|ui| { ui.set_height(20.0); ui.label(n); ui.with_layout(Layout::right_to_left(Align::Center), |ui| { ui.label(bold(format!("{} view", brief(*s))).size(13.5)); ui.add_space(10.0); ui.label(dim(format!("{k} konten"))); }); });
                        bar(ui, left, *s as f32 / max as f32, *c);
                        ui.add_space(3.0);
                    }
                });
                ui.add_space(28.0);
                ui.vertical(|ui| {
                    ui.label(bold("View 6 bulan terakhir"));
                    let m = today.with_day(1).unwrap();
                    let bars: Vec<_> = (0..6).rev().map(|k| { let d = m - Months::new(k); let x = self.aired(d, d + Months::new(1)); let s: u64 = x.iter().map(|c| c.views()).sum(); (BULAN[d.month0() as usize][..3].to_string(), s as f64, format!("{}: {} konten, {} view", BULAN[d.month0() as usize], x.len(), dotted(s))) }).collect();
                    columns(ui, 140.0, &bars, accent());
                });
            }));
            section(ui, "Konten tayang", muted());
            if v.is_empty() { return empty(ui, fi::VIDEO_CAMERA, "Belum ada konten tayang di sini", "Tekan Ambil view untuk membaca dari akun yang sudah login, atau Catat konten untuk mengisi sendiri."); }
            // Kolom YouTube baru muncul kalau memang dipakai.
            let yt = self.d.socials.iter().any(|s| s.site == Site::Yt) || v.iter().any(|c| c.yt.is_some());
            let (sites, wide) = if yt { (&SITES[..], 84.0) } else { (&SITES[..2], 98.0) };
            group().show(ui, |ui| { ui.spacing_mut().item_spacing = vec2(0.0, 0.0); for (i, c) in v.iter().enumerate() {
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::hover());
                // Yang di luar layar cukup dipesan tempatnya.
                if !ui.is_rect_visible(r) { continue; }
                let hit = ui.interact(r, ui.id().with(("isi", c.id)), Sense::click());
                let p = ui.painter().clone();
                if hit.hovered() { p.rect_filled(r.shrink2(vec2(4.0, 1.0)), 10.0, glow()); }
                let acc = get(&self.d.accounts, c.account);
                p.circle_filled(pos2(r.left() + 21.0, r.top() + 20.0), 5.0, acc.map_or(faint(), |a| rgb(a.color)));
                let end = r.right() - 16.0 - sites.len() as f32 * (wide + 38.0);
                line_text(&p, pos2(r.left() + 36.0, r.top() + 20.0), &c.title, reg(14.5), ink(), end - r.left() - 46.0, false);
                line_text(&p, pos2(r.left() + 36.0, r.top() + 40.0), &format!("{}{}{}", near(c.posted.unwrap(), today), acc.map_or(String::new(), |a| format!("  ·  {}", acc_name(&a.name))), c.react().map_or(String::new(), |r| format!("  ·  {} like, {} komentar{}", brief(r.0), brief(r.1), rate(r).map_or(String::new(), |x| format!("  ·  {x}"))))), reg(12.5), muted(), end - r.left() - 46.0, false);
                if i + 1 < v.len() { p.hline(r.left() + 36.0..=r.right(), r.bottom(), Stroke::new(1.0_f32, line())); }
                let mut u = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(end, r.top()), pos2(r.right() - 12.0, r.bottom()))).layout(Layout::left_to_right(Align::Center)).id_salt(("view", c.id)));
                for &s in sites {
                    let n = c.view_on(s);
                    let (q, _) = u.allocate_exact_size(vec2(26.0, 30.0), Sense::hover());
                    u.painter().text(q.center(), Align2::CENTER_CENTER, crate::social::site_icon(s), full(17.0), crate::social::site_color(s));
                    if let Some(x) = view_box(&mut u, (c.id, s as u8), n, wide) { set = Some((c.id, s, x)); }
                    u.add_space(12.0);
                }
                if hit.clicked() { acts.push(Act::Edit(Edit::Content((*c).clone()))); }
            } });
            ui.add_space(70.0);
        });
        if let Some((id, s, n)) = set { if let Some(c) = self.d.contents.iter_mut().find(|c| c.id == id) { *c.view_of(s) = n; } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn angka_view() {
        for (s, n) in [("1234", 1234), ("1.234", 1234), ("12,345", 12345), ("12,5rb", 12500), ("1.2k", 1200), ("1,3 jt", 1_300_000), ("2 juta", 2_000_000), ("0", 0)] { assert_eq!(count(s), Some(n), "{s}"); }
        for s in ["", "abc", "-5", "1.2", "12.34.5", "rb"] { assert_eq!(count(s), None, "{s}"); }
        assert_eq!((dotted(1234567), brief(12345), brief(1_300_000), brief(950)), ("1.234.567".into(), "12,3 rb".into(), "1,3 jt".into(), "950".into()));
    }
}
