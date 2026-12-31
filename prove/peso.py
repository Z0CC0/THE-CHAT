"""QUANTO PESA, da ferma e in uso, coi servizi finti: sempre la stessa scena, per confrontare due versioni. Niente rete, niente account.
   python prove/peso.py [cartella]      serve `sh strumenti/costruisci.sh finta` e il Telegram finto. Circa un minuto e mezzo, da lanciare da sola.
   La finestra si apre davvero. Su Windows sta su un altro desktop, e sullo schermo non si vede; sul Mac si vede, sopra le altre, e i clic la
   attraversano: coperta o fuori dallo schermo macOS non la farebbe disegnare, e i numeri sarebbero falsi. Con una cartella ne salva
   tre foto, per vedere che scorra: i numeri di quel giro non valgono.
   In uso: 30 secondi a scorrere una chat di 600 messaggi con 40 foto, poi quattro chat aperte e il pannello delle emoji."""
import ctypes, http.client, json, os, pathlib, re, shutil, subprocess, sys, tempfile, time
from chiave import testata

R = pathlib.Path(__file__).resolve().parent.parent
T = pathlib.Path(tempfile.mkdtemp(prefix="the-chat-peso-"))
MAC = sys.platform == "darwin"; E = "" if MAC else ".exe"; VOCE = f"THE CHAT prova {os.getpid()}"
PORTA, EXE = "8831", pathlib.Path(os.environ.get("THECHAT_ESEGUIBILI") or R / "target/release")
AMB = {**os.environ, "THECHAT_PORT": PORTA, "THECHAT_DATA": str(T / "data"), "THECHAT_TDJSON": str(R / "target/finta/debug" / ("libtdjson.dylib" if MAC else "tdjson.dll")), "THECHAT_WHATSAPP": str(R / f"target/finta/wa-finta{E}"), "THECHAT_PORTACHIAVI": VOCE,
       "THECHAT_WAFINTA_QR": "0.3", "THECHAT_WAFINTA_TANTI": "600", "THECHAT_AVVISI": str(T / "avvisi.jsonl")}
P = ctypes.c_void_p
if not MAC: u, k = ctypes.WinDLL("user32"), ctypes.WinDLL("kernel32"); u.CreateDesktopW.restype = k.OpenProcess.restype = P

def http_(via, corpo):
    c = http.client.HTTPConnection("127.0.0.1", int(PORTA), timeout=30)
    c.request("POST", via, json.dumps(corpo), {"Content-Type": "application/json", **testata(T / "data")}); r = json.loads(c.getresponse().read()); assert r.get("ok", True), r; return r
def comando(id, **p): return http_("/commands", {"id": id, "params": p, "finestra": True})

class Conti(ctypes.Structure): _fields_ = [("cb", ctypes.c_uint32), ("_", ctypes.c_uint32), ("_1", ctypes.c_size_t * 6), ("impegnata", ctypes.c_size_t), ("_2", ctypes.c_size_t * 2), ("sua", ctypes.c_size_t), ("_3", ctypes.c_size_t * 2)]
def leggi(pid):
    """Memoria impegnata e RAM solo sua, in MB, e secondi di processore. Sul Mac la memoria e' una: quella che conta Monitoraggio Attivita'."""
    if MAC:
        t = subprocess.run(["footprint", "-f", "bytes", "--noCategories", "-p", str(pid)], capture_output=True, text=True).stdout
        b = int(re.search(r"phys_footprint: (\d+)", t)[1]) / 2**20
        *ore, minuti, secondi = subprocess.run(["ps", "-o", "cputime=", "-p", str(pid)], capture_output=True, text=True).stdout.strip().split(":")
        return b, b, sum(int(x) for x in ore) * 3600 + int(minuti) * 60 + float(secondi)
    h = P(k.OpenProcess(0x1000, False, pid)); c = Conti(cb=ctypes.sizeof(Conti)); t = [ctypes.c_uint64() for _ in range(4)]
    assert k.K32GetProcessMemoryInfo(h, ctypes.byref(c), c.cb) and k.GetProcessTimes(h, *map(ctypes.byref, t)); k.CloseHandle(h)
    return c.impegnata / 2**20, c.sua / 2**20, (t[2].value + t[3].value) / 1e7
def video(pids):
    if MAC: return 0   # disegna il processore
    r = subprocess.run(["powershell", "-NoProfile", "-Command", "Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUProcessMemory | % { $_.Name + '|' + ($_.DedicatedUsage + $_.SharedUsage) }"], capture_output=True, text=True).stdout
    return sum(int(x.split("|")[1]) for x in r.splitlines() if any(x.startswith(f"pid_{p}_") for p in pids)) / 2**20
