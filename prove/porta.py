"""LA PROVA DELLA PORTA: chi bussa al motore senza una chiave non ha risposta, con quella del terminale ha i permessi degli
interruttori, e un finto motore che ha preso la porta non riceve niente. Motore, terminale e
finestra (nascosta) veri, Telegram finto. Niente rete, niente account.
   python prove/porta.py          serve `sh strumenti/costruisci.sh finta` (sul Mac `macos/costruisci.sh finta`) e il Telegram finto."""
import hashlib, hmac, http.client, http.server, json, os, pathlib, shutil, socket, stat, subprocess, sys, tempfile, threading, time
from chiave import TERMINALE, chiave, testata

R = pathlib.Path(__file__).resolve().parent.parent
T = pathlib.Path(tempfile.mkdtemp(prefix="the-chat-porta-"))
MAC = sys.platform == "darwin"; E = "" if MAC else ".exe"; VOCE = f"THE CHAT prova {os.getpid()}"
PORTA, EXE, D = "8833", R / "target/release", T / "data"
AMB = {**os.environ, "THECHAT_PORT": PORTA, "THECHAT_DATA": str(D), "THECHAT_TDJSON": str(R / "target/finta/debug" / ("libtdjson.dylib" if MAC else "tdjson.dll")), "THECHAT_WHATSAPP": str(R / f"target/finta/wa-finta{E}"), "THECHAT_PORTACHIAVI": VOCE,
       "THECHAT_FINTA_LOG": str(T / "richieste.jsonl"), "THECHAT_AVVISI": str(T / "avvisi.jsonl")}
D.mkdir(); (D / "settings.json").write_text('{"schema": 1}')   # impostazioni di prima delle due lingue: parla italiano
VIE = ("/accesso", "/vista", "/letti", "/ascoltato", "/emoji", "/scarica", "/file", "/revisione", "/attendi", "/spegni")
male, motori, finestre = [], [], []

def ok(cosa, vero, visto=""):
    print("OK " if vero else "NO ", cosa, "" if vero else f"  <- {visto}", flush=True)
    if not vero: male.append(cosa)
def aspetta(cosa, f, secondi=12):
    fine = time.time() + secondi
    while time.time() < fine:
        if f(): return ok(cosa, True)
        time.sleep(0.05)
    ok(cosa, False, "tempo scaduto")
def bussa(via, corpo, testate={}, metodo="POST"):
    c = http.client.HTTPConnection("127.0.0.1", int(PORTA), timeout=30)
    c.request(metodo, via, json.dumps(corpo), {"Content-Type": "application/json", **testate}); r = c.getresponse(); return r.status, r.read().decode()
def persona(via, corpo): return json.loads(bussa(via, corpo, testata(D))[1])
def finestra(id, **p): r = persona("/commands", {"id": id, "params": p, "finestra": True}); assert r["ok"], r; return r
def tc(*a, codice=0, dati_=D):
    p = subprocess.run([str(EXE / f"thechat{E}"), *a], env={k: v for k, v in {**AMB, "THECHAT_DATA": str(dati_)}.items() if dati_ or k != "THECHAT_DATA"}, capture_output=True, text=True, encoding="utf-8", cwd=T)
    if p.returncode != codice: ok(f"{a}: codice {codice}", False, (p.returncode, p.stdout, p.stderr))
    return p.stdout.strip() if codice == 0 else p.stderr.strip()
def dati(*a): return json.loads(tc(*a, "--json"))["data"]
def chiesto(cosa): return (T / "richieste.jsonl").read_text(encoding="utf-8").count(f'"{cosa}"')

def accendi(**amb):
    m = subprocess.Popen([str(EXE / f"thechat-engine{E}")], env={**AMB, **amb}, stdout=subprocess.PIPE, stderr=open(T / "errori.txt", "a"), text=True)
    motori.append(m); ok("il motore dice solo la porta", (r := m.stdout.readline().strip()) == f"thechat engine on 127.0.0.1:{PORTA}", r); return m
def entra():
    credenziali = [] if (D / "segreti.bin").exists() else [{"passo": "api", "api_id": "2", "api_hash": "0a" * 16}]
    for p in credenziali + [{"passo": "telefono", "valore": "+39000"}, {"passo": "codice", "valore": "12345"}, {"passo": "password", "valore": "segreta"}]:
        time.sleep(0.5); r = persona("/accesso", p); assert r["ok"], r
    aspetta("collegato", lambda: len(dati("chat.list")) == 5)

