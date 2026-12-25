# Kerjain

Meja kerja harian untuk Windows: tugas, proyek, rutinitas, hal yang ditunggu dari orang lain, dan papan konten. Dibuat dengan Rust dan egui, gayanya sama dengan Rapiin.

## Fitur

- **Hari ini**: tugas, konten, dan tagihan hari ini, ditambah rutinitas dan hitung mundur proyek
- **Tugas**: ketik satu kalimat, misalnya `kirim laporan besok ! #kuliah` atau `rekap poin tiap jumat`
- **Proyek**: tanggal target dan daftar tugasnya sendiri
- **Nunggu orang**: siapa, apa, dan kapan ditagih
- **Rutinitas**: harian, mingguan, atau target jumlah
- **Papan konten**: Ide, Naskah, Rekam, Edit, Siap upload, Tayang
- **Bank ide**: per topik, lengkap dengan riwayat pemakaian
- **Catat cepat**: Ctrl + Alt + C dari aplikasi mana pun, selama Kerjain terbuka

## Data

Semua data ada di `%APPDATA%\Kerjain\data.json`, tidak ada yang dikirim ke internet. Cadangan harian ada di folder `cadangan`, 30 terakhir disimpan.

## Menjalankan dari kode sumber

```
cargo run --release
cargo test
```

Isi awal aplikasi bisa diganti dengan menaruh `pribadi/awal.json` (bentuknya sama dengan `data.json`) sebelum membangun. Folder itu tidak ikut ke GitHub.

Menambah ikon baru: jalankan `python3 alat/ikon.py <folder crate egui-phosphor>`.

| File | Isi |
| --- | --- |
| `src/data.rs` | Bentuk data, penyimpanan, pembaca kalimat tugas |
| `src/ui.rs` | Kerangka, menu kiri, catat cepat, urungkan |
| `src/pages.rs` | Isi tiap halaman |
| `src/edit.rs` | Jendela tambah dan ubah |
| `src/kit.rs` | Warna, huruf, dan komponen |
| `src/win.rs` | Pintasan global, pengingat, dan fungsi Windows lain |

Font: Inter (SIL Open Font License). Ikon: Phosphor (MIT). Emoji: Noto Emoji (OFL).
