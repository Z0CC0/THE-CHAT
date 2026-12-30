package main

// I FILE: riconoscere cio' che c'e' in un messaggio, scaricarlo, caricarlo, toglierlo dal PC.

import (
	"bytes"
	"context"
	"errors"
	"fmt"
	"image"
	"image/jpeg"
	_ "image/png"
	"io"
	"mime"
	"net/http"
	"os"
	"path/filepath"
	"strings"
	"sync/atomic"
	"time"

	"go.mau.fi/whatsmeow"
	"go.mau.fi/whatsmeow/proto/waE2E"
	"go.mau.fi/whatsmeow/proto/waMmsRetry"
	"go.mau.fi/whatsmeow/types"
	"go.mau.fi/whatsmeow/types/events"
	"google.golang.org/protobuf/proto"
)

type Traffico struct {
	fatti  atomic.Int64
	sale   bool
	ferma  context.CancelFunc
	finito chan struct{}
	esito  error
}

// guasto: perche' l'ultimo scaricamento non e' riuscito; `giro` cresce, cosi' si distingue da quello di prima.
type guasto struct {
	giro  int64
	testo string
}

type Estratto struct {
	tipo, testo string
	contesto    *waE2E.ContextInfo
	mini        []byte
	file        *File
}

type allegatoWA interface {
	GetDirectPath() string
	GetMediaKey() []byte
	GetFileSHA256() []byte
	GetFileEncSHA256() []byte
	GetFileLength() uint64
	GetMimetype() string
	GetContextInfo() *waE2E.ContextInfo
}

// estrai: cosa c'e' in un messaggio; nil se non e' niente che si mostri (chiavi, conferme, avvisi di sistema).
func estrai(m *waE2E.Message) *Estratto {
	if m == nil {
		return nil
	}
	media := func(t string, a allegatoWA, nome, testo string, l, h uint32, mini []byte) *Estratto {
		if nome == "" {
			nome = t + estensione(a.GetMimetype())
		}
		return &Estratto{tipo: t, testo: testo, contesto: a.GetContextInfo(), mini: mini, file: &File{Genere: t, Nome: nome, Mime: a.GetMimetype(), Byte: int64(a.GetFileLength()), Largo: int64(l), Alto: int64(h),
			Via: a.GetDirectPath(), Chiave: a.GetMediaKey(), Sha: a.GetFileSHA256(), ShaCifra: a.GetFileEncSHA256()}}
	}
	di := func(t, testo string, c *waE2E.ContextInfo) *Estratto {
		return &Estratto{tipo: t, testo: testo, contesto: c}
	}
	switch {
	case m.Conversation != nil:
		return di("testo", m.GetConversation(), nil)
	case m.ExtendedTextMessage != nil:
		return di("testo", m.ExtendedTextMessage.GetText(), m.ExtendedTextMessage.GetContextInfo())
	case m.ImageMessage != nil:
		x := m.ImageMessage
		return media("foto", x, "", x.GetCaption(), x.GetWidth(), x.GetHeight(), x.GetJPEGThumbnail())
	case m.VideoMessage != nil:
		x := m.VideoMessage
		t := "video"
		if x.GetGifPlayback() {
			t = "gif"
		}
		return media(t, x, "", x.GetCaption(), x.GetWidth(), x.GetHeight(), x.GetJPEGThumbnail())
	case m.PtvMessage != nil:
		x := m.PtvMessage
		return media("videomessaggio", x, "", "", x.GetWidth(), x.GetHeight(), x.GetJPEGThumbnail())
	case m.AudioMessage != nil:
		t := "audio"
		if m.AudioMessage.GetPTT() {
			t = "vocale"
		}
		return media(t, m.AudioMessage, "", "", m.AudioMessage.GetSeconds(), 0, nil) // quanto dura sta in Largo
	case m.DocumentMessage != nil:
		x := m.DocumentMessage
		nome := x.GetFileName()
		if nome == "" {
			nome = x.GetTitle()
		}
		return media("file", x, nome, x.GetCaption(), 0, 0, nil)
	case m.DocumentWithCaptionMessage != nil:
		return estrai(m.DocumentWithCaptionMessage.GetMessage())
	case m.EphemeralMessage != nil:
		return estrai(m.EphemeralMessage.GetMessage())
	case m.EditedMessage != nil:
		if x := m.EditedMessage.GetMessage().GetProtocolMessage().GetEditedMessage(); x != nil {
			return estrai(x)
		}
		return estrai(m.EditedMessage.GetMessage())
	case m.StickerMessage != nil:
		x := m.StickerMessage
		return media("sticker", x, "", "", x.GetWidth(), x.GetHeight(), nil)
	case m.LottieStickerMessage != nil: // un disegno vettoriale, dentro un involucro suo
		return estrai(m.LottieStickerMessage.GetMessage())
	case m.LocationMessage != nil:
		return di("posizione", "", m.LocationMessage.GetContextInfo())
	case m.LiveLocationMessage != nil:
		return di("posizione", "", m.LiveLocationMessage.GetContextInfo())
	case m.ContactMessage != nil:
		return di("contatto", "", m.ContactMessage.GetContextInfo())
	case m.ContactsArrayMessage != nil:
		return di("contatto", "", m.ContactsArrayMessage.GetContextInfo())
	case m.PollCreationMessage != nil:
		return di("sondaggio", m.PollCreationMessage.GetName(), nil)
	case m.PollCreationMessageV2 != nil:
		return di("sondaggio", m.PollCreationMessageV2.GetName(), nil)
	case m.PollCreationMessageV3 != nil:
		return di("sondaggio", m.PollCreationMessageV3.GetName(), nil)
	case m.CallLogMesssage != nil:
		return di("chiamata", "", nil)
	case m.ViewOnceMessage != nil, m.ViewOnceMessageV2 != nil, m.ViewOnceMessageV2Extension != nil:
		return di("scaduto", "", nil)
	case m.TemplateMessage != nil:
		return di("testo", m.TemplateMessage.GetHydratedTemplate().GetHydratedContentText(), nil)
	case m.ButtonsMessage != nil:
		return di("testo", m.ButtonsMessage.GetContentText(), nil)
	case m.ListMessage != nil:
		return di("testo", strings.TrimSpace(m.ListMessage.GetTitle()+"\n"+m.ListMessage.GetDescription()), nil)
	case m.InteractiveMessage != nil:
		return di("testo", m.InteractiveMessage.GetBody().GetText(), nil)
	case m.GroupInviteMessage != nil:
		return di("testo", "Invito al gruppo "+m.GroupInviteMessage.GetGroupName(), nil)
	case m.EventMessage != nil, m.AlbumMessage != nil && false:
		return di("altro", "", nil)
	}
	return nil
}