def senza_chiave(m):
    vera = chiave(D)
    # ne' senza, ne' con una inventata, ne' con pezzi di quella vera, ne' nel corpo
    chiavi = {"senza chiave": {}, "chiave vuota": {"X-Thechat-Finestra": ""}, "chiave sbagliata": {"X-Thechat-Finestra": "A" * len(vera)}, "chiave a meta'": {"X-Thechat-Finestra": vera[:-2]},
              "chiave del terminale": testata(D, TERMINALE), "chiave del terminale al posto di quella": {"X-Thechat-Finestra": chiave(D, TERMINALE)}}
    prima = (D / "settings.json").read_bytes(), chiesto("logOut"), chiesto("sendMessage"), chiesto("openChat")
    for nome, t in chiavi.items():
        visti = {v: bussa(v, {"passo": "esci", "chat": 5, "quanti": 50, "revisione": -1, "attiva": True, "file_id": 1, "finestra": True, "chiave": vera, "X-Thechat-Finestra": vera}, t) for v in VIE}
        ok(f"{nome}: le vie della finestra rifiutano", all(s == 403 for s, _ in visti.values()), visti)
        ok("e il rifiuto non dice niente", all(vera not in b and "Sara" not in b and set(json.loads(b)) == {"ok", "error", "line", "param"} for _, b in visti.values()), visti)
        corpi = [("/commands", {"id": "settings.cambia", "params": {"ai_invia": True}}), ("/commands", {"id": "messaggi.invia", "params": {"chat": "Sara Esempio", "testo": "mai"}}),
                 ("/commands", {"script": '{"id":"messaggi.invia","params":{"chat":"Sara Esempio","testo":"mai"}}'}), ("/commands", {"id": "chat.list"}), ("/inspect", {"path": "chat"})]
        visti = [bussa(v, {**c, "finestra": True}, t) for v, c in corpi]
        ok(f"{nome}: «finestra» non basta dirlo", all(s == 403 and "Sara" not in b for s, b in visti), visti)
        if TERMINALE[1] in t: continue
        visti = [bussa(v, c, t) for v, c in corpi] + [bussa("/status", {}, t, "GET")]
        ok(f"{nome}: nemmeno cio' che puo' il terminale", all(s == 403 and "Sara" not in b and "chat" not in json.loads(b) for s, b in visti), visti)
    time.sleep(0.5)
    ok("e non e' successo niente", prima == ((D / "settings.json").read_bytes(), chiesto("logOut"), chiesto("sendMessage"), chiesto("openChat")) and m.poll() is None)

def interruttori():
    # con la sua chiave il terminale ha i permessi degli interruttori: quelli, ne' piu' ne' meno
    TERM = testata(D, TERMINALE)
    ok("il terminale legge", len(dati("chat.list")) == 5 and dati("messaggi.list", "chat=Sara Esempio") and "chat: 6" in tc("status"))
    ok("bastano la porta, o i dati", len(json.loads(tc("chat.list", "--json", dati_=None))["data"]) == 5 and bussa("/status", {}, TERM, "GET")[0] == 200)
    ok("con altri dati dice quali, e non legge", "the engine works on" in (x := tc("chat.list", codice=1, dati_=T / "altri")) and str(T / "altri") in x, x)
    ok("ma non invia", "non si invia" in tc("messaggi.invia", "chat=Sara Esempio", "testo=no", codice=1) and "solo la persona" in tc("settings.cambia", "ai_invia=true", codice=1))
    ok("quella della finestra da sola non da' permessi: va anche detto", "non si invia" in bussa("/commands", {"id": "messaggi.invia", "params": {"chat": "Sara Esempio", "testo": "no"}}, testata(D))[1])
    finestra("settings.cambia", ai_telegram=False)
    x = bussa("/commands", {"id": "chat.list"}, TERM)[1] + bussa("/commands", {"id": "messaggi.list", "params": {"chat": "Sara Esempio"}}, TERM)[1] + bussa("/inspect", {"path": "chat"}, TERM)[1] + bussa("/status", {}, TERM, "GET")[1]
    ok("lettura spenta: con quella del terminale non esce niente", "Eccomi" not in x and "bici" not in x and "spenta" in x and "spenta" in tc("chat.list", codice=1), x)
    ok("la finestra vede lo stesso", len(persona("/vista", {})["chat"]) == 6)
    finestra("settings.cambia", ai_telegram=True)

