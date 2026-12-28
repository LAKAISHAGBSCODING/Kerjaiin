import * as I from './inti.js';
import { halaman as lain } from './halaman.js';
import { IKON } from './ikon.js';
import { sinkron, simpan, muat, hapus } from './sinkron.js';

const $ = s => document.querySelector(s), isi = $('#isi'), tab = $('#tab'), lembar = $('#lembar'), pesan = $('#pesan'), kotakTimer = $('#timer');
const h = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]);
const ikon = n => `<svg viewBox="0 0 256 256" fill="currentColor" aria-hidden="true"><path d="${IKON[n]}"/></svg>`;
// Warna turunan yang sama dengan di laptop: `kuat` untuk latar bertulisan putih, `dalam` untuk tulisan berwarna.
const gelap = () => document.documentElement.classList.contains('gelap');
const terang = c => (c[0] * .299 + c[1] * .587 + c[2] * .114) / 255;
const kuat = c => { const l = terang(c), k = l > .42 ? .42 / l : 1; return c.map(x => Math.floor(x * k)); };
const dalam = c => { if (!gelap()) return kuat(c); const l = terang(c), t = l < .62 ? (.62 - l) / (1 - l) : 0; return c.map(x => Math.floor(x + (255 - x) * t)); };
const corak = c => { c ||= [109, 109, 116]; return `--w:rgb(${c.join(' ')});--d:rgb(${dalam(c).join(' ')});--k:rgb(${kuat(c).join(' ')})`; };
const cincin = f => `<svg class="putaran" viewBox="0 0 32 32"><circle cx="16" cy="16" r="14.500"/>${f > 0 ? `<circle cx="16" cy="16" r="14.500" pathLength="100" stroke-dasharray="${Math.min(100, f * 100)} 200"/>` : ''}</svg>`;
function pasangTema() {
  const t = S?.rec['misc/atur']?.theme ?? 2, g = t === 1 || (t === 2 && matchMedia('(prefers-color-scheme: dark)').matches);
  document.documentElement.classList.toggle('gelap', g); try { localStorage.tema = t; } catch {} document.querySelector('meta[name=theme-color]').content = g ? '#161618' : '#f2f2f7';
}
matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => { pasangTema(); if (S?.kode) gambar(); });
const warna = c => c ? `rgb(${c.join(' ')})` : 'var(--redup)';

let S = null, laju, keadaan = 'ok', halaman = 'hari', buatId = null, saring = null, bukaSelesai = false, tunda;
const kini = () => I.tgl(new Date());
const semua = n => { const a = n + '/'; return Object.keys(S.rec).filter(k => k.startsWith(a)).map(k => S.rec[k]).sort((x, y) => x.id - y.id); };
const satu = (n, id) => id == null ? undefined : S.rec[`${n}/${id}`];
const nomor = () => Date.now() * 1000 + Math.floor(Math.random() * 1000);
const simpanNanti = () => { clearTimeout(tunda); tunda = setTimeout(() => simpan(S).catch(() => {}), 150); };
/** Satu-satunya jalan untuk mengubah data: ditandai, disimpan, lalu dikirim. */
function tulis(nama, v) { if (v === null) delete S.rec[nama]; else S.rec[nama] = v; S.kotor[nama] = Date.now(); simpanNanti(); clearTimeout(tulis.t); tulis.t = setTimeout(() => laju?.(), 250); }
const taruh = (n, v) => tulis(`${n}/${v.id}`, v);
const urung = () => { const a = structuredClone(S.rec); return () => { for (const k of new Set([...Object.keys(a), ...Object.keys(S.rec)])) if (JSON.stringify(a[k]) !== JSON.stringify(S.rec[k])) tulis(k, a[k] ?? null); gambar(); }; };
function bilang(t, batal) {
  clearTimeout(bilang.t); pesan.innerHTML = `<span>${h(t)}</span>${batal ? '<button>Urungkan</button>' : ''}`; pesan.classList.add('on');
  if (batal) pesan.querySelector('button').onclick = () => { batal(); pesan.classList.remove('on'); };
  bilang.t = setTimeout(() => pesan.classList.remove('on'), 5000);
}

