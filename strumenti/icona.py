"""DISEGNA L'ICONA: due nuvolette, una per servizio, nel riquadro nero col bordo bianco. Le stesse nuvolette sono
`IconaNuvolette` in ui/icone.slint.   python strumenti/icona.py"""
import pathlib
from PIL import Image, ImageDraw

DOVE = pathlib.Path(__file__).resolve().parent.parent / "ui/immagini"
ROSSO, NERO, BIANCO = (255, 31, 31, 255), (0, 0, 0, 255), (255, 255, 255, 255)


def icona(lato):
    L = 1024; px = L / lato   # un punto vero, alla misura finale
    im = Image.new("RGBA", (L, L), (0, 0, 0, 0)); d = ImageDraw.Draw(im)
    m = 40 if lato > 48 else 0
    d.rounded_rectangle((m, m, L - 1 - m, L - 1 - m), 184, NERO, BIANCO, round(max(30, px)))
    k = {16: 27, 24: 26, 32: 25, 48: 25}.get(lato, 23)   # il disegno e' su 27,4 punti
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


lati = [16, 20, 24, 32, 40, 48, 64, 256]
v = [icona(x) for x in lati]
v[-1].save(DOVE / "icona.png")
v[-1].save(DOVE / "icona.ico", sizes=[(x, x) for x in lati], append_images=v[:-1])
