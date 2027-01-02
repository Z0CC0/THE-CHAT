"""LE SCHERMATE DEL README, in inglese, con chat inventate: la finestra vera, mai mostrata, coi servizi finti, a scala doppia. Niente rete, niente account.
   python strumenti/schermate.py [cartella]      serve `sh strumenti/costruisci.sh finta`, il Telegram finto e Pillow. Senza cartella: docs/."""
import http.client, json, math, os, pathlib, shutil, struct, subprocess, sys, tempfile, time, wave
from PIL import Image, ImageDraw
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "prove"))
from chiave import testata

R = pathlib.Path(__file__).resolve().parent.parent
T = pathlib.Path(tempfile.mkdtemp(prefix="the-chat-schermate-"))
FUORI = pathlib.Path(sys.argv[1]).resolve() if sys.argv[1:] else R / "docs"
MAC = sys.platform == "darwin"; E = "" if MAC else ".exe"; VOCE = f"THE CHAT prova {os.getpid()}"
PORTA, EXE = "8829", pathlib.Path(os.environ.get("THECHAT_ESEGUIBILI") or R / "target/release")
AMB = {**os.environ, "THECHAT_PORT": PORTA, "THECHAT_DATA": str(T / "data"), "THECHAT_TDJSON": str(R / "target/finta/debug" / ("libtdjson.dylib" if MAC else "tdjson.dll")), "THECHAT_WHATSAPP": str(R / f"target/finta/wa-finta{E}"), "THECHAT_PORTACHIAVI": VOCE, "THECHAT_WAFINTA_QR": "0.3", "SLINT_SCALE_FACTOR": "2",
       "THECHAT_AVVISI": str(T / "avvisi.jsonl"), "THECHAT_FINTA_INGLESE": "1", "THECHAT_WAFINTA_INGLESE": "1", "THECHAT_FINTA_SONDAGGI": "1", "THECHAT_FINTA_FOTO": str(T / "lago.jpg"), "THECHAT_WAFINTA_FOTO": str(T / "lago.jpg"),
       "THECHAT_MICROFONO": str(T / "microfono.wav"), "THECHAT_FINTA_VOCE": str(T / "voce.ogg")}

def http_(via, corpo):
    c = http.client.HTTPConnection("127.0.0.1", int(PORTA), timeout=20)
    c.request("POST", via, json.dumps(corpo), {"Content-Type": "application/json", **testata(T / "data")}); r = json.loads(c.getresponse().read()); assert r.get("ok", True), r; return r
def comando(id, **p): return http_("/commands", {"id": id, "params": p, "finestra": True})["results"][0]["data"]
def finestra(*g):
    ora, fuori = 1300, []
    for x in g:
        if isinstance(x, int): ora += x
        else: fuori.append(f"{ora}:{x}"); ora += 60
    subprocess.run([str(EXE / f"the-chat{E}"), "--gesti", ";".join(fuori + [f"{ora}:esci:"])], env=AMB, timeout=90, check=True, stdout=subprocess.DEVNULL)
def foto(n): return f"foto:{T / 'nasce.png'}", 300, f"foto:{FUORI / n}.png"      # nascosta, la finestra disegna solo per le foto

def lago():
    i = Image.new("RGB", (1280, 800)); d = ImageDraw.Draw(i)
    for y in range(480): k = y / 480; d.line([(0, y), (1280, y)], (int(36 + 200 * k), int(28 + 100 * k), int(84 + 10 * k)))
    for y in range(480, 800): k = (y - 480) / 320; d.line([(0, y), (1280, y)], (int(205 - 170 * k), int(110 - 80 * k), int(95 - 20 * k)))
    for base, alto, passo, colore in ((410, 95, 190, (62, 48, 100)), (445, 50, 120, (34, 30, 66))): d.polygon([(0, 480)] + [(x, base - alto * math.sin(x / passo) * math.sin(x / 410 + 1)) for x in range(0, 1281, 8)] + [(1280, 480)], colore)
    for n, y in enumerate(range(486, 780, 11)): l = 70 - n * 2 + 14 * math.sin(n * 2.4); d.line([(860 - l, y), (860 + l, y)], (246, 190, 140), 3)
    i.save(T / "lago.jpg", quality=92)

lago(); shutil.copy(R / "prove/voce.ogg", T / "voce.ogg")
with wave.open(str(T / "microfono.wav"), "wb") as w:
    w.setnchannels(1); w.setsampwidth(2); w.setframerate(48000)
    w.writeframes(b"".join(struct.pack("<h", int(9000 * math.sin(i * 0.05) * (0.3 + 0.7 * abs(math.sin(i / 9000))))) for i in range(48000 * 6)))
m = subprocess.Popen([str(EXE / f"thechat-engine{E}")], env=AMB, stdout=subprocess.PIPE, text=True); m.stdout.readline()
try:
    for passo in ({"passo": "api", "api_id": "2", "api_hash": "0a" * 16}, {"passo": "telefono", "valore": "+39000"}, {"passo": "codice", "valore": "12345"}, {"passo": "password", "valore": "segreta"}, {"passo": "qr"}):
        time.sleep(0.6); http_("/accesso", passo)
    time.sleep(3); comando("settings.cambia", resta_acceso=True)
    prima = comando("messaggi.list", chat="Paolo Finto")[-1]["id"]; comando("messaggi.fissa", chat="Paolo Finto", messaggio=prima, fissato=True)
    for t in ("Shall I book the train? 🚆", "Il lago", "Il vocale"): comando("messaggi.invia", chat="Paolo Finto", testo=t); time.sleep(0.2)
    comando("messaggi.invia", chat="Marta Esempio", testo="The times are here: https://example.com/trains?from=here&to=lake"); time.sleep(1.5)
    P = "clic:150,254"
    finestra("misura:2560x1520", "guarda:", "clic:200,106", 300, P, 1500, *foto("finestra"), "destro:1050,430", 500, *foto("menu"), "esc:", 200, "clic:1082,709", 400, "tasti:heart", 400, *foto("emoji"), "esc:", 200, "clic:1132,709", 3000, *foto("registra"), "esc:", 300)
    finestra("misura:2560x1520", "guarda:", "clic:70,106", 300, P, 1500, *foto("whatsapp"), "clic:200,106", 300, "clic:150,431", 1200, *foto("sondaggi"), "clic:220,62", 600, *foto("impostazioni"))
finally:
    m.kill(); m.wait(); time.sleep(0.5); shutil.rmtree(T, ignore_errors=True)
    if MAC: subprocess.run(["security", "delete-generic-password", "-s", VOCE], capture_output=True)
print("fatte in", FUORI)
