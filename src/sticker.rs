//! GLI STICKER: le quattro forme che hanno, riconosciute da cio' che c'e' dentro. Si legge un quadro per volta, e a sticker fermo non resta niente:
//! - WebP, fermo o animato (Telegram e WhatsApp): lo legge `image`;
//! - disegno vettoriale (Lottie): `.tgs` di Telegram, compresso, e `.was` di WhatsApp, uno zip: lo disegna ThorVG (`strumenti/thorvg`);
//! - video WebM in VP9 (Telegram): la trasparenza e' un secondo filmato, che i lettori di sistema non guardano: lo legge `rusty_vp9`.
use std::ffi::{c_char, c_int, c_void};
use std::io::{Cursor, Read};
use std::time::Duration;

use image::{AnimationDecoder, RgbaImage};

/// Uno sticker aperto non puo' chiedere piu' di cosi': il file lo sceglie chi lo manda.
const PESO: u64 = 20 << 20;
const LATO: u32 = 2048;

pub enum Sticker {
    Webp { dati: Vec<u8>, quadri: Option<image::Frames<'static>>, lato: u32, fermo: bool },
    Vettoriale(Vettoriale),
    Video(Box<Video>),
}

impl Sticker {
    /// `lato`: quanto si vede grande, in punti dello schermo. Niente se non si sa leggere.
    pub fn apri(dati: Vec<u8>, lato: u32) -> Option<Sticker> {
        if dati.len() as u64 > PESO { return None }
        match dati.get(..4)? {
            b"RIFF" => {
                let fermo = !image::codecs::webp::WebPDecoder::new(Cursor::new(&dati)).ok()?.has_animation();
                Some(Sticker::Webp { dati, quadri: None, lato, fermo })
            }
            [0x1f, 0x8b, ..] => Vettoriale::apri(&stretto(flate2::read::GzDecoder::new(&dati[..]))?, lato).map(Sticker::Vettoriale),
            b"PK\x03\x04" => Vettoriale::apri(&dallo_zip(&dati)?, lato).map(Sticker::Vettoriale),
            [0x1a, 0x45, 0xdf, 0xa3] => Video::apri(dati, lato).map(|v| Sticker::Video(Box::new(v))),
            [b'{', ..] => Vettoriale::apri(&dati, lato).map(Sticker::Vettoriale),
            _ => None,
        }
    }

    pub fn fermo(&self) -> bool { match self { Sticker::Webp { fermo, .. } => *fermo, Sticker::Vettoriale(v) => v.quanti <= 1.0, Sticker::Video(v) => v.pezzi.len() <= 1 } }