// ---------- Potongan tampilan
const kepala = (t, s, balik, aksi) => `${balik ? `<button class="kembali" data-a="ke" data-p="${balik}">${ikon('kiri')}${balik === 'menu' ? 'Menu' : 'Proyek'}</button>` : ''}<header class="kepala"><div><h1>${h(t)}</h1>${s ? `<p>${h(s)}</p>` : ''}</div>${aksi ? `<button class="aksi" data-a="${aksi[0]}" ${aksi[3] ? `data-id="${aksi[3]}"` : ''} ${aksi[4] ? `data-p="${aksi[4]}"` : ''} aria-label="${aksi[2]}" title="${aksi[2]}">${ikon(aksi[1])}</button>` : ''}<button class="awan ${keadaan === 'ok' ? '' : keadaan}" data-a="setelan" aria-label="Status sinkron: ${{ ok: 'tersambung', putus: 'offline', kunci: 'perlu disambungkan ulang' }[keadaan]}"><i></i></button></header>`;
const kosong = (a, b) => `<div class="kosong"><b>${a}</b>${b}</div>`;
const kapan = (d, t = kini()) => d ? `<em class="${d < t ? 'telat' : d === t ? 'kini' : ''}">${h(I.dekat(d, t))}</em>` : '';
function barisTugas(t) {
  const c = satu('cats', t.cat), p = satu('projects', t.project), ket = [c?.name, p?.name, t.note?.split('\n')[0], t.repeat !== 'No' && { Daily: 'Tiap hari', Weekly: 'Tiap minggu', Monthly: 'Tiap bulan' }[t.repeat]].filter(Boolean).join(' · ');
  return `<div class="baris ${t.done ? 'lewat' : ''}"><button class="cek ${t.done ? 'on' : ''}" data-a="${t.done ? 'buka-lagi' : 'selesai'}" data-id="${t.id}" aria-label="${t.done ? 'Buka lagi' : 'Selesai'}: ${h(t.title)}"><span>${ikon('cek')}</span></button><button class="isi" data-a="tugas" data-id="${t.id}"><span><b>${t.star ? '<span class="bintang">★</span>' : ''}${h(t.title)}</b>${ket ? `<small>${h(ket)}</small>` : ''}</span>${kapan(t.done || t.due)}</button></div>`;
}
const grup = (j, v, f, k = '') => v.length ? `<h2 class="${k}">${j}</h2><div class="grup">${v.map(f).join('')}</div>` : '';
const urutHari = (a, b) => (b.star - a.star) || (a.due < b.due ? -1 : a.due > b.due ? 1 : a.id - b.id);
const terbuka = () => semua('tasks').filter(t => !t.done);
const selesaiKirim = p => p.targets.length > 0 && p.targets.every(t => t.done);
const judulKirim = p => p.title?.trim() || p.caption?.split('\n').map(x => x.trim()).find(Boolean) || p.files?.[0]?.split(/[\\/]/).pop() || 'Tanpa judul';
const run = () => S.rec['misc/run']?.run || null;

/** Satu kegiatan Fokus. Di halaman utama ketukannya cuma membuka halaman Fokus; mengubah lewat tombol pensil di sana. */
function kegiatan(r, t, stints, ringkas) {
  const x = run(), pakai = x?.tag === r.id, hari = I.terpakai(stints, r.id, t, I.geser(t, 1)), bulan = I.terpakai(stints, r.id, ...I.rentang('bulan', t));
  const sub = pakai ? (x.since ? 'Sedang berjalan' : 'Dijeda') : [hari >= 60 && `${I.pendek(hari)} hari ini`, bulan >= 60 && bulan !== hari && `${I.pendek(bulan)} bulan ini`].filter(Boolean).join(' · ') || 'Belum ada catatan bulan ini';
  const nama = `<b>${h(r.name)}</b><small>${h(sub)}</small>`;
  return `<div class="rutin" style="${corak(r.color)}"><div class="baris"><span class="cek"><span class="cincin lunak">${ikon('timer')}</span></span><div class="isi">${ringkas ? `<button class="nama" data-a="ke" data-p="fokus">${nama}</button>` : `<span class="nama">${nama}</span><button class="pensil" data-a="ubah-kegiatan" data-id="${r.id}" aria-label="Ubah ${h(r.name)}">${ikon('pensil')}</button>`}<button class="main ${pakai ? x.since ? 'jeda' : 'lanjut2' : ''}" data-a="${pakai && x.since ? 'jeda' : 'mulai'}" data-id="${r.id}">${pakai ? x.since ? ikon('jeda') + 'Jeda' : 'Lanjut' : ikon('putar') + 'Mulai'}</button></div></div></div>`;
}

