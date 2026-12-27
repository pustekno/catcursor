// Kartu bacaan, dipakai jendela utama dan layar istirahat.
const acak = (a) => a.map((x) => [Math.random(), x]).sort((x, y) => x[0] - y[0]).map((x) => x[1]);
const unsur = (tag, kelas, teks) => { const e = document.createElement(tag); if (kelas) e.className = kelas; if (teks) e.textContent = teks; return e; };

function kartu(x, kelas) {
    const b = unsur('button', `kartu ${kelas}`), bingkai = unsur('span', 'bingkai');
    b.type = 'button';
    if (x.gambar) {
        const g = unsur('img');
        g.alt = '';
        // Internet putus atau gambarnya hilang: tinggal judulnya.
        g.addEventListener('error', () => bingkai.remove());
        g.src = x.gambar;
        bingkai.append(g);
        if (x.durasi) bingkai.append(unsur('span', 'durasi', `▶ ${x.durasi}`));
        b.append(bingkai);
    }
    b.append(unsur('span', 'judul', x.judul));
    b.addEventListener('click', () => window.__TAURI__.core.invoke('buka', { url: x.url }));
    return b;
}
