"""LA PROVA DI VOCALI, LINK E NON LETTI: la finestra vera, mai mostrata e muta, coi due servizi finti e un microfono finto. Niente rete, niente account.
   python prove/audio.py [cartella per le foto]      serve `sh strumenti/costruisci.sh finta`, il Telegram finto che costruisce prove/prova.py, e Pillow."""
import http.client, json, math, os, pathlib, shutil, struct, subprocess, sys, tempfile, time, wave
from PIL import Image
from chiave import testata

R = pathlib.Path(__file__).resolve().parent.parent
T = pathlib.Path(tempfile.mkdtemp(prefix="the-chat-audio-"))
FOTO = pathlib.Path(sys.argv[1]).resolve() if sys.argv[1:] else T
MAC = sys.platform == "darwin"; E = "" if MAC else ".exe"; VOCE = f"THE CHAT prova {os.getpid()}"
PORTA, EXE = "8816", pathlib.Path(os.environ.get("THECHAT_ESEGUIBILI") or R / "target/release")
AMB = {**os.environ, "THECHAT_PORT": PORTA, "THECHAT_DATA": str(T / "data"), "THECHAT_TDJSON": str(R / "target/finta/debug" / ("libtdjson.dylib" if MAC else "tdjson.dll")), "THECHAT_WHATSAPP": str(R / f"target/finta/wa-finta{E}"), "THECHAT_PORTACHIAVI": VOCE, "THECHAT_WAFINTA_QR": "0.3",
       "THECHAT_FINTA_LOG": str(T / "telegram.jsonl"), "THECHAT_WAFINTA_LOG": str(T / "whatsapp.jsonl"), "THECHAT_AVVISI": str(T / "avvisi.jsonl"), "THECHAT_MICROFONO": str(T / "microfono.wav"),
       "THECHAT_FINTA_VOCE": str(T / "voce.ogg"), "THECHAT_WAFINTA_VOCE": str(T / "voce.ogg")}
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
def righe(f): return [json.loads(x) for x in (T / f).read_text(encoding="utf-8").splitlines()] if (T / f).exists() else []
def registrati(): return sorted(x.name for x in (T / "data/registrati").glob("*")) if (T / "data/registrati").exists() else []
def aspetta(cosa, f, secondi=6):
    fine = time.time() + secondi
    while time.time() < fine:
        if f(): return ok(cosa, True)
        time.sleep(0.05)
    ok(cosa, False, "mai")
