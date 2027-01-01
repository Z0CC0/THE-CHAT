"""LA PROVA DELLA FINESTRA DEL MAC: quella vera, col motore vero e i due servizi finti. Sta fuori dallo schermo, non fa rumore,
non tocca niente fuori dalla sua cartella provvisoria.
   python3 prove/finestra.py ["target/mac/THE CHAT.app"] [--foto <cartella>]      serve `macos/costruisci.sh finta`"""
import http.client, json, os, pathlib, queue, shutil, subprocess, sys, tempfile, threading, time
from chiave import testata

R = pathlib.Path(__file__).resolve().parent.parent
T = pathlib.Path(tempfile.mkdtemp(prefix="the-chat-finestra-"))
arg = sys.argv[1:]
FOTO = pathlib.Path(arg[(i := arg.index("--foto")) + 1]).resolve() if "--foto" in arg else None
if FOTO: del arg[i:i + 2]; FOTO.mkdir(parents=True, exist_ok=True)
APP = pathlib.Path(arg[0] if arg else R / "target/mac/THE CHAT.app").resolve()
ESE = APP / "Contents/MacOS/THE CHAT"
SLINT = b"skia" in ESE.read_bytes()   # quella nativa (SwiftUI) non ha i gesti `menu:`
POSTO = "posto" if SLINT else "dove"   # dove sta un messaggio: nella finestra in SwiftUI il gesto si chiama cosi'
VOCE = f"THE CHAT prova {os.getpid()}"
MEDIA = R / "target/finta/media"
if not (MEDIA / "gatto.mp4").exists():
    MEDIA.mkdir(parents=True, exist_ok=True); X = {"DEVELOPER_DIR": "/Applications/Xcode.app/Contents/Developer", **os.environ}
    subprocess.run(["xcrun", "swiftc", str(R / "prove/finta/media.swift"), "-o", str(MEDIA / "fai")], check=True, env=X, capture_output=True); subprocess.run([str(MEDIA / "fai"), str(MEDIA)], check=True, capture_output=True)
for f in ("mare.jpg", "gatto.mp4"): shutil.copy(MEDIA / f, T / f)
(T / "gita.pdf").write_bytes(b"%PDF-1.4 finto")
AMB = {**os.environ, "THECHAT_PORT": "8814", "THECHAT_DATA": str(T / "data"), "THECHAT_TDJSON": str(R / "target/finta/debug/libtdjson.dylib"), "THECHAT_WHATSAPP": str(R / "target/finta/wa-finta"),
       "THECHAT_FINTA_LOG": str(T / "telegram.jsonl"), "THECHAT_WAFINTA_LOG": str(T / "whatsapp.jsonl"), "THECHAT_WAFINTA_QR": "1.5", "THECHAT_PORTACHIAVI": VOCE,
       "THECHAT_FINTA_DOC": str(T / "gita.pdf"), "THECHAT_FINTA_GIF": str(T / "gatto.mp4"), "THECHAT_FINTA_MARE": str(T / "mare.jpg"), "THECHAT_FINTA_FOTO": str(T / "mare.jpg")}
AMB.pop("THECHAT_AVVISI", None)
(T / "data").mkdir(); (T / "data/settings.json").write_text('{"schema": 1}')   # impostazioni di prima delle due lingue: parla italiano
male, avvisi, fuori = [], [], []

def ok(cosa, vero, visto=""):
    print("OK " if vero else "NO ", cosa, "" if vero else f"  <- {visto}", flush=True)
    if not vero:
        male.append(cosa)
        if len(male) > 5: raise SystemExit("troppi errori: mi fermo")