// citabile: il messaggio come serve per rispondergli.
func citabile(m *waE2E.Message) []byte {
	b, _ := proto.Marshal(m)
	return b
}

func estensione(m string) string {
	m, _, _ = strings.Cut(m, ";")
	if e, c := map[string]string{"image/jpeg": ".jpg", "image/png": ".png", "image/webp": ".webp", "video/mp4": ".mp4", "audio/ogg": ".ogg", "audio/mpeg": ".mp3", "audio/mp4": ".m4a", "audio/aac": ".aac", "application/was": ".was"}[strings.TrimSpace(m)]; c {
		return e
	}
	if v, _ := mime.ExtensionsByType(m); len(v) > 0 {
		return v[0]
	}
	return ""
}

var generi = map[string]struct {
	tipo whatsmeow.MediaType
	mms  string
}{
	"foto": {whatsmeow.MediaImage, "image"}, "video": {whatsmeow.MediaVideo, "video"}, "gif": {whatsmeow.MediaVideo, "video"}, "videomessaggio": {whatsmeow.MediaVideo, "video"},
	"audio": {whatsmeow.MediaAudio, "audio"}, "vocale": {whatsmeow.MediaAudio, "ptt"}, "file": {whatsmeow.MediaDocument, "document"}, "sticker": {whatsmeow.MediaImage, "image"},
}

// ---- scaricare

func (p *Ponte) diFile(f *File) { manda("updateFile", O{"file": p.formaFile(f)}) }

// Nel nome restano solo caratteri che Windows accetta, e mai una cartella: lo sceglie chi manda il file.
func pulito(n string) string {
	n = strings.Map(func(r rune) rune {
		if r < 32 || strings.ContainsRune(`<>:"/\|?*`, r) || r >= 0x202A && r <= 0x202E || r >= 0x2066 && r <= 0x2069 {
			return '_'
		}
		return r
	}, n)
	e := filepath.Ext(n)
	if len(e) > 12 {
		e = ""
	}
	t := []rune(strings.TrimSuffix(n, e))
	return strings.TrimRight(string(t[:min(len(t), 80)])+e, ". ")
}

