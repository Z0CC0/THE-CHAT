package main

// LE RICHIESTE del motore, coi nomi di TDLib.

import (
	"context"
	"encoding/base64"
	"errors"
	"io"
	"mime"
	"net/http"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"time"

	"go.mau.fi/whatsmeow"
	"go.mau.fi/whatsmeow/appstate"
	"go.mau.fi/whatsmeow/proto/waCommon"
	"go.mau.fi/whatsmeow/proto/waE2E"
	"go.mau.fi/whatsmeow/proto/waSyncAction"
	"go.mau.fi/whatsmeow/types"
	"google.golang.org/protobuf/proto"
)

// Rete e' cio' che si usa di whatsmeow: le prove ne mettono una finta.
type Rete interface {
	Connect() error
	GetQRChannel(context.Context) (<-chan whatsmeow.QRChannelItem, error)
	Logout(context.Context) error
	LeaveGroup(context.Context, types.JID) error
	SendMessage(context.Context, types.JID, *waE2E.Message, ...whatsmeow.SendRequestExtra) (whatsmeow.SendResponse, error)
	Upload(context.Context, []byte, whatsmeow.MediaType) (whatsmeow.UploadResponse, error)
	UploadReader(ctx context.Context, da io.Reader, prova io.ReadWriteSeeker, t whatsmeow.MediaType) (whatsmeow.UploadResponse, error)
	DownloadMediaWithPathToFile(ctx context.Context, via string, shaCifrato, sha, chiave []byte, t whatsmeow.MediaType, mms string, senza bool, f whatsmeow.File) error
	MarkRead(ctx context.Context, ids []types.MessageID, t time.Time, chat, chi types.JID, x ...types.ReceiptType) error
	SendPresence(context.Context, types.Presence) error
	SubscribePresence(context.Context, types.JID) error
	SendAppState(context.Context, appstate.PatchInfo) error
	SendMediaRetryReceipt(context.Context, *types.MessageInfo, []byte) error
	SendPeerMessage(context.Context, *waE2E.Message) (whatsmeow.SendResponse, error)
	IsOnWhatsApp(context.Context, []string) ([]types.IsOnWhatsAppResponse, error)
	Ritrova(ctx context.Context, shaCifrato []byte, mms string) (string, error)
	FetchAppState(ctx context.Context, quale appstate.WAPatchName, tutto, soloSeManca bool) error
	GetJoinedGroups(context.Context) ([]*types.GroupInfo, error)
	GetGroupInfo(context.Context, types.JID) (*types.GroupInfo, error)
	GetProfilePictureInfo(context.Context, types.JID, *whatsmeow.GetProfilePictureParams) (*types.ProfilePictureInfo, error)
}

func (p *Ponte) richiesta(o O) {
	switch tipo(o) {
	case "sendMessage": // l'ordine di scrittura e' l'ordine di invio
		r, e := p.manda(o)
		rispondi(o, r, e)
	case "forwardMessages":
		r, e := p.inoltra(o)
		rispondi(o, r, e)
	case "openChat", "closeChat", "setOption", "setChatDraftMessage": // non aspettano la rete, e conta l'ordine
		r, e := p.esegui(o)
		rispondi(o, r, e)
	case "setTdlibParameters":
		rispondi(o, nil, p.parametri(o))
	case "getOption": // un cliente nuovo comincia cosi'
		p.mu.Lock()
		vuoto := p.db == nil
		p.mu.Unlock()
		if vuoto {
			p.accesso(O{"@type": "authorizationStateWaitTdlibParameters"})
		}
		rispondi(o, nil, nil)
	default:
		go func() {
			r, e := p.esegui(o)
			rispondi(o, r, e)
		}()
	}
}

