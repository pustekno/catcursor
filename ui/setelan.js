const { invoke } = window.__TAURI__.core;
const form = document.getElementById('form'), kabar = document.getElementById('kabar'), tombolLibur = document.getElementById('libur');
const angka = ['kerja', 'istirahat'], centang = ['ikut', 'ketik', 'jaga', 'bacaan', 'tunggu_layar_penuh'];
let sedangLibur = false, pukulnya = 0;

// Kapan Oren datang lagi. Jamnya kira-kira, karena waktu menjauh dari laptop tidak dihitung kerja.
function jadwal(k) {
    const dua = (n) => String(n).padStart(2, '0'), lama = (d) => (d >= 3600 ? `${Math.floor(d / 3600)}:` : '') + `${dua(Math.floor(d / 60) % 60)}:${dua(d % 60)}`;
    // Selisih sedetik dua detik diabaikan, supaya menitnya tidak bolak-balik.
    const jam = (d) => { const t = Date.now() + d * 1000; if (Math.abs(t - pukulnya) > 5000) pukulnya = t; return new Date(pukulnya).toLocaleTimeString('id-ID', { hour: '2-digit', minute: '2-digit' }); };
    const [judul, sisa, pukul, aksi] = k.istirahat !== null ? ['Sedang istirahat, selesai dalam', lama(k.istirahat), `pukul ${jam(k.istirahat)}`]
        : !k.setelan.jaga ? ['Pengingat istirahat', 'Sedang mati', '', 'Nyalakan']
        : k.libur > 0 ? ['Oren libur, kembali dalam', lama(k.libur), '', 'Panggil lagi']
        : k.sisa === 0 ? ['Waktunya istirahat', 'Menunggu layar penuh selesai', '']
        : ['Istirahat berikutnya dalam', lama(k.sisa), `sekitar ${jam(k.sisa)}`];
    const tulis = (id, t) => { const e = document.getElementById(id); if (e.textContent !== t) e.textContent = t; e.hidden = !t; };
    tulis('jadwal-judul', judul); tulis('jadwal-sisa', sisa); tulis('jadwal-jam', pukul); tulis('jadwal-aksi', aksi || '');
}
document.getElementById('jadwal-aksi').addEventListener('click', async () => {
    if (sedangLibur) { await invoke('libur', { nyala: false }); return segarkan(); }
    form.jaga.checked = true;
    form.dispatchEvent(new Event('change'));
});

async function segarkan(isi) {
    const k = await invoke('keadaan');
    sedangLibur = k.libur > 0;
    jadwal(k);
    tombolLibur.textContent = sedangLibur ? 'Panggil Oren lagi' : 'Libur 1 jam';
    document.getElementById('ketukan').textContent = k.ketukan ? `Sudah ${k.ketukan.toLocaleString('id-ID')} ketukan. Hurufnya tidak dibaca` : 'Hanya menghitung ketukan, hurufnya tidak dibaca';
    if (!isi) return;
    const kunci = k.topi.find((t) => t.kurang);
    document.getElementById('ket-topi').textContent = kunci ? `Buka ${kunci.kurang} bacaan lagi untuk ${kunci.nama}` : 'Semua topi sudah terbuka';
    form.topi.replaceChildren(new Option('Tanpa topi', ''), ...k.topi.map((t) => { const o = new Option(t.kurang ? `${t.nama} (terkunci)` : t.nama, t.kode); o.disabled = t.kurang > 0; return o; }));
    form.topi.value = k.setelan.topi;
    angka.forEach((n) => {
        // Nilai yang diubah langsung di berkas tetap terbaca.
        const s = form[n], v = String(k.setelan[n]);
        if (![...s.options].some((o) => o.value === v)) s.add(new Option(`${v} menit`, v));
        s.value = v;
    });
    form.ukuran.value = k.setelan.ukuran;
    sebutUkuran();
    centang.forEach((n) => { form[n].checked = k.setelan[n]; });
    form.warna.value = k.setelan.warna;
    // Topinya gambar terpisah, tidak bisa mengikuti kepala kucing hasil render.
    form.topi.disabled = k.setelan.warna === 'hitam';
    if (form.topi.disabled) document.getElementById('ket-topi').textContent = 'Kucing hitam belum bisa memakai topi';
    form.otomatis.checked = k.otomatis;
}

