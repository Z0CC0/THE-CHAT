//! I SEGRETI (api_id, api_hash, la chiave del database di TDLib) stanno in un file cifrato da Windows con
//! l'account dell'utente (DPAPI): copiato altrove, o letto da un altro utente, non si apre.
//! Nessun comando li mostra, e non finiscono mai in un errore o in un registro.
use std::io;
use std::path::Path;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{LocalFree, HLOCAL};
use windows::Win32::Security::Cryptography::{CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB};

use crate::lingua::tr;
use crate::json::{self, Object, Value};

fn passa(dati: &[u8], cifra: bool) -> io::Result<Vec<u8>> {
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

/// `Ok(None)`: il file non c'e' ancora.
pub fn leggi(file: &Path) -> io::Result<Option<Object>> {
    let cifrato = match std::fs::read(file) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        altro => altro?,
    };
    let testo = String::from_utf8(passa(&cifrato, false)?).map_err(|_| io::Error::other(tr("i segreti sono rovinati")))?;
    match json::parse(&testo) {
        Ok(Value::Object(o)) => Ok(Some(o)),
        _ => Err(io::Error::other(tr("i segreti sono rovinati"))),
    }
}

pub fn scrivi(file: &Path, segreti: &Object) -> io::Result<()> {
    if let Some(cartella) = file.parent() { std::fs::create_dir_all(cartella)? }
    let provvisorio = file.with_extension("tmp");
    std::fs::write(&provvisorio, passa(json::compact(&segreti.clone().into()).as_bytes(), true)?)?;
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
        let cartella = std::env::temp_dir().join(format!("the-chat-segreti-{}", std::process::id()));
        let file = cartella.join("segreti.bin");
        assert!(leggi(&file).unwrap().is_none());
        let s = Object::new().with("prova", "parola-di-prova").with("n", 7i64);
        scrivi(&file, &s).unwrap();
        let grezzo = std::fs::read(&file).unwrap();
        assert!(!grezzo.windows(15).any(|p| p == b"parola-di-prova"));
        assert_eq!(leggi(&file).unwrap().unwrap(), s);
        std::fs::write(&file, b"rovinato").unwrap();
        assert!(leggi(&file).is_err());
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
