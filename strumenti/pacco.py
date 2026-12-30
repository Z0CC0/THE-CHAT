"""IL PACCHETTO DA PUBBLICARE, dopo `sh strumenti/costruisci.sh`:
   python strumenti/pacco.py        target/pacco/: l'installatore e lo zip portatile
   python strumenti/pacco.py qui    mette anche gli eseguibili in questa cartella, per usare l'app da qui"""
import json, os, pathlib, re, shutil, subprocess, sys, time, zipfile

R = pathlib.Path(__file__).resolve().parent.parent
FUORI = R / "target/pacco"
P = FUORI / "THE CHAT"
V = re.search(r'^version = "(.+?)"', (R / "Cargo.toml").read_text(encoding="utf-8"), re.M)[1]
ESE = {"the-chat.exe": "THE CHAT.exe", "thechat-engine.exe": "thechat-engine.exe", "thechat-whatsapp.exe": "thechat-whatsapp.exe", "thechat.exe": "thechat.exe"}
os.environ["PATH"] += os.pathsep + r"C:\Program Files\Go\bin"


def esce(*c, dove=R): return subprocess.run(c, cwd=dove, check=True, capture_output=True, text=True, encoding="utf-8").stdout


def licenze():
    """I testi delle licenze di tutto cio' che finisce negli eseguibili."""
    v = []
    m = {(p["name"], p["version"]): p for p in json.loads(esce("cargo", "metadata", "--format-version", "1", "--filter-platform", "x86_64-pc-windows-msvc"))["packages"]}
    albero = {tuple(x.split()[:2]) for x in esce("cargo", "tree", "-e", "normal", "--prefix", "none", "--target", "x86_64-pc-windows-msvc").splitlines() if x.strip()}
    for n, ver in sorted(albero):
        p = m[n, ver[1:]]
        if n != "the-chat": v.append((f"{n} {ver[1:]}", p["license"] or "", p["repository"] or "", pathlib.Path(p["manifest_path"]).parent))
    for x in sorted(set(esce("go", "list", "-deps", "-f", "{{with .Module}}{{.Path}}|{{.Version}}|{{.Dir}}{{end}}", ".", dove=R / "whatsapp").split("\n"))):
        if x and not x.startswith("thechat/"): n, ver, d = x.split("|"); v.append((f"{n} {ver}", "", "https://" + n, pathlib.Path(d)))
    v += [("TDLib", "BSL-1.0", "https://github.com/tdlib/td", R / "tdlib"), ("Inter", "OFL-1.1", "https://github.com/rsms/inter", R / "ui/caratteri"), ("ThorVG 1.1.2 (disegna gli sticker)", "MIT", "https://github.com/thorvg/thorvg", R / "strumenti/thorvg"), ("Nomi delle emoji (Unicode CLDR)", "Unicode-3.0", "https://github.com/unicode-org/cldr-json", R / "strumenti/unicode"),
          ("OpenSSL (dentro tdjson.dll)", "Apache-2.0", "https://github.com/openssl/openssl", None), ("zlib (dentro tdjson.dll)", "Zlib", "https://zlib.net", None), ("Skia", "BSD-3-Clause", "https://skia.org", None), ("Runtime di Visual C++ (msvcp140.dll, vcruntime140*.dll)", "Microsoft, ridistribuibile", "https://visualstudio.microsoft.com", None)]
    testi, righe = {}, []
    for nome, sigla, dove, d in v:
        righe.append(f"{nome}  {sigla}  {dove}")
        for f in sorted(d.iterdir()) if d else []:
            if f.is_file() and re.match(r"(?i)(.*-)?(licen[sc]e|copying|copyright|notice|unlicense|ofl)", f.name) and f.stat().st_size < 200_000:
                testi.setdefault(f.read_text(encoding="utf-8", errors="replace").strip(), []).append(nome)
    t = ["THE CHAT e' sotto licenza PolyForm Noncommercial 1.0.0 con condizioni aggiuntive (vedi LICENSE); la cartella whatsapp e' sotto MIT. Dentro ci sono anche questi lavori di altri, ognuno con la sua licenza.",
         "", "thechat-whatsapp.exe contiene go.mau.fi/libsignal, che e' GPL-3.0: quell'eseguibile, nel suo insieme, si distribuisce",
         "secondo la GPL-3.0. Il suo sorgente completo e' in https://github.com/Z0CC0/THE-CHAT, cartella whatsapp, con le versioni in go.mod.", "", *righe]
    for x, chi in testi.items(): t += ["", "=" * 100, ", ".join(sorted(set(chi))), "=" * 100, x]
    return "\n".join(t) + "\n"


