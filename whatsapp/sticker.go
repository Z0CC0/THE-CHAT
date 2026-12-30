package main

// GLI STICKER DELLA PERSONA: i preferiti, che stanno fra le impostazioni sincronizzate, e i recenti, che manda il telefono.
// I pacchetti installati restano sul telefono: WhatsApp non li dice ai dispositivi collegati.

import (
	"bytes"
	"context"
	"encoding/base64"
	"encoding/json"
	"io"
	"net/http"
	"net/url"
	"os"
	"slices"
	"strings"
	"time"

	"go.mau.fi/whatsmeow"
	"go.mau.fi/whatsmeow/appstate"
	"go.mau.fi/whatsmeow/proto/waE2E"
	"go.mau.fi/whatsmeow/proto/waHistorySync"
	"go.mau.fi/whatsmeow/proto/waMmsRetry"
	"go.mau.fi/whatsmeow/socket"
	"go.mau.fi/whatsmeow/types/events"
)

const tavolaSticker = `create table if not exists sticker(sha blob primary key, file integer not null, preferito integer not null, data integer not null) without rowid;`

// ciò che hanno in comune StickerMetadata e StickerAction
type descritto interface {
	GetFileEncSHA256() []byte
	GetMediaKey() []byte
	GetMimetype() string
	GetHeight() uint32
	GetWidth() uint32
	GetDirectPath() string
	GetFileLength() uint64
	GetIsLottie() bool
}

// imparaSticker ne segna uno: `preferito` e `data` valgono se maggiori di zero, se no resta cio' che si sapeva.
func (p *Ponte) imparaSticker(sha []byte, x descritto, preferito bool, data int64) {
	if len(sha) != 32 || len(x.GetMediaKey()) == 0 || x.GetDirectPath() == "" {
		return
	}
	if data > 1e12 {
		data /= 1000
	}
	var id, pref, prima int64
	f := &File{Genere: "sticker"}
	if p.una("select file,preferito,data from sticker where sha=?", []any{sha}, &id, &pref, &prima) {
		if v := p.file(id); v != nil {
			f = v
		}
	}
	if preferito {
		pref = 1
	}
	f.Mime, f.Largo, f.Alto, f.Byte = x.GetMimetype(), int64(x.GetWidth()), int64(x.GetHeight()), int64(x.GetFileLength())
	f.Via, f.Chiave, f.Sha, f.ShaCifra = x.GetDirectPath(), x.GetMediaKey(), sha, x.GetFileEncSHA256()
	f.Nome = "sticker.webp"
	if x.GetIsLottie() || f.Mime == "application/was" {
		f.Nome = "sticker.was"
	}
	p.salvaFile(f)
	p.fai("insert or replace into sticker values(?,?,?,?)", sha, f.ID, pref, max(prima, data))
}

// dallaStoria: quelli che il telefono manda al collegamento, o quando glieli si chiede.
func (p *Ponte) dallaStoria(h *waHistorySync.HistorySync) {
	if len(h.GetRecentStickers())+len(h.GetFavoriteStickers()) == 0 {
		return
	}
	p.insieme(func() {
		for _, s := range h.GetRecentStickers() {
			p.imparaSticker(s.GetFileSHA256(), s, false, max(s.GetLastStickerSentTS(), 1))
		}
		for _, s := range h.GetFavoriteStickers() {
			p.imparaSticker(s.GetFileSHA256(), s, true, 0)
		}
	})
}

// preferito: aggiunto o tolto da un altro dispositivo, o letto rileggendoli tutti.
func (p *Ponte) preferito(e *events.AppState) {
	if len(e.Index) < 2 || e.Index[0] != appstate.IndexFavoriteSticker {
		return
	}
	sha, x := base64.StdEncoding.DecodeString(e.Index[1])
	if x != nil {
		return
	}
	a := e.GetStickerAction()
	if a.GetIsFavorite() {
		p.imparaSticker(sha, a, true, 0)
	} else {
		p.fai("update sticker set preferito=0 where sha=?", sha)
	}
}

// chiediSticker: una volta sola per collegamento, rilegge i preferiti e chiede al telefono i recenti.
func (p *Ponte) chiediSticker() {
	time.Sleep(attesaSticker)
	p.mu.Lock()
	var fatto string
	basta := p.db == nil || !p.pronto || p.una("select valore from scelta where nome='sticker_miei'", nil, &fatto)
	r := p.rete
	p.mu.Unlock()
	if basta {
		return
	}
	if e := r.FetchAppState(sfondo, appstate.WAPatchRegularLow, true, false); e != nil {
		return // si riprova al prossimo collegamento
	}
	_, e := r.SendPeerMessage(sfondo, chiediAlTelefono(&waE2E.PeerDataOperationRequestMessage{PeerDataOperationRequestType: waE2E.PeerDataOperationRequestType_SEND_RECENT_STICKER_BOOTSTRAP.Enum()}))
	p.mu.Lock()
	defer p.mu.Unlock()
	if e == nil && p.db != nil {
		p.fai("insert or replace into scelta values('sticker_miei','1')")
	}
}