    /// Il prossimo quadro e quanto resta; niente alla fine: la volta dopo ricomincia.
    pub fn prossimo(&mut self) -> Option<(RgbaImage, Duration)> {
        match self {
            Sticker::Webp { dati, quadri, lato, fermo } => {
                if *fermo { return if quadri.take().is_some() { None } else {
                    let i = image::load_from_memory_with_format(dati, image::ImageFormat::WebP).ok()?.into_rgba8();
                    *quadri = Some(image::Frames::new(Box::new(std::iter::empty())));
                    Some((piccola(i, *lato), Duration::from_secs(1)))
                } }
                if quadri.is_none() { *quadri = Some(image::codecs::webp::WebPDecoder::new(Cursor::new(dati.clone())).ok()?.into_frames()) }
                let Some(Ok(q)) = quadri.as_mut()?.next() else { *quadri = None; return None };
                let (n, d) = q.delay().numer_denom_ms();
                let ms = n / d.max(1);
                Some((piccola(q.into_buffer(), *lato), Duration::from_millis(if ms < 10 { 100 } else { ms as u64 })))
            }
            Sticker::Vettoriale(v) => v.prossimo(),
            Sticker::Video(v) => v.prossimo(),
        }
    }
}

fn piccola(i: RgbaImage, lato: u32) -> RgbaImage {
    if i.width().max(i.height()) <= lato { return i }
    image::DynamicImage::from(i).thumbnail(lato, lato).into_rgba8()
}

/// Cio' che esce da un archivio, con un tetto: pochi byte possono diventare giga.
fn stretto(r: impl Read) -> Option<Vec<u8>> {
    let mut v = Vec::new();
    r.take(PESO + 1).read_to_end(&mut v).ok()?;
    (v.len() as u64 <= PESO).then_some(v)
}

/// Dal `.was` di WhatsApp: il disegno e' il file .json piu' grande dentro `animation/`.
fn dallo_zip(d: &[u8]) -> Option<Vec<u8>> {
    let n2 = |i: usize| Some(u16::from_le_bytes(d.get(i..i + 2)?.try_into().ok()?) as usize);
    let n4 = |i: usize| Some(u32::from_le_bytes(d.get(i..i + 4)?.try_into().ok()?) as usize);
    let fine = (0..=d.len().checked_sub(22)?).rev().take(66_000).find(|&i| d[i..].starts_with(b"PK\x05\x06"))?;
    let (quanti, mut i) = (n2(fine + 10)?, n4(fine + 16)?);
    let mut scelto: Option<(usize, usize, usize, usize)> = None;
    for _ in 0..quanti {
        if !d.get(i..)?.starts_with(b"PK\x01\x02") { return None }
        let (come, stretta, larga, nome, altro, nota, dove) = (n2(i + 10)?, n4(i + 20)?, n4(i + 24)?, n2(i + 28)?, n2(i + 30)?, n2(i + 32)?, n4(i + 42)?);
        let chi = d.get(i + 46..i + 46 + nome)?;
        if chi.ends_with(b".json") && scelto.is_none_or(|s| larga > s.2) { scelto = Some((come, stretta, larga, dove)) }
        i += 46 + nome + altro + nota;
    }
    let (come, stretta, _, dove) = scelto?;
    let da = dove + 30 + n2(dove + 26)? + n2(dove + 28)?;
    let dentro = d.get(da..da.checked_add(stretta)?)?;
    match come { 0 => Some(dentro.to_vec()), 8 => stretto(flate2::read::DeflateDecoder::new(dentro)), _ => None }
}

// ---- i disegni vettoriali -----------------------------------------------------------------

type P = *mut c_void;
unsafe extern "C" {
    fn tvg_engine_init(fili: u32) -> c_int;
    fn tvg_swcanvas_create(come: c_int) -> P;
    fn tvg_swcanvas_set_target(tela: P, punti: *mut u32, passo: u32, largo: u32, alto: u32, colori: c_int) -> c_int;
    fn tvg_canvas_destroy(tela: P) -> c_int;
    fn tvg_canvas_add(tela: P, cosa: P) -> c_int;
    fn tvg_canvas_update(tela: P) -> c_int;
    fn tvg_canvas_draw(tela: P, pulisci: bool) -> c_int;
    fn tvg_canvas_sync(tela: P) -> c_int;
    fn tvg_animation_new() -> P;
    fn tvg_animation_del(a: P) -> c_int;
    fn tvg_animation_get_picture(a: P) -> P;
    fn tvg_animation_set_frame(a: P, quale: f32) -> c_int;
    fn tvg_animation_get_total_frame(a: P, quanti: *mut f32) -> c_int;
    fn tvg_animation_get_duration(a: P, secondi: *mut f32) -> c_int;
    fn tvg_picture_load_data(q: P, dati: *const c_char, byte: u32, tipo: *const c_char, cartella: *const c_char, copia: bool) -> c_int;
    fn tvg_picture_set_size(q: P, largo: f32, alto: f32) -> c_int;
    fn tvg_picture_get_size(q: P, largo: *mut f32, alto: *mut f32) -> c_int;
}
const COLORI: c_int = 2;   // TVG_COLORSPACE_ABGR8888S: in memoria rosso, verde, blu, trasparenza

/// ThorVG non e' fatto per piu' fili insieme: questo lucchetto li mette in fila.
static UNO: std::sync::Mutex<bool> = std::sync::Mutex::new(false);

pub struct Vettoriale { tela: P, anima: P, punti: Vec<u32>, largo: u32, alto: u32, quanti: f32, passo: f32, attesa: Duration, ora: f32 }
// SAFETY: i due oggetti sono solo di questa struttura, e ogni chiamata passa dal lucchetto.
unsafe impl Send for Vettoriale {}

impl Vettoriale {
    fn apri(json: &[u8], lato: u32) -> Option<Vettoriale> {
        let mut acceso = UNO.lock().unwrap_or_else(|e| e.into_inner());
        // SAFETY: ogni puntatore vale per la sua chiamata; `punti` non si sposta finche' vive la tela (il Vec non cresce).
        unsafe {
            if !*acceso { *acceso = tvg_engine_init(0) == 0; if !*acceso { return None } }
            let anima = tvg_animation_new();
            let q = tvg_animation_get_picture(anima);
            let (mut w, mut h, mut quanti, mut secondi) = (0f32, 0f32, 0f32, 0f32);
            let bene = tvg_picture_load_data(q, json.as_ptr().cast(), json.len() as u32, c"lottie+json".as_ptr(), std::ptr::null(), true) == 0
                && tvg_picture_get_size(q, &mut w, &mut h) == 0 && w >= 1.0 && h >= 1.0
                && tvg_animation_get_total_frame(anima, &mut quanti) == 0 && tvg_animation_get_duration(anima, &mut secondi) == 0;
            if !bene { tvg_animation_del(anima); return None }
            let k = lato as f32 / w.max(h);
            let (largo, alto) = (((w * k) as u32).max(1), ((h * k) as u32).max(1));
            tvg_picture_set_size(q, largo as f32, alto as f32);
            let mut punti = vec![0u32; (largo * alto) as usize];
            let tela = tvg_swcanvas_create(1);
            tvg_swcanvas_set_target(tela, punti.as_mut_ptr(), largo, largo, alto, COLORI);
            tvg_canvas_add(tela, q);
            // a 60 quadri al secondo se ne disegna uno si' e uno no: non si nota, e costa la meta'
            let al_secondo = if secondi > 0.0 { (quanti / secondi).clamp(1.0, 120.0) } else { 30.0 };
            let passo = (al_secondo / 30.0).max(1.0);
            Some(Vettoriale { tela, anima, punti, largo, alto, quanti, passo, attesa: Duration::from_secs_f32(passo / al_secondo), ora: 0.0 })
        }
    }

