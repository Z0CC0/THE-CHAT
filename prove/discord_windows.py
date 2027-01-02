"""LA PROVA DI DISCORD DENTRO LA FINESTRA, SU WINDOWS: THE CHAT with Discord vera, con un Discord finto. Quello vero non si cerca ne' si tocca.
   python prove/discord_windows.py [cartella per le foto]      serve `sh strumenti/costruisci.sh discord finta`, il Telegram finto di prove/prova.py, e Pillow.
   La finestra si vede davvero, sullo schermo principale, per meno di un minuto: intanto non usare mouse e tastiera. Da sola. Sul Mac c'e' prove/discord.py."""
import ctypes, json, os, pathlib, queue, shutil, socket, subprocess, sys, tempfile, threading, time
from ctypes import wintypes as W
from PIL import ImageGrab

R = pathlib.Path(__file__).resolve().parent.parent
T = pathlib.Path(tempfile.mkdtemp(prefix="the-chat-discord-"))
FOTO = pathlib.Path(sys.argv[1]).resolve() if sys.argv[1:] else T
FOTO.mkdir(parents=True, exist_ok=True)
EXE, LOCALI, PORTA = R / "target/discord/release", T / "locali", 8841
AMB = {**os.environ, "THECHAT_PORT": "8840", "THECHAT_DATA": str(T / "data"), "THECHAT_TDJSON": str(R / "target/finta/debug/tdjson.dll"), "THECHAT_WHATSAPP": str(R / "target/finta/wa-finta.exe"), "THECHAT_AVVISI": str(T / "avvisi.jsonl"),
       "THECHAT_PROVA_VERA": "1", "THECHAT_DISCORD_FINTO": str(LOCALI), "THECHAT_FINTO_PORTA": str(PORTA)}
(T / "data").mkdir(); (T / "data/settings.json").write_text('{"schema": 1}')   # impostazioni di prima delle due lingue: parla italiano
LOCALI.mkdir()
male = []
u, k, g = ctypes.WinDLL("user32"), ctypes.WinDLL("kernel32"), ctypes.WinDLL("gdi32")
u.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
for f in (u.GetWindow, g.CreateRectRgn, k.OpenProcess): f.restype = ctypes.c_void_p
V = ctypes.c_void_p

def ok(cosa, vero, visto=""):
    print("OK " if vero else "NO ", cosa, "" if vero else f"  <- {visto}", flush=True)
    if not vero: male.append(cosa)
def aspetta(cosa, f, secondi=8):
    fine = time.time() + secondi; x = None
    while time.time() < fine:
        if (x := f()): return ok(cosa, True) or x
        time.sleep(0.04)
    ok(cosa, False, (si_vede(chat.f) and dis(), finto and finto.chiedi("come"))); return x
def finestre(classe=None, pid=None):
    v = []
    def una(f, _):
        c, p = ctypes.create_unicode_buffer(64), W.DWORD(); u.GetClassNameW(V(f), c, 64); u.GetWindowThreadProcessId(V(f), ctypes.byref(p))
        if (classe is None or c.value == classe) and (pid is None or p.value == pid): v.append((f, p.value))
        return True
    u.EnumWindows(ctypes.WINFUNCTYPE(W.BOOL, V, V)(una), None); return v
def rett(f): r = W.RECT(); u.GetWindowRect(V(f), ctypes.byref(r)); return r.left, r.top, r.right - r.left, r.bottom - r.top
def si_vede(f): return bool(u.IsWindowVisible(V(f)))
def vivo(pid):
    p = k.OpenProcess(0x100000, False, pid)
    if not p: return False
    x = k.WaitForSingleObject(V(p), 0) != 0; k.CloseHandle(V(p)); return x
def regione(f):
    n = g.CreateRectRgn(0, 0, 0, 0); r = W.RECT(); c = u.GetWindowRgn(V(f), V(n)); dentro = lambda x, y: bool(g.PtInRegion(V(n), x, y))
    g.GetRgnBox(V(n), ctypes.byref(r)); return c, (r.left, r.top, r.right, r.bottom), dentro
def risponde(f, ms=400): t = time.time(); x = ctypes.c_size_t(); s = u.SendMessageTimeoutW(V(f), 0, None, None, 2, ms, ctypes.byref(x)); return bool(s), (time.time() - t) * 1000

