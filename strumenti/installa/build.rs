// Mette nell'installatore i file di THECHAT_PACCO: per ognuno nome, lunghezza e contenuto, tutto compresso.
use std::{fs, io::Write, path::Path};

fn entra(w: &mut impl Write, radice: &Path, qui: &Path) {
    let mut v: Vec<_> = fs::read_dir(qui).unwrap().map(|x| x.unwrap().path()).collect();
    v.sort();
    for p in v {
        if p.is_dir() { entra(w, radice, &p); continue }
        let (nome, dati) = (p.strip_prefix(radice).unwrap().to_str().unwrap().to_owned(), fs::read(&p).unwrap());
        w.write_all(&(nome.len() as u32).to_le_bytes()).unwrap();
        w.write_all(nome.as_bytes()).unwrap();
        w.write_all(&(dati.len() as u64).to_le_bytes()).unwrap();
        w.write_all(&dati).unwrap();
    }
}

fn main() {
    println!("cargo:rerun-if-env-changed=THECHAT_PACCO");
    let pacco = std::env::var("THECHAT_PACCO").expect("si costruisce con strumenti/pacco.py");
    println!("cargo:rerun-if-changed={pacco}");
    println!("cargo:rerun-if-env-changed=THECHAT_NOME");
    let nome = std::env::var("THECHAT_NOME").expect("si costruisce con strumenti/pacco.py");
    println!("cargo:rustc-env=THECHAT_NOME={nome}");
    let fuori = Path::new(&std::env::var("OUT_DIR").unwrap()).join("pacco.bin");
    let mut w = flate2::write::DeflateEncoder::new(fs::File::create(fuori).unwrap(), flate2::Compression::best());
    entra(&mut w, Path::new(&pacco), Path::new(&pacco));
    w.finish().unwrap();
    let mut r = winresource::WindowsResource::new();
    r.set_icon("../../ui/immagini/icona.ico").set("FileDescription", &format!("{nome}, installatore")).set("ProductName", &nome);
    r.compile().unwrap();
}
