"""LA PROVA DEI SONDAGGI: motore, ponte e finestra veri, mai mostrata, coi servizi finti. Niente rete, niente account.
   python prove/sondaggi.py [cartella per le foto] [finestra.exe]      serve `sh strumenti/costruisci.sh finta`, il Telegram finto che costruisce prove/prova.py, e Pillow."""
import hashlib, http.client, json, os, pathlib, re, shutil, subprocess, sys, tempfile, time
from PIL import Image
from chiave import testata

R = pathlib.Path(__file__).resolve().parent.parent
T = pathlib.Path(tempfile.mkdtemp(prefix="the-chat-sondaggi-"))
FOTO = pathlib.Path(sys.argv[1]).resolve() if sys.argv[1:] else T
MAC = sys.platform == "darwin"; E = "" if MAC else ".exe"; VOCE = f"THE CHAT prova {os.getpid()}"
PORTA, EXE = "8823", pathlib.Path(os.environ.get("THECHAT_ESEGUIBILI") or R / "target/release")
APP = sys.argv[2] if sys.argv[2:] else str(EXE / f"the-chat{E}")
AMB = {**os.environ, "THECHAT_PORT": PORTA, "THECHAT_DATA": str(T / "data"), "THECHAT_TDJSON": str(R / "target/finta/debug" / ("libtdjson.dylib" if MAC else "tdjson.dll")), "THECHAT_WHATSAPP": str(R / f"target/finta/wa-finta{E}"), "THECHAT_PORTACHIAVI": VOCE, "THECHAT_WAFINTA_QR": "0.3",
       "THECHAT_FINTA_LOG": str(T / "telegram.jsonl"), "THECHAT_WAFINTA_LOG": str(T / "whatsapp.jsonl"), "THECHAT_AVVISI": str(T / "avvisi.jsonl"), "THECHAT_FINTA_SONDAGGI": "1", "THECHAT_WAFINTA_SONDAGGI": "1"}
male = []

def ok(cosa, vero, visto=""):
    print("OK " if vero else "NO ", cosa, "" if vero else f"  <- {visto}")
    if not vero: male.append(cosa)
def http_(via, corpo):
    c = http.client.HTTPConnection("127.0.0.1", int(PORTA), timeout=30)
    c.request("POST", via, json.dumps(corpo), {"Content-Type": "application/json", **testata(AMB["THECHAT_DATA"])}); return json.loads(c.getresponse().read())
def comando(id, finestra=True, **p): return http_("/commands", {"id": id, "params": p, "finestra": finestra})
def dati(id, **p): r = comando(id, **p); assert r["ok"], (id, p, r); return r["results"][0]["data"]
def chat(nome): return next((c for c in http_("/vista", {})["chat"] if c["nome"] == nome), None)
def aperta(c): return http_("/vista", {"chat": c, "quanti": 100})["aperta"]
def sondaggio(c, domanda): return next(m for m in aperta(c)["messaggi"] if m["testo"] == domanda)
def conti(m): return [(s["voti"], s["mia"]) for s in m["voto"]["scelte"]]
def righe(f): return [json.loads(x) for x in (cartella / f).read_text("utf-8").splitlines()] if (cartella / f).exists() else []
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
        else: fuori.append(f"{ora}:{x}"); ora += 60
    subprocess.run([APP, "--gesti", ";".join(fuori + [f"{ora}:esci:"])], env=AMB, timeout=60, capture_output=True)
foto = lambda n: f"foto:{FOTO / n}.png"
def pezzo(n, *dove): return Image.open(FOTO / f"{n}.png").convert("RGB").crop(dove).tobytes()

cartella = T
def accendi(nome):
    """Un motore suo, coi dati suoi: ogni parte comincia dalle stesse chat."""
    global cartella, m
    cartella = T / nome; (cartella / "data").mkdir(parents=True); (cartella / "data/settings.json").write_text('{"schema": 1}')   # impostazioni di prima delle due lingue: parla italiano
    AMB.update(THECHAT_DATA=str(cartella / "data"), THECHAT_FINTA_LOG=str(cartella / "telegram.jsonl"), THECHAT_WAFINTA_LOG=str(cartella / "whatsapp.jsonl"))
    m = subprocess.Popen([str(EXE / f"thechat-engine{E}")], env=AMB, stdout=subprocess.PIPE, text=True); m.stdout.readline()
    for passo in ({"passo": "api", "api_id": "2", "api_hash": "0a" * 16}, {"passo": "telefono", "valore": "+39000"}, {"passo": "codice", "valore": "12345"}, {"passo": "password", "valore": "segreta"}):
        time.sleep(0.5); assert http_("/accesso", passo)["ok"]
    time.sleep(0.8); assert comando("settings.cambia", resta_acceso=True)["ok"]
