"""LA PROVA DELLE DUE LINGUE: motore, ponte, terminale e finestra veri, mai mostrata, coi servizi finti. Niente rete, niente account.
   python prove/lingue.py [cartella per le foto]      serve `sh strumenti/costruisci.sh finta`, e il Telegram finto che costruisce prove/prova.py.
   Le foto sono da guardare: ogni schermata due volte, `en-…` e `it-…`. Che ogni testo abbia il suo inglese lo prova `cargo test --test lingue`."""
import http.client, json, os, pathlib, re, shutil, subprocess, sys, tempfile, time
from chiave import testata

R = pathlib.Path(__file__).resolve().parent.parent
T = pathlib.Path(tempfile.mkdtemp(prefix="the-chat-lingue-"))
FOTO = pathlib.Path(sys.argv[1]).resolve() if sys.argv[1:] else T
FOTO.mkdir(exist_ok=True)
MAC = sys.platform == "darwin"; E = "" if MAC else ".exe"; VOCE = f"THE CHAT prova {os.getpid()}"
PORTA, EXE = "8827", pathlib.Path(os.environ.get("THECHAT_ESEGUIBILI") or R / "target/release")
AMB = {**os.environ, "THECHAT_PORT": PORTA, "THECHAT_DATA": str(T / "data"), "THECHAT_TDJSON": str(R / "target/finta/debug" / ("libtdjson.dylib" if MAC else "tdjson.dll")), "THECHAT_WHATSAPP": str(R / f"target/finta/wa-finta{E}"), "THECHAT_PORTACHIAVI": VOCE, "THECHAT_WAFINTA_QR": "4",
       "THECHAT_FINTA_LOG": str(T / "telegram.jsonl"), "THECHAT_WAFINTA_LOG": str(T / "whatsapp.jsonl"), "THECHAT_AVVISI": str(T / "avvisi.jsonl"), "THECHAT_FINTA_SONDAGGI": "1", "THECHAT_WAFINTA_SONDAGGI": "1", "THECHAT_FINTA_DOC": str(T / "gita.pdf")}
male = []

def ok(cosa, vero, visto=""):
    print("OK " if vero else "NO ", cosa, "" if vero else f"  <- {visto}")
    if not vero: male.append(cosa)
def http_(via, corpo):
    c = http.client.HTTPConnection("127.0.0.1", int(PORTA), timeout=30)
    c.request("POST", via, json.dumps(corpo), {"Content-Type": "application/json", **testata(T / "data")}); return json.loads(c.getresponse().read())
def prova(id, finestra=True, **p): return http_("/commands", {"id": id, "params": p, "finestra": finestra})
def comando(id, **p): r = prova(id, **p); assert r["ok"], r; return r["results"][0]["data"]
def tc(*a): x = subprocess.run([str(EXE / f"thechat{E}"), *a], env=AMB, capture_output=True, text=True, encoding="utf-8"); return x.stdout + x.stderr
def scelta(): return json.loads((T / "data/settings.json").read_text("utf-8")).get("lingua")
def chat(nome): return next(c for c in http_("/vista", {})["chat"] if c["nome"] == nome)
def finestra(*g):
    ora, fuori = 1200, []
    for x in g:
        if isinstance(x, int): ora += x
        else: fuori.append(f"{ora}:{x}"); ora += 60
    r = subprocess.run([str(EXE / f"the-chat{E}"), "--gesti", ";".join(fuori + [f"{ora}:esci:"])], env=AMB, timeout=90, capture_output=True, text=True, encoding="utf-8")
    return {n: json.loads(v) for n, v in re.findall(r"^(\w[\w-]*): (\{.*\})$", r.stdout, re.M)}
def foto(n): return f"foto:{FOTO / n}.png"
def due(n): return foto("nasce"), 250, foto(n)      # nascosta, la finestra disegna solo per le foto
def accendi(): 
    p = subprocess.Popen([str(EXE / f"thechat-engine{E}")], env=AMB, stdout=subprocess.PIPE, text=True); p.stdout.readline(); return p
