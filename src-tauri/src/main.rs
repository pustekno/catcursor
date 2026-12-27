#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bacaan;
mod ikut;
mod jam;
mod perbarui;
mod sistem;
mod topi;

use bacaan::Bacaan;
use jam::{Aksi, Jam, Setelan};
use serde::{de::DeserializeOwned, Serialize};
use std::{fs, path::PathBuf, sync::Mutex, thread, time::{Duration, Instant, SystemTime}};
use tauri::{menu::{Menu, MenuItem, PredefinedMenuItem}, tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent}, AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_opener::OpenerExt;
use topi::{Catatan, Topi};

const LIBUR: u64 = 60 * 60;
/// Lebar jendela kucing dibanding tingginya, supaya ekornya muat.
const LEBAR: f64 = 1.65;

#[derive(Default)]
struct Isi {
    jam: Jam,
    setelan: Setelan,
    bacaan: Bacaan,
    catatan: Catatan,
    versi_baru: Option<perbarui::Versi>,
}

type Data = Mutex<Isi>;

#[derive(Serialize)]
struct Keadaan {
    setelan: Setelan,
    sisa: u64,
    istirahat: Option<u64>,
    libur: u64,
    bisa_tunda: bool,
    otomatis: bool,
    topi: Vec<Topi>,
    ketukan: u64,
    versi: String,
    versi_baru: Option<perbarui::Versi>,
}

const SETELAN: &str = "setelan.json";
const CATATAN: &str = "catatan.json";

fn berkas(app: &AppHandle, nama: &str) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join(nama))
}

fn muat<T: DeserializeOwned>(app: &AppHandle, nama: &str) -> Option<T> {
    berkas(app, nama).and_then(|b| fs::read(b).ok()).and_then(|b| serde_json::from_slice(&b).ok())
}

