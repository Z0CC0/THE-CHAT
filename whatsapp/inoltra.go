package main

// INOLTRARE: lo stesso contenuto a un'altra chat, senza cio' a cui rispondeva.

import (
	"context"
	"os"
	"time"

	"go.mau.fi/whatsmeow/proto/waE2E"
	"google.golang.org/protobuf/proto"
)

var inoltrabile = map[string]bool{"testo": true, "foto": true, "video": true, "gif": true, "file": true, "audio": true, "vocale": true, "videomessaggio": true, "sticker": true, "posizione": true, "contatto": true}

// Fino a quando si riusa cio' che e' gia' sul server; dopo, il file si ricarica: WhatsApp potrebbe averlo buttato.
const fresco = 7 * 86400

func (p *Ponte) inoltra(o O) (O, error) {
	p.mu.Lock()
	defer p.mu.Unlock()
	if !p.pronto {
		return nil, Guasto{401, "WhatsApp non è collegato: si entra dalla finestra"}
	}
	c, ids := p.chat[num(o, "chat_id")], numeri(o, "message_ids")
	if c == nil || len(ids) != 1 {
		return nil, Guasto{404, "la chat non c'è"}
	}
	q := p.messaggio(num(o, "from_chat_id"), ids[0])
	if q == nil {
		return nil, Guasto{404, "il messaggio non c'è"}
	}
	var crudo []byte
	x := &waE2E.Message{}
	p.una("select crudo from messaggio where chat=? and id=?", []any{q.Chat, q.ID}, &crudo)
	if !inoltrabile[q.Tipo] || len(crudo) == 0 || proto.Unmarshal(crudo, x) != nil {
		return nil, Guasto{400, "questo messaggio non si può inoltrare"}
	}
	x = nudo(x)
	m := &Msg{Chat: c.ID, WID: p.cli.GenerateMessageID(), Autore: p.io, Indirizzo: p.cli.Store.GetJID().ToNonAD().String(), Mio: true, Data: time.Now().Unix(), Tipo: q.Tipo, Testo: q.Testo, Mini: q.Mini, Stato: 1}
	if c.Effimeri > 0 {
		m.Scade = m.Data + c.Effimeri
	}
	if q.Modificato > 0 {
		riscrivi(x, q.Testo)
	}
	if !contesto(x, uint32(c.Effimeri)) {
		return nil, Guasto{400, "questo messaggio non si può inoltrare"}
	}
	var f, suo *File
	if q.File != 0 {
		if suo = p.file(q.File); suo == nil {
			return nil, Guasto{404, "il file non c'è più"}
		}
		n := *suo
		f = &n
		f.ID, f.Chat, f.WID = 0, c.ID, m.WID
		if dentro(p.file_, f.Percorso) {
			f.Percorso = "" // e' del messaggio di prima: la copia si scarica da se'
		}
		p.salvaFile(f)
		m.File = f.ID
	}
	m.ID = p.nuovoId(c.ID, m.Data)
	m.Crudo = citabile(x)
	p.scriviMsg(m)
	c.Ultimo, c.LettiMe = m.Data, max(c.LettiMe, m.ID)
	p.conta(c)
	p.salva(c)
	p.mostraUltimo(c)
	p.mostraLetti(c)
	vecchio := q.Data < time.Now().Unix()-fresco
	p.invii <- func() {
		p.spedisci(c, m, f, func() (*waE2E.Message, error) {
			if f != nil && vecchio {
				if e := p.ricarica(suo, f); e != nil {
					return nil, e
				}
				rimanda(x, f)
			}
			return x, nil
		})
	}
	return p.formaMsgs([]*Msg{m}), nil
}

