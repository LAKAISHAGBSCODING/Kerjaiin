// Simpanan di HP dan sinkron dengan laptop. Semuanya dikunci di sini sebelum dikirim.
const enc = new TextEncoder(), dec = new TextDecoder();
export const keTeks = b => { let s = ''; for (const x of new Uint8Array(b)) s += String.fromCharCode(x); return btoa(s); };
export const dariTeks = s => Uint8Array.from(atob(s.replaceAll('-', '+').replaceAll('_', '/')), c => c.charCodeAt(0));
const url64 = b => keTeks(b).replaceAll('+', '-').replaceAll('/', '_').replace(/=+$/, '');
const sidik = async (...b) => new Uint8Array(await crypto.subtle.digest('SHA-256', b.reduce((a, x) => { const y = typeof x === 'string' ? enc.encode(x) : x, z = new Uint8Array(a.length + y.length); z.set(a); z.set(y, a.length); return z; }, new Uint8Array())));

/** Kunci turunan dari kode rahasia 32 byte di QR. */
export async function buatKunci(kode) {
  const s = dariTeks(kode);
  if (s.length !== 32) throw new Error('kode');
  const isi = await crypto.subtle.importKey('raw', await sidik('kerjain-isi', s), 'AES-GCM', false, ['encrypt', 'decrypt']);
  return {
    masuk: url64(await sidik('kerjain-masuk', s)),
    nama: async n => url64(await sidik('kerjain-nama', s, n)).slice(0, 22),
    async tutup(k, x) { const iv = crypto.getRandomValues(new Uint8Array(12)), c = new Uint8Array(await crypto.subtle.encrypt({ name: 'AES-GCM', iv, additionalData: enc.encode(k) }, isi, enc.encode(JSON.stringify(x)))), b = new Uint8Array(12 + c.length); b.set(iv); b.set(c, 12); return keTeks(b); },
    async buka(k, b) { const x = dariTeks(b); return JSON.parse(dec.decode(await crypto.subtle.decrypt({ name: 'AES-GCM', iv: x.slice(0, 12), additionalData: enc.encode(k) }, isi, x.slice(12)))); },
  };
}

// ---- Simpanan (IndexedDB)
const db = () => new Promise((ok, no) => { const r = indexedDB.open('kerjain', 1); r.onupgradeneeded = () => r.result.createObjectStore('kv'); r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
let buka;
const kv = async (mode, f) => { const d = await (buka ??= db()); return new Promise((ok, no) => { const t = d.transaction('kv', mode), r = f(t.objectStore('kv')); t.oncomplete = () => ok(r.result); t.onerror = t.onabort = () => no(t.error); }); };
export const simpan = v => kv('readwrite', s => s.put(v, 'isi'));
export const muat = () => kv('readonly', s => s.get('isi'));
export const hapus = () => kv('readwrite', s => s.clear());

/** `s` = { kode, rec: {nama: isi}, kotor: {nama: waktu}, n }. `ubah()` dipanggil kalau ada yang datang dari laptop. */
export function sinkron(s, { ubah, status, simpanNanti, ambil = (...a) => fetch(...a) }) {
  let kunci, jalan = false, ulang = false;
  const api = async (u, o = {}) => {
    const r = await ambil(u, { ...o, cache: 'no-store', headers: { authorization: 'Bearer ' + kunci.masuk, ...(o.body && { 'content-type': 'application/json' }) }, signal: AbortSignal.timeout(15000) });
    if (r.status === 401) throw new Error('kunci');
    if (!r.ok) throw new Error('server');
    return r.json();
  };
  const putaran = async () => {
    kunci ??= await buatKunci(s.kode);
    let baru = false;
    for (let lagi = true; lagi;) {
      const x = await api('/api/isi?dari=' + s.n);
      for (const { k, b } of x.isi) {
        let i; try { i = await kunci.buka(k, b); } catch { continue; } // Bukan milik kunci ini.
        if (s.kotor[i.k] > i.t) continue; // Yang di HP lebih baru dan sebentar lagi dikirim.
        delete s.kotor[i.k];
        if (JSON.stringify(s.rec[i.k] ?? null) === JSON.stringify(i.v)) continue;
        if (i.v === null) delete s.rec[i.k]; else s.rec[i.k] = i.v;
        baru = true;
      }
      if (x.n !== s.n) { s.n = x.n; simpanNanti(); }
      lagi = x.lagi;
    }
    if (baru) ubah();
    const kirim = Object.entries(s.kotor);
    for (let i = 0; i < kirim.length; i += 100) {
      const bagian = kirim.slice(i, i + 100);
      const isi = await Promise.all(bagian.map(async ([nama, t]) => { const k = await kunci.nama(nama); return { k, b: await kunci.tutup(k, { k: nama, t, v: s.rec[nama] ?? null }) }; }));
      await api('/api/isi', { method: 'POST', body: JSON.stringify({ isi }) });
      for (const [nama, t] of bagian) if (s.kotor[nama] === t) delete s.kotor[nama];
      simpanNanti();
    }
  };
  return async function sinkronkan() {
    if (jalan) { ulang = true; return; }
    jalan = true;
    try { do { ulang = false; await putaran(); } while (ulang); status('ok'); } catch (e) { status(e.message === 'kunci' || e.message === 'kode' ? 'kunci' : 'putus'); } finally { jalan = false; }
  };
}