type contato struct {
	*os.File
	t *Traffico
}

func (c contato) Write(b []byte) (int, error) {
	n, e := c.File.Write(b)
	c.t.fatti.Add(int64(n))
	return n, e
}

// scarica comincia, o si aggancia a uno scaricamento gia' in corso.
func (p *Ponte) scarica(id int64) (*Traffico, error) {
	p.mu.Lock()
	defer p.mu.Unlock()
	f := p.file(id)
	if f == nil {
		return nil, Guasto{404, "il file non c'è"}
	}
	if f.Percorso != "" {
		if _, e := os.Stat(f.Percorso); e == nil {
			return nil, nil
		}
		f.Percorso = ""
	}
	if f.Genere == "profilo" {
		select {
		case p.profili <- id:
		default:
		}
		return nil, nil
	}
	if t := p.traffico[id]; t != nil {
		return t, nil
	}
	if f.Via == "" || len(f.Chiave) == 0 {
		return nil, Guasto{404, "questo file non si può più scaricare"}
	}
	p.guasti[id] = guasto{giro: p.guasti[id].giro}
	ctx, ferma := context.WithCancel(sfondo)
	t := &Traffico{ferma: ferma, finito: make(chan struct{})}
	p.traffico[id] = t
	p.diFile(f)
	go func() {
		fine := make(chan struct{})
		go p.racconta(f, t, fine)
		dove, e := p.prendi(ctx, f, t)
		fermato := ctx.Err() != nil
		close(fine)
		ferma()
		p.mu.Lock()
		delete(p.traffico, id)
		if e == nil {
			f.Percorso = dove
			if p.db != nil {
				p.salvaFile(f)
			}
		} else if !fermato {
			p.guasti[id] = guasto{p.guasti[id].giro + 1, e.Error()}
		}
		if p.db != nil {
			p.diFile(f)
			p.rileggi(f.Chat)
		}
		p.mu.Unlock()
		t.esito = e
		close(t.finito)
	}()
	return t, nil
}

// rileggi fa ridisegnare una chat: la fine di uno scaricamento non riuscito non ha un percorso da mostrare.
func (p *Ponte) rileggi(chat int64) {
	manda("updateMessageInteractionInfo", O{"chat_id": chat, "message_id": 0})
}

func (p *Ponte) racconta(f *File, t *Traffico, fine chan struct{}) {
	b := time.NewTicker(400 * time.Millisecond)
	defer b.Stop()
	prima := int64(-1)
	for {
		select {
		case <-fine:
			return
		case <-b.C:
			if n := t.fatti.Load(); n != prima {
				prima = n
				p.mu.Lock()
				if p.traffico[f.ID] == t {
					p.diFile(f)
				}
				p.mu.Unlock()
			}
		}
	}
}

func (p *Ponte) prendi(ctx context.Context, f *File, t *Traffico) (string, error) {
	g := generi[f.Genere]
	dir := filepath.Join(p.file_, fmt.Sprint(f.ID-base))
	if e := os.MkdirAll(dir, 0o700); e != nil {
		return "", e
	}
	dove := filepath.Join(dir, pulito(f.Nome))
	x, e := os.Create(dove + ".parte")
	if e != nil {
		return "", e
	}
	e = p.rete.DownloadMediaWithPathToFile(ctx, f.Via, f.ShaCifra, f.Sha, f.Chiave, g.tipo, g.mms, false, contato{x, t})
	if errors.Is(e, whatsmeow.ErrMediaDownloadFailedWith403) || errors.Is(e, whatsmeow.ErrMediaDownloadFailedWith404) || errors.Is(e, whatsmeow.ErrMediaDownloadFailedWith410) {
		// spesso e' scaduto solo l'indirizzo, e il server ne da' uno nuovo; se il file non c'e' piu' lo ricarica il telefono
		if via, _ := p.rete.Ritrova(ctx, f.ShaCifra, g.mms); via != "" {
			f.Via, e = via, nil
		} else {
			e = p.richiama(ctx, f)
		}
		if e == nil {
			x.Truncate(0)
			x.Seek(0, io.SeekStart)
			t.fatti.Store(0)
			e = p.rete.DownloadMediaWithPathToFile(ctx, f.Via, f.ShaCifra, f.Sha, f.Chiave, g.tipo, g.mms, false, contato{x, t})
		}
	}
	x.Close()
	if e == nil {
		e = os.Rename(dove+".parte", dove)
	}
	if e != nil {
		os.RemoveAll(dir)
		if ctx.Err() != nil {
			e = Guasto{400, "scaricamento fermato"}
		}
		return "", e
	}
	return dove, nil
}

