//go:build finta

package main

// WHATSAPP FINTO per le prove: stessa strada delle novita' vere, nessuna rete. Si costruisce con `-tags finta`.
//   THECHAT_WAFINTA_LOG  file in cui scrive cio' che «manda»      THECHAT_WAFINTA_QR  secondi prima che il codice sia «inquadrato»
//   THECHAT_WAFINTA_FOTO una foto da usare nei messaggi           THECHAT_WAFINTA_SONDAGGI  mette dei sondaggi in «Gita al lago»

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"image"
	"image/color"
	"image/jpeg"
	"io"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"sync"
	"time"

	"encoding/base64"
	"go.mau.fi/whatsmeow"
	"go.mau.fi/whatsmeow/appstate"
	"go.mau.fi/whatsmeow/proto/waAdv"
	"go.mau.fi/whatsmeow/proto/waCommon"
	"go.mau.fi/whatsmeow/proto/waE2E"
	"go.mau.fi/whatsmeow/proto/waHistorySync"
	"go.mau.fi/whatsmeow/proto/waMmsRetry"
	"go.mau.fi/whatsmeow/proto/waSyncAction"
	"go.mau.fi/whatsmeow/proto/waWeb"
	"go.mau.fi/whatsmeow/types"
	"go.mau.fi/whatsmeow/types/events"
	"go.mau.fi/whatsmeow/util/gcmutil"
	"go.mau.fi/whatsmeow/util/hkdfutil"
	"google.golang.org/protobuf/proto"
)

type reteFinta struct {
	p     *Ponte
	m     sync.Mutex
	n     int
	dati  map[string][]byte
	letto bool
}

func finta(p *Ponte) {
	attesaSticker = 300 * time.Millisecond
	p.rete = &reteFinta{p: p, dati: map[string][]byte{}}
}

func (r *reteFinta) nota(cosa string, a ...any) {
	r.m.Lock()
	defer r.m.Unlock()
	f, e := os.OpenFile(os.Getenv("THECHAT_WAFINTA_LOG"), os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o600)
	if e != nil {
		return
	}
	defer f.Close()
	b, _ := json.Marshal(append([]any{cosa}, a...))
	f.Write(append(b, '\n'))
}

func pn(n string) types.JID  { return types.NewJID(n, types.DefaultUserServer) }
func lid(n string) types.JID { return types.NewJID(n, types.HiddenUserServer) }

var (
	mio    = pn("390000000001")
	marta  = pn("390000000002")
	luca   = pn("390000000003")
	lucaN  = lid("770000000003")
	nadia  = pn("390000000004")
	ignoto = lid("770000000009")
	gita   = types.NewJID("120000000000000001", types.GroupServer)
)

func (r *reteFinta) GetQRChannel(ctx context.Context) (<-chan whatsmeow.QRChannelItem, error) {
	c := make(chan whatsmeow.QRChannelItem, 4)
	s, _ := strconv.ParseFloat(os.Getenv("THECHAT_WAFINTA_QR"), 64)
	go func() {
		defer close(c)
		c <- whatsmeow.QRChannelItem{Event: "code", Code: "https://wa.me/settings/linked_devices#2@PROVAprovaPROVAprovaPROVAprova,CODICEfintoCODICEfintoCODICEfinto=,NIENTEveroNIENTEveroNIENTEvero=,1234567890"}
		select {
		case <-ctx.Done():
			return
		case <-time.After(time.Duration(s * float64(time.Second))):
		}
		c <- whatsmeow.QRChannelSuccess
		d := r.p.cli.Store
		d.ID, d.LID, d.PushName = new(types.NewADJID(mio.User, 0, 7)), lid("770000000001"), "Prova"
		d.Account = &waAdv.ADVSignedDeviceIdentity{Details: []byte{1}, AccountSignature: make([]byte, 64), AccountSignatureKey: make([]byte, 32), DeviceSignature: make([]byte, 64)}
		if e := d.Save(sfondo); e != nil {
			r.nota("errore", e.Error())
		}
		time.Sleep(200 * time.Millisecond) // quello vero si ricollega: «riuscito» si legge sempre prima di «collegato»
		r.p.novita(&events.Connected{})
		r.racconta()
	}()
	return c, nil
}

func (r *reteFinta) Connect() error {
	if r.p.cli.Store.ID != nil {
		go func() { r.p.novita(&events.Connected{}); r.p.novita(&events.OfflineSyncCompleted{}) }()
	}
	return nil
}

