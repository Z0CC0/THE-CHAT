"""LA PROVA DELLA STORIA LUNGA E DELLE REAZIONI: la finestra vera, mai mostrata, col Telegram finto. Niente rete, niente account.
   python prove/storia.py [cartella per le foto]      serve `sh strumenti/costruisci.sh finta`, il Telegram finto che costruisce prove/prova.py, e Pillow."""
import http.client, json, os, pathlib, shutil, subprocess, sys, tempfile, threading, time
from PIL import Image
from chiave import testata

R = pathlib.Path(__file__).resolve().parent.parent
T = pathlib.Path(tempfile.mkdtemp(prefix="the-chat-storia-"))
FOTO = pathlib.Path(sys.argv[1]).resolve() if sys.argv[1:] else T
MAC = sys.platform == "darwin"; E = "" if MAC else ".exe"; VOCE = f"THE CHAT prova {os.getpid()}"
PORTA, EXE = "8819", pathlib.Path(os.environ.get("THECHAT_ESEGUIBILI") or R / "target/release")
AMB = {**os.environ, "THECHAT_PORT": PORTA, "THECHAT_DATA": str(T / "data"), "THECHAT_TDJSON": str(R / "target/finta/debug" / ("libtdjson.dylib" if MAC else "tdjson.dll")), "THECHAT_WHATSAPP": str(R / f"target/finta/wa-finta{E}"), "THECHAT_PORTACHIAVI": VOCE, "THECHAT_WAFINTA_QR": "0.3", "THECHAT_FINTA_GUASTO": "1", "THECHAT_FINTA_LENTA": "70",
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
def prova(id, **p): return http_("/commands", {"id": id, "params": p, "finestra": True})
def chat(nome): return next(c for c in http_("/vista", {})["chat"] if c["nome"] == nome)
def aperta(c, quanti=40, perno=0): return http_("/vista", {"chat": c, "argomento": 0, "quanti": quanti, "perno": perno})["aperta"]
def finestra(*g):
    ora, fuori = 1300, []
    for x in g:
        if isinstance(x, int): ora += x
        else: fuori.append(f"{ora}:{x}"); ora += 30
    detto = subprocess.run([str(EXE / f"the-chat{E}"), "--gesti", ";".join(fuori + [f"{ora}:esci:"])], env=AMB, timeout=100, capture_output=True, text=True, encoding="utf-8").stdout
    return {n: json.loads(x) for n, x in (r.split(": ", 1) for r in detto.splitlines() if ": {" in r)}
foto = lambda n: f"foto:{FOTO / n}.png"
# senza la freccia per tornare giu', che va e viene
def messaggi(n): return Image.open(FOTO / f"{n}.png").convert("L").crop((297, 141, 1235, 620)).tobytes()

QUANTI, PASSI = 600, 32
def giro():
    for i in range(QUANTI): comando("messaggi.invia", chat="Paolo Finto", testo=f"Riga {i}")
    P = chat("Paolo Finto")["chat"]
    # ---- il motore: un pezzo attorno a un messaggio
    a = aperta(P, 100); m = a["messaggi"]
    ok("gli ultimi", len(m) == 100 and a["fondo"] and not a["cima"], (len(m), a["fondo"], a["cima"]))
    b = aperta(P, 60, m[0]["id"]); t = [x["testo"] for x in b["messaggi"]]
    ok("attorno a un messaggio, senza buchi ne' doppioni", t == [f"Riga {i}" for i in range(471, 531)] and not b["fondo"] and not b["cima"], t[:2] + t[-2:])
    primo = comando("messaggi.cerca", chat="Paolo Finto", testo="sistemato")["results"][0]["data"][0]["id"]
    comando("messaggi.fissa", chat="Paolo Finto", messaggio=primo, fissato=True)

    # ---- salire con la rotella fino al primo messaggio di sempre
    su = []
    for i in range(PASSI): su += ["rotella:760,400,900", foto(f"a{i}"), 230, foto("nasce"), 60, foto(f"b{i}"), f"dove:p{i}"]
    v = finestra("clic:150,254", 1000, foto("inizio"), 200, foto("inizio"), "dove:aperta", *su, "clic:1225,641", 700, foto("nasce"), 400, foto("giu"), "dove:giu")
    p = [v[f"p{i}"] for i in range(PASSI)]
    ok("si arriva al primo messaggio", p[-1]["cima"] and p[-1]["primo"] == "Ho sistemato la bici", p[-1])
    ok("in memoria mai piu' di 120 messaggi", max(x["righe"] for x in p) <= 120 < QUANTI, max(x["righe"] for x in p))
    fermi = [messaggi(f"a{i}") == messaggi(f"b{i}") for i in range(PASSI)]
    ok("mentre arrivano gli altri, cio' che si legge non si muove", all(fermi), [i for i, x in enumerate(fermi) if not x])
    ok("la freccia riporta agli ultimi", not v["giu"]["staccata"] and v["giu"]["ultimo"] == "Hai fissato un messaggio" and messaggi("giu") == messaggi("inizio"), v["giu"])

    # ---- il messaggio fissato piu' vecchio di tutti, e poi giu' con la rotella
    giu = []
    for i in range(PASSI): giu += ["rotella:760,400,-900", foto(f"c{i}"), 230, foto("nasce"), 60, foto(f"d{i}"), f"dove:g{i}"]
    v = finestra("clic:150,254", 1000, foto("inizio"), "clic:700,118", 500, foto("nasce"), 500, foto("vecchio"), "dove:vecchio", *giu)
    ok("il clic arriva al messaggio fissato, 600 messaggi indietro", v["vecchio"]["primo"] == "Ho sistemato la bici" and v["vecchio"]["staccata"] and not v["vecchio"]["avviso"], v["vecchio"])
    g = [v[f"g{i}"] for i in range(PASSI)]
    ok("scendendo si torna agli ultimi", not g[-1]["staccata"] and g[-1]["ultimo"] == "Hai fissato un messaggio" and messaggi(f"d{PASSI - 1}") == messaggi("inizio"), g[-1])
    fermi = [messaggi(f"c{i}") == messaggi(f"d{i}") for i in range(PASSI)]
    ok("neanche scendendo si muove", all(fermi), [i for i, x in enumerate(fermi) if not x])

    # ---- un guasto a meta': si riprova da soli
    for i in range(60): comando("messaggi.invia", chat="Gruppo Prova", testo=f"Riga {i}")
    v = finestra("clic:150,254", 1200, foto("nasce"), "rotella:760,400,900", 200, foto("nasce"), "rotella:760,400,900", 200, foto("nasce"), "rotella:760,400,900", 3200, foto("nasce"), "rotella:760,400,2000", 300, foto("nasce"), "dove:guasto")
    ok("dopo un guasto la storia arriva lo stesso, senza avvisi", v["guasto"]["cima"] and not v["guasto"]["avviso"], v["guasto"])

    # ---- le reazioni
    u = aperta(P)["messaggi"][-2]["id"]
    v = finestra("clic:150,313", 1200, foto("nasce"), 300, foto("chat"), "destro:1130,612", 500, "dove:menu", foto("menu"), f"clic:{CUORE},{RIGA}", 700, foto("reagito"), "dove:dopo")
    ok("il menu mostra le reazioni permesse", v["menu"]["reazioni"][:6] == ["👍", "❤️", "😁", "😢", "🔥", "👏"], v["menu"])
    x = next(m for m in aperta(P)["messaggi"] if m["id"] == u)
    ok("un clic sulla faccina la mette", x["reazioni"] == ["❤ 1 (anche tu)"], x["reazioni"])
    r = prova("messaggi.reagisci", chat="Paolo Finto", messaggio=u, reazione="🦄"); ok("una non permessa si rifiuta, dicendo quali", not r["ok"] and "👍" in r["error"], r)
    v = finestra("clic:150,254", 1200, foto("nasce"), "destro:1130,637", 500, "dove:spente", foto("spente"))
    ok("dove non si puo', il menu dice perche'", v["spente"]["reazioni"] == [] and "permesso" in v["spente"]["perche"], v["spente"])

    # ---- si legge piu' su, e intanto ne arrivano: niente si muove e niente sparisce
    def arrivano():
        time.sleep(3.5)
        for i in range(12): comando("messaggi.invia", chat="Gruppo Prova", testo=f"Arrivata {i}")
    f = threading.Thread(target=arrivano); f.start()
    v = finestra("clic:150,254", 1000, foto("nasce"), "rotella:760,400,350", 400, foto("leggo"), "dove:leggo", 4200, foto("nasce"), 300, foto("arrivati"), "dove:arrivati"); f.join()
    ok("chi legge piu' su non perde i messaggi vecchi quando ne arrivano", v["arrivati"]["ultimo"] == "Arrivata 11" and v["arrivati"]["primo"] == v["leggo"]["primo"], (v["leggo"], v["arrivati"]))
    ok("e cio' che legge resta fermo", messaggi("leggo") == messaggi("arrivati"))

    # ---- una bozza si continua dalla fine
    comando("messaggi.bozza", chat="Marta Prova", testo="Ciao Mar"); finestra("clic:150,431", 1200, "tasti:ta", 500)
    ok("una bozza si continua dalla fine", chat("Marta Prova")["bozza"] == "Ciao Marta", chat("Marta Prova")["bozza"])

    # ---- WhatsApp: la stessa strada
    assert http_("/accesso", {"passo": "qr"})["ok"]
    fine = time.time() + 8
    while time.time() < fine and not any(c["nome"] == "Marta Esempio" for c in http_("/vista", {})["chat"]): time.sleep(0.1)
    M = chat("Marta Esempio")["chat"]
    for i in range(30): comando("messaggi.invia", chat="Marta Esempio", testo=f"Riga {i}")
    w = aperta(M, 100)["messaggi"]; b = aperta(M, 20, w[-15]["id"])
    ok("anche su WhatsApp si legge attorno a un messaggio", [x["id"] for x in b["messaggi"]] == [x["id"] for x in w[-24:-4]] and not b["fondo"], [x["testo"] for x in b["messaggi"]])
    r = comando("messaggi.reazioni", chat="Marta Esempio", messaggio=w[-1]["id"])["results"][0]["data"]; ok("e le reazioni ci sono", len(r["reazioni"]) == 6, r)

CUORE, RIGA = 1090, 505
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
