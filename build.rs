fn main() {
    slint_build::compile("ui/principale.slint").unwrap();
    println!("cargo:rerun-if-changed=ui/immagini/icona.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("ui/immagini/icona.ico")
            .set("FileDescription", "THE CHAT")
            .set("ProductName", "THE CHAT")
            .set("InternalName", "THE CHAT");
        r.compile().unwrap();
    }
}