func (r *reteFinta) web(chat, chi types.JID, id string, fa time.Duration, m *waE2E.Message) *waHistorySync.HistorySyncMsg {
	k := &waCommon.MessageKey{RemoteJID: new(chat.String()), FromMe: new(chi == mio), ID: &id}
	if chat.Server == types.GroupServer && chi != mio {
		k.Participant = new(chi.String())
	}
	return &waHistorySync.HistorySyncMsg{Message: &waWeb.WebMessageInfo{Key: k, Message: m, MessageTimestamp: new(uint64(time.Now().Add(-fa).Unix())), Status: waWeb.WebMessageInfo_READ.Enum()}}
}

// inglese: con THECHAT_WAFINTA_INGLESE le chat inventate parlano inglese, per le schermate del README.
var inglese = map[string]string{
	"Ci vediamo alle 8 in stazione?": "See you at the station at 8?", "Perfetto, ho preso i biglietti": "Perfect, I got the tickets", "Il lago ieri sera": "The lake last night",
	"Ti mando gli orari": "Here are the times", "Io ci sono": "I'm in", "Chi viene domenica?": "Who's coming on Sunday?", "Domani ti richiamo": "I'll call you back tomorrow",
	"Buon compleanno!": "Happy birthday!", "Salve, è ancora in vendita?": "Hi, is it still for sale?", "Gita al lago": "Lake trip", "orari.csv": "times.csv",
	"Chi guida?": "Who drives?", "Io": "Me", "Tu": "You", "Che giorno?": "Which day?", "Sabato": "Saturday", "Domenica": "Sunday", "Lunedì": "Monday",
	"Cosa porti?": "What will you bring?", "Pane": "Bread", "Vino": "Wine", "Dolce": "Cake", "Si parte?": "Shall we go?", "Sì": "Yes",
}

func in(t string) string {
	if x := inglese[t]; x != "" && os.Getenv("THECHAT_WAFINTA_INGLESE") != "" {
		return x
	}
	return t
}

func di(t string) *waE2E.Message { return &waE2E.Message{Conversation: new(in(t))} }

func disegno(l, h int) []byte {
	i := image.NewRGBA(image.Rect(0, 0, l, h))
	for y := range h {
		for x := range l {
			i.Set(x, y, color.RGBA{uint8(60 + 120*x/l), uint8(120 + 80*y/h), 180, 255})
		}
	}
	var b bytes.Buffer
	jpeg.Encode(&b, i, nil)
	return b.Bytes()
}

func (r *reteFinta) fotoMsg(did string) *waE2E.Message {
	b, e := os.ReadFile(os.Getenv("THECHAT_WAFINTA_FOTO"))
	if e != nil {
		b = disegno(800, 600)
	}
	_, l, h, mini := preparaFoto(b)
	u, _ := r.Upload(sfondo, b, whatsmeow.MediaImage)
	return &waE2E.Message{ImageMessage: &waE2E.ImageMessage{Caption: new(in(did)), Mimetype: new("image/jpeg"), Width: new(uint32(l)), Height: new(uint32(h)), JPEGThumbnail: mini, DirectPath: &u.DirectPath, MediaKey: u.MediaKey, FileSHA256: u.FileSHA256, FileEncSHA256: u.FileEncSHA256, FileLength: &u.FileLength}}
}