func (p *Ponte) richiama(ctx context.Context, f *File) error {
	p.mu.Lock()
	m, c := p.perWid(f.Chat, f.WID), p.chat[f.Chat]
	attesa := make(chan *events.MediaRetry, 1)
	p.attese[f.WID] = attesa
	p.mu.Unlock()
	defer func() { p.mu.Lock(); delete(p.attese, f.WID); p.mu.Unlock() }()
	if f.Chat == 0 && f.Genere == "sticker" {
		if g := p.gemello(f); g != nil && p.richiama(ctx, g) == nil {
			f.Via, f.Chiave, f.ShaCifra = g.Via, g.Chiave, g.ShaCifra
			return nil
		}
		return p.richiamaSticker(ctx, f)
	}
	if m == nil || c == nil {
		return Guasto{404, "il messaggio non c'è più"}
	}
	chi, _ := types.ParseJID(m.Indirizzo)
	i := &types.MessageInfo{ID: m.WID, MessageSource: types.MessageSource{Chat: c.JID, Sender: chi, IsFromMe: m.Mio, IsGroup: c.Gruppo}}
	if e := p.rete.SendMediaRetryReceipt(ctx, i, f.Chiave); e != nil {
		return e
	}
	select {
	case r := <-attesa:
		d, e := whatsmeow.DecryptMediaRetryNotification(r, f.Chiave)
		if errors.Is(e, whatsmeow.ErrMediaNotAvailableOnPhone) || e == nil && d.GetResult() == waMmsRetry.MediaRetryNotification_NOT_FOUND {
			return Guasto{404, "il file non c'è più nemmeno sul telefono"}
		}
		if e != nil {
			return Guasto{502, "il telefono non riesce a rimandare questo file: " + e.Error()}
		}
		if d.GetResult() != waMmsRetry.MediaRetryNotification_SUCCESS {
			return Guasto{502, "il telefono non riesce a rimandare questo file (" + d.GetResult().String() + ")"}
		}
		f.Via = d.GetDirectPath()
		return nil
	case <-time.After(30 * time.Second):
		return Guasto{408, "WhatsApp non ha più questo file, e il telefono non risponde"}
	case <-ctx.Done():
		return ctx.Err()
	}
}

// Le foto delle persone, una alla volta e senza fretta: una raffica di domande somiglia a un programma che spia.
func (p *Ponte) scaricaProfili() {
	http_ := &http.Client{Timeout: 20 * time.Second}
	for id := range p.profili {
		p.mu.Lock()
		f := p.file(id)
		var c *Chat
		if f != nil && f.Percorso == "" {
			c = p.chat[f.Chat]
		}
		r, dir := p.rete, p.file_
		p.mu.Unlock()
		if c == nil || r == nil {
			continue
		}
		i, e := r.GetProfilePictureInfo(sfondo, c.JID, &whatsmeow.GetProfilePictureParams{Preview: true})
		niente := errors.Is(e, whatsmeow.ErrProfilePictureNotSet) || errors.Is(e, whatsmeow.ErrProfilePictureUnauthorized)
		if e == nil && i != nil {
			var x *http.Response
			if x, e = http_.Get(i.URL); e == nil {
				b, e2 := io.ReadAll(io.LimitReader(x.Body, 4<<20))
				x.Body.Close()
				dove := filepath.Join(dir, "profili", fmt.Sprintf("%d.jpg", f.ID-base))
				if e2 == nil && x.StatusCode == 200 && os.WriteFile(dove, b, 0o600) == nil {
					f.Percorso = dove
				}
			}
		}
		p.mu.Lock()
		if p.db != nil && p.chat[f.Chat] == c && c.Foto == id {
			if f.Percorso != "" {
				p.salvaFile(f)
			} else if niente {
				p.fai("delete from file where id=?", id)
				c.Foto = -1
				p.salva(c)
			}
			if f.Percorso != "" || niente {
				manda("updateChatPhoto", O{"chat_id": c.ID, "photo": p.foto(c)})
			}
		}
		p.mu.Unlock()
		time.Sleep(400 * time.Millisecond)
	}
}

