"""LA PROVA DI THE CHAT: motore e terminale veri, con un Telegram finto (prove/finta). Niente rete, niente account.
   python prove/prova.py          serve `cargo build --release`; costruisce da sola il Telegram finto."""
import threading
import http.client, json, os, pathlib, re, shutil, subprocess, sys, tempfile, time
from chiave import testata

R = pathlib.Path(__file__).resolve().parent.parent
T = pathlib.Path(tempfile.mkdtemp(prefix="the-chat-prova-"))
PORTA = "8812"
EXE = R / "target/release"
MAC = sys.platform == "darwin"
E = "" if MAC else ".exe"
AMB = {**os.environ, "THECHAT_PORT": PORTA, "THECHAT_DATA": str(T / "data"), "THECHAT_TDJSON": str(R / "target/finta/debug" / ("libtdjson.dylib" if MAC else "tdjson.dll")), "THECHAT_PORTACHIAVI": f"THE CHAT prova {os.getpid()}",
       "THECHAT_FINTA_LOG": str(T / "richieste.jsonl"), "THECHAT_AVVISI": str(T / "avvisi.jsonl"),
       "THECHAT_FINTA_DOC": str(T / "gita.pdf"), "THECHAT_FINTA_GIF": str(T / "gatto.mp4"), "THECHAT_FINTA_MARE": str(T / "mare.jpg")}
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

def http_(via, corpo, host=f"127.0.0.1:{PORTA}", tipo="application/json"):
    c = http.client.HTTPConnection("127.0.0.1", int(PORTA), timeout=20)
    c.request("POST", via, json.dumps(corpo), {"Content-Type": tipo, "Host": host, **testata(T / "data")})
    r = c.getresponse(); return r.status, json.loads(r.read())

def finestra(id, **p): return http_("/commands", {"id": id, "params": p, "finestra": True})[1]
def accesso(passo, **p): return http_("/accesso", {"passo": passo, **p})[1]
def aspetta(cosa, f, secondi=8):
    fine = time.time() + secondi
    while time.time() < fine:
        if f(): return ok(cosa, True)
        time.sleep(0.05)
    ok(cosa, False, "tempo scaduto")
def stato(): return dati("servizi.list")[0]["stato"]

def accendi(**amb):
    m = subprocess.Popen([str(EXE / f"thechat-engine{E}")], env={**AMB, **amb}, stdout=subprocess.PIPE, text=True)
    m.stdout.readline(); return m

def schema():
    """Ogni richiesta partita, confrontata con lo schema ufficiale: nomi di tipi e di campi."""
    tl = R / "tdlib/td_api.tl"
    if not tl.exists(): return print("--  schema: manca tdlib/td_api.tl")
    tipi = {}
    for r in tl.read_text(encoding="utf-8").splitlines():
        m = re.match(r"([a-z]\w*)((?: \w+:[\w<>]+)*) = \w+;", r)
        if m: tipi[m[1]] = {c.split(":")[0] for c in m[2].split()}
    sbagli, visti = set(), set()
    def guarda(x):
        if isinstance(x, list): return [guarda(y) for y in x]
        if not isinstance(x, dict): return
        t = x.get("@type")
        if t:
            visti.add(t)
            if t not in tipi: sbagli.add(t)
            else: sbagli.update(f"{t}.{k}" for k in x if not k.startswith("@") and k not in tipi[t])
        for v in x.values(): guarda(v)
    for r in (T / "richieste.jsonl").read_text(encoding="utf-8").splitlines(): guarda(json.loads(r))
    ok(f"schema: {len(visti)} tipi di richiesta, tutti nello schema di TDLib", not sbagli and len(visti) > 25, sorted(sbagli))