def scena(nome, pids, secondi):
    prima = {n: leggi(p) for n, p in pids.items()}; da = time.time(); alto = {n: 0 for n in pids}; tutto = 0
    while time.time() < da + secondi:
        ora = {n: leggi(p)[0] for n, p in pids.items()}; tutto = max(tutto, sum(ora.values())); alto = {n: max(alto[n], ora[n]) for n in pids}; time.sleep(0.25)
    dopo = {n: leggi(p) for n, p in pids.items()}; passati = time.time() - da
    print(f"{nome}: impegnata {sum(x[0] for x in dopo.values()):.1f} MB (al massimo {tutto:.1f}), solo sua {sum(x[1] for x in dopo.values()):.1f} MB, un core al {sum((dopo[n][2] - prima[n][2]) for n in pids) / passati * 100:.1f}%, scheda video {video(pids.values()):.1f} MB")
    for n in pids: print(f"   {n}: {dopo[n][0]:.1f} MB, al massimo {alto[n]:.1f}, un core al {(dopo[n][2] - prima[n][2]) / passati * 100:.1f}%")

def apri(gesti):
    if MAC: return subprocess.Popen([str(EXE / "the-chat"), "--gesti", gesti], env={**AMB, "THECHAT_PROVA_VISTA": "1", "THECHAT_PROVA_SCHERMO": "40,60"}, stderr=subprocess.DEVNULL)
    class Avvio(ctypes.Structure): _fields_ = [("cb", ctypes.c_uint32), ("_1", P), ("desktop", ctypes.c_wchar_p), ("_2", P), ("_3", ctypes.c_uint32 * 8), ("_4", ctypes.c_uint32), ("_5", P * 4)]
    class Nato(ctypes.Structure): _fields_ = [("processo", P), ("filo", P), ("pid", ctypes.c_uint32), ("_", ctypes.c_uint32)]
    nome = f"the-chat-peso-{os.getpid()}"; assert u.CreateDesktopW(nome, None, None, 0, 0x10000000, None)
    a, n = Avvio(desktop=nome), Nato(); a.cb = ctypes.sizeof(a); os.environ.update(AMB)
    assert k.CreateProcessW(None, ctypes.create_unicode_buffer(subprocess.list2cmdline([str(EXE / f"the-chat{E}"), "--gesti", gesti])), None, None, False, 0, None, None, ctypes.byref(a), ctypes.byref(n))
    return n

m = subprocess.Popen([str(EXE / f"thechat-engine{E}")], env=AMB, stdout=subprocess.PIPE, text=True); m.stdout.readline(); f = None
try:
    for passo in ({"passo": "api", "api_id": "2", "api_hash": "0a" * 16}, {"passo": "telefono", "valore": "+39000"}, {"passo": "codice", "valore": "12345"}, {"passo": "password", "valore": "segreta"}, {"passo": "qr"}):
        time.sleep(0.6); http_("/accesso", passo)
    time.sleep(4); comando("settings.cambia", resta_acceso=True); comando("chat.archivia", chat="Nadia Prova", archiviata=False); comando("chat.apri", chat="Nadia Prova")
    FERMA, USO = 20, 40                    # la scena in uso comincia dopo 10 + FERMA secondi
    g, ora = ["150:guarda:"] if MAC else ["100:mostra:", "150:guarda:"], (10 + FERMA) * 1000
    for i in range(300): g.append(f"{ora}:rotella:760,400,{260 if i < 230 else -260}"); ora += 100
    for y in (254, 313, 372, 254): g.append(f"{ora}:clic:150,{y}"); ora += 1200
    if sys.argv[1:]: g += [f"{(10 + FERMA) * 1000 - 300}:foto:{sys.argv[1]}/peso-1.png", f"{(10 + FERMA + 20) * 1000}:foto:{sys.argv[1]}/peso-2.png", f"{ora - 100}:foto:{sys.argv[1]}/peso-3.png"]
    g.append(f"{ora}:clic:1082,709"); ora += 600
    for _ in range(15): g.append(f"{ora}:rotella:900,500,-200"); ora += 100
    g += [f"{ora}:esc:", f"{(10 + FERMA + USO + 25) * 1000}:esci:"]
    f = apri(";".join(g)); time.sleep(10)
    ponte = subprocess.run(["pgrep", "-P", str(m.pid)] if MAC else ["powershell", "-NoProfile", "-Command", f"(Get-CimInstance Win32_Process -Filter 'ParentProcessId={m.pid}').ProcessId"], capture_output=True, text=True).stdout.split()
    pids = {"finestra": f.pid, "motore": m.pid, "ponte": int(ponte[0])}
    scena("da ferma", pids, FERMA - 2.5); scena("in uso", pids, USO); scena("di nuovo ferma", pids, 10)
finally:
    if f and MAC: f.kill(); f.wait()
    elif f: k.TerminateProcess(P(f.processo), 0)
    m.kill(); m.wait(); time.sleep(0.5); shutil.rmtree(T, ignore_errors=True)
    if MAC: subprocess.run(["security", "delete-generic-password", "-s", VOCE], capture_output=True)