    fn prossimo(&mut self) -> Option<(RgbaImage, Duration)> {
        if self.ora > 0.0 && self.ora >= self.quanti { self.ora = 0.0; return None }
        let _in_fila = UNO.lock().unwrap_or_else(|e| e.into_inner());
        // SAFETY: tela e animazione sono vive, e la tela scrive in `self.punti`.
        unsafe {
            tvg_animation_set_frame(self.anima, self.ora.floor());
            tvg_canvas_update(self.tela);
            tvg_canvas_draw(self.tela, true);
            tvg_canvas_sync(self.tela);
        }
        self.ora += self.passo;
        let v = self.punti.iter().flat_map(|p| p.to_le_bytes()).collect();
        Some((RgbaImage::from_raw(self.largo, self.alto, v)?, self.attesa))
    }
}

impl Drop for Vettoriale {
    fn drop(&mut self) {
        let _in_fila = UNO.lock().unwrap_or_else(|e| e.into_inner());
        // SAFETY: l'ultimo uso di tutti e due; prima la tela, che tiene il disegno.
        unsafe { tvg_canvas_destroy(self.tela); tvg_animation_del(self.anima); }
    }
}

// ---- i video ------------------------------------------------------------------------------

struct Pezzo { quando: u64, colori: std::ops::Range<usize>, velo: Option<std::ops::Range<usize>> }
pub struct Video { dati: Vec<u8>, pezzi: Vec<Pezzo>, lato: u32, ora: usize, colori: rusty_vp9::Vp9Decoder, velo: rusty_vp9::Vp9Decoder }

/// Un elemento di Matroska: chi e', dove comincia cio' che contiene e dove finisce.
fn elemento(d: &[u8], i: usize, fine: usize) -> Option<(u32, usize, usize)> {
    let primo = *d.get(i)?;
    let n = primo.leading_zeros() as usize + 1;
    if n > 4 { return None }
    let id = d.get(i..i + n)?.iter().fold(0u32, |a, b| a << 8 | *b as u32);
    let i = i + n;
    let primo = *d.get(i)?;
    let n = primo.leading_zeros() as usize + 1;
    if n > 8 { return None }
    let lungo = d.get(i + 1..i + n)?.iter().fold(primo as u64 & ((1u64 << (8 - n)) - 1), |a, b| a << 8 | *b as u64);
    let da = i + n;
    // tutti uno: lungo quanto chi lo contiene
    let a = if lungo == (1u64 << (7 * n)) - 1 { fine } else { da.checked_add(usize::try_from(lungo).ok()?)?.min(fine) };
    Some((id, da, a))
}

fn numero(d: &[u8]) -> u64 { d.iter().take(8).fold(0, |a, b| a << 8 | *b as u64) }

/// Cerca i pezzi del filmato; `ora` e' il tempo del gruppo in cui si e'.
fn pezzi(d: &[u8], mut i: usize, fine: usize, ora: &mut u64, v: &mut Vec<Pezzo>) {
    // da un blocco: il numero della traccia, il tempo, le opzioni, e poi i dati
    let blocco = |da: usize, a: usize, ora: u64| {
        let da = da + d.get(da)?.leading_zeros() as usize + 1;
        let t = i16::from_be_bytes(d.get(da..da + 2)?.try_into().ok()?);
        (da + 3 <= a).then(|| Pezzo { quando: ora.saturating_add_signed(t as i64), colori: da + 3..a, velo: None })
    };
    while i < fine && v.len() < 2000 {
        let Some((id, da, a)) = elemento(d, i, fine) else { return };
        match id {
            0x18538067 | 0x1F43B675 => pezzi(d, da, a, ora, v),          // Segment, Cluster
            0xE7 => *ora = numero(&d[da..a]),                             // Timestamp
            0xA3 => v.extend(blocco(da, a, *ora)),                        // SimpleBlock
            0xA0 => pezzi(d, da, a, ora, v),                              // BlockGroup
            0xA1 => v.extend(blocco(da, a, *ora)),                        // Block
            0x75A1 | 0xA6 => pezzi(d, da, a, ora, v),                     // BlockAdditions, BlockMore
            0xA5 => if let Some(p) = v.last_mut() { p.velo = Some(da..a) }, // BlockAdditional: la trasparenza
            _ => {}
        }
        i = a;
    }
}

impl Video {
    fn apri(dati: Vec<u8>, lato: u32) -> Option<Video> {
        let mut v = Vec::new();
        pezzi(&dati, 0, dati.len(), &mut 0, &mut v);
        (!v.is_empty()).then(|| Video { dati, pezzi: v, lato, ora: 0, colori: rusty_vp9::Vp9Decoder::new(), velo: rusty_vp9::Vp9Decoder::new() })
    }

