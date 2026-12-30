package main

// IL COLLEGAMENTO: accesso col codice QR, novita' di WhatsApp che entrano nell'archivio e vanno al motore.

import (
	"context"
	"database/sql"
	"net/http"
	"os"
	"path/filepath"
	"regexp"
	"runtime/debug"
	"sort"
	"strings"
	"sync"
	"time"

	"go.mau.fi/whatsmeow"
	"go.mau.fi/whatsmeow/proto/waCompanionReg"
	"go.mau.fi/whatsmeow/proto/waE2E"
	"go.mau.fi/whatsmeow/proto/waHistorySync"
	"go.mau.fi/whatsmeow/proto/waWeb"
	"go.mau.fi/whatsmeow/store"
	"go.mau.fi/whatsmeow/store/sqlstore"
	"go.mau.fi/whatsmeow/types"
	"go.mau.fi/whatsmeow/types/events"
	waLog "go.mau.fi/whatsmeow/util/log"
)

type Ponte struct {
	// Protegge tutto cio' che segue, e l'archivio. Mai tenuto durante una richiesta alla rete.
	mu             sync.Mutex
	finendo        sync.Mutex
	cartella       string
	file_          string
	chiave         string
	archivio       *sql.DB
	db             *sql.Conn
	suo            *sql.DB // il database di whatsmeow
	cli            *whatsmeow.Client
	rete           Rete
	ids            map[string]int64
	jid            map[int64]types.JID
	ultimoId       int64
	chat           map[int64]*Chat
	nomi, detti    map[int64]string
	io             int64
	pronto         bool
	recuperato     bool // i messaggi arrivati a programma spento sono finiti: da qui in poi si avvisa
	togliArchivio  bool
	traffico       map[int64]*Traffico
	ricarichi      map[string]chan rispostaSticker // per sha: chi aspetta uno sticker dal telefono
	chiestiSticker map[string][][]byte             // per richiesta, gli sha chiesti
	daChiedere     [][]byte
	guasti         map[int64]guasto // per file, perche' l'ultimo scaricamento non e' riuscito
	attese         map[string]chan *events.MediaRetry
	chiesti        map[int64]int64 // per chat, il messaggio piu' vecchio da cui si e' gia' chiesta la storia al telefono
	guardata       int64
	presente       bool
	finoA          time.Time
	rinnovata      bool
	importato      time.Time // l'ultimo pezzo di storia: dopo, la memoria usata torna a Windows
	fermaQR        context.CancelFunc
	invii          chan func()
	profili        chan int64
}

func parse(j string) (types.JID, error) { return types.ParseJID(j) }

func nuovo() *Ponte {
	p := &Ponte{invii: make(chan func(), 1024), profili: make(chan int64, 4096)}
	p.azzera()
	go func() {
		for f := range p.invii { // uno alla volta: i messaggi partono nell'ordine in cui sono scritti
			f()
		}
	}()
	go p.scaricaProfili()
	go func() {
		for range time.Tick(15 * time.Second) {
			p.ogniTanto()
		}
	}()
	return p
}

func (p *Ponte) azzera() {
	p.ids, p.jid, p.chat, p.nomi, p.detti = map[string]int64{}, map[int64]types.JID{}, map[int64]*Chat{}, map[int64]string{}, map[int64]string{}
	p.guasti = map[int64]guasto{}
	p.ricarichi, p.chiestiSticker, p.daChiedere = map[string]chan rispostaSticker{}, map[string][][]byte{}, nil
	p.traffico, p.attese, p.chiesti = map[int64]*Traffico{}, map[string]chan *events.MediaRetry{}, map[int64]int64{}
	p.ultimoId, p.io, p.pronto, p.recuperato, p.guardata, p.presente, p.cli, p.rete, p.db = base, 0, false, false, 0, false, nil, nil, nil
}

func (p *Ponte) accesso(s O) { manda("updateAuthorizationState", O{"authorization_state": s}) }

// Il codice da inquadrare; vuoto: si aspetta che la persona lo chieda.
func (p *Ponte) mostraQR(codice, perche string) {
	p.accesso(O{"@type": "authorizationStateWaitOtherDeviceConfirmation", "link": codice, "testo": perche})
}
func (p *Ponte) fermo(perche string) {
	p.accesso(O{"@type": "authorizationStateAltro", "testo": perche})
}