def spegni():
    m.kill(); m.wait()
    if MAC: subprocess.run(["security", "delete-generic-password", "-s", VOCE], capture_output=True)

def telegram():
    M = chat("Marta Prova")["chat"]
    vota = lambda domanda, *s, **k: comando("messaggi.vota", chat="Marta Prova", messaggio=sondaggio(M, domanda)["id"], scelte=list(s), **k)
    mandati = lambda: [r["option_ids"] for r in righe("telegram.jsonl") if r["@type"] == "setPollAnswer"]
    s = sondaggio(M, "Che giorno?")["voto"]
    ok("le scelte nell'ordine che vuole Telegram", [x["testo"] for x in s["scelte"]] == ["Lunedì", "Sabato", "Domenica"], s)
    ok("prima di votare i conti non si sanno", not s["conti"] and s["si_vota"] and not s["votato"], s)
    ok("un sondaggio si legge anche dal terminale", sondaggio(M, "Che giorno?")["sondaggio"][0] == "1. Lunedì: 0 voti")
    r = vota("Che giorno?", 2, finestra=False)
    ok("dal terminale non si vota", not r["ok"] and "non si invia" in r["error"] and not mandati(), r)
    ok("scelte che non ci sono", all(not vota("Che giorno?", *x)["ok"] for x in ([0], [4], ["Sabato"], [1, 2])) and not mandati())
    ok("ritirare un voto mai dato", "non hai votato" in vota("Che giorno?")["error"])
    ok("si vota, col posto che gli da' Telegram", vota("Che giorno?", 2)["ok"] and mandati() == [[0]], mandati())
    ok("e si vedono i conti", conti(sondaggio(M, "Che giorno?")) == [(0, False), (3, True), (1, False)] and sondaggio(M, "Che giorno?")["voto"]["votanti"] == 4, sondaggio(M, "Che giorno?"))
    vota("Che giorno?", 3); ok("si cambia idea", conti(sondaggio(M, "Che giorno?")) == [(0, False), (2, False), (2, True)])
    vota("Che giorno?"); ok("si ritira", mandati()[-1] == [] and not sondaggio(M, "Che giorno?")["voto"]["votato"])
    ok("piu' scelte dove si puo'", vota("Cosa porti?", 1, 3, 3)["ok"] and mandati()[-1] == [0, 2], mandati())
    ok("chiuso: non si vota", "chiuso" in vota("Si va?", 1)["error"] and sondaggio(M, "Si va?")["voto"]["conti"])
    ok("un quiz dice qual era giusta", vota("Quanto è alto il monte?", 1)["ok"] and [x["giusta"] for x in sondaggio(M, "Quanto è alto il monte?")["voto"]["scelte"]] == [False, True, False])
    ok("e non si ripete", "non si cambia" in vota("Quanto è alto il monte?", 2)["error"] and "non si cambia" in vota("Quanto è alto il monte?")["error"])
    r = comando("messaggi.vota", chat="Sara Esempio", messaggio=aperta(chat("Sara Esempio")["chat"])["messaggi"][0]["id"], scelte=[1])
    ok("un messaggio che non e' un sondaggio", "un sondaggio" in r["error"], r)

    # ---- crearne uno
    crea = lambda dove, d, s, **k: comando("messaggi.sondaggio", chat=dove, domanda=d, scelte=s, **k)
    creati = lambda: [r["input_message_content"] for r in righe("telegram.jsonl") if r["@type"] == "sendMessage" and r["input_message_content"]["@type"] == "inputMessagePoll"]
    r = crea("Gruppo Prova", "Dove?", ["Mare", "Monti"], finestra=False); ok("dal terminale non si crea", not r["ok"] and not creati(), r)
    ok("quelli sbagliati non partono", all(not crea("Gruppo Prova", d, s)["ok"] for d, s in (("", ["a", "b"]), ("x" * 256, ["a", "b"]), ("Dove?", ["Mare"]), ("Dove?", ["Mare", " Mare "]), ("Dove?", ["a", "x" * 101]), ("Dove?", [str(i) for i in range(13)]))) and not creati())
    r = crea("Marta Prova", "Dove?", ["Mare", "Monti"]); ok("in una chat privata Telegram non li accetta, e si dice", "gruppi" in r["error"] and not creati(), r)
    P = chat("Gruppo Prova")["chat"]
    ok("si crea, e compare", crea("Gruppo Prova", "Dove?", ["Mare", " Monti ", ""], piu=True, anonimo=False)["ok"])
    aspetta("con le sue scelte", lambda: sondaggio(P, "Dove?") and [x["testo"] for x in sondaggio(P, "Dove?")["voto"]["scelte"]] == ["Mare", "Monti"])
    c = creati()[0]; ok("più risposte e voti visibili arrivano a Telegram", c["allows_multiple_answers"] and not c["is_anonymous"] and c["question"]["text"] == "Dove?", c)
    # ---- chi amministra in anonimo non vota: Telegram lo rifiuta, e si dice a parole
    crea("Gruppo Prova", "Da anonimo?", ["Sì", "No"]); aspetta("un altro", lambda: sondaggio(P, "Da anonimo?"))
    r = comando("messaggi.vota", chat="Gruppo Prova", messaggio=sondaggio(P, "Da anonimo?")["id"], scelte=[1]); ok("il rifiuto si capisce", not r["ok"] and "amministratore anonimo" in r["error"] and "ANONYMOUS" not in r["error"], r)

