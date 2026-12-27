const { invoke } = window.__TAURI__.core;
const polos = location.search === '?polos', $ = (id) => document.getElementById(id);
const KATA = ['Istirahat dulu, ya. Oren jagain layarnya.', 'Layarnya Oren dudukin dulu.', 'Minum dulu sana. Oren tunggu di sini.', 'Lihat yang jauh sebentar, biar matanya enak.', 'Berdiri dulu, regangkan badan seperti Oren.'];
const pose = (n) => document.querySelectorAll('[data-pose]').forEach((g) => { g.hidden = g.dataset.pose !== n; });

requestAnimationFrame(() => requestAnimationFrame(() => document.body.classList.add('datang')));
setTimeout(() => pose('diam'), 2600);
setInterval(() => { pose('senang'); setTimeout(() => pose('diam'), 1600); }, 13000);
document.addEventListener('contextmenu', (e) => e.preventDefault());

if (!polos) {
    document.querySelector('.papan').hidden = false;
    $('kata').textContent = acak(KATA)[0];
    Promise.all([invoke('tulisan'), invoke('keadaan')]).then(([t, k]) => {
        // Satu gambar besar: Dracing atau meme. Dracing terbaru lebih sering muncul daripada yang lama.
        const besar = acak([...t.dracing.slice(0, 5), ...t.meme.slice(0, 5)])[0], kecil = acak(t.artikel).slice(0, besar ? 2 : 3);
        const ada = k.setelan.bacaan && (besar || kecil.length);
        $('daftar').hidden = !ada;
        if (!ada) return;
        $('daftar').classList.toggle('berdua', !!besar && kecil.length > 0);
        $('daftar').replaceChildren(...(besar ? [kartu(besar, 'besar')] : []), ...kecil.map((x) => kartu(x, 'baris-kartu')));
        $('ket').textContent = 'Lanjut di KucingLucu.net';
    });
    const detik = async () => {
        const { istirahat: s } = await invoke('keadaan');
        if (s === null) return;
        $('waktu').textContent = `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
        if (s <= 2) document.body.classList.remove('datang');
    };
    detik();
    setInterval(detik, 500);

    // Ditahan dua detik, supaya tidak terlewati tanpa sengaja tetapi selalu ada jalan keluar.
    const l = $('lewati');
    let t;
    const tekan = () => { if (t) return; l.classList.add('ditekan'); t = setTimeout(() => invoke('selesai'), 2000); };
    const lepas = () => { l.classList.remove('ditekan'); clearTimeout(t); t = null; };
    l.addEventListener('pointerdown', tekan);
    ['pointerup', 'pointerleave', 'blur'].forEach((e) => l.addEventListener(e, lepas));
    l.addEventListener('keydown', (e) => [' ', 'Enter'].includes(e.key) && (e.preventDefault(), tekan()));
    l.addEventListener('keyup', lepas);
} else {
    setInterval(async () => { const { istirahat: s } = await invoke('keadaan'); if (s !== null && s <= 2) document.body.classList.remove('datang'); }, 500);
}
