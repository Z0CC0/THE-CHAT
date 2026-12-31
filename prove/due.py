"""LA PROVA DEI DUE SERVIZI: motore e terminale veri, Telegram e WhatsApp finti insieme. Niente rete, niente account.
   python prove/due.py          serve `sh strumenti/costruisci.sh finta`, e il Telegram finto che costruisce prove/prova.py.
   Da sola: uccide il WhatsApp finto per nome, anche quello di prove/ponte.py."""
import http.client, json, os, pathlib, subprocess, sys, tempfile, time
from chiave import testata

R = pathlib.Path(__file__).resolve().parent.parent
T = pathlib.Path(tempfile.mkdtemp(prefix="the-chat-due-"))
PORTA, EXE = "8813", R / "target/release"
MAC = sys.platform == "darwin"
E = "" if MAC else ".exe"
AMB = {**os.environ, "THECHAT_PORT": PORTA, "THECHAT_DATA": str(T / "data"), "THECHAT_TDJSON": str(R / "target/finta/debug" / ("libtdjson.dylib" if MAC else "tdjson.dll")), "THECHAT_WHATSAPP": str(R / f"target/finta/wa-finta{E}"), "THECHAT_PORTACHIAVI": f"THE CHAT prova {os.getpid()}",
       "THECHAT_FINTA_LOG": str(T / "telegram.jsonl"), "THECHAT_WAFINTA_LOG": str(T / "whatsapp.jsonl"), "THECHAT_WAFINTA_QR": "1.5", "THECHAT_AVVISI": str(T / "avvisi.jsonl")}
(T / "data").mkdir(); (T / "data/settings.json").write_text('{"schema": 1}')   # impostazioni di prima delle due lingue: parla italiano
male = []

def ok(cosa, vero, visto=""):
    print("OK " if vero else "NO ", cosa, "" if vero else f"  <- {visto}")
    if not vero: male.append(cosa)
def tc(*a, codice=0):
    p = subprocess.run([str(EXE / f"thechat{E}"), *a], env=AMB, capture_output=True, text=True, encoding="utf-8", cwd=T)
    if p.returncode != codice: ok(f"{a}: codice {codice}", False, (p.returncode, p.stdout, p.stderr))
    return p.stdout.strip() if codice == 0 else p.stderr.strip()
def dati(*a): return json.loads(tc(*a, "--json"))["data"]
def http_(via, corpo):
    c = http.client.HTTPConnection("127.0.0.1", int(PORTA), timeout=30)
    c.request("POST", via, json.dumps(corpo), {"Content-Type": "application/json", **testata(T / "data")}); return json.loads(c.getresponse().read())
def finestra(id, **p): return http_("/commands", {"id": id, "params": p, "finestra": True})
def accesso(passo, **p): return http_("/accesso", {"passo": passo, **p})
def aspetta(cosa, f, secondi=8):
    fine = time.time() + secondi
    while time.time() < fine:
        if f(): return ok(cosa, True)
        time.sleep(0.05)
    ok(cosa, False, "tempo scaduto")
def stato(quale): return next(s["stato"] for s in dati("exec", "servizi.list") if s["nome"] == quale)
def mandato(): return [json.loads(x) for x in open(T / "whatsapp.jsonl", encoding="utf-8")] if (T / "whatsapp.jsonl").exists() else []
def ponti():
    if MAC: return len(subprocess.run(["pgrep", "-x", "wa-finta"], capture_output=True, text=True).stdout.split())
    return subprocess.run(["tasklist", "/FI", "IMAGENAME eq wa-finta.exe", "/NH"], capture_output=True, text=True, errors="replace").stdout.count("wa-finta.exe")
def accendi(**amb):
    m = subprocess.Popen([str(EXE / f"thechat-engine{E}")], env={**AMB, "THECHAT_FINESTRA": "1", **amb}, stdout=subprocess.PIPE, text=True); m.stdout.readline(); return m