ITALIANO = re.compile(r"[àèìòù«»]|\b(il|la|di|del|della|che|non|per|con|una?|gli|sono|solo|dal|dalla|nel)\b")
# i nomi dei comandi, dei parametri e dei valori non cambiano
def inglese(t): return not ITALIANO.search(re.sub(r"[a-z]+[._][a-z_]+|\"[^\"]*\"", "", t))

def accesso():
    ok("un'app nuova parte in inglese, e lo scrive", scelta() == "en", scelta())
    finestra("clic:200,106", 300, *due("en-api"), "clic:220,62", 300, *due("en-impostazioni-fuori"), "clic:220,62", 200, "clic:70,106", 300, *due("en-qr-prima"))
    r = http_("/accesso", {"passo": "api", "api_id": "x", "api_hash": "0a" * 16}); ok("un errore dell'accesso", r["error"] == "api_id: digits only", r)
    for passo, nome in (({"passo": "api", "api_id": "2", "api_hash": "0a" * 16}, "telefono"), ({"passo": "telefono", "valore": "+39000"}, "codice"), ({"passo": "codice", "valore": "12345"}, "password"), ({"passo": "password", "valore": "segreta"}, None)):
        time.sleep(0.5); r = http_("/accesso", passo); assert r["ok"], r
        if nome: time.sleep(0.4); finestra("clic:200,106", 300, *due(f"en-{nome}"))
    time.sleep(0.8); comando("settings.cambia", resta_acceso=True)
    http_("/accesso", {"passo": "qr"}); finestra("clic:70,106", 300, *due("en-qr")); time.sleep(5)

def schermate(l):
    """Le stesse per ogni lingua."""
    P = "clic:150,254"
    finestra("guarda:", "clic:200,106", 300, *due(f"{l}-telegram"), "clic:220,62", 400, *due(f"{l}-impostazioni"), "rotella:700,500,-2000", 200, *due(f"{l}-impostazioni-fondo"))
    finestra("guarda:", "clic:200,106", 200, P, 900, *due(f"{l}-chat"), "destro:1040,609", 400, *due(f"{l}-menu-messaggio"), "esc:", "destro:150,254", 300, *due(f"{l}-menu-chat"), "esc:",
        "clic:1082,709", 300, *due(f"{l}-emoji"), "tasti:zzzz", 300, *due(f"{l}-emoji-niente"))
    finestra("guarda:", "clic:200,106", 300, "clic:130,154", "tasti:tin", 700, *due(f"{l}-cerca"), "clic:215,201", 900, *due(f"{l}-cerca-telegram"), "clic:70,106", 400, *due(f"{l}-whatsapp"), "clic:150,254", 900, *due(f"{l}-whatsapp-chat"),
        "clic:336,709", 400, *due(f"{l}-menu-piu"), "clic:400,660", 400, *due(f"{l}-sondaggio"), "esc:", 200, "clic:150,313", 900, *due(f"{l}-gruppo"), "destro:150,313", 300, "clic:200,480", 300, *due(f"{l}-esci"), "esc:", "clic:130,196", 500, *due(f"{l}-archivio"))
    finestra("guarda:", "clic:200,106", 200, P, 900, "destro:1040,609", 300, "clic:1080,562", 400, *due(f"{l}-rispondi"), "clic:200,106", 200, "clic:150,431", 900, *due(f"{l}-sondaggi"), "clic:150,490", 900, *due(f"{l}-argomenti"), "clic:244,62", 500, *due(f"{l}-ridotta"))