func (p *Ponte) parametri(o O) error {
	p.mu.Lock()
	defer p.mu.Unlock()
	if p.db != nil {
		return nil
	}
	nuove := ogg(o, "parole")
	parole.Store(&nuove)
	chiave, e := esadecimale(txt(o, "database_encryption_key"))
	if e != nil {
		return e
	}
	p.cartella, p.file_, p.chiave = txt(o, "database_directory"), txt(o, "files_directory"), chiave
	if e := os.MkdirAll(filepath.Join(p.file_, "profili"), 0o700); e != nil {
		return e
	}
	if p.archivio, p.db, e = apri(filepath.Join(p.cartella, "archivio.db"), chiave); e != nil {
		return e
	}
	if p.suo, e = sql.Open("sqlite3", indirizzo(filepath.Join(p.cartella, "collegamento.db"), chiave, "&_pragma=foreign_keys(1)&_txlock=immediate")); e != nil {
		return e
	}
	p.suo.SetMaxOpenConns(4)
	p.suo.SetMaxIdleConns(1) // ogni connessione ferma si tiene il suo SQLite
	store.DeviceProps.Os = new("THE CHAT")
	store.DeviceProps.PlatformType = waCompanionReg.DeviceProps_DESKTOP.Enum()
	c := sqlstore.NewWithDB(p.suo, "sqlite3", nil)
	if e = c.Upgrade(sfondo); e != nil {
		return e
	}
	d, e := c.GetFirstDevice(sfondo)
	if e != nil {
		return e
	}
	p.cli = whatsmeow.NewClient(d, waLog.Noop)
	p.cli.InitialAutoReconnect = true
	p.cli.EmitAppStateEventsOnFullSync = false
	p.rete = vera{p.cli}
	p.cli.AddEventHandler(p.novita)
	if e := p.caricaTutto(); e != nil {
		return e
	}
	p.vecchiSticker()
	finta(p)
	if d.ID == nil {
		p.mostraQR("", "")
		return nil
	}
	p.entra()
	go p.collega()
	return nil
}

func (p *Ponte) collega() {
	if e := p.rete.Connect(); e != nil {
		manda("updateConnectionState", O{"state": O{"@type": "connectionStateConnecting"}})
	}
}

// entra: l'account c'e'. Si mostra subito cio' che e' in archivio, anche senza rete.
func (p *Ponte) entra() {
	if p.cli == nil || p.pronto || p.cli.Store.ID == nil {
		return
	}
	p.pronto = true
	p.importato = time.Now() // anche l'avvio lascia memoria da rendere
	p.io = p.idDi(*p.cli.Store.ID, p.cli.Store.LID)
	manda("updateOption", O{"name": "my_id", "value": O{"value": p.io}})
	p.presenta(p.io)
	p.scadenze()
	for _, c := range p.chat {
		p.mostra(c)
	}
	p.accesso(O{"@type": "authorizationStateReady"})
}

func (p *Ponte) chiediQR() error {
	p.mu.Lock()
	cli, gia := p.cli, p.pronto
	if p.fermaQR != nil {
		p.fermaQR()
	}
	ctx, ferma := context.WithCancel(sfondo)
	p.fermaQR = ferma
	p.mu.Unlock()
	if cli == nil || gia {
		ferma()
		return Guasto{400, "il collegamento c'è già"}
	}
	cli.Disconnect()
	codici, e := p.rete.GetQRChannel(ctx)
	if e == nil {
		e = p.rete.Connect()
	}
	if e != nil {
		ferma()
		return e
	}
	go func() {
		defer ferma()
		for c := range codici {
			switch c.Event {
			case whatsmeow.QRChannelEventCode:
				p.mostraQR(c.Code, "")
			case "success":
				p.fermo("collegamento riuscito: arrivano le chat…")
			case "timeout":
				cli.Disconnect()
				p.mostraQR("", "il codice è scaduto")
			case "err-client-outdated":
				p.novita(&events.ClientOutdated{})
				return
			case whatsmeow.QRChannelEventPasskeyRequest, whatsmeow.QRChannelEventPasskeyResponse:
				cli.Disconnect()
				p.mostraQR("", "WhatsApp chiede una passkey, che questo programma non sa usare: toglila dal telefono per il tempo del collegamento")
				return
			case "err-scanned-without-multidevice":
				p.mostraQR("", "aggiorna WhatsApp sul telefono, poi riprova")
			default:
				if ctx.Err() == nil {
					p.mostraQR("", "il collegamento non è riuscito: riprova")
				}
			}
		}
	}()
	return nil
}

// ---- le novita' ---------------------------------------------------------------------------

