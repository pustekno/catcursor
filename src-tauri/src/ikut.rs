//! Gerak kucing yang mengejar kursor. Hanya hitungan, supaya bisa dites tanpa layar.
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Gaya {
    Duduk,
    Jalan,
    Lari,
    Terkam,
    Ketik,
    Tidur,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Gerak {
    pub gaya: Gaya,
    pub kiri: bool,
}

/// Berhenti di jarak ini supaya kursornya tidak tertutup badan kucing.
const DEKAT: f64 = 92.0;
const MULAI_KEJAR: f64 = 138.0;
const MENGANTUK: f64 = 20.0;
/// Tetap di depan papan ketiknya selama jeda antar kata.
const MASIH_KETIK: f64 = 1.5;

pub struct Ikut {
    pub x: f64,
    pub y: f64,
    kejar: bool,
    kiri: bool,
    diam: f64,
    terkam: f64,
    ketik: f64,
    kursor: (f64, f64),
}

impl Ikut {
    pub fn baru(x: f64, y: f64) -> Self {
        Self { x, y, kejar: false, kiri: false, diam: 0.0, terkam: 0.0, ketik: 0.0, kursor: (x, y) }
    }

    pub fn ketuk(&mut self) {
        self.ketik = MASIH_KETIK;
        self.diam = 0.0;
    }

    /// `k` skala layar, `dt` detik sejak langkah sebelumnya.
    pub fn langkah(&mut self, kx: f64, ky: f64, klik: bool, k: f64, dt: f64) -> Gerak {
        let (dx, dy) = (kx - self.x, ky - self.y);
        let jarak = dx.hypot(dy) / k;
        if self.kursor == (kx, ky) && !klik { self.diam += dt } else { self.diam = 0.0 }
        self.kursor = (kx, ky);
        self.terkam = (self.terkam - dt).max(0.0);
        self.ketik = (self.ketik - dt).max(0.0);
        if klik && jarak < MULAI_KEJAR * 1.5 {
            self.terkam = 0.45;
        }
        self.kejar = if self.kejar { jarak > DEKAT } else { jarak > MULAI_KEJAR };
        // Sedikit kelonggaran, supaya tidak bolak-balik badan saat kursor tepat di atasnya.
        if dx.abs() > 12.0 * k {
            self.kiri = dx < 0.0;
        }
        let gaya = if self.kejar {
            let laju = (jarak * 3.2).clamp(150.0, 1500.0);
            let maju = (laju * dt).min(jarak - DEKAT + 1.0) / jarak;
            self.x += dx * maju;
            self.y += dy * maju;
            if laju > 480.0 { Gaya::Lari } else { Gaya::Jalan }
        } else if self.terkam > 0.0 {
            Gaya::Terkam
        } else if self.ketik > 0.0 {
            Gaya::Ketik
        } else if self.diam > MENGANTUK {
            Gaya::Tidur
        } else {
            Gaya::Duduk
        };
        Gerak { gaya, kiri: self.kiri }
    }
}

#[cfg(test)]
mod tes {
    use super::*;

    #[test]
    fn mengejar_lalu_duduk_di_dekat_kursor() {
        let mut i = Ikut::baru(0.0, 0.0);
        assert_eq!(i.langkah(1000.0, 0.0, false, 1.0, 0.016).gaya, Gaya::Lari);
        for _ in 0..600 { i.langkah(1000.0, 0.0, false, 1.0, 0.016); }
        let g = i.langkah(1000.0, 0.0, false, 1.0, 0.016);
        assert_eq!(g, Gerak { gaya: Gaya::Duduk, kiri: false });
        assert!((1000.0 - i.x - DEKAT).abs() < 5.0, "{}", i.x);
        assert!(i.langkah(500.0, 0.0, false, 1.0, 0.016).kiri);
    }

    #[test]
    fn menerkam_saat_klik_dan_tidur_saat_lama_diam() {
        let mut i = Ikut::baru(0.0, 0.0);
        i.langkah(50.0, 0.0, false, 1.0, 0.016);
        assert_eq!(i.langkah(50.0, 0.0, true, 1.0, 0.016).gaya, Gaya::Terkam);
        for _ in 0..21 { i.langkah(50.0, 0.0, false, 1.0, 1.0); }
        assert_eq!(i.langkah(50.0, 0.0, false, 1.0, 0.016).gaya, Gaya::Tidur);
        assert_eq!(i.langkah(52.0, 0.0, false, 1.0, 0.016).gaya, Gaya::Duduk);
    }

    #[test]
    fn mengetik_membangunkan_dan_berhenti_sendiri() {
        let mut i = Ikut::baru(0.0, 0.0);
        for _ in 0..21 { i.langkah(50.0, 0.0, false, 1.0, 1.0); }
        i.ketuk();
        assert_eq!(i.langkah(50.0, 0.0, false, 1.0, 0.016).gaya, Gaya::Ketik);
        assert_eq!(i.langkah(900.0, 0.0, false, 1.0, 0.016).gaya, Gaya::Lari);
        let mut i = Ikut::baru(0.0, 0.0);
        i.ketuk();
        i.langkah(50.0, 0.0, false, 1.0, 1.0);
        assert_eq!(i.langkah(50.0, 0.0, false, 1.0, 1.0).gaya, Gaya::Duduk);
    }
}
