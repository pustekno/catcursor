#!/usr/bin/env bash
# Membangun pemasang bertanda tangan dan versi.json ke folder rilis/. Tidak mengunggah apa pun.
# Yang baru ditulis dulu di catatan-rilis.json, versi terbaru paling atas.
# Pakai: bash rilis.sh   (argumennya diteruskan ke `tauri build`)
set -euo pipefail
cd "$(dirname "$0")"
kunci=${KUNCI:-$HOME/.tauri/kucing-lucu.key}
alamat=${ALAMAT:-https://www.kucinglucu.net/storage/aplikasi}
[ -f "$kunci" ] || { echo "Kunci tanda tangan tidak ada: $kunci"; exit 1; }
TAURI_SIGNING_PRIVATE_KEY=$(cat "$kunci") TAURI_SIGNING_PRIVATE_KEY_PASSWORD="" npx tauri build "$@"
node - "$alamat" "${CARGO_TARGET_DIR:-src-tauri/target}/release/bundle/nsis" "${VERSI:-}" "${TUJUAN:-rilis}" <<'J'
const fs = require('fs'), path = require('path');
const [, , alamat, dari, v, ke] = process.argv;
const setelan = JSON.parse(fs.readFileSync('src-tauri/tauri.conf.json', 'utf8')), version = v || setelan.version;
const riwayat = JSON.parse(fs.readFileSync(process.env.CATATAN || 'catatan-rilis.json', 'utf8'));
if (riwayat[0].versi !== version) throw new Error(`Catatan versi ${version} belum ditulis di catatan-rilis.json`);
const asal = path.join(dari, `${process.env.NAMA || setelan.productName}_${version}_x64-setup.exe`);
const nama = `Kucing-Lucu-${version}.exe`, signature = fs.readFileSync(`${asal}.sig`, 'utf8').trim();
fs.mkdirSync(ke, { recursive: true });
fs.copyFileSync(asal, path.join(ke, nama));
fs.writeFileSync(path.join(ke, 'versi.json'), JSON.stringify({ version, notes: riwayat[0].isi[0], pub_date: new Date().toISOString(), platforms: { 'windows-x86_64': { signature, url: `${alamat}/${nama}` } }, riwayat }, null, 2) + '\n');
console.log(`Siap: ${ke}/${nama} dan ${ke}/versi.json`);
J
