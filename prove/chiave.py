"""Le chiavi del motore (`src/chiave.rs`), per le prove che fanno la parte della finestra (`testata`) o del terminale. Si rileggono a ogni
richiesta: cambiano a ogni accensione. Una prova che non le porta e' un programma qualunque: lo prova prove/porta.py."""
import json, pathlib, sys

FINESTRA, TERMINALE = ("finestra.key", "X-Thechat-Finestra"), (".engine.key", "X-Engine-Key")

def chiave(dati, quale=FINESTRA):
    b = (pathlib.Path(dati) / quale[0]).read_bytes()
    if sys.platform != "win32": return b.decode()
    import ctypes
    class Blocco(ctypes.Structure): _fields_ = [("quanti", ctypes.c_uint32), ("dati", ctypes.c_void_p)]
    dentro, esce = Blocco(len(b), ctypes.cast(ctypes.c_char_p(b), ctypes.c_void_p)), Blocco()
    assert ctypes.WinDLL("crypt32").CryptUnprotectData(ctypes.byref(dentro), None, None, None, None, 1, ctypes.byref(esce)), f"Windows non apre {quale[0]}"
    t = ctypes.string_at(esce.dati, esce.quanti); ctypes.WinDLL("kernel32").LocalFree(ctypes.c_void_p(esce.dati)); return json.loads(t)["chiave"]

def testata(dati, quale=FINESTRA): return {quale[1]: chiave(dati, quale)}
