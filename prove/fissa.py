"""LA PROVA DEI MESSAGGI FISSATI: la finestra vera, mai mostrata, col Telegram finto. Niente rete, niente account.
   python prove/fissa.py [cartella per le foto] [finestra.exe]      serve `sh strumenti/costruisci.sh finta`, il Telegram finto che costruisce prove/prova.py, e Pillow."""
import http.client, json, os, pathlib, shutil, subprocess, sys, tempfile, time
from PIL import Image
from chiave import testata

R = pathlib.Path(__file__).resolve().parent.parent
T = pathlib.Path(tempfile.mkdtemp(prefix="the-chat-fissa-"))
FOTO = pathlib.Path(sys.argv[1]).resolve() if sys.argv[1:] else T
MAC = sys.platform == "darwin"; E = "" if MAC else ".exe"; VOCE = f"THE CHAT prova {os.getpid()}"
PORTA, EXE = "8817", pathlib.Path(os.environ.get("THECHAT_ESEGUIBILI") or R / "target/release")
APP = sys.argv[2] if sys.argv[2:] else str(EXE / f"the-chat{E}")
AMB = {**os.environ, "THECHAT_PORT": PORTA, "THECHAT_DATA": str(T / "data"), "THECHAT_TDJSON": str(R / "target/finta/debug" / ("libtdjson.dylib" if MAC else "tdjson.dll")), "THECHAT_WHATSAPP": str(R / f"target/finta/wa-finta{E}"), "THECHAT_PORTACHIAVI": VOCE, "THECHAT_WAFINTA_QR": "0.3",
       "THECHAT_FINTA_LOG": str(T / "telegram.jsonl"), "THECHAT_WAFINTA_LOG": str(T / "whatsapp.jsonl"), "THECHAT_AVVISI": str(T / "avvisi.jsonl")}
(T / "data").mkdir(); (T / "data/settings.json").write_text('{"schema": 1}')   # impostazioni di prima delle due lingue: parla italiano
male = []

def ok(cosa, vero, visto=""):
    print("OK " if vero else "NO ", cosa, "" if vero else f"  <- {visto}")
    if not vero: male.append(cosa)
def http_(via, corpo):
    c = http.client.HTTPConnection("127.0.0.1", int(PORTA), timeout=20)
    c.request("POST", via, json.dumps(corpo), {"Content-Type": "application/json", **testata(T / "data")}); return json.loads(c.getresponse().read())
def comando(id, **p): r = http_("/commands", {"id": id, "params": p, "finestra": True}); assert r["ok"], r; return r
def chat(nome): return next(c for c in http_("/vista", {})["chat"] if c["nome"] == nome)
def aperta(c, a=0): return http_("/vista", {"chat": c, "argomento": a, "quanti": 100})["aperta"]
def aspetta(cosa, f, secondi=8):
    fine = time.time() + secondi
    while time.time() < fine:
        if f(): return ok(cosa, True)
        time.sleep(0.05)
    ok(cosa, False, "mai")
def finestra(*g):
    ora, fuori = 1300, []
    for x in g:
        if isinstance(x, int): ora += x
        else: fuori.append(f"{ora}:{x}"); ora += 40
    subprocess.run([APP, "--gesti", ";".join(fuori + [f"{ora}:esci:"])], env=AMB, timeout=60)
foto = lambda n: f"foto:{FOTO / n}.png"
messaggi = lambda n: Image.open(FOTO / f"{n}.png").crop((297, 141, 1263, 675)).tobytes()

