// Dijalankan di YouTube Studio: baca tabel konten channel sendiri (judul, tanggal, view, komentar, suka) lalu kirim ke Kerjain.
(() => {
  if (window.top !== window || location.hostname !== 'studio.youtube.com' || !window.chrome || !window.chrome.webview) return;
  // Halaman yang dituju dibawa di belakang alamat, karena nomor channel baru diketahui sesudah Studio terbuka.
  const KEY = 'kerjain-ke', keep = (f) => { try { return f(sessionStorage); } catch { return null; } };
  const to = (/^#kerjain=([a-z/]+)$/.exec(location.hash) || [])[1];
  if (to) keep(s => s.setItem(KEY, to));
  const NUM = /^\d[\d.,]*\s*(rb|ribu|jt|juta|k|m)?$/i, MONTH = { jan: 1, feb: 2, mar: 3, apr: 4, may: 5, mei: 5, jun: 6, jul: 7, aug: 8, agu: 8, ags: 8, sep: 9, oct: 10, okt: 10, nov: 11, dec: 12, des: 12 };
  const text = (e) => e ? (e.innerText || e.textContent || '').replace(/\s+/g, ' ').trim() : '';
  const cell = (r, n) => text(r.querySelector('.tablecell-' + n));
  const day = (t) => {
    const y = /\b(20\d\d)\b/.exec(t), d = /(?:^|[^\d])(\d{1,2})(?!\d)/.exec(t), m = (t.toLowerCase().match(/[a-z]{3,}/g) || []).map(w => MONTH[w.slice(0, 3)]).find(Boolean);
    return y && d && m ? `${y[1]}-${String(m).padStart(2, '0')}-${d[1].padStart(2, '0')}` : null;
  };
  // Sel suka berisi persentase dan jumlahnya; yang dipakai jumlahnya.
  const likes = (t) => { const v = (t.replace(/[\d.,]+\s*%/g, ' ').match(/\d[\d.,]*(?:\s*(?:rb|ribu|jt|juta|k|m)\b)?/gi) || []).map(x => x.trim().replace(/[.,]$/, '')); return v.length === 1 ? v[0] : null; };
  const seen = new Map();
  let sent = '', told = '', since = 0, path = '';
  const say = (o) => window.chrome.webview.postMessage(JSON.stringify(o));
  const look = () => {
    const ch = /^\/channel\/(UC[\w-]+)/.exec(location.pathname), next = ch && keep(s => s.getItem(KEY));
    if (next) { keep(s => s.removeItem(KEY)); if (!location.pathname.endsWith('/' + next)) return location.replace(`/channel/${ch[1]}/${next}`); }
    if (!/\/videos(\/|$)/.test(location.pathname)) return;
    if (path !== location.pathname) { path = location.pathname; since = Date.now(); }
    const rows = [...document.querySelectorAll('ytcp-video-row')];
    for (const r of rows) {
      const a = r.querySelector('a[href*="/video/"]'), id = a && (/\/video\/([\w-]{11})(?:\/|$)/.exec(a.getAttribute('href')) || [])[1];
      // Yang belum atau tidak untuk umum tidak dihitung tayang.
      if (!id || /private|pribadi|draft|draf|unlisted|tidak publik|scheduled|terjadwal|dijadwalkan/i.test(cell(r, 'visibility'))) continue;
      const n = cell(r, 'views'), d = day(cell(r, 'date'));
      if (!NUM.test(n) || !d) continue;
      const l = likes(cell(r, 'likes')), k = cell(r, 'comments');
      seen.set(id, { id, n, d, t: text(r.querySelector('#video-title')).slice(0, 200), ...(l && NUM.test(k) && { r: [l, k] }) });
    }
    const items = [...seen.values()].slice(-1500), now = JSON.stringify(items);
    if (items.length && now !== sent) { sent = now; return say({ views: { site: 'yt', user: '', items } }); }
    if (!items.length && Date.now() - since > 8000) {
      const e = JSON.stringify([path, rows.length]);
      if (e !== told) { told = e; say({ empty: { path: 'YouTube Studio', tiles: rows.length, about: rows[0] ? `tanggal "${cell(rows[0], 'date').slice(0, 30)}", view "${cell(rows[0], 'views').slice(0, 12)}"` : '' } }); }
    }
  };
  setInterval(() => { try { look(); } catch { /* bentuk halamannya berubah */ } }, 1500);
})();