def whatsapp():
    assert http_("/accesso", {"passo": "qr"})["ok"]
    aspetta("collegato WhatsApp", lambda: chat("Gita al lago") and "Si parte?" in json.dumps(aperta(chat("Gita al lago")["chat"])))
    G = chat("Gita al lago")["chat"]
    vota = lambda domanda, *s: comando("messaggi.vota", chat="Gita al lago", messaggio=sondaggio(G, domanda)["id"], scelte=list(s))
    voti = lambda: [r for r in righe("whatsapp.jsonl") if r[0] == "voto"]
    impronta = lambda *n: ",".join(hashlib.sha256(x.encode()).hexdigest() for x in n)
    aspetta("i voti degli altri si decifrano, e vale l'ultimo", lambda: conti(sondaggio(G, "Che giorno?")) == [(0, False), (2, False), (0, False)])
    ok("anche quelli arrivati con la storia", conti(sondaggio(G, "Chi guida?")) == [(0, False), (1, False)], sondaggio(G, "Chi guida?"))
    aspetta("un voto ritirato non conta", lambda: conti(sondaggio(G, "Cosa porti?")) == [(1, False), (0, False), (1, False)] and sondaggio(G, "Cosa porti?")["voto"]["votanti"] == 1)
    ok("si vota", vota("Che giorno?", 1)["ok"] and conti(sondaggio(G, "Che giorno?")) == [(1, True), (2, False), (0, False)])
    ok("e gli altri leggono proprio quello", voti() == [["voto", "P2", impronta("Sabato")]], voti())
    vota("Che giorno?", 2); ok("si cambia idea", conti(sondaggio(G, "Che giorno?")) == [(0, False), (3, True), (0, False)] and voti()[-1][2] == impronta("Domenica"))
    vota("Che giorno?"); ok("si ritira", conti(sondaggio(G, "Che giorno?")) == [(0, False), (2, False), (0, False)] and voti()[-1][2] == "", voti()[-1])
    ok("una sola dove se ne vuole una", not vota("Che giorno?", 1, 2)["ok"])
    ok("piu' scelte dove si puo'", vota("Cosa porti?", 2, 3)["ok"] and voti()[-1][2] == impronta("Vino", "Dolce") and conti(sondaggio(G, "Cosa porti?")) == [(1, False), (1, True), (2, True)])
    ok("chiuso", "chiuso" in vota("Si parte?", 1)["error"])
    r = comando("messaggi.sondaggio", chat="Gita al lago", domanda="Che ora?", scelte=["Otto", "Nove", "Dieci"], piu=True); ok("se ne crea uno", r["ok"], r)
    aspetta("e compare", lambda: sondaggio(G, "Che ora?"))
    aspetta("nel proprio si vota", lambda: vota("Che ora?", 1, 3)["ok"] and conti(sondaggio(G, "Che ora?")) == [(1, True), (0, False), (1, True)])
    r = comando("messaggi.sondaggio", chat="Marta Esempio", domanda="Vieni?", scelte=["Sì", "No"]); ok("anche in una chat privata", r["ok"], r)
    n = len(voti()); r = vota("Chi guida?", 1)
    ok("senza la chiave lo dice, e non parte niente", "dal telefono" in r["error"] and len(voti()) == n, r)

