"""LA PROVA DELL'INCOLLA: screenshot, immagini e file copiati, con Ctrl+V nella casella. La finestra vera, mai mostrata, coi servizi finti.
   python prove/incolla.py [cartella per le foto]      serve `sh strumenti/costruisci.sh finta`, e il Telegram finto che costruisce prove/prova.py; e Pillow.
   Solo Windows, in una stazione sua, con appunti suoi: quelli della persona non si toccano. Sul Mac lo prova prove/finestra.py."""
import ctypes, http.client, io, json, os, pathlib, random, shutil, struct, subprocess, sys, tempfile, time
from PIL import Image
from chiave import testata
from isolata import altrove
altrove()

R = pathlib.Path(__file__).resolve().parent.parent
T = pathlib.Path(tempfile.mkdtemp(prefix="the-chat-incolla-"))
FOTO = pathlib.Path(sys.argv[1]).resolve() if sys.argv[1:] and sys.argv[1] != "--isolata" else T
PORTA, EXE = "8821", R / "target/release"
AMB = {**os.environ, "THECHAT_PORT": PORTA, "THECHAT_DATA": str(T / "data"), "THECHAT_TDJSON": str(R / "target/finta/debug/tdjson.dll"), "THECHAT_WHATSAPP": str(R / "target/finta/wa-finta.exe"), "THECHAT_WAFINTA_QR": "0.5",
       "THECHAT_FINTA_LOG": str(T / "telegram.jsonl"), "THECHAT_WAFINTA_LOG": str(T / "whatsapp.jsonl"), "THECHAT_AVVISI": str(T / "avvisi.jsonl")}
(T / "data").mkdir(); (T / "data/settings.json").write_text('{"schema": 1}')   # impostazioni di prima delle due lingue: parla italiano
REGISTRATI = T / "data/registrati"
male = []

def ok(cosa, vero, visto=""):
    print("OK " if vero else "NO ", cosa, "" if vero else f"  <- {visto}")
    if not vero: male.append(cosa)
def http_(via, corpo):
    c = http.client.HTTPConnection("127.0.0.1", int(PORTA), timeout=20)
    c.request("POST", via, json.dumps(corpo), {"Content-Type": "application/json", **testata(T / "data")}); return json.loads(c.getresponse().read())
def comando(id, **p): r = http_("/commands", {"id": id, "params": p, "finestra": True}); assert r["ok"], r

# ---- gli appunti, come li riempiono i programmi
P, u, k, g = ctypes.c_void_p, ctypes.WinDLL("user32", use_last_error=True), ctypes.WinDLL("kernel32"), ctypes.WinDLL("gdi32")
for f in (u.SetClipboardData, u.GetDC, k.GlobalAlloc, k.GlobalLock, g.CreateDIBitmap): f.restype = P
TESTO, BITMAP, DIB, FILE, PNG = 13, 2, 8, 15, u.RegisterClipboardFormatW("PNG")
def copia(*cose):
    for _ in range(50):
        if u.OpenClipboard(None): break
        time.sleep(0.02)
    else: raise SystemExit("gli appunti non si aprono")
    u.EmptyClipboard()
    for formato, dati in cose:
        if isinstance(dati, bytes):
            h = k.GlobalAlloc(2, len(dati)); p = k.GlobalLock(P(h)); ctypes.memmove(p, dati, len(dati)); k.GlobalUnlock(P(h))
        else: h = dati
        assert u.SetClipboardData(formato, P(h)), ctypes.get_last_error()
    u.CloseClipboard()
