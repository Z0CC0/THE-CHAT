fn main() {
    slint_build::compile("ui/principale.slint").unwrap();
    println!("cargo:rerun-if-changed=ui/immagini/icona.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("ui/immagini/icona.ico")
            .set("FileDescription", "THE CHAT")
            .set("ProductName", "THE CHAT")
            .set("InternalName", "THE CHAT")
            // l'heap «a segmenti» di Windows: a parita' di lavoro impegna meno memoria
            .set_manifest(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0"><asmv3:application xmlns:asmv3="urn:schemas-microsoft-com:asm.v3"><asmv3:windowsSettings xmlns="http://schemas.microsoft.com/SMI/2020/WindowsSettings"><heapType>SegmentHeap</heapType></asmv3:windowsSettings></asmv3:application></assembly>"#);
        r.compile().unwrap();
    }
}
