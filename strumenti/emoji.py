"""L'ELENCO DELLE EMOJI, `src/emoji.txt`: una per riga, col nome e le parole con cui si cerca, in italiano.
   python strumenti/emoji.py <cartella con test.txt, it.json, itd.json>
   test.txt: unicode.org/Public/emoji/latest/emoji-test.txt; it.json e itd.json: annotations.json italiani di cldr-annotations-full e
   cldr-annotations-derived-full (github.com/unicode-org/cldr-json). Restano solo quelle che il carattere di Windows disegna come un segno solo."""
import json, pathlib, sys
import uharfbuzz as hb                     # pip install uharfbuzz

C = pathlib.Path(sys.argv[1]); NOMI = {"Smileys & Emotion": "Faccine", "People & Body": "Persone", "Animals & Nature": "Animali e natura", "Food & Drink": "Cibo", "Travel & Places": "Viaggi e luoghi", "Activities": "Attività", "Objects": "Oggetti", "Symbols": "Simboli", "Flags": "Bandiere"}
note = {**json.loads((C / "it.json").read_text("utf-8"))["annotations"]["annotations"], **json.loads((C / "itd.json").read_text("utf-8"))["annotationsDerived"]["annotations"]}
carattere = hb.Font(hb.Face(hb.Blob.from_file_path("C:/Windows/Fonts/seguiemj.ttf")))
def si_disegna(e):
    b = hb.Buffer(); b.add_str(e); b.guess_segment_properties(); hb.shape(carattere, b)
    v = [i.codepoint for i, p in zip(b.glyph_infos, b.glyph_positions) if p.x_advance or i.codepoint == 0]
    return len(v) == 1 and v[0] != 0
righe, dentro, fuori = [], 0, 0
for r in (C / "test.txt").read_text("utf-8").splitlines():
    if r.startswith("# group: "): g = NOMI.get(r[9:]); righe += [f"# {g}"] if g else []
    if "; fully-qualified" not in r: continue
    e = "".join(chr(int(x, 16)) for x in r.split(";")[0].split())
    if any("\U0001f3fb" <= c <= "\U0001f3ff" for c in e): continue
    if not si_disegna(e): fuori += 1; continue
    n = note.get(e) or note.get(e.replace("\ufe0f", "")) or {}
    nome = (n.get("tts") or [r.split("# ")[1].split(" ", 2)[2]])[0]
    parole = sorted({p for x in n.get("default", []) for p in x.replace("|", " ").split()} - set(nome.split()))
    righe.append(f"{e}\t{nome}\t{' '.join(parole)}"); dentro += 1
(pathlib.Path(__file__).resolve().parent.parent / "src/emoji.txt").write_text("\n".join(righe) + "\n", "utf-8", newline="\n")
print(dentro, "emoji,", fuori, "che Windows non disegna")