// racconta: cio' che manda un telefono appena collegato.
func (r *reteFinta) racconta() {
	s := r.p.cli.Store
	s.LIDs.PutLIDMapping(sfondo, lucaN, luca)
	s.Contacts.PutContactName(sfondo, marta, "Marta", "Marta Esempio")
	s.Contacts.PutContactName(sfondo, nadia, "Nadia", "Nadia Prova")
	s.Contacts.PutPushName(sfondo, luca, "Luca V.")
	// in rubrica, senza una chat; il secondo c'e' due volte, col numero e nascosto
	s.Contacts.PutContactName(sfondo, pn("390000000021"), "Niccolò", "Niccolò Rubrica")
	s.LIDs.PutLIDMapping(sfondo, lid("770000000022"), pn("390000000022"))
	s.Contacts.PutContactName(sfondo, pn("390000000022"), "Olga", "Olga Rubrica")
	s.Contacts.PutContactName(sfondo, lid("770000000022"), "Olga", "Olga Rubrica")
	// salvato solo con l'indirizzo nascosto: il numero sta nell'altra tabella
	s.LIDs.PutLIDMapping(sfondo, lid("770000000007"), pn("390000000007"))
	s.Contacts.PutContactName(sfondo, lid("770000000007"), "Piero", "Piero Nascosto")
	doc, _ := r.Upload(sfondo, bytes.Repeat([]byte("orario;treno\n"), 9000), whatsmeow.MediaDocument)
	vecchia := r.fotoMsg("la torta")
	r.m.Lock()
	r.dati["/v/vecchia"] = r.dati[vecchia.ImageMessage.GetDirectPath()]
	r.m.Unlock()
	vecchia.ImageMessage.DirectPath = new("/v/vecchia")
	h := &waHistorySync.HistorySync{SyncType: waHistorySync.HistorySync_INITIAL_BOOTSTRAP.Enum(), Conversations: []*waHistorySync.Conversation{
		{ID: new(marta.String()), UnreadCount: new(uint32(1)), Pinned: new(uint32(time.Now().Unix())), Messages: []*waHistorySync.HistorySyncMsg{
			r.web(marta, marta, "M5", 5*time.Minute, di("Ci vediamo alle 8 in stazione?")),
			r.web(marta, mio, "M4", 9*time.Minute, di("Perfetto, ho preso i biglietti")),
			r.web(marta, marta, "M3", 10*time.Minute, r.fotoMsg("Il lago ieri sera")),
			r.web(marta, marta, "M2", 26*time.Hour, &waE2E.Message{DocumentMessage: &waE2E.DocumentMessage{FileName: new(in("orari.csv")), Mimetype: new("text/csv"), DirectPath: &doc.DirectPath, MediaKey: doc.MediaKey, FileSHA256: doc.FileSHA256, FileEncSHA256: doc.FileEncSHA256, FileLength: &doc.FileLength}}),
			r.web(marta, marta, "M1", 27*time.Hour, di("Ti mando gli orari")),
		}},
		{ID: new(gita.String()), Name: new(in("Gita al lago")), Messages: []*waHistorySync.HistorySyncMsg{
			r.web(gita, lucaN, "G3", 30*time.Minute, &waE2E.Message{ExtendedTextMessage: &waE2E.ExtendedTextMessage{Text: new("@390000000002 porti tu i panini?"), ContextInfo: &waE2E.ContextInfo{MentionedJID: []string{marta.String()}, StanzaID: new("G2"), Participant: new(marta.String())}}}),
			r.web(gita, marta, "G2", 40*time.Minute, di("Io ci sono")),
			r.web(gita, mio, "G1", 50*time.Minute, di("Chi viene domenica?")),
		}},
		{ID: new(luca.String()), LidJID: new(lucaN.String()), Messages: []*waHistorySync.HistorySyncMsg{r.web(luca, luca, "L1", 3*time.Hour, di("Domani ti richiamo"))}},
		{ID: new(nadia.String()), Archived: new(true), Messages: []*waHistorySync.HistorySyncMsg{r.web(nadia, mio, "N1", 90*24*time.Hour, di("Buon compleanno!")), r.web(nadia, nadia, "N0", 91*24*time.Hour, vecchia)}},
		{ID: new(ignoto.String()), Messages: []*waHistorySync.HistorySyncMsg{r.web(ignoto, ignoto, "X1", 200*time.Hour, di("Salve, è ancora in vendita?"))}},
		{ID: new("status@broadcast"), Messages: []*waHistorySync.HistorySyncMsg{r.web(marta, marta, "S1", time.Hour, di("uno stato"))}},
	}}
	r.p.novita(&events.HistorySync{Data: h})
	if n, _ := strconv.Atoi(os.Getenv("THECHAT_WAFINTA_TANTI")); n > 0 { // una storia lunga, per misurare la memoria
		var v []*waHistorySync.HistorySyncMsg
		for i := range n {
			x := di(fmt.Sprintf("messaggio numero %d, con un testo lungo come tanti altri che si scrivono ogni giorno", i))
			if i%15 == 0 {
				x = r.fotoMsg("una foto")
			}
			v = append(v, r.web(nadia, nadia, fmt.Sprintf("T%d", i), time.Duration(n-i)*time.Minute+91*24*time.Hour, x))
		}
		r.p.novita(&events.HistorySync{Data: &waHistorySync.HistorySync{SyncType: waHistorySync.HistorySync_RECENT.Enum(), Conversations: []*waHistorySync.Conversation{{ID: new(nadia.String()), Messages: v}}}})
	}
	if os.Getenv("THECHAT_WAFINTA_SONDAGGI") != "" {
		r.sondaggi()
	}
	r.p.novita(&events.OfflineSyncCompleted{})
	r.p.novita(&events.PushName{JID: luca, NewPushName: "Luca V."})
	r.p.novita(&events.Message{Info: r.info(marta, marta, "R1"), Message: &waE2E.Message{ReactionMessage: &waE2E.ReactionMessage{Key: &waCommon.MessageKey{ID: new("M4")}, Text: new("❤️")}}})
	r.p.novita(&events.Message{Info: r.info(gita, marta, "V1"), IsViewOnce: true, Message: r.fotoMsg("")})
}