func (p *Ponte) esegui(o O) (O, error) {
	switch tipo(o) { // senza lucchetto: aspettano la rete, o finiscono tutto
	case "requestQrCodeAuthentication":
		return nil, p.chiediQR()
	case "close":
		p.chiudi()
		return nil, nil
	case "logOut":
		if p.cli == nil {
			return nil, Guasto{400, "WhatsApp non è collegato"}
		}
		ctx, basta := context.WithTimeout(sfondo, 20*time.Second)
		defer basta()
		if e := p.rete.Logout(ctx); e != nil {
			return nil, e
		}
		go p.uscito()
		return nil, nil
	case "downloadFile":
		return p.chiediFile(o)
	case "createPrivateChat":
		return p.apriContatto(txt(o, "jid"), si(o, "puo_cercare"))
	case "searchContacts":
		return p.cercaContatti(txt(o, "query"), int(min(max(num(o, "limit"), 1), 100)))
	}
	p.mu.Lock()
	sbloccato := false
	fuori := func() { sbloccato = true; p.mu.Unlock() }
	defer func() {
		if !sbloccato {
			p.mu.Unlock()
		}
	}()
	if p.db == nil || !p.pronto {
		return nil, Guasto{401, "WhatsApp non è collegato: si entra dalla finestra"}
	}
	var c *Chat
	if _, si := o["chat_id"]; si {
		if c = p.chat[num(o, "chat_id")]; c == nil {
			return nil, Guasto{404, "la chat non c'è"}
		}
	}
	switch tipo(o) {
	case "loadChats":
		return nil, Guasto{404, "sono già tutte qui"}
	case "getChat":
		return p.formaChat(c), nil
	case "getChatHistory":
		da, quanti := num(o, "from_message_id"), min(max(num(o, "limit"), 1), 100)
		if da == 0 {
			da = 1 << 62
		}
		// un offset negativo chiede anche i messaggi dopo
		if dopo := min(-num(o, "offset"), quanti); dopo > 0 {
			v := p.messaggi("chat=? and id>? order by id limit ?", c.ID, da, dopo)
			slices.Reverse(v)
			return p.formaMsgs(append(v, p.messaggi("chat=? and id<=? order by id desc limit ?", c.ID, da, quanti-dopo)...)), nil
		}
		v := p.messaggi("chat=? and id<? order by id desc limit ?", c.ID, da, quanti)
		if int64(len(v)) < quanti && !si(o, "only_local") {
			p.altraStoria(c)
		}
		return p.formaMsgs(v), nil
	case "getMessage":
		m := p.messaggio(c.ID, num(o, "message_id"))
		if m == nil {
			return nil, Guasto{404, "il messaggio non c'è"}
		}
		p.presenta(m.Autore)
		return p.formaMsg(m), nil
	case "getMessageProperties":
		m := p.messaggio(c.ID, num(o, "message_id"))
		if m == nil {
			return nil, Guasto{404, "il messaggio non c'è"}
		}
		eta := time.Now().Unix() - m.Data
		return O{"@type": "messageProperties", "can_be_edited": m.Mio && m.Tipo == "testo" && m.Stato == 0 && eta < 15*60, "can_be_deleted_for_all_users": m.Mio && m.Stato == 0 && eta < 2*86400+12*3600, "can_be_deleted_only_for_self": true,
			"can_be_forwarded": m.Stato == 0 && inoltrabile[m.Tipo], "can_be_pinned": m.Stato == 0 && !c.Fuori}, nil
	case "searchChatMessages", "searchMessages":
		q := "%" + strings.NewReplacer(`\`, `\\`, `%`, `\%`, `_`, `\_`).Replace(txt(o, "query")) + "%"
		quanti := min(max(num(o, "limit"), 1), 100)
		if c != nil && tipo(ogg(o, "filter")) == "searchMessagesFilterPinned" {
			return p.formaMsgs(p.messaggi(`chat=? and fissato>? order by id desc limit ?`, c.ID, time.Now().Unix(), quanti)), nil
		}
		if c != nil {
			return p.formaMsgs(p.messaggi(`chat=? and testo like ? escape '\' order by id desc limit ?`, c.ID, q, quanti)), nil
		}
		return p.formaMsgs(p.messaggi(`testo like ? escape '\' order by id desc limit ?`, q, quanti)), nil
	case "sql":
		return p.sql(txt(o, "query"), min(max(num(o, "limit"), 1), 1000))
	case "getRecentStickers":
		return p.stickerVisti(), nil
	case "getFavoriteStickers":
		return p.stickerPreferiti(), nil
	case "getStorageStatisticsFast":
		return p.spazio(), nil
	case "optimizeStorage":
		return p.svuota(o), nil
	case "cancelDownloadFile":
		if t := p.traffico[num(o, "file_id")]; t != nil && t.ferma != nil {
			t.ferma()
		}
		return nil, nil
	case "openChat":
		p.guardata = c.ID
		if p.presente && !c.Gruppo {
			r, chi := p.rete, c.JID
			go r.SubscribePresence(sfondo, chi)
		}
		return nil, nil
	case "closeChat":
		if p.guardata == c.ID {
			p.guardata = 0
			p.presenza(false)
		}
		return nil, nil
	case "setOption":
		if txt(o, "name") == "online" {
			p.presenza(si(ogg(o, "value"), "value") && p.guardata != 0)
		}
		if nuove := ogg(o, "value"); txt(o, "name") == "parole" { // cambiata la lingua
			prima := parola("numero nascosto")
			parole.Store(&nuove)
			for id, n := range p.nomi {
				if n == prima {
					p.rinomina(id)
				}
			}
		}
		return nil, nil
	case "setChatDraftMessage": // WhatsApp non ha bozze fra dispositivi: resta su questo PC
		c.Bozza = txt(ogg(ogg(ogg(o, "draft_message"), "content"), "text"), "text")
		p.salva(c)
		manda("updateChatDraftMessage", O{"chat_id": c.ID, "draft_message": c.bozza(), "positions": c.posizioni()})
		return nil, nil
	case "viewMessages":
		f := p.visti(c, numeri(o, "message_ids"))
		fuori()
		return nil, f()
	case "openMessageContent": // un vocale ascoltato: chi l'ha mandato lo vede
		m := p.messaggio(c.ID, num(o, "message_id"))
		r, j := p.rete, c.JID
		fuori()
		if m == nil || m.Mio || m.Tipo != "vocale" {
			return nil, nil
		}
		chi, _ := types.ParseJID(m.Indirizzo)
		return nil, r.MarkRead(sfondo, []types.MessageID{m.WID}, time.Now(), j, chi, types.ReceiptTypePlayed)
	case "toggleChatIsMarkedAsUnread":
		si := si(o, "is_marked_as_unread")
		t, k := p.chiaveUltimo(c)
		r, j := p.rete, c.JID
		fuori()
		if e := r.SendAppState(sfondo, appstate.BuildMarkChatAsRead(j, !si, t, k)); e != nil {
			return nil, e
		}
		p.mu.Lock()
		p.segna(c, si)
		p.mu.Unlock()
		return nil, nil
	case "toggleChatIsPinned":
		si := si(o, "is_pinned")
		r, j := p.rete, c.JID
		fuori()
		if e := r.SendAppState(sfondo, appstate.BuildPin(j, si)); e != nil {
			return nil, e
		}
		p.mu.Lock()
		if c.Fissata = 0; si {
			c.Fissata = time.Now().Unix()
		}
		p.spostata(c)
		p.mu.Unlock()
		return nil, nil
	case "addChatToList":
		si := tipo(ogg(o, "chat_list")) == "chatListArchive"
		t, k := p.chiaveUltimo(c)
		r, j := p.rete, c.JID
		fuori()
		if e := r.SendAppState(sfondo, appstate.BuildArchive(j, si, t, k)); e != nil {
			return nil, e
		}
		p.mu.Lock()
		if c.Arch = si; si {
			c.Fissata = 0
		}
		p.spostata(c)
		p.mu.Unlock()
		return nil, nil
	case "leaveChat":
		if !c.Gruppo || c.Fuori {
			return nil, Guasto{400, "non fai parte di questo gruppo"}
		}
		r, j := p.rete, c.JID
		fuori()
		if e := r.LeaveGroup(sfondo, j); e != nil {
			return nil, e
		}
		p.mu.Lock()
		p.lasciato(c, true)
		p.mu.Unlock()
		return nil, nil
	case "deleteChatHistory":
		t, k := p.chiaveUltimo(c)
		r, j, fino := p.rete, c.JID, time.Now().Unix()
		if t.IsZero() {
			t = time.Now()
		}
		fuori()
		if e := r.SendAppState(sfondo, appstate.BuildDeleteChat(j, t, k, true)); e != nil {
			return nil, e
		}
		p.mu.Lock()
		p.svuotaChat(c, fino, true)
		p.mu.Unlock()
		return nil, nil
	case "pinChatMessage", "unpinChatMessage":
		m := p.messaggio(c.ID, num(o, "message_id"))
		if m == nil {
			return nil, Guasto{404, "il messaggio non c'è"}
		}
		chi, _ := types.ParseJID(m.Indirizzo)
		if m.Mio {
			chi = types.EmptyJID
		}
		const giorni30 = 30 * 86400
		t, dura, fino := waE2E.PinInChatMessage_UNPIN_FOR_ALL, uint32(0), int64(0)
		if tipo(o) == "pinChatMessage" {
			t, dura, fino = waE2E.PinInChatMessage_PIN_FOR_ALL, giorni30, time.Now().Unix()+giorni30
		}
		r, j := p.rete, c.JID
		x := &waE2E.Message{PinInChatMessage: &waE2E.PinInChatMessage{Key: p.cli.BuildMessageKey(j, chi, m.WID), Type: &t, SenderTimestampMS: new(time.Now().UnixMilli())}, MessageContextInfo: &waE2E.MessageContextInfo{MessageAddOnDurationInSecs: &dura}}
		fuori()
		if _, e := r.SendMessage(sfondo, j, x); e != nil {
			return nil, e
		}
		p.mu.Lock()
		p.fissa(c, m.WID, fino)
		p.mu.Unlock()
		return nil, nil
	case "setChatNotificationSettings":
		n := num(ogg(o, "notification_settings"), "mute_for")
		d := time.Duration(n) * time.Second
		if n >= 366*86400 {
			d = 0 // per sempre
		}
		r, j := p.rete, c.JID
		fuori()
		if e := r.SendAppState(sfondo, appstate.BuildMute(j, n > 0, d)); e != nil {
			return nil, e
		}
		p.mu.Lock()
		switch {
		case n <= 0:
			c.Muta = 0
		case d == 0:
			c.Muta = -1
		default:
			c.Muta = time.Now().Unix() + n
		}
		p.salva(c)
		manda("updateChatNotificationSettings", O{"chat_id": c.ID, "notification_settings": c.avvisi()})
		p.mu.Unlock()
		return nil, nil
	case "editMessageText", "addMessageReaction", "removeMessageReaction":
		m := p.messaggio(c.ID, num(o, "message_id"))
		if m == nil {
			return nil, Guasto{404, "il messaggio non c'è"}
		}
		chi, _ := types.ParseJID(m.Indirizzo)
		if m.Mio {
			chi = types.EmptyJID
		}
		r, j, io := p.rete, c.JID, p.io
		if tipo(o) == "editMessageText" {
			if time.Now().Unix()-m.Data >= 15*60 {
				return nil, Guasto{400, "WhatsApp lascia cambiare un messaggio solo per 15 minuti"}
			}
			t := txt(ogg(ogg(o, "input_message_content"), "text"), "text")
			nuovo := &waE2E.Message{Conversation: &t}
			fuori()
			if _, e := r.SendMessage(sfondo, j, p.cli.BuildEdit(j, m.WID, nuovo)); e != nil {
				return nil, e
			}
			p.mu.Lock()
			p.modifica(c, m.WID, nuovo, time.Now().Unix())
			p.mu.Unlock()
			return nil, nil
		}
		emoji := txt(ogg(o, "reaction_type"), "emoji")
		if tipo(o) == "removeMessageReaction" {
			emoji = ""
		}
		fuori()
		if _, e := r.SendMessage(sfondo, j, p.cli.BuildReaction(j, chi, m.WID, emoji)); e != nil {
			return nil, e
		}
		p.mu.Lock()
		p.reagisce(c, m.WID, io, emoji)
		manda("updateMessageInteractionInfo", O{"chat_id": c.ID, "message_id": m.ID})
		p.mu.Unlock()
		return nil, nil
	case "setPollAnswer":
		m := p.messaggio(c.ID, num(o, "message_id"))
		if m == nil {
			return nil, Guasto{404, "il messaggio non c'è"}
		}
		i, scelti, e := p.vota(c, m, numeri(o, "option_ids"))
		if e != nil {
			return nil, e
		}
		r, j := p.rete, c.JID
		fuori()
		x, e := p.cli.BuildPollVote(sfondo, i, scelti)
		if errors.Is(e, whatsmeow.ErrOriginalMessageSecretNotFound) {
			return nil, Guasto{400, "di questo sondaggio manca la chiave: si vota solo dal telefono"}
		} else if e != nil {
			return nil, e
		}
		if _, e := r.SendMessage(sfondo, j, x); e != nil {
			return nil, e
		}
		p.mu.Lock()
		p.votato(c, m.WID, p.io, whatsmeow.HashPollOptions(scelti), x.GetPollUpdateMessage().GetSenderTimestampMS())
		p.mostraVoti(c, m.WID)
		p.mu.Unlock()
		return nil, nil
	case "deleteMessages":
		var v []*Msg
		for _, id := range numeri(o, "message_ids") {
			if m := p.messaggio(c.ID, id); m != nil {
				v = append(v, m)
			}
		}
		r, j, tutti := p.rete, c.JID, si(o, "revoke")
		fuori()
		for _, m := range v {
			var e error
			if tutti {
				_, e = r.SendMessage(sfondo, j, p.cli.BuildRevoke(j, types.EmptyJID, m.WID))
			} else if m.Stato != 2 { // uno mai partito c'e' solo qui
				e = r.SendAppState(sfondo, soloPerMe(c, m))
			}
			if e != nil {
				return nil, e
			}
			p.mu.Lock()
			p.elimina(c, m.WID)
			p.mu.Unlock()
		}
		return nil, nil
	}
	return nil, Guasto{400, "WhatsApp non ha questa funzione"}
}

