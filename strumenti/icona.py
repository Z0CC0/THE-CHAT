"""DISEGNA L'ICONA: due nuvolette, una per servizio, nel riquadro nero col bordo bianco. Le stesse nuvolette sono
`IconaNuvolette` in ui/icone.slint.   python strumenti/icona.py          quella di Windows
                                           python3 strumenti/icona.py mac     quella del Mac, macos/icona.icns"""
import pathlib, subprocess, sys, tempfile
from PIL import Image, ImageDraw

DOVE = pathlib.Path(__file__).resolve().parent.parent / "ui/immagini"
ROSSO, NERO, BIANCO = (255, 31, 31, 255), (0, 0, 0, 255), (255, 255, 255, 255)


def icona(lato, mac=False):
    L = 4096 if mac else 1024; px = L / lato   # un punto vero, alla misura finale
    im = Image.new("RGBA", (L, L), (0, 0, 0, 0)); d = ImageDraw.Draw(im)
    if mac:   # il riquadro delle icone di macOS: 824 punti su 1024. Fuori misura, il sistema la metterebbe in un riquadro suo
        m, raggio, bordo, k = 400, 742, round(max(100, px)), {16: 88, 32: 84}.get(lato, 76)
    else:
        m, raggio, bordo = 40 if lato > 48 else 0, 184, round(max(30, px))
        k = {16: 27, 24: 26, 32: 25, 48: 25}.get(lato, 23)   # il disegno e' su 27,4 punti
    d.rounded_rectangle((m, m, L - 1 - m, L - 1 - m), raggio, NERO, BIANCO, bordo)
    P = lambda x, y: (L / 2 + (x - 13.7) * k, L / 2 + (y - 13.7) * k)

    def nuvoletta(cx, cy, coda, colore, g=0):
        def tondo(x, y, r): (a, b), (e, f) = P(x - r, y - r), P(x + r, y + r); d.ellipse((a, b, e, f), colore)
        tondo(cx, cy, 9.5 + g); d.polygon([P(*p) for p in coda], colore)
        for p, q in zip(coda, coda[1:] + coda[:1]): d.line((P(*p), P(*q)), colore, round((1 + 2 * g) * k)); tondo(*p, .5 + g)

    nuvoletta(17, 10, [(26.4, 19.4), (24.9, 14.3), (21.3, 17.9)], ROSSO)
    bianca = (10.4, 17.2, [(1, 26.6), (2.5, 21.5), (6.1, 25.1)])
    nuvoletta(*bianca, NERO, 1.3); nuvoletta(*bianca, BIANCO)
    if lato > 24:   # piu' piccoli, i puntini si impastano
        for x in (6.2, 10.4, 14.6): (a, b), (e, f) = P(x - 1.5, 15.7), P(x + 1.5, 18.7); d.ellipse((a, b, e, f), ROSSO)
    return im.resize((lato, lato), Image.LANCZOS)


if "mac" in sys.argv[1:]:   # ogni misura disegnata da capo, fino a 1024
    with tempfile.TemporaryDirectory() as t:
        t = pathlib.Path(t, "icona.iconset"); t.mkdir()
        for x in (16, 32, 128, 256, 512): icona(x, True).save(t / f"icon_{x}x{x}.png"); icona(2 * x, True).save(t / f"icon_{x}x{x}@2x.png")
        subprocess.run(["iconutil", "-c", "icns", str(t), "-o", str(DOVE.parent.parent / "macos/icona.icns")], check=True)
    sys.exit()

lati = [16, 20, 24, 32, 40, 48, 64, 256]
v = [icona(x) for x in lati]
v[-1].save(DOVE / "icona.png")
v[-1].save(DOVE / "icona.ico", sizes=[(x, x) for x in lati], append_images=v[:-1])
