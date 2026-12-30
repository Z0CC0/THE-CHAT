"""GLI ELENCHI DELLE EMOJI, `lingue/emoji-en.txt` e `lingue/emoji-it.txt`: una per riga, col nome e le parole con cui si cerca.
   python strumenti/emoji.py <cartella con test.txt, en.json, end.json, it.json, itd.json>
   test.txt: unicode.org/Public/emoji/latest/emoji-test.txt; gli altri: annotations.json, inglesi e italiani, di cldr-annotations-full (en, it)
   e cldr-annotations-derived-full (end, itd), da github.com/unicode-org/cldr-json. Restano solo quelle che il carattere di Windows disegna
   come un segno solo; con `--tieni` le stesse che ci sono gia'."""
import json, pathlib, sys

C = pathlib.Path(sys.argv[1]); L = pathlib.Path(__file__).resolve().parent.parent / "lingue"
GRUPPI = {"Smileys & Emotion": ("Smileys", "Faccine"), "People & Body": ("People", "Persone"), "Animals & Nature": ("Animals and nature", "Animali e natura"), "Food & Drink": ("Food", "Cibo"), "Travel & Places": ("Travel and places", "Viaggi e luoghi"), "Activities": ("Activities", "Attività"), "Objects": ("Objects", "Oggetti"), "Symbols": ("Symbols", "Simboli"), "Flags": ("Flags", "Bandiere")}
if "--tieni" in sys.argv:
    vecchie = {r.split("\t")[0] for r in (L / "emoji-it.txt").read_text("utf-8").splitlines()}
    def si_disegna(e): return e in vecchie
else:
    import uharfbuzz as hb                 # pip install uharfbuzz
    carattere = hb.Font(hb.Face(hb.Blob.from_file_path("C:/Windows/Fonts/seguiemj.ttf")))
    def si_disegna(e):
        b = hb.Buffer(); b.add_str(e); b.guess_segment_properties(); hb.shape(carattere, b)
        v = [i.codepoint for i, p in zip(b.glyph_infos, b.glyph_positions) if p.x_advance or i.codepoint == 0]
        return len(v) == 1 and v[0] != 0
for quale, lingua in enumerate(("en", "it")):
    note = {**json.loads((C / f"{lingua}.json").read_text("utf-8"))["annotations"]["annotations"], **json.loads((C / f"{lingua}d.json").read_text("utf-8"))["annotationsDerived"]["annotations"]}
    righe, dentro, fuori = [], 0, 0
    for r in (C / "test.txt").read_text("utf-8").splitlines():
        if r.startswith("# group: "): g = GRUPPI.get(r[9:]); righe += [f"# {g[quale]}"] if g else []
        if "; fully-qualified" not in r: continue
        e = "".join(chr(int(x, 16)) for x in r.split(";")[0].split())
        if any("\U0001f3fb" <= c <= "\U0001f3ff" for c in e): continue
        if not si_disegna(e): fuori += 1; continue
        n = note.get(e) or note.get(e.replace("\ufe0f", "")) or {}
        nome = (n.get("tts") or [r.split("# ")[1].split(" ", 2)[2]])[0]
        parole = sorted({p for x in n.get("default", []) for p in x.replace("|", " ").split()} - set(nome.split()))
        righe.append(f"{e}\t{nome}\t{' '.join(parole)}"); dentro += 1
    (L / f"emoji-{lingua}.txt").write_text("\n".join(righe) + "\n", "utf-8", newline="\n")
    print(lingua, dentro, "emoji,", fuori, "che Windows non disegna")