func soloPerMe(c *Chat, m *Msg) appstate.PatchInfo {
	mio, chi := "0", "0"
	if m.Mio {
		mio = "1"
	} else if c.Gruppo {
		chi = m.Indirizzo
	}
	return appstate.PatchInfo{Type: appstate.WAPatchRegularHigh, Mutations: []appstate.MutationInfo{{
		Index: []string{appstate.IndexDeleteMessageForMe, c.JID.String(), m.WID, mio, chi}, Version: 3,
		Value: &waSyncAction.SyncActionValue{DeleteMessageForMeAction: &waSyncAction.DeleteMessageForMeAction{DeleteMedia: new(true), MessageTimestamp: &m.Data}},
	}}}
}

func (p *Ponte) chiaveUltimo(c *Chat) (time.Time, *waCommon.MessageKey) {
	m := p.ultimo(c.ID)
	if m == nil {
		return time.Time{}, nil
	}
	chi, _ := types.ParseJID(m.Indirizzo)
	if m.Mio {
		chi = types.EmptyJID
	}
	return time.Unix(m.Data, 0), p.cli.BuildMessageKey(c.JID, chi, m.WID)
}

// visti segna letti i messaggi che la persona ha davanti, fino al piu' recente fra quelli detti.
func (p *Ponte) visti(c *Chat, ids []int64) func() error {
	fino := int64(0)
	for _, id := range ids {
		fino = max(fino, id)
	}
	per := map[string][]types.MessageID{}
	for _, m := range p.messaggi("chat=? and id>? and id<=? and mio=0", c.ID, c.LettiMe, fino) {
		per[m.Indirizzo] = append(per[m.Indirizzo], m.WID)
	}
	p.letti(c, fino)
	r, j := p.rete, c.JID
	return func() (e error) {
		for chi, v := range per { // una ricevuta per autore
			s, _ := types.ParseJID(chi)
			if x := r.MarkRead(sfondo, v, time.Now(), j, s); x != nil {
				e = x
			}
		}
		return
	}
}