class Chat:
    """THE CHAT, comandata da stdin."""
    def __init__(self, **amb):
        self.p = subprocess.Popen([str(EXE / "the-chat.exe"), "--gesti", "-"], env={**AMB, **amb}, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, encoding="utf-8")
        self.q = queue.Queue(); threading.Thread(target=lambda: [self.q.put(r.strip()) for r in self.p.stdout], daemon=True).start()
        for _ in range(200):
            if (v := [f for f, _ in finestre(pid=self.p.pid) if u.GetWindowTextLengthW(V(f)) == 21 and si_vede(f)]): break
            time.sleep(0.05)
        self.f = v[0]; time.sleep(0.5)
    def fai(self, *x):
        for c in x: self.p.stdin.write(c + "\n"); self.p.stdin.flush()
    def discord(self):
        self.fai("discord:")
        while not (r := self.q.get(timeout=10)).startswith("discord: "): pass
        t, _, posto = r[9:].partition(" posto="); posto, _, resto = posto.partition(" vista=")
        return {**dict(x.split("=", 1) for x in (t + " vista=" + resto).split()), "posto": posto}
class Finto:
    """Il Discord finto, appena risponde."""
    def __init__(self):
        for _ in range(200):
            try: self.s = socket.create_connection(("127.0.0.1", PORTA), 0.3); self.s.settimeout(None); break
            except OSError: time.sleep(0.05)
        else: raise SystemExit("il Discord finto non risponde")
        self.q, self.detti = queue.Queue(), []; threading.Thread(target=self.leggi, daemon=True).start()
    def leggi(self):
        try:
            for r in self.s.makefile(encoding="utf-8"): (self.q.put(r.strip()) if r.startswith("COME") else self.detti.append(r.strip()))
        except OSError: pass
    def fai(self, c): self.s.sendall((c + "\n").encode())
    def chiedi(self, c):
        try: self.fai(c); return dict(x.split("=") for x in self.q.get(timeout=6).split()[1:])
        except (OSError, queue.Empty): return {}
chat = finto = None
def dis(): return chat.discord() if chat.p.poll() is None else {}
def stato(n): return lambda: dis()["stato-ui"] == str(n)
def al_posto(sua):
    """La finestra di Discord sta dove dice THE CHAT?"""
    x = eval(dis()["posto"].removeprefix("Some(").removesuffix(")") if dis()["posto"] != "None" else "None"); return bool(x) and rett(sua) == x[:4] and si_vede(sua) == bool(x[4])
def quale(pid): return next((f for f, _ in finestre("Zed::Window", pid)), 0)
def foto(nome, f): x, y, l, a = rett(f); i = ImageGrab.grab((x, y, x + l, y + a), all_screens=True).convert("RGB"); i.save(FOTO / f"{nome}.png"); return i
def simile(p, c): return all(abs(a - b) < 30 for a, b in zip(p, c))
VERDE, ROSSO, BLU = (0, 204, 51), (217, 26, 26), (0, 64, 191)

def spia(pid_f, v, basta):
    """Ogni volta che la finestra di Discord si vede, dove stava: fuori posto non deve succedere mai."""
    while not basta.is_set():
        for f, p in finestre("Zed::Window"):
            if p != pid_f and si_vede(f): v.append((rett(f), u.GetWindow(V(f), 4)))
        time.sleep(0.002)

