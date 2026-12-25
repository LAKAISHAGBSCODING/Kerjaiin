#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod data; mod kit; mod pages; mod social; mod edit; mod ui; mod win;
fn main() -> eframe::Result {
    if !win::only_one() { return Ok(()); }
    ui::run()
}
