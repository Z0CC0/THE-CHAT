// La finestra Slint. Su Windows anche l'icona degli eseguibili; sul Mac cio' che Slint non da', in Objective-C.
fn main() {
    // i testi di `ui/` scritti con @tr("…") e il loro inglese, dentro il programma: vedi src/lingua.rs
    let opzioni = slint_build::CompilerConfiguration::new().with_bundled_translations("lingue").with_default_translation_context(slint_build::DefaultTranslationContext::None);
    slint_build::compile_with_config("ui/principale.slint", opzioni).unwrap();
    thorvg();
    #[cfg(target_os = "macos")]
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|s| s == "macos") {
        println!("cargo:rerun-if-changed=src/mac.m");
        cc::Build::new().file("src/mac.m").flag("-fobjc-arc").flag("-Wno-unused-parameter").compile("mac");
        if std::env::var_os("CARGO_FEATURE_DISCORD").is_some() {
            println!("cargo:rerun-if-changed=src/discord.m");
            cc::Build::new().file("src/discord.m").flag("-fobjc-arc").flag("-Wno-unused-parameter").compile("discord");
            for f in ["ApplicationServices", "Security"] { println!("cargo:rustc-link-lib=framework={f}"); }
        }
        for f in ["AVFoundation", "Accelerate", "AppKit", "AudioToolbox", "CoreMedia", "CoreVideo", "QuartzCore", "UserNotifications"] { println!("cargo:rustc-link-lib=framework={f}"); }
    }
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=ui/immagini/icona.ico");
        let mut r = winresource::WindowsResource::new();
        let nome = if std::env::var_os("CARGO_FEATURE_DISCORD").is_some() { "THE CHAT with Discord" } else { "THE CHAT" };
        r.set_icon("ui/immagini/icona.ico")
            .set("FileDescription", nome)
            .set("ProductName", nome)
            .set("InternalName", nome)
            // l'heap «a segmenti» di Windows: a parita' di lavoro impegna meno memoria
            .set_manifest(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0"><asmv3:application xmlns:asmv3="urn:schemas-microsoft-com:asm.v3"><asmv3:windowsSettings xmlns="http://schemas.microsoft.com/SMI/2020/WindowsSettings"><heapType>SegmentHeap</heapType></asmv3:windowsSettings></asmv3:application></assembly>"#);
        r.compile().unwrap();
    }
}

/// ThorVG 1.1.2, che disegna gli sticker vettoriali: solo il disegno su processore e il formato Lottie, senza espressioni.
fn thorvg() {
    let (base, fuori) = (std::path::Path::new("strumenti/thorvg"), std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()));
    std::fs::write(fuori.join("config.h"), "#pragma once\n#define THORVG_CAPI_BINDING_SUPPORT 1\n#define THORVG_CPU_ENGINE_SUPPORT 1\n#define THORVG_LOTTIE_LOADER_SUPPORT 1\n#define THORVG_VERSION_STRING \"1.1.2\"\n").unwrap();
    let mut b = cc::Build::new();
    b.cpp(true).std("c++14").warnings(false).define("TVG_STATIC", None).define("_DEFAULT_SOURCE", None).include(&fuori).include(base.join("inc"));
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") { b.define("NOMINMAX", None).flag("/EHsc"); } else { for f in ["-fno-exceptions", "-fno-rtti", "-fno-math-errno"] { b.flag_if_supported(f); } }
    for c in ["renderer", "renderer/cpu_engine", "common", "bindings/capi", "loaders/raw", "loaders/lottie"] {
        let c = base.join("src").join(c);
        b.include(&c);
        for f in std::fs::read_dir(&c).unwrap().flatten().map(|f| f.path()).filter(|f| f.extension().is_some_and(|e| e == "cpp")) { b.file(f); }
    }
    b.include(base.join("src/loaders/lottie/rapidjson")).compile("thorvg");
    println!("cargo:rerun-if-changed=strumenti/thorvg");
}
