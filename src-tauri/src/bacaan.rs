//! Dracing, meme, dan artikel dari kucinglucu.net.
use serde::{Deserialize, Serialize};
use std::{io::Read, time::Duration};

const FEED: &str = "https://www.kucinglucu.net/aplikasi/feed.json";
/// Cadangan kalau alamat di atas bermasalah: judul artikel saja, tanpa gambar.
const RSS: &str = "https://www.kucinglucu.net/feed/";
const PALING_BESAR: u64 = 2 * 1024 * 1024;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Tulisan {
    pub judul: String,
    pub url: String,
    pub gambar: Option<String>,
    pub durasi: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Bacaan {
    pub dracing: Vec<Tulisan>,
    pub meme: Vec<Tulisan>,
    pub artikel: Vec<Tulisan>,
}

impl Bacaan {
    fn kosong(&self) -> bool {
        self.dracing.is_empty() && self.meme.is_empty() && self.artikel.is_empty()
    }
}

pub fn ambil() -> Option<Bacaan> {
    // Hanya di versi uji: baca isi dari berkas.
    #[cfg(debug_assertions)]
    if let Some(b) = std::env::var_os("KL_FEED").and_then(|f| std::fs::read_to_string(f).ok()) {
        return urai_json(&b);
    }
    unduh(FEED).and_then(|i| urai_json(&i))
        .or_else(|| unduh(RSS).map(|i| Bacaan { artikel: urai(&i), ..Default::default() }).filter(|b| !b.kosong()))
}

fn urai_json(isi: &str) -> Option<Bacaan> {
    let mut b: Bacaan = serde_json::from_str(isi).ok()?;
    for d in [&mut b.dracing, &mut b.meme, &mut b.artikel] {
        d.retain(|t| !t.judul.is_empty() && sah(&t.url));
        d.iter_mut().for_each(|t| t.gambar = t.gambar.take().filter(|g| sah(g)));
    }
    Some(b).filter(|b| !b.kosong())
}

fn unduh(url: &str) -> Option<String> {
    let mut isi = String::new();
    ureq::AgentBuilder::new().timeout(Duration::from_secs(15)).user_agent(concat!("KucingLucu/", env!("CARGO_PKG_VERSION"))).build()
        .get(url).call().ok()?.into_reader().take(PALING_BESAR).read_to_string(&mut isi).ok()?;
    Some(isi)
}

/// Hanya halaman kucinglucu.net yang boleh dibuka dari aplikasi.
pub fn sah(url: &str) -> bool {
    ["https://www.kucinglucu.net/", "https://kucinglucu.net/"].iter().any(|a| url.starts_with(a)) && !url.contains(|c: char| c.is_control() || c.is_whitespace() || c == '"')
}

fn urai(xml: &str) -> Vec<Tulisan> {
    use quick_xml::{events::Event, Reader};
    let mut r = Reader::from_str(xml);
    let (mut hasil, mut dalam, mut tag, mut judul, mut url) = (vec![], false, String::new(), String::new(), String::new());
    loop {
        match r.read_event() {
            Ok(Event::Start(e)) => {
                tag = String::from_utf8_lossy(e.name().as_ref()).into_owned();
                if tag == "item" {
                    dalam = true;
                    judul.clear();
                    url.clear();
                }
            }
            Ok(Event::Text(t)) if dalam => {
                let t = t.unescape().map(|t| t.into_owned()).unwrap_or_default();
                match tag.as_str() { "title" => judul.push_str(&t), "link" => url.push_str(&t), _ => {} }
            }
            Ok(Event::CData(t)) if dalam && tag == "title" => judul.push_str(&String::from_utf8_lossy(&t)),
            Ok(Event::End(e)) => {
                tag.clear();
                if e.name().as_ref() == b"item" {
                    dalam = false;
                    let (j, u) = (judul.trim(), url.trim());
                    if !j.is_empty() && sah(u) {
                        hasil.push(Tulisan { judul: j.into(), url: u.into(), ..Default::default() });
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => return hasil,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tes {
    use super::*;

    #[test]
    fn hanya_tulisan_dari_situs_sendiri() {
        let x = "<rss><channel><title>Situs</title><link>https://www.kucinglucu.net</link>\
            <item><title>Kucing &amp; Anjing</title><link>https://www.kucinglucu.net/a/</link></item>\
            <item><title><![CDATA[Oren <3]]></title><link> https://www.kucinglucu.net/b/ </link></item>\
            <item><title>Jahat</title><link>https://www.kucinglucu.net.jahat.com/</link></item></channel></rss>";
        assert_eq!(urai(x), vec![Tulisan { judul: "Kucing & Anjing".into(), url: "https://www.kucinglucu.net/a/".into(), ..Default::default() }, Tulisan { judul: "Oren <3".into(), url: "https://www.kucinglucu.net/b/".into(), ..Default::default() }]);
        assert!(urai("bukan xml <<<").is_empty());
        assert!(!sah("file:///c:/windows") && !sah("https://www.kucinglucu.net/a b"));
    }

    #[test]
    fn isi_bergambar_disaring() {
        let b = urai_json(r#"{"dracing":[{"judul":"Oyen","url":"https://www.kucinglucu.net/dracing/oyen","gambar":"https://www.kucinglucu.net/p.jpg","durasi":"1:10"}],
            "artikel":[{"judul":"Asing","url":"https://jahat.com/"},{"judul":"Kaget","url":"https://www.kucinglucu.net/k/","gambar":"https://jahat.com/x.jpg","baru":1}]}"#).unwrap();
        assert_eq!(b.dracing[0].durasi.as_deref(), Some("1:10"));
        assert_eq!((b.artikel.len(), b.artikel[0].gambar.clone()), (1, None));
        assert!(urai_json("{}").is_none() && urai_json("<html>").is_none());
    }
}