def giro():
    # l'accesso intero
    ok("all'inizio mancano le credenziali", http_("/vista", {})[1]["servizi"][1]["accesso"] == "mancano api_id e api_hash")
    ok("credenziali malscritte rifiutate senza ripeterle", "abc" not in json.dumps(accesso("api", api_id="2", api_hash="abc")))
    ok("credenziali", accesso("api", api_id="2", api_hash="0a" * 16)["ok"])
    aspetta("chiede il numero", lambda: stato() == "serve il numero")
    ok("numero senza prefisso", "prefisso" in accesso("telefono", valore="333")["error"])
    ok("numero", accesso("telefono", valore="+39000")["ok"])
    aspetta("chiede il codice", lambda: stato() == "serve il codice")
    ok("codice sbagliato", accesso("codice", valore="1")["error"] == "il codice non è giusto")
    ok("codice", accesso("codice", valore="12345")["ok"])
    aspetta("chiede la password", lambda: stato() == "serve la password")
    ok("password", accesso("password", valore="segreta")["ok"])
    aspetta("collegato", lambda: stato() == "collegato")
    aspetta("arrivano le chat", lambda: len(dati("chat.list")) == 5)
    # letture
    ok("ordine e ultimo messaggio", tc("chat.list", "--fields", "nome,ultimo").splitlines()[0].endswith("Gruppo Prova  Io porto la macchina"), tc("chat.list", "--fields", "nome,ultimo"))
    m = dati("messaggi.list", "chat=sara esempio")
    ok("messaggi dal piu' vecchio, con autore e stato", [(x["autore"], x["stato"]) for x in m] == [("io", "letto"), ("Sara Esempio", "ricevuto")], m)
    ok("la storia si chiede finche' ne arriva", len(dati("messaggi.list", "chat=Gruppo Prova", "quanti=3")) == 3)
    ok("quanti fuori misura", "da 1 a 100" in tc("messaggi.list", "chat=Sara Esempio", "quanti=0", codice=1))
    ok("ricerca", [x["chat"] for x in dati("messaggi.cerca", "testo=BICI")] == ["Paolo Finto"])
    i = dati("chat.read", "chat=Sara Esempio")["id"]
    ok("id corto", dati("chat.read", "chat=" + i[:8])["nome"] == "Sara Esempio")
    ok("chat che non c'e'", "accepted: one of these" in tc("chat.read", "chat=Nessuno", codice=1))
    ok("inspect", tc("inspect", "chat.Sara Esempio.nome") == '"Sara Esempio"', tc("inspect", "chat.Sara Esempio.nome"))
    # scritture permesse
    tc("messaggi.bozza", "chat=Sara Esempio", "testo=Via Prova 1")
    aspetta("bozza scritta", lambda: dati("chat.read", "chat=Sara Esempio")["bozza"] == "Via Prova 1")
    ok("bozza non inviata", len(dati("messaggi.list", "chat=Sara Esempio")) == 2)
    tc("chat.fissa", "chat=Marta Prova", "fissata=si")
    aspetta("fissata in cima", lambda: dati("chat.list")[0]["nome"] == "Marta Prova")
    tc("chat.silenzia", "chat=Paolo Finto", "silenziata=true")
    aspetta("silenziata", lambda: dati("chat.read", "chat=Paolo Finto")["silenziata"])
    ok("le altre scelte degli avvisi restano", '"sound_id":"77"' in [r for r in (T / "richieste.jsonl").read_text(encoding="utf-8").splitlines() if '"setChatNotificationSettings"' in r][-1])
    tc("chat.segna", "chat=Paolo Finto", "letta=true")
    aspetta("letta", lambda: dati("chat.read", "chat=Paolo Finto")["non_letti"] == 0)
    # il terminale non invia
    for a in (["messaggi.invia", "chat=Sara Esempio", "testo=no"], ["messaggi.elimina", "chat=Sara Esempio", "messaggio=1"], ["messaggi.modifica", "chat=Sara Esempio", "messaggio=1", "testo=x"], ["messaggi.reagisci", "chat=Sara Esempio", "messaggio=1", "reazione=👍"]):
        ok(f"{a[0]} rifiutato dal terminale", "non si invia" in tc(*a, codice=1))
    ok("nemmeno dentro uno script, e non parte niente", (T / "s.jsonl").write_text('{"id":"messaggi.bozza","params":{"chat":"Paolo Finto","testo":"mai"}}\n{"id":"messaggi.invia","params":{"chat":"$last","testo":"mai"}}\n', encoding="utf-8")
       and tc("run", "s.jsonl", codice=1).startswith("line 2:") and dati("chat.read", "chat=Paolo Finto")["bozza"] == "")
    ok("nessun invio e' arrivato a Telegram", '"sendMessage"' not in (T / "richieste.jsonl").read_text(encoding="utf-8"))
    ok("l'interruttore non si muove dal terminale", "solo la persona" in tc("settings.cambia", "ai_invia=true", codice=1))
    # la finestra invia
    ok("dalla finestra si invia", finestra("messaggi.invia", chat="Sara Esempio", testo="rispondimi")["ok"])
    aspetta("inviato, e arriva la risposta", lambda: [x["testo"] for x in dati("messaggi.list", "chat=Sara Esempio")][-2:] == ["rispondimi", "Eccomi"])
    aspetta("la bozza e' sparita", lambda: dati("chat.read", "chat=Sara Esempio")["bozza"] == "")
    avvisi = lambda: [json.loads(r) for r in (T / "avvisi.jsonl").read_text(encoding="utf-8").splitlines()] if (T / "avvisi.jsonl").exists() else []
    aspetta("un avviso", lambda: [(a["titolo"], a["testo"]) for a in avvisi()] == [("Sara Esempio", "Eccomi")])
    finestra("messaggi.invia", chat="Paolo Finto", testo="rispondimi")
    http_("/revisione", {"attiva": True, "chat": 5}); finestra("messaggi.invia", chat="Sara Esempio", testo="rispondimi"); time.sleep(0.6)
    ok("niente avviso per la chat silenziata o davanti agli occhi", len(avvisi()) == 1, avvisi())
    # ai_invia acceso dalla persona
    ok("la persona accende ai_invia", finestra("settings.cambia", ai_invia=True)["ok"])
    tc("messaggi.invia", "chat=Marta Prova", "testo=dal terminale")
    u = lambda: dati("messaggi.list", "chat=Marta Prova")
    aspetta("ora il terminale invia", lambda: u()[-1]["testo"] == "dal terminale")
    mid = f"messaggio={u()[-1]['id']}"
    tc("messaggi.modifica", "chat=Marta Prova", mid, "testo=cambiato"); aspetta("modificato", lambda: u()[-1]["testo"] == "cambiato")
    tc("messaggi.reagisci", "chat=Marta Prova", mid, "reazione=👍"); aspetta("reazione", lambda: u()[-1]["reazioni"] == ["👍 1 (anche tu)"])
    ok("modificare quello di un altro", "un tuo messaggio" in tc("messaggi.modifica", "chat=Marta Prova", f"messaggio={u()[0]['id']}", "testo=x", codice=1))
    ok("un messaggio che non c'e'", "un messaggio di questa chat" in tc("messaggi.elimina", "chat=Marta Prova", "messaggio=5", codice=1))
    (T / "nota.txt").write_text("ciao"); (T / "ciao.gif").write_bytes(b"GIF89a\x10\x00\x08\x00"); tc("messaggi.invia", "chat=Marta Prova", "file=ciao.gif")
    ok("una gif parte come gif, con le sue misure", '"width":16,"height":8' in [r for r in (T / "richieste.jsonl").read_text(encoding="utf-8").splitlines() if "inputMessageAnimation" in r][-1])
    (T / "foto.png").write_bytes(b"x")
    tc("messaggi.invia", "chat=Marta Prova", "file=nota.txt", "testo=un file", mid.replace("messaggio", "risponde_a")); tc("messaggi.invia", "chat=Marta Prova", "file=foto.png")
    ok("un file che non c'e'", "un file che esiste" in tc("messaggi.invia", "chat=Marta Prova", "file=manca.txt", codice=1))
    n = len(u()); tc("messaggi.elimina", "chat=Marta Prova", mid, "per_tutti=true", "--dry-run"); ok("--dry-run non elimina", len(u()) == n)
    tc("messaggi.elimina", "chat=Marta Prova", mid, "per_tutti=true"); aspetta("eliminato", lambda: len(u()) == n - 1)
    # le archiviate
    ok("le archiviate a parte", [x["nome"] for x in dati("chat.list", "archiviate=true")] == ["Luca Archiviato"] and "Luca Archiviato" not in tc("chat.list"))
    ok("un'archiviata si legge", dati("messaggi.list", "chat=Luca Archiviato")[0]["testo"] == "Ci sentiamo a gennaio")
    tc("chat.archivia", "chat=Marta Prova", "archiviata=true"); aspetta("archiviata", lambda: len(dati("chat.list", "archiviate=true")) == 2)
    tc("chat.fissa", "chat=Marta Prova", "fissata=true"); aspetta("fissata nell'archivio", lambda: dati("chat.list", "archiviate=true")[0]["fissata"])
    tc("chat.archivia", "chat=Marta Prova", "archiviata=false"); aspetta("tolta dalle archiviate", lambda: "Marta Prova" in [x["nome"] for x in dati("chat.list")])
    # gli argomenti
    G = "chat=Gruppo Argomenti"
    A = lambda: {x["nome"]: x for x in dati("argomenti.list", G)}
    ok("gli argomenti, anche oltre la prima pagina", list(A()) == ["Compiti", "Gite", "Generale"] and A()["Compiti"]["non_letti"] == 2, A())
    ok("i messaggi di un argomento", [x["testo"] for x in dati("messaggi.list", G, "argomento=2")] == ["Esercizi a pagina 40", "Li correggiamo domani"])
    ok("senza argomento, tutti", len(dati("messaggi.list", G)) == 7)
    ok("argomento che non c'e'", "argomenti.list" in tc("messaggi.list", G, "argomento=99", codice=1))
    ok("argomento in una chat che non ne ha", "non è divisa" in tc("messaggi.bozza", "chat=Sara Esempio", "testo=x", "argomento=2", codice=1))
    ok("argomenti di una chat che non ne ha", "diviso in argomenti" in tc("argomenti.list", "chat=Sara Esempio", codice=1))
    V = lambda **p: http_("/vista", {"gruppo": -1000000000043, "chat": -1000000000043, **p})[1]
    v = V(argomento=2)
    ok("la finestra ha elenco e argomento aperto", [x["nome"] for x in v["argomenti"]["lista"]] == ["Compiti", "Gite", "Generale"] and v["aperta"]["nome"] == "Compiti" and v["aperta"]["sotto"] == "in Gruppo Argomenti" and len(v["aperta"]["messaggi"]) == 2, v["argomenti"])
    tc("messaggi.bozza", G, "argomento=2", "testo=pagina 41"); aspetta("la bozza va nell'argomento", lambda: V(argomento=2)["aperta"]["bozza"] == "pagina 41" and V(argomento=3)["aperta"]["bozza"] == "")
    http_("/letti", {"chat": -1000000000043, "argomento": 2, "messaggi": [x["id"] for x in V(argomento=2)["aperta"]["messaggi"]]}); aspetta("letto nella finestra", lambda: V(argomento=2)["aperta"]["non_letti"] == 0)
    tc("messaggi.invia", G, "argomento=2", "testo=rispondimi"); aspetta("invio e risposta nell'argomento", lambda: [x["testo"] for x in dati("messaggi.list", G, "argomento=2")][-2:] == ["rispondimi", "Eccomi"])
    aspetta("l'avviso dice l'argomento", lambda: avvisi()[-1]["titolo"] == "Gruppo Argomenti · Compiti")
    ok("negli altri non arriva", len(dati("messaggi.list", G, "argomento=3")) == 4)
    tc("chat.segna", G, "letta=true"); aspetta("letti tutti gli argomenti", lambda: sum(x["non_letti"] for x in A().values()) == 0)
    tc("chat.apri", G, "argomento=3"); r = http_("/attendi", {"revisione": -1})[1]; ok("chat.apri porta all'argomento", (r["apri"], r["apri_argomento"]) == (-1000000000043, 3), r)
    # i file
    f = lambda nome: [x for x in V(argomento=3)["aperta"]["messaggi"] if x["file"] == nome][0]
    ok("un documento dice nome e peso", (f("programma gita.pdf")["byte"], f("programma gita.pdf")["percorso"]) == (245760, None))
    http_("/scarica", {"file_id": f("programma gita.pdf")["file_id"]}); aspetta("scaricato", lambda: (f("programma gita.pdf")["percorso"] or "").endswith("gita.pdf"))
    http_("/scarica", {"file_id": f("backup.zip")["file_id"]}); aspetta("a che punto e'", lambda: f("backup.zip")["percento"] == 40)
    http_("/scarica", {"file_id": f("backup.zip")["file_id"], "smetti": True}); aspetta("fermato", lambda: f("backup.zip")["percento"] is None)
    # quanto occupano, e toglierli
    ok("lo spazio occupato", dati("file.spazio")["file"] >= 1 and dati("file.spazio")["database"] == 2000000, dati("file.spazio"))
    tc("file.svuota"); ok("eliminati", dati("file.spazio")["file"] == 0); aspetta("la finestra sa che non ci sono piu'", lambda: f("programma gita.pdf")["percorso"] is None)
    M = lambda **p: [x for x in http_("/vista", {"chat": 7, "quanti": 30})[1]["aperta"]["messaggi"] if x["testo"] == "Il mare"][0]
    finestra("settings.cambia", scarica_foto=False); finestra("messaggi.invia", chat="Marta Prova", testo="Il mare"); time.sleep(0.6); M(); time.sleep(0.4)
    ok("la foto non si scarica da sola, ma l'anteprima c'e'", M()["percorso"] is None and len(M()["mini"]) > 100)
    http_("/scarica", {"file_id": M()["file_id"]}); aspetta("al clic arriva", lambda: M()["percorso"] is not None)
    http_("/scarica", {"file_id": f("programma gita.pdf")["file_id"]}); http_("/scarica", {"file_id": f("gatto.mp4")["file_id"]}); aspetta("tre file", lambda: dati("file.spazio")["file"] == 3)
    http_("/revisione", {"attiva": True, "chat": 7}); finestra("settings.cambia", tieni_file=False)
    aspetta("non tenerli: restano la foto della chat aperta e il documento", lambda: dati("file.spazio")["file"] == 2 and M()["percorso"] and f("programma gita.pdf")["percorso"])
    http_("/revisione", {"attiva": True, "chat": 5}); aspetta("lasciata la chat la foto si elimina", lambda: M()["percorso"] is None and dati("file.spazio")["file"] == 1)
    finestra("settings.cambia", scarica_foto=True); M(); aspetta("riaccesa, la foto si scarica da sola", lambda: M()["percorso"] is not None); finestra("settings.cambia", tieni_file=True)
    # la finestra aspetta, non chiede di continuo
    time.sleep(3.5); r = http_("/attendi", {"revisione": -1})[1]["revisione"]; esito = []
    t = threading.Thread(target=lambda: (esito.append(http_("/attendi", {"revisione": r})[1]["revisione"]), esito.append(time.time()))); t.start(); time.sleep(1.2)
    ok("senza novita' resta in attesa", not esito); da = time.time(); tc("messaggi.bozza", "chat=Sara Esempio", "testo=sveglia"); t.join(5)
    ok("e risponde appena qualcosa cambia", len(esito) == 2 and esito[0] != r and esito[1] - da < 1, esito)
    # lettura spenta
    finestra("settings.cambia", ai_telegram=False)
    ok("lettura spenta: nessun testo dal terminale", "spenta" in tc("chat.list", codice=1) and "spenta" in tc("messaggi.cerca", "testo=bici", codice=1) and tc("inspect", "chat") == "[]" and "chat: 0" in tc("status"))
    ok("la finestra continua a vedere", len(http_("/vista", {})[1]["chat"]) == 6)
    finestra("settings.cambia", ai_telegram=True, ai_invia=False)
    # la porta
    ok("una pagina web non comanda il motore", http_("/commands", {"id": "chat.list"}, host="cattivo.example")[0] == 403 and http_("/commands", {"id": "chat.list"}, tipo="text/plain")[0] == 415)
    # segreti ed eventi
    tutto = b"".join(p.read_bytes() for p in (T / "data").rglob("*") if p.is_file())
    ok("sul disco niente credenziali ne' testi in chiaro", b"0a0a0a0a" not in tutto and b"segreta" not in tutto and b"Via Prova" not in tutto and b"rispondimi" not in tutto)
    ok("gli eventi ci sono", "messaggi.bozza" in tc("events", "--limit", "0"))
    # uscita e rientro
    ok("uscita", accesso("esci")["ok"])
    aspetta("dopo l'uscita si riparte dal numero, senza chat", lambda: stato() == "serve il numero" and "chat: 0" in tc("status"))

subprocess.run(["cargo", "build", "-q", "--target-dir", str(R / "target/finta")], cwd=R / "prove/finta", check=True)
m = accendi()
try:
    giro(); schema()
finally:
    m.kill(); m.wait()
    if MAC: subprocess.run(["security", "delete-generic-password", "-s", AMB["THECHAT_PORTACHIAVI"]], capture_output=True)   # la chiave di questa prova
    if male: print("tracce in", T)
    else: shutil.rmtree(T, ignore_errors=True)
print(f"\n{len(male)} errori" if male else "\ntutto OK")
sys.exit(bool(male))