def testi(l):
    en = l == "en"
    r = prova("messaggi.invia", chat="Paolo Finto", testo=" "); ok(f"{l}: un errore", (("accepted: a text that is not empty, or a file" if en else "accepted: un testo non vuoto, o un file") in r["error"]), r)
    r = prova("messaggi.invia", finestra=False, chat="Paolo Finto", testo="x"); ok(f"{l}: un rifiuto al terminale", ("nothing is sent from the terminal" if en else "dal terminale non si invia") in r["error"], r)
    r = prova("contatti.apri", contatto="447009000000@s.whatsapp.net"); ok(f"{l}: un errore del ponte di WhatsApp", ("is not on WhatsApp" if en else "non è su WhatsApp") in r["error"], r)
    r = prova("archivio.sql", query="delete from chat"); ok(f"{l}: un altro", ("queries only" if en else "solo domande") in r["error"], r)
    t = tc("commands"); ok(f"{l}: i comandi al terminale", (inglese(t) if en else "apre una chat nella finestra" in t), [x for x in t.splitlines() if not inglese(x)])
    t = "\n".join(tc("describe", c) for c in ("contatti.cerca", "messaggi.sondaggio", "settings.cambia")); ok(f"{l}: e la loro spiegazione", (inglese(t.replace("fuori", "").replace("con_", "")) if en else "la lingua della finestra" in t), [x for x in t.splitlines() if not inglese(x)])
    ok(f"{l}: un avviso di servizio in fondo a una chat", all(inglese(c["ultimo"]) for c in http_("/vista", {})["chat"] if c["ultimo"].startswith(("You ", "Hai "))) == en or not [c for c in http_("/vista", {})["chat"] if c["ultimo"].startswith(("You ", "Hai "))], [c["ultimo"] for c in http_("/vista", {})["chat"]])
    ok(f"{l}: chi scrive sono sempre «io»", {m["autore"] for m in comando("messaggi.list", chat="Paolo Finto") if m["stato"] != "ricevuto"} == {"io"})
    valori = {c["genere"] for c in comando("chat.list")}; ok(f"{l}: i valori dei dati non cambiano", "privata" in valori and "gruppo" in valori, valori)

def giro():
    accesso()
    comando("messaggi.invia", chat="Paolo Finto", testo="Ci vediamo alle nove"); comando("messaggi.fissa", chat="Paolo Finto", messaggio=comando("messaggi.list", chat="Paolo Finto")[-1]["id"], fissato=True)
    testi("en"); schermate("en")
    finestra("guarda:", "clic:220,62", 500, *due("cambio-prima"), "clic:1201,137", 900, *due("cambio-dopo"))
    ok("si sceglie l'italiano dalle impostazioni", scelta() == "it", scelta())
    ok("le altre scelte restano", json.loads((T / "data/settings.json").read_text("utf-8"))["resta_acceso"] is True)
    time.sleep(0.6); testi("it"); schermate("it")
    comando("settings.cambia", lingua="en"); ok("e si torna all'inglese, anche col comando", scelta() == "en")
    testi("en")
    r = prova("file.svuota"); ok("in inglese i file si eliminano davvero", r["ok"] and comando("file.spazio")["file"] == 0, r)

m = accendi()
try:
    giro()
    # riaperta, non torna italiana perche' adesso ci sono dei dati
    m.kill(); m.wait(); m = accendi(); time.sleep(0.6); ok("riaperta resta in inglese", comando("settings.read")["lingua"] == "en")
    m.kill(); m.wait(); s = json.loads((T / "data/settings.json").read_text("utf-8")); s.pop("lingua"); (T / "data/settings.json").write_text(json.dumps(s))
    m = accendi(); time.sleep(0.6); ok("aggiornando un'app di prima si resta in italiano", scelta() == "it" and comando("settings.read")["lingua"] == "it", scelta())
finally:
    m.kill(); m.wait()
    if MAC: subprocess.run(["security", "delete-generic-password", "-s", VOCE], capture_output=True)
    if not male: time.sleep(0.5); shutil.rmtree(T, ignore_errors=True)
print(f"\n{len(male)} errori, tracce in {T}" if male else "\ntutto OK")
sys.exit(bool(male))
