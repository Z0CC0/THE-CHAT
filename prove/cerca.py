"""LA PROVA DELLA RICERCA: la rubrica di WhatsApp, i contatti e tutta Telegram; la finestra vera, mai mostrata, coi servizi finti. Niente rete, niente account.
   python prove/cerca.py [cartella per le foto]      serve `sh strumenti/costruisci.sh finta`, il Telegram finto che costruisce prove/prova.py, e Pillow."""
import http.client, json, os, pathlib, shutil, subprocess, sys, tempfile, time
from PIL import Image
from chiave import testata

R = pathlib.Path(__file__).resolve().parent.parent
T = pathlib.Path(tempfile.mkdtemp(prefix="the-chat-cerca-"))
FOTO = pathlib.Path(sys.argv[1]).resolve() if sys.argv[1:] else T
MAC = sys.platform == "darwin"; E = "" if MAC else ".exe"; VOCE = f"THE CHAT prova {os.getpid()}"
PORTA, EXE = "8826", pathlib.Path(os.environ.get("THECHAT_ESEGUIBILI") or R / "target/release")
AMB = {**os.environ, "THECHAT_PORT": PORTA, "THECHAT_DATA": str(T / "data"), "THECHAT_TDJSON": str(R / "target/finta/debug" / ("libtdjson.dylib" if MAC else "tdjson.dll")), "THECHAT_WHATSAPP": str(R / f"target/finta/wa-finta{E}"), "THECHAT_PORTACHIAVI": VOCE, "THECHAT_WAFINTA_QR": "0.3",
       "THECHAT_FINTA_LOG": str(T / "telegram.jsonl"), "THECHAT_WAFINTA_LOG": str(T / "whatsapp.jsonl"), "THECHAT_AVVISI": str(T / "avvisi.jsonl")}
(T / "data").mkdir(); (T / "data/settings.json").write_text('{"schema": 1}')   # impostazioni di prima delle due lingue: parla italiano
male = []

def ok(cosa, vero, visto=""):
    print("OK " if vero else "NO ", cosa, "" if vero else f"  <- {visto}", flush=True)
    if not vero: male.append(cosa)
def http_(via, corpo):
    c = http.client.HTTPConnection("127.0.0.1", int(PORTA), timeout=20)
    c.request("POST", via, json.dumps(corpo), {"Content-Type": "application/json", **testata(T / "data")}); return json.loads(c.getresponse().read())
def prova(id, **p): return http_("/commands", {"id": id, "params": p, "finestra": True, "limit": 1000})
def comando(id, **p): r = prova(id, **p); assert r["ok"], r; return r["results"][0]["data"]
def righe(f): return [json.loads(x) for x in (T / f).read_text(encoding="utf-8").splitlines()] if (T / f).exists() else []
def chat(nome): return next(c for c in http_("/vista", {})["chat"] if c["nome"] == nome)["chat"]
def messaggi(c): return http_("/vista", {"chat": c, "quanti": 40})["aperta"]["messaggi"]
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
    detto = subprocess.run([str(EXE / f"the-chat{E}"), "--gesti", ";".join(fuori + [f"{ora}:esci:"])], env=AMB, timeout=60, capture_output=True, text=True, encoding="utf-8").stdout
    return {n: json.loads(x) for n, x in (r.split(": ", 1) for r in detto.splitlines() if ": {" in r)}
foto = lambda n: f"foto:{FOTO / n}.png"
def pezzo(n, *dove): return Image.open(FOTO / f"{n}.png").convert("RGB").crop(dove)
def colori(i, c): return sum(1 for p in zip(*[iter(i.tobytes())] * 3) if all(abs(a - b) < 24 for a, b in zip(p, c)))
nomi = lambda v: [x["nome"] for x in v]
def cerca(testo, servizio, **p): return comando("contatti.cerca", testo=testo, servizio=servizio, **p)
fuori = lambda: [x["@type"] for x in righe("telegram.jsonl") if x["@type"].startswith(("searchPublic", "searchUserBy"))]

rosso = lambda n: colori(pezzo(n, 690, 685, 870, 735), (255, 32, 32))
bianchi = lambda n, *dove: colori(pezzo(n, *dove), (255, 255, 255))

