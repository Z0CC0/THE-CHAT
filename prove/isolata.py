"""Una stazione di Windows a parte per le prove che usano gli appunti: quelli della persona non si toccano."""
import ctypes, subprocess, sys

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
