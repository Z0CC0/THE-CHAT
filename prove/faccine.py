"""LA PROVA DEL PANNELLO DELLE EMOJI: la finestra vera, mai mostrata, col Telegram finto. Niente rete, niente account.
   python prove/faccine.py [cartella per le foto]      serve `sh strumenti/costruisci.sh finta`, il Telegram finto che costruisce prove/prova.py, e Pillow."""
import http.client, json, os, pathlib, shutil, subprocess, sys, tempfile, time
from PIL import Image
from chiave import testata

R = pathlib.Path(__file__).resolve().parent.parent
T = pathlib.Path(tempfile.mkdtemp(prefix="the-chat-faccine-"))
FOTO = pathlib.Path(sys.argv[1]).resolve() if sys.argv[1:] else T
MAC = sys.platform == "darwin"; E = "" if MAC else ".exe"; VOCE = f"THE CHAT prova {os.getpid()}"
PORTA, EXE = "8820", pathlib.Path(os.environ.get("THECHAT_ESEGUIBILI") or R / "target/release")
AMB = {**os.environ, "THECHAT_PORT": PORTA, "THECHAT_DATA": str(T / "data"), "THECHAT_TDJSON": str(R / "target/finta/debug" / ("libtdjson.dylib" if MAC else "tdjson.dll")), "THECHAT_WHATSAPP": str(R / f"target/finta/wa-finta{E}"), "THECHAT_PORTACHIAVI": VOCE,
       "THECHAT_FINTA_LOG": str(T / "telegram.jsonl"), "THECHAT_WAFINTA_LOG": str(T / "whatsapp.jsonl"), "THECHAT_AVVISI": str(T / "avvisi.jsonl")}
(T / "data").mkdir(); (T / "data/settings.json").write_text('{"schema": 1}')   # impostazioni di prima delle due lingue: parla italiano
male = []

def ok(cosa, vero, visto=""):
    print("OK " if vero else "NO ", cosa, "" if vero else f"  <- {visto}")
    if not vero: male.append(cosa)
def http_(via, corpo):
    c = http.client.HTTPConnection("127.0.0.1", int(PORTA), timeout=20)
    c.request("POST", via, json.dumps(corpo), {"Content-Type": "application/json", **testata(T / "data")}); return json.loads(c.getresponse().read())
def finestra(*g):
    ora, fuori = 1300, []
    for x in g:
        if isinstance(x, int): ora += x
        else: fuori.append(f"{ora}:{x}"); ora += 60
    detto = subprocess.run([str(EXE / f"the-chat{E}"), "--gesti", ";".join(fuori + [f"{ora}:esci:"])], env=AMB, timeout=60, capture_output=True, text=True, encoding="utf-8").stdout
    return {n: json.loads(x.split(" bozza=", 1)[1]) for n, x in (r.split(": scelto=", 1) for r in detto.splitlines() if ": scelto=" in r)}
foto = lambda n: f"foto:{FOTO / n}.png"
def pezzo(n, *dove): return Image.open(FOTO / f"{n}.png").convert("RGB").crop(dove or (736, 267, 1102, 667)).tobytes()

# a 1280x760: il bottone, il pannello (736,267 - 1102,667), le sue righe da 38
FACCINA = "clic:1082,709"
def cella(riga, colonna): return f"clic:{767 + 38 * colonna},{384 + 38 * riga}"
def giro():
    v = finestra("clic:150,254", 900, foto("chiuso"), "tasti:ab", "freccia:sinistra", FACCINA, 300, foto("aperto"), 100, foto("aperto"),
        cella(1, 0), 150, "scelto:una", cella(1, 2), 150, "scelto:due", "tasti:x", "scelto:poi si scrive", foto("resta"),
        "clic:900,297", "tasti:pizza", 200, foto("cercata"), "invio:", 200, "scelto:cercata",
        "esc:", 150, foto("esc"), "ctrl:a", "tasti:\b", 100, foto("chiuso2"),
        FACCINA, 400, foto("usate"), 100, foto("usate"), "clic:1000,342", 200, foto("salto"), "rotella:900,500,-300", 200, foto("sceso"),
        "clic:500,300", 200, foto("fuori"), FACCINA, 300, foto("nasce"), cella(1, 0), 150, "invio:", 700, "scelto:inviato", foto("inviato"))
    ok("entra dove sta il cursore", v["una"] == "a😀b", v["una"])
    ok("ne entrano piu' d'una di fila", v["due"].startswith("a😀") and v["due"].endswith("b") and len(v["due"]) > 3, v["due"])
    ok("si continua a scrivere", v["poi si scrive"] == v["due"][:-1] + "xb", v["poi si scrive"])
    ok("si cerca per nome, e Invio mette la prima", v["cercata"] == v["poi si scrive"][:-1] + "🍕b", v["cercata"])
    ok("il pannello si vede, e resta aperto", pezzo("aperto") != pezzo("chiuso") and pezzo("resta") != pezzo("chiuso"))
    ok("cercando cambia", pezzo("cercata") != pezzo("aperto"))
    ok("Esc lo chiude", pezzo("esc") == pezzo("chiuso"))
    ok("chiuso, tutto torna com'era", pezzo("chiuso2") == pezzo("chiuso"))
    u = json.loads((T / "data/emoji.json").read_text("utf-8"))["usate"]
    ok("le usate si ricordano, l'ultima davanti", u[0] == "🍕" and "😀" in u and len(u) == 3, u)
    ok("riaperto comincia dalle usate", pezzo("usate") != pezzo("aperto"))
    ok("un gruppo ci salta, la rotella scorre", len({pezzo(x) for x in ("usate", "salto", "sceso")}) == 3)
    ok("un clic sui messaggi lo chiude", pezzo("fuori") == pezzo("chiuso"))
    m = [r["input_message_content"]["text"]["text"] for r in map(json.loads, (T / "telegram.jsonl").read_text("utf-8").splitlines()) if r.get("@type") == "sendMessage"]
    ok("Invio la manda e chiude il pannello", m == ["🍕"] and v["inviato"] == "", (m, v["inviato"]))

m = subprocess.Popen([str(EXE / f"thechat-engine{E}")], env=AMB, stdout=subprocess.PIPE, text=True); m.stdout.readline()
try:
    for passo in ({"passo": "api", "api_id": "2", "api_hash": "0a" * 16}, {"passo": "telefono", "valore": "+39000"}, {"passo": "codice", "valore": "12345"}, {"passo": "password", "valore": "segreta"}):
        time.sleep(0.5); assert http_("/accesso", passo)["ok"]
    time.sleep(0.8); assert http_("/commands", {"id": "settings.cambia", "params": {"resta_acceso": True}, "finestra": True})["ok"]
    giro()
finally:
    m.kill(); m.wait()
    if MAC: subprocess.run(["security", "delete-generic-password", "-s", VOCE], capture_output=True)
    if not male: time.sleep(0.5); shutil.rmtree(T, ignore_errors=True)
print(f"\n{len(male)} errori, tracce in {T}" if male else "\ntutto OK")
sys.exit(bool(male))
