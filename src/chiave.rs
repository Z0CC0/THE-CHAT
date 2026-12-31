//! LE CHIAVI DEL MOTORE. Il motore ascolta su 127.0.0.1, dove bussa qualunque programma del computer: risponde solo a chi porta una
//! chiave, e prima dimostra di essere lui (`/who`: l'HMAC-SHA256 di un testo a caso, fatto con la chiave), cosi' un altro programma
//! che ha preso la porta non riceve ne' la chiave ne' una domanda. Sono due, nuove a ogni accensione, nella cartella dei dati:
//!   `finestra.key`   della finestra: tutte le vie, e `finestra: true`
//!   `.engine.key`    del terminale: comandi, inspect e status, coi permessi degli interruttori (regola 169 di THE COMMAND)
//! Le legge solo questo utente: su Windows sono cifrate col suo account (DPAPI), perche' `data\` puo' stare dove leggono tutti; sul Mac
//! nascono 0600. NON fermano un programma dello stesso utente, che legge i suoi file.
//! Non vanno in un errore, in un registro, nell'ambiente o in una riga di comando. Spento il motore, non aprono piu' niente.
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq)]
pub enum Quale { Finestra, Terminale }

impl Quale {
    pub const TUTTE: [Quale; 2] = [Quale::Finestra, Quale::Terminale];
    fn file(self, cartella: &Path) -> PathBuf { cartella.join(match self { Quale::Finestra => "finestra.key", Quale::Terminale => ".engine.key" }) }
    /// Dove viaggia: un'intestazione, non il corpo, che un errore potrebbe ripetere.
    pub fn testata(self) -> &'static str { match self { Quale::Finestra => "X-Thechat-Finestra", Quale::Terminale => "X-Engine-Key" } }
    /// Il campo di `/who` con la prova fatta con questa chiave.
    pub fn prova(self) -> &'static str { match self { Quale::Finestra => "window_proof", Quale::Terminale => "proof" } }
}

/// `N` byte a caso, dal sistema.
pub fn byte_a_caso<const N: usize>() -> Result<[u8; N], String> {
    let mut b = [0u8; N];
    #[cfg(not(windows))]
    getrandom::fill(&mut b).map_err(|e| e.to_string())?;
    #[cfg(windows)]
    {
        use windows::Win32::Security::Cryptography::{BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG};
        // SAFETY: il vettore vale per tutta la chiamata.
        unsafe { BCryptGenRandom(None, &mut b, BCRYPT_USE_SYSTEM_PREFERRED_RNG) }.ok().map_err(|e| e.message())?;
    }
    Ok(b)
}

fn in_esadecimale(b: &[u8]) -> String { b.iter().map(|b| format!("{b:02x}")).collect() }

/// Una chiave, o un testo da far provare: 32 cifre esadecimali.
pub fn nuova() -> Result<String, String> { byte_a_caso::<16>().map(|b| in_esadecimale(&b)) }

/// Cio' che sa fare solo chi ha la chiave.
pub fn prova(chiave: &str, ciao: &str) -> String {
    use hmac::{Hmac, Mac};
    let mut m = Hmac::<sha2::Sha256>::new_from_slice(chiave.as_bytes()).expect("HMAC prende chiavi di ogni lunghezza");
    m.update(ciao.as_bytes());
    in_esadecimale(&m.finalize().into_bytes())
}

#[cfg(windows)]
pub fn scrivi(cartella: &Path, quale: Quale, chiave: &str) -> io::Result<()> { crate::segreti::scrivi(&quale.file(cartella), &crate::json::Object::new().with("chiave", chiave)) }
/// Un file cifrato con un altro account non si apre: la chiave che si legge e' di questo utente.
#[cfg(windows)]
fn grezza(file: &Path) -> Option<String> { crate::segreti::leggi(file).ok()??.get("chiave")?.as_str().map(str::to_string) }

#[cfg(unix)]
pub fn scrivi(cartella: &Path, quale: Quale, chiave: &str) -> io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut provvisorio = quale.file(cartella).into_os_string();
    provvisorio.push(".tmp");
    // deve nascere con questi permessi: uno rimasto da prima terrebbe i suoi
    let _ = std::fs::remove_file(&provvisorio);
    std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&provvisorio)?.write_all(chiave.as_bytes())?;
    std::fs::rename(provvisorio, quale.file(cartella))
}
/// Solo un file di questo utente, chiuso agli altri: cosi' lo fa il motore. Uno messo li' da un altro non vale.
#[cfg(unix)]
fn grezza(file: &Path) -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    extern "C" { fn geteuid() -> u32; }
    let m = std::fs::symlink_metadata(file).ok()?;
    // SAFETY: non ha argomenti e non sbaglia mai.
    if !m.is_file() || m.uid() != unsafe { geteuid() } || m.mode() & 0o077 != 0 { return None }
    std::fs::read_to_string(file).ok()
}

pub fn leggi(cartella: &Path, quale: Quale) -> Option<String> { grezza(&quale.file(cartella)).filter(|k| k.len() == 32 && k.bytes().all(|b| b.is_ascii_hexdigit())) }

/// Il confronto dura uguale ovunque sia la differenza.
pub fn uguale(data: &str, vera: &str) -> bool {
    !vera.is_empty() && data.len() == vera.len() && data.bytes().zip(vera.bytes()).fold(0, |d, (a, b)| d | (a ^ b)) == 0
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn la_legge_solo_chi_la_scrive() {
        let c = std::env::temp_dir().join(format!("the-chat-chiave-{}", std::process::id()));
        std::fs::create_dir_all(&c).unwrap();
        for q in Quale::TUTTE {
            assert_eq!(leggi(&c, q), None);
            for _ in 0..2 {
                #[cfg(unix)]
                {
                    // un provvisorio rimasto li', aperto a tutti, non deve passare i suoi permessi
                    let p = format!("{}.tmp", q.file(&c).display());
                    std::fs::write(&p, "x").unwrap();
                    std::fs::set_permissions(&p, std::os::unix::fs::PermissionsExt::from_mode(0o666)).unwrap();
                }
                let k = nuova().unwrap();
                scrivi(&c, q, &k).unwrap();
                assert_eq!(leggi(&c, q).as_deref(), Some(k.as_str()));
                #[cfg(unix)]
                {
                    let m = |v: u32| std::fs::set_permissions(q.file(&c), std::os::unix::fs::PermissionsExt::from_mode(v)).unwrap();
                    assert_eq!(std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(q.file(&c)).unwrap().permissions()) & 0o777, 0o600);
                    m(0o644);
                    assert_eq!(leggi(&c, q), None, "aperta agli altri non vale");
                    m(0o600);
                }
                #[cfg(windows)]
                assert!(!std::fs::read(q.file(&c)).unwrap().windows(k.len()).any(|p| p == k.as_bytes()));
            }
            scrivi(&c, q, "a\r\nX-Altra: riga").unwrap();
            assert_eq!(leggi(&c, q), None, "cio' che non e' una chiave non finisce in una richiesta");
        }
        std::fs::remove_dir_all(c).unwrap();
    }

    #[test]
    fn la_prova() {
        // RFC 4231, caso 2
        assert_eq!(prova("Jefe", "what do ya want for nothing?"), "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843");
        assert!(nuova().unwrap() != nuova().unwrap() && nuova().unwrap().len() == 32);
    }

    #[test]
    fn il_confronto() {
        assert!(uguale("abc", "abc"));
        for (data, vera) in [("", ""), ("", "abc"), ("abd", "abc"), ("ab", "abc"), ("abcd", "abc")] { assert!(!uguale(data, vera)) }
    }
}