class Finestra:
    def __init__(self):
        self.p = subprocess.Popen([str(ESE), "--gesti", "-"], env=AMB, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        self.righe = queue.Queue(); threading.Thread(target=self.leggi, daemon=True).start()
    def leggi(self):
        for r in self.p.stdout:
            tipo, _, v = r.rstrip("\n").partition(": ")
            avvisi.append(v) if tipo == "avviso" else self.righe.put(v) if tipo in ("stato", "dove", "posto", "dice", "video", "voci") else fuori.append((tipo, v))
    def fai(self, *g, poi=0.25):
        for x in g: self.p.stdin.write(x + "\n"); self.p.stdin.flush(); time.sleep(0.06)
        time.sleep(poi)
    def chiedi(self, g): self.p.stdin.write(g + "\n"); self.p.stdin.flush(); return self.righe.get(timeout=10)
    def stato(self): return json.loads(self.chiedi("stato:"))
    def scorre(self):
        for _ in range(40):   # la chat si costruisce al primo disegno
            d = dict(x.split("=") for x in self.chiedi("dice:dice").split() if "=" in x)
            if "attaccata" in d: return d
            time.sleep(0.05)
        raise SystemExit(f"la chat non si disegna: {d}")
    def aspetta(self, cosa, f, secondi=8):
        fine = time.time() + secondi
        while time.time() < fine:
            s = self.stato()
            if f(s): ok(cosa, True); return s
            time.sleep(0.1)
        ok(cosa, False, {k: v for k, v in s.items() if k not in ("messaggi", "leve")} | {"messaggi": s["messaggi"][-3:]}); return s
    def foto(self, nome):
        if FOTO: self.fai("sopra:640,15", f"foto:{FOTO / nome}.png")
    # ---- dove sta cio' che si clicca, a 1280x760
    def chat(self, nome, gesto="clic"):
        s = self.stato(); i = next(i for i, c in enumerate(s["chat"]) if c["nome"] == nome)
        self.fai(f"{gesto}:150,{(251 if s['luogo'] else 254 if s['archiviate'] else 211) + 59 * i}")
    def messaggio(self, m, gesto="clic", giu=None):
        y, h = map(int, self.chiedi(f"{POSTO}:{m['id']}").split()); giu = h - 12 if giu is None else giu
        self.fai(f"{gesto}:{1200 if m['mio'] else 345},{y + giu}"); return 1200 if m["mio"] else 345, y + giu
    def voce(self, m, *passi):
        """Il menu di un messaggio. Ogni passo: quanto e' alta la carta, e quanto dista la voce dalla sua cima."""
        x, y = self.messaggio(m, "destro")
        for alto, q in passi: self.fai(f"clic:{min(x, 1280 - 236 - 8) + 60},{min(y, 760 - alto - 8) + q}")
    def esci(self): self.p.stdin.write("esci:\n"); self.p.stdin.flush(); return self.p.wait(30)

def tutti(): return subprocess.run(["pgrep", "-f", f"{APP.name}/Contents/MacOS/.*|target/finta/wa-finta"], capture_output=True, text=True).stdout.split()
PRIMA = set(tutti())   # l'app vera puo' essere aperta: non si conta e soprattutto non si chiude
def processi(): return [p for p in tutti() if p not in PRIMA]
def mandato(quale, cosa): return [x for x in map(json.loads, open(T / quale, encoding="utf-8")) if (x.get("@type") if isinstance(x, dict) else x[0]) == cosa] if (T / quale).exists() else []
def trova(s, testo): return next((m for m in reversed(s["messaggi"]) if m["testo"] == testo or m["file"] == testo), None)

def finestra(id, **p):
    c = http.client.HTTPConnection("127.0.0.1", 8814, timeout=20); c.request("POST", "/commands", json.dumps({"id": id, "params": p, "finestra": True}), {"Content-Type": "application/json", **testata(T / "data")}); return json.loads(c.getresponse().read())

# ---- il menu di un messaggio di testo: 5 di margine, 38 le reazioni, 9 i fili, 32 ogni voce; nei miei c'e' anche «Modifica»
SUO, MIO, ELIMINA = 226, 258, 115
REAZIONE, RISPONDI, INOLTRA, TERZA, QUARTA, SOLO_PER_ME = 24, 68, 100, 132, 164, 62

def giro():
    f = Finestra(); f.fai(poi=1)
    # l'accesso, dalla finestra
    f.aspetta("la finestra avvia il motore e chiede le credenziali", lambda s: s["passo"] == "api" and s["cursore"], 15); f.foto("1-accesso")
    f.fai("tasti:2", "invio:", "tasti:" + "0a" * 16, "invio:"); f.aspetta("chiede il numero", lambda s: s["passo"] == "telefono" and s["cursore"])
    f.fai("tasti:+39000", "invio:"); f.aspetta("chiede il codice", lambda s: s["passo"] == "codice")
    f.fai("tasti:1", "invio:"); f.aspetta("codice sbagliato: lo dice", lambda s: "non è giusto" in s["errore"])
    f.fai(*["cancella:"] * 2, "tasti:12345", "invio:"); f.aspetta("chiede la password", lambda s: s["passo"] == "password" and s["cursore"])
    f.fai("tasti:segreta", "invio:"); s = f.aspetta("Telegram e' collegato", lambda s: s["passo"] == "" and len(s["chat"]) == 5)
    f.fai("clic:87,109"); f.aspetta("WhatsApp chiede il codice QR", lambda s: s["servizio"] == 0 and s["passo"] == "qr" and not s["qr"])
    f.fai("clic:780,440"); f.aspetta("il codice si vede", lambda s: s["qr"]); f.foto("2-qr")
    s = f.aspetta("inquadrato: le chat di WhatsApp", lambda s: s["passo"] == "" and len(s["chat"]) == 4)
    # leggere: «letto» solo con la finestra davanti
    f.chat("Marta Esempio"); s = f.aspetta("la chat si apre in fondo", lambda s: s["nome"] == "Marta Esempio" and s["messaggi"]); ok("in fondo", f.scorre()["attaccata"] == "true")
    time.sleep(1); ok("finestra dietro: niente letto, niente online", not mandato("whatsapp.jsonl", "letto") and ["presenza", "available"] not in mandato("whatsapp.jsonl", "presenza"))
    f.fai("davanti:si"); f.aspetta("davanti: letto", lambda s: next(c for c in s["chat"] if c["nome"] == "Marta Esempio")["non_letti"] == 0 and mandato("whatsapp.jsonl", "letto"))
    ok("e online", ["presenza", "available"] in mandato("whatsapp.jsonl", "presenza")); f.foto("3-whatsapp")
    # scrivere, rispondere, reagire, fissare, modificare, eliminare
    f.fai("tasti:Eccomi", "a-capo:", "tasti:qui"); ok("Maiusc+Invio va a capo", f.stato()["scrive"] == "Eccomi\nqui")
    f.fai("invio:"); s = f.aspetta("Invio manda, e arriva la risposta", lambda s: s["messaggi"][-1]["testo"] == "eco: Eccomi\nqui" and s["scrive"] == ""); ok("e si resta in fondo", f.scorre()["attaccata"] == "true")
    ok("davanti agli occhi: nessun avviso", not [a for a in avvisi if "eco:" in a], avvisi); avvisi.clear()
    f.aspetta("la spunta di letto", lambda s: trova(s, "Eccomi\nqui")["stato"] == 3)
    m = f.stato()["messaggi"][-1]; f.voce(m, (SUO, RISPONDI)); f.aspetta("«Rispondi a» sopra la casella", lambda s: s["sopra"].startswith("Rispondi a"))
    f.fai("tasti:certo", "invio:"); f.aspetta("la risposta cita il messaggio", lambda s: (x := trova(s, "certo")) and "eco:" in x["risposta"])
    f.aspetta("arrivata anche l'altra", lambda s: s["messaggi"][-1]["testo"] == "eco: certo"); m = f.stato()["messaggi"][-1]
    # scegliere un pezzo di messaggio, copiarlo, e tornare a scrivere senza ricliccare la casella
    y, h = map(int, f.chiedi(f"{POSTO}:{m['id']}").split()); pezzo = f"trascina:332,{y + h - 18},362,{y + h - 18}"
    f.fai(pezzo); s = f.aspetta("trascinando si sceglie un pezzo del messaggio", lambda s: s["scelto"]); parte = s["scelto"]; ok("solo quel pezzo", "eco: certo".startswith(parte) and parte != "eco: certo", parte)
    fuori.clear(); f.voce(m, (SUO, QUARTA)); time.sleep(.3); ok("«Copia» sul pezzo scelto prende quello", ("copia", parte) in fuori, fuori)
    f.fai("clic:900,60"); f.aspetta("un clic altrove lo lascia", lambda s: not s["scelto"] and s["cursore"])
    fuori.clear(); f.voce(m, (SUO, QUARTA)); time.sleep(.3); ok("«Copia» senza scelta prende tutto", ("copia", "eco: certo") in fuori, fuori)
    f.messaggio(m); f.aspetta("un clic su un messaggio non toglie il cursore alla casella", lambda s: s["cursore"])
    f.fai(pezzo); f.aspetta("scelto di nuovo", lambda s: s["scelto"]); f.fai("tasti:x"); f.aspetta("scrivendo si torna nella casella", lambda s: s["scrive"] == "x" and not s["scelto"]); f.fai("cancella:")
    # i menu di macOS: Cmd e la lettera
    if SLINT:
        f.fai("tasti:uno due", "menu:a"); fuori.clear(); f.fai("menu:c", poi=.4); ok("Cmd+C nella casella", ("copia", "uno due") in fuori, fuori)
        f.fai("menu:x", poi=.4); f.aspetta("Cmd+X", lambda s: s["scrive"] == ""); f.fai("menu:v"); f.aspetta("Cmd+V", lambda s: s["scrive"] == "uno due")
        f.fai("tasti:!", "menu:z"); f.aspetta("Cmd+Z", lambda s: s["scrive"] == ""); f.fai("menu:Z"); f.aspetta("Cmd+Maiusc+Z", lambda s: s["scrive"] == "uno due!"); f.fai("menu:a", "cancella:"); f.aspetta("Cmd+A, e via tutto", lambda s: s["scrive"] == "")
        f.fai(pezzo); f.aspetta("scelto ancora", lambda s: s["scelto"]); fuori.clear(); f.fai("menu:c", poi=.4); ok("Cmd+C sul pezzo scelto di un messaggio", ("copia", parte) in fuori, fuori); f.fai("clic:900,60")
    f.voce(m, (SUO, REAZIONE)); f.aspetta("la reazione", lambda s: trova(s, "eco: certo")["reazioni"])
    m = f.stato()["messaggi"][-1]; f.voce(m, (SUO + 32, QUARTA)); f.aspetta("fissato", lambda s: trova(s, "eco: certo")["fissato"] and "fissato" in trova(s, "eco: certo")["ora"])
    m = trova(f.stato(), "certo"); f.voce(m, (MIO, TERZA)); f.aspetta("«Modifica»", lambda s: s["sopra"].startswith("Modifica") and s["scrive"] == "certo")
    f.fai("tasti: sì", "invio:"); f.aspetta("modificato", lambda s: (x := trova(s, "certo sì")) and "modificato" in x["ora"])
    m = trova(f.stato(), "certo sì"); f.voce(m, (MIO, MIO - 21), (ELIMINA, SOLO_PER_ME))
    f.aspetta("eliminato", lambda s: not trova(s, "certo sì"))
    # inoltrare
    m = trova(f.stato(), "Eccomi\nqui"); f.voce(m, (MIO, INOLTRA)); f.aspetta("«Inoltra a»", lambda s: "Luca V." in s["inoltra"])
    f.fai("tasti:luca"); f.aspetta("cerca a chi", lambda s: s["inoltra"] == ["Luca V."]); f.foto("4-inoltra"); f.fai("clic:640,250")
    f.aspetta("inoltrato, e si va li'", lambda s: s["nome"] == "Luca V." and trova(s, "Eccomi\nqui"))
    # la bozza resta alla sua chat
    f.fai("tasti:a dopo"); f.chat("Marta Esempio"); s = f.aspetta("la bozza si vede nell'elenco", lambda s: next(c for c in s["chat"] if c["nome"] == "Luca V.")["bozza"] and s["scrive"] == "")
    f.chat("Luca V."); f.aspetta("e tornando c'e' ancora", lambda s: s["nome"] == "Luca V." and s["scrive"] == "a dopo")
    # Telegram: ricerca, archiviate, avvisi
    f.fai("clic:211,109"); f.aspetta("l'altro servizio", lambda s: s["servizio"] == 1 and len(s["chat"]) == 5)
    f.fai("clic:150,158", "tasti:sara"); f.aspetta("la ricerca", lambda s: [c["nome"] for c in s["chat"]][:1] == ["Sara Esempio"] and len(s["chat"]) < 5)
    f.fai("esc:"); f.aspetta("Esc la svuota", lambda s: len(s["chat"]) == 5)
    f.fai("clic:150,203"); f.aspetta("le archiviate", lambda s: s["luogo"] == "Archiviate" and [c["nome"] for c in s["chat"]] == ["Luca Archiviato"]); f.fai("clic:150,203")
    f.aspetta("e ritorno", lambda s: s["luogo"] == ""); f.chat("Paolo Finto"); f.aspetta("aperta", lambda s: s["nome"] == "Paolo Finto")
    f.fai("tasti:rispondimi", "invio:"); f.aspetta("la chat davanti non avvisa", lambda s: s["messaggi"][-1]["testo"] == "Eccomi"); ok("nessun avviso", not avvisi, avvisi)
    f.fai("davanti:no", "tasti:rispondimi", "invio:"); f.aspetta("dietro: arriva l'avviso", lambda s: any("Eccomi" in a and "Paolo Finto" in a for a in avvisi)); avvisi.clear()
    f.chat("Sara Esempio"); f.aspetta("un'altra chat", lambda s: s["nome"] == "Sara Esempio"); f.fai("avviso:6,0"); f.aspetta("il clic sull'avviso apre la sua", lambda s: s["nome"] == "Paolo Finto")
    f.chat("Paolo Finto", "destro"); s = f.stato(); i = [c["nome"] for c in s["chat"]].index("Paolo Finto"); f.fai(f"clic:210,{254 + 59 * i + 5 + 80}")
    f.aspetta("silenziata", lambda s: next(c for c in s["chat"] if c["nome"] == "Paolo Finto")["silenziata"]); f.fai("tasti:rispondimi", "invio:", poi=1.5); ok("e tace", not avvisi, avvisi)
    f.fai("davanti:si"); f.chat("Paolo Finto", "destro"); f.fai("esc:"); ok("Esc chiude il menu", not f.stato()["menu"])
    # gli argomenti, i file, i filmati
    f.chat("Gruppo Argomenti"); f.aspetta("gli argomenti", lambda s: s["luogo"] == "Gruppo Argomenti" and [c["nome"] for c in s["chat"]] == ["Compiti", "Gite", "Generale"])
    f.chat("Gite"); s = f.aspetta("i messaggi dell'argomento", lambda s: s["nome"] == "Gite" and len(s["messaggi"]) == 4); f.foto("5-argomenti")
    m = trova(s, "programma gita.pdf"); ok("il documento dice quanto pesa", m["sotto"] == "240 KB · premi per scaricare", m)
    f.messaggio(m, giu=30); f.aspetta("scaricato", lambda s: "premi per aprire" in trova(s, "programma gita.pdf")["sotto"]); time.sleep(.5)
    if not [x for x in fuori if x[0] == "apri"]: f.messaggio(m, giu=30)
    ok("si apre fuori", ("apri", "gita.pdf") in fuori, fuori)
    m = trova(s, "backup.zip"); f.messaggio(m, giu=30); f.aspetta("a che punto e'", lambda s: "40%" in trova(s, "backup.zip")["sotto"]); f.messaggio(m, giu=30)
    f.aspetta("fermato", lambda s: "premi per scaricare" in trova(s, "backup.zip")["sotto"]); f.messaggio(m, giu=30); f.aspetta("e ripreso", lambda s: "40%" in trova(s, "backup.zip")["sotto"]); f.messaggio(m, giu=30)
    f.fai("rotella:700,400,3000"); m = trova(s, "gatto.mp4"); f.messaggio(m, giu=100); f.aspetta("la gif si scarica e gira", lambda s: s["gira"] == m["id"]); f.foto("6-gif")
    ok("con i quadri", "quadri=true" in (time.sleep(.5) or f.chiedi("video:"))); f.messaggio(m, giu=100); f.aspetta("si ferma", lambda s: s["gira"] == "")
    m = trova(s, "tramonto.mp4"); y, h = map(int, f.chiedi(f"{POSTO}:{m['id']}").split()); f.fai(f"clic:345,{max(110, y + 40)}")
    f.aspetta("il video, nel visore", lambda s: s["visto"] and s["pronto"] and s["video"] and s["corre"]); time.sleep(.5); v = f.chiedi("video:"); ok("coi suoi quadri, e muto nella prova", "quadri=true" in v and "muto=true" in v, v)
    f.fai("spazio:"); f.aspetta("lo spazio lo ferma", lambda s: not s["corre"]); f.fai("esc:"); f.aspetta("Esc chiude", lambda s: not s["visto"])
    f.fai("clic:150,203"); f.chat("Marta Prova"); s = f.aspetta("una foto", lambda s: s["nome"] == "Marta Prova" and trova(s, "Il lago") and trova(s, "Il lago")["foto"]); f.foto("7-foto")
    m = trova(s, "Il lago"); x, y = f.messaggio(m, "destro"); f.foto("8-menu"); f.fai("esc:"); f.messaggio(m, giu=100); f.aspetta("in grande", lambda s: s["visto"] and s["pronto"] and not s["video"]); f.foto("9-visore"); f.fai("esc:")
    f.fai(f"allega:{T / 'mare.jpg'}"); f.aspetta("l'allegato sopra la casella", lambda s: "mare.jpg" in s["sopra"]); f.fai("tasti:eccola", "invio:"); f.aspetta("mandato", lambda s: s["sopra"] == "" and trova(s, "eccola"))
    ok("come foto", any("inputMessagePhoto" in json.dumps(x) for x in mandato("telegram.jsonl", "sendMessage")))
    if SLINT:   # copiati e incollati con Cmd+V: gli screenshot sono TIFF o PNG
        ultimo = lambda: json.dumps(mandato("telegram.jsonl", "sendMessage")[-1:])
        for che, nome in ((3, "uno screenshot"), (2, "un'immagine PNG")):
            f.fai(f"copia:{che},{T / 'mare.jpg'}", "menu:v"); f.aspetta(f"{nome} incollato", lambda s: "immagine incollata" in s["sopra"]); f.fai(f"tasti:incollato{che}", "invio:")
            f.aspetta("e mandato", lambda s: s["sopra"] == "" and trova(s, f"incollato{che}")); ok("come foto", "inputMessagePhoto" in ultimo() and "registrati/immagine-" in ultimo(), ultimo())
        f.fai("rispondi:", "menu:v"); f.aspetta("rispondendo, la risposta resta", lambda s: s["sopra"].startswith("Rispondi a: ") and "immagine incollata" in s["sopra"]); f.fai("invio:"); f.aspetta("mandata", lambda s: s["sopra"] == ""); ok("come risposta", mandato("telegram.jsonl", "sendMessage")[-1].get("reply_to"), ultimo())
        f.fai(f"copia:1,{T / 'gita.pdf'}", "menu:v"); f.aspetta("un file copiato dal Finder", lambda s: "gita.pdf" in s["sopra"]); f.fai("tasti:ecco il pdf", "invio:"); f.aspetta("mandato", lambda s: s["sopra"] == ""); ok("come documento, l'originale", "inputMessageDocument" in ultimo() and str(T / "gita.pdf") in ultimo(), ultimo())
    # lo scorrimento: tanti messaggi, poi si legge piu' su mentre ne arrivano
    for n in range(60): finestra("messaggi.invia", chat="Marta Prova", testo=f"riga {n}")
    f.aspetta("tanti messaggi: si resta in fondo", lambda s: s["messaggi"][-1]["testo"] == "riga 59" and len(s["messaggi"]) == 40); ok("proprio in fondo", f.scorre()["attaccata"] == "true", f.scorre())
    f.fai("rotella:700,400,600"); dove = lambda m: int(f.chiedi(f"{POSTO}:{m['id']}").split()[0]); letto = next(m for m in reversed(f.stato()["messaggi"]) if dove(m) < 400); prima = dove(letto); finestra("messaggi.invia", chat="Marta Prova", testo="rispondimi"); f.aspetta("ne arrivano due mentre si legge piu' su", lambda s: s["messaggi"][-1]["testo"] == "Eccomi")
    ok("la vista non si muove", dove(letto) == prima and f.scorre()["attaccata"] == "false", (prima, dove(letto), f.scorre()))
    f.fai("rotella:700,400,9000", poi=0); f.aspetta("in cima arrivano i vecchi", lambda s: len(s["messaggi"]) > 60); d = f.scorre(); ok("e la vista resta dov'era", int(d["y"]) > 200, d)
    f.fai("tasti:ultima", "invio:"); f.aspetta("mandando si torna in fondo", lambda s: trova(s, "ultima")); ok("in fondo", f.scorre()["attaccata"] == "true", f.scorre())
    f.fai("clic:221,63"); f.aspetta("le impostazioni", lambda s: s["vista"] == "impostazioni"); f.foto("10-impostazioni")
    # la lingua cambia anche i menu di macOS
    if SLINT:
        v = f.chiedi("voci:"); ok("i menu in italiano", v == "THE CHAT|Nascondi THE CHAT|Esci da THE CHAT|Modifica|Annulla|Ripristina|Taglia|Copia|Incolla|Seleziona tutto|Finestra|Contrai|Chiudi", v)
        finestra("settings.cambia", lingua="en"); f.aspetta("in inglese", lambda s: "files on the Mac" in s["spazio"] or "file on the Mac" in s["spazio"]); f.foto("10b-impostazioni-inglese")
        v = f.chiedi("voci:"); ok("anche i menu", v == "THE CHAT|Hide THE CHAT|Quit THE CHAT|Edit|Undo|Redo|Cut|Copy|Paste|Select All|Window|Minimize|Close", v)
        finestra("settings.cambia", lingua="it"); f.aspetta("e di nuovo in italiano", lambda s: "sul Mac" in s["spazio"])
    f.fai("clic:221,63", "clic:253,63"); f.aspetta("la barra ridotta", lambda s: s["ridotta"] and s["vista"] == "chat"); f.foto("11-ridotta")
    # «Resta collegato»: il tasto che chiude nasconde, e il motore resta; Cmd+Q spegne tutto lo stesso
    if SLINT:
        finestra("settings.cambia", resta_acceso=True); time.sleep(.6); f.fai("menu:w", poi=1); s = f.stato(); ok("chiudere nasconde, e nessuna chat e' piu' guardata", f.p.poll() is None and s["aperta"] == "", s["aperta"])
        ok("il motore e' ancora li'", finestra("chat.list").get("ok") is not None); finestra("settings.cambia", resta_acceso=False)
        f.p.stdin.write("menu:q\n"); f.p.stdin.flush(); r = f.p.wait(30); time.sleep(.5); ok("Cmd+Q: esce", r == 0, r);
    else: r = f.esci(); time.sleep(.5); ok("chiusa: esce", r == 0, r)
    ok("e non resta nessun processo", not processi(), processi())

def chiudi_e_riapri():
    for n in range(3):
        f = Finestra(); f.aspetta(f"riaperta {n + 1}: ancora collegata", lambda s: s["passo"] == "" and s["chat"] or s["passo"] == "telefono", 15)   # il Telegram finto non ricorda l'accesso
        f.fai("clic:87,109"); f.aspetta("WhatsApp senza un altro codice", lambda s: len(s["chat"]) == 4, 10)
        r = f.esci(); time.sleep(.5); ok("chiusa, niente processi", r == 0 and not processi(), (r, processi()))
    f = Finestra(); f.fai(poi=0); f.p.stdin.write("esci:\n"); f.p.stdin.flush(); r = f.p.wait(30); time.sleep(.5); ok("chiusa appena aperta, niente processi", r == 0 and not processi(), (r, processi()))
    AMB["THECHAT_ORFANO"] = "2"; f = Finestra(); f.aspetta("riaperta", lambda s: s["passo"] != "attesa", 15); finestra("settings.cambia", resta_acceso=True); time.sleep(.6); f.p.kill(); f.p.wait(); fine = time.time() + 40
    while processi() and time.time() < fine: time.sleep(.5)
    ok("la finestra cade: il motore si spegne da solo, anche con «Resta collegato»", not processi(), processi())

try:
    giro(); chiudi_e_riapri()
finally:
    for p in processi(): subprocess.run(["kill", p])
    time.sleep(1.5)
    subprocess.run(["security", "delete-generic-password", "-s", VOCE], capture_output=True)
    if male: print("tracce in", T)
    else: shutil.rmtree(T, ignore_errors=True)
print(f"\n{len(male)} errori" if male else "\ntutto OK"); sys.exit(bool(male))