def di_file(*p): return FILE, struct.pack("<IiiII", 20, 0, 0, 0, 1) + "".join(str(x) + "\0" for x in p).encode("utf-16-le") + b"\0\0"
def testo(t): return TESTO, (t + "\0").encode("utf-16-le")
def dib32(i): return struct.pack("<IiiHHIIiiII", 40, i.width, i.height, 1, 32, 0, 0, 0, 0, 0, 0) + i.transpose(Image.FLIP_TOP_BOTTOM).convert("RGBA").tobytes("raw", "BGRA")
def senza_alfa(d): d = bytearray(d); d[43::4] = bytes(len(d[43::4])); return bytes(d)   # lo schermo lascia a zero il quarto byte
def dib24(i): b = io.BytesIO(); i.save(b, "BMP"); return b.getvalue()[14:]
def png(i): b = io.BytesIO(); i.save(b, "PNG"); return b.getvalue()
def stampa(i):
    """Come Stamp e Win+Maiusc+S: un bitmap del sistema; il DIB lo ricava Windows."""
    d = dib32(i); dc = u.GetDC(None); h = g.CreateDIBitmap(P(dc), d[:40], 4, d[40:], d[:40], 0); u.ReleaseDC(None, P(dc)); assert h; return BITMAP, h

def disegno(l, h, seme):
    r = random.Random(seme); i = Image.new("RGB", (l, h), (20, 24, 30))
    for _ in range(40): x, y = r.randrange(l), r.randrange(h); i.paste(tuple(r.randrange(256) for _ in "rgb"), (x, y, x + l // 6, y + h // 6))
    return i
SCHERMO, FINE, TRASP = disegno(1919, 1080, 1), disegno(333, 217, 2), disegno(300, 200, 3).convert("RGBA")
GRANDE = Image.merge("RGB", [Image.effect_noise((2600, 1800), 90) for _ in "rgb"])   # rumore: in PNG passa i 10 MB
TRASP.putalpha(Image.linear_gradient("L").resize(TRASP.size))
(T / "relazione.pdf").write_bytes(b"%PDF-1.4 finto"); FINE.save(T / "perché è così.png"); (T / "cartella").mkdir()

def mandati(quale, cosa): return [x for x in map(json.loads, open(T / quale, encoding="utf-8")) if cosa in json.dumps(x)] if (T / quale).exists() else []
def nuovi(): return sorted(REGISTRATI.glob("immagine-*")) if REGISTRATI.exists() else []
def percorso(m):
    """Il file dell'ultimo messaggio mandato a Telegram."""
    def cerca(x):
        if isinstance(x, dict):
            if x.get("@type") == "inputFileLocal": return x["path"]
            x = list(x.values())
        return next(filter(None, map(cerca, x)), None) if isinstance(x, list) else None
    return cerca(m)

def giro():
    for passo in ({"passo": "qr"}, {"passo": "api", "api_id": "2", "api_hash": "0a" * 16}, {"passo": "telefono", "valore": "+39000"}, {"passo": "codice", "valore": "12345"}, {"passo": "password", "valore": "segreta"}):
        time.sleep(0.5); assert http_("/accesso", passo)["ok"]
    time.sleep(1.2); comando("settings.cambia", resta_acceso=True)
    for i in range(3): comando("messaggi.invia", chat="Paolo Finto", testo=f"Riga {i}"); time.sleep(0.1)
    time.sleep(1)
    passi, gesti, ora = [], [], 1200
    def passo(nome, prima, *g, poi=450):
        """Gli appunti si riempiono quando la finestra ha detto il passo di prima."""
        nonlocal ora
        passi.append((nome, prima)); ora += 500
        for x in g: gesti.append(f"{ora}:{x}"); ora += 60
        ora += poi; gesti.append(f"{ora}:allegato:{nome}"); ora += 60
    V = "ctrl:v"
    passo("aperta", None, "clic:150,254", poi=900)
    passo("testo", lambda: copia(testo("ciao")), V)
    passo("stampa", lambda: copia(stampa(SCHERMO)), V)
    passo("stampa-vista", None, f"foto:{FOTO / 'incollato.png'}")
    passo("stampa-via", None, "invio:", poi=900)
    passo("stampa-chat", None, f"foto:{FOTO / 'mandato.png'}")
    passo("dib24", lambda: copia((DIB, dib24(FINE))), V)
    passo("dib24-tolto", lambda: passi_visti.update(prima_di_togliere=len(nuovi())), "misura:1280x760")
    passo("dib32", lambda: copia((DIB, senza_alfa(dib32(FINE)))), V, "invio:", poi=700)
    passo("png", lambda: copia((PNG, png(TRASP)), (DIB, dib24(FINE))), V, "invio:", poi=700)
    passo("word", lambda: copia(testo("dal foglio"), (DIB, dib24(FINE))), V)
    passo("word-via", None, "ctrl:a", "tasti:\b")
    passo("file", lambda: copia(di_file(T / "relazione.pdf")), V, "tasti:eccola")
    passo("file-via", None, "invio:", poi=700)
    passo("accenti", lambda: copia(di_file(T / "perché è così.png"), testo("x")), V, "invio:", poi=700)
    passo("due", lambda: copia(di_file(T / "relazione.pdf", T / "perché è così.png")), V)
    passo("cartella", lambda: copia(di_file(T / "cartella")), V)
    passo("rovinata", lambda: copia((DIB, b"\x28\0\0\0" + b"\xff" * 60)), V)
    passo("grande", lambda: copia((DIB, dib24(GRANDE))), V, "invio:", poi=1800)
    passo("vuoti", lambda: copia(), V)
    passo("ins", lambda: copia((DIB, dib24(FINE))), "maiusc-ins:", "invio:", poi=700)
    passo("risposta", lambda: copia((DIB, dib24(FINE))), "rispondi:", V)
    passo("risposta-vista", None, f"foto:{FOTO / 'risposta.png'}")
    passo("risposta-tolta", None, "clic:1220,633")
    passo("risposta-nuova", None, V, "invio:", poi=700)
    passo("dopo", lambda: copia(di_file(T / "relazione.pdf")), V, "rispondi:")
    passo("dopo-vista", None, f"foto:{FOTO / 'risposta-file.png'}")
    passo("dopo-via", None, "invio:", poi=700)
    passo("whatsapp", None, WHATSAPP, poi=700)
    passo("whatsapp-chat", None, "clic:150,254", f"foto:{FOTO / 'whatsapp.png'}", poi=900)
    passo("whatsapp-via", lambda: copia(stampa(SCHERMO)), "rispondi:", V, "invio:", poi=1500)
    passo("whatsapp-fine", None, f"foto:{FOTO / 'whatsapp-mandato.png'}")
    gesti.append(f"{ora}:esci:")
    passi_visti.update(v={})
    p = subprocess.Popen([str(EXE / "the-chat.exe"), "--gesti", ";".join(gesti)], env=AMB, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8")
    resto = [x[1] for x in passi[1:]] + [None]; nomi = [x[0] for x in passi]
    for r in p.stdout:
        n, _, x = r.strip().partition(": ")
        if n not in nomi: print("??", r.strip()); continue
        passi_visti["v"][n] = {**json.loads(x), "telegram": mandati("telegram.jsonl", "sendMessage")[-1:], "file": nuovi()}
        fai = resto[nomi.index(n)]; fai and fai()
    p.wait(30)
passi_visti = {}
WHATSAPP = "clic:110,97"

def guarda():
    v = passi_visti["v"]; via = lambda n: percorso(v[n]["telegram"]); stesso = lambda n, i: Image.open(via(n)).convert(i.mode).tobytes() == i.tobytes()
    ok("il testo si incolla come prima", v["testo"]["bozza"] == "ciao" and v["testo"]["sopra"] == "", v["testo"])
    ok("uno screenshot finisce sopra la casella, con l'anteprima", v["stampa"]["sopra"].startswith("Allegato: immagine incollata · ") and v["stampa"]["foto"] and v["stampa"]["bozza"] == "ciao", v["stampa"])
    x = v["stampa-via"]; ok("e parte col testo scritto, come foto", x["sopra"] == "" and x["bozza"] == "" and "inputMessagePhoto" in json.dumps(x["telegram"]) and '"ciao"' in json.dumps(x["telegram"]), x)
    ok("identico allo schermo", stesso("stampa-via", SCHERMO), via("stampa-via"))
    ok("e il file resta: e' la foto della chat", pathlib.Path(via("stampa-via")).exists())
    ok("24 bit", v["dib24"]["foto"], v["dib24"])
    ok("un'altra immagine al posto suo: la prima si butta", len(v["dib32"]["file"]) == passi_visti["prima_di_togliere"], (passi_visti["prima_di_togliere"], v["dib32"]["file"]))
    ok("32 bit senza trasparenza: non diventa vuota", stesso("dib32", FINE), via("dib32"))
    ok("PNG: con la sua trasparenza", stesso("png", TRASP), via("png"))
    ok("testo e immagine insieme (Word, Excel): il testo", v["word"]["bozza"] == "dal foglio" and v["word"]["sopra"] == "", v["word"])
    ok("un file copiato", "relazione.pdf" in v["file"]["sopra"] and v["file"]["bozza"] == "eccola", v["file"])
    ok("parte come documento, l'originale", "inputMessageDocument" in json.dumps(v["file-via"]["telegram"]) and via("file-via") == str(T / "relazione.pdf"), v["file-via"])
    ok("nome con gli accenti, e vince sul testo", via("accenti") == str(T / "perché è così.png"), via("accenti"))
    ok("due file: il primo, e lo dice", "relazione.pdf" in v["due"]["sopra"] and "primo" in v["due"]["avviso"], v["due"])
    ok("una cartella no, e lo dice", "cartelle" in v["cartella"]["avviso"] and "relazione.pdf" in v["cartella"]["sopra"], v["cartella"])
    ok("illeggibile: lo dice", "leggere" in v["rovinata"]["avviso"], v["rovinata"])
    g_ = pathlib.Path(via("grande")); ok("troppo grande per Telegram: JPEG sotto i 10 MB", g_.suffix == ".jpg" and g_.stat().st_size < 10 << 20 and Image.open(g_).size == GRANDE.size, (g_, g_.stat().st_size))
    ok("appunti vuoti: niente", v["vuoti"]["sopra"] == v["vuoti"]["bozza"] == "", v["vuoti"])
    ok("anche Maiusc+Ins", stesso("ins", FINE), via("ins"))
    x = v["risposta"]["sopra"].split("\n"); ok("rispondendo, la risposta resta", len(x) == 2 and x[0].startswith("Rispondi a: ") and "immagine incollata" in x[1] and v["risposta"]["foto"], v["risposta"])
    x = v["risposta-tolta"]; ok("«Annulla» toglie prima l'immagine", x["sopra"].startswith("Rispondi a: ") and "\n" not in x["sopra"] and not x["foto"], x)
    lega = lambda n: (v[n]["telegram"][0].get("reply_to") or {}).get("message_id")
    ok("e parte come risposta", lega("risposta-nuova") and stesso("risposta-nuova", FINE), v["risposta-nuova"]["telegram"])
    ok("anche scegliendo «Rispondi» dopo l'allegato", lega("dopo-via") and via("dopo-via") == str(T / "relazione.pdf"), v["dopo-via"]["telegram"])
    ok("senza risposta non ne inventa", not lega("ins"), v["ins"]["telegram"])
    fine = time.time() + 15
    while not (w := mandati("whatsapp.jsonl", "imageMessage")) and time.time() < fine: time.sleep(0.1)
    ok("su WhatsApp parte come foto, intera", v["whatsapp-via"]["sopra"] == "" and len(w) == 1 and (w[0][3]["imageMessage"]["width"], w[0][3]["imageMessage"]["height"]) == SCHERMO.size, (v["whatsapp-via"], mandati("whatsapp.jsonl", "essag")[-2:]))
    ok("e come risposta", w and w[0][3]["imageMessage"].get("contextInfo", {}).get("stanzaID"), w)
    ok("l'originale copiato non si tocca", (T / "relazione.pdf").exists() and (T / "perché è così.png").exists())

m = subprocess.Popen([str(EXE / "thechat-engine.exe")], env=AMB, stdout=subprocess.PIPE, text=True); m.stdout.readline()
try: giro(); guarda()
finally:
    m.kill(); m.wait()
    if not male: shutil.rmtree(T, ignore_errors=True)
print(f"\n{len(male)} errori, tracce in {T}" if male else "\ntutto OK")
sys.exit(bool(male))