func (p *Ponte) novita(ev any) {
	if p.cli == nil {
		return // appena chiuso
	}
	var voto *waE2E.PollVoteMessage
	switch e := ev.(type) { // cio' che chiede la rete, o aspetta: fuori dal lucchetto
	case *events.MediaRetry:
		p.mu.Lock()
		c := p.attese[string(e.MessageID)]
		p.mu.Unlock()
		if c != nil {
			select {
			case c <- e:
			default:
			}
		}
		return
	case *events.LoggedOut:
		go p.uscito()
		return
	case *events.ClientOutdated:
		go p.aggiorna()
		return
	case *events.TemporaryBan:
		p.fermo("WhatsApp ha sospeso questo numero: " + e.Expire.Round(time.Minute).String() + " da adesso")
		return
	case *events.StreamReplaced:
		p.fermo("WhatsApp ha chiuso questo collegamento perché se ne è aperto un altro uguale: riavvia THE CHAT")
		return
	case *events.Message:
		if p.rispostaDelTelefono(e) {
			return
		}
		if e.Message.GetSecretEncryptedMessage() != nil {
			if m, x := p.cli.DecryptSecretEncryptedMessage(sfondo, e); x == nil {
				e.Message = m
			}
		} else if e.Message.GetEncReactionMessage() != nil {
			if r, x := p.cli.DecryptReaction(sfondo, e); x == nil {
				e.Message = &waE2E.Message{ReactionMessage: r}
			}
		} else if e.Message.GetPollUpdateMessage() != nil {
			voto, _ = p.cli.DecryptPollVote(sfondo, e) // senza la chiave del sondaggio il voto non si legge
		}
	case *events.Connected:
		manda("updateConnectionState", O{"state": O{"@type": "connectionStateReady"}})
		p.mu.Lock()
		p.presente = false
		p.entra()
		p.mu.Unlock()
		go p.gruppi()
		go p.chiediSticker()
		return
	}
	p.mu.Lock()
	defer p.mu.Unlock()
	if p.db == nil {
		return
	}
	switch e := ev.(type) {
	case *events.Disconnected:
		manda("updateConnectionState", O{"state": O{"@type": "connectionStateConnecting"}})
	case *events.OfflineSyncCompleted:
		p.recuperato = true
	case *events.Message:
		if voto != nil {
			p.arrivaVoto(e, voto)
		} else {
			p.arriva(e)
		}
	case *events.UndecryptableMessage:
		if e.IsUnavailable && e.UnavailableType == events.UnavailableTypeViewOnce {
			p.registra(&events.Message{Info: e.Info, IsViewOnce: true}, true)
		}
	case *events.HistorySync:
		p.dallaStoria(e.Data)
		p.storia(e.Data)
		p.importato = time.Now()
	case *events.Receipt:
		p.ricevuta(e)
	case *events.Presence:
		id := p.idDi(e.From)
		s := O{"@type": "userStatusOnline", "expires": time.Now().Unix() + 3600}
		if e.Unavailable {
			s = O{"@type": "userStatusOffline", "was_online": 0}
			if !e.LastSeen.IsZero() {
				s["was_online"] = e.LastSeen.Unix()
			}
		}
		manda("updateUserStatus", O{"user_id": id, "status": s})
	case *events.Contact:
		p.rinomina(p.idDi(e.JID))
	case *events.PushName:
		p.rinomina(p.idDi(e.JID, e.JIDAlt))
	case *events.BusinessName:
		p.rinomina(p.idDi(e.JID))
	case *events.AppState:
		p.preferito(e)
	case *events.AppStateSyncComplete:
		p.riallinea()
	case *events.Picture:
		if c := p.nota(e.JID); c != nil {
			if f := p.file(c.Foto); f != nil {
				p.togliDalDisco(f)
				p.fai("delete from file where id=?", f.ID)
			}
			c.Foto = 0
			if e.Remove {
				c.Foto = -1
			} else {
				p.senzaFoto(c)
			}
			p.salva(c)
			manda("updateChatPhoto", O{"chat_id": c.ID, "photo": p.foto(c)})
		}
	case *events.JoinedGroup:
		if c := p.nota(e.JID); c != nil && c.Fuori {
			p.lasciato(c, false)
		}
		p.gruppo(&e.GroupInfo)
	case *events.GroupInfo:
		p.gruppoCambiato(e)
	case *events.Pin:
		if c := p.nota(e.JID); c != nil && !e.FromFullSync {
			c.Fissata = 0
			if e.Action.GetPinned() {
				c.Fissata = e.Timestamp.Unix()
			}
			p.spostata(c)
		}
	case *events.Archive:
		if c := p.nota(e.JID); c != nil && !e.FromFullSync {
			c.Arch = e.Action.GetArchived()
			if c.Arch {
				c.Fissata = 0
			}
			p.spostata(c)
		}
	case *events.Mute:
		if c := p.nota(e.JID); c != nil {
			c.Muta = 0
			if e.Action.GetMuted() {
				if c.Muta = e.Action.GetMuteEndTimestamp(); c.Muta > 1e12 {
					c.Muta /= 1000
				} else if c.Muta <= 0 {
					c.Muta = -1
				}
			}
			p.salva(c)
			manda("updateChatNotificationSettings", O{"chat_id": c.ID, "notification_settings": c.avvisi()})
		}
	case *events.MarkChatAsRead:
		if c := p.nota(e.JID); c != nil && !e.FromFullSync {
			if e.Action.GetRead() {
				if m := p.ultimo(c.ID); m != nil && m.Data <= e.Timestamp.Unix()+1 {
					p.letti(c, m.ID)
				}
			}
			p.segna(c, !e.Action.GetRead())
		}
	case *events.UnarchiveChatsSetting:
		if e.FromFullSync {
			return // rileggendo gli sticker: il resto si sa gia'
		}
		p.togliArchivio = e.Action.GetUnarchiveChats()
		v := "0"
		if p.togliArchivio {
			v = "1"
		}
		p.fai("insert or replace into scelta values('togli_archivio',?)", v)
	case *events.DeleteForMe:
		if c := p.nota(e.ChatJID); c != nil {
			p.elimina(c, e.MessageID)
		}
	case *events.ClearChat:
		p.svuotaChat(p.nota(e.JID), e.Timestamp.Unix(), false)
	case *events.DeleteChat:
		p.svuotaChat(p.nota(e.JID), e.Timestamp.Unix(), true)
	}
}

