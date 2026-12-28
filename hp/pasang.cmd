@echo off
title Pasang Kerjain di HP
cd /d "%~dp0"
set "WRANGLER_OUTPUT_FILE_PATH=%~dp0hasil.json"
set WRANGLER_SEND_METRICS=false
del hasil.json >nul 2>nul
echo.
echo   PASANG KERJAIN DI HP
echo   --------------------
echo   1. Browser terbuka ke Cloudflare. Masuk, atau daftar gratis dulu.
echo   2. Cocokkan kodenya dengan yang tampil di sini, lalu setujui. Waktunya 5 menit.
echo   3. Kalau ditanya soal workers.dev, jawab y, lalu ketik nama bebas tanpa spasi.
echo.
echo   Unduhan pertama bisa beberapa menit. Biarkan sampai ada tulisan baru.
echo.
where node >nul 2>nul
if not errorlevel 1 goto pasang
echo   Node.js belum ada di laptop ini dan dibutuhkan sekali untuk memasang.
echo   Tekan tombol apa saja untuk memasangnya lewat winget, atau tutup jendela ini untuk batal.
pause >nul
winget install -e --id OpenJS.NodeJS.LTS
set "PATH=%PATH%;%ProgramFiles%\nodejs"
where node >nul 2>nul
if errorlevel 1 goto tanpanode
:pasang
call npx --yes wrangler@4 whoami --json >nul 2>nul
if not errorlevel 1 goto kirim
rem Login lewat kode, tidak bergantung pada cookie browser. Izinnya cukup untuk Workers saja.
call npx --yes wrangler@4 login --device --scopes account:read user:read workers:write workers_scripts:write zone:read
if errorlevel 1 goto gagal
:kirim
call npx --yes wrangler@4 deploy
if errorlevel 1 goto gagal
echo.
echo   Selesai. Kembali ke Kerjain, QR-nya sudah muncul di sana.
echo.
pause
exit /b 0
:tanpanode
echo.
echo   Node.js belum terpasang. Pasang dari https://nodejs.org lalu tekan Siapkan lagi di Kerjain.
echo.
pause
exit /b 1
:gagal
echo.
echo   Belum berhasil. Baca pesan di atas, lalu tekan Siapkan lagi di Kerjain.
echo.
pause
exit /b 1
