"""I testi delle licenze di tutto cio' che finisce negli eseguibili di questo sistema.
   python strumenti/licenze.py             li scrive su stdout; li usano strumenti/pacco.py e macos/costruisci.sh
   python strumenti/licenze.py discord     quelli dell'edizione con Discord, con la libreria del tema (discord-tema/)"""
import json, os, pathlib, re, subprocess, sys

R = pathlib.Path(__file__).resolve().parent.parent
MAC = sys.platform == "darwin"
PER = "aarch64-apple-darwin" if MAC else "x86_64-pc-windows-msvc"
PONTE = "thechat-whatsapp" if MAC else "thechat-whatsapp.exe"
os.environ["PATH"] += os.pathsep + ("/opt/homebrew/bin" if MAC else r"C:\Program Files\Go\bin")


def esce(*c, dove=R): return subprocess.run(c, cwd=dove, check=True, capture_output=True, text=True, encoding="utf-8").stdout


def pacchetti(dove, *quale):
    """I pacchetti Rust che finiscono in cio' che si costruisce in `dove`, con la loro licenza."""
    m = {(p["name"], p["version"]): p for p in json.loads(esce("cargo", "metadata", "--format-version", "1", "--filter-platform", PER, dove=dove))["packages"]}
    albero = {tuple(x.split()[:2]) for x in esce("cargo", "tree", "-e", "normal", "--prefix", "none", "--target", PER, *quale, dove=dove).splitlines() if x.strip()}
    for n, ver in sorted(albero):
        p = m[n, ver[1:]]
        # senza `source` e' di chi si sta costruendo, non di altri
        if p["source"] or "vendor" in p["manifest_path"]: yield f"{n} {ver[1:]}", p["license"] or "", p["repository"] or "", pathlib.Path(p["manifest_path"]).parent


TEMA = "libphoenix" if MAC else "phoenix.dll"
def licenze(discord=False):
    """I testi delle licenze di tutto cio' che finisce negli eseguibili."""
    v = list(pacchetti(R))
    for x in sorted(set(esce("go", "list", "-deps", "-f", "{{with .Module}}{{.Path}}|{{.Version}}|{{.Dir}}{{end}}", ".", dove=R / "whatsapp").split("\n"))):
        if x and not x.startswith("thechat/"): n, ver, d = x.split("|"); v.append((f"{n} {ver}", "", "https://" + n, pathlib.Path(d)))
    v += [("TDLib", "BSL-1.0", "https://github.com/tdlib/td", R / "tdlib"), ("Inter", "OFL-1.1", "https://github.com/rsms/inter", R / "ui/caratteri"), ("ThorVG 1.1.2 (draws the stickers)", "MIT", "https://github.com/thorvg/thorvg", R / "strumenti/thorvg"), ("RapidJSON (inside ThorVG)", "MIT", "https://github.com/Tencent/rapidjson", R / "strumenti/thorvg/src/loaders/lottie/rapidjson"), ("Emoji names (Unicode CLDR)", "Unicode-3.0", "https://github.com/unicode-org/cldr-json", R / "strumenti/unicode"),
          (f"OpenSSL (inside {'libtdjson.dylib' if MAC else 'tdjson.dll'})", "Apache-2.0", "https://github.com/openssl/openssl", None)]
    v.append(("Skia", "BSD-3-Clause", "https://skia.org", None))
    if not MAC:
        v += [("zlib (inside tdjson.dll)", "Zlib", "https://zlib.net", None), ("Visual C++ runtime (msvcp140.dll, vcruntime140*.dll)", "Microsoft, redistributable", "https://visualstudio.microsoft.com", None)]
    tema = R / "target/discord-tema/sorgente"
    if discord and tema.is_dir():
        gia = {x[0] for x in v}
        v += [x for x in pacchetti(tema, "-p", "phoenix-loader") if x[0] not in gia]
        v.append((f"Sunbird, changed (the theme library, {TEMA})", "EUPL-1.2", "https://github.com/sunbird-tools/sunbird", R / "discord-tema"))
    testi, righe = {}, []
    for nome, sigla, dove, d in v:
        righe.append(f"{nome}  {sigla}  {dove}")
        for f in sorted(d.iterdir()) if d else []:
            if f.is_file() and re.match(r"(?i)(.*-)?(licen[sc]e|copying|copyright|notice|unlicense|ofl)", f.name) and f.stat().st_size < 200_000:
                testi.setdefault(f.read_text(encoding="utf-8", errors="replace").strip(), []).append(nome)
    t = ["THE CHAT is licensed under PolyForm Noncommercial 1.0.0 with additional terms (see LICENSE); the whatsapp folder is under MIT. It also contains the works of others listed here, each under its own license.",
         "", PONTE + " contains go.mau.fi/libsignal, which is GPL-3.0: that executable, as a whole, is distributed",
         "under the GPL-3.0. Its complete source is at https://github.com/Z0CC0/THE-CHAT, folder whatsapp, with the versions in go.mod.", "",
         *([f"{TEMA}, the library that gives Discord its look, is Sunbird changed by us and stays under the EUPL-1.2. Its complete source is Sunbird at the",
            "commit named in discord-tema/costruisci.sh with the changes in discord-tema/solo-aspetto.patch, both at https://github.com/Z0CC0/THE-CHAT.", ""] if discord else []), *righe]
    for x, chi in testi.items(): t += ["", "=" * 100, ", ".join(sorted(set(chi))), "=" * 100, x]
    return "\n".join(t) + "\n"


if __name__ == "__main__": sys.stdout.reconfigure(encoding="utf-8"); sys.stdout.write(licenze("discord" in sys.argv))