def giro():
    # ---- Telegram, dai comandi
    v = cerca("sara", "telegram"); ok("un contatto con la sua chat", nomi(v) == ["Sara Esempio"] and v[0]["contatto"] and v[0]["chat"] and v[0]["sotto"] == "@saraesempio", v)
    v = cerca("ti", "telegram"); ok("un contatto senza chat, col numero", nomi(v) == ["Tino Rubrica"] and v[0]["contatto"] and v[0]["chat"] is None and v[0]["sotto"] == "+390000000020", v)
    ok("finche' non si chiede, a Telegram non arriva niente", cerca("@vera", "telegram") == [] and fuori() == [], fuori())
    r = http_("/commands", {"id": "contatti.cerca", "params": {"testo": "vera", "servizio": "telegram", "fuori": True}}); ok("dal terminale non si cerca fuori", not r["ok"] and "ai_invia" in r["error"] and fuori() == [], r)
    v = cerca("@vera", "telegram", fuori=True); ok("un utente e un canale che non sono contatti", [(x["nome"], x["genere"], x["sotto"], x["contatto"]) for x in v] == [("Vera Lontana", "privata", "@veralontana", False), ("Veramente Notizie", "canale", "@veranotizie", False)], v)
    v = cerca("vera", "telegram", fuori=True); ok("chi ha eliminato l'account non c'e'", nomi(v) == ["Vera Lontana", "Veramente Notizie"], v)
    ok("il @nome esatto, anche di chi e' gia' fra le chat, una volta sola", all(nomi(cerca(t, "telegram", fuori=True)) == ["Sara Esempio"] for t in ("@saraesempio", "t.me/saraesempio")))
    ok("per numero, comunque sia scritto", all(nomi(cerca(t, "telegram", fuori=True)) == ["Nora Numero"] for t in ("+390000000023", "0039 000 000-0023")) and cerca("+390000000099", "telegram", fuori=True) == [])
    ok("fuori e' solo Telegram, la rubrica non si mescola", cerca("tino", "telegram", fuori=True) == [] and nomi(cerca("tino", "telegram")) == ["Tino Rubrica"])
    ok("in rubrica anche per numero, senza prefisso o a pezzi", all(nomi(cerca(t, "telegram")) == ["Tino Rubrica"] for t in ("+39 000 000 0020", "000 000 0020", "00020")) and cerca("99999", "telegram") == [])
    r = prova("contatti.cerca", testo="333 000 0000", servizio="telegram", fuori=True); ok("senza prefisso lo dice", not r["ok"] and "prefisso" in r["error"], r)
    r = prova("contatti.cerca", testo=" "); ok("un testo vuoto non va", not r["ok"], r)
    r = prova("contatti.apri", contatto="nessuno"); ok("un id inventato non va", not r["ok"] and "contatti.cerca" in r["error"], r)
    quante = len(http_("/vista", {})["chat"])

    # ---- Telegram, dalla finestra: si cerca, si clicca, si apre, si scrive
    finestra("guarda:", "clic:220,62", 300, foto("prima"), "clic:200,106", 300, "clic:130,154", "tasti:tino", 900, foto("tg-cerca"), "clic:150,274", 1200, foto("tg-aperta"), "clic:600,709", "tasti:Ciao Tino", 200, "invio:", 900, foto("tg-scritto"), "clic:130,154", 200, "tasti:zzzz", 900, foto("tg-niente"))
    ok("cercare e aprire non manda niente, scrivere si'", [x["chat_id"] for x in righe("telegram.jsonl") if x["@type"] == "sendMessage"] == [20], [x for x in righe("telegram.jsonl") if x["@type"] == "sendMessage"])
    ok("e non si vede due volte", bianchi("tg-scritto", 30, 332, 270, 382) == 0 < bianchi("tg-scritto", 30, 227, 270, 282))
    t = next((c for c in http_("/vista", {})["chat"] if c["nome"] == "Tino Rubrica"), None); ok("col primo messaggio entra nell'elenco", t and t["ultimo"] == "Ciao Tino" and len(http_("/vista", {})["chat"]) == quante + 1, t)
    ok("e adesso ha la sua chat", cerca("tino", "telegram")[0]["chat"] == t["id"])
    comando("contatti.apri", contatto=str(-1000000000044)); a = http_("/vista", {"chat": -1000000000044})["aperta"]; ok("un canale si legge senza entrarci", a["nome"] == "Veramente Notizie" and a["messaggi"][0]["testo"] == "Prima notizia", a)
    ok("non entra nell'elenco, ma i comandi lo trovano", len(http_("/vista", {})["chat"]) == quante + 1 and comando("messaggi.list", chat="Veramente Notizie")[0]["testo"] == "Prima notizia")

    n = len(fuori()); finestra("guarda:", "clic:200,106", 300, "clic:130,154", "tasti:giulia", 900, foto("scrivendo")); ok("nella finestra, scrivere non chiede niente a Telegram", len(fuori()) == n, fuori()[n:])
    n = len(fuori()); finestra("guarda:", "clic:200,106", 300, "clic:130,154", "tasti:tin", 600, "clic:215,201", 900, "tasti:o", 900, foto("modo-telegram")); ok("nel modo Telegram si chiede col tasto, e la lettera dopo aspetta Invio", len(fuori()) == n + 1, fuori()[n:])
    finestra("guarda:", "clic:200,106", 300, "clic:130,154", "tasti:tin", 600, "clic:215,201", 700, "clic:85,201", 900, foto("modo-rubrica")); ok("tornando alla rubrica il contatto c'e'", bianchi("modo-rubrica", 30, 227, 270, 282) > 0 == bianchi("modo-telegram", 30, 227, 270, 282))
    finestra("guarda:", "clic:200,106", 300, "clic:130,154", "tasti:veram", 900, foto("rubrica"), "clic:215,201", 900, foto("trovato"), "clic:150,274", 1200, foto("canale"), "clic:780,709", 900, foto("canale-dentro"))
    ok("dalla finestra ci si unisce", [x["chat_id"] for x in righe("telegram.jsonl") if x["@type"] == "joinChat"] == [-1000000000044] and rosso("canale") > 2000 > rosso("canale-dentro"), (rosso("canale"), rosso("canale-dentro")))
    v = [c["nome"] for c in http_("/vista", {})["chat"]]; ok("ed entra nell'elenco", "Veramente Notizie" in v, v)
    r = prova("chat.unisciti", chat="Veramente Notizie"); ok("due volte no", not r["ok"], r)
    cerca("pesca", "telegram", fuori=True); comando("contatti.apri", contatto="-1000000000045"); comando("chat.unisciti", chat="Pescatori Veri")
    a = http_("/vista", {"chat": -1000000000045})["aperta"]; ok("dove decide un altro, si aspetta", a["unisciti"] == "chiesto", a)
    finestra("guarda:", "clic:200,106", 300, "clic:130,154", "tasti:pesca", 900, "clic:215,201", 900, "clic:150,274", 1200, foto("chiesto"), "clic:780,709", 400)
    ok("e il tasto non si preme piu'", len([x for x in righe("telegram.jsonl") if x["@type"] == "joinChat"]) == 2)

    # ---- chi aspettava se n'e' andato: la chat da aprire resta per la finestra dopo
    c = http.client.HTTPConnection("127.0.0.1", int(PORTA), timeout=5); r = http_("/attendi", {"revisione": -1})["revisione"]
    c.request("POST", "/attendi", json.dumps({"revisione": r}), {"Content-Type": "application/json", **testata(T / "data")}); time.sleep(0.3); c.close()
    comando("contatti.apri", contatto="5"); time.sleep(0.3); a = http_("/attendi", {"revisione": -1})["apri"]; ok("la chat da aprire non si perde con la finestra chiusa", a == 5, a)

    # ---- WhatsApp: la rubrica, che e' sul PC
    assert http_("/accesso", {"passo": "qr"})["ok"]
    aspetta("collegato WhatsApp", lambda: any(c["nome"] == "Marta Esempio" for c in http_("/vista", {})["chat"]))
    v = cerca("marta", "whatsapp"); ok("chi ha una chat", nomi(v) == ["Marta Esempio"] and v[0]["chat"], v)
    aspetta("la rubrica", lambda: nomi(cerca("rub", "whatsapp")) == ["Niccolò Rubrica", "Olga Rubrica"])
    v = cerca("rub", "whatsapp"); ok("chi non ne ha una, una volta sola", [(x["chat"], x["sotto"]) for x in v] == [(None, "+390000000021"), (None, "+390000000022")], v)
    ok("senza accento, per cognome e nome, o per numero", nomi(cerca("niccolo", "whatsapp")) == nomi(cerca("rubrica nic", "whatsapp")) == nomi(cerca("0000 0021", "whatsapp")) == ["Niccolò Rubrica"])
    ok("a meta' parola no", cerca("ubrica", "whatsapp") == [])
    ok("chi e' salvato solo con l'indirizzo nascosto si trova anche per numero", all([(x["nome"], x["sotto"]) for x in cerca(t, "whatsapp")] == [("Piero Nascosto", "+390000000007")] for t in ("piero", "+39 000 000 0007")), cerca("+39 000 000 0007", "whatsapp"))
    ok("per chi e' in rubrica non si chiede niente a WhatsApp", not [x for x in righe("whatsapp.jsonl") if x[0] == "numero"])
    r = http_("/commands", {"id": "contatti.apri", "params": {"contatto": cerca("piero", "whatsapp")[0]["id"]}}); ok("e si apre col suo nome, anche dal terminale, senza chiedere niente a WhatsApp", r["ok"] and "Piero Nascosto" in json.dumps(r) and not [x for x in righe("whatsapp.jsonl") if x[0] == "numero"], r)
    chiesti = lambda: [x[1] for x in righe("whatsapp.jsonl") if x[0] == "numero"]
    v = cerca("100 000 0099", "whatsapp"); ok("un numero fuori dalla rubrica si propone, col prefisso proprio, senza controllarlo", [(x["nome"], x["contatto"]) for x in v] == [("+391000000099", False)] and chiesti() == [], (v, chiesti()))
    r = http_("/commands", {"id": "contatti.apri", "params": {"contatto": v[0]["id"]}}); ok("dal terminale non si controlla", not r["ok"] and "ai_invia" in r["error"] and chiesti() == [], r)
    r = prova("contatti.apri", contatto=v[0]["id"]); ok("si controlla aprendolo", r["ok"] and chiesti() == ["+391000000099"], (r, chiesti()))
    # una chat aperta e mai usata resta, e chi risponde con l'indirizzo nascosto cade nella stessa
    r = prova("contatti.apri", contatto=cerca("+390000000005", "whatsapp")[0]["id"]); nuova = http_("/attendi", {"revisione": -1})["apri"]; ok("un numero che si presenta nascosto", r["ok"], r)
    riaccendi(); aspetta("dopo un riavvio la chat aperta c'e' ancora", lambda: (http_("/vista", {"chat": nuova})["aperta"] or {}).get("nome") == "+390000000005")
    comando("contatti.apri", contatto="390000000005@s.whatsapp.net"); comando("messaggi.invia", chat=r["results"][0]["data"]["id"], testo="Buongiorno")
    aspetta("la risposta cade nella stessa chat, non in una seconda", lambda: "eco: Buongiorno" in json.dumps(http_("/vista", {"chat": nuova})["aperta"]) and [c["nome"] for c in http_("/vista", {})["chat"]].count("+390000000005") == 1)
    r = prova("contatti.apri", contatto=cerca("+44 700 900 0000", "whatsapp")[0]["id"]); ok("uno che su WhatsApp non c'e' si dice", not r["ok"] and "non è su WhatsApp" in r["error"], r)
    prima = len([x for x in righe("whatsapp.jsonl") if x[0] == "messaggio"]); quante = len(http_("/vista", {})["chat"])
    finestra("guarda:", "clic:70,106", 400, "clic:130,154", "tasti:rubrica", 900, foto("wa-cerca"), "clic:150,232", 1200, foto("wa-aperta"), "clic:600,709", "tasti:Ciao", 200, "invio:", 900, foto("wa-scritto"))
    m = [x for x in righe("whatsapp.jsonl") if x[0] == "messaggio"][prima:]; ok("dalla finestra si apre e si scrive a chi non aveva una chat", len(m) == 1 and "390000000021" in json.dumps(m[0]), m)
    t = [c["nome"] for c in http_("/vista", {})["chat"]]; ok("e la chat entra nell'elenco", "Niccolò Rubrica" in t and len(t) == quante + 1, t)
    v = comando("contatti.cerca", testo="rubrica"); ok("senza dire il servizio si cerca in tutti e due", {x["servizio"] for x in v} == {"whatsapp", "telegram"}, v)

    # ---- dal terminale, a lettura spenta, non si cerca
    comando("settings.cambia", ai_telegram=False, ai_whatsapp=False)
    r = http_("/commands", {"id": "contatti.cerca", "params": {"testo": "sara"}}); ok("a lettura spenta il terminale non cerca", not r["ok"] and "spenta" in r["error"], r)
    r = http_("/commands", {"id": "chat.unisciti", "params": {"chat": "Pescatori Veri"}}); ok("ne' entra in un gruppo", not r["ok"], r)
    r = http_("/commands", {"id": "contatti.apri", "params": {"contatto": "5"}}); ok("ne' apre", not r["ok"] and "spenta" in r["error"], r)

def accendi():
    global m
    m = subprocess.Popen([str(EXE / f"thechat-engine{E}")], env=AMB, stdout=subprocess.PIPE, text=True); m.stdout.readline()
def riaccendi(): m.kill(); m.wait(); time.sleep(0.8); accendi(); time.sleep(1); [(http_("/accesso", p), time.sleep(0.5)) for p in ENTRA[1:]]
ENTRA = ({"passo": "api", "api_id": "2", "api_hash": "0a" * 16}, {"passo": "telefono", "valore": "+39000"}, {"passo": "codice", "valore": "12345"}, {"passo": "password", "valore": "segreta"})
accendi()
try:
    for passo in ENTRA:
        time.sleep(0.5); assert http_("/accesso", passo)["ok"]
    time.sleep(0.8); comando("settings.cambia", resta_acceso=True)
    giro()
finally:
    m.kill(); m.wait()
    if MAC: subprocess.run(["security", "delete-generic-password", "-s", VOCE], capture_output=True)
    if not male: time.sleep(0.5); shutil.rmtree(T, ignore_errors=True)
print(f"\n{len(male)} errori, tracce in {T}" if male else "\ntutto OK")
sys.exit(bool(male))
