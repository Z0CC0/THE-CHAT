"""LA PROVA DEL TESTO SCELTO COL MOUSE: la finestra vera, mai mostrata, col Telegram finto. Niente rete, niente account.
   python prove/scelta.py [cartella per le foto]      serve `sh strumenti/costruisci.sh finta`, e il Telegram finto che costruisce prove/prova.py; e Pillow.
   Gira in una stazione di Windows sua, con appunti suoi: quelli della persona non si toccano."""
import ctypes, http.client, json, os, pathlib, shutil, subprocess, sys, tempfile, time
from PIL import Image
from chiave import testata

STAZIONE = """import ctypes
u = ctypes.WinDLL('user32'); u.GetProcessWindowStation.restype = ctypes.c_void_p
b = ctypes.create_unicode_buffer(200); u.GetUserObjectInformationW(ctypes.c_void_p(u.GetProcessWindowStation()), 2, b, 400, None); print(b.value)"""
def altrove():
    """Gli appunti sono di ogni stazione di Windows: la prova si riavvia in una nuova, e parte solo se anche i suoi figli ci stanno dentro."""
    if "--isolata" in sys.argv:
        dove = subprocess.run([sys.executable, "-c", STAZIONE], capture_output=True, text=True).stdout.strip()
        if not dove or dove.lower() == "winsta0": sys.exit("la prova non e' isolata: toccherebbe gli appunti della persona")
        return
    import msvcrt
    P, u, k = ctypes.c_void_p, ctypes.WinDLL("user32"), ctypes.WinDLL("kernel32")
    for f in (u.CreateWindowStationW, u.CreateDesktopW, u.GetProcessWindowStation): f.restype = P
    prima, s, nome = u.GetProcessWindowStation(), u.CreateWindowStationW(None, 0, 0x37F, None), ctypes.create_unicode_buffer(200)
    assert s and u.GetUserObjectInformationW(P(s), 2, nome, 400, None)
    u.SetProcessWindowStation(P(s)); d = u.CreateDesktopW("Default", None, None, 0, 0x1FF, None); u.SetProcessWindowStation(P(prima)); assert d
    class Avvio(ctypes.Structure): _fields_ = [("cb", ctypes.c_uint32), ("_1", P), ("desktop", ctypes.c_wchar_p), ("_2", P), ("_3", ctypes.c_uint32 * 7), ("segni", ctypes.c_uint32), ("_4", ctypes.c_uint32), ("_5", P), ("entra", P), ("esce", P), ("errori", P)]
    class Nato(ctypes.Structure): _fields_ = [("processo", P), ("filo", P), ("_", ctypes.c_uint32 * 2)]
    a, n, codice = Avvio(desktop=nome.value + "\\Default", segni=0x100), Nato(), ctypes.c_uint32(1)
    a.cb = ctypes.sizeof(a); sys.stdout.flush()
    a.esce, a.errori = (msvcrt.get_osfhandle(x.fileno()) for x in (sys.stdout, sys.stderr))
    for x in (a.esce, a.errori): k.SetHandleInformation(P(x), 1, 1)
    riga = ctypes.create_unicode_buffer(subprocess.list2cmdline([sys.executable, *sys.argv, "--isolata"]))
    assert k.CreateProcessW(None, riga, None, None, True, 0x08000000, None, None, ctypes.byref(a), ctypes.byref(n)), "non riesco a isolare la prova"
    k.WaitForSingleObject(P(n.processo), 180_000); k.GetExitCodeProcess(P(n.processo), ctypes.byref(codice)); sys.exit(codice.value)
altrove()

R = pathlib.Path(__file__).resolve().parent.parent
T = pathlib.Path(tempfile.mkdtemp(prefix="the-chat-scelta-"))
FOTO = pathlib.Path(sys.argv[1]).resolve() if sys.argv[1:] and sys.argv[1] != "--isolata" else T
PORTA, EXE = "8814", R / "target/release"
AMB = {**os.environ, "THECHAT_PORT": PORTA, "THECHAT_DATA": str(T / "data"), "THECHAT_TDJSON": str(R / "target/finta/debug/tdjson.dll"), "THECHAT_WHATSAPP": str(R / "target/finta/wa-finta.exe"),
       "THECHAT_FINTA_LOG": str(T / "telegram.jsonl"), "THECHAT_WAFINTA_LOG": str(T / "whatsapp.jsonl"), "THECHAT_AVVISI": str(T / "avvisi.jsonl"), "THECHAT_FINTA_DOC": str(T / "gita.pdf")}
