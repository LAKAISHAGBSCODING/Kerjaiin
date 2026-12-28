// Penghubung Kerjain laptop dan HP. Isinya sudah terkunci sebelum sampai di sini; yang disimpan cuma data acak bernomor urut.
import { DurableObject } from 'cloudflare:workers';

const MAX = 200, ISI = 600_000;
export class Ruang extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env);
    this.sql = ctx.storage.sql;
    this.sql.exec('CREATE TABLE IF NOT EXISTS isi (k TEXT PRIMARY KEY, n INTEGER NOT NULL, b TEXT NOT NULL)');
    this.sql.exec('CREATE INDEX IF NOT EXISTS urut ON isi (n)');
  }
  ambil(dari) {
    const isi = this.sql.exec('SELECT k, n, b FROM isi WHERE n > ? ORDER BY n LIMIT ?', dari, MAX).toArray();
    return { isi, n: isi.length ? isi[isi.length - 1].n : dari, lagi: isi.length === MAX };
  }
  kirim(isi) {
    let n = this.sql.exec('SELECT COALESCE(MAX(n), 0) AS n FROM isi').one().n;
    this.ctx.storage.transactionSync(() => { for (const { k, b } of isi) this.sql.exec('INSERT INTO isi (k, n, b) VALUES (?1, ?2, ?3) ON CONFLICT (k) DO UPDATE SET n = ?2, b = ?3', k, ++n, b); });
    return { n };
  }
}
const jawab = (x, status = 200) => Response.json(x, { status, headers: { 'cache-control': 'no-store' } });
const sidik = async (s) => [...new Uint8Array(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(s)))].map(x => x.toString(16).padStart(2, '0')).join('');

export default {
  async fetch(req, env) {
    const u = new URL(req.url);
    if (!u.pathname.startsWith('/api/')) return env.ASSETS.fetch(req);
    const kunci = (req.headers.get('authorization') || '').replace(/^Bearer /, '');
    if (!kunci || await sidik(kunci) !== env.KUNCI) return jawab({ salah: 'kunci' }, 401);
    const ruang = env.RUANG.get(env.RUANG.idFromName(env.KUNCI));
    if (u.pathname === '/api/isi' && req.method === 'GET') return jawab(await ruang.ambil(Math.max(0, Number(u.searchParams.get('dari')) || 0)));
    if (u.pathname === '/api/isi' && req.method === 'POST') {
      const x = await req.json().catch(() => null);
      const ok = Array.isArray(x?.isi) && x.isi.length <= MAX && x.isi.every(i => typeof i?.k === 'string' && /^[\w-]{22}$/.test(i.k) && typeof i.b === 'string' && i.b.length <= ISI);
      return ok ? jawab(await ruang.kirim(x.isi)) : jawab({ salah: 'isi' }, 400);
    }
    return jawab({ salah: 'alamat' }, 404);
  },
};