def dove_sta(m):
    k, k2, ff = chiave(D), chiave(D, TERMINALE), [D / "finestra.key", D / ".engine.key"]
    if MAC: ok("i file delle chiavi li legge solo l'utente", all(stat.S_IMODE(f.stat().st_mode) == 0o600 for f in ff) and stat.S_IMODE(D.stat().st_mode) == 0o700)
    else: ok("i file delle chiavi sono cifrati con l'account", all(k.encode() not in f.read_bytes() and k2.encode() not in f.read_bytes() for f in ff))
    ok("nessun avanzo", not list(D.glob("*.key*.tmp")))
    tutto = b"".join(p.read_bytes() for p in T.rglob("*") if p.is_file() and p not in ff).decode("utf-8", "replace") + tc("status", "--json") + tc("inspect", "--json", "--full") + tc("events", "--json")
    if MAC: tutto += subprocess.run(["ps", "-A", "-E", "-ww", "-o", "command="], capture_output=True, text=True, errors="replace").stdout
    ok("le chiavi non sono in altri file, registri, errori, righe di comando o ambienti", k not in tutto and k2 not in tutto and k != k2 and len(k) == len(k2) == 32)
    chi = lambda ciao: json.loads(bussa(f"/who?hello={ciao}", {}, metodo="GET")[1])
    ok("il motore dice chi e' a tutti, e lo prova", (r := chi("a1"))["program"] == "thechat" and [r["proof"], r["window_proof"]] == [hmac.new(x.encode(), b"a1", hashlib.sha256).hexdigest() for x in (k2, k)] and chi("a2")["proof"] != r["proof"] and k not in str(r) and k2 not in str(r), r)
    altro = subprocess.run([str(EXE / f"thechat-engine{E}")], env=AMB, capture_output=True, text=True, timeout=20)
    ok("un secondo motore sulla stessa porta non parte e non cambia la chiave", altro.returncode == 1 and k not in altro.stderr and (chiave(D), chiave(D, TERMINALE)) == (k, k2), altro)

def impostore():
    """Un programma che ha preso la porta prima del motore, e prova a farsi passare per lui in tutti i modi. Le chiavi dell'ultima
    accensione sono ancora nella cartella: nessuno gliele deve mandare, ne' deve mandargli una domanda."""
    sentito, come = [], [None]
    class Finto(http.server.BaseHTTPRequestHandler):
        def rispondi(self):
            sentito.append((self.command, self.path, dict(self.headers), self.rfile.read(int(self.headers.get("Content-Length") or 0)).decode()))
            b = json.dumps(come[0](self.path)).encode(); self.send_response(200); self.send_header("Content-Length", str(len(b))); self.end_headers(); self.wfile.write(b)
        do_GET = do_POST = rispondi
        def log_message(self, *a): pass
    s = http.server.ThreadingHTTPServer(("127.0.0.1", int(PORTA)), Finto); threading.Thread(target=s.serve_forever, daemon=True).start()
    sua = T / "sua"; sua.mkdir(); (sua / ".engine.key").write_text("ab" * 16); os.chmod(sua / ".engine.key", 0o644)   # la cartella di un altro utente, che lui puo' leggere
    fa = lambda ciao: hmac.new(b"ab" * 16, ciao.encode(), hashlib.sha256).hexdigest()
    buono = {"ok": True, "results": [], "chat": [], "revisione": 1, "program": "thechat", "version": "0.1.4"}
    MODI = {"dice di si' a tutto": lambda via: buono, "si presenta senza prova": lambda via: {**buono, "data": str(D)}, "prova a caso": lambda via: {**buono, "data": str(D), "proof": "0" * 64, "window_proof": "0" * 64},
            "ripete la domanda": lambda via: {**buono, "data": str(D), "proof": via.split("=")[-1], "window_proof": via.split("=")[-1]}, "prova vuota": lambda via: {**buono, "data": str(D), "proof": "", "window_proof": ""},
            "chiavi sue, in una cartella sua": lambda via: {**buono, "data": str(sua), "proof": fa(via.split("=")[-1]), "window_proof": fa(via.split("=")[-1])},
            "un motore di prima": lambda via: {"ok": False, "error": "thechat engine: no GET /who here"}, "un altro programma": lambda via: {"ciao": 1}}
    try:
        for nome, m in MODI.items():
            come[0] = m; sentito.clear()
            detto = [tc("messaggi.bozza", "chat=Sara Esempio", "testo=segretissimo", codice=1, dati_=d) for d in (D, None)] + [tc("status", codice=1)]
            ok(f"finto motore, {nome}: il terminale si ferma al saluto", sentito and all(x[0] == "GET" and x[1].startswith("/who?hello=") and not x[3] for x in sentito) and all("engine" in x for x in detto), (sentito, detto))
            male_ = [x for x in sentito if any(k.lower() in ("x-engine-key", "x-thechat-finestra") for k in x[2]) or "segretissimo" in str(x)]; ok("e non gli dice niente", not male_, male_)
        come[0] = MODI["prova a caso"]; sentito.clear(); f = apri_finestra(4); f.wait(20)
        ok("nemmeno la finestra", sentito and all(x[0] == "GET" and x[1].startswith("/who?hello=") and "X-Thechat-Finestra" not in x[2] for x in sentito), sentito)
    finally: s.shutdown(); s.server_close()