    fn prossimo(&mut self) -> Option<(RgbaImage, Duration)> {
        loop {
            let Some(p) = self.pezzi.get(self.ora) else {
                (self.ora, self.colori, self.velo) = (0, rusty_vp9::Vp9Decoder::new(), rusty_vp9::Vp9Decoder::new());
                return None;
            };
            let durata = self.pezzi.get(self.ora + 1).map_or(33, |x| x.quando.saturating_sub(p.quando)).clamp(10, 1000);
            self.ora += 1;
            let leggi = |chi: &mut rusty_vp9::Vp9Decoder, dove: &std::ops::Range<usize>| { chi.push(self.dati.get(dove.clone())?, None).ok()?; chi.next_frame().ok() };
            let colori = leggi(&mut self.colori, &p.colori);
            let velo = p.velo.as_ref().and_then(|x| leggi(&mut self.velo, x));
            if let Some(i) = colori.and_then(|c| a_colori(&c, velo.as_ref())) { return Some((piccola(i, self.lato), Duration::from_millis(durata))) }
        }
    }
}

/// Da luce e colore (BT.601, come i programmi di Telegram) a rosso, verde e blu, con la trasparenza dell'altro filmato.
fn a_colori(c: &rusty_vp9::DecodedFrame, velo: Option<&rusty_vp9::DecodedFrame>) -> Option<RgbaImage> {
    if c.bit_depth != 8 || c.width > LATO || c.height > LATO || c.planes.len() < 3 { return None }
    let velo = velo.filter(|v| v.bit_depth == 8 && (v.width, v.height) == (c.width, c.height));
    let (w, h) = (c.width as usize, c.height as usize);
    let mut f = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        let luce = c.planes[0].get(y * c.strides[0]..)?.get(..w)?;
        let (sx, sy) = (c.subsampling_x as usize, y >> c.subsampling_y);
        let (u, v) = (c.planes[1].get(sy * c.strides[1]..)?.get(..(w + sx) >> sx)?, c.planes[2].get(sy * c.strides[2]..)?.get(..(w + sx) >> sx)?);
        let a = match velo { Some(v) => Some(v.planes[0].get(y * v.strides[0]..)?.get(..w)?), None => None };
        for x in 0..w {
            let (l, u, v) = (298 * (luce[x] as i32 - 16) + 128, u[x >> sx] as i32 - 128, v[x >> sx] as i32 - 128);
            let k = |n: i32| (n >> 8).clamp(0, 255) as u8;
            let a = a.map_or(255, |a| a[x]);
            f.extend([k(l + 409 * v), k(l - 100 * u - 208 * v), k(l + 516 * u), a]);
        }
    }
    RgbaImage::from_raw(c.width, c.height, f)
}