// Una versione troppo vecchia: si chiede a WhatsApp Web la sua, una volta, e si riprova.
func (p *Ponte) aggiorna() {
	p.mu.Lock()
	gia := p.rinnovata
	p.rinnovata = true
	p.mu.Unlock()
	if !gia {
		ctx, basta := context.WithTimeout(sfondo, 20*time.Second)
		defer basta()
		if v, e := whatsmeow.GetLatestVersion(ctx, http.DefaultClient); e == nil {
			store.SetWAVersion(*v)
			p.cli.Disconnect()
			if p.cli.Store.ID == nil {
				p.mostraQR("", "aggiornato: chiedi di nuovo il codice")
			} else {
				p.collega()
			}
			return
		}
	}
	p.fermo("WhatsApp non accetta più questa versione del collegamento: serve un aggiornamento di THE CHAT")
}

func (p *Ponte) nota(j types.JID) *Chat { return p.chat[p.idDi(j)] }

func (p *Ponte) spostata(c *Chat) {
	p.salva(c)
	for _, x := range c.posizioni() {
		manda("updateChatPosition", O{"chat_id": c.ID, "position": x})
	}
}

func (p *Ponte) segna(c *Chat, daLeggere bool) {
	if c.Segnata != daLeggere {
		c.Segnata = daLeggere
		p.salva(c)
		manda("updateChatIsMarkedAsUnread", O{"chat_id": c.ID, "is_marked_as_unread": daLeggere})
	}
}

// Chi si puo' mostrare: persone e gruppi. Fuori gli stati, le liste e i canali.
func chatVera(j types.JID) bool {
	return numero(j) || nascosto(j) || j.Server == types.GroupServer || j.Server == types.BotServer
}

func (p *Ponte) apriChat(j types.JID, alt types.JID) *Chat {
	j = j.ToNonAD()
	id := p.idDi(j, alt)
	c := p.chat[id]
	if c == nil {
		c = &Chat{ID: id, JID: j, Gruppo: j.Server == types.GroupServer}
		if c.Gruppo {
			c.Titolo = parola("Gruppo")
			go p.unGruppo(j)
		} else {
			c.Titolo = p.nome(id)
		}
		p.senzaFoto(c)
		p.chat[id] = c
	}
	c.JID = j
	return c
}

// senzaFoto prepara il posto della foto: il motore la chiede quando deve disegnarla.
func (p *Ponte) senzaFoto(c *Chat) {
	f := &File{Chat: c.ID, Genere: "profilo", Nome: "profilo.jpg", Mime: "image/jpeg"}
	p.salvaFile(f)
	c.Foto = f.ID
}

func (p *Ponte) rinomina(id int64) {
	prima := p.nomi[id]
	delete(p.nomi, id)
	n := p.nome(id)
	if n == prima {
		return
	}
	if p.detti[id] != "" {
		p.presenta(id)
	}
	if c := p.chat[id]; c != nil && !c.Gruppo && c.Titolo != n {
		c.Titolo = n
		p.salva(c)
		manda("updateChatTitle", O{"chat_id": id, "title": n})
	}
}

// riallinea: rubrica, silenziate, fissate e archiviate come le ha il telefono.
func (p *Ponte) riallinea() {
	p.insieme(func() {
		for _, c := range p.chat {
			if !c.Gruppo {
				p.rinomina(c.ID)
			}
			s, e := p.cli.Store.ChatSettings.GetChatSettings(sfondo, c.JID)
			if e != nil || !s.Found {
				continue
			}
			muta := int64(0)
			if s.MutedUntil.After(time.Now()) {
				muta = s.MutedUntil.Unix()
			}
			if fissata := c.Fissata != 0; muta == c.Muta && s.Pinned == fissata && s.Archived == c.Arch {
				continue
			}
			c.Muta, c.Arch = muta, s.Archived
			if !s.Pinned {
				c.Fissata = 0
			} else if c.Fissata == 0 {
				c.Fissata = 1
			}
			p.spostata(c)
			manda("updateChatNotificationSettings", O{"chat_id": c.ID, "notification_settings": c.avvisi()})
		}
		for id := range p.detti {
			p.rinomina(id)
		}
	})
}

// ---- gruppi

func (p *Ponte) gruppi() {
	v, e := p.rete.GetJoinedGroups(sfondo)
	if e != nil {
		return
	}
	p.mu.Lock()
	defer p.mu.Unlock()
	if p.db != nil {
		p.insieme(func() {
			dentro := map[int64]bool{}
			for _, g := range v {
				dentro[p.idDi(g.JID)] = true
				p.gruppo(g)
			}
			for _, c := range p.chat { // quelli che WhatsApp non elenca li si e' lasciati
				if c.Gruppo && c.Fuori == dentro[c.ID] {
					p.lasciato(c, !dentro[c.ID])
				}
			}
		})
	}
}