// altraStoria chiede al telefono i messaggi piu' vecchi di quelli in archivio: arrivano dopo, con le novita'.
func (p *Ponte) altraStoria(c *Chat) {
	v := p.messaggi("chat=? order by id limit 1", c.ID)
	if len(v) == 0 || p.chiesti[c.ID] == v[0].ID {
		return
	}
	p.chiesti[c.ID] = v[0].ID
	m := v[0]
	chi, _ := types.ParseJID(m.Indirizzo)
	i := &types.MessageInfo{ID: m.WID, Timestamp: time.Unix(m.Data, 0), MessageSource: types.MessageSource{Chat: c.JID, Sender: chi, IsFromMe: m.Mio, IsGroup: c.Gruppo}}
	r, x := p.rete, p.cli.BuildHistorySyncRequest(i, 50)
	go r.SendPeerMessage(sfondo, x)
}

func (p *Ponte) chiediFile(o O) (O, error) {
	id := num(o, "file_id")
	t, e := p.scarica(id)
	if e != nil {
		return nil, e
	}
	if t != nil && si(o, "synchronous") {
		<-t.finito
		if t.esito != nil {
			return nil, t.esito
		}
	}
	p.mu.Lock()
	defer p.mu.Unlock()
	return p.formaFile(p.file(id)), nil
}