const H = {
  hari() {
    const t = kini(), due = terbuka().filter(x => x.due && x.due <= t).sort(urutHari), telat = due.filter(x => x.due < t), ini = due.filter(x => x.due === t);
    const kirim = semua('posts').filter(p => !selesaiKirim(p) && p.at && p.at.slice(0, 10) <= t).sort((a, b) => a.at < b.at ? -1 : 1);
    const konten = semua('contents').filter(c => c.stage < 5 && c.due && c.due <= t), tagih = semua('waits').filter(w => !w.done && w.due && w.due <= t);
    const r = semua('routines'), st = semua('stints');
    const n = [[due.length, 'tugas'], [kirim.length, 'posting'], [konten.length, 'konten'], [tagih.length, 'perlu ditagih']].filter(x => x[0]).map(x => x.join(' '));
    return kepala(I.panjang(t), n.length ? `Masih ada ${n.join(', ')}.` : 'Semua beres untuk hari ini.')
      + grup('Terlambat', telat, barisTugas, 'telat')
      + (due.length ? grup('Tugas', ini, barisTugas) : '<div class="kosong"><b>Belum ada tugas untuk hari ini</b>Tekan + untuk menambahkan.</div>')
      + (r.length ? `<h2>Fokus</h2><div class="grup">${r.slice(0, 5).map(x => kegiatan(x, t, st, true)).join('')}</div>` : '')
      + grup('Jadwal posting', kirim, p => `<div class="baris"><span class="lencana" style="background:#ff4558">${ikon('kirim')}</span><button class="isi" data-a="kirim" data-id="${p.id}"><span><b>${h(judulKirim(p))}</b><small>${p.targets.filter(x => x.done).length} dari ${p.targets.length} sudah tayang</small></span><em class="${p.at < I.jam(new Date()) ? 'telat' : 'kini'}">${h(I.dekat(p.at.slice(0, 10), t))}, ${p.at.slice(11, 16).replace(':', '.')}</em></button></div>`)
      + grup('Konten', konten, c => { const a = satu('accounts', c.account); return `<div class="baris"><span class="lencana" style="background:${warna(a?.color)}">${ikon('video')}</span><button class="isi" data-a="ubah-konten" data-id="${c.id}"><span><b>${h(c.title)}</b><small>${h([a?.name, I.TAHAP[c.stage]].filter(Boolean).join(' · '))}</small></span>${kapan(c.due)}</button></div>`; })
      + grup('Perlu ditagih', tagih, w => `<div class="baris"><button class="cek" data-a="tunggu-beres" data-id="${w.id}" aria-label="Beres: ${h(w.what)}"><span>${ikon('cek')}</span></button><div class="isi"><button class="nama" data-a="ubah-nunggu" data-id="${w.id}"><b>${h(w.what)}</b><small>${h(w.who)}${w.asked ? ` · sudah ditagih ${w.asked}x` : ''}</small></button><button class="tombol" data-a="tagih" data-id="${w.id}">Sudah ditagih</button></div></div>`);
  },
  tugas() {
    const t = kini(), cats = semua('cats'); if (saring && !satu('cats', saring)) saring = null;
    const pas = x => !saring || x.cat === saring, v = terbuka().filter(pas).sort((a, b) => (a.due || '9') < (b.due || '9') ? -1 : (a.due || '9') > (b.due || '9') ? 1 : (b.star - a.star) || a.id - b.id), n = x => x.due ? I.selisih(x.due, t) : null;
    const done = semua('tasks').filter(x => x.done && pas(x)).sort((a, b) => a.done < b.done ? 1 : a.done > b.done ? -1 : b.id - a.id).slice(0, 50);
    return kepala('Tugas', v.length ? `${v.length} belum selesai` : '') + `<div class="saring"><button class="${saring ? '' : 'on'}" data-a="saring">Semua</button>${cats.map(c => `<button class="${saring === c.id ? 'on' : ''}" data-a="saring" data-id="${c.id}">${h(c.name)}</button>`).join('')}</div>`
      + (v.length ? '' : '<div class="kosong"><b>Tidak ada tugas di sini</b>Tekan + untuk menambahkan.</div>')
      + grup('Terlambat', v.filter(x => n(x) !== null && n(x) < 0), barisTugas, 'telat') + grup('Hari ini', v.filter(x => n(x) === 0), barisTugas) + grup('7 hari ke depan', v.filter(x => n(x) > 0 && n(x) <= 7), barisTugas) + grup('Nanti', v.filter(x => n(x) > 7), barisTugas) + grup('Tanpa tanggal', v.filter(x => n(x) === null), barisTugas)
      + (done.length ? `<h2 class="redup"><button data-a="lihat-selesai">Selesai (${done.length}) ${bukaSelesai ? '▾' : '▸'}</button></h2>${bukaSelesai ? `<div class="grup">${done.map(barisTugas).join('')}</div>` : ''}` : '');
  },
  fokus() {
    const t = kini(), st = semua('stints'), v = semua('routines'), s = I.terpakai2(st, t), m = S.rec['misc/atur']?.focus_min || 0;
    return kepala('Fokus', s >= 60 ? `Hari ini sudah ${I.lama(s)}.` : 'Pilih kegiatannya, lalu tekan Mulai.')
      + (v.length ? `<h2 class="redup" style="margin-top:4px">Lama timer</h2><div class="pilih" role="group" aria-label="Lama timer">${[[0, 'Bebas'], [25, '25'], [45, '45'], [60, '1 jam'], [90, '1,5 jam']].map(([n, l]) => `<button class="${m === n ? 'on' : ''}" data-a="lama" data-n="${n}">${l}</button>`).join('')}</div><div class="grup" style="margin-top:12px">${v.map(r => kegiatan(r, t, st)).join('')}</div>` : kosong('Belum ada kegiatan', 'Tekan + untuk menambahkan, misalnya Belajar atau Edit video.'))
      + '<div class="grup" style="margin-top:14px"><button class="baris pilihan polos" data-a="ke" data-p="rekap"><span class="isi"><span><b>Rekap jam</b><small>Per hari, minggu, bulan, dan tahun</small></span><i class="panah">' + ikon('kanan') + '</i></span></button></div>';
  },
  catatan() {
    const v = semua('inbox').reverse(), t = kini();
    return kepala('Kotak masuk', 'Pilah catatanmu jadi tugas, ide, atau hal yang ditunggu.', 'menu') + (v.length ? '' : '<div class="kosong"><b>Kosong</b>Tekan + untuk mencatat.</div>')
      + v.map(n => `<div class="catatan"><p>${h(n.text)}</p><div class="pilah"><small>${n.at ? h(I.dekat(n.at, t)) : ''}</small><button class="tombol kecil bahaya" data-a="hapus-catatan" data-id="${n.id}">Hapus</button><button class="tombol kecil" data-a="jadi-ide" data-id="${n.id}">Ide</button><button class="tombol kecil" data-a="jadi-nunggu" data-id="${n.id}">Nunggu</button><button class="tombol kecil biru" data-a="jadi-tugas" data-id="${n.id}">Tugas</button></div></div>`).join('');
  },
};
const induk = () => ['hari', 'tugas', 'fokus'].includes(halaman) ? halaman : 'menu';
function gambar() {
  if (!S?.kode) return;
  pasangTema();
  const gulir = Object.fromEntries([...isi.querySelectorAll('[data-gulir]')].map(x => [x.dataset.gulir, x.scrollLeft])), f = document.activeElement?.dataset?.fokus, di = f && document.activeElement.selectionStart;
  const baru = H[halaman](buatId);
  if (baru === gambar.isi && isi.firstChild) return pasangTab();
  gambar.isi = baru; isi.innerHTML = baru;
  for (const x of isi.querySelectorAll('[data-gulir]')) x.scrollLeft = gulir[x.dataset.gulir] || 0;
  if (f) { const x = isi.querySelector(`[data-fokus="${f}"]`); x?.focus(); x?.setSelectionRange(di, di); }
  pasangTab();
}
function pasangTab() {
  const n = terbuka().filter(x => x.due && x.due <= kini()).length;
  tab.hidden = false;
  const t = [['hari', 'hari', 'Hari ini'], ['tugas', 'tugas', 'Tugas'], ['+'], ['fokus', 'timer', 'Fokus'], ['menu', 'menu', 'Menu']].map(([p, g, l]) => p === '+' ? `<button class="tambah" data-a="baru" aria-label="Tambah">${`<span>${ikon('tambah')}</span>`}</button>` : `<button class="${induk() === p ? 'on' : ''}" data-a="ke" data-p="${p}" ${halaman === p ? 'aria-current="page"' : ''}>${ikon(g)}${l}</button>`).join('');
  if (t !== pasangTab.isi) tab.innerHTML = pasangTab.isi = t;
  navigator.setAppBadge?.(n).catch(() => {});
  timer();
}