func (p *Ponte) lasciato(c *Chat, si bool) {
	c.Fuori = si
	p.salva(c)
	p.mostraGruppo(c)
}

func (p *Ponte) unGruppo(j types.JID) {
	if g, e := p.rete.GetGroupInfo(sfondo, j); e == nil {
		p.mu.Lock()
		defer p.mu.Unlock()
		if p.db != nil {
			p.gruppo(g)
		}
	}
}

func (p *Ponte) gruppo(g *types.GroupInfo) {
	id := p.idDi(g.JID)
	c := p.chat[id]
	if c == nil {
		return // un gruppo in cui non si e' ancora scritto niente compare col primo messaggio
	}
	quanti := int64(max(g.ParticipantCount, len(g.Participants)))
	if c.Titolo == g.Name && c.Membri == quanti && c.Effimeri == int64(g.DisappearingTimer) {
		return
	}
	c.Membri, c.Effimeri = quanti, int64(g.DisappearingTimer)
	if g.Name != "" {
		c.Titolo = g.Name
	}
	p.salva(c)
	p.mostraGruppo(c)
	manda("updateChatTitle", O{"chat_id": id, "title": c.Titolo})
}

func (p *Ponte) gruppoCambiato(e *events.GroupInfo) {
	c := p.nota(e.JID)
	if c == nil {
		return
	}
	for _, j := range e.Leave {
		if p.idDi(j) == p.io {
			c.Fuori = true
		}
	}
	for _, j := range e.Join {
		if p.idDi(j) == p.io {
			c.Fuori = false
		}
	}
	if e.Name != nil && e.Name.Name != "" {
		c.Titolo = e.Name.Name
		manda("updateChatTitle", O{"chat_id": c.ID, "title": c.Titolo})
	}
	if e.Ephemeral != nil {
		c.Effimeri = int64(e.Ephemeral.DisappearingTimer)
	}
	if d := int64(len(e.Join) - len(e.Leave)); d != 0 {
		c.Membri = max(c.Membri+d, 0)
		p.mostraGruppo(c)
	}
	p.salva(c)
}

// ---- messaggi

var menzione = regexp.MustCompile(`@\d{5,}`)

// Nel testo una menzione e' un numero: si mette il nome.
func (p *Ponte) menzioni(t string, c *waE2E.ContextInfo) string {
	if len(c.GetMentionedJID()) == 0 {
		return t
	}
	n := map[string]string{}
	for _, x := range c.GetMentionedJID() {
		if j, e := types.ParseJID(x); e == nil {
			n["@"+j.User] = "@" + p.nome(p.idDi(j))
		}
	}
	return menzione.ReplaceAllStringFunc(t, func(x string) string {
		if y, c := n[x]; c {
			return y
		}
		return x
	})
}

// arriva: un messaggio dal vivo, o uno che ne cambia un altro.
func (p *Ponte) arriva(e *events.Message) {
	if !chatVera(e.Info.Chat) {
		return
	}
	alt := e.Info.SenderAlt
	if e.Info.IsFromMe {
		alt = e.Info.RecipientAlt
	}
	if e.Info.IsGroup {
		alt = types.EmptyJID
	}
	if r := e.Message.GetReactionMessage(); r != nil {
		if c := p.chat[p.idDi(e.Info.Chat, alt)]; c != nil {
			p.reagisce(c, r.GetKey().GetID(), p.autore(&e.Info), r.GetText())
			manda("updateMessageInteractionInfo", O{"chat_id": c.ID, "message_id": 0})
		}
		return
	}
	if e.Message.GetPinInChatMessage() != nil {
		if c := p.chat[p.idDi(e.Info.Chat, alt)]; c != nil {
			p.fissaDa(c, e)
		}
		return
	}
	if x := e.Message.GetProtocolMessage(); x != nil {
		c := p.chat[p.idDi(e.Info.Chat, alt)]
		if c == nil {
			return
		}
		switch x.GetType() {
		case waE2E.ProtocolMessage_REVOKE:
			p.elimina(c, x.GetKey().GetID())
		case waE2E.ProtocolMessage_MESSAGE_EDIT:
			p.modifica(c, x.GetKey().GetID(), x.GetEditedMessage(), e.Info.Timestamp.Unix())
		case waE2E.ProtocolMessage_EPHEMERAL_SETTING:
			c.Effimeri = int64(x.GetEphemeralExpiration())
			p.salva(c)
		}
		return
	}
	if e.IsEdit {
		if c := p.chat[p.idDi(e.Info.Chat, alt)]; c != nil && p.modifica(c, e.Info.ID, e.Message, e.Info.Timestamp.Unix()) {
			return
		}
	}
	p.registra(e, true)
}

func (p *Ponte) autore(i *types.MessageInfo) int64 {
	if i.IsFromMe {
		return p.io
	}
	return p.idDi(i.Sender, i.SenderAlt)
}