func chiediAlTelefono(r *waE2E.PeerDataOperationRequestMessage) *waE2E.Message {
	return &waE2E.Message{ProtocolMessage: &waE2E.ProtocolMessage{Type: waE2E.ProtocolMessage_PEER_DATA_OPERATION_REQUEST_MESSAGE.Enum(), PeerDataOperationRequestMessage: r}}
}

// rispostaDelTelefono: vale solo dal proprio telefono. Dice se il messaggio era questo.
// Uno sticker ricaricato si segna anche se non lo aspetta piu' nessuno: il telefono puo' metterci molto.
func (p *Ponte) rispostaDelTelefono(e *events.Message) bool {
	r := e.Message.GetProtocolMessage().GetPeerDataOperationRequestResponseMessage()
	if r == nil || r.GetPeerDataOperationRequestType() != waE2E.PeerDataOperationRequestType_UPLOAD_STICKER || !e.Info.IsFromMe || e.Info.Sender.Device != 0 {
		return false
	}
	p.mu.Lock()
	defer p.mu.Unlock()
	chiesti := p.chiestiSticker[r.GetStanzaID()]
	delete(p.chiestiSticker, r.GetStanzaID())
	if p.db == nil || chiesti == nil {
		return true
	}
	for i, x := range r.GetPeerDataOperationResult() {
		s := x.GetStickerMessage()
		sha := s.GetFileSHA256()
		if len(sha) == 0 && i < len(chiesti) { // un no non dice di chi: gli esiti vanno in ordine
			sha = chiesti[i]
		}
		if !slices.ContainsFunc(chiesti, func(c []byte) bool { return bytes.Equal(c, sha) }) {
			continue
		}
		var id int64
		if !p.una("select file from sticker where sha=?", []any{sha}, &id) {
			continue
		}
		f := p.file(id)
		if f == nil {
			continue
		}
		esito := errStickerPerso
		if x.GetMediaUploadResult() == waMmsRetry.MediaRetryNotification_SUCCESS && s.GetDirectPath() != "" && len(s.GetMediaKey()) > 0 {
			esito, f.Via, f.Chiave, f.ShaCifra = nil, s.GetDirectPath(), s.GetMediaKey(), s.GetFileEncSHA256()
			p.salvaFile(f)
		}
		if c := p.ricarichi[string(sha)]; c != nil {
			select {
			case c <- rispostaSticker{f, esito}:
			default:
			}
		}
	}
	return true
}

// gemello: lo stesso sticker arrivato in una chat. Per quello il telefono risponde meglio.
func (p *Ponte) gemello(f *File) *File {
	p.mu.Lock()
	defer p.mu.Unlock()
	var id int64
	if !p.una("select f.id from file f join messaggio m on m.file=f.id and m.chat=f.chat where f.sha=? and f.chat<>0 order by m.data desc limit 1", []any{f.Sha}, &id) {
		return nil
	}
	return p.file(id)
}

type rispostaSticker struct {
	f *File
	e error
}

var errStickerPerso error = Guasto{404, "lo sticker non c'è più nemmeno sul telefono"}

// richiamaSticker: uno che non sta in un messaggio e che il server ha gia' buttato: il telefono lo ricarica.
// Quelli chiesti insieme partono in una richiesta sola.
func (p *Ponte) richiamaSticker(ctx context.Context, f *File) error {
	c := make(chan rispostaSticker, 1)
	p.mu.Lock()
	p.ricarichi[string(f.Sha)] = c
	if len(p.daChiedere) == 0 {
		time.AfterFunc(400*time.Millisecond, p.chiediRicarichi)
	}
	p.daChiedere = append(p.daChiedere, f.Sha)
	p.mu.Unlock()
	defer func() {
		p.mu.Lock()
		if p.ricarichi[string(f.Sha)] == c {
			delete(p.ricarichi, string(f.Sha))
		}
		p.mu.Unlock()
	}()
	select {
	case r := <-c:
		if r.e == nil {
			f.Via, f.Chiave, f.ShaCifra = r.f.Via, r.f.Chiave, r.f.ShaCifra
		}
		return r.e
	case <-time.After(50 * time.Second):
		return Guasto{504, "il telefono non risponde"}
	case <-ctx.Done():
		return ctx.Err()
	}
}

func (p *Ponte) chiediRicarichi() {
	p.mu.Lock()
	v, r := p.daChiedere, p.rete
	p.daChiedere = nil
	p.mu.Unlock()
	if len(v) == 0 || r == nil {
		return
	}
	q := &waE2E.PeerDataOperationRequestMessage{PeerDataOperationRequestType: waE2E.PeerDataOperationRequestType_UPLOAD_STICKER.Enum()}
	for _, sha := range v {
		q.RequestStickerReupload = append(q.RequestStickerReupload, &waE2E.PeerDataOperationRequestMessage_RequestStickerReupload{FileSHA256: new(base64.StdEncoding.EncodeToString(sha))})
	}
	x, e := r.SendPeerMessage(sfondo, chiediAlTelefono(q))
	if e == nil {
		p.mu.Lock()
		p.chiestiSticker[x.ID] = v
		p.mu.Unlock()
	}
}