func domanda(t string, quante uint32, scelte ...string) *waE2E.PollCreationMessage {
	x := &waE2E.PollCreationMessage{Name: new(in(t)), SelectableOptionsCount: &quante}
	for _, s := range scelte {
		x.Options = append(x.Options, &waE2E.PollCreationMessage_Option{OptionName: new(in(s))})
	}
	return x
}

var segreto = bytes.Repeat([]byte{7}, 32)

// sondaggi: uno nella storia, coi voti gia' decifrati, e altri dal vivo, coi voti cifrati come quelli veri.
func (r *reteFinta) sondaggi() {
	s := r.p.cli.Store.MsgSecrets
	h := r.web(gita, marta, "P1", 20*time.Minute, &waE2E.Message{PollCreationMessageV3: domanda("Chi guida?", 1, "Io", "Tu")})
	h.Message.PollUpdates = []*waWeb.PollUpdate{{PollUpdateMessageKey: &waCommon.MessageKey{Participant: new(lucaN.String()), ID: new("P1a")}, Vote: &waE2E.PollVoteMessage{SelectedOptions: whatsmeow.HashPollOptions([]string{in("Tu")})}, SenderTimestampMS: new(int64(1))}}
	r.p.novita(&events.HistorySync{Data: &waHistorySync.HistorySync{SyncType: waHistorySync.HistorySync_RECENT.Enum(), Conversations: []*waHistorySync.Conversation{{ID: new(gita.String()), Messages: []*waHistorySync.HistorySyncMsg{h}}}}})
	chiuso := domanda("Si parte?", 1, "Sì", "No")
	chiuso.EndTime = new(time.Now().Add(-time.Hour).Unix())
	for i, m := range []*waE2E.Message{{PollCreationMessageV3: domanda("Che giorno?", 1, "Sabato", "Domenica", "Lunedì")}, {PollCreationMessageV4: &waE2E.FutureProofMessage{Message: &waE2E.Message{PollCreationMessageV3: domanda("Cosa porti?", 0, "Pane", "Vino", "Dolce")}}}, {PollCreationMessage: chiuso}} {
		id := fmt.Sprint("P", i+2)
		s.PutMessageSecret(sfondo, gita, marta, id, segreto)
		r.p.novita(&events.Message{Info: r.info(gita, marta, id), Message: m})
	}
	r.voto(luca, "P2", "Sabato")
	r.voto(luca, "P2", "Domenica") // ha cambiato idea
	r.voto(marta, "P2", "Domenica")
	r.voto(marta, "P3", "Pane", "Dolce")
	r.voto(luca, "P3", "Pane")
	r.voto(luca, "P3") // l'ha ritirato
}

// voto: quello di un altro, cifrato con la chiave del sondaggio di Marta.
func (r *reteFinta) voto(chi types.JID, id string, scelte ...string) {
	for i := range scelte {
		scelte[i] = in(scelte[i])
	}
	b, _ := proto.Marshal(&waE2E.PollVoteMessage{SelectedOptions: whatsmeow.HashPollOptions(scelte)})
	chiave := hkdfutil.SHA256(segreto, nil, []byte(id+marta.String()+chi.String()+string(whatsmeow.EncSecretPollVote)), 32)
	iv := bytes.Repeat([]byte{3}, 12)
	c, _ := gcmutil.Encrypt(chiave, iv, b, []byte(id+"\x00"+chi.String()))
	r.p.novita(&events.Message{Info: r.info(gita, chi, r.id()), Message: &waE2E.Message{PollUpdateMessage: &waE2E.PollUpdateMessage{PollCreationMessageKey: &waCommon.MessageKey{RemoteJID: new(gita.String()), Participant: new(marta.String()), ID: &id}, Vote: &waE2E.PollEncValue{EncPayload: c, EncIV: iv}, SenderTimestampMS: new(time.Now().UnixMilli())}}})
	time.Sleep(2 * time.Millisecond)
}