// registra mette un messaggio in archivio. `vivo`: e' appena arrivato, e il motore deve saperlo.
func (p *Ponte) registra(e *events.Message, vivo bool) *Msg {
	i := &e.Info
	x := estrai(e.Message)
	if e.IsViewOnce || e.IsViewOnceV2 || e.IsViewOnceV2Extension {
		x = &Estratto{tipo: "scaduto"} // «visualizza una volta»: si apre solo dal telefono, e qui non se ne tiene copia
	}
	if x == nil {
		return nil
	}
	alt := i.SenderAlt
	if i.IsFromMe {
		alt = i.RecipientAlt
	}
	if i.IsGroup {
		alt = types.EmptyJID
	}
	nuova := p.chat[p.idDi(i.Chat, alt)] == nil
	c := p.apriChat(i.Chat, alt)
	if p.perWid(c.ID, i.ID) != nil {
		return nil
	}
	m := &Msg{Chat: c.ID, WID: i.ID, Autore: p.autore(i), Indirizzo: i.Sender.ToNonAD().String(), Mio: i.IsFromMe, Data: i.Timestamp.Unix(), Tipo: x.tipo, Testo: p.menzioni(x.testo, x.contesto), Mini: x.mini, Risponde: x.contesto.GetStanzaID()}
	if d := int64(x.contesto.GetExpiration()); d > 0 {
		m.Scade = m.Data + d
		if vivo {
			c.Effimeri = d
		}
		if m.Scade < time.Now().Unix() {
			return nil
		}
	}
	if m.Data <= 0 {
		return nil
	}
	m.ID = p.nuovoId(c.ID, m.Data)
	if x.file != nil {
		x.file.Chat, x.file.WID = c.ID, m.WID
		p.salvaFile(x.file)
		m.File = x.file.ID
	}
	m.Crudo = citabile(e.Message)
	p.scriviMsg(m)
	if !vivo {
		return m
	}
	c.Ultimo = max(c.Ultimo, m.Data)
	tolta := c.Arch && p.togliArchivio && !m.Mio
	if tolta {
		c.Arch = false
	}
	if m.Mio {
		c.LettiMe = max(c.LettiMe, m.ID) // chi risponde, dal telefono, ha letto
	}
	p.conta(c)
	p.salva(c)
	p.presenta(m.Autore)
	if nuova {
		prima := c.NonLetti
		p.mostra(c)
		c.NonLetti = prima
	}
	if p.recuperato {
		manda("updateNewMessage", O{"message": p.formaMsg(m)})
	}
	p.mostraUltimo(c)
	p.mostraLetti(c)
	if m.Mio {
		p.segna(c, false)
	}
	return m
}

func (p *Ponte) reagisce(c *Chat, wid string, chi int64, emoji string) {
	if emoji == "" {
		p.fai("delete from reazione where chat=? and wid=? and autore=?", c.ID, wid, chi)
	} else {
		p.fai("insert or replace into reazione values(?,?,?,?)", c.ID, wid, chi, emoji)
	}
}

// fissaDa: qualcuno ha fissato un messaggio, o l'ha tolto.
func (p *Ponte) fissaDa(c *Chat, e *events.Message) {
	x := e.Message.GetPinInChatMessage()
	fino := int64(0)
	if x.GetType() == waE2E.PinInChatMessage_PIN_FOR_ALL {
		d := int64(e.Message.GetMessageContextInfo().GetMessageAddOnDurationInSecs())
		if d == 0 {
			d = 7 * 86400
		}
		fino = e.Info.Timestamp.Unix() + d
	}
	p.fissa(c, x.GetKey().GetID(), fino)
}

func (p *Ponte) fissa(c *Chat, wid string, fino int64) {
	if m := p.perWid(c.ID, wid); m != nil {
		p.fai("update messaggio set fissato=? where chat=? and id=?", fino, c.ID, m.ID)
		manda("updateMessageIsPinned", O{"chat_id": c.ID, "message_id": m.ID, "is_pinned": fino > time.Now().Unix()})
	}
}

func (p *Ponte) modifica(c *Chat, wid string, nuovo *waE2E.Message, quando int64) bool {
	m, x := p.perWid(c.ID, wid), estrai(nuovo)
	if m == nil || x == nil {
		return false
	}
	m.Testo, m.Modificato = p.menzioni(x.testo, x.contesto), quando
	p.fai("update messaggio set testo=?,modificato=? where chat=? and id=?", m.Testo, m.Modificato, c.ID, m.ID)
	manda("updateMessageContent", O{"chat_id": c.ID, "message_id": m.ID, "new_content": p.contenuto(m)})
	manda("updateMessageEdited", O{"chat_id": c.ID, "message_id": m.ID, "edit_date": m.Modificato})
	return true
}

func (p *Ponte) elimina(c *Chat, wid string) {
	m := p.perWid(c.ID, wid)
	if m == nil {
		return
	}
	p.togliMsg(m)
	p.dopoEliminati(c, []int64{m.ID})
}