// ricarica porta sul server una copia nuova di un file vecchio, scaricandolo prima se sul PC non c'e'.
func (p *Ponte) ricarica(suo, nuovo *File) error {
	dove := suo.Percorso
	if _, e := os.Stat(dove); dove == "" || e != nil {
		t, e := p.scarica(suo.ID)
		if e != nil {
			return e
		}
		if t != nil {
			<-t.finito
			if t.esito != nil {
				return t.esito
			}
		}
		p.mu.Lock()
		ora := p.file(suo.ID)
		p.mu.Unlock()
		if ora == nil || ora.Percorso == "" {
			return Guasto{404, "il file non c'è più"}
		}
		dove = ora.Percorso
	}
	ctx, basta := context.WithTimeout(sfondo, 10*time.Minute)
	defer basta()
	return p.carica(ctx, nuovo, nil, dove)
}

// nudo toglie gli involucri: scadenza, didascalia di un documento, modifica.
func nudo(m *waE2E.Message) *waE2E.Message {
	for {
		var d *waE2E.Message
		switch {
		case m.EphemeralMessage != nil:
			d = m.EphemeralMessage.GetMessage()
		case m.DocumentWithCaptionMessage != nil:
			d = m.DocumentWithCaptionMessage.GetMessage()
		case m.EditedMessage != nil:
			if d = m.EditedMessage.GetMessage().GetProtocolMessage().GetEditedMessage(); d == nil {
				d = m.EditedMessage.GetMessage()
			}
		}
		if d == nil {
			return m
		}
		m = d
	}
}

// riscrivi mette il testo dopo la modifica.
func riscrivi(x *waE2E.Message, t string) {
	switch {
	case x.Conversation != nil:
		x.Conversation = &t
	case x.ExtendedTextMessage != nil:
		x.ExtendedTextMessage.Text = &t
	case x.ImageMessage != nil:
		x.ImageMessage.Caption = &t
	case x.VideoMessage != nil:
		x.VideoMessage.Caption = &t
	case x.DocumentMessage != nil:
		x.DocumentMessage.Caption = &t
	}
}

// contesto segna il messaggio come inoltrato, e ne toglie la risposta e le menzioni. Falso se il genere non si inoltra.
func contesto(x *waE2E.Message, scade uint32) bool {
	x.MessageContextInfo = nil
	if x.Conversation != nil {
		x.ExtendedTextMessage, x.Conversation = &waE2E.ExtendedTextMessage{Text: x.Conversation}, nil
	}
	var dove **waE2E.ContextInfo
	switch {
	case x.ExtendedTextMessage != nil:
		dove = &x.ExtendedTextMessage.ContextInfo
	case x.ImageMessage != nil:
		dove = &x.ImageMessage.ContextInfo
	case x.VideoMessage != nil:
		dove = &x.VideoMessage.ContextInfo
	case x.PtvMessage != nil:
		dove = &x.PtvMessage.ContextInfo
	case x.AudioMessage != nil:
		dove = &x.AudioMessage.ContextInfo
	case x.DocumentMessage != nil:
		dove = &x.DocumentMessage.ContextInfo
	case x.StickerMessage != nil:
		dove = &x.StickerMessage.ContextInfo
	case x.LottieStickerMessage.GetMessage().GetStickerMessage() != nil:
		dove = &x.LottieStickerMessage.Message.StickerMessage.ContextInfo
	case x.LocationMessage != nil:
		dove = &x.LocationMessage.ContextInfo
	case x.ContactMessage != nil:
		dove = &x.ContactMessage.ContextInfo
	case x.ContactsArrayMessage != nil:
		dove = &x.ContactsArrayMessage.ContextInfo
	default:
		return false
	}
	n := &waE2E.ContextInfo{IsForwarded: new(true), ForwardingScore: new((*dove).GetForwardingScore() + 1)}
	if scade > 0 {
		n.Expiration = &scade
	}
	*dove = n
	return true
}

