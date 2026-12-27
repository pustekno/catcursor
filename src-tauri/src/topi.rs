//! Topi yang terbuka dengan membaca di kucinglucu.net.
use serde::{Deserialize, Serialize};

/// Kode, nama, dan banyaknya halaman berbeda yang perlu dibuka.
pub const TOPI: [(&str, &str, usize); 5] = [("pita", "Pita", 0), ("pesta", "Topi pesta", 1), ("caping", "Caping", 3), ("koki", "Topi koki", 7), ("mahkota", "Mahkota", 15)];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Catatan {
    pub dibaca: Vec<String>,
    pub ketukan: u64,
    /// Detik Unix saat versi baru terakhir ditawarkan.
    pub ditawari: u64,
}

#[derive(Debug, Serialize)]
pub struct Topi {
    kode: &'static str,
    nama: &'static str,
    kurang: usize,
}

impl Catatan {
    /// Halaman yang sama hanya dihitung sekali. Mengembalikan nama topi yang baru terbuka.
    pub fn baca(&mut self, url: &str) -> Option<&'static str> {
        let banyak = TOPI.iter().map(|t| t.2).max().unwrap_or(0);
        if self.dibaca.len() >= banyak || self.dibaca.iter().any(|u| u == url) {
            return None;
        }
        self.dibaca.push(url.into());
        TOPI.iter().find(|t| t.2 == self.dibaca.len()).map(|t| t.1)
    }

    pub fn boleh(&self, kode: &str) -> bool {
        TOPI.iter().any(|t| t.0 == kode && t.2 <= self.dibaca.len())
    }

    pub fn daftar(&self) -> Vec<Topi> {
        TOPI.iter().map(|&(kode, nama, perlu)| Topi { kode, nama, kurang: perlu.saturating_sub(self.dibaca.len()) }).collect()
    }
}

#[cfg(test)]
mod tes {
    use super::*;

    #[test]
    fn topi_terbuka_dari_halaman_yang_berbeda() {
        let mut c = Catatan::default();
        assert!(c.boleh("pita") && !c.boleh("pesta") && !c.boleh("ngawur"));
        assert_eq!(c.baca("a"), Some("Topi pesta"));
        assert_eq!(c.baca("a"), None);
        assert_eq!(c.baca("b"), None);
        assert_eq!(c.daftar()[2].kurang, 1);
        assert_eq!(c.baca("c"), Some("Caping"));
        assert!(c.boleh("caping") && !c.boleh("koki"));
        for n in 0..50 { c.baca(&n.to_string()); }
        assert!(c.boleh("mahkota") && c.dibaca.len() == 15);
    }
}
