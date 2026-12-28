// Dijalankan di IG dan TikTok: di halaman profil, baca angka view yang memang tampil lalu kirim ke Kerjain.
// Tidak mengklik, menggulir, atau meminta data apa pun; Kerjain hanya memakai yang berasal dari akun sendiri.
(() => {
  if (window.top !== window || !window.chrome || !window.chrome.webview) return;
  const ig = /(^|\.)instagram\.com$/.test(location.hostname), tt = /(^|\.)tiktok\.com$/.test(location.hostname);
  if (!ig && !tt) return;
  const NUM = /^\d[\d.,]*\s*(rb|ribu|jt|juta|k|m|b)?$/i;
  const nums = (e) => [...e.querySelectorAll('*')].filter(x => !x.children.length && NUM.test((x.textContent || '').trim()));
  const one = (v) => { const t = new Set(v.map(e => e.textContent.trim())); return t.size === 1 ? [...t][0] : null; };
  const icons = (a) => [...a.querySelectorAll('svg')].map(s => [s, s.getAttribute('aria-label') || (s.querySelector('title') || {}).textContent || '']);
  const shown = (e, top) => { for (; e; e = e.parentElement) { const c = getComputedStyle(e); if (c.display === 'none' || c.visibility === 'hidden' || +c.opacity === 0) return false; if (e === top) break; } return true; };
  // Kotaknya bisa juga memuat suka dan komentar yang baru tampak saat ditunjuk; yang dicari angka di samping ikon view.
  const views = (a) => {
    for (const [s, t] of icons(a)) {
      if (!/view|play|tayang|tonton|putar|lihat/i.test(t)) continue;
      for (let e = s.parentElement; e && a.contains(e); e = e.parentElement) { const v = nums(e); if (v.length) { const n = one(v); if (n) return n; break; } }
    }
    const v = nums(a);
    return one(v) || one(v.filter(e => !e.closest('li'))) || one(v.filter(e => shown(e, a)));
  };
  // Suka dan komentar: dari kotak yang tampak saat ditunjuk (IG), atau dari data yang sudah dipakai halamannya untuk menggambar.
  const tries = new Map(), inside = (el, id) => {
    if ((tries.get(id) || 0) > 3) return null;
    tries.set(id, (tries.get(id) || 0) + 1);
    const dig = (o, n) => {
      if (!o || typeof o !== 'object' || o instanceof Node || o.$$typeof) return null;
      if (String(o.id) === id || o.code === id) { const s = o.statsV2 || o.stats || o, l = s.diggCount ?? s.like_count, c = s.commentCount ?? s.comment_count; if (l != null && c != null) return [String(l), String(c)]; }
      if (n) for (const k of Object.keys(o).slice(0, 60)) { const r = dig(o[k], n - 1); if (r) return r; }
      return null;
    };
    let f = el[Object.keys(el).find(k => k.startsWith('__reactFiber$'))];
    for (let n = 0; f && n < 12; n++, f = f.return) { const r = dig(f.memoizedProps, 3); if (r) return r; }
    return null;
  };
  const react = (a, id) => {
    const li = ig ? [...a.querySelectorAll('li')].map(e => one(nums(e))).filter(Boolean) : [];
    return li.length === 2 ? li : inside(a, id);
  };
  // Tabel konten TikTok Studio: satu baris per video, angkanya berurutan view, suka, komentar.
  let table = '';
  const studio = () => {
    const ids = (e) => new Set([...e.querySelectorAll('a[href*="/video/"], a[href*="/photo/"]')].map(a => (/\/(?:video|photo)\/(\d+)/.exec(a.href) || [])[1]));
    const rows = new Map(), tiles = [...document.querySelectorAll('a[href*="/video/"], a[href*="/photo/"]')];
    for (const a of tiles) {
      const id = (/\/(?:video|photo)\/(\d+)/.exec(a.href) || [])[1];
      if (!id || rows.has(id)) continue;
      let e = a, v = [];
      while (e && v.length < 3) { if (e !== a && ids(e).size > 1) break; v = nums(e).map(x => x.textContent.trim()); e = e.parentElement; }
      if (v.length >= 3) rows.set(id, v.slice(0, 12));
    }
    if (!rows.size) return empty(tiles);
    const now = JSON.stringify({ rows: [...rows].map(([id, v]) => ({ id, v })) });
    if (now !== table) { table = now; window.chrome.webview.postMessage(now); }
  };
  let user = '', sent = '', told = '', capt = '', seen = new Map();
  // Kalau tidak ada yang terbaca, kirim keterangan singkat supaya sebabnya bisa ditampilkan.
  const empty = (tiles) => {
    const a = tiles[0], d = JSON.stringify({ empty: { path: location.pathname.slice(0, 60), tiles: tiles.length, about: a ? icons(a).map(x => x[1] || '?').concat(nums(a).length + ' angka').join(', ').slice(0, 120) : '' } });
    if (d !== told) { told = d; window.chrome.webview.postMessage(d); }
  };
  // Tab Reels tidak memuat caption; di kisi profil, caption-nya ada di keterangan gambar.
  const CODE = /^\/(?:[A-Za-z0-9._]+\/)?(reel|p)\/([A-Za-z0-9_-]+)/;
  const words = (a) => { const i = a.querySelector('img'), t = i ? (i.alt || '').trim() : ''; return /^(photo|foto|video|image|gambar|reel)s?\b.{0,60}\b(by|oleh|shared|dibagikan)\b/i.test(t) || /^(may be|mungkin)\b/i.test(t) ? '' : t.slice(0, 200); };
  const captions = () => {
    const m = /^\/([A-Za-z0-9._]{1,30})\/?$/.exec(location.pathname);
    if (!m) return false;
    const all = [...document.querySelectorAll('main a[href*="/reel/"], main a[href*="/p/"]')].map(a => [CODE.exec(new URL(a.href, location.href).pathname), a]).filter(x => x[0]);
    if (!all.length) return false;
    const items = all.filter(x => x[0][1] === 'reel').map(x => ({ id: x[0][2], t: words(x[1]) })).filter(x => x.t);
    const now = JSON.stringify({ caps: { user: m[1], last: all[all.length - 1][0][2], items } });
    if (now !== capt) { capt = now; window.chrome.webview.postMessage(now); }
    return true;
  };
  const look = () => {
    if (ig && captions()) return;
    if (tt && /^\/tiktokstudio\/content/.test(location.pathname)) return studio();
    const m = (ig ? /^\/([A-Za-z0-9._]{1,30})\/reels\/?$/ : /^\/@([A-Za-z0-9._]{1,30})\/?$/).exec(decodeURIComponent(location.pathname));
    if (!m) { user = ''; return empty([]); }
    if (m[1] !== user) { user = m[1]; sent = ''; seen = new Map(); }
    const me = user.toLowerCase();
    const tiles = [...document.querySelectorAll(ig ? 'a[href*="/reel/"]' : 'a[href*="/video/"], a[href*="/photo/"]')];
    for (const a of tiles) {
      const p = new URL(a.href, location.href).pathname;
      const x = ig ? /^\/(?:([A-Za-z0-9._]+)\/)?reel\/([A-Za-z0-9_-]+)/.exec(p) : /^\/@([A-Za-z0-9._]+)\/(?:video|photo)\/(\d+)/.exec(p);
      // Di TikTok, tab Repost atau Suka berisi video orang lain. Tab Reels IG hanya berisi milik profil itu, termasuk kolaborasi.
      if (!x || (tt && x[1] && x[1].toLowerCase() !== me)) continue;
      const e = tt && a.querySelector('[data-e2e="video-views"]');
      const n = e ? e.textContent.trim() : views(a);
      if (!n || !NUM.test(n)) continue;
      const i = a.querySelector('img');
      const t = ig ? words(a) : i ? (i.alt || '').replace(/\s*(created by|dibuat oleh)[\s\S]*$/i, '').trim() : '';
      const was = seen.get(x[2]) || {}, r = react(a, x[2]) || was.r;
      seen.set(x[2], { id: x[2], n, t: t.slice(0, 200) || was.t || '', ...(r && { r }) });
    }
    const items = [...seen.values()].slice(-1500), now = JSON.stringify(items);
    if (!items.length) empty(tiles);
    if (items.length && now !== sent) { sent = now; window.chrome.webview.postMessage(JSON.stringify({ views: { site: ig ? 'ig' : 'tt', user, items } })); }
  };
  setInterval(() => { try { look(); } catch { /* bentuk halamannya berubah */ } }, 1500);
})();
