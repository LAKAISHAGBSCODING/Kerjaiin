# Kerjain

Meja kerja harian untuk Windows: tugas, proyek, timer fokus, hal yang ditunggu dari orang lain, dan papan konten. Dibuat dengan Rust dan egui, gayanya sama dengan Rapiin.

## Unduh

**[Unduh Kerjain.exe](https://github.com/LAKAISHAGBSCODING/Kerjaiin/releases/latest/download/Kerjain.exe)** untuk Windows 10 dan 11 (64-bit). Tidak perlu dipasang, cukup taruh di satu folder lalu buka.

Aplikasinya belum bertanda tangan digital, jadi Windows bisa menampilkan peringatan SmartScreen saat pertama dibuka. Kode lengkapnya ada di sini kalau mau diperiksa atau dibangun sendiri.

## Fitur

- **Hari ini**: tugas, konten, dan tagihan hari ini, ditambah Fokus dan hitung mundur proyek
- **Titipan**: tugas yang ditulis di `titipan.txt` di sebelah aplikasi (satu baris satu tugas) muncul di Hari ini, dan baru masuk setelah disetujui
- **Tugas**: ketik satu kalimat, misalnya `kirim laporan besok ! #kuliah` atau `rekap poin tiap jumat`
- **Proyek**: tanggal target, target jumlah (bisa dihitung dari konten yang tayang), daftar tugas, dan catatannya sendiri
- **Nunggu orang**: siapa, apa, dan kapan ditagih
- **Papan konten**: Ide, Naskah, Rekam, Edit, Siap upload, Tayang
- **Bank ide**: per topik, lengkap dengan riwayat pemakaian
- **Akun**: IG, TikTok, dan YouTube dibuka di dalam jendela Kerjain (WebView2), tiap akun dengan profil login sendiri, jadi pindah akun cukup satu klik. Login terjadi di halaman resminya, kata sandi tidak pernah lewat Kerjain. Kalau WebView2 bermasalah, akun bisa dibuka di jendela Edge atau Chrome terpisah
- **Fokus**: timer per kegiatan dengan rekap jam per hari, minggu, bulan, dan tahun
- **Kerjain di HP**: semua halaman kerja dengan tampilan dan isi yang selalu sama dengan laptop, lewat penghubung di akun Cloudflare milik sendiri; isinya terkunci sebelum dikirim
- **Laporan konten**: jumlah konten tayang dan view Instagram/TikTok/YouTube per akun, dibaca dari halaman profil sendiri (YouTube dari YouTube Studio) atau diisi manual, bisa disalin
- **Sheet**: file Google Sheets yang sering dipakai tampil sebagai kotak dan dibuka di dalam jendela, atau di jendela terpisah kalau Google menolak login di dalam aplikasi
- **Claude**: sesi claude.ai yang disematkan tampil sebagai kotak, lengkap dengan tanda kalau sedang bekerja, dan dibuka penuh di dalam jendela
- **Jadwal posting**: kalender semua akun, pengingat saat jamnya tiba, caption tersalin dan halaman upload terbuka. Tombol posting terakhir tetap ditekan sendiri
- **Memperbarui diri**: taruh `Kerjain-baru.exe` di sebelah aplikasinya, Kerjain mengganti dan membuka dirinya lagi
- **Tema** terang, gelap, atau ikut Windows
- **Mode samar**: menyamarkan nama-nama di halaman Hari ini, dan nama akun di semua halaman, saat ada orang di sekitar (Ctrl + Alt + H)
- **Catat cepat**: Ctrl + Alt + C dari aplikasi mana pun, selama Kerjain terbuka

## Data

Semua data ada di `%APPDATA%\Kerjain\kerjain.json`, tidak ada yang dikirim ke internet kecuali Kerjain di HP dinyalakan. Kalau dinyalakan, salinannya dikunci di laptop (AES-256-GCM) lalu disimpan di akun Cloudflare milik sendiri; login akun tidak pernah ikut. Login akun disimpan oleh browser di `%LOCALAPPDATA%\Kerjain` (`webview` dan `browser`). Cadangan harian ada di folder `cadangan`, 30 terakhir disimpan.

## Menjalankan dari kode sumber

```
cargo run --release
cargo test
```

Isi awal aplikasi bisa diganti dengan menaruh `pribadi/awal.json` (bentuknya sama dengan `kerjain.json`) sebelum membangun. Folder itu tidak ikut ke GitHub.

Menambah ikon baru: jalankan `python3 alat/ikon.py <folder crate egui-phosphor>`.

| File | Isi |
| --- | --- |
| `src/data.rs` | Bentuk data, penyimpanan, pembaca kalimat tugas |
| `src/ui.rs` | Kerangka, menu kiri, catat cepat, urungkan |
| `src/pages.rs` | Isi tiap halaman |
| `src/social.rs` | Akun, ganti akun, dan jadwal posting |
| `src/web.rs` | Halaman IG, TikTok, dan YouTube di dalam jendela |
| `src/foto.rs`, `src/foto.js` | Foto profil dari akun yang login |
| `src/sync.rs`, `hp/` | Sinkron dengan HP, penghubungnya, dan versi HP |
| `src/focus.rs` | Timer Fokus dan rekap jam |
| `src/report.rs` | Laporan konten |
| `src/pull.rs`, `src/tayangan.js`, `src/youtube.js` | Membaca view dari halaman profil sendiri |
| `src/sheet.rs` | Halaman Google Sheets |
| `src/claude.rs` | Halaman Claude dan sesi yang disematkan |
| `src/titip.rs` | Tugas yang diajukan lewat `titipan.txt` |
| `src/edit.rs` | Jendela tambah dan ubah |
| `src/kit.rs` | Warna, huruf, dan komponen |
| `src/win.rs` | Pintasan global, pengingat, dan fungsi Windows lain |

Font: Inter (SIL Open Font License). Ikon: Phosphor (MIT). Emoji: Noto Emoji (OFL). Pemuat WebView2: Microsoft (`assets/webview2`).

## Lisensi

MIT, lihat [LICENSE](LICENSE). Font, ikon, dan pemuat WebView2 memakai lisensinya masing-masing di folder `assets`.
