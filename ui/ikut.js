const { invoke } = window.__TAURI__.core, { listen } = window.__TAURI__.event, k = document.getElementById('kucing');
let rupa = 'oren', gerak = { gaya: 'duduk', kiri: false }, tangan = '', giliran = false, angkat, hewan = null;
const pakai = () => hewan ? hewan(gerak.gaya, gerak.kiri) : k.setAttribute('class', `${rupa} ${gerak.gaya} ${gerak.kiri ? 'kiri' : ''} ${tangan}`);
listen('gerak', ({ payload }) => { gerak = payload; pakai(); });
listen('ketuk', () => {
    giliran = !giliran;
    tangan = giliran ? 'satu' : 'dua';
    pakai();
    clearTimeout(angkat);
    angkat = setTimeout(() => { tangan = ''; pakai(); }, 90);
});
// Hewan hasil render: satu lembar gambar per gerakan, bingkainya berjajar ke kanan. Keterangannya di gerak.json.
const RENDER = ['hitam'];
const LANJUT = { tidur: 'tidur-lelap' };
async function muatHewan(nama) {
    const daftar = await (await fetch(`hewan/${nama}/gerak.json`)).json(), r = document.getElementById('render');
    // Semua lembar dibaca dulu, supaya tidak berkedip saat berganti gerakan.
    const lembar = Object.fromEntries(await Promise.all(Object.keys(daftar).map(async (n) => { const g = new Image(); g.src = `hewan/${nama}/${n}.webp`; await g.decode(); return [n, g]; })));
    let kini = '', putar, menerkam = false;
    function main(n) {
        if (n === kini) return;
        kini = n;
        const { bingkai, fps, ulang, lebar, tinggi } = daftar[n];
        putar?.cancel();
        // Mengikuti tinggi jendela, supaya ukurannya bisa berubah di tengah gerakan.
        r.style.cssText = `width:${100 * lebar / tinggi}vh;height:100vh;background-image:url("${lembar[n].src}");background-size:${bingkai * 100}% 100%`;
        putar = r.animate([{ backgroundPosition: '0 0' }, { backgroundPosition: '100% 0' }], { duration: bingkai / fps * 1000, iterations: ulang ? Infinity : 1, easing: `steps(${bingkai}, jump-none)`, fill: 'forwards' });
        menerkam = n === 'terkam';
        if (menerkam) putar.onfinish = () => { menerkam = false; pakai(); };
        if (LANJUT[n] in daftar) putar.onfinish = () => main(LANJUT[n]);
    }
    k.style.display = 'none';
    r.hidden = false;
    return (gaya, kiri) => {
        // Lompatannya diselesaikan dulu, kecuali kursornya sudah menjauh.
        if (menerkam && !['jalan', 'lari'].includes(gaya)) return;
        r.classList.toggle('kiri', kiri);
        const n = gaya in daftar ? gaya : 'duduk';
        // Yang sudah lelap tidak menguap lagi dari awal.
        if (kini !== LANJUT[n]) main(n);
    };
}
invoke('keadaan').then(async ({ setelan: s }) => {
    rupa = `${s.warna} ${s.topi ? 't-' + s.topi : ''}`;
    if (RENDER.includes(s.warna)) hewan = await muatHewan(s.warna).catch(() => null);
    pakai();
});