func (p *Ponte) dopoEliminati(c *Chat, ids []int64) {
	p.conta(c)
	p.salva(c)
	manda("updateDeleteMessages", O{"chat_id": c.ID, "message_ids": ids, "is_permanent": true})
	p.mostraUltimo(c)
	p.mostraLetti(c)
}

func (p *Ponte) svuotaChat(c *Chat, fino int64, via bool) {
	if c == nil {
		return
	}
	var ids []int64
	p.insieme(func() {
		for _, m := range p.messaggi("chat=? and data<=?", c.ID, fino) {
			p.togliMsg(m)
			ids = append(ids, m.ID)
		}
	})
	if via && p.ultimo(c.ID) == nil {
		c.Ultimo = 0
	}
	p.dopoEliminati(c, ids)
}

// letti: la persona ha visto fino a questo messaggio, qui o su un altro dispositivo.
func (p *Ponte) letti(c *Chat, fino int64) {
	if fino <= c.LettiMe {
		return
	}
	c.LettiMe = fino
	p.conta(c)
	p.salva(c)
	p.mostraLetti(c)
}

func (p *Ponte) ricevuta(e *events.Receipt) {
	mia := e.IsFromMe || e.Type == types.ReceiptTypeReadSelf || e.Type == types.ReceiptTypePlayedSelf
	if !(e.Type == types.ReceiptTypeRead || e.Type == types.ReceiptTypePlayed || mia && e.Type != types.ReceiptTypeSender && e.Type != types.ReceiptTypeDelivered && e.Type != types.ReceiptTypeInactive) {
		return
	}
	for _, wid := range e.MessageIDs {
		for _, m := range p.messaggi("wid=?", wid) {
			c := p.chat[m.Chat]
			if c == nil {
				continue
			}
			if mia && !m.Mio {
				p.letti(c, m.ID)
				p.segna(c, false)
			} else if !mia && m.Mio && !c.Gruppo && m.ID > c.LettiLoro {
				// nei gruppi ogni ricevuta e' di una persona sola: non vuol dire che l'hanno letto tutti
				c.LettiLoro = m.ID
				p.salva(c)
				manda("updateChatReadOutbox", O{"chat_id": c.ID, "last_read_outbox_message_id": m.ID})
			}
		}
	}
}

// storia: cio' che il telefono manda dopo il collegamento, a pezzi, e quando si chiedono messaggi piu' vecchi.
func (p *Ponte) storia(h *waHistorySync.HistorySync) {
	if h.GetSyncType() == waHistorySync.HistorySync_PUSH_NAME {
		p.riallinea()
		return
	}
	var viste []*Chat
	p.insieme(func() {
		for _, v := range h.GetConversations() {
			j, e := types.ParseJID(v.GetID())
			if e != nil || !chatVera(j) {
				continue
			}
			alt, _ := types.ParseJID(v.GetPnJID())
			if numero(j) {
				alt, _ = types.ParseJID(v.GetLidJID())
			}
			if j.Server == types.GroupServer {
				alt = types.EmptyJID
			}
			nuova := p.chat[p.idDi(j, alt)] == nil
			if nuova && len(v.GetMessages()) == 0 && v.GetConversationTimestamp() == 0 {
				continue
			}
			c := p.apriChat(j, alt)
			if v.GetName() != "" && c.Gruppo {
				c.Titolo = v.GetName()
			}
			msg := v.GetMessages()
			sort.SliceStable(msg, func(a, b int) bool {
				x, y := msg[a].GetMessage(), msg[b].GetMessage()
				if x.GetMessageTimestamp() != y.GetMessageTimestamp() {
					return x.GetMessageTimestamp() < y.GetMessageTimestamp()
				}
				return msg[a].GetMsgOrderID() < msg[b].GetMsgOrderID()
			})
			for _, w := range msg {
				p.diStoria(c, w.GetMessage())
			}
			if u := p.ultimo(c.ID); u != nil {
				c.Ultimo = max(c.Ultimo, u.Data)
			}
			if nuova {
				c.Ultimo = max(c.Ultimo, int64(v.GetConversationTimestamp()))
				c.Arch, c.Fissata, c.Segnata, c.Effimeri = v.GetArchived(), int64(v.GetPinned()), v.GetMarkedAsUnread(), int64(v.GetEphemeralExpiration())
				if c.Muta = int64(v.GetMuteEndTime()); c.Muta > 1e12 {
					c.Muta /= 1000
				}
				if u := p.ultimo(c.ID); u != nil {
					c.LettiMe = u.ID
				}
				if n := int64(v.GetUnreadCount()); n > 0 {
					c.NonLetti = n
					// letto fino a prima degli ultimi n ricevuti
					var primo int64
					if p.una("select min(id) from (select id from messaggio where chat=? and mio=0 order by id desc limit ?)", []any{c.ID, n}, &primo) {
						c.LettiMe = primo - 1
					}
				}
			}
			p.salva(c)
			viste = append(viste, c)
		}
	})
	if !p.pronto {
		return
	}
	for _, c := range viste {
		p.mostra(c)
	}
}

