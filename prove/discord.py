"""LA PROVA DELL'EDIZIONE CON DISCORD, sul Mac: la finestra vera, fuori dallo schermo, con un finto Discord che e' un'altra app.
Quello vero non si tocca mai. Serve il permesso «Accessibilità» per chi la lancia.
   python3 prove/discord.py [--foto <cartella>]      serve `macos/costruisci.sh finta` e `macos/costruisci.sh discord`"""
import os, pathlib, queue, shutil, subprocess, sys, tempfile, threading, time
R = pathlib.Path(__file__).resolve().parent.parent
T = pathlib.Path(tempfile.mkdtemp(prefix="the-chat-discord-"))
FOTO = pathlib.Path(sys.argv[sys.argv.index("--foto") + 1]).resolve() if "--foto" in sys.argv else None
if FOTO: FOTO.mkdir(parents=True, exist_ok=True)
CON, SENZA = R / "target/mac/THE CHAT with Discord.app/Contents/MacOS/THE CHAT with Discord", R / "target/mac/THE CHAT.app/Contents/MacOS/THE CHAT"
VOCE = f"THE CHAT prova {os.getpid()}"
AMB = {**os.environ, "THECHAT_PORT": "8817", "THECHAT_DATA": str(T / "data"), "THECHAT_TDJSON": str(R / "target/finta/debug/libtdjson.dylib"), "THECHAT_WHATSAPP": str(R / "target/finta/wa-finta"), "THECHAT_PORTACHIAVI": VOCE}
(T / "data").mkdir()
subprocess.run(["clang", "-fobjc-arc", "-framework", "AppKit", str(R / "prove/finta/discord.m"), "-o", str(T / "finto")], check=True)
subprocess.run(["clang", "-fobjc-arc", "-dynamiclib", "-framework", "AppKit", "-framework", "QuartzCore", "-framework", "ApplicationServices", str(R / "src/incasso.m"), "-o", str(T / "libincasso.dylib")], check=True)
male = []
def ok(cosa, vero, visto=""):
    print("OK " if vero else "NO ", cosa, "" if vero else f"  <- {visto}", flush=True)
    if not vero: male.append(cosa)

