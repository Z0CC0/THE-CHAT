//! I VOCALI: OGG con dentro audio Opus, il formato che Telegram e WhatsApp vogliono. Qui si scrivono, si misurano e si
//! svolgono in WAV, senza niente di Windows: il lettore dell'app cosi' non dipende dai codec installati.
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use opus_pure::{Application, OggOpusReader, OggOpusWriter, OpusEncoder, OpusHead, Trim, MAX_PACKET_BYTES, MAX_PACKET_SAMPLES};

pub const HZ: u32 = 48_000;
/// Il WAV da ascoltare: alla voce basta, e pesa la meta'.
const HZ_WAV: u32 = 24_000;
/// 20 millisecondi: cio' che si comprime per volta.
const PEZZO: usize = HZ as usize / 50;

/// Dove la finestra mette i vocali che registra. Il motore li toglie quando sono partiti.
pub fn cartella(dati: &Path) -> PathBuf { dati.join("registrati") }

/// Scrive un vocale mentre lo si registra: un canale solo, 32 kbit al secondo (circa 240 KB al minuto).
pub struct Scrittore { opus: OpusEncoder, ogg: OggOpusWriter<BufWriter<File>>, resto: Vec<i16>, pacchetto: Vec<u8>, dati: u64 }

impl Scrittore {
    pub fn nuovo(p: &Path) -> Result<Scrittore, String> {
        let detto = |e: &dyn std::fmt::Display| e.to_string();
        if let Some(c) = p.parent() { std::fs::create_dir_all(c).map_err(|e| detto(&e))? }
        let mut opus = OpusEncoder::new(HZ as i32, 1, Application::Voip).map_err(|e| detto(&e))?;
        opus.bitrate_bps = 32_000;
        let testa = OpusHead::for_encoder(&opus, HZ);
        let ogg = OggOpusWriter::new(BufWriter::new(File::create(p).map_err(|e| detto(&e))?), testa).map_err(|e| detto(&e))?;
        Ok(Scrittore { opus, ogg, resto: Vec::with_capacity(PEZZO * 4), pacchetto: vec![0; MAX_PACKET_BYTES], dati: 0 })
    }

    pub fn metti(&mut self, suono: &[i16]) -> Result<(), String> {
        self.dati += suono.len() as u64;
        self.resto.extend_from_slice(suono);
        let interi = self.resto.len() / PEZZO * PEZZO;
        for i in (0..interi).step_by(PEZZO) {
            let n = self.opus.encode_s16(&self.resto[i..i + PEZZO], PEZZO, &mut self.pacchetto).map_err(|e| e.to_string())?;
            self.ogg.write_packet(&self.pacchetto[..n]).map_err(|e| e.to_string())?;
        }
        self.resto.drain(..interi);
        Ok(())
    }

    pub fn secondi(&self) -> f64 { self.dati as f64 / HZ as f64 }

    pub fn fine(mut self) -> Result<(), String> {
        // l'ultimo pezzo si completa di silenzio
        let manca = (PEZZO - self.resto.len() % PEZZO) % PEZZO;
        self.metti(&vec![0; manca + PEZZO])?;
        self.ogg.finish().map_err(|e| e.to_string())?.flush().map_err(|e| e.to_string())
    }
}

/// Decodifica un vocale un pezzo per volta. `None` se non e' OGG con dentro Opus.
fn svolgi(p: &Path, hz: u32, mut prendi: impl FnMut(&[i16], usize) -> std::io::Result<()>) -> Option<()> {
    let mut l = OggOpusReader::new(BufReader::new(File::open(p).ok()?)).ok()?;
    let canali = l.head().channel_count as usize;
    if !(1..=2).contains(&canali) { return None }
    let mut opus = l.head().decoder(hz as i32).ok()?;
    let mut bordi = Trim::new(l.head(), hz as i32, canali).ok()?;
    let mut suono = vec![0i16; MAX_PACKET_SAMPLES * canali];
    let mut visti = 0;
    for x in l.packets() {
        // un file tagliato si ascolta fin dove arriva
        let Ok(x) = x else { break };
        let Ok(n) = opus.decode_s16(&x.data, MAX_PACKET_SAMPLES, &mut suono) else { continue };
        let buono = bordi.keep(&x, &suono[..n * canali]);
        visti += buono.len();
        prendi(buono, canali).ok()?;
    }
    (visti > 0).then_some(())
}

/// Svolge un vocale in un WAV, che Windows sa sempre suonare. Falso se non e' un vocale.
pub fn in_wav(p: &Path, wav: &Path) -> bool {
    let fai = || -> Option<()> {
        let mut f = BufWriter::new(File::create(wav).ok()?);
        f.write_all(&[0; 44]).ok()?;
        let (mut byte, mut canali) = (0u32, 1u16);
        svolgi(p, HZ_WAV, |s, c| {
            canali = c as u16;
            byte = byte.saturating_add(s.len() as u32 * 2);
            s.iter().try_for_each(|x| f.write_all(&x.to_le_bytes()))
        })?;
        f.seek(SeekFrom::Start(0)).ok()?;
        f.write_all(&testa_wav(byte, canali)).ok()?;
        f.flush().ok()
    };
    let bene = fai().is_some();
    if !bene { let _ = std::fs::remove_file(wav); }
    bene
}

