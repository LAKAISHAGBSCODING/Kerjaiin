fn main() {
    // Isi awal pribadi, tidak ikut ke GitHub. Tanpa berkas ini dipakai contoh umum.
    println!("cargo:rerun-if-changed=pribadi/awal.json");
    let awal = std::fs::read_to_string("pribadi/awal.json").unwrap_or_default();
    std::fs::write(std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("awal.json"), awal).expect("isi awal");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("assets/icon.ico").set("ProductName", "Kerjain").set("FileDescription", "Kerjain - meja kerja harian");
        r.compile().expect("resource");
    }
}