// ---------- Timer
let gambarTimer = '';
function timer() {
  const r = run(), g = r ? `${r.tag}|${!!r.since}|${r.goal}` : '';
  if (!r) { kotakTimer.hidden = true; gambarTimer = ''; return; }
  const s = I.detik(r, new Date()), sisa = r.goal > 0 ? r.goal - s : s;
  if (g !== gambarTimer) {
    gambarTimer = g; kotakTimer.hidden = false; kotakTimer.style = corak(satu('routines', r.tag)?.color);
    kotakTimer.innerHTML = `<div><b></b><small>${h(satu('routines', r.tag)?.name || 'Lainnya')}${r.since ? '' : ' · dijeda'}</small></div><button class="tombol" data-a="${r.since ? 'jeda' : 'lanjut'}">${r.since ? 'Jeda' : 'Lanjut'}</button><button class="tombol utama" data-a="berhenti">Selesai</button>`;
  }
  kotakTimer.querySelector('b').textContent = I.angka(sisa);
  // Timer yang dimulai di laptop diselesaikan laptop, karena laptop yang tahu kalau dirinya sempat tidur.
  if (r.hp && r.since && r.goal > 0 && s >= r.goal) { berhenti(); navigator.vibrate?.([200, 100, 200]); }
}
setInterval(() => { if (S?.kode && run()) timer(); }, 1000);
const pasang = r => { tulis('misc/run', { run: r }); };
function berhenti() {
  const r = run(); if (!r) return;
  const batal = urung(), s = r.goal > 0 ? Math.min(I.detik(r, new Date()), r.goal) : I.detik(r, new Date());
  pasang(null);
  if (s < 60) { bilang('Belum semenit, jadi tidak dicatat'); return gambar(); }
  taruh('stints', { id: I.nomorCatatan(r.begun), tag: r.tag, at: r.begun, secs: s, note: '' });
  const x = satu('routines', r.tag);
  bilang(`Tercatat: ${x?.name || 'Lainnya'}, ${I.lama(s)}`, r.goal > 0 && s >= r.goal ? null : batal);
  gambar();
}
function mulai(id) {
  const r = run(), x = satu('routines', id), t = kini(), j = I.jam(new Date());
  if (r?.tag === id) { if (!r.since) pasang({ ...r, since: j, gap: 0, hp: true }); return gambar(); }
  if (r) berhenti();
  const g = (S.rec['misc/atur']?.focus_min || 0) * 60;
  pasang({ tag: id, begun: j, since: j, acc: 0, goal: g, gap: 0, hp: true });
  gambar();
}