def giro():
    global chat, finto
    chat = Chat(); casa = chat.f
    u.SetWindowPos(V(casa), None, 200, 120, 0, 0, 0x15)
    chat.fai("vista:discord")
    aspetta("senza Discord: lo dice", stato(1)); foto("1-manca", casa)
    c = LOCALI / "DiscordPhoenix"; c.mkdir(); shutil.copy(R / "target/finta/discord/release/discord-finto.exe", c / "DiscordDevelopment.exe"); (c / "discord-packaging.json").write_text('{"runtime_executable": "DiscordDevelopment.exe"}')
    aspetta("installato: prima l'avviso", stato(2)); foto("2-avviso", casa)
    gia = {p for _, p in finestre("Zed::Window")}; time.sleep(1.2)
    ok("e finche' non si accetta non parte", {p for _, p in finestre("Zed::Window")} == gia)
    viste, basta = [], threading.Event(); s = threading.Thread(target=spia, args=(next(iter(gia), 0), viste, basta)); s.start()
    chat.fai("discord-fai:1"); finto = Finto()
    aspetta("accettato: si apre qui dentro", stato(0), 15); time.sleep(0.6); basta.set(); s.join()
    pid = int(dis()["pid"]); sua = quale(pid); x = finto.chiedi("come")
    ok("mai visto fuori posto", viste and {r for r, _ in viste} == {rett(sua)} and all(p == casa for _, p in viste), ({r for r, _ in viste}, rett(sua)))
    ok("e' una finestra di THE CHAT, fuori dalla barra delle applicazioni", int(x["padrone"]) == casa and x["barra"] == "0", x)
    ok("e' nel riquadro", al_posto(sua), (dis(), rett(sua)))
    ok("tutta contenuto, senza cornice", x["contenuto"] == f"{rett(sua)[2]}x{rett(sua)[3]}", (x, rett(sua)))
    i = foto("3-dentro", casa); (a, b, _, _), (p, q, l, h) = rett(casa), rett(sua); p, q = p - a, q - b
    ok("il suo disegno si vede, fino in fondo", simile(i.getpixel((p + 30, q + 30)), VERDE) and simile(i.getpixel((p + l - 30, q + h - 30)), ROSSO) and simile(i.getpixel((p + l // 4, q + h // 2)), BLU), [i.getpixel(z) for z in ((p + 30, q + 30), (p + l - 30, q + h - 30), (p + l // 4, q + h // 2))])
    ok("con gli angoli tondi", not simile(i.getpixel((p + 1, q + 1)), VERDE), i.getpixel((p + 1, q + 1)))
    ok("la tastiera e' gia' sua", x["davanti"] == x["fuoco"] == "1" or u.GetForegroundWindow() not in (casa, sua), x)
    finto.chiedi("come"); time.sleep(2); x = finto.chiedi("come"); hz = u.GetDpiForSystem() and ctypes.windll.gdi32.GetDeviceCaps(V(u.GetDC(None)), 116)
    ok("fluido", float(x["quadri"]) > 55, (x["quadri"], x["lungo"], hz)); print(f"     {x['quadri']} fotogrammi al secondo, schermo a {hz} Hz")

    storti, tempi = [], []
    for n in range(80):
        t = time.time(); u.SetWindowPos(V(casa), None, 200 + n * 5, 120 + n * 2, 0, 0, 0x15); tempi.append((time.time() - t) * 1000); (a, b, _, _), (c1, d, _, _) = rett(casa), rett(sua)
        if (c1 - a, d - b) != (p, q): storti.append((n, c1 - a, d - b))
        time.sleep(0.008)
    ok("spostando THE CHAT le due finestre vanno insieme, sempre", not storti, storti[:5]); print(f"     un passo: {sum(tempi) / 80:.1f} ms, al massimo {max(tempi):.1f}")
    for l, h in ((1500, 900), (1000, 640), (1280, 760)): u.SetWindowPos(V(casa), None, 0, 0, l, h, 0x16); time.sleep(0.25); ok(f"ridimensionata a {l}x{h}", al_posto(sua) and finto.chiedi("come")["contenuto"] == "{2}x{3}".format(*rett(sua)), (dis(), rett(sua)))
    finto.fai("allarga"); aspetta("il tasto «allarga» di Discord allarga THE CHAT", lambda: u.IsZoomed(V(casa)) and al_posto(sua)); foto("4-allargata", casa); finto.fai("allarga"); aspetta("e la rimette com'era", lambda: not u.IsZoomed(V(casa)) and al_posto(sua))
    finto.fai("riduci"); aspetta("«riduci» riduce THE CHAT, e Discord sparisce con lei", lambda: u.IsIconic(V(casa)) and not si_vede(sua)); u.ShowWindow(V(casa), 9); aspetta("e torna con lei", lambda: not u.IsIconic(V(casa)) and si_vede(sua) and al_posto(sua))
    schermi = []; u.EnumDisplayMonitors(None, None, ctypes.WINFUNCTYPE(W.BOOL, V, V, ctypes.POINTER(W.RECT), V)(lambda m, d, r, _: schermi.append((r[0].left, r[0].top)) or True), None)
    for a, b in [s for s in schermi if s != (0, 0)]:
        u.SetWindowPos(V(casa), None, a + 60, b + 60, 0, 0, 0x15); time.sleep(0.5); x = finto.chiedi("come"); ok(f"sull'altro schermo ({a},{b}), ingrandito al {int(x['dpi']) * 100 // 96}%", al_posto(sua) and int(x["dpi"]) == u.GetDpiForWindow(V(casa)), (x, dis(), rett(sua)))
    u.SetWindowPos(V(casa), None, 200, 120, 1280, 760, 0x14); time.sleep(0.4)
    chat.fai("vista:chat"); aspetta("guardando le chat Discord non si vede", lambda: not si_vede(sua)); ok("ma resta acceso", vivo(pid)); ok("e la tastiera torna a THE CHAT", u.GetForegroundWindow() != sua)
    chat.fai("vista:discord"); aspetta("tornando c'e' subito", lambda: si_vede(sua) and al_posto(sua), 1)
    finto.fai("bollino:3"); aspetta("i non letti sul pulsante", lambda: dis()["non-letti"] == "3"); foto("5-non-letti", casa); finto.fai("bollino:0"); aspetta("e via", lambda: dis()["non-letti"] == "0")
    chat.fai("vista:chat"); time.sleep(0.2); finto.fai("chiamato"); aspetta("se Discord chiede di farsi vedere, ci si va", lambda: dis()["vista"] == "discord" and si_vede(sua))
    finto.fai("pieno"); aspetta("un video a schermo intero lo riempie", lambda: dis()["pieno"] == "1" and rett(sua)[2] == u.GetSystemMetrics(0) and regione(sua)[0] == 0); finto.fai("torna"); aspetta("e torna nel riquadro", lambda: dis()["pieno"] == "0" and al_posto(sua) and regione(sua)[0] != 0)
    finto.fai("pieno"); aspetta("ancora a schermo intero", lambda: dis()["pieno"] == "1"); chat.fai("vista:chat"); aspetta("da li', guardando le chat, sparisce", lambda: not si_vede(sua)); chat.fai("vista:discord"); aspetta("e torna", lambda: si_vede(sua)); finto.fai("torna"); aspetta("nel riquadro", lambda: dis()["pieno"] == "0" and al_posto(sua))
    qui = W.POINT(); u.GetCursorPos(ctypes.byref(qui)); x0, y0, l, _ = rett(sua); a = rett(casa); px, py = x0 + l // 2, y0 + 12; u.SetCursorPos(px, py); time.sleep(0.15); u.WindowFromPoint.restype = ctypes.c_void_p; u.WindowFromPoint.argtypes = [W.POINT]
    if u.WindowFromPoint(W.POINT(px, py)) == sua:
        u.mouse_event(2, 0, 0, 0, 0); time.sleep(0.15)
        for n in range(12): u.SetCursorPos(px + n * 8, py + n * 4); time.sleep(0.02)
        u.mouse_event(4, 0, 0, 0, 0); time.sleep(0.25); b = rett(casa); ok("trascinando la barra di Discord si sposta THE CHAT", b[:2] != a[:2] and b[2:] == a[2:] and al_posto(sua), (a, b)); u.SetCursorPos(px + 300, py + 200); time.sleep(0.2); ok("e lasciandola si ferma", rett(casa) == b)
    else: ok("il puntatore arriva sulla barra di Discord", False, u.WindowFromPoint(W.POINT(px, py)))
    u.SetCursorPos(qui.x, qui.y); u.SetWindowPos(V(casa), None, 200, 120, 1280, 760, 0x14); time.sleep(0.3)
    finto.fai("minimo:1300x700"); u.SetWindowPos(V(casa), None, 0, 0, 1281, 761, 0x16); aspetta("gli serve piu' posto: THE CHAT si allarga", lambda: rett(casa)[2] * 96 // u.GetDpiForWindow(V(casa)) > 1500 and al_posto(sua)); finto.fai("minimo:400x300")
    time.sleep(0.3); finto.fai("blocca:2500"); time.sleep(0.2); passi = []
    for n in range(6): t = time.time(); u.SetWindowPos(V(casa), None, 220 + n * 10, 130, 0, 0, 0x4015); passi.append(risponde(casa)[1]); time.sleep(0.05)
    t = time.time(); chat.fai("vista:chat", "vista:discord"); dis(); u.SetForegroundWindow(V(casa)); passi.append((time.time() - t) * 1000)
    ok("Discord bloccato non blocca THE CHAT", max(passi) < 300, passi); aspetta("e quando si riprende torna al suo posto", lambda: al_posto(sua) and finto.chiedi("come"), 6)
    finto.fai("collegamento"); aspetta("un collegamento apre un altro programma", lambda: any(x.startswith("APERTO") for x in finto.detti)); altro = int(next(x for x in finto.detti if x.startswith("APERTO")).split()[1])
    finto.fai("chiudi"); t = time.time(); aspetta("la X di Discord chiude THE CHAT", lambda: chat.p.poll() is not None, 15); print(f"     {time.time() - t:.1f} s")
    ok("e Discord finisce come si deve", "FINITO BENE" in finto.detti, finto.detti[-3:]); ok("senza lasciare niente", not vivo(pid)); ok("il programma aperto dal collegamento resta", vivo(altro)); subprocess.run(["taskkill", "/F", "/PID", str(altro)], capture_output=True)

    # chiusa mentre Discord sta ancora arrivando
    chat = Chat(THECHAT_FINTO_LENTO="2500"); chat.fai("vista:discord"); aspetta("Discord sta arrivando", lambda: dis()["pid"] != "0"); pid = int(dis()["pid"]); time.sleep(0.4); u.PostMessageW(V(chat.f), 0x10, None, None); time.sleep(0.8)
    ok("chiudendo adesso lo si aspetta, non lo si uccide", chat.p.poll() is None and vivo(pid)); aspetta("e intanto se ne puo' aprire un'altra", lambda: vivo(pid) and u.GetWindowTextLengthW(V(chat.f)) == 0, 3); aspetta("poi finisce tutto", lambda: chat.p.poll() is not None and not vivo(pid), 12)

    # col tema: server e canali nella barra laterale
    chat = Chat(THECHAT_DISCORD_VESTITO="1"); casa = chat.f; u.SetWindowPos(V(casa), None, 200, 120, 0, 0, 0x15); chat.fai("vista:discord"); finto = Finto(); aspetta("l'avviso non torna: si apre", stato(0), 15); time.sleep(0.7)
    pid = int(dis()["pid"]); sua = quale(pid); ok("col tema: dalla barra laterale in poi", al_posto(sua) and dis()["vestito"] == "1" and rett(sua)[0] - rett(casa)[0] < 30, (dis(), rett(sua), rett(casa)))
    c, r, dentro = regione(sua); l, h = rett(sua)[2:]; kk = u.GetDpiForWindow(V(casa)) / 96; z = lambda x, y: dentro(int(x * kk), int(y * kk))
    ok("si vedono barra e riquadro, non cio' che sta sopra la barra", c == 3 and z(50, 200) and z(326, 200) and z(500, 20) and not z(50, 20), (c, r)); foto("6-vestito", casa)
    for n in (1, 2, 3):
        finto.fai("foto"); aspetta(f"foto aperta ({n}): la finestra e' tutta sua", lambda: dis()["foto"] == "1" and regione(sua)[2](50, 20)); n == 1 and foto("7-foto", casa)
        finto.fai("tasto"); time.sleep(0.9); ok(f"un tasto qualunque non la chiude ({n})", dis()["foto"] == "1"); finto.fai("via-foto"); aspetta(f"chiusa ({n}): tutto come prima", lambda: dis()["foto"] == "0" and not regione(sua)[2](50, 20) and al_posto(sua))
    chat.p.kill(); aspetta("THE CHAT uccisa di colpo: Discord non resta acceso", lambda: not vivo(pid), 12)

    # gia' aperto per conto suo
    solo = subprocess.Popen([str(c_exe := LOCALI / "DiscordPhoenix/DiscordDevelopment.exe")], env={**AMB}); time.sleep(1)
    chat = Chat(); chat.fai("vista:discord"); aspetta("gia' aperto da solo: lo dice, e non ne apre un altro", stato(5)); foto("8-gia-aperto", chat.f); ok("quello resta com'e'", solo.poll() is None and not u.GetWindow(V(quale(solo.pid)), 4))
    solo.kill(); solo.wait(); aspetta("chiuso quello, si apre qui", stato(0), 15); finto = Finto(); pid = int(dis()["pid"])
    finto.fai("esci"); aspetta("se Discord finisce da se' lo dice, e non si riapre", stato(3)); time.sleep(1.5); ok("resta chiuso", stato(3)()); foto("9-chiuso", chat.f); chat.fai("discord-fai:0"); aspetta("il tasto lo riapre", stato(0), 15)
    pid = int(dis()["pid"]); chat.p.stdin.close(); aspetta("chiudendo THE CHAT finisce tutto", lambda: chat.p.poll() is not None and not vivo(pid), 15)

try: giro()
finally:
    for x in subprocess.run(["powershell", "-NoProfile", "-Command", f"Get-Process | Where-Object {{ $_.Path -like '{LOCALI}*' -or $_.Path -like '{EXE}*' }} | ForEach-Object Id"], capture_output=True, text=True).stdout.split(): subprocess.run(["taskkill", "/F", "/PID", x], capture_output=True)
    time.sleep(0.5)
    if not male: shutil.rmtree(T, ignore_errors=True)
print(f"\n{len(male)} errori, tracce in {T}" if male else "\ntutto OK")
sys.exit(bool(male))
