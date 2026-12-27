//! Hitungan kerja dan istirahat. Tidak menyentuh layar, supaya bisa dites sendiri.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Setelan {
    pub ikut: bool,
    /// Kucing ikut mengetuk papan ketik kecilnya. Tanpa `ikut`, kucingnya duduk di pojok layar.
    pub ketik: bool,
    pub topi: String,
    pub warna: String,
    pub ukuran: u32,
    pub jaga: bool,
    pub kerja: u64,
    pub istirahat: u64,
    pub bacaan: bool,
    pub tunggu_layar_penuh: bool,
}

/// Tinggi kucing paling kecil dan paling besar. Sama dengan batas penggeser di index.html.
pub const UKURAN: (u32, u32) = (48, 200);

impl Default for Setelan {
    fn default() -> Self {
        Self { ikut: true, ketik: true, topi: String::new(), warna: "hitam".into(), ukuran: 96, jaga: true, kerja: 45, istirahat: 5, bacaan: true, tunggu_layar_penuh: true }
    }
}

impl Setelan {
    pub fn rapi(mut self) -> Self {
        self.kerja = self.kerja.clamp(5, 180);
        self.ukuran = self.ukuran.clamp(UKURAN.0, UKURAN.1);
        if !["oren", "hitam", "putih", "abu"].contains(&self.warna.as_str()) {
            self.warna = "oren".into();
        }
        self.istirahat = self.istirahat.clamp(1, 30);
        self
    }
}

#[derive(Debug, PartialEq)]
pub enum Aksi {
    Ingatkan,
    Mulai,
    Selesai,
}

/// Tanpa ketikan dan gerakan tetikus selama ini, detiknya tidak dihitung kerja.
const DIAM: u64 = 60;
const PERINGATAN: u64 = 60;
pub const TUNDA: u64 = 5 * 60;

#[derive(Default)]
pub struct Jam {
    pub kerja: u64,
    /// Sisa detik istirahat; None berarti sedang kerja.
    pub istirahat: Option<u64>,
    /// Sisa detik saat Oren diminta libur.
    pub libur: u64,
    pub sudah_tunda: bool,
    diingatkan: bool,
}

impl Jam {
    /// Dipanggil tiap detik. `lewat` lebih dari satu kalau laptop baru bangun dari tidur.
    pub fn tik(&mut self, lewat: u64, diam: u64, sibuk: bool, s: &Setelan) -> Option<Aksi> {
        if let Some(sisa) = self.istirahat {
            if sisa <= lewat {
                self.ulang();
                return Some(Aksi::Selesai);
            }
            self.istirahat = Some(sisa - lewat);
            return None;
        }
        if self.libur > 0 {
            self.libur = self.libur.saturating_sub(lewat);
            return None;
        }
        // Sudah istirahat sendiri: menjauh dari laptop, atau laptopnya tidur.
        if diam >= s.istirahat * 60 || lewat >= s.istirahat * 60 {
            self.ulang();
            return None;
        }
        if diam < DIAM {
            self.kerja += lewat.min(DIAM);
        }
        let batas = s.kerja * 60;
        if self.kerja >= batas {
            if sibuk && s.tunggu_layar_penuh {
                return None;
            }
            self.mulai(s);
            return Some(Aksi::Mulai);
        }
        if !self.diingatkan && self.kerja + PERINGATAN >= batas && !(sibuk && s.tunggu_layar_penuh) {
            self.diingatkan = true;
            return Some(Aksi::Ingatkan);
        }
        None
    }

    pub fn mulai(&mut self, s: &Setelan) {
        self.istirahat = Some(s.istirahat * 60);
    }

    pub fn ulang(&mut self) {
        *self = Self { libur: self.libur, ..Self::default() };
    }

    /// Sekali saja per putaran, supaya istirahatnya tetap terjadi.
    pub fn tunda(&mut self, s: &Setelan) -> bool {
        if self.sudah_tunda || self.istirahat.is_some() {
            return false;
        }
        self.sudah_tunda = true;
        self.diingatkan = false;
        self.kerja = (s.kerja * 60).saturating_sub(TUNDA + PERINGATAN);
        true
    }

    pub fn sisa(&self, s: &Setelan) -> u64 {
        (s.kerja * 60).saturating_sub(self.kerja)
    }
}

#[cfg(test)]
mod tes {
    use super::*;

    fn s() -> Setelan {
        Setelan { kerja: 10, istirahat: 2, ..Default::default() }
    }

    fn jalan(j: &mut Jam, n: u64, diam: u64, sibuk: bool) -> Vec<(u64, Aksi)> {
        (1..=n).filter_map(|i| j.tik(1, diam, sibuk, &s()).map(|a| (i, a))).collect()
    }

    #[test]
    fn mengingatkan_lalu_menutup_lalu_selesai() {
        let mut j = Jam::default();
        assert_eq!(jalan(&mut j, 720, 0, false), vec![(540, Aksi::Ingatkan), (600, Aksi::Mulai), (720, Aksi::Selesai)]);
        assert_eq!(j.sisa(&s()), 600);
    }

    #[test]
    fn diam_tidak_dihitung_dan_menjauh_lama_mengulang() {
        let mut j = Jam::default();
        jalan(&mut j, 300, 0, false);
        jalan(&mut j, 50, 90, false);
        assert_eq!(j.kerja, 300);
        jalan(&mut j, 1, 120, false);
        assert_eq!(j.kerja, 0);
    }

    #[test]
    fn laptop_bangun_tidur_dianggap_sudah_istirahat() {
        let mut j = Jam::default();
        jalan(&mut j, 590, 0, false);
        assert_eq!(j.tik(3600, 0, false, &s()), None);
        assert_eq!(j.kerja, 0);
        j.mulai(&s());
        assert_eq!(j.tik(3600, 0, false, &s()), Some(Aksi::Selesai));
    }

    #[test]
    fn layar_penuh_ditunggu_sampai_selesai() {
        let mut j = Jam::default();
        assert!(jalan(&mut j, 700, 0, true).is_empty());
        assert_eq!(j.tik(1, 0, false, &s()), Some(Aksi::Mulai));
    }

    #[test]
    fn tunda_hanya_sekali() {
        let mut j = Jam::default();
        jalan(&mut j, 545, 0, false);
        assert!(j.tunda(&s()));
        assert!(!j.tunda(&s()));
        assert_eq!(jalan(&mut j, 360, 0, false), vec![(300, Aksi::Ingatkan), (360, Aksi::Mulai)]);
    }

    #[test]
    fn ukuran_dibatasi_dan_yang_lama_tetap() {
        let u = |ukuran| Setelan { ukuran, ..Default::default() }.rapi().ukuran;
        assert_eq!((u(0), u(48), u(128), u(176), u(999)), (48, 48, 128, 176, 200));
    }

    #[test]
    fn libur_menghentikan_hitungan() {
        let mut j = Jam { libur: 100, ..Default::default() };
        jalan(&mut j, 100, 0, false);
        assert_eq!((j.kerja, j.libur), (0, 0));
        jalan(&mut j, 1, 0, false);
        assert_eq!(j.kerja, 1);
    }
}
