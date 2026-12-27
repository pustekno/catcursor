const { invoke } = window.__TAURI__.core;
const b = document.getElementById('tunda');
invoke('keadaan').then((k) => { b.hidden = !k.bisa_tunda; });
b.addEventListener('click', () => invoke('tunda'));
