"""LA PROVA DEGLI STICKER, DELLA MISURA DEI TESTI E DEI FILE CHE NON CI SONO PIU': la finestra vera, mai mostrata, coi servizi finti. Niente rete, niente account.
   python prove/figure.py [cartella per le foto]      serve `sh strumenti/costruisci.sh finta`, il Telegram finto che costruisce prove/prova.py, e Pillow."""
import http.client, json, os, pathlib, shutil, subprocess, sys, tempfile, time
from PIL import Image
from chiave import testata

R = pathlib.Path(__file__).resolve().parent.parent
T = pathlib.Path(tempfile.mkdtemp(prefix="the-chat-figure-"))
FOTO = pathlib.Path(sys.argv[1]).resolve() if sys.argv[1:] else T
MAC = sys.platform == "darwin"; E = "" if MAC else ".exe"; VOCE = f"THE CHAT prova {os.getpid()}"
PORTA, EXE = "8824", pathlib.Path(os.environ.get("THECHAT_ESEGUIBILI") or R / "target/release")
AMB = {**os.environ, "THECHAT_PORT": PORTA, "THECHAT_DATA": str(T / "data"), "THECHAT_TDJSON": str(R / "target/finta/debug" / ("libtdjson.dylib" if MAC else "tdjson.dll")), "THECHAT_WHATSAPP": str(R / f"target/finta/wa-finta{E}"), "THECHAT_PORTACHIAVI": VOCE, "THECHAT_WAFINTA_QR": "0.3",
       "THECHAT_FINTA_LOG": str(T / "telegram.jsonl"), "THECHAT_WAFINTA_LOG": str(T / "whatsapp.jsonl"), "THECHAT_AVVISI": str(T / "avvisi.jsonl"), "THECHAT_FINTA_STICKER": str(R / "prove/sticker"), "THECHAT_WAFINTA_STICKER": str(R / "prove/sticker")}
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
GIALLO, AZZURRO, ROSSO = (255, 196, 0), (51, 178, 255), (230, 40, 60)
CHAT = (297, 70, 1270, 660)
FACCINA = "clic:1082,709"

