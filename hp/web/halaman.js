// Halaman lain selain Hari ini, Tugas, dan Rutinitas. Aturannya sama dengan Kerjain di laptop.
import * as I from './inti.js';

export const WARNA = [[0, 113, 240], [255, 149, 0], [40, 167, 80], [175, 82, 222], [255, 69, 110], [48, 160, 185], [88, 86, 214], [162, 132, 94], [142, 142, 147]];
/** Isi halaman Menu, urut dan berwarna seperti menu di laptop. */
export const MENU = [
  ['', [['catatan', 'catatan', 'Kotak masuk', '#8e8e93'], ['claude', 'obrolan', 'Claude', '#cc7052'], ['sheet', 'tabel', 'Sheet', '#18965a']]],
  ['Kerjaan', [['proyek', 'bendera', 'Proyek', '#ff4558'], ['nunggu', 'jam', 'Nunggu orang', '#5856d6'], ['rekap', 'timer', 'Rekap jam', '#28af58']]],
  ['Konten', [['papan', 'papan', 'Papan konten', '#af52de'], ['laporan', 'grafik', 'Laporan konten', '#0071f0'], ['ide', 'lampu', 'Bank ide', '#f0aa00'], ['jadwal', 'kirim', 'Jadwal posting', '#ff4558'], ['akun', 'orang', 'Akun', '#28a0c8']]],
  ['Lainnya', [['atur', 'gerigi', 'Pengaturan', '#8e8e93']]],
];