(T / "data").mkdir(); (T / "data/settings.json").write_text('{"schema": 1}')   # impostazioni di prima delle due lingue: parla italiano
male = []

def ok(cosa, vero, visto=""):
    print("OK " if vero else "NO ", cosa, "" if vero else f"  <- {visto}")
    if not vero: male.append(cosa)
def http_(via, corpo):
    c = http.client.HTTPConnection("127.0.0.1", int(PORTA), timeout=20)
    c.request("POST", via, json.dumps(corpo), {"Content-Type": "application/json", **testata(T / "data")}); return json.loads(c.getresponse().read())
def comando(id, **p): r = http_("/commands", {"id": id, "params": p, "finestra": True}); assert r["ok"], r
FRASE = "Una frase abbastanza lunga da andare a capo da sola quando il fumetto arriva alla larghezza massima, quindi al sessanta per cento dello spazio disponibile."
# a 1280x760: dove comincia FRASE, e quanto sono sotto la seconda e la terza riga
SX, R2, R3 = 702, 17, 33
gesti, ora = [], 1200

def fa(*g, poi=60):
    global ora
    for x in g: gesti.append(f"{ora}:{x}"); ora += poi
def trascina(x1, y1, x2, y2): fa(f"premi:{x1},{y1}", f"muovi:{(x1 + x2) // 2},{(y1 + y2) // 2}", f"muovi:{x2},{y2}", f"molla:{x2},{y2}")
def incolla(nota): fa("ctrl:v", f"scelto:{nota}", "ctrl:a", "tasti:\b")
def copia_dal_menu(x, y, prima=None):
    fa(f"destro:{x},{y}", poi=150)
    if prima: fa(f"foto:{FOTO / prima}")
    fa(f"clic:{min(x, 1280 - 236 - 8) + 60},{min(y, 760 - 258 - 8) + 196}", poi=150)

