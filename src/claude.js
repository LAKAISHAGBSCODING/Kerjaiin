// Dijalankan di claude.ai: menyembunyikan daftar chat bila diminta, dan memberi tahu Kerjain apakah sesi ini sedang bekerja.
// Potongan pendek pesan terakhir ikut dibaca untuk kotak sesi; tidak disimpan dan tidak dikirim ke tempat lain.
(() => {
  if (window.top !== window || !window.chrome || !window.chrome.webview || window.__kj) return;
  if (location.hostname !== 'claude.ai') return;
  let full = false, bar = null, last = '';
  const old = [];
  const set = (e, k, v) => { old.push([e, k, e.style.getPropertyValue(k), e.style.getPropertyPriority(k)]); e.style.setProperty(k, v, 'important'); };

  // Daftar chat: wadah terluar yang menempel di tepi kiri, setinggi layar, dan berisi link percakapan.
  const findBar = () => {
    for (const a of document.querySelectorAll('a[href^="/chat/"],a[href="/new"],a[href="/recents"],a[href="/projects"]')) {
      let best = null;
      for (let p = a.parentElement; p && p !== document.body; p = p.parentElement) {
        const r = p.getBoundingClientRect();
        if (r.width > Math.min(480, innerWidth * 0.55)) break;
        if (r.left <= 4 && r.width >= 40 && r.height >= innerHeight * 0.7 && !p.querySelector('main,[contenteditable="true"],textarea')) best = p;
      }
      if (best) return best;
    }
    return null;
  };
  // Tata letak yang tidak melebar sendiri setelah daftar chat hilang.
  const widen = (was) => {
    const m = document.querySelector('main') || document.querySelector('[contenteditable="true"],textarea');
    for (let p = m; p && p !== document.documentElement; p = p.parentElement) {
      const c = getComputedStyle(p);
      for (const k of ['margin-left', 'padding-left']) if (Math.abs(parseFloat(c.getPropertyValue(k)) - was) < 24) set(p, k, '0px');
      if (c.position !== 'static' && Math.abs(parseFloat(c.left) - was) < 24) set(p, 'left', '0px');
      if (c.display === 'grid' && Math.abs(parseFloat(c.gridTemplateColumns) - was) < 24) set(p, 'grid-template-columns', 'minmax(0,1fr)');
    }
  };
  const layout = () => {
    if (!full) {
      while (old.length) { const [e, k, v, i] = old.pop(); if (v) e.style.setProperty(k, v, i); else e.style.removeProperty(k); }
      bar = null;
      return;
    }
    if (bar && bar.isConnected && bar.style.display === 'none') return;
    const b = findBar();
    if (!b) return;
    const was = b.getBoundingClientRect().width;
    bar = b;
    set(b, 'display', 'none');
    widen(was);
  };

  const working = () => {
    if (document.querySelector('[data-is-streaming="true"]')) return true;
    for (const b of document.querySelectorAll('button[aria-label],button[data-testid]')) {
      const t = `${b.getAttribute('aria-label') || ''} ${b.getAttribute('data-testid') || ''}`;
      if (/(^|[^a-z])(stop|hentikan|berhenti)([^a-z]|$)/i.test(t) && !/voice|record|dictat|listen|audio|read|speak|shar|suara|rekam|baca|bagi/i.test(t) && b.getClientRects().length) return true;
    }
    return false;
  };
  // Potongan pesan terakhir. Selagi bekerja: paragraf terbaru; kalau sudah selesai: awal jawabannya.
  const tail = (busy) => {
    const all = document.querySelectorAll('[data-testid="user-message"]');
    const me = all[all.length - 1];
    if (!me) return '';
    const parts = [...document.querySelectorAll('p,li')].filter((e) => (me.compareDocumentPosition(e) & Node.DOCUMENT_POSITION_FOLLOWING) && !me.contains(e)
      && !e.closest('[contenteditable],form,nav,aside,button,[role="dialog"]')).map((e) => (e.textContent || '').replace(/\s+/g, ' ').trim()).filter((t) => t.length > 3);
    const t = parts.length ? (busy ? parts[parts.length - 1] : parts.slice(0, 3).join(' ')) : (me.textContent || '').replace(/\s+/g, ' ').trim();
    return t.slice(0, 200);
  };
  const run = () => {
    layout();
    const kerja = working();
    let pesan = "";
    try { pesan = tail(kerja); } catch { /* boleh kosong */ }
    const s = JSON.stringify({ kerja, penuh: full, pesan });
    if (s !== last) { last = s; window.chrome.webview.postMessage(s); }
  };
  let wait = 0;
  const soon = () => { if (!wait) wait = setTimeout(() => { wait = 0; run(); }, 1000); };
  window.__kj = { penuh(v) { full = !!v; last = ''; run(); } };
  const start = () => {
    new MutationObserver(soon).observe(document.documentElement, { subtree: true, childList: true, attributes: true, attributeFilter: ['data-is-streaming', 'aria-label', 'data-testid'] });
    setInterval(run, 3000);
    run();
  };
  if (document.documentElement) start(); else addEventListener('DOMContentLoaded', start);
})();