#[cfg(test)]
mod prove {
    use super::*;

    /// (il file, se e' fermo, quanti quadri, il colore al centro)
    #[test]
    fn ogni_forma() {
        for (nome, fermo, quanti, colore) in [("fermo.webp", true, 1, [255, 196, 0]), ("animato.webp", false, 10, [255, 196, 0]), ("disegno.tgs", false, 30, [51, 178, 255]), ("disegno.was", false, 30, [51, 178, 255]), ("video.webm", false, 10, [230, 40, 60])] {
            let mut s = Sticker::apri(std::fs::read(format!("prove/sticker/{nome}")).unwrap(), 200).unwrap_or_else(|| panic!("{nome} non si apre"));
            assert_eq!(s.fermo(), fermo, "{nome}");
            for giro in 0..2 {
                let inizio = std::time::Instant::now();
                let mut n = 0;
                while let Some((i, quanto)) = s.prossimo() {
                    n += 1;
                    assert!(i.width().max(i.height()) == 200 && quanto >= Duration::from_millis(10), "{nome}");
                    let (c, angolo) = (i.get_pixel(100, 112).0, i.get_pixel(2, 2).0);
                    assert!(c[3] > 250 && (0..3).all(|k| c[k].abs_diff(colore[k]) < 14), "{nome} quadro {n}: {c:?}");
                    assert!(angolo[3] < 6, "{nome} quadro {n}: l'angolo e' trasparente, {angolo:?}");
                }
                assert_eq!(n, quanti, "{nome} giro {giro}");
                println!("{nome}: {:.2} ms a quadro", inizio.elapsed().as_secs_f64() * 1000.0 / n as f64);
            }
        }
    }

    #[test]
    fn i_file_rotti_non_si_aprono() {
        for nome in ["fermo.webp", "animato.webp", "disegno.tgs", "disegno.was", "video.webm"] {
            let d = std::fs::read(format!("prove/sticker/{nome}")).unwrap();
            for taglio in (0..d.len()).step_by(d.len() / 40 + 1) {
                for rovina in [d[..taglio].to_vec(), { let mut x = d.clone(); x[taglio] ^= 0xff; x }] {
                    // si apre o no, ma non cade e non resta per sempre
                    if let Some(mut s) = Sticker::apri(rovina, 100) { let mut n = 0; while s.prossimo().is_some() && n < 3000 { n += 1 } assert!(n < 3000) }
                }
            }
        }
        assert!(Sticker::apri(b"ciao".to_vec(), 100).is_none() && Sticker::apri(Vec::new(), 100).is_none());
    }

    /// Una cartella di sticker veri: `THECHAT_STICKER=<cartella> cargo test --release --bin the-chat cartella -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn una_cartella() {
        for f in std::fs::read_dir(std::env::var("THECHAT_STICKER").unwrap()).unwrap().flatten() {
            let d = std::fs::read(f.path()).unwrap();
            let Some(mut s) = Sticker::apri(d, 168) else { println!("NO  {:?}", f.path().extension()); continue };
            let (inizio, mut n) = (std::time::Instant::now(), 0);
            while s.prossimo().is_some() { n += 1 }
            println!("{} {:?} fermo {} quadri {n}, {:.1} ms l'uno", if n > 0 { "OK " } else { "NO " }, f.path().extension(), s.fermo(), inizio.elapsed().as_secs_f64() * 1000.0 / n.max(1) as f64);
        }
    }
}