func (r *reteFinta) info(chat, chi types.JID, id string) types.MessageInfo {
	return types.MessageInfo{ID: id, Timestamp: time.Now(), MessageSource: types.MessageSource{Chat: chat, Sender: chi, IsFromMe: chi == mio, IsGroup: chat.Server == types.GroupServer}}
}

func (r *reteFinta) id() string {
	r.m.Lock()
	defer r.m.Unlock()
	r.n++
	return fmt.Sprintf("E%d-%d", time.Now().UnixNano(), r.n)
}

func (r *reteFinta) SendMessage(_ context.Context, j types.JID, m *waE2E.Message, x ...whatsmeow.SendRequestExtra) (whatsmeow.SendResponse, error) {
	id := ""
	if len(x) > 0 {
		id = x[0].ID
	}
	r.nota("messaggio", j.String(), id, m)
	if k := m.GetMessageContextInfo().GetMessageSecret(); k != nil { // la tiene whatsmeow, quando manda davvero
		r.p.cli.Store.MsgSecrets.PutMessageSecret(sfondo, j, mio, id, k)
	}
	if m.PollUpdateMessage != nil { // cio' che gli altri leggerebbero
		if v, e := r.p.cli.DecryptPollVote(sfondo, &events.Message{Info: r.info(j, mio, "voto"), Message: m}); e != nil {
			r.nota("voto", e.Error())
		} else {
			r.nota("voto", m.PollUpdateMessage.GetPollCreationMessageKey().GetID(), impronte(v.GetSelectedOptions()))
		}
	}
	t := estrai(m)
	if t != nil && strings.Contains(t.testo, "RIFIUTA") {
		return whatsmeow.SendResponse{}, errors.New("rifiutato dalla prova")
	}
	time.Sleep(150 * time.Millisecond)
	if t != nil && id != "" {
		go func() {
			time.Sleep(200 * time.Millisecond)
			chi := j
			if j.Server == types.GroupServer {
				chi = marta
			}
			r.p.novita(&events.Receipt{MessageSource: types.MessageSource{Chat: j, Sender: chi, IsGroup: j.Server == types.GroupServer}, MessageIDs: []string{id}, Type: types.ReceiptTypeRead, Timestamp: time.Now()})
			switch t.testo {
			case "STICKER": // uno fermo e uno vettoriale; poi una foto che non ha piu' nessuno
				for i, n := range []string{"animato.webp", "disegno.was"} {
					b, _ := os.ReadFile(filepath.Join(os.Getenv("THECHAT_WAFINTA_STICKER"), n))
					u, _ := r.Upload(sfondo, b, whatsmeow.MediaImage)
					s := &waE2E.StickerMessage{Mimetype: new([]string{"image/webp", "application/was"}[i]), Width: new(uint32(512)), Height: new(uint32(512)), DirectPath: &u.DirectPath, MediaKey: u.MediaKey, FileSHA256: []byte{9, byte(i)}, FileEncSHA256: u.FileEncSHA256, FileLength: &u.FileLength}
					m := &waE2E.Message{StickerMessage: s}
					if i == 1 {
						m = &waE2E.Message{LottieStickerMessage: &waE2E.FutureProofMessage{Message: m}}
					}
					r.p.novita(&events.Message{Info: r.info(j, chi, r.id()), Message: m})
				}
			case "PERSA":
				m := r.fotoMsg("")
				m.ImageMessage.DirectPath = new("/v/persa")
				r.p.novita(&events.Message{Info: r.info(j, chi, r.id()), Message: m})
			case "SPARISCI": // un messaggio che poi viene cambiato, e uno che viene tolto
				a, b := r.id(), r.id()
				r.p.novita(&events.Message{Info: r.info(j, chi, a), Message: di("prima stesura")})
				r.p.novita(&events.Message{Info: r.info(j, chi, b), Message: di("da togliere")})
				r.p.novita(&events.Message{Info: r.info(j, chi, r.id()), Message: &waE2E.Message{ProtocolMessage: &waE2E.ProtocolMessage{Type: waE2E.ProtocolMessage_MESSAGE_EDIT.Enum(), Key: &waCommon.MessageKey{ID: &a}, EditedMessage: di("seconda stesura")}}})
				r.p.novita(&events.Message{Info: r.info(j, chi, r.id()), Message: &waE2E.Message{ProtocolMessage: &waE2E.ProtocolMessage{Type: waE2E.ProtocolMessage_REVOKE.Enum(), Key: &waCommon.MessageKey{ID: &b}}}})
			case "PARLAMI": // manda indietro un vocale; il file lo da' la prova
				b, _ := os.ReadFile(os.Getenv("THECHAT_WAFINTA_VOCE"))
				u, _ := r.Upload(sfondo, b, whatsmeow.MediaAudio)
				r.p.novita(&events.Message{Info: r.info(j, chi, r.id()), Message: &waE2E.Message{AudioMessage: &waE2E.AudioMessage{Mimetype: new("audio/ogg; codecs=opus"), Seconds: new(uint32(3)), PTT: new(true), DirectPath: &u.DirectPath, MediaKey: u.MediaKey, FileSHA256: u.FileSHA256, FileEncSHA256: u.FileEncSHA256, FileLength: &u.FileLength}}})
			case "FISSA":
				r.p.novita(&events.Message{Info: r.info(j, chi, r.id()), Message: &waE2E.Message{PinInChatMessage: &waE2E.PinInChatMessage{Type: waE2E.PinInChatMessage_PIN_FOR_ALL.Enum(), Key: &waCommon.MessageKey{ID: &id}}}})
			case "TELEFONO": // la persona toglie il collegamento dal telefono
				r.p.novita(&events.LoggedOut{Reason: events.ConnectFailureLoggedOut})
			case "NASCOSTO": // scopre che uno sconosciuto e' Nadia
				r.p.cli.Store.LIDs.PutLIDMapping(sfondo, ignoto, nadia)
				r.p.novita(&events.Message{Info: r.info(ignoto, ignoto, r.id()), Message: di("sono Nadia")})
			default:
				if os.Getenv("THECHAT_WAFINTA_INGLESE") == "" {
					r.p.novita(&events.Message{Info: r.info(j, chi, r.id()), Message: di("eco: " + t.testo)})
				}
			}
		}()
	}
	return whatsmeow.SendResponse{Timestamp: time.Now(), ID: id}, nil
}