// ---- mandare un messaggio

func (p *Ponte) manda(o O) (O, error) {
	p.mu.Lock()
	defer p.mu.Unlock()
	if !p.pronto {
		return nil, Guasto{401, "WhatsApp non è collegato: si entra dalla finestra"}
	}
	c := p.chat[num(o, "chat_id")]
	if c == nil {
		return nil, Guasto{404, "la chat non c'è"}
	}
	in := ogg(o, "input_message_content")
	m := &Msg{Chat: c.ID, WID: p.cli.GenerateMessageID(), Autore: p.io, Indirizzo: p.cli.Store.GetJID().ToNonAD().String(), Mio: true, Data: time.Now().Unix(), Tipo: "testo", Testo: txt(ogg(in, "text"), "text"), Stato: 1}
	var f *File
	var dati []byte
	percorso := ""
	var pronto, suo = (*waE2E.Message)(nil), (*File)(nil)
	vecchio := false
	if tipo(in) == "inputMessageSticker" {
		x, s, data, e := p.unoSticker(num(ogg(ogg(in, "sticker"), "sticker"), "id"))
		if e != nil {
			return nil, e
		}
		n := *s
		f, suo, pronto, vecchio = &n, s, x, data < time.Now().Unix()-fresco
		f.ID, f.Chat, f.WID, f.Percorso, m.Tipo = 0, c.ID, m.WID, "", "sticker"
		p.salvaFile(f)
		m.File = f.ID
	} else if tipo(in) == "inputMessagePoll" {
		m.Tipo, m.Testo = "sondaggio", txt(ogg(in, "question"), "text")
		pronto = p.nuovoSondaggio(in)
	} else if tipo(in) != "inputMessageText" {
		m.Testo = txt(ogg(in, "caption"), "text")
		for _, k := range []string{"photo", "document", "animation"} {
			if x := ogg(in, k); x != nil {
				percorso = txt(ogg(x, k), "path")
			}
		}
		voce := ogg(in, "voice_note")
		if voce != nil {
			percorso = txt(ogg(voce, "voice_note"), "path")
		}
		i, e := os.Stat(percorso)
		if e != nil {
			return nil, Guasto{400, "il file non si apre"}
		}
		if i.Size() > 2<<30 {
			return nil, Guasto{400, "WhatsApp accetta file fino a 2 GB"}
		}
		m.Tipo = "file"
		f = &File{Chat: c.ID, WID: m.WID, Genere: "file", Nome: filepath.Base(percorso), Mime: mimeDi(percorso), Byte: i.Size(), Percorso: percorso}
		if tipo(in) == "inputMessagePhoto" && i.Size() <= 32<<20 {
			if b, e := os.ReadFile(percorso); e == nil {
				var l, h int
				if dati, l, h, m.Mini = preparaFoto(b); dati != nil {
					m.Tipo, f.Genere, f.Largo, f.Alto, f.Mime = "foto", "foto", int64(l), int64(h), "image/jpeg"
				}
			}
		}
		if tipo(in) == "inputMessageVoiceNote" {
			m.Tipo, f.Genere, f.Largo, f.Mime = "vocale", "vocale", num(voce, "duration"), "audio/ogg; codecs=opus"
			f.Onda, _ = base64.StdEncoding.DecodeString(txt(voce, "waveform"))
		}
		p.salvaFile(f)
		m.File = f.ID
		p.traffico[f.ID] = &Traffico{sale: true}
	}
	var cx *waE2E.ContextInfo
	if q := p.messaggio(c.ID, num(ogg(o, "reply_to"), "message_id")); q != nil {
		m.Risponde = q.WID
		x := &waE2E.Message{}
		var crudo []byte
		if !p.una("select crudo from messaggio where chat=? and id=?", []any{c.ID, q.ID}, &crudo) || proto.Unmarshal(crudo, x) != nil || len(crudo) == 0 {
			x.Conversation = &q.Testo
		}
		cx = &waE2E.ContextInfo{StanzaID: &q.WID, Participant: &q.Indirizzo, QuotedMessage: x}
	}
	if c.Effimeri > 0 { // nella chat i messaggi scadono: anche questo
		if cx == nil {
			cx = &waE2E.ContextInfo{}
		}
		cx.Expiration = new(uint32(c.Effimeri))
		m.Scade = m.Data + c.Effimeri
	}
	m.ID = p.nuovoId(c.ID, m.Data)
	if m.Tipo == "testo" {
		m.Crudo = citabile(&waE2E.Message{Conversation: &m.Testo})
	}
	if pronto != nil {
		if s := pronto.PollCreationMessage; s != nil {
			s.ContextInfo = cx
		} else if s := pronto.StickerMessage; s != nil {
			s.ContextInfo = cx
		} else {
			pronto.LottieStickerMessage.Message.StickerMessage.ContextInfo = cx
		}
		m.Crudo = citabile(pronto)
	}
	p.scriviMsg(m)
	c.Ultimo, c.LettiMe = m.Data, max(c.LettiMe, m.ID)
	if in["clear_draft"] == true || f != nil {
		if c.Bozza != "" {
			c.Bozza = ""
			manda("updateChatDraftMessage", O{"chat_id": c.ID, "draft_message": nil, "positions": c.posizioni()})
		}
	}
	p.conta(c)
	p.salva(c)
	p.mostraUltimo(c)
	p.mostraLetti(c)
	p.invii <- func() {
		p.spedisci(c, m, f, func() (*waE2E.Message, error) {
			if pronto == nil {
				return p.componi(m, f, dati, percorso, cx)
			}
			if vecchio {
				if e := p.ricarica(suo, f); e != nil {
					return nil, e
				}
				rimanda(pronto, f)
				if s := pronto.StickerMessage; s != nil && suo.Chat == 0 {
					p.mu.Lock()
					qui := p.file(suo.ID)
					p.mu.Unlock()
					if qui != nil {
						s.IsAnimated = new(animato(qui.Percorso))
					}
				}
			}
			return pronto, nil
		})
	}
	return p.formaMsg(m), nil
}

