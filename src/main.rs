#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod data; mod kit; mod pages; mod social; mod web; mod foto; mod claude; mod sheet; mod focus; mod report; mod pull; mod sync; mod titip; mod update; mod edit; mod ui; mod win;
fn main() -> eframe::Result {
    let arg = std::env::args().nth(1);
    if arg.as_deref() == Some("--cek") { std::process::exit(update::CHECK); }
    // Baru saja memperbarui diri: tunggu yang lama benar-benar tertutup.
    if !win::only_one(arg.as_deref() == Some("--tunggu")) { return Ok(()); }
    if update::at_start() { return Ok(()); }
    ui::run()
}