func (r *reteFinta) Upload(_ context.Context, b []byte, _ whatsmeow.MediaType) (whatsmeow.UploadResponse, error) {
	v := "/v/" + r.id()
	r.m.Lock()
	r.dati[v] = b
	r.m.Unlock()
	return whatsmeow.UploadResponse{DirectPath: v, MediaKey: make([]byte, 32), FileSHA256: []byte{1}, FileEncSHA256: []byte{2}, FileLength: uint64(len(b))}, nil
}
func (r *reteFinta) UploadReader(c context.Context, a io.Reader, _ io.ReadWriteSeeker, t whatsmeow.MediaType) (whatsmeow.UploadResponse, error) {
	b, e := io.ReadAll(a)
	if e != nil {
		return whatsmeow.UploadResponse{}, e
	}
	return r.Upload(c, b, t)
}
func (r *reteFinta) DownloadMediaWithPathToFile(ctx context.Context, via string, _, _, _ []byte, _ whatsmeow.MediaType, _ string, _ bool, f whatsmeow.File) error {
	if via == "/v/persa" {
		return whatsmeow.ErrMediaDownloadFailedWith404
	}
	r.m.Lock()
	b, c := r.dati[via]
	r.m.Unlock()
	if !c {
		b = disegno(800, 600) // dopo un riavvio i file di prima non ci sono piu'
	}
	time.Sleep(200 * time.Millisecond)
	_, e := f.Write(b)
	return e
}

// IsOnWhatsApp: fuori dalla rubrica c'e' solo il numero che finisce per 99.
func (r *reteFinta) IsOnWhatsApp(_ context.Context, n []string) ([]types.IsOnWhatsAppResponse, error) {
	r.nota("numero", n[0])
	j := pn(strings.TrimPrefix(n[0], "+"))
	if n[0] == "+390000000005" { // si presenta con l'indirizzo nascosto, come succede adesso
		return []types.IsOnWhatsAppResponse{{JID: lid("770000000005"), PhoneNumber: j, IsIn: true}}, nil
	}
	return []types.IsOnWhatsAppResponse{{JID: j, PhoneNumber: j, IsIn: strings.HasSuffix(n[0], "99")}}, nil
}

