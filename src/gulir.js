// Dijalankan hanya selama "Ambil view": geser daftar video ke paling bawah supaya yang lebih lama ikut dimuat.
(() => {
  // Tabel YouTube Studio terbagi per halaman, bukan digulir.
  if (location.hostname === 'studio.youtube.com') {
    const n = document.querySelector('ytcp-table-footer #navigate-after, #navigate-after');
    if (n && !n.hasAttribute('disabled') && n.getAttribute('aria-disabled') !== 'true') n.click();
    return;
  }
  const all = document.querySelectorAll('a[href*="/video/"], a[href*="/photo/"], a[href*="/reel/"], main a[href*="/p/"]'), z = all[all.length - 1];
  if (!z) return window.scrollBy(0, 500);
  const down = [document.scrollingElement];
  for (let e = z.parentElement; e; e = e.parentElement) if (/auto|scroll/.test(getComputedStyle(e).overflowY) && e.scrollHeight > e.clientHeight + 4) down.push(e);
  // Naik sedikit dulu: pemuatannya dipicu saat ujung daftar masuk ke layar.
  for (const e of down) e.scrollTop -= 500;
  setTimeout(() => { for (const e of down) e.scrollTop = e.scrollHeight; }, 350);
})();