def chat(nome): return next((c for c in dati("exec", "chat.list", "--limit", "0") + dati("exec", "chat.list", "archiviate=true", "--limit", "0") if c["nome"] == nome), {})
def testi(nome): return [m["testo"] for m in dati("exec", "messaggi.list", f"chat={nome}", "--limit", "0")]

m = accendi()
try:
    ok("senza collegamento il ponte non parte", ponti() == 0 and stato("whatsapp") == "spento", stato("whatsapp"))
    v = http_("/vista", {})["servizi"][0]
    ok("la finestra offre il codice", v["accesso"] == "serve il codice QR" and v["codice"] == "")
    ok("il codice si chiede", accesso("qr")["ok"])
    aspetta("e arriva solo alla finestra", lambda: http_("/vista", {})["servizi"][0]["codice"].startswith("https://wa.me/"))
    tutto = tc("status", "--json") + tc("exec", "servizi.list", "--json") + tc("inspect", "--json") + tc("events", "--json")
    ok("il terminale non lo vede", "2@PROVA" not in tutto)
    aspetta("inquadrato: collegato", lambda: stato("whatsapp") == "collegato")
    ok("Telegram intanto resta fuori", stato("telegram") != "collegato")
    aspetta("le chat di WhatsApp nei comandi", lambda: chat("Marta Esempio").get("servizio") == "whatsapp")
    accesso("api", api_id="2", api_hash="0a" * 16)
    for passo, valore, prima in [("telefono", "+39000", "serve il numero"), ("codice", "12345", "serve il codice"), ("password", "segreta", "serve la password")]:
        aspetta(prima, lambda: stato("telegram") == prima); accesso(passo, valore=valore)
    aspetta("entra anche Telegram", lambda: stato("telegram") == "collegato")
    time.sleep(0.5)
    tutte = dati("exec", "chat.list", "--limit", "0"); quali = {c["servizio"] for c in tutte}
    ok("un elenco con tutti e due", quali == {"whatsapp", "telegram"}, quali)
    ok("o uno solo", {c["servizio"] for c in dati("exec", "chat.list", "servizio=whatsapp", "--limit", "0")} == {"whatsapp"} and {c["servizio"] for c in dati("exec", "chat.list", "servizio=telegram", "--limit", "0")} == {"telegram"})
    ok("id diversi per tutte", len({c["id"] for c in tutte}) == len(tutte))
    ok("archiviata", chat("Nadia Prova").get("archiviata") is True)
    ok("i messaggi", testi("Marta Esempio")[-1].startswith("Ci vediamo"), testi("Marta Esempio"))
    s = {x["nome"]: x for x in dati("exec", "servizi.list")}
    ok("conti separati", s["whatsapp"]["chat"] == 4 and s["whatsapp"]["archiviate"] == 1 and s["telegram"]["chat"] == len([c for c in tutte if c["servizio"] == "telegram"]), s)
    ok("cerca", any(x["chat"] == "Marta Esempio" for x in dati("exec", "messaggi.cerca", "testo=stazione")))
    ok("sql", dati("exec", "archivio.sql", "query=select titolo from chat where gruppo=1") == [{"titolo": "Gita al lago"}])
    ok("sql: niente scritture", "solo domande" in tc("exec", "archivio.sql", "query=delete from chat", codice=1))
    ok("invio dal terminale: spento", "messaggi.bozza" in tc("exec", "messaggi.invia", "chat=Marta Esempio", "testo=no", codice=1) and not [x for x in mandato() if x[0] == "messaggio"])
    tc("exec", "messaggi.bozza", "chat=Marta Esempio", "testo=Arrivo alle 8")
    ok("bozza", chat("Marta Esempio")["bozza"] == "Arrivo alle 8")
    ok("leggere dal terminale non segna letto", not [x for x in mandato() if x[0] == "letto"])
    marta = next(c for c in http_("/vista", {})["chat"] if c["nome"] == "Marta Esempio")["chat"]
    http_("/revisione", {"chat": marta, "attiva": True}); time.sleep(0.3)
    ok("online guardando", ["presenza", "available"] in mandato())
    a = http_("/vista", {"chat": marta, "quanti": 50})["aperta"]
    http_("/letti", {"chat": marta, "messaggi": [x["id"] for x in a["messaggi"]]})
    aspetta("letti", lambda: chat("Marta Esempio")["non_letti"] == 0 and any(x[0] == "letto" for x in mandato()))
    aspetta("la foto si scarica per la finestra", lambda: any(x["tipo"] == "foto" and x["percorso"] for x in http_("/vista", {"chat": marta, "quanti": 50})["aperta"]["messaggi"]))
    http_("/revisione", {"chat": 0, "attiva": False}); time.sleep(0.3)
    ok("e poi non piu'", [x for x in mandato() if x[0] == "presenza"][-1][1] == "unavailable")
    ok("invia la persona", finestra("messaggi.invia", chat=marta_id if (marta_id := chat("Marta Esempio")["id"]) else "", testo="Eccomi")["ok"])
    aspetta("arriva la risposta", lambda: testi("Marta Esempio")[-1] == "eco: Eccomi")
    aspetta("con l'avviso", lambda: (T / "avvisi.jsonl").exists() and "eco: Eccomi" in open(T / "avvisi.jsonl", encoding="utf-8").read())
    ok("e la spunta", next(x for x in dati("exec", "messaggi.list", "chat=Marta Esempio", "--limit", "0") if x["testo"] == "Eccomi")["stato"] == "letto")
    ok("i messaggi di WhatsApp non vanno a Telegram", "Eccomi" not in open(T / "telegram.jsonl", encoding="utf-8").read())
    ok("una gif va come documento", finestra("messaggi.invia", chat=marta_id, file=(open(T / "x.gif", "wb").write(b"GIF89a" + b"\1\0\1\0" + b"\0" * 20), str(T / "x.gif"))[1])["ok"])
    aspetta("partita", lambda: "documentMessage" in json.dumps(mandato()))
    q = next(x["id"] for x in dati("exec", "messaggi.list", "chat=Marta Esempio", "--limit", "0") if "Ci vediamo" in x["testo"])
    ok("inoltrare, fissare, uscire dal terminale: spento", all("ai_invia" in tc("exec", *x, codice=1) or "spent" in tc("exec", *x, codice=1) for x in [("messaggi.inoltra", "chat=Marta Esempio", f"messaggio={q}", "a=Luca V."), ("messaggi.fissa", "chat=Marta Esempio", f"messaggio={q}", "fissato=true"), ("chat.esci", "chat=Gita al lago"), ("chat.elimina", "chat=Luca V.")]))
    ok("inoltro", finestra("messaggi.inoltra", chat="Marta Esempio", messaggio=q, a="Luca V.")["ok"])
    aspetta("arrivato", lambda: any("Ci vediamo" in x for x in testi("Luca V.")))
    ok("fra servizi diversi no", "WhatsApp" in finestra("messaggi.inoltra", chat="Marta Esempio", messaggio=q, a="Sara Esempio")["error"])
    ok("a chi non esiste no", finestra("messaggi.inoltra", chat="Marta Esempio", messaggio=q, a="Nessuno")["error"].startswith("messaggi.inoltra: a:"))
    ok("fisso", finestra("messaggi.fissa", chat="Marta Esempio", messaggio=q, fissato=True)["ok"] and next(x for x in dati("exec", "messaggi.list", "chat=Marta Esempio", "--limit", "0") if x["id"] == q)["fissato"])
    ok("un gruppo non si elimina senza uscirne", "chat.esci" in finestra("chat.elimina", chat="Gita al lago")["error"])
    ok("esco: la chat resta", finestra("chat.esci", chat="Gita al lago")["ok"] and chat("Gita al lago"))
    ok("poi si elimina", finestra("chat.elimina", chat="Gita al lago")["ok"] and not chat("Gita al lago"))
    q = dati("exec", "messaggi.list", "chat=Sara Esempio")[-1]["id"]
    ok("Telegram: inoltro e fisso", finestra("messaggi.inoltra", chat="Sara Esempio", messaggio=q, a="Paolo Finto")["ok"] and finestra("messaggi.fissa", chat="Sara Esempio", messaggio=q, fissato=True)["ok"] and [x["id"] for x in dati("exec", "messaggi.list", "chat=Sara Esempio") if x["fissato"]] == [q] and testi("Sara Esempio")[-1] == "Hai fissato un messaggio" and testi("Paolo Finto")[-1] == testi("Sara Esempio")[-2])
    ok("Telegram: esco da un gruppo, elimino una chat", finestra("chat.esci", chat="Gruppo Prova")["ok"] and finestra("chat.elimina", chat="Paolo Finto")["ok"] and not chat("Gruppo Prova") and not chat("Paolo Finto") and bool(chat("Sara Esempio")))
    ok("spazio dei due insieme", dati("exec", "file.spazio")["database"] > 0)
    finestra("settings.cambia", ai_whatsapp=False)
    ok("interruttore: il terminale vede solo Telegram", {c["servizio"] for c in dati("exec", "chat.list", "--limit", "0")} == {"telegram"} and "spenta" in tc("exec", "archivio.sql", "query=select 1", codice=1))
    ok("e non trova piu' la chat", "accepted: one of these" in (x := tc("exec", "messaggi.list", "chat=Marta Esempio", codice=1)) and x.count("Marta Esempio") == 1, x)
    finestra("settings.cambia", ai_whatsapp=True)
    # il ponte cade da solo
    subprocess.run(["pkill", "-9", "-x", "wa-finta"] if MAC else ["taskkill", "/F", "/IM", "wa-finta.exe"], capture_output=True)
    aspetta("caduto: si vede, e Telegram resta", lambda: "interrotto" in stato("whatsapp") and stato("telegram") == "collegato")
    aspetta("e si riaccende da solo", lambda: stato("whatsapp") == "collegato" and testi("Marta Esempio")[-2:] != [], 16)
    c = http.client.HTTPConnection("127.0.0.1", int(PORTA), timeout=20); c.request("POST", "/spegni", "{}", {"Content-Type": "application/json", **testata(T / "data")}); c.getresponse().read()
    ok("si spegne tutto", m.wait(10) == 0); time.sleep(0.3); ok("anche il ponte", ponti() == 0, ponti())
    m = accendi()
    aspetta("riacceso: ancora collegato, senza codice", lambda: stato("whatsapp") == "collegato")
    ok("coi messaggi di prima", "Eccomi" in testi("Marta Esempio"))
    ok("esci da WhatsApp", accesso("esci", servizio="whatsapp")["ok"])
    aspetta("fuori: niente chat, niente ponte, niente dati", lambda: not chat("Marta Esempio") and ponti() == 0 and not (T / "data/segreti-whatsapp.bin").exists() and not list((T / "data/whatsapp").glob("*.db*")))
    ok("Telegram non se n'e' accorto", stato("telegram") == "serve il numero", stato("telegram"))   # quello finto non ricorda l'accesso
    ok("e si puo' ricominciare", accesso("qr")["ok"]); aspetta("con un codice nuovo", lambda: stato("whatsapp") == "collegato")
    m.kill(); time.sleep(0.6); ok("motore ucciso: il ponte finisce da solo", ponti() == 0, ponti())
    m = accendi(THECHAT_ORFANO="2"); http_("/revisione", {"chat": 0, "attiva": True}); finestra("settings.cambia", resta_acceso=True); time.sleep(6.5)
    if not MAC:   # sul Mac «resta collegato» tiene viva la finestra: senza di lei il motore non serve
        ok("finestra sparita, «resta collegato» acceso: il motore resta", m.poll() is None)
        finestra("settings.cambia", resta_acceso=False)
    aspetta("spento: si spegne da solo", lambda: m.poll() == 0); time.sleep(0.3); ok("col suo ponte", ponti() == 0)
finally:
    m.kill()
    if MAC: subprocess.run(["security", "delete-generic-password", "-s", AMB["THECHAT_PORTACHIAVI"]], capture_output=True)   # la chiave di questa prova
print("tutto OK" if not male else f"{len(male)} NO"); sys.exit(bool(male))