func (p *Ponte) diStoria(c *Chat, w *waWeb.WebMessageInfo) {
	if w.GetMessage() == nil {
		return // avvisi di sistema: chi entra, chi esce
	}
	e, x := p.cli.ParseWebMessage(c.JID, w)
	if x != nil {
		return
	}
	if e.Message.GetPinInChatMessage() != nil {
		p.fissaDa(c, e)
		return
	}
	m := p.registra(e, false)
	if m == nil {
		return
	}
	if m.Mio && !c.Gruppo && w.GetStatus() >= waWeb.WebMessageInfo_READ {
		c.LettiLoro = max(c.LettiLoro, m.ID)
	}
	for _, r := range w.GetReactions() {
		chi := p.io
		if k := r.GetKey(); !k.GetFromMe() {
			chi = c.ID
			if j, e := types.ParseJID(k.GetParticipant()); e == nil && !j.IsEmpty() {
				chi = p.idDi(j)
			}
		}
		p.reagisce(c, m.WID, chi, r.GetText())
	}
	for _, u := range w.GetPollUpdates() { // i voti di prima, che il telefono manda gia' decifrati
		chi, k := p.io, u.GetPollUpdateMessageKey()
		if !k.GetFromMe() {
			chi = c.ID
			if j, e := types.ParseJID(k.GetParticipant()); e == nil && !j.IsEmpty() {
				chi = p.idDi(j)
			}
		}
		if u.GetVote() != nil {
			p.votato(c, m.WID, chi, u.GetVote().GetSelectedOptions(), u.GetSenderTimestampMS())
		}
	}
}

// ---- a tempo

func (p *Ponte) scadenze() {
	per := map[int64][]int64{}
	p.insieme(func() {
		for _, m := range p.messaggi("scade>0 and scade<=?", time.Now().Unix()) {
			p.togliMsg(m)
			per[m.Chat] = append(per[m.Chat], m.ID)
		}
	})
	for id, ids := range per {
		if c := p.chat[id]; c != nil && p.pronto {
			p.dopoEliminati(c, ids)
		}
	}
}

func (p *Ponte) ogniTanto() {
	p.mu.Lock()
	defer p.mu.Unlock()
	if !p.importato.IsZero() && time.Since(p.importato) > 10*time.Second {
		p.importato = time.Time{}
		p.fai("pragma shrink_memory")
		go debug.FreeOSMemory()
	}
	if p.db == nil || !p.pronto {
		return
	}
	p.scadenze()
	if p.presente && time.Now().After(p.finoA) {
		p.presenza(false) // la finestra e' sparita senza dirlo
	}
}

// presenza: online solo mentre la persona guarda una chat di WhatsApp. Da online il telefono smette di avvisare.
func (p *Ponte) presenza(qui bool) {
	p.finoA = time.Now().Add(60 * time.Second)
	if qui == p.presente || p.rete == nil || !p.pronto {
		return
	}
	p.presente = qui
	r, s, chi := p.rete, types.PresenceUnavailable, types.EmptyJID
	if qui {
		s = types.PresenceAvailable
		if c := p.chat[p.guardata]; c != nil && !c.Gruppo {
			chi = c.JID
		}
	}
	go func() {
		if r.SendPresence(sfondo, s) != nil && qui {
			p.mu.Lock()
			p.presente = false
			p.mu.Unlock()
		} else if !chi.IsEmpty() {
			r.SubscribePresence(sfondo, chi)
		}
	}()
}

// ---- la fine

func (p *Ponte) chiudi() {
	p.finendo.Lock() // un'uscita gia' cominciata finisce di cancellare
	defer p.finendo.Unlock()
	p.lascia()
	p.accesso(O{"@type": "authorizationStateClosed"})
}

func (p *Ponte) lascia() {
	p.mu.Lock()
	cli := p.cli
	if p.fermaQR != nil {
		p.fermaQR()
	}
	p.mu.Unlock()
	if cli != nil {
		cli.Disconnect()
	}
	p.mu.Lock()
	defer p.mu.Unlock()
	if p.db != nil {
		p.db.Close()
		p.archivio.Close()
		p.suo.Close()
	}
	p.azzera()
}

// uscito: il collegamento e' stato tolto, da qui o dal telefono. Dal PC si cancella tutto, come fa l'app ufficiale.
func (p *Ponte) uscito() {
	p.finendo.Lock()
	defer p.finendo.Unlock()
	cartella, file := p.cartella, p.file_
	p.accesso(O{"@type": "authorizationStateLoggingOut"})
	p.lascia()
	// solo alla fine: a questa novita' il motore ci chiude
	defer p.accesso(O{"@type": "authorizationStateClosed"})
	if cartella == "" {
		return
	}
	v, _ := os.ReadDir(cartella)
	for _, x := range v {
		if n := x.Name(); strings.HasPrefix(n, "archivio.db") || strings.HasPrefix(n, "collegamento.db") {
			os.Remove(filepath.Join(cartella, n))
		}
	}
	if strings.HasPrefix(file, cartella) {
		os.RemoveAll(file)
	}
}
