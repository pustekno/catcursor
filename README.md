# catcursor

Kucing kecil yang tinggal di laptop Windows. Dia mengejar kursor, ikut mengetik, dan menutup layar kalau kamu kelamaan kerja.

![Oren menutup layar saat waktunya istirahat](docs/istirahat.webp)

**[Unduh gratis untuk Windows](https://www.kucinglucu.net/catcursor)** (Windows 10 dan 11, tanpa daftar akun)

Nama aplikasinya **Kucing Lucu**, dari [KucingLucu.net](https://www.kucinglucu.net). Aplikasi ini dibuat untuk pengguna Indonesia dan hanya berbahasa Indonesia. Read this in [English](README.en.md).

## Tingkahnya

| Kamu | Kucingnya |
|---|---|
| menggerakkan mouse | berjalan atau berlari mengejar |
| klik di dekatnya | menerkam |
| mengetik | ikut mengetik di papan ketik kecilnya |
| diam 20 detik | menguap, rebah, lalu tidur |
| kerja 45 menit | menutup layar selama 5 menit |
| presentasi atau layar penuh | bersembunyi |

Klikmu menembus kucingnya, jadi pekerjaan tidak terhalang. Waktu istirahat, ukuran, dan warnanya bisa diatur, dan semuanya bisa dimatikan.

## Privasi

- Ketukan papan ketik hanya dihitung banyaknya. Tombol mana yang ditekan tidak disimpan dan tidak dikirim.
- Setelan tetap di komputermu.
- Aplikasi hanya menghubungi kucinglucu.net, untuk mengambil bacaan dan mengecek versi baru.

Bisa kamu periksa sendiri di [`sistem.rs`](src-tauri/src/sistem.rs), [`bacaan.rs`](src-tauri/src/bacaan.rs), dan [`perbarui.rs`](src-tauri/src/perbarui.rs).

## Kucing hitamnya tidak ada di repo ini

Kucing hitam di aplikasi resmi dibuat dengan **MiniMax H3**. [Lisensinya](https://huggingface.co/MiniMaxAI/MiniMax-H3/blob/main/LICENSE) melarang hasilnya dipakai atau ditampilkan di **Amerika Serikat, Uni Eropa, Inggris, dan Korea Selatan**, jadi gambarnya tidak disertakan di sini. Tanpa gambar itu, aplikasi menampilkan kucing gambar sederhana.

Mau kucing sendiri? Fork repo ini dan buat gambarmu sendiri. Caranya ada di [ui/hewan](ui/hewan/README.md).

## Menjalankan

Perlu Rust, Visual Studio Build Tools (C++), dan Node.

```
npm install
npx tauri dev                 # jalankan
cd src-tauri && cargo test    # tes hitungan
bash rilis.sh                 # pemasang bertanda tangan dan versi.json di rilis/
```

Khusus versi uji: `KL_UJI=1` menutup layar 12 detik tanpa menunggu waktu kerja habis, `KL_FEED=berkas.json` membaca isi dari berkas.

## Isi

| Berkas | Tugas |
|---|---|
| `src-tauri/src/jam.rs` | hitungan kerja dan istirahat |
| `src-tauri/src/ikut.rs` | gerak kucing |
| `src-tauri/src/topi.rs` | topi yang terbuka dengan membaca |
| `src-tauri/src/bacaan.rs` | isi dari `kucinglucu.net/aplikasi/feed.json`, cadangannya RSS |
| `src-tauri/src/perbarui.rs` | mengecek dan memasang versi baru |
| `src-tauri/src/sistem.rs` | semua yang ditanyakan ke Windows |
| `ui/` | tampilan |

## Merilis versi baru

1. Naikkan versi di `src-tauri/tauri.conf.json` dan `src-tauri/Cargo.toml`.
2. Tulis yang baru di `catatan-rilis.json`, versi terbaru paling atas. Isinya tampil di aplikasi dan di halaman unduh.
3. `bash rilis.sh`, lalu unggah isi `rilis/` ke alamat di `plugins.updater.endpoints`.

Pemasang resmi ditandatangani dengan kunci yang tidak ada di repo ini. Untuk membuat versi sendiri, buat kunci dengan `npx tauri signer generate`, lalu ganti `pubkey`, `endpoints`, `identifier`, dan namanya.

## Lisensi

Kodenya berlisensi [MIT](LICENSE). Maskot Oren, ikon, dan nama "Kucing Lucu" tidak termasuk: lihat [ASSETS.md](ASSETS.md). Huruf Nunito memakai [SIL Open Font License](ui/font/OFL.txt).

Terinspirasi dari ide kucing kursor yang sedang ramai. Proyek ini tidak berhubungan dengan catcursor.org, catcursor.space, atau aplikasi lain yang namanya mirip, dan tidak memakai kode atau gambar mereka.