fn testa_wav(byte: u32, canali: u16) -> Vec<u8> {
    let mut t = Vec::with_capacity(44);
    t.extend(b"RIFF");
    t.extend(byte.saturating_add(36).to_le_bytes());
    t.extend(b"WAVEfmt ");
    t.extend(16u32.to_le_bytes());
    for x in [1, canali] { t.extend(x.to_le_bytes()) }
    t.extend(HZ_WAV.to_le_bytes());
    t.extend((HZ_WAV * canali as u32 * 2).to_le_bytes());
    for x in [canali * 2, 16] { t.extend(x.to_le_bytes()) }
    t.extend(b"data");
    t.extend(byte.to_le_bytes());
    t
}

/// Quanti secondi dura, e il volume in `N` pezzi, da 0 a 1: chi riceve ci disegna l'onda.
pub fn misura<const N: usize>(p: &Path) -> Option<(i64, [f32; N])> {
    // il massimo di ogni centesimo di secondo: poca memoria anche per un vocale di un'ora
    const HZ_BASSO: u32 = 16_000;
    let passo = HZ_BASSO as usize / 100;
    let (mut cime, mut cima, mut n, mut tutti) = (Vec::<u16>::new(), 0u16, 0, 0usize);
    svolgi(p, HZ_BASSO, |s, c| {
        for x in s.chunks_exact(c) {
            cima = cima.max(x[0].unsigned_abs());
            (n, tutti) = (n + 1, tutti + 1);
            if n == passo { cime.push(cima); (cima, n) = (0, 0) }
        }
        Ok(())
    })?;
    cime.push(cima);
    let massimo = cime.iter().copied().max().unwrap_or(0).max(1) as f32;
    let onda = std::array::from_fn(|i| {
        let (da, a) = (i * cime.len() / N, ((i + 1) * cime.len()).div_ceil(N));
        cime[da..a.max(da + 1).min(cime.len())].iter().copied().max().unwrap_or(0) as f32 / massimo
    });
    Some((((tutti as f64 / HZ_BASSO as f64).round() as i64).max(1), onda))
}

/// Cinque bit per valore, uno in fila all'altro: come la vuole Telegram.
pub fn onda_telegram(onda: &[f32; 100]) -> Vec<u8> {
    let mut b = vec![0u8; (100 * 5usize).div_ceil(8)];
    for (i, v) in onda.iter().enumerate() {
        let v = (v * 31.0).round() as u16;
        let (byte, bit) = (i * 5 / 8, i * 5 % 8);
        b[byte] |= (v << bit) as u8;
        if bit > 3 { b[byte + 1] |= (v >> (8 - bit)) as u8 }
    }
    b
}

/// I campioni di un WAV a 16 bit, un canale, 48 kHz: il microfono finto delle prove.
pub fn campioni(wav: &Path) -> Option<Vec<i16>> {
    let mut b = Vec::new();
    File::open(wav).ok()?.read_to_end(&mut b).ok()?;
    Some(b.get(44..)?.chunks_exact(2).map(|x| i16::from_le_bytes([x[0], x[1]])).collect())
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn un_vocale_si_scrive_si_misura_e_si_svolge() {
        let c = std::env::temp_dir().join(format!("the-chat-vocale-{}", std::process::id()));
        let (ogg, wav) = (c.join("v.ogg"), c.join("v.wav"));
        // due secondi e mezzo: silenzio, poi un suono
        let suono: Vec<i16> = (0..HZ as usize * 5 / 2).map(|i| if i < HZ as usize { 0 } else { ((i as f32 * 440.0 * std::f32::consts::TAU / HZ as f32).sin() * 12000.0) as i16 }).collect();
        let mut s = Scrittore::nuovo(&ogg).unwrap();
        for x in suono.chunks(777) { s.metti(x).unwrap() }
        assert_eq!(s.secondi(), 2.5);
        s.fine().unwrap();
        let (secondi, onda) = misura::<100>(&ogg).unwrap();
        assert!((2..=3).contains(&secondi), "{secondi}");
        assert!(onda[..35].iter().all(|x| *x < 0.1) && onda[45..95].iter().all(|x| *x > 0.7), "{onda:?}");
        assert!(in_wav(&ogg, &wav));
        let v = campioni(&wav).unwrap();
        let hz = HZ_WAV as usize;
        assert!((hz * 5 / 2..hz * 13 / 5).contains(&v.len()), "{}", v.len());
        assert!(v[..hz * 9 / 10].iter().all(|x| x.abs() < 300) && v[hz * 3 / 2..hz * 2].iter().any(|x| x.abs() > 9000));
        std::fs::write(&ogg, "OggS non e' un vocale").unwrap();
        assert!(misura::<100>(&ogg).is_none() && !in_wav(&ogg, &wav) && !wav.exists());
        let _ = std::fs::remove_dir_all(c);
    }

    #[test]
    fn l_onda_di_telegram_sta_in_cinque_bit() {
        let mut o = [0.0; 100];
        (o[0], o[1], o[99]) = (1.0, 1.0 / 31.0, 1.0);
        let b = onda_telegram(&o);
        assert_eq!((b.len(), b[0], b[1]), (63, 0b0011_1111, 0));
        // l'ultimo comincia al bit 495: il settimo del byte 61
        assert_eq!((b[61], b[62]), (0b1000_0000, 0b1111));
    }
}
