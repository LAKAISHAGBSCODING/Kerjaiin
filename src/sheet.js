// Hanya mengubah warna Google Sheets saat Kerjain memakai tema gelap. Tidak membaca atau mengirim apa pun.
(() => {
  if (window !== window.top || location.hostname !== "docs.google.com" || !location.pathname.startsWith("/spreadsheets")) return;
  const KEY = "kerjain-terang";
  let light = false;
  try { light = localStorage.getItem(KEY) === "1"; } catch {}
  // Tabelnya digambar di kanvas, jadi warnanya dibalik sekaligus; hue-rotate menjaga biru tetap biru. Foto dibalik lagi supaya asli.
  const css = new CSSStyleSheet();
  css.replaceSync(`@media screen and (prefers-color-scheme: dark) {
    html { filter: invert(.9) hue-rotate(180deg) !important; background: #fff !important; }
    img[src*="googleusercontent.com"], video { filter: invert(1) hue-rotate(180deg) !important; }
  }`);
  const set = () => { document.adoptedStyleSheets = [...document.adoptedStyleSheets.filter(s => s !== css), ...(light ? [] : [css])]; };
  set();
  window.__kjTerang = v => { light = v; try { localStorage.setItem(KEY, v ? "1" : "0"); } catch {} set(); };
})();