def giro():
    G = chat("Gruppo Argomenti")["chat"]
    for i in range(25): comando("messaggi.invia", chat="Gruppo Argomenti", argomento=2, testo=f"Riga {i}")
    time.sleep(0.5)
    # il gruppo, il suo primo argomento, poi due volte tasto destro e «Fissa» sul messaggio in fondo
    finestra("guarda:", "clic:150,254", 900, foto("gruppo"), "clic:150,254", 1200, foto("aperta"), 200, foto("prima"), "destro:1130,637", 250, foto("menu"), f"clic:{FX},{FY}", 1500, foto("fissato"),
             "destro:1130,563", 250, foto("menu2"), f"clic:{FX2},{FY2}", 1500, foto("fissato2"), 3500, foto("fine"),
             "clic:700,118", 700, foto("andato"), "clic:700,118", 700, foto("andato2"))
    a = aperta(G, 2); f = [m for m in a["messaggi"] if m["fissato"]]; s = [m["testo"] for m in a["messaggi"] if m["tipo"] == "servizio"]
    ok("due clic su «Fissa», due messaggi fissati", len(f) == 2, f)
    aspetta("la striscia li ha tutti e due, dal piu' recente", lambda: [x["id"] for x in aperta(G, 2)["fissati"]] == sorted((m["id"] for m in f), reverse=True))
    ok("l'avviso si legge", s == ["Hai fissato un messaggio"] * 2, s)
    ok("nell'elenco non c'e' scritto altro", chat("Gruppo Argomenti")["ultimo"].endswith("Hai fissato un messaggio"), chat("Gruppo Argomenti")["ultimo"])
    aspetta("guardandoli, gli avvisi non restano da leggere", lambda: chat("Gruppo Argomenti")["non_letti"] == 0)
    comando("messaggi.fissa", chat="Gruppo Argomenti", messaggio=f[0]["id"], fissato=False)
    aspetta("tolto, sparisce dalla striscia", lambda: [x["id"] for x in aperta(G, 2)["fissati"]] == [f[1]["id"]])
    ok("un altro argomento non ha la striscia", (aperta(G, 3), time.sleep(0.4), aperta(G, 3))[2]["fissati"] == [])

    # uno vecchio, fuori da quelli caricati: il clic lo va a cercare
    for i in range(70): comando("messaggi.invia", chat="Paolo Finto", testo=f"Riga {i}")
    P = chat("Paolo Finto")["chat"]; comando("messaggi.fissa", chat="Paolo Finto", messaggio=aperta(P)["messaggi"][0]["id"], fissato=True)
    finestra("clic:150,254", 1500, foto("lunga"), "clic:700,118", 700, foto("nasce"), 700, foto("vecchio"))   # nascosta, la finestra disegna solo per le foto: quella in mezzo fa nascere i messaggi vecchi
    ok("il clic porta a un messaggio vecchio", messaggi("lunga") != messaggi("vecchio"))

    # WhatsApp
    assert http_("/accesso", {"passo": "qr"})["ok"]
    aspetta("collegato WhatsApp", lambda: any(c["nome"] == "Marta Esempio" for c in http_("/vista", {})["chat"]))
    M = chat("Marta Esempio")["chat"]; u = aperta(M)["messaggi"][-1]["id"]
    comando("messaggi.fissa", chat="Marta Esempio", messaggio=u, fissato=True)
    aspetta("anche su WhatsApp c'e' la striscia", lambda: [x["id"] for x in aperta(M)["fissati"]] == [u])
    comando("messaggi.fissa", chat="Marta Esempio", messaggio=u, fissato=False)
    aspetta("e si toglie", lambda: aperta(M)["fissati"] == [])

FX, FY, FX2, FY2 = 1096, 658, 1096, 658      # «Fissa» nel menu, che in basso si ferma al bordo
m = subprocess.Popen([str(EXE / f"thechat-engine{E}")], env=AMB, stdout=subprocess.PIPE, text=True); m.stdout.readline()
try:
    for passo in ({"passo": "api", "api_id": "2", "api_hash": "0a" * 16}, {"passo": "telefono", "valore": "+39000"}, {"passo": "codice", "valore": "12345"}, {"passo": "password", "valore": "segreta"}):
        time.sleep(0.5); assert http_("/accesso", passo)["ok"]
    time.sleep(0.8); comando("settings.cambia", resta_acceso=True)
    giro()
finally:
    m.kill(); m.wait()
    if MAC: subprocess.run(["security", "delete-generic-password", "-s", VOCE], capture_output=True)
    if not male: time.sleep(0.5); shutil.rmtree(T, ignore_errors=True)
print(f"\n{len(male)} errori, tracce in {T}" if male else "\ntutto OK")
sys.exit(bool(male))