// ---------- Lembar isian
const buka = s => { lembar.innerHTML = s; if (!lembar.open) lembar.showModal(); };
lembar.addEventListener('click', e => { if (e.target === lembar) lembar.close(); });
const opsi = (v, n, kosong) => `<option value="">${kosong}</option>${v.map(x => `<option value="${x.id}" ${x.id === n ? 'selected' : ''}>${h(x.name)}</option>`).join('')}`;
let jenis = 'tugas';
function baru() {
  if (L.tambah(halaman, buatId)) return;
  if (halaman === 'catatan') jenis = 'catatan'; else jenis = 'tugas';
  const lukis = () => { lembar.querySelectorAll('.pilih button').forEach(b => b.classList.toggle('on', b.dataset.j === jenis)); const v = lembar.querySelector('textarea').value; lembar.querySelector('.terbaca').textContent = jenis === 'catatan' ? 'Dipilah nanti, di laptop atau di sini.' : v.trim() ? ringkas(bacaBaru(v)) : 'Boleh pakai: besok, senin, 8 jan, tiap hari, !, #kategori'; };
  const bacaBaru = v => { const t = I.baca(v, semua('cats'), semua('projects'), kini()); if (halaman === 'hari' && !t.due) { t.due = kini(); t.day = I.tanggal(t.due); } if (halaman === 'tugas' && saring && !t.cat) t.cat = saring; if (halaman === 'satuproyek' && !t.project) t.project = buatId; return t; };
  const ringkas = t => [`"${t.title}"`, t.due && I.dekat(t.due, kini()), t.repeat !== 'No' && 'berulang', t.star && 'penting', satu('cats', t.cat)?.name, satu('projects', t.project)?.name].filter(Boolean).join(' · ');
  buka(`<form method="dialog"><div class="pilih"><button type="button" data-j="tugas">Tugas</button><button type="button" data-j="catatan">Catatan</button></div><textarea placeholder="Apa yang mau dikerjakan?" aria-label="Isi" enterkeyhint="done"></textarea><div class="terbaca"></div><div class="kaki"><button type="button" class="tombol" data-tutup>Batal</button><button class="tombol utama">Simpan</button></div></form>`);
  const f = lembar.querySelector('form'), x = lembar.querySelector('textarea');
  f.onclick = e => { const j = e.target.closest('[data-j]')?.dataset.j; if (j) { jenis = j; lukis(); x.focus(); } if (e.target.closest('[data-tutup]')) lembar.close(); };
  x.oninput = lukis; x.onkeydown = e => { if (e.key === 'Enter' && !e.shiftKey && jenis === 'tugas') { e.preventDefault(); f.requestSubmit(); } };
  f.onsubmit = () => { const v = x.value.trim(); if (!v) return; if (jenis === 'catatan') taruh('inbox', { id: nomor(), text: v, at: kini() }); else taruh('tasks', { id: nomor(), ...bacaBaru(v) }); gambar(); };
  lukis(); x.focus();
}
function ubahTugas(t) {
  buka(`<form method="dialog"><h3 tabindex="-1" autofocus style="outline:none">Ubah tugas</h3><input name="title" value="${h(t.title)}" aria-label="Judul" required><textarea name="note" placeholder="Catatan" aria-label="Catatan">${h(t.note)}</textarea>
    <label>Tanggal<input type="date" name="due" value="${t.due || ''}"></label><label>Berulang<select name="repeat">${[['No', 'Tidak'], ['Daily', 'Tiap hari'], ['Weekly', 'Tiap minggu'], ['Monthly', 'Tiap bulan']].map(([v, l]) => `<option value="${v}" ${t.repeat === v ? 'selected' : ''}>${l}</option>`).join('')}</select></label>
    <label>Kategori<select name="cat">${opsi(semua('cats'), t.cat, 'Tanpa kategori')}</select></label><label>Proyek<select name="project">${opsi(semua('projects').filter(p => !p.closed || p.id === t.project), t.project, 'Tanpa proyek')}</select></label><label>Penting<input type="checkbox" name="star" ${t.star ? 'checked' : ''} style="width:24px;height:24px"></label>
    <div class="kaki"><button type="button" class="tombol bahaya" data-hapus>Hapus</button><button type="button" class="tombol" data-tutup>Batal</button><button class="tombol utama">Simpan</button></div></form>`);
  const f = lembar.querySelector('form');
  f.onclick = e => { if (e.target.closest('[data-tutup]')) lembar.close(); if (e.target.closest('[data-hapus]')) { const b = urung(); tulis('tasks/' + t.id, null); lembar.close(); gambar(); bilang('Tugas dihapus', b); } };
  f.onsubmit = () => { const d = new FormData(f), due = d.get('due') || null; taruh('tasks', { ...(satu('tasks', t.id) || t), title: d.get('title').trim() || t.title, note: d.get('note'), due, day: due ? I.tanggal(due) : 0, repeat: d.get('repeat'), cat: +d.get('cat') || null, project: +d.get('project') || null, star: !!d.get('star') }); gambar(); };
}
function lihatTugas(t) {
  if (!t) return;
  const b = [t.due && ['Tanggal', I.dekat(t.due, kini())], t.repeat !== 'No' && ['Berulang', { Daily: 'Tiap hari', Weekly: 'Tiap minggu', Monthly: 'Tiap bulan' }[t.repeat]], satu('cats', t.cat) && ['Kategori', satu('cats', t.cat).name], satu('projects', t.project) && ['Proyek', satu('projects', t.project).name]].filter(Boolean);
  buka(`<div class="dalam"><h3>${t.star ? '<span class="bintang">★</span>' : ''}${h(t.title)}</h3>${b.length ? `<dl>${b.map(([a, c]) => `<dt>${a}</dt><dd>${h(c)}</dd>`).join('')}</dl>` : ''}${t.note ? `<div class="caption">${h(t.note)}</div>` : ''}<div class="kaki"><button class="tombol" data-ubah>Ubah</button><button class="tombol utama" data-selesai>Selesai</button></div></div>`);
  lembar.querySelector('.dalam').onclick = e => { if (e.target.closest('[data-ubah]')) { ubahTugas(t); } if (e.target.closest('[data-selesai]')) { lembar.close(); A.selesai({ id: t.id }); } };
}
function lihatKirim(id) {
  const p = satu('posts', id); if (!p) return;
  const nama = t => { const s = satu('socials', t.social), a = satu('accounts', s?.account); return `${s?.site === 'Tt' ? 'TikTok' : 'Instagram'} ${s?.user ? '@' + s.user.replace(/^@/, '') : a?.name || ''}`; };
  buka(`<div class="dalam"><h3>${h(judulKirim(p))}</h3>${p.caption ? `<div class="caption">${h(p.caption)}</div>` : ''}<div>${p.targets.map((t, k) => { const s = satu('socials', t.social), tt = s?.site === 'Tt'; return `<div class="akun"><button class="cek ${t.done ? 'on' : ''}" data-k="${k}" style="width:34px" aria-label="Sudah tayang di ${h(nama(t))}"><span>${ikon('cek')}</span></button><span>${h(nama(t))}</span><button class="tombol" data-salin="${k}">Salin caption</button><a class="tombol" style="display:grid;place-items:center;text-decoration:none;color:inherit" href="${tt ? 'https://www.tiktok.com/' : 'https://www.instagram.com/'}" target="_blank" rel="noopener">Buka</a></div>`; }).join('')}</div><p class="sub" style="margin:0">Pilih akunnya di aplikasi Instagram atau TikTok, lalu tempel caption. Centang kalau sudah tayang.</p><div class="kaki"><button class="tombol" data-ubah>Ubah jadwal</button><button class="tombol utama" data-tutup>Tutup</button></div></div>`);
  lembar.querySelector('.dalam').onclick = async e => {
    if (e.target.closest('[data-tutup]')) return lembar.close();
    if (e.target.closest('[data-ubah]')) { lembar.close(); return L.F.kirim(satu('posts', id)); }
    const s = e.target.closest('[data-salin]'), k = e.target.closest('[data-k]');
    if (s) { const c = p.targets[+s.dataset.salin].caption; try { await navigator.clipboard.writeText(c?.trim() ? c : p.caption); s.textContent = 'Tersalin'; } catch { s.textContent = 'Gagal'; } }
    if (k) { tandaiKirim(satu('posts', id), +k.dataset.k); gambar(); if (selesaiKirim(satu('posts', id))) { lembar.close(); bilang('Tayang di semua akun!'); } else { lembar.close(); lihatKirim(id); } }
  };
}
function tandaiKirim(p, k) {
  const t = kini(), x = { ...p, targets: p.targets.map((y, i) => i === k ? { ...y, done: y.done ? null : t } : y) };
  if (selesaiKirim(x)) {
    const c = satu('contents', x.content);
    if (c) taruh('contents', { ...c, stage: 5, posted: t });
    else [...new Set(x.targets.map(y => satu('socials', y.social)?.account).filter(Boolean))].forEach((a, i) => { const id = nomor() + i; if (!i) x.content = id; taruh('contents', { id, title: judulKirim(x).slice(0, 80), hook: '', script: '', account: a, stage: 5, due: null, posted: t }); });
  }
  taruh('posts', x);
}
function setelan() {
  const n = Object.keys(S.kotor).length, a = { ok: 'Tersambung. Perubahan di HP dan laptop langsung sama.', putus: `Sedang offline.${n ? ` ${n} perubahan menunggu dikirim.` : ''} Tetap bisa dipakai.`, kunci: 'Kodenya sudah tidak berlaku. Scan ulang QR dari Kerjain di laptop.' }[keadaan];
  buka(`<div class="dalam"><h3>Sinkron</h3><p style="margin:0">${a}</p>${standalone() ? '' : `<p style="margin:0" class="sub">${pandu()}</p><button class="tombol" data-kode>Salin kode sambungan</button>`}<div class="kaki"><button class="tombol bahaya" data-lepas>Lepas HP ini</button><button class="tombol utama" data-tutup>Tutup</button></div></div>`);
  lembar.querySelector('.dalam').onclick = async e => {
    if (e.target.closest('[data-tutup]')) lembar.close();
    const k = e.target.closest('[data-kode]'); if (k) { try { await navigator.clipboard.writeText(S.kode); k.textContent = 'Tersalin'; } catch { k.textContent = 'Gagal menyalin'; } }
    const l = e.target.closest('[data-lepas]');
    if (l) { if (l.dataset.yakin) { await hapus(); location.replace('/'); } else { l.dataset.yakin = 1; l.textContent = n ? `Yakin? ${n} belum terkirim` : 'Yakin? Data di laptop tetap ada'; } }
  };
}
const ios = /iPhone|iPad/.test(navigator.userAgent) || (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);
const standalone = () => matchMedia('(display-mode: standalone)').matches || navigator.standalone;
const pandu = () => ios ? 'Biar seperti aplikasi: salin kodenya dulu, tekan tombol Bagikan di Safari, pilih "Tambah ke Layar Utama", buka dari sana, lalu tempel kodenya sekali.' : 'Biar seperti aplikasi: buka menu titik tiga di Chrome, lalu pilih "Tambahkan ke layar utama".';

