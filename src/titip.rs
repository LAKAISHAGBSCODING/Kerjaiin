//! Titipan: tugas yang diajukan dari luar lewat `titipan.txt` di sebelah aplikasi, satu baris satu tugas.
//! Isinya cuma ditampilkan di Hari ini; baru jadi tugas sesudah pemiliknya menekan Masukkan.

use crate::{data::*, kit::*, pages::repeat_name, ui::App};
use chrono::Datelike;
use eframe::egui::{Button, Layout, Align, Ui};
use egui_phosphor::regular as ic;
use std::{path::PathBuf, sync::Mutex, time::SystemTime};

static LIST: Mutex<Vec<String>> = Mutex::new(vec![]);
static SEEN: Mutex<Option<(SystemTime, u64)>> = Mutex::new(None);

fn file() -> Option<PathBuf> { Some(std::env::current_exe().ok()?.with_file_name("titipan.txt")) }
fn lines(s: &str) -> Vec<String> {
    s.trim_start_matches('\u{feff}').lines().map(|l| l.chars().map(|c| if c.is_control() { ' ' } else { c }).take(200).collect::<String>().trim().to_string()).filter(|l| !l.is_empty()).take(20).collect()
}
/// Dipanggil berkala. true = ada perubahan yang perlu digambar.
pub fn look() -> bool {
    let Some(p) = file() else { return false };
    let now = std::fs::metadata(&p).ok().filter(|m| m.is_file() && m.len() < 64 * 1024).and_then(|m| Some((m.modified().ok()?, m.len())));
    let mut seen = SEEN.lock().unwrap();
    if *seen == now { return false; }
    let new = match now { Some(_) => match std::fs::read(&p) { Ok(b) => lines(&String::from_utf8_lossy(&b)), Err(_) => return false }, None => vec![] };
    *seen = now;
    *LIST.lock().unwrap() = new;
    true
}
/// Berkasnya dihapus dulu, supaya titipan yang sama tidak bisa masuk dua kali.
fn close() -> bool { file().is_some_and(|p| match std::fs::remove_file(p) { Ok(()) => true, Err(e) => e.kind() == std::io::ErrorKind::NotFound }) }

impl App {
    pub fn titip_card(&mut self, ui: &mut Ui) {
        let v = LIST.lock().unwrap().clone();
        if v.is_empty() || !self.can_save { return; }
        let (mut drop, mut put, mut skip) = (None, false, false);
        ui.add_space(4.0);
        card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(bold(format!("Titipan, {} tugas", v.len())).size(15.0));
            ui.label(dim("Belum masuk sebelum kamu setujui."));
            for (i, l) in v.iter().enumerate() {
                let t = parse(l, &self.d, self.today);
                let mut sub = vec![];
                if let Some(d) = t.due { sub.push(near(d, self.today)); }
                if t.repeat != Repeat::No { sub.push(repeat_name(t.repeat).into()); }
                if let Some(c) = get(&self.d.cats, t.cat) { sub.push(label(&self.d.cats, c.id, "Kategori", &c.name)); }
                if let Some(p) = get(&self.d.projects, t.project) { sub.push(label(&self.d.projects, p.id, "Proyek", &p.name)); }
                ui.horizontal(|ui| ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_btn(ui, ic::X, "Jangan masukkan yang ini", muted()).clicked() { drop = Some(i); }
                    ui.label(dim(sub.join(" · ")));
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| ui.add(eframe::egui::Label::new(hid(&t.title)).truncate()));
                }));
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                put = ui.add(Button::new(bold("Masukkan").color(eframe::egui::Color32::WHITE)).fill(accent())).clicked();
                skip = ui.add(Button::new("Lewati").fill(fill())).clicked();
            });
        });
        if let Some(i) = drop { LIST.lock().unwrap().remove(i); if v.len() == 1 { skip = true; } }
        if !put && !skip { return; }
        if !close() { self.warn = Some("Titipan belum bisa ditutup, berkasnya sedang dipakai. Coba lagi sebentar lagi.".into()); return; }
        LIST.lock().unwrap().clear();
        if !put { return; }
        let was = self.d.clone();
        for l in &v { let mut t = parse(l, &self.d, self.today); t.id = self.d.id(); if t.day == 0 { t.day = t.due.map_or(0, |d| d.day()); } self.d.tasks.push(t); }
        let ctx = ui.ctx().clone();
        self.say(&ctx, format!("{} tugas masuk", v.len()), Some(was));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn baris_titipan() {
        assert_eq!(super::lines("\u{feff}cek halaman tiap senin\r\n\r\n  rekap\tpoin \n"), ["cek halaman tiap senin", "rekap poin"]);
        assert_eq!(super::lines(&"a\n".repeat(50)).len(), 20);
        assert_eq!(super::lines(&"b".repeat(500))[0].len(), 200);
    }
}