func (p *Ponte) elencoSticker(q string, a ...any) O {
	v := []O{}
	r, e := p.db.QueryContext(sfondo, q, a...)
	if e != nil {
		return O{"@type": "stickers", "stickers": v}
	}
	var ids []int64
	for r.Next() {
		var id int64
		if r.Scan(&id) == nil {
			ids = append(ids, id)
		}
	}
	r.Close()
	for _, id := range ids {
		if f := p.file(id); f != nil && p.guasti[id].testo != errStickerPerso.Error() {
			v = append(v, p.formaSticker(f))
		}
	}
	return O{"@type": "stickers", "stickers": v}
}

// stickerVisti: i recenti del telefono e quelli passati nelle chat, dal piu' recente, una volta sola.
// Dei vecchi delle chat solo chi e' gia' sul PC: gli altri li dovrebbe rimandare il telefono.
func (p *Ponte) stickerVisti() O {
	return p.elencoSticker(`select coalesce(max(case come when 1 then file end), max(file)) from (
 select sha, file, data, 0 come from sticker where data>0
 union all select f.sha, max(f.id), max(m.data), 1 from file f join messaggio m on m.file=f.id and m.chat=f.chat where f.genere='sticker' and (f.percorso<>'' or m.data>?) and length(m.crudo)>0 group by f.sha)
 group by sha order by max(data) desc limit 200`, time.Now().Unix()-2*fresco)
}

func (p *Ponte) stickerPreferiti() O {
	return p.elencoSticker("select file from sticker where preferito=1 order by file desc limit 1000")
}

// daiMiei: il messaggio da mandare con uno sticker che non viene da un messaggio.
func daiMiei(f *File) *waE2E.Message {
	was := strings.HasSuffix(f.Nome, ".was")
	s := &waE2E.StickerMessage{Mimetype: &f.Mime, Width: new(uint32(f.Largo)), Height: new(uint32(f.Alto)), IsAnimated: new(was || animato(f.Percorso))}
	if !was {
		return &waE2E.Message{StickerMessage: s}
	}
	s.IsLottie = new(true)
	return &waE2E.Message{LottieStickerMessage: &waE2E.FutureProofMessage{Message: &waE2E.Message{StickerMessage: s}}}
}

// animato: un WebP lo dice nelle opzioni in testa.
func animato(percorso string) bool {
	x, e := os.Open(percorso)
	if e != nil {
		return false
	}
	defer x.Close()
	b := make([]byte, 21)
	n, _ := x.Read(b)
	return n == 21 && string(b[12:16]) == "VP8X" && b[20]&2 != 0
}

// attesaSticker: prima passa cio' che serve subito.
var attesaSticker = 15 * time.Second

// vera: il cliente di whatsmeow. Rileggendo tutto un gruppo di impostazioni, le dice una per una solo se glielo si chiede.
type vera struct{ *whatsmeow.Client }

// Ritrova chiede al server se ha ancora un file, come fa WhatsApp prima di ricaricarlo: se si', da' un indirizzo nuovo.
func (v vera) Ritrova(ctx context.Context, shaCifrato []byte, mms string) (string, error) {
	m, e := v.DangerousInternals().RefreshMediaConn(ctx, false)
	if e != nil {
		return "", e
	}
	if len(m.Hosts) == 0 || len(shaCifrato) == 0 {
		return "", nil
	}
	ctx, basta := context.WithTimeout(ctx, 20*time.Second)
	defer basta()
	k := base64.URLEncoding.EncodeToString(shaCifrato)
	u := url.URL{Scheme: "https", Host: m.Hosts[0].Hostname, Path: "/mms/" + mms + "/" + k, RawQuery: url.Values{"auth": {m.Auth}, "token": {k}, "resume": {"1"}}.Encode()}
	q, e := http.NewRequestWithContext(ctx, http.MethodPost, u.String(), nil)
	if e != nil {
		return "", e
	}
	q.Header.Set("Origin", socket.Origin)
	q.Header.Set("Referer", socket.Origin+"/")
	r, e := http.DefaultClient.Do(q)
	if e != nil {
		return "", e
	}
	defer r.Body.Close()
	var x struct {
		Via string `json:"direct_path"`
	}
	if r.StatusCode == http.StatusOK {
		e = json.NewDecoder(io.LimitReader(r.Body, 1<<16)).Decode(&x)
	}
	return x.Via, e
}

func (v vera) FetchAppState(ctx context.Context, quale appstate.WAPatchName, tutto, soloSeManca bool) error {
	v.EmitAppStateEventsOnFullSync = tutto
	defer func() { v.EmitAppStateEventsOnFullSync = false }()
	return v.Client.FetchAppState(ctx, quale, tutto, soloSeManca)
}