// Ritrova: del preferito 5 e' scaduto solo l'indirizzo.
func (r *reteFinta) Ritrova(_ context.Context, sha []byte, mms string) (string, error) {
	if !bytes.Equal(sha, []byte{5}) {
		return "", nil
	}
	r.nota("ritrova", mms)
	return *r.mio(5, "animato.webp").DirectPath, nil
}
func (r *reteFinta) MarkRead(_ context.Context, ids []types.MessageID, _ time.Time, chat, chi types.JID, x ...types.ReceiptType) error {
	r.nota(map[bool]string{true: "ascoltato", false: "letto"}[len(x) > 0 && x[0] == types.ReceiptTypePlayed], chat.String(), chi.String(), ids)
	return nil
}
func (r *reteFinta) SendPresence(_ context.Context, s types.Presence) error {
	r.nota("presenza", string(s))
	return nil
}
func (r *reteFinta) SubscribePresence(_ context.Context, j types.JID) error {
	r.nota("segue", j.String())
	r.p.novita(&events.Presence{From: j})
	return nil
}
func (r *reteFinta) SendAppState(_ context.Context, a appstate.PatchInfo) error {
	for _, m := range a.Mutations {
		r.nota("stato", m.Index, m.Value)
	}
	return nil
}
func (r *reteFinta) SendMediaRetryReceipt(_ context.Context, i *types.MessageInfo, _ []byte) error {
	go func() {
		time.Sleep(300 * time.Millisecond)
		r.p.novita(&events.MediaRetry{MessageID: i.ID, ChatID: i.Chat, Error: &events.MediaRetryError{Code: 2}})
	}()
	return nil
}
func (r *reteFinta) SendPeerMessage(_ context.Context, m *waE2E.Message) (whatsmeow.SendResponse, error) {
	q := m.GetProtocolMessage().GetPeerDataOperationRequestMessage()
	id := r.id()
	switch q.GetPeerDataOperationRequestType() {
	case waE2E.PeerDataOperationRequestType_SEND_RECENT_STICKER_BOOTSTRAP: // due recenti: uno e' anche fra i preferiti
		r.nota("recenti")
		go r.p.novita(&events.HistorySync{Data: &waHistorySync.HistorySync{SyncType: waHistorySync.HistorySync_NON_BLOCKING_DATA.Enum(), RecentStickers: []*waHistorySync.StickerMetadata{r.mio(1, "fermo.webp"), r.mio(4, "disegno.was")}}})
		return whatsmeow.SendResponse{ID: id}, nil
	case waE2E.PeerDataOperationRequestType_UPLOAD_STICKER: // il 3 non ce l'ha piu' nessuno
		var esiti []*waE2E.PeerDataOperationRequestResponseMessage_PeerDataOperationResult
		r.nota("ricarica", len(q.GetRequestStickerReupload()))
		for _, k := range q.GetRequestStickerReupload() {
			sha := k.GetFileSHA256()
			x := &waE2E.PeerDataOperationRequestResponseMessage_PeerDataOperationResult{MediaUploadResult: waMmsRetry.MediaRetryNotification_NOT_FOUND.Enum()}
			if s := r.mio(2, "animato.webp"); base64.StdEncoding.EncodeToString(s.FileSHA256) == sha {
				x = &waE2E.PeerDataOperationRequestResponseMessage_PeerDataOperationResult{MediaUploadResult: waMmsRetry.MediaRetryNotification_SUCCESS.Enum(), StickerMessage: &waE2E.StickerMessage{FileSHA256: s.FileSHA256, FileEncSHA256: s.FileEncSHA256, MediaKey: s.MediaKey, DirectPath: s.DirectPath}}
			}
			esiti = append(esiti, x)
		}
		go func() {
			time.Sleep(100 * time.Millisecond)
			i := r.info(marta, marta, r.id())
			i.IsFromMe = true
			r.p.novita(&events.Message{Info: i, Message: &waE2E.Message{ProtocolMessage: &waE2E.ProtocolMessage{Type: waE2E.ProtocolMessage_PEER_DATA_OPERATION_REQUEST_RESPONSE_MESSAGE.Enum(), PeerDataOperationRequestResponseMessage: &waE2E.PeerDataOperationRequestResponseMessage{PeerDataOperationRequestType: q.PeerDataOperationRequestType, StanzaID: &id, PeerDataOperationResult: esiti}}}})
		}()
		return whatsmeow.SendResponse{ID: id}, nil
	}
	k := q.GetHistorySyncOnDemandRequest()
	r.nota("storia", k.GetChatJID(), k.GetOldestMsgID())
	if k.GetOldestMsgID() == "M1" {
		go func() {
			time.Sleep(200 * time.Millisecond)
			r.p.novita(&events.HistorySync{Data: &waHistorySync.HistorySync{SyncType: waHistorySync.HistorySync_ON_DEMAND.Enum(), Conversations: []*waHistorySync.Conversation{{ID: new(marta.String()), Messages: []*waHistorySync.HistorySyncMsg{r.web(marta, marta, "M0", 60*time.Hour, di("messaggio vecchio dal telefono"))}}}}})
		}()
	}
	return whatsmeow.SendResponse{}, nil
}