func (p *Ponte) componi(m *Msg, f *File, dati []byte, percorso string, cx *waE2E.ContextInfo) (x *waE2E.Message, e error) {
	if f == nil {
		if cx == nil {
			x = &waE2E.Message{Conversation: &m.Testo}
		} else {
			x = &waE2E.Message{ExtendedTextMessage: &waE2E.ExtendedTextMessage{Text: &m.Testo, ContextInfo: cx}}
		}
	} else {
		fine := make(chan struct{})
		p.mu.Lock()
		t := p.traffico[f.ID]
		p.mu.Unlock()
		if t != nil {
			go p.racconta(f, t, fine)
		}
		e = p.carica(sfondo, f, dati, percorso)
		close(fine)
		n := uint64(f.Byte)
		if f.Genere == "foto" {
			x = &waE2E.Message{ImageMessage: &waE2E.ImageMessage{Mimetype: &f.Mime, Caption: vuoto(m.Testo), Width: new(uint32(f.Largo)), Height: new(uint32(f.Alto)), JPEGThumbnail: m.Mini, ContextInfo: cx,
				URL: new("https://mmg.whatsapp.net" + f.Via), DirectPath: &f.Via, MediaKey: f.Chiave, FileSHA256: f.Sha, FileEncSHA256: f.ShaCifra, FileLength: &n}}
		} else if f.Genere == "vocale" {
			x = &waE2E.Message{AudioMessage: &waE2E.AudioMessage{Mimetype: &f.Mime, Seconds: new(uint32(f.Largo)), PTT: new(true), Waveform: f.Onda, ContextInfo: cx,
				URL: new("https://mmg.whatsapp.net" + f.Via), DirectPath: &f.Via, MediaKey: f.Chiave, FileSHA256: f.Sha, FileEncSHA256: f.ShaCifra, FileLength: &n}}
		} else {
			x = &waE2E.Message{DocumentMessage: &waE2E.DocumentMessage{Mimetype: &f.Mime, Caption: vuoto(m.Testo), Title: &f.Nome, FileName: &f.Nome, ContextInfo: cx,
				URL: new("https://mmg.whatsapp.net" + f.Via), DirectPath: &f.Via, MediaKey: f.Chiave, FileSHA256: f.Sha, FileEncSHA256: f.ShaCifra, FileLength: &n}}
			if m.Testo != "" {
				x = &waE2E.Message{DocumentWithCaptionMessage: &waE2E.FutureProofMessage{Message: x}}
			}
		}
	}
	return
}