def schema():
    tl = R / "tdlib/td_api.tl"
    if not tl.exists(): return print("--  schema: manca tdlib/td_api.tl")
    tipi = {m[1]: {c.split(":")[0] for c in m[2].split()} for m in (re.match(r"([a-z]\w*)((?: \w+:[\w<>]+)*) = \w+;", r) for r in tl.read_text("utf-8").splitlines()) if m}
    sbagli = {f"{r['@type']}.{k}" for r in righe("telegram.jsonl") for k in r if not k.startswith("@") and k not in tipi.get(r["@type"], ())}
    ok("le richieste sono nello schema di TDLib", not sbagli, sbagli)

def con_la_finestra():
    """Gli stessi gesti di una persona. La chat di Marta Prova e' la quarta; i suoi due sondaggi in fondo stanno a y 333-413 e 524-604."""
    M = chat("Marta Prova")["chat"]
    mandati = lambda: [r["option_ids"] for r in righe("telegram.jsonl") if r["@type"] == "setPollAnswer"]
    finestra("clic:150,431", 900, foto("prima"), "clic:600,564", 900, foto("votato"))
    ok("un clic su una scelta e' il voto", mandati() == [[0]] and sondaggio(M, "Che giorno?")["voto"]["votato"], mandati())
    ok("e la barra si riempie", pezzo("prima", 331, 547, 651, 581) != pezzo("votato", 331, 547, 651, 581))
    finestra("clic:150,431", 900, "clic:600,564", 900)
    ok("sulla propria scelta, lo ritira", mandati()[1:] == [[]], mandati())
    finestra("clic:150,431", 900, "clic:500,333", 250, "clic:500,413", 250, foto("scelte"))
    ok("dove se ne prendono di piu', finche' non si conferma non parte niente", len(mandati()) == 2, mandati())
    finestra("clic:150,431", 900, "clic:500,333", 250, "clic:500,413", 250, "clic:612,437", 900, foto("confermato"))
    ok("con «Vota» partono insieme", mandati()[2:] == [[0, 2]], mandati())
    finestra("clic:150,431", 900, "clic:600,564", 900, "destro:500,490", 400, foto("menu"), "clic:552,548", 900, foto("ritirato"))
    ok("dal menu si ritira", mandati()[3:] == [[0], []], mandati())
    finestra("clic:150,254", 900, "clic:336,709", 400, foto("piu"), "clic:400,660", 500, foto("nuovo"), "tasti:Pizza?", 300, foto("domanda"), "clic:640,333", 200, "tasti:Margherita", 200, "clic:640,381", 200, "tasti:Marinara", 300, foto("scritto"), "clic:783,534", 900, foto("inviato"))
    c = [r["input_message_content"] for r in righe("telegram.jsonl") if r["@type"] == "sendMessage"]
    ok("dal pannello si crea un sondaggio, e nient'altro", len(c) == 1 and c[0]["question"]["text"] == "Pizza?" and [x["text"]["text"] for x in c[0]["options"]] == ["Margherita", "Marinara"] and c[0]["is_anonymous"], c)

try:
    accendi("motore"); telegram(); whatsapp(); schema(); spegni()
    accendi("finestra"); con_la_finestra(); schema()
finally:
    spegni()
    if not male: time.sleep(0.5); shutil.rmtree(T, ignore_errors=True)
print(f"\n{len(male)} errori, tracce in {T}" if male else "\ntutto OK")
sys.exit(bool(male))