// ---------- Semua tombol
/** Pindah halaman; tombol kembali di HP ikut jalan. Masuk ke dalam bergeser ke kiri, kembali ke kanan, pindah tab memudar. */
const dalam_ = p => p === 'satuproyek' ? 2 : ['hari', 'tugas', 'fokus', 'menu'].includes(p) ? 0 : 1;
function ke(p, id = null, balik, langsung) {
  if (p === halaman && id === buatId) return scrollTo({ top: 0, behavior: 'smooth' });
  if (!balik) history.pushState({ p, id }, '');
  const a = dalam_(p) - dalam_(halaman), html = document.documentElement;
  const ganti = () => { halaman = p; buatId = id; gambar(); scrollTo(0, 0); };
  if (langsung || !document.startViewTransition || matchMedia('(prefers-reduced-motion: reduce)').matches) return ganti();
  html.dataset.arah = a > 0 ? 'maju' : a < 0 ? 'mundur' : 'tab';
  document.startViewTransition(ganti);
}
const L = lain({ h, ikon, semua, satu, taruh, tulis, nomor, kini, gambar: () => gambar(), bilang, urung, buka, lembar, kepala, grup, barisTugas, kosong, warna, kapan, judulKirim, selesaiKirim, ke, run, S: () => S, keadaan: () => keadaan });
Object.assign(H, L.H);
const A = {
  ke: e => ke(e.p), baru, setelan, tugas: e => { const t = satu('tasks', e.id); if (t) ubahTugas(t); }, kirim: e => lihatKirim(e.id),
  saring: e => { saring = e.id || null; gambar(); }, 'lihat-selesai': () => { bukaSelesai = !bukaSelesai; gambar(); },
  selesai: e => {
    const t = satu('tasks', e.id), b = urung(), n = kini(); if (!t) return;
    if (t.repeat === 'No') { taruh('tasks', { ...t, done: n }); bilang('Selesai', b); }
    else { const d = I.berikutnya(t, n); taruh('tasks', { ...t, id: nomor(), done: n, repeat: 'No' }); taruh('tasks', { ...t, due: d }); bilang(`Selesai. Berikutnya ${I.dekat(d, n).toLowerCase()}`, b); }
    gambar();
  },
  'buka-lagi': e => { taruh('tasks', { ...satu('tasks', e.id), done: null }); gambar(); },
  mulai: e => mulai(e.id), lanjut: () => mulai(run().tag), berhenti,
  jeda: () => { const r = run(); if (r?.since) pasang({ ...r, acc: I.detik(r, new Date()), since: null }); gambar(); },
  lama: e => { tulis('misc/atur', { ...S.rec['misc/atur'], focus_min: +e.n }); gambar(); },
  tagih: e => { const w = satu('waits', e.id), b = urung(); taruh('waits', { ...w, asked: (w.asked || 0) + 1, due: I.geser(kini(), 3) }); bilang('Dicatat. Muncul lagi 3 hari lagi', b); gambar(); },
  'tunggu-beres': e => { const b = urung(); taruh('waits', { ...satu('waits', e.id), done: kini() }); bilang('Beres', b); gambar(); },
  'hapus-catatan': e => { const b = urung(); tulis('inbox/' + e.id, null); bilang('Dihapus', b); gambar(); },
  'jadi-tugas': e => { const n = satu('inbox', e.id), b = urung(); taruh('tasks', { id: nomor(), ...I.baca(n.text, semua('cats'), semua('projects'), kini()) }); tulis('inbox/' + e.id, null); bilang('Jadi tugas', b); gambar(); },
};
Object.assign(A, L.A);
isi.addEventListener('input', e => { if (e.target.dataset.fokus === 'cari') L.cari(e.target.value); });
addEventListener('popstate', e => { if (lembar.open) lembar.close(); if (S?.kode) ke(e.state?.p || 'hari', e.state?.id ?? null, true, e.hasUAVisualTransition); });
document.addEventListener('click', e => { const b = e.target.closest('[data-a]'); if (!b || lembar.contains(b)) return; const d = b.dataset;
  // Halaman utama cuma untuk melihat dan mengerjakan; mengubah isinya di halamannya masing-masing.
  if (halaman === 'hari') { if (d.a === 'ubah-konten') return ke('papan'); if (d.a === 'ubah-nunggu') return ke('nunggu'); if (d.a === 'tugas') return lihatTugas(satu('tasks', +d.id)); }
  A[d.a]?.({ ...d, id: d.id ? +d.id : null }); });

