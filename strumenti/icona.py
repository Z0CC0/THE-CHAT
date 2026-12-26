"""DISEGNA L'ICONA: la nuvoletta rossa su fondo nero, la stessa di `IconaNuvoletta` in ui/icone.slint.   python strumenti/icona.py"""
import pathlib
from PIL import Image, ImageDraw

DOVE = pathlib.Path(__file__).resolve().parent.parent / "ui/immagini"
ROSSO, NERO = (255, 31, 31, 255), (0, 0, 0, 255)


def icona(lato):
    n = 8; L = lato * n
    im = Image.new("RGBA", (L, L), (0, 0, 0, 0)); d = ImageDraw.Draw(im)
    b = 0 if lato < 48 else L * 10 / 256
    d.rounded_rectangle((b, b, L - 1 - b, L - 1 - b), L * 46 / 256, NERO)
    k = L * (0.76 if lato < 48 else 0.62) / 19; ox, oy = L / 2 - 12.2 * k, L / 2 - 11.9 * k   # il disegno e' su 24 punti
    P = lambda x, y: (ox + x * k, oy + y * k)
    def tondo(x, y, r, c): (a, e), (f, g) = P(x - r, y - r), P(x + r, y + r); d.ellipse((a, e, f, g), c)
    tondo(12.4, 11.6, 9.5, ROSSO)
    coda = [(3, 21), (4.5, 15.9), (8.1, 19.5)]
    d.polygon([P(*p) for p in coda], ROSSO)
    for p, q in zip(coda, coda[1:] + coda[:1]): d.line((P(*p), P(*q)), ROSSO, round(k)); tondo(*p, .5, ROSSO)
    if lato > 24:   # piu' piccoli, i puntini si impastano
        for x in (8.2, 12.4, 16.6): tondo(x, 11.6, 1.35, NERO)
    return im.resize((lato, lato), Image.LANCZOS)


lati = [16, 24, 32, 48, 256]
v = [icona(x) for x in lati]
v[-1].save(DOVE / "icona.png")
v[-1].save(DOVE / "icona.ico", sizes=[(x, x) for x in lati], append_images=v[:-1])
