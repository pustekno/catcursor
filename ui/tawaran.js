const { invoke } = window.__TAURI__.core;
const kata = document.getElementById('kata'), pasang = document.getElementById('pasang'), nanti = document.getElementById('nanti');
invoke('keadaan').then(({ versi_baru: v }) => { if (v) kata.textContent = `Ada Kucing Lucu versi baru (${v.versi}).`; });
// Tidak dijawab semenit dianggap nanti saja.
const diam = setTimeout(() => invoke('nanti'), 60000);
nanti.addEventListener('click', () => invoke('nanti'));
pasang.addEventListener('click', () => { clearTimeout(diam); perbarui([pasang, nanti], (t) => { kata.textContent = t; }); });