class Programma:
    """Un processo che scrive righe."""
    def __init__(self, *comando, **amb):
        self.p = subprocess.Popen([str(c) for c in comando], env={**AMB, **amb}, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        self.righe = queue.Queue(); self.ultima = ""; threading.Thread(target=self.leggi, daemon=True).start()
    def leggi(self):
        for r in self.p.stdout: self.ultima = r.strip(); self.righe.put(self.ultima)
    def fai(self, *g, poi=0.3):
        for x in g: self.p.stdin.write(x + "\n"); self.p.stdin.flush(); time.sleep(0.06)
        time.sleep(poi)
    def come(self):
        while not self.righe.empty(): self.righe.get()
        self.fai("discord:", poi=0)
        fine = time.time() + 5
        while time.time() < fine:
            r = self.righe.get(timeout=5)
            if r.startswith("discord: "): return dict(x.split("=") for x in r[9:].split())
        return {}
    def muovi(self, *v):
        while not self.righe.empty(): self.righe.get()
        self.fai("discord-muovi:" + ",".join(map(str, v)), poi=0)
        fine = time.time() + 15
        while time.time() < fine:
            r = self.righe.get(timeout=15)
            if r.startswith("discord-muovi: "): return r[15:]
        return ""
    def aspetta(self, cosa, secondi=5, **v):
        fine = time.time() + secondi; c = {}
        while time.time() < fine:
            c = self.come()
            if all(c.get(k) == x for k, x in v.items()): ok(cosa, True); return c
            time.sleep(0.15)
        ok(cosa, False, c); return c

DISCORD, TELEGRAM, LARGA = "clic:231,109", "clic:149,109", 48 + 266
aperti = []
def giro():
    finto = Programma(T / "finto"); aperti.append(finto); time.sleep(0.6); prima = finto.ultima
    f = Programma(CON, "--gesti", "-", THECHAT_DISCORD_FINTO=str(finto.p.pid)); aperti.append(f); time.sleep(2.2)
    c = f.come(); ok("all'avvio Discord non si tocca", c.get("buco") == "0" and finto.ultima == prima and prima.startswith("-9000,"), (c, finto.ultima))
    opaca = c.get("opaca")   # una finestra senza cornice, come questa, nasce trasparente
    f.fai(DISCORD)
    c = f.aspetta("col tasto Discord si vede nel riquadro", stato="0", buco="1", opaca="0")
    ok("sta esattamente nel riquadro", c.get("scarto") == "0,0,0,0", c)
    ok("THE CHAT gli sta subito davanti", c.get("davanti") == "1", c)
    ok("il riquadro e' quello delle chat", finto.ultima.split(",")[2:] == [str(1280 - LARGA), str(760 - 52)], finto.ultima)
    if FOTO: f.fai(f"foto:{FOTO / 'con-discord.png'}")
    r = f.muovi(60, 200, -100); ok("trascinando THE CHAT, Discord non resta indietro", r.startswith("scarto=0.0 "), r)
    f.muovi(1, -200, 100); c = f.aspetta("e alla fine e' al suo posto", stato="0", buco="1", scarto="0,0,0,0", davanti="1")
    f.fai(TELEGRAM); c = f.aspetta("su Telegram il buco si chiude", buco="0", opaca=opaca)
    ok("e Discord resta coperto, al suo posto", c.get("scarto") == "0,0,0,0" and c.get("davanti") == "1", c)
    if FOTO: f.fai(f"foto:{FOTO / 'telegram.png'}")
    f.fai(DISCORD); f.aspetta("si torna su Discord", stato="0", buco="1")
    f.fai("esci:"); ok("THE CHAT si chiude", f.p.wait(30) == 0); time.sleep(0.3)
    # la larghezza non si guarda: fuori dallo schermo macOS non lascia stringere una finestra, dentro si'
    senza = lambda r: [v for i, v in enumerate(r.split(",")) if i != 2]
    ok("Discord resta acceso e torna dov'era", finto.p.poll() is None and senza(finto.ultima) == senza(prima), finto.ultima)
    finto.p.kill()

    # la copia col tema: la sua finestra parte dalla barra laterale, e li' si vedono i server e i canali
    finto = Programma(T / "finto"); aperti.append(finto); time.sleep(0.6)
    f = Programma(CON, "--gesti", "-", THECHAT_DISCORD_FINTO=str(finto.p.pid), THECHAT_DISCORD_VESTITO="1"); aperti.append(f); time.sleep(2.2)
    f.fai(DISCORD); c = f.aspetta("col tema Discord prende anche la barra", stato="0", buco="1", scarto="0,0,0,0", davanti="1")
    ok("dalla barra al bordo del riquadro", finto.ultima.split(",")[2:] == ["1246", "708"], finto.ultima)
    if FOTO: time.sleep(0.5); f.fai(f"foto:{FOTO / 'vestito.png'}")
    r = f.muovi(60, 200, -100); ok("e segue THE CHAT anche cosi'", r.startswith("scarto=0.0 "), r)
    f.muovi(1, -200, 100); f.fai("clic:180,109"); f.aspetta("su Telegram si chiudono tutte e due le aperture", buco="0", opaca=opaca)
    f.fai("esci:"); ok("si chiude anche col tema", f.p.wait(30) == 0); finto.p.kill()

    # l'incasso: il disegno di Discord si vede dentro la finestra di THE CHAT, e la sua diventa invisibile
    def incassato():
        finto = Programma(T / "finto", DYLD_INSERT_LIBRARIES=str(T / "libincasso.dylib"), THECHAT_INCASSO_PROVA="1", THECHAT_CASA=str(os.getpid())); aperti.append(finto); time.sleep(0.6)
        f = Programma(CON, "--gesti", "-", THECHAT_DISCORD_FINTO=str(finto.p.pid), THECHAT_DISCORD_VESTITO="1", THECHAT_DISCORD_INCASSO="1"); aperti.append(f); time.sleep(2.2)
        f.fai(DISCORD); return finto, f, f.aspetta("incassato: il suo disegno e' dentro THE CHAT", stato="0", buco="1", scarto="0,0,0,0", attaccata="1", dentro="1", velata="1")
    finto, f, c = incassato(); time.sleep(0.8)
    ok("Discord sta fuori dal Dock", subprocess.run([str(T / "finto"), "politica", str(finto.p.pid)], capture_output=True, text=True).stdout.strip() == "1")
    def guarda(nome):
        foto = (FOTO or T) / nome
        # macOS fotografa solo cio' che tocca lo schermo: due punti del bordo, per un attimo
        dx, dy = -1278 + 17 - int(finto.ultima.split(",")[0]), 300 - int(finto.ultima.split(",")[1]); f.muovi(1, dx, dy); time.sleep(0.3)
        subprocess.run(["screencapture", "-x", "-o", "-l", c.get("finestra", "0"), str(foto)]); f.muovi(1, -dx, -dy)
        return subprocess.run([str(T / "finto"), "colori", str(foto)], capture_output=True, text=True).stdout.split()
    visto = guarda("incassato.png")
    ok("al posto giusto: in alto a destra e in basso a sinistra", visto and visto[0].endswith(",1263,135") and visto[1].startswith("17,593,117,"), visto)
    finto.fai("foto"); f.aspetta("una foto aperta prende tutta la finestra di Discord", foto="1", buco="1", scarto="0,0,0,0")
    tutto = guarda("con-foto.png"); ok("e si vede intera, anche sopra la barra", len(tutto) == 2 and tutto[1] == "17,593,117,743", tutto)
    finto.fai("tasto", poi=1.2); ok("un tasto che non la chiude la lascia intera", f.come().get("foto") == "1")
    finto.fai("via"); f.aspetta("chiusa la foto, torna il riquadro di sempre", foto="0", buco="1", scarto="0,0,0,0")
    ok("e si rivede come prima", guarda("dopo-la-foto.png") == visto)
    terza = Programma(T / "finto"); aperti.append(terza); time.sleep(0.6); terza.fai("davanti")
    fila = lambda: subprocess.run([str(T / "finto"), "ordine", *(str(x.p.pid) for x in (f, finto, terza))], capture_output=True, text=True).stdout
    c = fila(); f.muovi(-1, 0, 0); time.sleep(0.3)
    ok("dietro a un'altra app, un clic le porta davanti tutte e due", c == "312" and fila() == "123", (c, fila()))
    f.fai("esci:"); ok("THE CHAT si chiude", f.p.wait(30) == 0)
    def spento(): 
        try: finto.p.wait(5); return True
        except subprocess.TimeoutExpired: return False
    ok("e Discord con lei", spento())
    finto, f, c = incassato(); f.p.kill(); ok("anche se THE CHAT viene fermata di colpo", spento()); terza.p.kill()

    # un Discord che non si stringe: si allarga THE CHAT
    finto = Programma(T / "finto", 1100); aperti.append(finto); time.sleep(0.6)
    f = Programma(CON, "--gesti", "-", THECHAT_DISCORD_FINTO=str(finto.p.pid)); aperti.append(f); time.sleep(2.2)
    f.fai(DISCORD, poi=1); c = f.aspetta("se Discord non si stringe, THE CHAT si allarga", stato="0", buco="1", scarto="0,0,0,0")
    finto.p.kill(); finto.p.wait()
    c = f.aspetta("se Discord si chiude, il buco si chiude e lo si dice", buco="0", opaca=opaca); ok("e si puo' riaprire", c.get("stato") in ("1", "3"), c)
    if FOTO: f.fai(f"foto:{FOTO / 'chiuso.png'}")
    f.fai("esci:"); ok("si chiude anche cosi'", f.p.wait(30) == 0)

    # l'edizione normale
    dentro = SENZA.read_bytes()
    ok("nell'edizione normale non c'e' niente che muova altre finestre", b"AXUIElement" not in dentro and b"com.hnc.Discord" not in dentro and b"AXUIElement" in CON.read_bytes())
try: giro()
finally:
    for a in aperti:
        if a.p.poll() is None: a.p.kill()
    subprocess.run(["security", "delete-generic-password", "-s", VOCE], capture_output=True)
    shutil.rmtree(T, ignore_errors=True)
print("TUTTO BENE" if not male else f"{len(male)} ERRORI"); sys.exit(bool(male))
