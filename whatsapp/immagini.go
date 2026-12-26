package main

import (
	"image"
	"image/color"
)

// Un'immagine con la trasparenza stesa sul bianco.
type suBianco struct{ image.Image }

func (s suBianco) ColorModel() color.Model { return color.RGBAModel }
func (s suBianco) At(x, y int) color.Color {
	r, g, b, a := s.Image.At(x, y).RGBA() // gia' moltiplicati per la trasparenza
	k := 0xffff - a
	return color.RGBA{uint8((r + k) >> 8), uint8((g + k) >> 8), uint8((b + k) >> 8), 255}
}

// La media dei punti di ogni riquadro: basta per una miniatura.
func rimpicciolita(i image.Image, lato int) image.Image {
	b := i.Bounds()
	l, h := b.Dx(), b.Dy()
	m := max(l, h, 1)
	if m <= lato {
		return i
	}
	nl, nh := max(l*lato/m, 1), max(h*lato/m, 1)
	f := image.NewRGBA(image.Rect(0, 0, nl, nh))
	for y := range nh {
		for x := range nl {
			var r, g, bl, n uint32
			for k := range 16 {
				c := color.RGBAModel.Convert(i.At(b.Min.X+(x*4+k%4)*l/(nl*4), b.Min.Y+(y*4+k/4)*h/(nh*4))).(color.RGBA)
				r, g, bl, n = r+uint32(c.R), g+uint32(c.G), bl+uint32(c.B), n+1
			}
			f.SetRGBA(x, y, color.RGBA{uint8(r / n), uint8(g / n), uint8(bl / n), 255})
		}
	}
	return f
}