fn catat(app: &AppHandle, nama: &str, s: &impl Serialize) -> Result<(), String> {
    let b = berkas(app, nama).ok_or("Folder setelan tidak ada")?;
    fs::create_dir_all(b.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(b, serde_json::to_vec_pretty(s).unwrap()).map_err(|e| e.to_string())
}

#[tauri::command]
fn keadaan(app: AppHandle, d: State<Data>) -> Keadaan {
    let i = d.lock().unwrap();
    Keadaan { sisa: i.jam.sisa(&i.setelan), istirahat: i.jam.istirahat, libur: i.jam.libur, bisa_tunda: !i.jam.sudah_tunda, setelan: i.setelan.clone(), otomatis: app.autolaunch().is_enabled().unwrap_or(false), topi: i.catatan.daftar(), ketukan: i.catatan.ketukan, versi: app.package_info().version.to_string(), versi_baru: i.versi_baru.clone() }
}

#[tauri::command]
fn simpan(app: AppHandle, d: State<Data>, setelan: Setelan, otomatis: bool) -> Result<(), String> {
    let mut s = setelan.rapi();
    if !d.lock().unwrap().catatan.boleh(&s.topi) {
        s.topi.clear();
    }
    catat(&app, SETELAN, &s)?;
    let ganti = {
        let mut i = d.lock().unwrap();
        let g = (s.ikut, &s.warna, &s.topi) != (i.setelan.ikut, &i.setelan.warna, &i.setelan.topi);
        if !s.jaga {
            i.jam.ulang();
        }
        i.setelan = s;
        g
    };
    // Dibuat ulang oleh `kejar` dengan rupa yang baru.
    if ganti {
        tutup_satu(&app, "ikut");
    }
    let a = app.autolaunch();
    if a.is_enabled().unwrap_or(false) != otomatis {
        if otomatis { a.enable() } else { a.disable() }.map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Dipanggil selama penggeser ditarik, supaya kucingnya langsung ikut. Yang menyimpan tetap `simpan`.
#[tauri::command]
fn ukur(d: State<Data>, ukuran: u32) {
    d.lock().unwrap().setelan.ukuran = ukuran.clamp(jam::UKURAN.0, jam::UKURAN.1);
}

// Membuat jendela dari perintah biasa bisa macet di Windows, jadi perintah ini async.
#[tauri::command]
async fn istirahat(app: AppHandle) {
    mulai(&app);
}

#[tauri::command]
async fn selesai(app: AppHandle) {
    app.state::<Data>().lock().unwrap().jam.ulang();
    tutup(&app);
}

#[tauri::command]
async fn tunda(app: AppHandle) -> bool {
    let bisa = {
        let d = app.state::<Data>();
        let mut i = d.lock().unwrap();
        let s = i.setelan.clone();
        i.jam.tunda(&s)
    };
    tutup_satu(&app, "ingat");
    bisa
}

#[tauri::command]
async fn libur(app: AppHandle, nyala: bool) {
    let d = app.state::<Data>();
    let mut i = d.lock().unwrap();
    i.jam.ulang();
    i.jam.libur = if nyala { LIBUR } else { 0 };
}

#[tauri::command]
fn tulisan(d: State<Data>) -> Bacaan {
    d.lock().unwrap().bacaan.clone()
}

/// Membaca tulisan kucing juga istirahat, jadi Oren menyingkir kalau sedang menutup layar.
#[tauri::command]
async fn buka(app: AppHandle, url: String) -> Result<(), String> {
    if !bacaan::sah(&url) {
        return Err("Alamat tidak dikenal".into());
    }
    let (sedang, catatan) = {
        let d = app.state::<Data>();
        let mut i = d.lock().unwrap();
        let terbuka = i.catatan.baca(&url);
        if let Some(n) = terbuka {
            let _ = app.emit("topi", n);
        }
        (i.jam.istirahat.is_some(), i.catatan.clone())
    };
    let _ = catat(&app, CATATAN, &catatan);
    let _ = app.emit("berubah", ());
    let url = format!("{url}{}utm_source=kucing-lucu&utm_medium=aplikasi", if url.contains('?') { '&' } else { '?' });
    if sedang {
        selesai(app.clone()).await;
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

fn tutup_satu(app: &AppHandle, label: &str) {
    if let Some(w) = app.get_webview_window(label) {
        let _ = w.destroy();
    }
}

fn tutup(app: &AppHandle) {
    for (label, w) in app.webview_windows() {
        if label.starts_with("kucing-") {
            let _ = w.destroy();
        }
    }
}

fn mulai(app: &AppHandle) {
    {
        let d = app.state::<Data>();
        let mut i = d.lock().unwrap();
        let s = i.setelan.clone();
        i.jam.mulai(&s);
    }
    tutup_satu(app, "ingat");
    tutup_satu(app, "perbarui");
    tampilkan(app);
}

/// Satu jendela per monitor. Yang utama membawa hitungan dan bacaan.
fn tampilkan(app: &AppHandle) {
    let utama = app.primary_monitor().ok().flatten().map(|m| *m.position());
    let layar = app.available_monitors().unwrap_or_default();
    for (n, m) in layar.iter().enumerate() {
        let label = format!("kucing-{n}");
        if app.get_webview_window(&label).is_some() {
            continue;
        }
        let depan = utama.map_or(n == 0, |p| p == *m.position());
        let hal = if depan { "kucing.html" } else { "kucing.html?polos" };
        let Ok(w) = WebviewWindowBuilder::new(app, label, WebviewUrl::App(hal.into())).title("Kucing Lucu").decorations(false).transparent(true).shadow(false).always_on_top(true).skip_taskbar(true).resizable(false).visible(false).build() else { continue };
        let _ = w.set_position(*m.position());
        let _ = w.set_size(*m.size());
        let _ = w.show();
        if depan {
            let _ = w.set_focus();
        }
    }
}

fn ingatkan(app: &AppHandle) {
    tutup_satu(app, "perbarui");
    gelembung(app, "ingat");
}

/// Kotak kecil di pojok kanan bawah. Tidak pernah merebut ketikan dari jendela lain.
fn gelembung(app: &AppHandle, label: &str) {
    if app.get_webview_window(label).is_some() {
        return;
    }
    let (l, t) = (380.0, 144.0);
    let Ok(Some(m)) = app.primary_monitor() else { return };
    let (k, a) = (m.scale_factor(), m.work_area());
    let Ok(w) = WebviewWindowBuilder::new(app, label, WebviewUrl::App(format!("{label}.html").into())).title("Kucing Lucu").inner_size(l, t).decorations(false).transparent(true).shadow(false).always_on_top(true).skip_taskbar(true).resizable(false).focused(false).visible(false).build() else { return };
    let _ = w.set_position(tauri::PhysicalPosition::new(a.position.x + a.size.width as i32 - ((l + 13.0) * k) as i32, a.position.y + a.size.height as i32 - (t * k) as i32));
    let _ = w.show();
}

fn setelan(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("setelan") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let _ = WebviewWindowBuilder::new(app, "setelan", WebviewUrl::App("index.html".into())).title("Kucing Lucu").inner_size(440.0, 720.0).min_inner_size(360.0, 480.0).center().build();
}

/// Kucing kecil yang mengejar kursor. Jendelanya tembus klik, jadi tidak pernah menghalangi pekerjaan.
fn kejar(app: AppHandle) {
    let (mut kucing, mut lama, mut klik_lama, mut sebelum) = (None::<ikut::Ikut>, None, false, Instant::now());
    let (mut cek, mut boleh, mut ukuran, mut ikut, mut ketik) = (None::<Instant>, false, 0.0, true, true);
    let mut ketukan = sistem::Ketukan::default();
    loop {
        if cek.map_or(true, |c| c.elapsed().as_millis() > 900) {
            cek = Some(Instant::now());
            let nyala;
            (nyala, ikut, ketik) = {
                let d = app.state::<Data>();
                let i = d.lock().unwrap();
                let s = &i.setelan;
                ((s.ikut || s.ketik) && i.jam.istirahat.is_none(), s.ikut, s.ketik)
            };
            boleh = nyala && !sistem::sibuk();
        }
        let jendela = app.get_webview_window("ikut");
        if !boleh {
            if let Some(w) = jendela { let _ = w.destroy(); }
            kucing = None;
            thread::sleep(Duration::from_millis(500));
            continue;
        }
        let Some((mut x, mut y, mut tekan)) = sistem::kursor() else { thread::sleep(Duration::from_millis(500)); continue };
        let mau = app.state::<Data>().lock().unwrap().setelan.ukuran as f64;
        let Some(w) = jendela else {
            (lama, ukuran) = (None, mau);
            if let Ok(w) = WebviewWindowBuilder::new(&app, "ikut", WebviewUrl::App("ikut.html".into())).title("Kucing Lucu").inner_size(ukuran * LEBAR, ukuran).decorations(false).transparent(true).shadow(false).always_on_top(true).skip_taskbar(true).resizable(false).focused(false).visible(false).build() {
                let _ = w.set_ignore_cursor_events(true);
                let _ = w.set_position(tauri::PhysicalPosition::new(x as i32, y as i32));
                let _ = w.show();
            }
            thread::sleep(Duration::from_millis(300));
            continue;
        };
        if mau != ukuran {
            (lama, ukuran) = (None, mau);
            let _ = w.set_size(tauri::LogicalSize::new(ukuran * LEBAR, ukuran));
        }
        let k = w.scale_factor().unwrap_or(1.0);
        // Tidak mengejar kursor: duduk di pojok kanan bawah, menunggu ada yang mengetik.
        if !ikut {
            let Ok(Some(m)) = app.primary_monitor() else { thread::sleep(Duration::from_millis(500)); continue };
            let (a, u) = (m.work_area(), ukuran * k / 2.0);
            (x, y, tekan) = (a.position.x as f64 + a.size.width as f64 - u * LEBAR, a.position.y as f64 + a.size.height as f64 - u, false);
            if let Some(i) = kucing.as_mut() { (i.x, i.y) = (x, y) }
        }
        let i = kucing.get_or_insert_with(|| if ikut { ikut::Ikut::baru(x + 200.0 * k, y + 100.0 * k) } else { ikut::Ikut::baru(x, y) });
        let n = if ketik { ketukan.baru() } else { 0 };
        if n > 0 {
            i.ketuk();
            app.state::<Data>().lock().unwrap().catatan.ketukan += n as u64;
            let _ = app.emit_to("ikut", "ketuk", n);
        }
        let dt = sebelum.elapsed().as_secs_f64().min(0.1);
        sebelum = Instant::now();
        let awal = (i.x as i32, i.y as i32);
        let g = i.langkah(x, y, tekan && !klik_lama, k * ukuran / 128.0, dt);
        klik_lama = tekan;
        if awal != (i.x as i32, i.y as i32) || lama.is_none() {
            let u = ukuran * k / 2.0;
            let _ = w.set_position(tauri::PhysicalPosition::new((i.x - u * LEBAR) as i32, (i.y - u) as i32));
        }
        if lama != Some(g) {
            let _ = app.emit_to("ikut", "gerak", g);
            lama = Some(g);
        }
        // Saat kucingnya diam cukup dilihat sesekali, supaya hemat baterai.
        thread::sleep(Duration::from_millis(match g.gaya { ikut::Gaya::Jalan | ikut::Gaya::Lari => 12, ikut::Gaya::Tidur => 60, _ => 25 }));
    }
}

fn detak(app: AppHandle) {
    let mut sebelum = SystemTime::now();
    let mut ikon = String::new();
    let mut ketukan = app.state::<Data>().lock().unwrap().catatan.ketukan;
    let mut catat_lagi = Instant::now();
    loop {
        thread::sleep(Duration::from_secs(1));
        let kini = SystemTime::now();
        let lewat = kini.duration_since(sebelum).map_or(1, |x| x.as_secs_f64().round() as u64);
        if lewat == 0 {
            continue;
        }
        sebelum = kini;
        let (aksi, teks, sedang) = {
            let d = app.state::<Data>();
            let mut i = d.lock().unwrap();
            let s = i.setelan.clone();
            // Dimatikan: hitungan berhenti, tetapi istirahat yang sudah berjalan tetap selesai pada waktunya.
            let aksi = if s.jaga || i.jam.istirahat.is_some() { i.jam.tik(lewat, sistem::diam(), sistem::sibuk(), &s) } else { None };
            let teks = match (i.jam.istirahat, i.jam.libur) {
                (None, _) if !s.jaga => "Kucing Lucu".to_string(),
                (Some(_), _) => "Sedang istirahat".to_string(),
                (_, l) if l > 0 => format!("Oren libur {} menit lagi", l.div_ceil(60)),
                _ => format!("Oren datang {} menit lagi", i.jam.sisa(&s).div_ceil(60)),
            };
            (aksi, teks, i.jam.istirahat.is_some())
        };
        match aksi {
            Some(Aksi::Ingatkan) => ingatkan(&app),
            Some(Aksi::Mulai) => { tutup_satu(&app, "ingat"); tutup_satu(&app, "perbarui"); tampilkan(&app) }
            Some(Aksi::Selesai) => tutup(&app),
            None => {
                // Jaring pengaman: layar tidak boleh tertutup di luar waktu istirahat.
                if !sedang { tutup(&app) }
            }
        }
        if catat_lagi.elapsed().as_secs() >= 60 {
            catat_lagi = Instant::now();
            let c = app.state::<Data>().lock().unwrap().catatan.clone();
            if c.ketukan != ketukan {
                ketukan = c.ketukan;
                let _ = catat(&app, CATATAN, &c);
            }
        }
        if teks != ikon {
            if let Some(t) = app.tray_by_id("oren") {
                let _ = t.set_tooltip(Some(&teks));
            }
            ikon = teks;
        }
    }
}

fn segarkan_bacaan(app: AppHandle) {
    loop {
        let ada = bacaan::ambil();
        let jeda = if ada.is_some() { 6 * 3600 } else { 600 };
        if let Some(t) = ada {
            app.state::<Data>().lock().unwrap().bacaan = t;
            let _ = app.emit("bacaan", ());
        }
        let mulai = Instant::now();
        while mulai.elapsed().as_secs() < jeda {
            thread::sleep(Duration::from_secs(60));
        }
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| { let a = app.clone(); thread::spawn(move || setelan(&a)); }))
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--diam"])))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(Data::default())
        .invoke_handler(tauri::generate_handler![keadaan, simpan, ukur, istirahat, selesai, tunda, libur, tulisan, buka, perbarui::cek_versi, perbarui::pasang_versi, perbarui::nanti])
        .setup(|app| {
            let h = app.handle().clone();
            let baru = berkas(&h, SETELAN).map_or(true, |b| !b.exists());
            {
                let d = h.state::<Data>();
                let mut i = d.lock().unwrap();
                i.catatan = muat(&h, CATATAN).unwrap_or_default();
                if let Some(s) = muat::<Setelan>(&h, SETELAN) {
                    i.setelan = s.rapi();
                }
            }
            let m = |id: &str, t: &str| MenuItem::with_id(app, id, t, true, None::<&str>);
            let menu = Menu::with_items(app, &[&m("ikut", "Kucing ikut kursor: nyala/mati")?, &m("istirahat", "Istirahat sekarang")?, &m("libur", "Liburkan Oren 1 jam")?, &m("setelan", "Pengaturan")?, &PredefinedMenuItem::separator(app)?, &m("web", "Buka KucingLucu.net")?, &m("keluar", "Keluar")?])?;
            TrayIconBuilder::with_id("oren").icon(app.default_window_icon().unwrap().clone()).tooltip("Kucing Lucu").menu(&menu).show_menu_on_left_click(false)
                .on_menu_event(|app, e| {
                    let (a, id) = (app.clone(), e.id.as_ref().to_string());
                    thread::spawn(move || match id.as_str() {
                        "ikut" => {
                            let s = {
                                let d = a.state::<Data>();
                                let mut i = d.lock().unwrap();
                                i.setelan.ikut = !i.setelan.ikut;
                                i.setelan.clone()
                            };
                            let _ = catat(&a, SETELAN, &s);
                            let _ = a.emit("berubah", ());
                        }
                        "istirahat" => mulai(&a),
                        "libur" => tauri::async_runtime::block_on(libur(a, true)),
                        "setelan" => setelan(&a),
                        "web" => { let _ = a.opener().open_url("https://www.kucinglucu.net/?utm_source=kucing-lucu&utm_medium=aplikasi", None::<&str>); }
                        "keluar" => a.exit(0),
                        _ => {}
                    });
                })
                .on_tray_icon_event(|t, e| if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                    let a = t.app_handle().clone();
                    thread::spawn(move || setelan(&a));
                }).build(app)?;
            // Dibuka sendiri oleh pengguna: tampilkan pengaturan. Menyala bersama Windows: diam di pojok.
            if baru || !std::env::args().any(|a| a == "--diam") {
                setelan(&h);
            }
            let (a, b, c, p) = (h.clone(), h.clone(), h.clone(), h.clone());
            thread::spawn(move || perbarui::jaga(p));
            thread::spawn(move || kejar(c));
            // Hanya di versi uji: tutup layar 12 detik tanpa menunggu waktu kerja habis.
            #[cfg(debug_assertions)]
            if std::env::var_os("KL_UJI").is_some() {
                let u = h.clone();
                thread::spawn(move || {
                    thread::sleep(Duration::from_secs(6));
                    ingatkan(&u);
                    thread::sleep(Duration::from_secs(4));
                    mulai(&u);
                    u.state::<Data>().lock().unwrap().jam.istirahat = Some(12);
                });
            }
            thread::spawn(move || detak(a));
            thread::spawn(move || segarkan_bacaan(b));
            Ok(())
        })
        .on_window_event(|w, e| if let WindowEvent::CloseRequested { api, .. } = e {
            if w.label().starts_with("kucing-") { api.prevent_close() }
        })
        .build(tauri::generate_context!()).expect("Kucing Lucu gagal dibuka")
        .run(|_, e| if let tauri::RunEvent::ExitRequested { api, code: None, .. } = e { api.prevent_exit() });
}