def giro():
    P = chat("Paolo Finto")
    # ---- i comandi
    v = comando("sticker.list", chat="Paolo Finto")
    ok("i recenti e i preferiti", [(x["id"], x["gruppo"]) for x in v] == [(31, "Recenti"), (30, "Recenti"), (32, "Preferiti")], v)
    k = comando("sticker.pacchetti", chat="Paolo Finto")
    ok("i pacchetti", k == [{"id": 1, "nome": "Preferiti", "quanti": 1}, {"id": 7000000000000000900, "nome": "Forme", "quanti": 48}], k)
    f = comando("sticker.list", chat="Paolo Finto", pacchetto=k[1]["id"]); ok("dentro un pacchetto", len(f) == 48, (len(f), f[:2]))
    for i in (30, 31, 32, 33): comando("messaggi.invia", chat="Paolo Finto", sticker=i)
    m = [r["input_message_content"]["sticker"]["sticker"]["id"] for r in righe("telegram.jsonl") if r.get("@type") == "sendMessage"]
    ok("partono su Telegram", m == [30, 31, 32, 33], m)
    r = prova("messaggi.invia", chat="Paolo Finto", sticker=30, testo="ciao"); ok("uno sticker va da solo", not r["ok"] and "sticker" in r["error"], r)

    # ---- nella chat, e dal pannello
    finestra("guarda:", "clic:150,254", 900, foto("nasce"), 1200, foto("t0"), 300, foto("t1"), 300, foto("t2"), 7500, foto("t3"), 400, foto("t4"),
        "rotella:760,400,900", 700, foto("su0"), 300, foto("su"),
        FACCINA, 300, foto("emoji"), "clic:835,250", 300, foto("s0"), 900, foto("recenti"), "clic:955,287", 300, foto("s1"), 900, foto("forme"), "rotella:900,500,-900", 300, foto("s2"), 700, foto("sotto"),
        "clic:780,350", 900, foto("mandato0"), 500, foto("mandato"))
    ok("si vedono tutte le forme", all(colori(pezzo("t0", *CHAT), c) > 3000 for c in (GIALLO, AZZURRO, ROSSO)), [colori(pezzo("t0", *CHAT), c) for c in (GIALLO, AZZURRO, ROSSO)])
    ok("si muovono", len({pezzo(x, *CHAT).tobytes() for x in ("t0", "t1", "t2")}) == 3)
    ok("e dopo tre giri si fermano", pezzo("t3", *CHAT).tobytes() == pezzo("t4", *CHAT).tobytes())
    PAN = (737, 330, 1101, 660)
    ok("i recenti nel pannello", colori(pezzo("recenti", *PAN), GIALLO) > 2000 and colori(pezzo("recenti", *PAN), AZZURRO) > 800 and colori(pezzo("recenti", *PAN), ROSSO) == 0)
    ok("un pacchetto intero, che scorre", colori(pezzo("forme", *PAN), ROSSO) > 3000 and colori(pezzo("sotto", *PAN), ROSSO) > 3000)
    m = [r["input_message_content"]["sticker"]["sticker"]["id"] for r in righe("telegram.jsonl") if r.get("@type") == "sendMessage"]
    ok("un clic lo manda, quello premuto", len(m) == 5 and m[4] >= 34, m)
    ok("e il pannello si chiude", messaggi(P)[-1]["tipo"] == "sticker" and colori(pezzo("mandato", 737, 235, 780, 330), (12, 12, 14)) == colori(pezzo("t4", 737, 235, 780, 330), (12, 12, 14)))

    # ---- WhatsApp: uno animato, e uno vettoriale nel suo involucro
    assert http_("/accesso", {"passo": "qr"})["ok"]
    aspetta("collegato WhatsApp", lambda: any(c["nome"] == "Marta Esempio" for c in http_("/vista", {})["chat"]))
    M = chat("Marta Esempio"); comando("messaggi.invia", chat="Marta Esempio", testo="STICKER")
    S = lambda: [x for x in messaggi(M) if x["tipo"] == "sticker" and not x["mio"]]
    aspetta("arrivano due sticker, e si scaricano da soli", lambda: len(S()) == 2 and all(x["percorso"] for x in S()))
    visti = {x["file_id"] for x in S()}
    aspetta("i miei: preferiti e recenti del telefono", lambda: len(comando("sticker.list", chat="Marta Esempio")) == 7)
    v = comando("sticker.list", chat="Marta Esempio"); ok("prima i recenti, anche quelli delle chat, poi i preferiti", [x["gruppo"] for x in v] == ["Recenti"] * 4 + ["Preferiti"] * 3 and {x["id"] for x in v[:2]} == visti, v)
    pref = comando("sticker.list", chat="Marta Esempio", pacchetto=1); k = comando("sticker.pacchetti", chat="Marta Esempio")
    ok("i preferiti da soli", len(pref) == 4 and k == [{"id": 1, "nome": "Preferiti", "quanti": 4}], (pref, k))
    # l'elenco va dall'ultimo aggiunto: 5, 3, 2, 1
    giu = lambda x: http_("/file", {"file_id": x["id"]})
    nuovo, *pref = pref; ricariche = lambda: [x[0] for x in righe("whatsapp.jsonl") if x[0] in ("ritrova", "ricarica")]
    ok("uno con l'indirizzo scaduto si ritrova senza il telefono", giu(nuovo)["ok"] and ricariche() == ["ritrova"], ricariche())
    ok("uno buttato dal server lo ricarica il telefono", giu(pref[1])["ok"] and pathlib.Path(giu(pref[1])["percorso"]).stat().st_size == (R / "prove/sticker/animato.webp").stat().st_size)
    ok("uno perso del tutto non c'e', e poi non si mostra piu'", not giu(pref[0])["ok"] and len(comando("sticker.list", chat="Marta Esempio", pacchetto=1)) == 3)
    prima = len(righe("whatsapp.jsonl")); comando("messaggi.invia", chat="Marta Esempio", sticker=pref[1]["id"])
    uno = lambda: [x[3] for x in righe("whatsapp.jsonl")[prima:] if x[0] == "messaggio"]
    aspetta("un preferito parte, e si sa che si muove", lambda: len(uno()) == 1 and uno()[0]["stickerMessage"].get("isAnimated") is True)
    was = next(x for x in v if x["gruppo"] == "Recenti" and x["id"] not in visti and x["id"] not in {y["id"] for y in pref})
    comando("messaggi.invia", chat="Marta Esempio", sticker=was["id"]); aspetta("parte anche un recente vettoriale", lambda: len(uno()) == 2 and "lottieStickerMessage" in uno()[1])
    ok("rileggere le impostazioni non tocca le chat fissate", next(c for c in http_("/vista", {})["chat"] if c["nome"] == "Marta Esempio")["fissata"])
    n0 = len([x for x in messaggi(M) if x["tipo"] == "sticker" and x["mio"]])
    r = prova("messaggi.invia", chat="Marta Esempio", sticker=30); ok("uno di Telegram li' non va", not r["ok"], r)
    prima = len(righe("whatsapp.jsonl")); comando("messaggi.invia", chat="Marta Esempio", sticker=v[0]["id"]); comando("messaggi.invia", chat="Marta Esempio", sticker=v[1]["id"])
    mandati = lambda: [r[3] for r in righe("whatsapp.jsonl")[prima:] if r[0] == "messaggio"]
    aspetta("ripartono tutti e due, ognuno nella sua forma", lambda: len(mandati()) == 2 and sum("stickerMessage" in x for x in mandati()) == 1 and sum("lottieStickerMessage" in x for x in mandati()) == 1)
    mio = [x for x in messaggi(M) if x["tipo"] == "sticker" and x["mio"]]; ok("e restano nella chat", len(mio) == n0 + 2 and all(x["stato"] != "fallito" for x in mio), mio)

    # ---- una foto che non ha piu' nessuno: si dice, invece di aspettare per sempre
    comando("messaggi.invia", chat="Marta Esempio", testo="PERSA"); aspetta("arriva la foto persa", lambda: messaggi(M)[-1]["tipo"] == "foto")
    comando("settings.cambia", scarica_foto=False); comando("chat.apri", chat="Marta Esempio")
    v = finestra("guarda:", 900, foto("nasce"), 1500, foto("wa"), "clic:420,560", 300, foto("chiesta"), 1500, foto("detto"), "dove:detto")
    ok("la foto che non c'e' piu' si dice", "telefono" in v["detto"]["avviso"], v)

    # ---- spenti: una parola al posto dello sticker, e la linguetta non c'e'
    comando("chat.apri", chat="Paolo Finto")
    finestra("guarda:", 900, foto("nasce"), 1200, foto("accesi"), "clic:220,62", 300, foto("imp"), "clic:1218,247", 500, foto("spento"), "clic:150,254", 900, foto("nasce"), 900, foto("spenti"), FACCINA, 300, foto("nasce"), 300, foto("pan-spenti"))
    ok("l'interruttore li spegne", json.loads((T / "data/settings.json").read_text("utf-8"))["sticker"] is False)
    ok("al loro posto una parola", all(x.get("percorso") is None and not x.get("file_id") for x in messaggi(P) if x["tipo"] == "sticker"), messaggi(P)[-1])
    comando("settings.cambia", sticker=True)

    # ---- la misura dei testi, dalle impostazioni
    comando("messaggi.invia", chat="Sara Esempio", testo="Una riga con le emoji 😀🎉 e un indirizzo, https://esempio.it/pagina, che va a capo quando il testo diventa grande abbastanza da non starci")
    comando("chat.apri", chat="Sara Esempio")
    for quale, x in (("piccolo", "1010,187"), ("grande", "1204,187"), ("medio", "1108,207")):
        finestra("guarda:", 900, foto("nasce"), "clic:220,62", 300, foto(f"imp0-{quale}"), f"clic:{x}", 500, foto(f"imp-{quale}"), "clic:150,254", 700, foto(f"nasce"), 500, foto(f"testi-{quale}"), "destro:1200,600", 300, foto(f"menu-{quale}"), "esc:", FACCINA, 200, foto("nasce"), 500, foto(f"emoji-{quale}"))
        i = json.loads((T / "data/settings.json").read_text("utf-8")); ok(f"si sceglie {quale}, e resta", i["testi"] == quale, i.get("testi"))
    ok("i testi crescono", len({pezzo(f"testi-{x}", *CHAT).tobytes() for x in ("piccolo", "medio", "grande")}) == 3)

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
