//! I SEGRETI (api_id, api_hash, la chiave del database di TDLib) stanno in un file cifrato: su Windows con l'account
//! dell'utente (DPAPI), sul Mac con una chiave tenuta nel Portachiavi. Copiato altrove, o letto da un altro utente, non si apre.
//! Nessun comando li mostra, e non finiscono mai in un errore o in un registro.
use std::io;
use std::path::Path;

use crate::lingua::tr;
use crate::json::{self, Object, Value};

/// Cifra o apre. `nome` e' quello del file: su Windows non serve, sul Mac lega il contenuto al suo file.
#[cfg(windows)]
fn passa(dati: &[u8], cifra: bool, _nome: &str) -> io::Result<Vec<u8>> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB};
    let entra = CRYPT_INTEGER_BLOB { cbData: dati.len() as u32, pbData: dati.as_ptr() as *mut u8 };
    let mut esce = CRYPT_INTEGER_BLOB::default();
    // SAFETY: `entra` vale per tutta la chiamata; `esce` lo alloca Windows e si libera qui sotto.
    unsafe {
        if cifra {
            CryptProtectData(&entra, PCWSTR::null(), None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut esce)
        } else {
            CryptUnprotectData(&entra, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut esce)
        }
        .map_err(|_| io::Error::other(tr("Windows non ha aperto i segreti di questo account")))?;
        let fuori = std::slice::from_raw_parts(esce.pbData, esce.cbData as usize).to_vec();
        std::slice::from_raw_parts_mut(esce.pbData, esce.cbData as usize).fill(0);
        LocalFree(Some(HLOCAL(esce.pbData as *mut _)));
        Ok(fuori)
    }
}

/// AES-256-GCM con la chiave del Portachiavi: quattro byte di versione, il nonce (nuovo a ogni scrittura), il testo cifrato.
#[cfg(target_os = "macos")]
fn passa(dati: &[u8], cifra: bool, nome: &str) -> io::Result<Vec<u8>> {
    use aes_gcm::aead::{Aead, KeyInit, Payload};
    use aes_gcm::{Aes256Gcm, Nonce};
    const TESTA: &[u8] = b"TCM1";
    let rovinati = || io::Error::other(tr("i segreti sono rovinati"));
    if cifra {
        let mut nonce = [0u8; 12];
        getrandom::fill(&mut nonce).map_err(|_| io::Error::other(tr("macOS non ha dato numeri casuali")))?;
        let c = Aes256Gcm::new(&portachiavi::chiave(true)?.into());
        let cifrato = c.encrypt(Nonce::from_slice(&nonce), Payload { msg: dati, aad: nome.as_bytes() }).map_err(|_| rovinati())?;
        return Ok([TESTA, &nonce, &cifrato].concat());
    }
    let resto = dati.strip_prefix(TESTA).filter(|r| r.len() > 12).ok_or_else(rovinati)?;
    let (nonce, cifrato) = resto.split_at(12);
    let c = Aes256Gcm::new(&portachiavi::chiave(false)?.into());
    c.decrypt(Nonce::from_slice(nonce), Payload { msg: cifrato, aad: nome.as_bytes() }).map_err(|_| rovinati())
}

/// LA CHIAVE NEL PORTACHIAVI, una per account del Mac. Le prove ne usano una loro (`THECHAT_PORTACHIAVI`) e la tolgono.
/// La mette e la legge `/usr/bin/security`, che e' di macOS e non cambia. Il Portachiavi da' una voce solo all'eseguibile che
/// l'ha creata: letta da qui, a ogni versione nuova macOS chiederebbe la password (provato, anche con la stessa firma).
/// La protezione e' quella di DPAPI su Windows: la chiave la legge chi e' entrato con questo account.
#[cfg(target_os = "macos")]
mod portachiavi {
    use std::io::{self, Write};
    use std::process::{Command, Stdio};

    use crate::lingua::tr;
    use crate::trf;

    const CONTO: &str = "chiave dei segreti";
    const NON_C_E: i32 = 44;   // come `security` dice errSecItemNotFound

    pub fn voce() -> String { std::env::var("THECHAT_PORTACHIAVI").ok().filter(|v| !v.is_empty() && !v.contains(['"', '\\', '\n'])).unwrap_or_else(|| "THE CHAT".into()) }

    fn security(argomenti: &[&str]) -> io::Result<std::process::Output> {
        Command::new("/usr/bin/security").args(argomenti).stdin(Stdio::null()).output().map_err(|_| io::Error::other(tr("il Portachiavi non risponde")))
    }

    fn leggi() -> io::Result<Option<[u8; 32]>> {
        let r = security(&["find-generic-password", "-s", &voce(), "-a", CONTO, "-w"])?;
        match r.status.code() {
            Some(0) => {
                let v = r.stdout.trim_ascii();
                let mut k = [0u8; 32];
                let bene = v.len() == 64 && k.iter_mut().zip(v.chunks(2)).all(|(b, c)| std::str::from_utf8(c).ok().and_then(|c| u8::from_str_radix(c, 16).ok()).map(|x| *b = x).is_some());
                if bene { Ok(Some(k)) } else { Err(io::Error::other(tr("la chiave nel Portachiavi è rovinata"))) }
            }
            Some(NON_C_E) => Ok(None),
            c => Err(io::Error::other(trf!("il Portachiavi non ha dato la chiave (errore {})", c.unwrap_or(-1)))),
        }
    }