// rimanda mette nel messaggio l'indirizzo e le chiavi del file ricaricato.
func rimanda(x *waE2E.Message, f *File) {
	url, n := "https://mmg.whatsapp.net"+f.Via, uint64(f.Byte)
	if m := x.ImageMessage; m != nil {
		m.URL, m.DirectPath, m.MediaKey, m.FileSHA256, m.FileEncSHA256, m.FileLength, m.MediaKeyTimestamp = &url, &f.Via, f.Chiave, f.Sha, f.ShaCifra, &n, nil
	}
	for _, m := range []*waE2E.VideoMessage{x.VideoMessage, x.PtvMessage} {
		if m != nil {
			m.URL, m.DirectPath, m.MediaKey, m.FileSHA256, m.FileEncSHA256, m.FileLength, m.MediaKeyTimestamp, m.StreamingSidecar = &url, &f.Via, f.Chiave, f.Sha, f.ShaCifra, &n, nil, nil
		}
	}
	if m := x.AudioMessage; m != nil {
		m.URL, m.DirectPath, m.MediaKey, m.FileSHA256, m.FileEncSHA256, m.FileLength, m.MediaKeyTimestamp, m.StreamingSidecar = &url, &f.Via, f.Chiave, f.Sha, f.ShaCifra, &n, nil, nil
	}
	for _, m := range []*waE2E.StickerMessage{x.StickerMessage, x.LottieStickerMessage.GetMessage().GetStickerMessage()} {
		if m != nil {
			m.URL, m.DirectPath, m.MediaKey, m.FileSHA256, m.FileEncSHA256, m.FileLength, m.MediaKeyTimestamp = &url, &f.Via, f.Chiave, f.Sha, f.ShaCifra, &n, nil
		}
	}
	if m := x.DocumentMessage; m != nil {
		m.URL, m.DirectPath, m.MediaKey, m.FileSHA256, m.FileEncSHA256, m.FileLength, m.MediaKeyTimestamp = &url, &f.Via, f.Chiave, f.Sha, f.ShaCifra, &n, nil
	}
}

// ---- gli sticker

// unoSticker: il messaggio da mandare con uno sticker gia' visto, preso da dove lo si e' visto.
func (p *Ponte) unoSticker(id int64) (x *waE2E.Message, suo *File, data int64, e error) {
	manca := Guasto{404, "lo sticker non c'è più"}
	if suo = p.file(id); suo == nil || suo.Genere != "sticker" {
		return nil, nil, 0, manca
	}
	if suo.Chat == 0 {
		return daiMiei(suo), suo, 0, nil // vecchio: si ricarica sempre
	}
	var crudo []byte
	x = &waE2E.Message{}
	if !p.una("select crudo,data from messaggio where chat=? and file=?", []any{suo.Chat, id}, &crudo, &data) || len(crudo) == 0 || proto.Unmarshal(crudo, x) != nil {
		return nil, nil, 0, manca
	}
	x = nudo(x)
	if x.StickerMessage == nil && x.LottieStickerMessage.GetMessage().GetStickerMessage() == nil {
		return nil, nil, 0, manca
	}
	x.MessageContextInfo = nil
	return x, suo, data, nil
}

// vecchiSticker: quelli arrivati quando si tenevano solo come parola. Una volta sola.
func (p *Ponte) vecchiSticker() {
	var fatto string
	if p.una("select valore from scelta where nome='sticker'", nil, &fatto) {
		return
	}
	r, e := p.db.QueryContext(sfondo, "select chat,id,wid,crudo from messaggio where tipo='sticker' and file=0 and length(crudo)>0")
	if e != nil {
		return
	}
	type uno struct {
		chat, id int64
		wid      string
		crudo    []byte
	}
	var v []uno
	for r.Next() {
		var u uno
		if r.Scan(&u.chat, &u.id, &u.wid, &u.crudo) == nil {
			v = append(v, u)
		}
	}
	r.Close()
	p.insieme(func() {
		for _, u := range v {
			x := &waE2E.Message{}
			if proto.Unmarshal(u.crudo, x) != nil {
				continue
			}
			if s := estrai(x); s != nil && s.tipo == "sticker" && s.file != nil {
				s.file.Chat, s.file.WID = u.chat, u.wid
				p.salvaFile(s.file)
				p.fai("update messaggio set file=? where chat=? and id=?", s.file.ID, u.chat, u.id)
			}
		}
		p.fai("insert or replace into scelta values('sticker','1')")
	})
}