func (p *Ponte) spedisci(c *Chat, m *Msg, f *File, prepara func() (*waE2E.Message, error)) {
	x, e := prepara()
	if e == nil {
		_, e = p.rete.SendMessage(sfondo, c.JID, x, whatsmeow.SendRequestExtra{ID: m.WID})
	}
	p.mu.Lock()
	defer p.mu.Unlock()
	if f != nil {
		delete(p.traffico, f.ID)
	}
	if p.db == nil {
		return
	}
	m.Stato = 0
	quale := "updateMessageSendSucceeded"
	if e != nil {
		m.Stato, quale = 2, "updateMessageSendFailed"
	}
	if e == nil {
		if f != nil {
			p.salvaFile(f)
		}
		p.fai("update messaggio set crudo=? where chat=? and id=?", citabile(x), m.Chat, m.ID)
	}
	p.fai("update messaggio set stato=? where chat=? and id=?", m.Stato, m.Chat, m.ID)
	o := O{"chat_id": m.Chat, "message": p.formaMsg(m), "old_message_id": m.ID}
	if e != nil {
		o["error"] = O{"@type": "error", "code": 500, "message": e.Error()}
	}
	manda(quale, o)
	p.mostraUltimo(c)
}

func vuoto(t string) *string {
	if t == "" {
		return nil
	}
	return &t
}

func mimeDi(f string) string {
	if t := mime.TypeByExtension(strings.ToLower(filepath.Ext(f))); t != "" {
		return t
	}
	x, e := os.Open(f)
	if e != nil {
		return "application/octet-stream"
	}
	defer x.Close()
	b := make([]byte, 512)
	n, _ := x.Read(b)
	return http.DetectContentType(b[:n])
}
