//! Versi baru dari kucinglucu.net. Berkasnya hanya dipasang kalau tanda tangannya cocok dengan `pubkey` di tauri.conf.json.
use crate::{catat, gelembung, sistem, tutup_satu, Data, CATATAN};
use serde::Serialize;
use std::{sync::atomic::{AtomicBool, Ordering}, thread, time::{Duration, SystemTime, UNIX_EPOCH}};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

const SEHARI: u64 = 24 * 3600;
/// Detik tanpa ketikan dan gerakan tetikus sebelum versi baru ditawarkan.
const JEDA: u64 = 3;

#[derive(Clone, Debug, Serialize)]
pub struct Versi {
    versi: String,
    catatan: Option<String>,
}

static SEDANG: AtomicBool = AtomicBool::new(false);

fn kini() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Dihitung dua arah, supaya jam komputer yang pernah salah tidak menahan pemberitahuan selamanya.
fn sudah_sehari(kini: u64, lalu: u64) -> bool {
    kini.abs_diff(lalu) >= SEHARI
}

async fn cari(app: &AppHandle) -> Result<Option<Update>, String> {
    let u = app.updater_builder().timeout(Duration::from_secs(30)).build().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())?;
    app.state::<Data>().lock().unwrap().versi_baru = u.as_ref().map(|u| Versi { versi: u.version.clone(), catatan: u.body.clone().filter(|c| !c.trim().is_empty()) });
    let _ = app.emit("versi", ());
    Ok(u)
}

/// `true` kalau ada versi baru.
#[tauri::command]
pub async fn cek_versi(app: AppHandle) -> Result<bool, String> {
    cari(&app).await.map(|u| u.is_some())
}

/// Mengunduh lalu memasang. Kalau berhasil, aplikasi tertutup di sini dan dibuka lagi oleh pemasangnya.
#[tauri::command]
pub async fn pasang_versi(app: AppHandle) -> Result<(), String> {
    if SEDANG.swap(true, Ordering::SeqCst) {
        return Ok(());
    }
    let hasil = pasang(&app).await;
    SEDANG.store(false, Ordering::SeqCst);
    hasil
}

async fn pasang(app: &AppHandle) -> Result<(), String> {
    let mut u = cari(app).await?.ok_or("Versi ini sudah yang terbaru")?;
    // Batas 30 detik tadi hanya untuk mengecek; internet pelan butuh lebih lama untuk mengunduh.
    u.timeout = Some(Duration::from_secs(15 * 60));
    let (a, mut masuk, mut lama) = (app.clone(), 0u64, 101);
    let isi = u.download(move |n, total| {
        masuk += n as u64;
        let persen = total.filter(|t| *t > 0).map_or(0, |t| (masuk * 100 / t).min(100));
        if persen != lama {
            lama = persen;
            let _ = a.emit("unduhan", persen);
        }
    }, || {}).await.map_err(|e| e.to_string())?;
    let c = app.state::<Data>().lock().unwrap().catatan.clone();
    let _ = catat(app, CATATAN, &c);
    u.install(isi).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn nanti(app: AppHandle) {
    if !SEDANG.load(Ordering::SeqCst) {
        tutup_satu(&app, "perbarui");
    }
}

fn boleh_menawarkan(app: &AppHandle) -> bool {
    let d = app.state::<Data>();
    let i = d.lock().unwrap();
    i.versi_baru.is_some() && i.jam.istirahat.is_none() && sudah_sehari(kini(), i.catatan.ditawari) && sistem::diam() >= JEDA && !sistem::sibuk()
}

/// Mengecek saat aplikasi dibuka lalu tiap hari, dan menawarkan paling sering sekali sehari.
pub fn jaga(app: AppHandle) {
    let mut dicek = 0;
    thread::sleep(Duration::from_secs(20));
    loop {
        if sudah_sehari(kini(), dicek) {
            // Gagal, misalnya internet putus: dicoba lagi sejam kemudian.
            let berhasil = tauri::async_runtime::block_on(cari(&app)).is_ok();
            dicek = if berhasil { kini() } else { kini() - SEHARI + 3600 };
        }
        if boleh_menawarkan(&app) {
            // Yang sedang melihat jendela utama sudah melihat tombolnya di sana.
            let terlihat = app.get_webview_window("setelan").is_some_and(|w| w.is_focused().unwrap_or(false));
            let c = {
                let d = app.state::<Data>();
                let mut i = d.lock().unwrap();
                i.catatan.ditawari = kini();
                i.catatan.clone()
            };
            let _ = catat(&app, CATATAN, &c);
            if !terlihat {
                gelembung(&app, "perbarui");
            }
        }
        // Menunggu orang berhenti mengetik perlu sering dilihat; selain itu cukup sekali semenit.
        let ada = app.state::<Data>().lock().unwrap().versi_baru.is_some();
        thread::sleep(Duration::from_secs(if ada { 2 } else { 60 }));
    }
}

#[cfg(test)]
mod tes {
    use super::*;

    #[test]
    fn ditawarkan_sekali_sehari() {
        assert!(sudah_sehari(1_800_000_000, 0));
        assert!(!sudah_sehari(1_800_000_000, 1_800_000_000 - SEHARI + 1));
        assert!(sudah_sehari(1_800_000_000, 1_800_000_000 - SEHARI));
        assert!(sudah_sehari(1_800_000_000, 1_900_000_000));
    }
}