def finestra(gesti, intanto=None):
    p = subprocess.Popen([str(EXE / f"the-chat{E}"), "--gesti", gesti], env=AMB, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8")
    if intanto: intanto()
    detto = p.communicate(timeout=60)[0]; v = {}
    for r in detto.splitlines():
        n, x = r.split(": ", 1); v[n] = v.get(n, []) + [x]
    return v
def gesti(*g):
    ora, fuori = 1300, []
    for x in g:
        if isinstance(x, int): ora += x
        else: fuori.append(f"{ora}:{x}"); ora += 40
    return ";".join(fuori + [f"{ora}:esci:"])

def giro():
    # ---- i non letti dei gruppi divisi in argomenti
    G = lambda: chat("Gruppo Argomenti")
    aspetta("il gruppo conta i suoi argomenti", lambda: G()["non_letti"] == 2)
    http_("/revisione", {"chat": G()["chat"], "argomento": 2, "attiva": True})
    a = http_("/vista", {"chat": G()["chat"], "argomento": 2, "quanti": 20})["aperta"]
    http_("/letti", {"chat": G()["chat"], "argomento": 2, "messaggi": [m["id"] for m in a["messaggi"]]})
    aspetta("letto l'argomento, il gruppo non ha piu' non letti", lambda: G()["non_letti"] == 0)
    comando("chat.segna", chat="Marta Prova", letta=False); aspetta("segnata da leggere", lambda: chat("Marta Prova")["non_letti"] == 1)
    m = http_("/vista", {"chat": 7, "quanti": 20})["aperta"]["messaggi"]
    http_("/letti", {"chat": 7, "argomento": 0, "messaggi": [x["id"] for x in m]}); aspetta("aprendola il segno se ne va", lambda: chat("Marta Prova")["non_letti"] == 0)

    # ---- ascoltare, su Telegram
    LINK = "Guarda https://esempio.it/una/pagina/molto/lunga/che/non/finisce/mai?con=qualche&altra=cosa&ancora=ancora-un-pezzo-e-poi-un-altro#fine e poi google.com, va bene?"
    for t in ("Il vocale", LINK): comando("messaggi.invia", chat="Paolo Finto", testo=t)
    time.sleep(0.6)
    # a 1280x760: il messaggio coi link e' in fondo (tre righe), il vocale sopra
    v = finestra(gesti("clic:150,254", 1200, f"foto:{FOTO / 'nasce.png'}", 300, f"foto:{FOTO / 'fermo.png'}", "suona:prima",   # nascosta, la finestra disegna solo per le foto: la prima fa nascere i messaggi
         f"clic:{VX},{VY}", 1100, "suona:suona", f"foto:{FOTO / 'suona.png'}", f"clic:{VX},{VY}", 250, "suona:pausa", 400, "suona:pausa2",
        f"clic:{BARRA},{VY + 11}", 300, "suona:saltato", f"clic:{VELOCE},{VY - 9}", 100, f"clic:{VX},{VY}", 200, "suona:riparte", 1500, "suona:finito",
        f"clic:{VX},{VY}", 500, "clic:150,313", 900, "suona:altra chat"))
    s = lambda n: (v.get(n) or ["?"])[0]
    ok("fermo", 'suona=""' in s("prima"), s("prima"))
    i = Image.open(FOTO / "fermo.png").convert("L")
    ok("il link e' sottolineato subito", all(i.getpixel((x, 609)) > 90 for x in range(760, 1140, 20)), [i.getpixel((x, 609)) for x in range(760, 1140, 20)])
    ok("si scarica e suona nell'app", "corre=true" in s("suona") and "/ 0:03" in s("suona"), s("suona"))
    ok("in pausa sta fermo", "corre=false" in s("pausa") and s("pausa") == s("pausa2"), (s("pausa"), s("pausa2")))
    ok("la barra salta", float(s("saltato").split("punto=")[1][:4]) > 0.45, s("saltato"))
    ok("piu' veloce, e riparte", "veloce=1.5" in s("riparte") and "corre=true" in s("riparte"), s("riparte"))
    ok("finito, torna com'era", 'suona=""' in s("finito") and 'avviso=""' in s("finito"), s("finito"))
    ok("cambiando chat si ferma", 'suona=""' in s("altra chat"), s("altra chat"))
    ok("del WAV non resta niente", registrati() == [], registrati())

    # ---- i link
    v = finestra(gesti("clic:150,254", 1300, "clic:760,597", 60, "clic:760,614", 60, "clic:1100,635", 60, "destro:760,597", 200, f"foto:{FOTO / 'menu-link.png'}"))
    b = v.get("browser", [])
    ok("un clic sul link lo da' al browser, da ogni sua riga; accanto no", b and set(b) == {LINK.split()[1]}, b)

    # ---- registrare
    prima = len(righe("telegram.jsonl"))
    v = finestra(gesti("clic:150,254", 900, f"clic:{MIC},709", 1200, "suona:registra", f"foto:{FOTO / 'registra.png'}", "clic:150,313", 100, "suona:non si cambia", "esc:", 300, "suona:annullato",
        f"clic:{MIC},709", 1700, "clic:1200,709", 900, "suona:inviato", f"foto:{FOTO / 'inviato.png'}", "tasti:ciao", "scelto:poi si scrive"))
    ok("registra, e si vede da quanto", "registra=true" in s("registra") and "0:01" in s("registra"), s("registra"))
    ok("intanto non si cambia chat", "Stai registrando" in s("non si cambia"), s("non si cambia"))
    ok("Esc annulla", "registra=false" in s("annullato"), s("annullato"))
    ok("dopo si scrive subito", 'bozza="ciao"' in s("poi si scrive"), s("poi si scrive"))
    m = [r for r in righe("telegram.jsonl")[prima:] if (r.get("input_message_content") or {}).get("@type") == "inputMessageVoiceNote"]
    ok("parte un vocale solo, con durata e onda", len(m) == 1 and m[0]["input_message_content"]["voice_note"]["duration"] == 2 and len(m[0]["input_message_content"]["voice_note"]["waveform"]) == 84, m)
    aspetta("partito, sul PC non ne resta copia", lambda: registrati() == [])

    # ---- WhatsApp
    assert http_("/accesso", {"passo": "qr"})["ok"]
    aspetta("collegato WhatsApp", lambda: any(c["nome"] == "Marta Esempio" for c in http_("/vista", {})["chat"]))
    M = chat("Marta Esempio")["chat"]
    v0 = T / "da mandare.ogg"; shutil.copy(R / "prove/voce.ogg", v0)
    comando("messaggi.invia", chat="Marta Esempio", file=str(v0), vocale=True)
    mandati = lambda: [r[3]["audioMessage"] for r in righe("whatsapp.jsonl") if r[0] == "messaggio" and "audioMessage" in r[3]]
    aspetta("su WhatsApp parte come vocale", lambda: mandati() and mandati()[0].get("PTT") and mandati()[0].get("seconds") == 3 and mandati()[0]["mimetype"] == "audio/ogg; codecs=opus")
    import base64; onda = base64.b64decode(mandati()[0]["waveform"]) if mandati() else b""
    ok("con la sua onda", len(onda) == 64 and max(onda) == 100, onda)
    ok("il file della persona resta", v0.exists())
    comando("messaggi.invia", chat="Marta Esempio", testo="PARLAMI")
    V = lambda: [x for x in http_("/vista", {"chat": M, "quanti": 20})["aperta"]["messaggi"] if x["tipo"] == "vocale" and not x["mio"]]
    aspetta("arriva un vocale, con la durata", lambda: V() and V()[-1]["secondi"] == 3)
    http_("/scarica", {"file_id": V()[-1]["file_id"]}); aspetta("si scarica", lambda: V()[-1]["percorso"] and pathlib.Path(V()[-1]["percorso"]).read_bytes() == v0.read_bytes())
    http_("/ascoltato", {"chat": M, "messaggio": V()[-1]["id"]}); aspetta("chi l'ha mandato sa che e' stato ascoltato", lambda: any(r[0] == "ascoltato" for r in righe("whatsapp.jsonl")))
    http_("/revisione", {"chat": M, "attiva": True}); comando("settings.cambia", tieni_file=False); http_("/revisione", {"chat": 5, "attiva": True})
    aspetta("lasciata la chat, il vocale si elimina dal PC", lambda: V()[-1]["percorso"] is None)
    r = http_("/commands", {"id": "messaggi.invia", "params": {"chat": "Marta Esempio", "file": str(T / "microfono.wav"), "vocale": True}, "finestra": True})
    ok("un file che non e' un vocale si rifiuta", not r["ok"] and "Opus" in r["error"], r)

VX, VY, BARRA, VELOCE, MIC = 969, 518, 1100, 1220, 1132
shutil.copy(R / "prove/voce.ogg", T / "voce.ogg")
with wave.open(str(T / "microfono.wav"), "wb") as w:
    w.setnchannels(1); w.setsampwidth(2); w.setframerate(48000)
    w.writeframes(b"".join(struct.pack("<h", int(9000 * math.sin(i * 0.05) * (0.3 + 0.7 * abs(math.sin(i / 9000))))) for i in range(48000 * 5)))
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
