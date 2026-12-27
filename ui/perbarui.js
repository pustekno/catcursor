// Memasang versi baru, dipakai jendela utama dan kotak pemberitahuan.
async function perbarui(tombol, kabar) {
    const { invoke } = window.__TAURI__.core;
    tombol.forEach((t) => { t.disabled = true; });
    kabar('Mengunduh…');
    const henti = await window.__TAURI__.event.listen('unduhan', ({ payload }) => kabar(payload < 100 ? `Mengunduh ${payload}%` : 'Memasang. Oren sebentar lagi kembali.'));
    try { await invoke('pasang_versi'); } catch { kabar('Belum berhasil. Cek internetnya, lalu coba lagi.'); tombol.forEach((t) => { t.disabled = false; }); }
    henti();
}