export function halaman(K) {
  const { h, ikon, semua, satu, taruh, tulis, nomor, kini, gambar, bilang, urung, buka, lembar, kepala, grup, barisTugas, kosong, warna, kapan, judulKirim, selesaiKirim } = K;
  // Pilihan yang diingat selama aplikasi terbuka
  const P = { akun: null, cari: '', bab: 'tugas', tutup: false, lap: ['bulan', null], rek: ['bulan', null], kal: null, hari: null, daftar: false };
  const hariP = k => P[k][1] || kini();
  const namaAkun = id => satu('accounts', id)?.name;
  const saringAkun = () => { const v = semua('accounts'); if (P.akun && !satu('accounts', P.akun)) P.akun = null; return v.length ? `<div class="saring" data-gulir="akun"><button class="${P.akun ? '' : 'on'}" data-a="saring-akun">Semua</button>${v.map(a => `<button class="${P.akun === a.id ? 'on' : ''}" data-a="saring-akun" data-id="${a.id}">${h(a.name)}</button>`).join('')}</div>` : ''; };
  const pilih = (v, on, a, label) => `<div class="pilih" role="group" aria-label="${label}">${v.map(([n, l]) => `<button class="${n === on ? 'on' : ''}" data-a="${a}" data-n="${n}">${l}</button>`).join('')}</div>`;
  const langkah = (k, a) => { const [r] = P[k], d = hariP(k), maju = I.rentang(r, d)[1] <= kini(); return `<div class="langkah"><button data-a="${a}" data-n="-1" aria-label="Sebelumnya">${ikon('kiri')}</button><b>${h(I.namaRentang(r, d, kini()))}</b><button data-a="${a}" data-n="1" aria-label="Berikutnya" ${maju ? '' : 'disabled'}>${ikon('kanan')}</button></div>`; };
  const batang = (n, max, w) => `<div class="batang" style="margin-left:0"><i style="width:${max ? Math.max(n ? 2 : 0, n * 100 / max) : 0}%;background:${w}"></i></div>`;
  const kolom = v => { const m = Math.max(...v.map(x => x[1]), 1); return `<div class="kolom" style="grid-template-columns:repeat(${v.length},1fr)">${v.map(([l, n, t]) => `<div title="${h(t)}"><span><i style="height:${n ? Math.max(3, n * 100 / m) : 0}%"></i></span><small>${h(l)}</small></div>`).join('')}</div>`; };
  const tambahan = (t, a, id) => `<button class="tautan" data-a="${a}" ${id ? `data-id="${id}"` : ''}>${t}</button>`;

  // ---------- Lembar isian umum
  function formulir(judul, bagian, v, simpan, hapus) {
    const kotak = b => {
      const x = v[b.n];
      if (b.t === 'teks') return `<input name="${b.n}" value="${h(x)}" placeholder="${h(b.l)}" aria-label="${h(b.l)}" ${b.wajib ? 'required' : ''} ${b.x || ''}>`;
      if (b.t === 'area') return `<textarea name="${b.n}" placeholder="${h(b.l)}" aria-label="${h(b.l)}" rows="${b.r || 4}">${h(x)}</textarea>`;
      if (b.t === 'bebas') return b.html;
      if (b.t === 'warna') return `<div class="warna" role="group" aria-label="Warna">${WARNA.map((c, i) => `<label style="--w:${warna(c)}"><input type="radio" name="${b.n}" value="${i}" aria-label="Warna ${i + 1}" ${JSON.stringify(c) === JSON.stringify(x) ? 'checked' : ''}><i></i></label>`).join('')}</div>`;
      const isi = b.t === 'pilih' ? `<select name="${b.n}">${b.o.map(([n, l]) => `<option value="${h(n)}" ${String(n) === String(x ?? '') ? 'selected' : ''}>${h(l)}</option>`).join('')}</select>` : `<input type="${{ tanggal: 'date', jam: 'datetime-local', angka: 'number' }[b.t] || 'text'}" name="${b.n}" value="${h(b.t === 'jam' ? (x || '').slice(0, 16) : x ?? '')}" ${b.x || ''}>`;
      return `<label data-b="${b.n}">${h(b.l)}${isi}</label>`;
    };
    buka(`<form method="dialog"><h3 tabindex="-1" autofocus>${h(judul)}</h3>${bagian.map(kotak).join('')}<div class="salah" role="alert"></div><div class="kaki">${hapus ? '<button type="button" class="tombol bahaya" data-hapus>Hapus</button>' : ''}<button type="button" class="tombol" data-tutup>Batal</button><button class="tombol utama">Simpan</button></div></form>`);
    const f = lembar.querySelector('form');
    f.addEventListener('click', e => { if (e.target.closest('[data-tutup]')) lembar.close(); if (e.target.closest('[data-hapus]')) { const b = urung(); hapus(); lembar.close(); gambar(); bilang('Dihapus', b); } });
    f.addEventListener('submit', e => {
      const d = new FormData(f), x = { ...v };
      for (const b of bagian) {
        const s = d.get(b.n);
        if (b.t === 'teks' || b.t === 'area') x[b.n] = b.t === 'teks' ? s.trim() : s;
        else if (b.t === 'warna') { if (s !== null) x[b.n] = WARNA[+s]; }
        else if (b.t === 'tanggal') x[b.n] = s || null;
        else if (b.t === 'jam') x[b.n] = s ? s.slice(0, 16) + ':00' : null;
        else if (b.t === 'angka') x[b.n] = Math.max(b.min || 0, Math.round(+s || 0));
        else if (b.t === 'pilih') x[b.n] = b.teks ? s : +s || null;
      }
      const salah = simpan(x, d, f);
      if (typeof salah === 'string') { e.preventDefault(); lembar.querySelector('.salah').textContent = salah; } else gambar();
    });
    return f;
  }
  const oAkun = kos => [['', kos], ...semua('accounts').map(a => [a.id, a.name])], oProyek = p => [['', 'Tanpa proyek'], ...semua('projects').filter(x => !x.closed || x.id === p).map(x => [x.id, x.name])];

  // ---------- Isian tiap jenis
  const F = {
    proyek(p) {
      const baru = !p; p ||= { id: nomor(), name: '', note: '', date: null, color: WARNA[0], closed: false, target: 0, start: 0, account: null, since: null };
      const f = formulir(baru ? 'Proyek baru' : 'Ubah proyek', [{ n: 'name', t: 'teks', l: 'Nama proyek', wajib: 1 }, { n: 'note', t: 'area', l: 'Catatan', r: 3 }, { n: 'date', t: 'tanggal', l: 'Tanggal' }, { n: 'target', t: 'angka', l: 'Target', x: 'min="0" inputmode="numeric" placeholder="misalnya 100 video"' }, { n: 'account', t: 'pilih', l: 'Dihitung dari', o: oAkun('Tekan + sendiri') }, { n: 'since', t: 'tanggal', l: 'Sejak' }, { n: 'start', t: 'angka', l: 'Sudah jadi', x: 'min="0" inputmode="numeric"' }, ...(baru ? [] : [{ n: 'closed', t: 'pilih', teks: 1, l: 'Status', o: [['false', 'Berjalan'], ['true', 'Ditutup']] }]), { n: 'color', t: 'warna' }], p,
        x => { taruh('projects', { ...x, closed: String(x.closed) === 'true' }); }, baru ? null : () => {
          for (const m of semua('memos')) if (m.project === p.id) tulis('memos/' + m.id, null);
          for (const n of ['tasks', 'waits']) for (const t of semua(n)) if (t.project === p.id) taruh(n, { ...t, project: null });
          tulis('projects/' + p.id, null); K.ke('proyek');
        });
      const e = f.elements, lihat = () => { const ada = +e.target.value > 0; for (const n of ['account', 'start']) f.querySelector(`[data-b="${n}"]`).hidden = !ada; f.querySelector('[data-b="since"]').hidden = !ada || !e.account.value; };
      f.addEventListener('input', lihat); lihat();
    },
    memo(m, proyek) {
      const baru = !m; m ||= { id: nomor(), project: proyek, title: '', text: '', at: null };
      formulir(baru ? 'Catatan baru' : 'Ubah catatan', [{ n: 'title', t: 'teks', l: 'Judul (boleh kosong)' }, { n: 'text', t: 'area', l: 'Tulis catatannya di sini', r: 10 }], m, x => { if (!x.title && !x.text.trim()) return 'Isinya masih kosong.'; taruh('memos', { ...x, at: kini() }); }, baru ? null : () => tulis('memos/' + m.id, null));
    },
    nunggu(w) {
      const baru = !w; w ||= { id: nomor(), who: '', what: '', due: I.geser(kini(), 3), project: null, asked: 0, done: null };
      formulir(baru ? 'Nunggu orang' : 'Ubah yang ditunggu', [{ n: 'who', t: 'teks', l: 'Nunggu siapa?' }, { n: 'what', t: 'teks', l: 'Nunggu apa?', wajib: 1 }, { n: 'due', t: 'tanggal', l: 'Tagih' }, { n: 'project', t: 'pilih', l: 'Proyek', o: oProyek(w.project) }], w, x => { taruh('waits', x); }, baru ? null : () => tulis('waits/' + w.id, null));
    },
    konten(c, awal = {}) {
      const baru = !c; c ||= { id: nomor(), title: '', hook: '', script: '', account: P.akun, stage: 0, due: null, posted: null, ig: null, tt: null, ...awal };
      const v = { ...c, _ig: c.ig == null ? '' : I.titik(c.ig), _tt: c.tt == null ? '' : I.titik(c.tt), _yt: c.yt == null ? '' : I.titik(c.yt) };
      const f = formulir(baru ? 'Konten baru' : 'Ubah konten', [{ n: 'title', t: 'teks', l: 'Judul konten', wajib: 1 }, { n: 'hook', t: 'teks', l: 'Hook 3 detik pertama' }, { n: 'script', t: 'area', l: 'Naskah atau catatan', r: 5 }, { n: 'account', t: 'pilih', l: 'Akun', o: oAkun('Tanpa akun') }, { n: 'due', t: 'tanggal', l: 'Tenggat' }, { n: 'stage', t: 'pilih', teks: 1, l: 'Tahap', o: I.TAHAP.map((t, i) => [i, t]) }, { n: 'posted', t: 'tanggal', l: 'Tayang' }, { n: '_ig', t: 'x', l: 'View IG', x: 'inputmode="decimal" placeholder="misalnya 12,5rb"' }, { n: '_tt', t: 'x', l: 'View TikTok', x: 'inputmode="decimal" placeholder="misalnya 12,5rb"' }, { n: '_yt', t: 'x', l: 'View YT', x: 'inputmode="decimal" placeholder="misalnya 12,5rb"' }], v,
        (x, d) => {
          x.stage = +x.stage; const ig = I.bacaAngka(d.get('_ig')), tt = I.bacaAngka(d.get('_tt')), yt = I.bacaAngka(d.get('_yt'));
          if (ig === undefined || tt === undefined || yt === undefined) return 'View-nya tidak terbaca. Contoh: 1234 atau 12,5rb.';
          delete x._ig; delete x._tt; delete x._yt; x.ig = ig; x.tt = tt; if (yt != null || c.yt != null) x.yt = yt; x.posted = x.stage === 5 ? x.posted || kini() : null;
          taruh('contents', x);
        }, baru ? null : () => tulis('contents/' + c.id, null));
      const tahap = f.elements.stage, lihat = () => { for (const n of ['posted', '_ig', '_tt', '_yt']) f.querySelector(`[data-b="${n}"]`).hidden = tahap.value !== '5'; f.querySelector('[data-b="due"]').hidden = tahap.value === '5'; };
      tahap.onchange = lihat; lihat();
      if (!baru && c.stage < 5 && semua('socials').length) { const b = document.createElement('button'); b.type = 'button'; b.className = 'tombol'; b.textContent = 'Jadwalkan posting'; f.querySelector('.salah').before(b); b.onclick = () => { lembar.close(); F.kirim(null, { title: c.title, caption: '', content: c.id, account: c.account }); }; }
    },
    ide(i) {
      const baru = !i; i ||= { id: nomor(), topic: '', text: '', hook: '', account: P.akun, used: [] };
      const t = [...new Set(semua('ideas').map(x => x.topic.trim()).filter(Boolean))].sort();
      formulir(baru ? 'Ide baru' : 'Ubah ide', [{ n: 'text', t: 'teks', l: 'Idenya, atau angle-nya', wajib: 1 }, { n: 'hook', t: 'teks', l: 'Hook (boleh kosong)' }, { n: 'topic', t: 'teks', l: 'Topik, misalnya Tips pemula', x: 'list="topik"' }, { t: 'bebas', html: `<datalist id="topik">${t.map(x => `<option value="${h(x)}">`).join('')}</datalist>` }, { n: 'account', t: 'pilih', l: 'Akun', o: oAkun('Semua akun') }], i, x => { taruh('ideas', x); }, baru ? null : () => tulis('ideas/' + i.id, null));
    },
    kirim(p, awal = {}) {
      const baru = !p, d = P.hari || kini(); let at = (d > kini() ? d : kini()) + 'T19:00:00'; if (at < I.jam(new Date())) at = I.geser(kini(), 1) + 'T19:00:00';
      p ||= { id: nomor(), title: awal.title || '', caption: awal.caption || '', files: [], at, targets: semua('socials').filter(s => awal.account && s.account === awal.account).map(s => ({ social: s.id, caption: '', done: null })), content: awal.content || null };
      const tuju = semua('accounts').map(a => [a, semua('socials').filter(s => s.account === a.id)]).filter(x => x[1].length);
      const html = `<fieldset><legend>Posting ke</legend>${tuju.map(([a, v]) => `<div class="akun"><span>${h(a.name)}</span>${v.map(s => `<label class="pil"><input type="checkbox" name="ke" value="${s.id}" ${p.targets.some(t => t.social === s.id) ? 'checked' : ''}><i>${I.situs(s.site).nama}</i></label>`).join('')}</div>`).join('') || '<p class="sub">Belum ada akun yang login di laptop.</p>'}</fieldset>${p.files.length ? `<p class="sub">Berkas di laptop: ${h(p.files.map(f => f.split(/[\\/]/).pop()).join(', '))}</p>` : ''}`;
      formulir(baru ? 'Jadwalkan posting' : 'Ubah jadwal', [{ n: 'title', t: 'teks', l: 'Judul (boleh kosong)' }, { n: 'caption', t: 'area', l: 'Caption', r: 5 }, { n: 'at', t: 'jam', l: 'Waktu' }, { t: 'bebas', html }], p, (x, f) => {
        const ke = f.getAll('ke').map(Number); if (!ke.length) return 'Pilih dulu mau posting ke mana.';
        if (!x.at) return 'Isi dulu waktunya.';
        if (!x.title && !x.caption.trim() && !x.files.length) return 'Isi judul atau caption dulu.';
        taruh('posts', { ...x, targets: ke.map(s => p.targets.find(t => t.social === s) || { social: s, caption: '', done: null }) }); P.hari = x.at.slice(0, 10); P.kal = null;
      }, baru ? null : () => tulis('posts/' + p.id, null));
    },
    akun(a) { const baru = !a; a ||= { id: nomor(), name: '', color: WARNA[0] }; formulir(baru ? 'Akun baru' : 'Ubah akun', [{ n: 'name', t: 'teks', l: 'Nama', wajib: 1 }, { n: 'color', t: 'warna' }], a, x => { taruh('accounts', x); }); },
    kategori(c) { const baru = !c; c ||= { id: nomor(), name: '', color: WARNA[0] }; formulir(baru ? 'Kategori baru' : 'Ubah kategori', [{ n: 'name', t: 'teks', l: 'Nama', wajib: 1 }, { n: 'color', t: 'warna' }], c, x => { taruh('cats', x); }, baru ? null : () => { for (const t of semua('tasks')) if (t.cat === c.id) taruh('tasks', { ...t, cat: null }); tulis('cats/' + c.id, null); }); },
    tautan(jenis, p) {
      const baru = !p, s = jenis === 'sheets'; p ||= { id: nomor(), title: '', url: '' };
      formulir(s ? 'Google Sheets' : 'Sesi Claude', [{ n: 'title', t: 'teks', l: 'Nama', wajib: 1 }, { n: 'url', t: 'teks', l: s ? 'Link docs.google.com/spreadsheets/...' : 'Link claude.ai/chat/...', wajib: 1, x: 'inputmode="url" autocapitalize="off"' }], p, x => { if (!sah(jenis, x.url)) return s ? 'Linknya harus link Google Sheets.' : 'Linknya harus dari claude.ai.'; taruh(jenis, x); }, baru ? null : () => tulis(`${jenis}/${p.id}`, null));
    },
    kegiatan(r) {
      const baru = !r; r ||= { id: nomor(), name: '', note: '', kind: 'Free', color: WARNA[semua('routines').length % 9], goal: 1, start: 0, log: {}, mins: 0, account: null, since: null };
      formulir(baru ? 'Kegiatan baru' : 'Ubah kegiatan', [{ n: 'name', t: 'teks', l: 'Nama kegiatan, misalnya Belajar', wajib: 1 }, { n: 'color', t: 'warna' }], r, x => { taruh('routines', x); }, baru ? null : () => { if (K.run()?.tag === r.id) tulis('misc/run', { run: null }); tulis('routines/' + r.id, null); });
    },
    sesi(s) {
      const baru = !s, v = semua('routines'); s ||= { id: nomor(), tag: v[0]?.id, at: I.jam(new Date(Date.now() - 36e5)), secs: 3600, note: '' };
      formulir(baru ? 'Catat manual' : 'Ubah catatan jam', [{ n: 'tag', t: 'pilih', l: 'Kegiatan', o: v.map(r => [r.id, r.name]) }, { n: 'at', t: 'jam', l: 'Mulai' }, { n: '_m', t: 'angka', l: 'Menit', min: 1, x: 'min="1" max="1440" inputmode="numeric"' }, { n: 'note', t: 'teks', l: 'Catatan (boleh kosong)' }], { ...s, _m: Math.round(s.secs / 60) }, x => {
        if (!x.tag) return 'Pilih kegiatannya dulu.'; if (!x.at) return 'Isi dulu jam mulainya.';
        const m = Math.min(1440, x._m); delete x._m; taruh('stints', { ...x, secs: m === Math.round(s.secs / 60) ? s.secs : m * 60 });
      }, baru ? null : () => tulis('stints/' + s.id, null));
    },
  };
  const sah = (j, u) => { try { const x = new URL(u); return x.protocol === 'https:' && (j === 'sheets' ? x.hostname === 'docs.google.com' && x.pathname.startsWith('/spreadsheets/') : x.hostname === 'claude.ai'); } catch { return false; } };

  // ---------- Baris bersama
  const capai = p => (p.start || 0) + (p.account ? semua('contents').filter(c => c.stage === 5 && c.account === p.account && (!p.since || (c.posted && c.posted >= p.since))).length : 0);
  const maju = p => { if (p.target > 0) return [capai(p), p.target]; return tugasnya(p); };
  const tugasnya = p => { const t = semua('tasks').filter(x => x.project === p.id); return [t.filter(x => x.done).length, t.length]; };
  const sisaHari = d => { const n = I.selisih(d, kini()); return n === 0 ? 'hari ini' : n === 1 ? 'besok' : n > 0 ? `${n} hari lagi` : `lewat ${-n} hari`; };
  const kartuProyek = p => { const [a, b] = maju(p), t = p.date; return `<button class="kartu" data-a="buka-proyek" data-id="${p.id}" style="--w:${warna(p.color)}"><span class="lencana" style="background:${warna(p.color)};margin:0">${ikon('bendera')}</span><span class="badan"><b>${h(p.name)}</b><small class="${t && t < kini() && !p.closed ? 'telat' : ''}">${t ? h(sisaHari(t)) : 'Tanpa tanggal'} · ${p.target > 0 ? `${a} dari ${b}` : b ? `${a} dari ${b} tugas` : 'belum ada tugas'}</small>${batang(a, b, warna(p.color))}</span></button>`; };
  const barisNunggu = w => `<div class="baris ${w.done ? 'lewat' : ''}"><button class="cek ${w.done ? 'on' : ''}" data-a="${w.done ? 'nunggu-lagi' : 'tunggu-beres'}" data-id="${w.id}" aria-label="${w.done ? 'Buka lagi' : 'Beres'}: ${h(w.what)}"><span>${ikon('cek')}</span></button><button class="isi" data-a="ubah-nunggu" data-id="${w.id}"><span><b>${h(w.what)}</b><small>${h([w.who, satu('projects', w.project)?.name, w.asked && `ditagih ${w.asked}x`].filter(Boolean).join(' · '))}</small></span>${kapan(w.done || w.due)}</button>${w.done ? '' : `<button class="tombol kecil" data-a="tagih" data-id="${w.id}">Ditagih</button>`}</div>`;
  const barisKirim = p => { const x = p.at || '', d = x.slice(0, 10), n = p.targets.filter(t => t.done).length, beres = selesaiKirim(p); return `<div class="baris"><span class="lencana" style="background:${beres ? '#28a750' : '#ff4558'}">${ikon(beres ? 'cek' : 'kirim')}</span><button class="isi" data-a="kirim" data-id="${p.id}"><span><b>${h(judulKirim(p))}</b><small>${h([...new Set(p.targets.map(t => namaAkun(satu('socials', t.social)?.account)).filter(Boolean))].join(', '))}${p.targets.length > 1 ? ` · ${n} dari ${p.targets.length} tayang` : ''}</small></span><em class="${!beres && x && x < I.jam(new Date()) ? 'telat' : ''}">${d ? `${h(I.dekat(d, kini()))}, ${x.slice(11, 16).replace(':', '.')}` : ''}</em></button></div>`; };
  const pasAkun = c => !P.akun || c.account === P.akun;
  const pasKirim = p => !P.akun || p.targets.some(t => satu('socials', t.social)?.account === P.akun);
  const tayang = (a, b) => semua('contents').filter(c => c.stage === 5 && pasAkun(c) && c.posted && c.posted >= a && c.posted < b).sort((x, y) => x.posted < y.posted ? 1 : x.posted > y.posted ? -1 : y.id - x.id);
  function teksLaporan() {
    const [r] = P.lap, d = hariP('lap'), v = tayang(...I.rentang(r, d)), sum = x => x.reduce((n, c) => n + I.view(c), 0), re = I.reaksi(v);
    let s = `Laporan konten ${I.namaRentang(r, d, kini())}\n\nKonten tayang: ${v.length}\nTotal view: ${I.titik(sum(v))}\n${re ? `Like: ${I.titik(re.suka)}\nKomentar: ${I.titik(re.komentar)}\n${re.persen ? `Interaksi: ${re.persen} dari view\n` : ''}` : ''}`;
    for (const a of [...semua('accounts'), { id: null, name: 'Tanpa akun' }]) { const x = v.filter(c => (satu('accounts', c.account) ? c.account : null) === a.id); if (!x.length) continue; s += `\n${a.name}: ${x.length} konten, ${I.titik(sum(x))} view\n` + x.map(c => { const q = I.reaksi([c]); return `- ${c.title} (${I.dekat(c.posted, kini())}): ${I.terisi(c) ? `${I.titik(I.view(c))} view${q ? `, ${I.titik(q.suka)} like, ${I.titik(q.komentar)} komentar` : ''}` : 'view belum diisi'}\n`; }).join(''); }
    return s;
  }
  function hasilIde() {
    const q = P.cari.trim().toLowerCase(), v = semua('ideas').filter(i => pasAkun(i) && (!q || [i.text, i.hook, i.topic].some(s => s.toLowerCase().includes(q)))), g = new Map();
    if (!v.length) return kosong(semua('ideas').length ? 'Tidak ada yang cocok' : 'Belum ada ide', 'Tekan + untuk menambahkan. Kelompokkan per topik.');
    for (const i of v) { const k = i.topic.trim().toLowerCase(); if (!g.has(k)) g.set(k, []); g.get(k).push(i); }
    return [...g].sort(([a], [b]) => !a - !b || (a < b ? -1 : 1)).map(([k, x]) => { const baru = x.filter(i => !i.used.length).length; x.sort((a, b) => { const p = a.used.at(-1) || '', r = b.used.at(-1) || ''; return p < r ? -1 : p > r ? 1 : b.id - a.id; }); return grup(`${k ? h(x[0].topic.trim()) : 'Tanpa topik'} · ${baru} belum dipakai`, x, i => `<div class="baris polos"><button class="isi" data-a="ubah-ide" data-id="${i.id}"><span><b>${h(i.text)}</b><small>${h([namaAkun(i.account), i.hook && `Hook: ${i.hook}`, i.used.length ? `dipakai ${i.used.length}x, terakhir ${I.dekat(i.used.at(-1), kini())}` : 'belum dipakai'].filter(Boolean).join(' · '))}</small></span></button><button class="tombol kecil biru" data-a="pakai-ide" data-id="${i.id}">Jadikan konten</button></div>`, baru ? '' : 'telat'); }).join('');
  }

  // ---------- Halaman
  const H = {
    menu: () => kepala('Menu', '') + MENU.map(([t, v]) => `${t ? `<h2 class="redup">${t}</h2>` : ''}<div class="grup">${v.map(([p, g, l, w]) => { const n = jumlah(p); return `<button class="baris pilihan" data-a="ke" data-p="${p}"><span class="lencana" style="background:${w}">${ikon(g)}</span><span class="isi"><span><b>${l}</b></span>${n ? `<em>${n}</em>` : ''}<i class="panah">${ikon('kanan')}</i></span></button>`; }).join('')}</div>`).join(''),
    proyek() { const v = semua('projects'), a = v.filter(p => !p.closed).sort((x, y) => (x.date || '9') < (y.date || '9') ? -1 : 1), b = v.filter(p => p.closed); return kepala('Proyek', a.length ? `${a.length} berjalan` : '', 'menu') + (a.length ? `<div class="tumpuk">${a.map(kartuProyek).join('')}</div>` : kosong('Belum ada proyek', 'Tekan + untuk membuat proyek dengan tanggal target.')) + (b.length ? `<h2 class="redup"><button data-a="lihat-tutup">Sudah ditutup (${b.length}) ${P.tutup ? '▾' : '▸'}</button></h2>${P.tutup ? `<div class="tumpuk">${b.map(kartuProyek).join('')}</div>` : ''}` : ''); },
    satuproyek(id) {
      const p = satu('projects', id); if (!p) return H.proyek();
      const [a, b] = tugasnya(p), n = capai(p), t = semua('tasks').filter(x => x.project === id), bk = t.filter(x => !x.done).sort((x, y) => (x.due || '9') < (y.due || '9') ? -1 : 1), sl = t.filter(x => x.done).sort((x, y) => x.done < y.done ? 1 : -1), m = semua('memos').filter(x => x.project === id).sort((x, y) => (x.at || '') < (y.at || '') ? 1 : (x.at || '') > (y.at || '') ? -1 : y.id - x.id), w = semua('waits').filter(x => x.project === id && !x.done);
      return kepala(p.name, p.date ? `${I.panjang(p.date)} · ${sisaHari(p.date)}` : '', 'proyek', ['ubah-proyek', 'pensil', 'Ubah proyek', id]) + (p.target > 0 ? `<div class="kotak target"><div><b class="besar">${n} / ${p.target}</b><small>${n >= p.target ? 'Tercapai!' : `${p.target - n} lagi`}${p.account && n < p.target ? `, bertambah sendiri dari konten ${h(namaAkun(p.account) || '')}` : ''}</small></div>${p.account ? '' : `<span>${p.start > 0 ? `<button class="tombol kecil" data-a="target" data-n="-1" data-id="${p.id}" aria-label="Kurangi satu">-</button>` : ''}<button class="tombol kecil biru" data-a="target" data-n="1" data-id="${p.id}">Tambah satu</button></span>`}${batang(Math.min(n, p.target), p.target, warna(p.color))}</div>` : '') + (b ? `<div class="kemajuan">${batang(a, b, warna(p.color))}<small>${a} dari ${b} selesai</small></div>` : '') + (p.note ? `<p class="keterangan">${h(p.note)}</p>` : '')
        + pilih([['tugas', `Tugas (${bk.length})`], ['memo', `Catatan (${m.length})`]], P.bab, 'bab', 'Isi proyek')
        + (P.bab === 'memo' ? (m.length ? `<div class="tumpuk" style="margin-top:14px">${m.map(x => `<button class="catatan" data-a="ubah-memo" data-id="${x.id}">${x.title.trim() ? `<b>${h(x.title)}</b>` : ''}<p>${h(x.text.trim())}</p>${x.at ? `<small>${h(I.dekat(x.at, kini()))}</small>` : ''}</button>`).join('')}</div>` : `<div style="margin-top:14px">${kosong('Belum ada catatan', 'Simpan hasil rapat, link, atau hal penting proyek ini.')}</div>`)
          : (bk.length ? grup('Belum selesai', bk, barisTugas) : `<div style="margin-top:14px">${kosong('Tidak ada tugas tersisa', 'Tekan + untuk menambahkan ke proyek ini.')}</div>`) + grup('Ditunggu dari orang', w, barisNunggu) + grup('Selesai', sl.slice(0, 50), barisTugas, 'redup'));
    },
    nunggu() { const t = kini(), v = semua('waits').filter(w => !w.done).sort((a, b) => (a.due || '9') < (b.due || '9') ? -1 : 1), d = semua('waits').filter(w => w.done).sort((a, b) => a.done < b.done ? 1 : -1).slice(0, 20); return kepala('Nunggu orang', 'Hal yang bolanya lagi di orang lain.', 'menu') + (v.length ? '' : kosong('Tidak ada yang ditunggu', 'Tekan + lalu catat siapa, apa, dan kapan ditagih.')) + grup('Waktunya ditagih', v.filter(w => w.due && w.due <= t), barisNunggu, 'telat') + grup('Masih ditunggu', v.filter(w => !w.due || w.due > t), barisNunggu) + grup('Sudah beres', d, barisNunggu, 'redup'); },
    papan() {
      const v = semua('contents').filter(pasAkun);
      return kepala('Papan konten', 'Geser ke samping untuk tahap lain.', 'menu', ['ke', 'grafik', 'Laporan konten', null, 'laporan']) + saringAkun() + `<div class="papan" data-gulir="papan">${I.TAHAP.map((t, s) => {
        const x = v.filter(c => c.stage === s).sort((a, b) => s === 5 ? ((a.posted || '') < (b.posted || '') ? 1 : -1) : ((a.due || '9') < (b.due || '9') ? -1 : (a.due || '9') > (b.due || '9') ? 1 : a.id - b.id));
        return `<section><header><b>${t}</b><span>${x.length}</span></header>${x.slice(0, 60).map(c => { const a = satu('accounts', c.account); return `<article><button data-a="ubah-konten" data-id="${c.id}"><b>${h(c.title || '(tanpa judul)')}</b><small>${a ? `<i style="background:${warna(a.color)}"></i>${h(a.name)}` : 'Tanpa akun'}${s === 5 && I.terisi(c) ? ` · ${I.singkat(I.view(c))} view` : ''}</small>${kapan(s === 5 ? c.posted : c.due)}</button>${s < 5 ? `<button class="lanjut" data-a="tahap" data-id="${c.id}" data-n="${s + 1}" aria-label="Pindah ke ${I.TAHAP[s + 1]}: ${h(c.title)}">${I.TAHAP[s + 1]} ${ikon('kanan')}</button>` : ''}</article>`; }).join('') || '<p>Kosong</p>'}</section>`;
      }).join('')}</div>`;
    },
    laporan() {
      const t = kini(), [r] = P.lap, d = hariP('lap'), v = tayang(...I.rentang(r, d)), total = v.reduce((n, c) => n + I.view(c), 0), isi = v.filter(I.terisi), top = isi.reduce((a, c) => !a || I.view(c) > I.view(a) ? c : a, null), re = I.reaksi(v), at = K.S().rec['misc/atur']?.views_at;
      const per = [...semua('accounts'), { id: null, name: 'Tanpa akun' }].map(a => { const x = v.filter(c => (satu('accounts', c.account) ? c.account : null) === a.id); return [a, x.length, x.reduce((n, c) => n + I.view(c), 0)]; }).filter(x => x[1]).sort((a, b) => b[2] - a[2]), max = Math.max(...per.map(x => x[2]), 1);
      const angka = (n, l, w, g) => `<div style="--w:${w}"><span class="lencana" style="background:${w};margin:0">${ikon(g)}</span><b>${n}</b><small>${h(l)}</small></div>`;
      return kepala('Laporan konten', at ? `View terakhir diambil ${I.dekat(at.slice(0, 10), t).toLowerCase()}, ${at.slice(11, 16).replace(':', '.')}.` : 'View diambil dari Kerjain di laptop.', 'menu', ['salin-laporan', 'salin', 'Salin laporan']) + saringAkun()
        + pilih([['minggu', 'Minggu'], ['bulan', 'Bulan'], ['tahun', 'Tahun']], r, 'lap-r', 'Rentang') + langkah('lap', 'lap-g')
        + `<div class="angka">${angka(v.length, 'tayang', '#af52de', 'video')}${angka(I.singkat(total), 'total view', '#0071f0', 'mata')}${angka(isi.length ? I.singkat(Math.round(total / isi.length)) : '-', 'rata-rata', '#28a750', 'grafik')}${angka(top ? I.singkat(I.view(top)) : '-', top ? top.title : 'paling ramai', '#ff9500', 'bintang')}</div>`
        + (re ? `<div class="reaksi"><span><i style="display:grid;color:#ff456e">${ikon('hati')}</i><b>${I.singkat(re.suka)}</b> like</span><span><i style="display:grid;color:var(--biru)">${ikon('komentar')}</i><b>${I.singkat(re.komentar)}</b> komentar</span>${re.persen ? `<span><i style="display:grid;color:var(--bintang)">${ikon('petir')}</i><b>${re.persen}</b> interaksi</span>` : ''}</div>` : '')
        + (per.length ? `<h2>Per akun</h2><div class="kotak">${per.map(([a, n, s]) => `<div class="peran"><span>${h(a.name)}</span><small>${n} konten</small><b>${I.singkat(s)}</b>${batang(s, max, warna(a.color))}</div>`).join('')}</div>` : '')
        + `<h2>View 6 bulan terakhir</h2><div class="kotak">${kolom(I.enamBulan(t).map(m => { const x = tayang(m, I.bulanIni(m, 1)), s = x.reduce((n, c) => n + I.view(c), 0), b = I.BULAN[+m.slice(5, 7) - 1]; return [b.slice(0, 3), s, `${b}: ${x.length} konten, ${I.titik(s)} view`]; }))}</div>`
        + (v.length ? grup('Konten tayang', v, c => { const q = I.reaksi([c]); return `<div class="baris polos"><button class="isi" data-a="ubah-konten" data-id="${c.id}"><span><b>${h(c.title)}</b><small>${h([I.dekat(c.posted, t), namaAkun(c.account)].filter(Boolean).join(' · '))}</small><small>${I.terisi(c) ? [c.ig != null && `IG ${I.singkat(c.ig)}`, c.tt != null && `TikTok ${I.singkat(c.tt)}`, c.yt != null && `YT ${I.singkat(c.yt)}`, q && `${I.singkat(q.suka)} like`, q && `${I.singkat(q.komentar)} komentar`].filter(Boolean).join(' · ') : 'view belum diisi'}</small></span><em>${I.terisi(c) ? I.singkat(I.view(c)) : ''}</em></button></div>`; }) : `<h2>Konten tayang</h2>${kosong('Belum ada konten tayang di sini', 'Tekan Ambil view di laptop, atau + untuk mencatat sendiri.')}`);
    },
    ide: () => kepala('Bank ide', 'Yang sudah dipakai turun ke bawah.', 'menu') + `<input class="cari" type="search" data-fokus="cari" value="${h(P.cari)}" placeholder="Cari ide atau hook" aria-label="Cari ide">` + saringAkun() + `<div id="hasil">${hasilIde()}</div>`,
    jadwal() {
      const t = kini(), v = semua('posts').filter(pasKirim).sort((a, b) => (a.at || '') < (b.at || '') ? -1 : 1), k = kepala('Jadwal posting', '', 'menu') + pilih([['0', 'Kalender'], ['1', 'Daftar']], P.daftar ? '1' : '0', 'jadwal-r', 'Tampilan') + saringAkun();
      if (P.daftar) { const s = I.jam(new Date()), w = v.filter(p => !selesaiKirim(p)), d = v.filter(selesaiKirim).reverse().slice(0, 30); return k + (w.length ? '' : kosong('Belum ada posting terjadwal', 'Tekan + untuk menjadwalkan.')) + grup('Waktunya posting', w.filter(p => p.at && p.at < s), barisKirim, 'telat') + grup('Terjadwal', w.filter(p => !p.at || p.at >= s), barisKirim) + grup('Sudah tayang', d, barisKirim, 'redup'); }
      const hr = P.hari || t, m = P.kal || hr.slice(0, 8) + '01', a = I.senin(m), n = Math.ceil(I.selisih(I.bulanIni(m, 1), a) / 7) * 7, x = v.filter(p => p.at?.slice(0, 10) === hr);
      return k + `<div class="langkah"><button data-a="kal" data-n="-1" aria-label="Bulan sebelumnya">${ikon('kiri')}</button><b>${I.BULAN[+m.slice(5, 7) - 1]} ${m.slice(0, 4)}</b><button data-a="kal" data-n="1" aria-label="Bulan berikutnya">${ikon('kanan')}</button></div><div class="kalender">${I.HARI.map(d => `<small>${d.slice(0, 3)}</small>`).join('')}${[...Array(n)].map((_, i) => { const d = I.geser(a, i), p = v.filter(y => y.at?.slice(0, 10) === d); return `<button class="${d.slice(0, 7) === m.slice(0, 7) ? '' : 'luar'} ${d === t ? 'kini' : ''} ${d === hr ? 'on' : ''}" data-a="hari-kal" data-d="${d}" aria-label="${h(I.panjang(d))}${p.length ? `, ${p.length} posting` : ''}">${I.tanggal(d)}<span>${p.slice(0, 3).map(y => `<i class="${selesaiKirim(y) ? 'ok' : d < t ? 'telat' : ''}"></i>`).join('')}</span></button>`; }).join('')}</div>` + (x.length ? grup(h(I.panjang(hr)), x, barisKirim) : `<h2>${h(I.panjang(hr))}</h2>${kosong('Tidak ada posting', 'Tekan + untuk menjadwalkan di hari ini.')}`);
    },
    akun: () => kepala('Akun', 'Buka di aplikasi sosmed di HP-mu.', 'menu') + (semua('accounts').map(a => { const s = semua('socials').filter(x => x.account === a.id); return `<div class="catatan"><div class="judulakun"><span class="huruf" style="background:${warna(a.color)}">${h(a.name.trim()[0]?.toUpperCase() || '?')}</span><b>${h(a.name)}</b><button class="tombol kecil" data-a="ubah-akun" data-id="${a.id}">Ubah</button></div>${s.length ? `<div class="tautan2">${s.map(x => { const u = (x.user || '').replace(/^@/, ''), w = I.situs(x.site); return `<a href="${h(w.profil(u))}" target="_blank" rel="noopener"><i style="display:grid;color:${w.warna}">${ikon(w.k)}</i><b>${w.nama}</b><small style="grid-column:2">${u ? '@' + h(u) : 'buka'}</small></a>`; }).join('')}</div>` : '<small>Belum login di laptop</small>'}</div>`; }).join('') || kosong('Belum ada akun', 'Tekan + untuk menambah nama akunnya. Loginnya dari laptop.')),
    sheet: () => daftarTautan('sheets', 'Sheet', 'File Google Sheets yang disematkan.', 'tabel', '#18965a'),
    claude: () => daftarTautan('pins', 'Claude', 'Sesi yang disematkan, terbuka di aplikasi Claude.', 'obrolan', '#cc7052'),
    rekap() {
      const t = kini(), [r] = P.rek, d = hariP('rek'), [a, b] = I.rentang(r, d), v = semua('stints').filter(s => s.at && s.at.slice(0, 10) >= a && s.at.slice(0, 10) < b).sort((x, y) => x.at < y.at ? 1 : -1), total = v.reduce((n, s) => n + s.secs, 0), per = new Map();
      for (const s of v) { const k = satu('routines', s.tag) ? s.tag : 0; per.set(k, (per.get(k) || 0) + s.secs); }
      const u = [...per].sort((x, y) => y[1] - x[1]), jml = (x, y) => semua('stints').reduce((n, s) => n + (s.at && s.at.slice(0, 10) >= x && s.at.slice(0, 10) < y ? s.secs : 0), 0), nm = i => satu('routines', i)?.name || 'Lainnya', wr = i => warna(satu('routines', i)?.color);
      const btg = r === 'tahun' ? [...Array(12)].map((_, i) => { const m = I.bulanIni(a, i), s = jml(m, I.bulanIni(m, 1)); return [I.BULAN[i][0], s, `${I.BULAN[i]}: ${I.lama(s)}`]; }) : r === 'hari' ? [...Array(24)].map((_, i) => { const s = v.filter(x => +x.at.slice(11, 13) === i).reduce((n, x) => n + x.secs, 0); return [i % 6 ? '' : String(i).padStart(2, '0'), s, `Jam ${i}: ${I.lama(s)}`]; }) : [...Array(I.selisih(b, a))].map((_, i) => { const x = I.geser(a, i), s = jml(x, I.geser(x, 1)); return [r === 'minggu' ? I.HARI[i].slice(0, 3) : i === 0 || (i + 1) % 5 === 0 ? String(i + 1) : '', s, `${I.panjang(x)}: ${I.lama(s)}`]; });
      return kepala('Rekap jam', '', 'menu') + pilih([['hari', 'Hari'], ['minggu', 'Minggu'], ['bulan', 'Bulan'], ['tahun', 'Tahun']], r, 'rek-r', 'Rentang') + langkah('rek', 'rek-g')
        + (v.length ? `<div class="kotak"><b class="besar">${I.lama(total)}</b>${u.map(([i, s]) => `<div class="peran"><span>${h(nm(i))}</span><b>${I.lama(s)}</b>${batang(s, u[0][1], wr(i))}</div>`).join('')}</div><div class="kotak" style="margin-top:10px">${kolom(btg)}</div>` + grup('Riwayat', v.slice(0, 80), s => `<div class="baris"><span class="lencana" style="background:${wr(s.tag)}">${ikon('timer')}</span><button class="isi" data-a="ubah-sesi" data-id="${s.id}"><span><b>${h(nm(s.tag))}</b><small>${h(I.dekat(s.at.slice(0, 10), t))}, ${s.at.slice(11, 16).replace(':', '.')}${s.note ? ` · ${h(s.note)}` : ''}</small></span><em>${I.lama(s.secs)}</em></button></div>`) : kosong('Belum ada catatan di sini', 'Tiap timer yang selesai otomatis masuk ke rekap ini. Tekan + untuk mencatat manual.'));
    },
    atur: () => kepala('Pengaturan', '', 'menu') + `<h2>Tampilan</h2>${pilih([['0', 'Terang'], ['1', 'Gelap'], ['2', 'Ikut sistem']], String(K.S().rec['misc/atur']?.theme ?? 2), 'tema', 'Tampilan')}<p class="keterangan" style="margin-bottom:0">Sama untuk laptop dan HP.</p><h2>Kategori tugas</h2><div class="grup">${semua('cats').map(c => `<button class="baris pilihan" data-a="ubah-kategori" data-id="${c.id}"><span class="cek"><i class="titik" style="background:${warna(c.color)}"></i></span><span class="isi"><span><b>${h(c.name)}</b></span><i class="panah">${ikon('kanan')}</i></span></button>`).join('')}</div>${tambahan('+ Kategori baru', 'kategori-baru')}<h2>Sambungan</h2><div class="grup"><button class="baris pilihan polos" data-a="setelan"><span class="isi"><span><b>Sinkron dengan laptop</b><small>${{ ok: 'Tersambung', putus: 'Sedang offline', kunci: 'Perlu disambungkan ulang' }[K.keadaan()]}</small></span><i class="panah">${ikon('kanan')}</i></span></button></div><p class="keterangan">Login akun, Ambil view, dan pengingat jam diatur dari laptop.</p>`,
  };
  const daftarTautan = (j, t, s, g, w) => { const v = semua(j); return kepala(t, s, 'menu') + (v.length ? `<div class="grup">${v.map(p => `<div class="baris"><span class="lencana" style="background:${w}">${ikon(g)}</span>${sah(j, p.url) ? `<a class="isi" href="${h(p.url)}" target="_blank" rel="noopener"><span><b>${h(p.title || t)}</b></span></a>` : `<span class="isi"><span><b>${h(p.title || t)}</b></span></span>`}<button class="tombol kecil" data-a="ubah-tautan" data-j="${j}" data-id="${p.id}">Ubah</button></div>`).join('')}</div>` : kosong('Belum ada yang disematkan', 'Tekan + lalu tempel linknya, atau sematkan dari laptop.')); };
  const jumlah = p => ({ catatan: () => semua('inbox').length, proyek: () => semua('projects').filter(x => !x.closed).length, nunggu: () => semua('waits').filter(x => !x.done).length, papan: () => semua('contents').filter(x => x.stage < 5).length, jadwal: () => semua('posts').filter(x => !selesaiKirim(x)).length })[p]?.() || 0;

  // ---------- Tombol
  const ubah = (n, f) => e => { const x = satu(n, e.id); if (x) f(x); };
  const A = {
    'buka-proyek': e => { P.bab = 'tugas'; K.ke('satuproyek', e.id); }, 'ubah-proyek': ubah('projects', F.proyek), 'ubah-memo': ubah('memos', F.memo), 'ubah-nunggu': ubah('waits', F.nunggu), 'ubah-konten': ubah('contents', F.konten), 'ubah-ide': ubah('ideas', F.ide), 'ubah-akun': ubah('accounts', F.akun), 'ubah-kategori': ubah('cats', F.kategori), 'ubah-kegiatan': ubah('routines', F.kegiatan), 'ubah-sesi': ubah('stints', F.sesi),
    'ubah-tautan': e => F.tautan(e.j, satu(e.j, e.id)), 'kategori-baru': () => F.kategori(), tema: e => { tulis('misc/atur', { ...K.S().rec['misc/atur'], theme: +e.n }); gambar(); },
    target: e => { const p = satu('projects', e.id); taruh('projects', { ...p, start: Math.max(0, (p.start || 0) + +e.n) }); gambar(); },
    bab: e => { P.bab = e.n; gambar(); }, 'lihat-tutup': () => { P.tutup = !P.tutup; gambar(); }, 'saring-akun': e => { P.akun = e.id || null; gambar(); },
    'nunggu-lagi': e => { taruh('waits', { ...satu('waits', e.id), done: null }); gambar(); },
    tahap: e => { const c = satu('contents', e.id), n = +e.n, b = urung(); if (!c) return; taruh('contents', { ...c, stage: n, posted: n === 5 ? kini() : null }); bilang(n === 5 ? 'Tayang!' : `Pindah ke ${I.TAHAP[n]}`, b); gambar(); },
    'pakai-ide': e => { const i = satu('ideas', e.id), b = urung(); taruh('ideas', { ...i, used: [...i.used, kini()] }); taruh('contents', { id: nomor(), title: i.topic ? `${i.topic}: ${i.text}` : i.text, hook: i.hook, script: '', account: i.account, stage: 0, due: null, posted: null }); bilang('Masuk ke Papan konten', b); gambar(); },
    'lap-r': e => { P.lap = [e.n, null]; gambar(); }, 'lap-g': e => { const d = I.pindah(P.lap[0], hariP('lap'), +e.n); P.lap[1] = d > kini() ? null : d; gambar(); },
    'rek-r': e => { P.rek = [e.n, null]; gambar(); }, 'rek-g': e => { const d = I.pindah(P.rek[0], hariP('rek'), +e.n); P.rek[1] = d > kini() ? null : d; gambar(); },
    'salin-laporan': async () => { try { await navigator.clipboard.writeText(teksLaporan()); bilang('Laporan disalin, tinggal ditempel'); } catch { bilang('Gagal menyalin'); } },
    'jadwal-r': e => { P.daftar = e.n === '1'; gambar(); }, kal: e => { P.kal = I.bulanIni(P.kal || (P.hari || kini()), +e.n); gambar(); }, 'hari-kal': e => { P.hari = e.d; P.kal = null; gambar(); },
    'jadi-ide': e => { const n = satu('inbox', e.id), b = urung(); taruh('ideas', { id: nomor(), topic: '', text: n.text, hook: '', account: null, used: [] }); tulis('inbox/' + e.id, null); bilang('Masuk Bank ide', b); gambar(); },
    'jadi-nunggu': e => { const n = satu('inbox', e.id), w = { id: nomor(), who: '', what: n.text, due: I.geser(kini(), 3), project: null, asked: 0, done: null }; taruh('waits', w); tulis('inbox/' + e.id, null); gambar(); F.nunggu(w); },
  };
  /** Tombol + mengikuti halaman yang sedang dibuka. true = sudah ditangani di sini. */
  function tambah(hal, id) {
    const f = { proyek: () => F.proyek(), satuproyek: () => P.bab === 'memo' ? F.memo(null, id) : false, nunggu: () => F.nunggu(), papan: () => F.konten(), laporan: () => F.konten(null, { stage: 5, posted: kini() }), ide: () => F.ide(), jadwal: () => F.kirim(), akun: () => F.akun(), sheet: () => F.tautan('sheets'), claude: () => F.tautan('pins'), fokus: () => F.kegiatan(), rekap: () => semua('routines').length ? F.sesi() : F.kegiatan(), atur: () => F.kategori() }[hal];
    return f ? f() !== false : false;
  }
  const cari = v => { P.cari = v; const x = document.getElementById('hasil'); if (x) x.innerHTML = hasilIde(); };
  return { H, A, F, tambah, cari };
}