def pulita(b):
    """TDLib porta dentro il percorso di chi l'ha compilata: si copre, senza cambiare le lunghezze."""
    casa = re.escape(os.environ["USERPROFILE"]).replace(r"\\", r"[\\/]+").encode()
    return re.sub(rb"(?i)" + casa + rb"[^\x00]*?[\\/]+(?=(td|dip)[\\/])", lambda m: b"build".ljust(len(m[0]), b"/"), b)


shutil.rmtree(FUORI, ignore_errors=True); (P / "tdlib").mkdir(parents=True)
for da, a in ESE.items(): shutil.copy2(R / "target/release" / da, P / a)
(P / "tdlib/tdjson.dll").write_bytes(pulita((R / "tdlib/tdjson.dll").read_bytes()))
vs = esce(r"C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe", "-latest", "-property", "installationPath").strip()
crt = sorted(pathlib.Path(vs, "VC/Redist/MSVC").glob("*/x64/Microsoft.VC*.CRT"))[-1]
for f in ("msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll"): shutil.copy2(crt / f, P / f)   # non tutti i PC li hanno
for f in ("LICENSE", "README.md", "AGENTS.md", "thechat.cmd", "thechat-engine.cmd"): shutil.copy2(R / f, P / f)
(P / "LICENZE-TERZI.txt").write_text(licenze(), encoding="utf-8")
nome = pathlib.Path(os.environ["USERPROFILE"]).name.encode()
for f in P.rglob("*"):
    if f.is_file() and re.search(rb"(?i)users[\\/]+" + re.escape(nome) + rb"\b", b := f.read_bytes()): sys.exit(f"{f.name}: c'e' ancora un percorso di questo PC: {re.search(rb'(?i).{0,20}users.' + re.escape(nome) + rb'.{0,60}', b)}")
I = R / "strumenti/installa"
casa = os.environ["USERPROFILE"]
subprocess.run(["cargo", "build", "--release", "-q", "--target-dir", str(R / "target/installa"), "--config", f"target.x86_64-pc-windows-msvc.rustflags=['-C', 'target-feature=+crt-static', '--remap-path-prefix={casa}=casa']"], cwd=I, check=True, env={**os.environ, "THECHAT_PACCO": str(P)})
shutil.copy2(R / "target/installa/release/installa.exe", FUORI / f"THE-CHAT-{V}-installa.exe")
with zipfile.ZipFile(FUORI / f"THE-CHAT-{V}-portatile.zip", "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
    for f in sorted(P.rglob("*")):
        if f.is_file(): z.write(f, f.relative_to(FUORI))
for f in FUORI.iterdir(): print(f.name, "" if f.is_dir() else f"{f.stat().st_size / 1e6:.1f} MB")
print(f"installata: {sum(f.stat().st_size for f in P.rglob('*') if f.is_file()) / 1e6:.0f} MB")
if "qui" in sys.argv[1:]:
    for f in R.glob("*.vecchia"):
        try: f.unlink()
        except OSError: pass
    for a in ESE.values():
        if (R / a).exists(): (R / a).rename(R / f"{a}.{int(time.time())}.vecchia")   # aperta non si cancella, ma si rinomina
        shutil.copy2(P / a, R / a)
    print("messa in", R)