def giro():
    for passo in ({"passo": "api", "api_id": "2", "api_hash": "0a" * 16}, {"passo": "telefono", "valore": "+39000"}, {"passo": "codice", "valore": "12345"}, {"passo": "password", "valore": "segreta"}):
        time.sleep(0.5); assert http_("/accesso", passo)["ok"]
    time.sleep(0.8); comando("settings.cambia", resta_acceso=True)
    for t in ["Riga " + str(i) for i in range(12)] + ["Prima\nseconda\nterza\nquarta\nquinta\nsesta", FRASE, "Il programma della gita"]: comando("messaggi.invia", chat="Paolo Finto", testo=t); time.sleep(0.1)
    time.sleep(2.5)
    y = 510          # la prima riga di FRASE
    fa("clic:150,254", poi=1500); fa(f"foto:{FOTO / 'ferma.png'}")
    trascina(SX, y, SX + 62, y); fa("scelto:trascinato", f"foto:{FOTO / 'scelta.png'}", "ctrl:c"); incolla("ctrl-c")
    fa(f"doppio:{SX + 40},{y}", "ctrl:c"); incolla("doppio")
    trascina(SX, y, SX + 100, y + R3); fa("ctrl:c"); incolla("piu' righe")
    trascina(1014, 637, 1172, 637); fa("ctrl:c"); incolla("sotto il documento")
    fa(f"doppio:{SX + 40},{y}"); copia_dal_menu(SX + 42, y, "menu.png"); incolla("menu sul pezzo")
    fa(f"doppio:{SX + 40},{y}"); copia_dal_menu(SX + 200, y + R2); incolla("menu altrove")
    fa(f"clic:{SX + 40},{y}"); copia_dal_menu(SX + 42, y); incolla("menu senza scelta")
    trascina(SX, y, SX + 100, y + R3); copia_dal_menu(SX + 300, y + R2); incolla("menu sulla riga di mezzo")
    fa("tasti:ab", f"clic:{SX + 40},{y}", "tasti:cd", "scelto:clic semplice", "ctrl:a", "tasti:\b")
    fa(f"doppio:{SX + 40},{y}", "tasti:xy", "scelto:scrivendo", "ctrl:a", "tasti:\b")
    fa(f"doppio:{SX + 40},{y}", "clic:900,60", "scelto:clic altrove")
    fa(f"doppio:{SX + 40},{y}", "clic:400,400", "scelto:clic nel vuoto")
    trascina(1014, 637, 1172, 637); fa(f"doppio:{SX + 40},{y}", f"foto:{FOTO / 'una-sola.png'}", "ctrl:c"); incolla("una alla volta")
    fa(f"clic:900,60", f"foto:{FOTO / 'ferma2.png'}")
    # un messaggio tagliato in alto: il clic non muove la chat, la rotella sopra il testo si'
    fa(f"rotella:{SX + 40},{y},30", poi=500); fa(f"foto:{FOTO / 'tagliato.png'}", "clic:1150,101", poi=500); fa("clic:900,60", f"foto:{FOTO / 'tagliato2.png'}")
    fa(f"rotella:{SX + 40},{y},-900", poi=500); fa(f"foto:{FOTO / 'fondo.png'}")
    # arriva un messaggio
    fa(f"doppio:{SX + 40},{y}"); arriva = ora; fa("scelto:prima che arrivi", poi=2500); fa(f"foto:{FOTO / 'arrivato.png'}", "ctrl:c"); incolla("dopo che e' arrivato")
    fa("esci:")
    da = time.time()
    p = subprocess.Popen([str(EXE / "the-chat.exe"), "--gesti", ";".join(gesti)], env=AMB, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8")
    time.sleep(max(0, arriva / 1000 + 0.8 - (time.time() - da))); comando("messaggi.invia", chat="Paolo Finto", testo="Intanto")
    detto = p.communicate(timeout=60)[0]
    v = {}
    for r in detto.splitlines():
        if ": scelto=" in r: n, x = r.split(": scelto=", 1); s, b = x.split(" bozza=", 1); v[n] = (json.loads(s), json.loads(b))
        else: print("??", r)
    b = lambda n: v.get(n, ("?", "?"))[1]
    ok("trascinando si sceglie", v["trascinato"][0] != "", v["trascinato"])
    ok("Ctrl+C copia solo il pezzo", b("ctrl-c") == "Una frase", b("ctrl-c"))
    ok("Ctrl+V finisce nella casella e lascia la scelta", v["ctrl-c"][0] == "", v["ctrl-c"])
    ok("il doppio clic sceglie una parola", b("doppio") == "frase", b("doppio"))
    ok("piu' righe, trascinando in giu'", FRASE.startswith(b("piu' righe")) and len(b("piu' righe")) > 110, b("piu' righe"))
    ok("anche sotto un documento", b("sotto il documento") == "Il programma della gita", b("sotto il documento"))
    ok("destro sul pezzo: copia quello", b("menu sul pezzo") == "frase", b("menu sul pezzo"))
    ok("destro altrove: copia tutto", b("menu altrove") == FRASE, b("menu altrove"))
    ok("destro senza scelta: copia tutto", b("menu senza scelta") == FRASE, b("menu senza scelta"))
    ok("destro su una riga in mezzo alla scelta", b("menu sulla riga di mezzo") == b("piu' righe"), b("menu sulla riga di mezzo"))
    ok("un clic semplice non toglie il cursore alla casella", b("clic semplice") == "abcd", b("clic semplice"))
    ok("scrivendo non si perde il primo tasto", v["scrivendo"] == ("", "xy"), v["scrivendo"])
    ok("un clic altrove la lascia", v["clic altrove"][0] == v["clic nel vuoto"][0] == "", (v["clic altrove"], v["clic nel vuoto"]))
    ok("una scelta alla volta", b("una alla volta") == "frase", b("una alla volta"))
    ok("un messaggio che arriva non la toglie", v["prima che arrivi"][0] != "" and b("dopo che e' arrivato") == "frase", b("dopo che e' arrivato"))
    f = lambda n: Image.open(FOTO / f"{n}.png").crop((297, 97, 1263, 675)).tobytes()   # i messaggi: nella casella la barretta lampeggia
    ok("lasciata, tutto torna com'era", f("ferma") == f("ferma2"))
    ok("il clic su un messaggio tagliato non muove la chat", f("tagliato") == f("tagliato2") != f("ferma"))
    ok("la rotella sopra il testo scorre", f("tagliato") != f("fondo") == f("ferma2"))

(T / "gita.pdf").write_bytes(b"%PDF-1.4 finto")
m = subprocess.Popen([str(EXE / "thechat-engine.exe")], env=AMB, stdout=subprocess.PIPE, text=True); m.stdout.readline()
try: giro()
finally:
    m.kill(); m.wait()
    if not male: shutil.rmtree(T, ignore_errors=True)
print(f"\n{len(male)} errori, tracce in {T}" if male else "\ntutto OK")
sys.exit(bool(male))