    /// `crea`: se manca se ne fa una. Leggendo no: con una chiave nuova i segreti di prima non si aprirebbero.
    pub fn chiave(crea: bool) -> io::Result<[u8; 32]> {
        // due fili che la creano insieme ne farebbero due
        static UNO_ALLA_VOLTA: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _g = UNO_ALLA_VOLTA.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(k) = leggi()? { return Ok(k) }
        if !crea { return Err(io::Error::other(tr("nel Portachiavi manca la chiave dei segreti"))) }
        let mut k = [0u8; 32];
        getrandom::fill(&mut k).map_err(|_| io::Error::other(tr("macOS non ha dato numeri casuali")))?;
        let non_salvata = |_| io::Error::other(tr("il Portachiavi non ha salvato la chiave"));
        // da stdin: nella riga di comando la vedrebbe chiunque guardi i processi
        let mut p = Command::new("/usr/bin/security").arg("-i").stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(non_salvata)?;
        let hex: String = k.iter().map(|b| format!("{b:02x}")).collect();
        let detto = p.stdin.take().map_or(Ok(()), |mut i| writeln!(i, "add-generic-password -s \"{}\" -a \"{CONTO}\" -T /usr/bin/security -w {hex}", voce()));
        p.wait().map_err(non_salvata)?;
        detto.map_err(non_salvata)?;
        // vale quella che c'e' davvero: un altro motore puo' averla messa un attimo prima
        leggi()?.ok_or_else(|| io::Error::other(tr("il Portachiavi non ha salvato la chiave")))
    }

    #[cfg(test)]
    pub fn togli() { let _ = security(&["delete-generic-password", "-s", &voce(), "-a", CONTO]); }
}

fn nome(file: &Path) -> String { file.file_name().unwrap_or_default().to_string_lossy().into_owned() }

/// `Ok(None)`: il file non c'e' ancora.
pub fn leggi(file: &Path) -> io::Result<Option<Object>> {
    let cifrato = match std::fs::read(file) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        altro => altro?,
    };
    let testo = String::from_utf8(passa(&cifrato, false, &nome(file))?).map_err(|_| io::Error::other(tr("i segreti sono rovinati")))?;
    match json::parse(&testo) {
        Ok(Value::Object(o)) => Ok(Some(o)),
        _ => Err(io::Error::other(tr("i segreti sono rovinati"))),
    }
}

pub fn scrivi(file: &Path, segreti: &Object) -> io::Result<()> {
    if let Some(cartella) = file.parent() { std::fs::create_dir_all(cartella)? }
    let provvisorio = file.with_extension("tmp");
    std::fs::write(&provvisorio, passa(json::compact(&segreti.clone().into()).as_bytes(), true, &nome(file))?)?;
    std::fs::rename(provvisorio, file)
}

/// `api_id` e `api_hash` come li da' my.telegram.org. L'errore dice cosa manca, mai il valore scritto.
pub fn controlla_api(id: &str, hash: &str) -> Result<(i64, String), &'static str> {
    let id = id.trim().parse::<i32>().ok().filter(|n| *n > 0).ok_or(tr("api_id: solo cifre"))?;
    let hash = hash.trim().to_lowercase();
    if hash.len() != 32 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(tr("api_hash: 32 caratteri, solo cifre e lettere da a a f"));
    }
    Ok((id.into(), hash))
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn vanno_e_tornano_cifrati() {
        #[cfg(target_os = "macos")]
        std::env::set_var("THECHAT_PORTACHIAVI", format!("THE CHAT prova {}", std::process::id()));
        let cartella = std::env::temp_dir().join(format!("the-chat-segreti-{}", std::process::id()));
        let file = cartella.join("segreti.bin");
        assert!(leggi(&file).unwrap().is_none());
        let s = Object::new().with("prova", "parola-di-prova").with("n", 7i64);
        scrivi(&file, &s).unwrap();
        let grezzo = std::fs::read(&file).unwrap();
        assert!(!grezzo.windows(15).any(|p| p == b"parola-di-prova"));
        assert_eq!(leggi(&file).unwrap().unwrap(), s);
        #[cfg(target_os = "macos")]
        {
            scrivi(&file, &s).unwrap();
            assert_ne!(grezzo, std::fs::read(&file).unwrap(), "un nonce nuovo a ogni scrittura");
            let altro = cartella.join("altro.bin");
            std::fs::copy(&file, &altro).unwrap();
            assert!(leggi(&altro).is_err(), "un segreto non passa per un altro");
        }
        std::fs::write(&file, b"rovinato").unwrap();
        assert!(leggi(&file).is_err());
        #[cfg(target_os = "macos")]
        portachiavi::togli();
        std::fs::remove_dir_all(cartella).unwrap();
    }

    #[test]
    fn le_credenziali_si_controllano() {
        assert!(controlla_api(" 12345 ", &"0A".repeat(16)).is_ok());
        assert!(controlla_api("12a", &"0a".repeat(16)).is_err());
        assert!(controlla_api("12345", "abc123").is_err());
        assert!(controlla_api("12345", &"zz".repeat(16)).is_err());
    }
}