function sebutUkuran() {
    const u = +form.ukuran.value, t = u < 72 ? 'Mungil' : u < 112 ? 'Kecil' : u < 152 ? 'Sedang' : 'Besar';
    document.getElementById('ket-ukuran').textContent = t;
    form.ukuran.setAttribute('aria-valuetext', t);
}
form.ukuran.addEventListener('input', () => { sebutUkuran(); invoke('ukur', { ukuran: +form.ukuran.value }); });

form.addEventListener('submit', (e) => e.preventDefault());
form.addEventListener('change', async () => {
    const setelan = Object.fromEntries([...[...angka, 'ukuran'].map((n) => [n, +form[n].value]), ...centang.map((n) => [n, form[n].checked]), ['warna', form.warna.value], ['topi', form.topi.value]]);
    try { await invoke('simpan', { setelan, otomatis: form.otomatis.checked }); kabar.textContent = 'Tersimpan.'; } catch (e) { kabar.textContent = 'Gagal disimpan: ' + e; }
    segarkan(true);
});
document.getElementById('coba').addEventListener('click', () => invoke('istirahat'));
tombolLibur.addEventListener('click', async () => { await invoke('libur', { nyala: !sedangLibur }); segarkan(); });
segarkan(true);
const { listen } = window.__TAURI__.event;
listen('berubah', () => segarkan(true));
listen('topi', ({ payload }) => { kabar.textContent = `${payload} terbuka! Pasang di tab Kucing.`; });

const pasang = document.getElementById('pasang'), cekVersi = document.getElementById('cek-versi'), catatanVersi = document.getElementById('catatan-versi');
async function muatVersi() {
    const { versi, versi_baru: v } = await invoke('keadaan');
    document.getElementById('versi').textContent = `Versi ${versi}`;
    document.getElementById('versi-baru').hidden = !v;
    if (!v || pasang.disabled) return;
    document.getElementById('judul-versi').textContent = `Ada versi baru (${v.versi})`;
    catatanVersi.textContent = v.catatan || 'Setelan dan topimu tetap tersimpan.';
}
muatVersi();
listen('versi', muatVersi);
pasang.addEventListener('click', () => perbarui([pasang], (t) => { catatanVersi.textContent = t; }));
cekVersi.addEventListener('click', async () => {
    cekVersi.disabled = true;
    kabar.textContent = 'Mengecek…';
    try { kabar.textContent = await invoke('cek_versi') ? 'Ada versi baru. Tekan Perbarui di atas.' : 'Kucing Lucu kamu sudah yang terbaru.'; } catch { kabar.textContent = 'Belum bisa mengecek. Coba lagi nanti.'; }
    cekVersi.disabled = false;
});

const baru = document.getElementById('isi-baru');
async function muatBaru() {
    const t = await invoke('tulisan');
    const bagian = (judul, isi, kelas, rupa) => {
        if (!isi.length) return [];
        const s = unsur('div', 'bagian'), d = unsur('div', kelas);
        d.append(...isi.map((x) => kartu(x, rupa)));
        s.append(unsur('h2', '', judul), d);
        return [s];
    };
    const isi = [...bagian('Bacaan santai', t.artikel.slice(0, 5), 'daftar', 'baris-kartu'), ...bagian('Dracing', t.dracing.slice(0, 6), 'petak', 'besar'), ...bagian('Meme', t.meme.slice(0, 6), 'petak', 'besar')];
    baru.replaceChildren(...(isi.length ? isi : [unsur('p', 'samar', 'Belum ada bacaan. Cek sambungan internetnya, nanti dicoba lagi sendiri.')]));
}
muatBaru();
listen('bacaan', muatBaru);
// Dua kali sedetik, supaya hitung mundurnya tidak melompati angka.
setInterval(() => segarkan(), 500);

const tab = [...document.querySelectorAll('[role=tab]')];
const pilih = (t) => tab.forEach((x) => { const ya = x === t; x.setAttribute('aria-selected', ya); x.tabIndex = ya ? 0 : -1; document.getElementById(x.getAttribute('aria-controls')).hidden = !ya; if (ya) document.getElementById('umum').hidden = x.id === 'tab-baru'; });
tab.forEach((t, i) => {
    t.addEventListener('click', () => pilih(t));
    t.addEventListener('keydown', (e) => { if (['ArrowLeft', 'ArrowRight'].includes(e.key)) { const x = tab[(i + (e.key === 'ArrowRight' ? 1 : tab.length - 1)) % tab.length]; pilih(x); x.focus(); } });
});