// mio: uno sticker della persona, gia' caricato.
func (r *reteFinta) mio(n byte, nome string) *waHistorySync.StickerMetadata {
	b, _ := os.ReadFile(filepath.Join(os.Getenv("THECHAT_WAFINTA_STICKER"), nome))
	u, _ := r.Upload(sfondo, b, whatsmeow.MediaImage)
	return &waHistorySync.StickerMetadata{FileSHA256: bytes.Repeat([]byte{n}, 32), FileEncSHA256: u.FileEncSHA256, MediaKey: u.MediaKey, DirectPath: &u.DirectPath, FileLength: &u.FileLength, Mimetype: new(map[bool]string{true: "application/was", false: "image/webp"}[strings.HasSuffix(nome, ".was")]),
		Width: new(uint32(512)), Height: new(uint32(512)), IsLottie: new(strings.HasSuffix(nome, ".was")), LastStickerSentTS: new(time.Now().Unix() - int64(n)*60)}
}

// Quattro preferiti: il 2 e il 3 il server li ha buttati, del 5 e' scaduto l'indirizzo.
func (r *reteFinta) FetchAppState(_ context.Context, quale appstate.WAPatchName, _, _ bool) error {
	r.nota("impostazioni", string(quale))
	if os.Getenv("THECHAT_WAFINTA_STICKER") == "" {
		return nil
	}
	for _, n := range []byte{1, 2, 3, 5} {
		s := r.mio(n, "fermo.webp")
		if n > 1 {
			s.DirectPath = new("/v/persa")
		}
		if n == 5 {
			s.FileEncSHA256 = []byte{5}
		}
		r.p.novita(&events.AppState{Index: []string{appstate.IndexFavoriteSticker, base64.StdEncoding.EncodeToString(s.FileSHA256)}, SyncActionValue: &waSyncAction.SyncActionValue{StickerAction: &waSyncAction.StickerAction{IsFavorite: new(true), FileEncSHA256: s.FileEncSHA256, MediaKey: s.MediaKey, DirectPath: s.DirectPath, Mimetype: s.Mimetype, Width: s.Width, Height: s.Height, FileLength: s.FileLength}}})
	}
	r.p.novita(&events.Pin{JID: marta, FromFullSync: true, Action: &waSyncAction.PinAction{Pinned: new(false)}})
	return nil
}
func (r *reteFinta) GetJoinedGroups(context.Context) ([]*types.GroupInfo, error) {
	g, _ := r.GetGroupInfo(sfondo, gita)
	return []*types.GroupInfo{g}, nil
}
func (r *reteFinta) GetGroupInfo(_ context.Context, j types.JID) (*types.GroupInfo, error) {
	return &types.GroupInfo{JID: j, GroupName: types.GroupName{Name: in("Gita al lago")}, ParticipantCount: 3}, nil
}
func (r *reteFinta) GetProfilePictureInfo(context.Context, types.JID, *whatsmeow.GetProfilePictureParams) (*types.ProfilePictureInfo, error) {
	return nil, whatsmeow.ErrProfilePictureNotSet
}
func (r *reteFinta) LeaveGroup(_ context.Context, j types.JID) error {
	r.nota("lascia", j.String())
	return nil
}
func (r *reteFinta) Logout(context.Context) error {
	r.nota("uscita")
	return r.p.cli.Store.Delete(sfondo)
}