// dentro dice se un file sta nella cartella dell'app.
func dentro(cartella, percorso string) bool {
	return percorso != "" && strings.HasPrefix(percorso, cartella+string(filepath.Separator))
}

// Dal disco si toglie solo cio' che sta nella nostra cartella: i file inviati da altrove restano dove sono.
func (p *Ponte) togliDalDisco(f *File) int64 {
	if !dentro(p.file_, f.Percorso) {
		return 0
	}
	if f.Genere == "profilo" {
		os.Remove(f.Percorso)
	} else {
		os.RemoveAll(filepath.Dir(f.Percorso))
	}
	f.Percorso = ""
	return 1
}

func (p *Ponte) svuota(o O) O {
	quali := map[string]bool{}
	for _, v := range lista(o, "file_types") {
		if t, c := v.(O); c {
			quali[strings.TrimPrefix(tipo(t), "fileType")] = true
		}
	}
	tranne := map[int64]bool{}
	for _, n := range numeri(o, "exclude_chat_ids") {
		tranne[n] = true
	}
	r, e := p.db.QueryContext(sfondo, "select id,chat,genere,percorso from file where percorso<>''")
	if e != nil {
		return nil
	}
	var v []*File
	for r.Next() {
		f := &File{}
		if r.Scan(&f.ID, &f.Chat, &f.Genere, &f.Percorso) == nil && quali[tipoFile[f.Genere]] && !tranne[f.Chat] {
			v = append(v, f)
		}
	}
	r.Close()
	p.insieme(func() {
		for _, f := range v {
			if p.togliDalDisco(f) == 1 {
				p.fai("update file set percorso='' where id=?", f.ID)
			}
		}
	})
	return nil
}

func (p *Ponte) spazio() O {
	var byte_, quanti, db int64
	filepath.WalkDir(p.cartella, func(x string, d os.DirEntry, e error) error {
		if e != nil || d.IsDir() {
			return nil
		}
		if i, e := d.Info(); e == nil {
			if strings.HasPrefix(x, p.file_) {
				byte_, quanti = byte_+i.Size(), quanti+1
			} else {
				db += i.Size()
			}
		}
		return nil
	})
	return O{"@type": "storageStatisticsFast", "files_size": byte_, "file_count": quanti, "database_size": db}
}

// ---- mandare

// foto: come la vuole WhatsApp, JPEG, con le misure e una miniatura. Nil se non e' un'immagine che si sa leggere.
func preparaFoto(b []byte) (dati []byte, l, h int, mini []byte) {
	i, formato, e := image.Decode(bytes.NewReader(b))
	if e != nil {
		return nil, 0, 0, nil
	}
	l, h = i.Bounds().Dx(), i.Bounds().Dy()
	if formato != "jpeg" {
		var x bytes.Buffer
		// la trasparenza va sul bianco: JPEG non ce l'ha
		if jpeg.Encode(&x, suBianco{i}, &jpeg.Options{Quality: 92}) != nil {
			return nil, 0, 0, nil
		}
		b = x.Bytes()
	}
	var x bytes.Buffer
	jpeg.Encode(&x, rimpicciolita(suBianco{i}, 72), &jpeg.Options{Quality: 60})
	return b, l, h, x.Bytes()
}

func (p *Ponte) carica(ctx context.Context, f *File, dati []byte, percorso string) error {
	g := generi[f.Genere]
	var r whatsmeow.UploadResponse
	var e error
	if dati != nil {
		r, e = p.rete.Upload(ctx, dati, g.tipo)
	} else {
		var x, t *os.File
		if x, e = os.Open(percorso); e != nil {
			return e
		}
		defer x.Close()
		if t, e = os.CreateTemp("", "the-chat-*"); e != nil {
			return e
		}
		defer func() { t.Close(); os.Remove(t.Name()) }()
		p.mu.Lock()
		c := p.traffico[f.ID]
		p.mu.Unlock()
		r, e = p.rete.UploadReader(ctx, letto{x, c}, t, g.tipo)
	}
	if e != nil {
		return e
	}
	f.Via, f.Chiave, f.Sha, f.ShaCifra, f.Byte = r.DirectPath, r.MediaKey, r.FileSHA256, r.FileEncSHA256, int64(r.FileLength)
	return nil
}

type letto struct {
	io.Reader
	t *Traffico
}

func (l letto) Read(b []byte) (int, error) {
	n, e := l.Reader.Read(b)
	if l.t != nil {
		l.t.fatti.Add(int64(n))
	}
	return n, e
}
