// Dijalankan sebelum halaman tampil supaya tidak berkedip terang di tema gelap.
(() => {
  let t = '2'; try { t = localStorage.tema ?? '2'; } catch { /* penyimpanan dimatikan */ }
  const g = t === '1' || (t === '2' && matchMedia('(prefers-color-scheme: dark)').matches);
  document.documentElement.classList.toggle('gelap', g);
  document.querySelector('meta[name=theme-color]').content = g ? '#161618' : '#f2f2f7';
})();