def apri_finestra(secondi, dati_=D):
    f = subprocess.Popen([str(EXE / f"the-chat{E}"), "--gesti", f"100:guarda:;{secondi * 1000}:esci:"], env={**AMB, "THECHAT_DATA": str(dati_)}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL); finestre.append(f); return f
def acceso():
    try: return "servizi" in persona("/vista", {})
    except OSError: return False
def libera():
    """Se la porta non e' piu' di nessuno. Su Windows la finestra si chiude senza aspettare il motore, che prima salva i suoi archivi."""
    try: socket.create_connection(("127.0.0.1", int(PORTA)), 5).close(); return False
    except OSError: return True
def mostra(cosa, chat):
    """La finestra vera e' riconosciuta: una chat aperta dal terminale le arriva, e lei dice al motore che la sta guardando."""
    n = chiesto("openChat"); tc("chat.apri", f"chat={chat}"); aspetta(cosa, lambda: chiesto("openChat") > n)

try:
    subprocess.run(["cargo", "build", "-q", "--target-dir", str(R / "target/finta")], cwd=R / "prove/finta", check=True)
    m = accendi(THECHAT_FINESTRA="1"); vecchia = testata(D); entra()   # come lo accende la finestra: cosi' /spegni spegnerebbe davvero
    senza_chiave(m); interruttori(); dove_sta(m)
    m.kill(); m.wait(); m = accendi(); entra()
    ok("a ogni accensione una chiave nuova", testata(D) != vecchia); ok("quella di prima non vale piu'", bussa("/vista", {}, vecchia)[0] == 403)
    # la finestra che si riattacca a un motore acceso a mano, e a quello che lo sostituisce mentre lei e' aperta
    f = apri_finestra(25); mostra("la finestra si attacca a un motore gia' acceso", "Sara Esempio")
    m.kill(); m.wait(); aspetta("ne riaccende uno, e ha la sua chiave", acceso); entra(); mostra("la finestra lo segue", "Paolo Finto")
    f.wait(40)
    if acceso(): persona("/spegni", {})
    da = time.time(); aspetta("chiusa la finestra, il motore si spegne e lascia la porta", libera, 20)
    ok("e non aspetta piu' del necessario", time.time() - da < 3, f"{time.time() - da:.1f} s")
    # una finestra con altri dati, come quella di un altro utente che trova la porta occupata da noi
    m = accendi(); entra(); (T / "altra").mkdir(); n = chiesto("openChat"); f = apri_finestra(6, T / "altra"); time.sleep(3); tc("chat.apri", "chat=Sara Esempio"); f.wait(20)
    ok("la finestra di un altro non vede niente e non spegne", chiesto("openChat") == n and m.poll() is None and persona("/attendi", {"revisione": -1})["apri"] == 5)
    m.kill(); m.wait(); time.sleep(0.5); impostore()
finally:
    for p in finestre + motori:
        if p.poll() is None: p.kill(); p.wait()
    if MAC: subprocess.run(["security", "delete-generic-password", "-s", VOCE], capture_output=True)   # la chiave dei segreti di questa prova
    if male: print("tracce in", T)
    else: shutil.rmtree(T, ignore_errors=True)
print(f"\n{len(male)} errori" if male else "\ntutto OK"); sys.exit(bool(male))