// ---------- Mulai
function masuk(salah) {
  tab.hidden = true; kotakTimer.hidden = true; gambar.isi = '';
  isi.innerHTML = `<form class="masuk"><img src="/ikon-192.png" alt=""><h1>Kerjain</h1><p>${salah ? 'Kodenya tidak cocok. Salin lagi dari HP atau laptop.' : 'Di laptop, buka Kerjain → Pengaturan → Kerjain di HP, lalu scan QR-nya. Kalau sudah punya kodenya, tempel di sini.'}</p><input aria-label="Kode sambungan" placeholder="Tempel kode" autocomplete="off" autocapitalize="off" spellcheck="false"><button class="tombol utama">Sambungkan</button></form>`;
  isi.querySelector('form').onsubmit = e => { e.preventDefault(); const v = isi.querySelector('input').value.trim().split('#').pop(); /^[\w-]{43}$/.test(v) ? sambung(v) : masuk(true); };
}
async function sambung(kode) {
  const lama = S?.kode === kode;
  if (!lama) S = { kode, rec: {}, kotor: {}, n: 0 };
  let pertama = !lama && !S.n;
  gambar.isi = '';
  if (pertama) isi.innerHTML = '<div class="masuk"><img src="/ikon-192.png" alt=""><p>Mengambil data dari laptop...</p></div>';
  laju = sinkron(S, {
    simpanNanti, ubah: () => { if (!pertama) gambar(); },
    status: k => {
      const ganti = k !== keadaan; keadaan = k;
      if (pertama && k === 'kunci') { S = null; laju = null; return masuk(true); }
      if (pertama && k === 'ok') { pertama = false; simpanNanti(); tulis('hp/1', { id: 1, at: I.jam(new Date()), name: ios ? 'iPhone' : /Android/.test(navigator.userAgent) ? 'Android' : 'HP' }); gambar(); if (!standalone()) bilang('Tersambung. Tekan titik hijau untuk memasang ke layar utama'); }
      else gambar.isi = '';
  if (pertama) isi.innerHTML = '<div class="masuk"><img src="/ikon-192.png" alt=""><p>Belum bisa tersambung. Periksa internetnya, dicoba lagi sebentar.</p></div>';
      else if (ganti) gambar();
    },
  });
  if (!pertama) gambar();
  laju();
}
let hariIni = kini();
setInterval(() => { if (document.visibilityState !== 'visible' || !S?.kode) return; if (kini() !== hariIni) { hariIni = kini(); gambar(); } laju?.(); }, 4000);
document.addEventListener('visibilitychange', () => { if (!S?.kode) return; if (document.visibilityState === 'visible') { laju?.(); if (kini() !== hariIni) { hariIni = kini(); gambar(); } } else simpan(S).catch(() => {}); });
addEventListener('online', () => laju?.()); addEventListener('offline', () => { keadaan = 'putus'; gambar(); });

const dariTautan = /^#([\w-]{43})$/.exec(location.hash)?.[1];
if (location.hash) history.replaceState(null, '', location.pathname);
S = await muat().catch(() => null) || null;
if (dariTautan || S?.kode) sambung(dariTautan || S.kode); else masuk();
if ('serviceWorker' in navigator && navigator.serviceWorker.controller) { let sudah; navigator.serviceWorker.addEventListener('controllerchange', () => { if (!sudah && !lembar.open) { sudah = 1; simpan(S).finally(() => location.reload()); } }); }
if ('serviceWorker' in navigator) navigator.serviceWorker.register('/sw.js').catch(() => {});
navigator.storage?.persist?.().catch(() => {});
