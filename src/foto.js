// Dijalankan di halaman IG, TikTok, dan YouTube: cari foto dan nama akun yang sedang login, lalu kirim ke Kerjain.
(() => {
  if (window.top !== window || !window.chrome || !window.chrome.webview) return;
  const host = location.hostname;
  const ig = /(^|\.)instagram\.com$/.test(host), tt = /(^|\.)tiktok\.com$/.test(host), yt = /^(www|studio)\.youtube\.com$/.test(host);
  if (!ig && !tt && !yt) return;
  const skip = new Set(['explore', 'reels', 'direct', 'accounts', 'stories', 'about', 'legal', 'web', 'emails']);
  const find = () => {
    if (ig) {
      // Foto di menu navigasi, bukan di isi halaman: itu selalu akun sendiri.
      for (const a of document.querySelectorAll('a[href^="/"]')) {
        const m = /^\/([A-Za-z0-9._]{1,30})\/$/.exec(a.getAttribute('href') || '');
        const i = a.querySelector('img');
        if (m && i && i.src && !skip.has(m[1]) && !a.closest('main,article,[role="main"],[role="dialog"]')) return { user: m[1], src: i.src };
      }
      return null;
    }
    if (yt) {
      // Tombol akun di pojok kanan atas, baik di YouTube maupun Studio.
      const i = document.querySelector('#avatar-btn img, ytcp-header #avatar-btn img, ytcp-header #account-button img');
      const h = document.querySelector('ytd-active-account-header-renderer #channel-handle');
      return i && /^https:/.test(i.src) ? { user: h ? h.textContent.trim().replace(/^@/, '') : '', src: i.src } : null;
    }
    try {
      const j = JSON.parse(document.getElementById('__UNIVERSAL_DATA_FOR_REHYDRATION__').textContent);
      const u = j.__DEFAULT_SCOPE__['webapp.app-context'].user;
      const src = Array.isArray(u.avatarUri) ? u.avatarUri[0] : u.avatarUri;
      if (u.uniqueId && src) return { user: u.uniqueId, src };
    } catch { /* bentuk halamannya beda; coba lewat menu */ }
    const i = document.querySelector('[data-e2e="nav-profile"] img, [data-e2e="profile-icon"] img');
    const a = i && i.closest('a[href*="/@"]');
    return i && i.src ? { user: a ? a.getAttribute('href').split('/@')[1].split(/[/?]/)[0] : '', src: i.src } : null;
  };
  const draw = (b) => {
    const c = document.createElement('canvas');
    c.width = c.height = 128;
    const s = Math.min(b.width, b.height);
    c.getContext('2d').drawImage(b, (b.width - s) / 2, (b.height - s) / 2, s, s, 0, 0, 128, 128);
    return c.toDataURL('image/png');
  };
  const load = async (u) => {
    try { const r = await fetch(u, { credentials: 'omit' }); if (r.ok) return draw(await createImageBitmap(await r.blob())); } catch { /* coba cara kedua */ }
    return new Promise((ok) => {
      const i = new Image();
      i.crossOrigin = 'anonymous';
      i.onload = () => { try { ok(draw(i)); } catch { ok(null); } };
      i.onerror = () => ok(null);
      i.src = u;
    });
  };
  let left = 60;
  const tick = async () => {
    const f = find();
    if (f) {
      const photo = await load(f.src);
      window.chrome.webview.postMessage(JSON.stringify({ user: f.user, photo: photo || '' }));
      return;
    }
    // Belum login atau halamannya belum selesai dimuat.
    if (--left > 0) setTimeout(tick, 2000);
  };
  setTimeout(tick, 1500);
})();
