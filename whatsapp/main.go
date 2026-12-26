// IL PONTE VERSO WHATSAPP: un processo a parte, avviato e fermato dal motore di THE CHAT.
//
// Parla sull'ingresso e sull'uscita, un oggetto JSON per riga, lo stesso dialetto di TDLib (`@type`, `@extra`,
// `updateNewMessage`…): il motore usa cosi' un modello solo per tutti e due i servizi.
// La rete la fa whatsmeow, non ufficiale. Finisce quando il motore chiude l'ingresso.
package main

import (
	"bufio"
	"encoding/json"
	"os"
	"runtime"
	"runtime/debug"
	"strconv"
	"sync"
)

type O = map[string]any

var (
	uscita  = bufio.NewWriterSize(os.Stdout, 64<<10)
	uscitaM sync.Mutex
)

func scrivi(o O) {
	b, e := json.Marshal(o)
	if e != nil {
		return
	}
	uscitaM.Lock()
	defer uscitaM.Unlock()
	uscita.Write(b)
	uscita.WriteByte('\n')
	uscita.Flush()
}

// Guasto e' un rifiuto con il suo codice, come quelli di TDLib.
type Guasto struct {
	Codice int
	Testo  string
}

func (g Guasto) Error() string { return g.Testo }

func rispondi(r O, o O, e error) {
	x, c := r["@extra"]
	if !c {
		return
	}
	if e != nil {
		codice := 500
		if g, si := e.(Guasto); si {
			codice = g.Codice
		}
		o = O{"@type": "error", "code": codice, "message": e.Error()}
	} else if o == nil {
		o = O{"@type": "ok"}
	}
	o["@extra"] = x
	scrivi(o)
}

// I numeri delle richieste arrivano come json.Number (o testo, per gli int64 di TDLib).
func num(o O, k string) int64 {
	switch v := o[k].(type) {
	case json.Number:
		n, e := v.Int64()
		if e != nil {
			f, _ := v.Float64()
			return int64(f)
		}
		return n
	case string:
		n, _ := strconv.ParseInt(v, 10, 64)
		return n
	}
	return 0
}
func txt(o O, k string) string { s, _ := o[k].(string); return s }
func si(o O, k string) bool    { b, _ := o[k].(bool); return b }
func ogg(o O, k string) O      { x, _ := o[k].(O); return x }
func tipo(o O) string          { return txt(o, "@type") }
func lista(o O, k string) []any {
	v, _ := o[k].([]any)
	return v
}
func numeri(o O, k string) (f []int64) {
	for _, v := range lista(o, k) {
		if n, si := v.(json.Number); si {
			i, _ := n.Int64()
			f = append(f, i)
		}
	}
	return
}

func main() {
	// poca memoria a riposo vale piu' di qualche millisecondo
	debug.SetGCPercent(50)
	runtime.GOMAXPROCS(min(runtime.NumCPU(), 4))
	p := nuovo()
	p.accesso(O{"@type": "authorizationStateWaitTdlibParameters"})
	r := bufio.NewReaderSize(os.Stdin, 64<<10)
	for {
		riga, e := r.ReadBytes('\n')
		if len(riga) > 1 {
			var o O
			d := json.NewDecoder(bytesReader(riga))
			d.UseNumber()
			if d.Decode(&o) == nil {
				p.richiesta(o)
			}
		}
		if e != nil {
			break
		}
	}
	p.chiudi()
}
