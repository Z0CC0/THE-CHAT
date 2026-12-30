package main

// LE FORME: chat, persone e messaggi detti come li dice TDLib, per lo stesso modello del motore.

import (
	"bytes"
	"encoding/base64"
	"io"
	"strconv"
	"strings"
	"sync/atomic"
	"time"
)

// parole: i nomi da mostrare dove WhatsApp non ne da', nella lingua scelta. Li manda il motore.
var parole atomic.Pointer[O]

func parola(k string) string {
	if o := parole.Load(); o != nil && txt(*o, k) != "" {
		return txt(*o, k)
	}
	return k
}

func bytesReader(b []byte) io.Reader { return bytes.NewReader(b) }

func manda(t string, o O) { o["@type"] = t; scrivi(o) }

func posizione(elenco string, ordine int64, fissata bool) O {
	return O{"list": O{"@type": elenco}, "order": strconv.FormatInt(ordine, 10), "is_pinned": fissata}
}

// Prima le fissate, poi dalla piu' recente. Una chat senza messaggi non sta in nessun elenco.
func (c *Chat) posizioni() []O {
	o := c.Ultimo
	if o != 0 && c.Fissata != 0 {
		o += 1 << 40
	}
	if c.Arch {
		return []O{posizione("chatListMain", 0, false), posizione("chatListArchive", o, c.Fissata != 0)}
	}
	return []O{posizione("chatListMain", o, c.Fissata != 0), posizione("chatListArchive", 0, false)}
}

func (c *Chat) avvisi() O {
	resta := int64(0)
	if c.Muta < 0 {
		resta = 366 * 86400
	} else if adesso := time.Now().Unix(); c.Muta > adesso {
		resta = c.Muta - adesso
	}
	return O{"@type": "chatNotificationSettings", "use_default_mute_for": false, "mute_for": resta}
}

func (c *Chat) bozza() any {
	if c.Bozza == "" {
		return nil
	}
	return O{"@type": "draftMessage", "content": O{"@type": "draftMessageContentText", "text": testoF(c.Bozza)}}
}

func testoF(t string) O { return O{"@type": "formattedText", "text": t} }

func (p *Ponte) foto(c *Chat) any {
	if c.Foto <= 0 {
		return nil
	}
	return O{"small": p.formaFile(p.file(c.Foto))}
}

func (p *Ponte) formaChat(c *Chat) O {
	t := O{"@type": "chatTypePrivate", "user_id": c.ID}
	if c.Gruppo {
		t = O{"@type": "chatTypeBasicGroup", "basic_group_id": c.ID}
	}
	o := O{"@type": "chat", "id": c.ID, "type": t, "title": c.Titolo, "photo": p.foto(c), "positions": c.posizioni(), "unread_count": c.NonLetti, "is_marked_as_unread": c.Segnata,
		"last_read_inbox_message_id": c.LettiMe, "last_read_outbox_message_id": c.LettiLoro, "notification_settings": c.avvisi(), "draft_message": c.bozza()}
	if m := p.ultimo(c.ID); m != nil {
		p.presenta(m.Autore)
		o["last_message"] = p.formaMsg(m)
	}
	return o
}

func (p *Ponte) mostraGruppo(c *Chat) {
	s := "chatMemberStatusMember"
	if c.Fuori {
		s = "chatMemberStatusLeft"
	}
	manda("updateBasicGroup", O{"basic_group": O{"id": c.ID, "member_count": c.Membri, "status": O{"@type": s}}})
}

// mostra dice al motore una chat intera, nuova o cambiata.
func (p *Ponte) mostra(c *Chat) {
	if c.Gruppo {
		p.mostraGruppo(c)
	} else {
		p.presenta(c.ID)
	}
	manda("updateNewChat", O{"chat": p.formaChat(c)})
}

func (p *Ponte) mostraUltimo(c *Chat) {
	var u any
	if m := p.ultimo(c.ID); m != nil {
		p.presenta(m.Autore)
		u = p.formaMsg(m)
	}
	manda("updateChatLastMessage", O{"chat_id": c.ID, "last_message": u, "positions": c.posizioni()})
}

func (p *Ponte) mostraLetti(c *Chat) {
	manda("updateChatReadInbox", O{"chat_id": c.ID, "last_read_inbox_message_id": c.LettiMe, "unread_count": c.NonLetti})
}

// presenta dice il nome di una persona, una volta sola finche' non cambia.
func (p *Ponte) presenta(id int64) {
	n := p.nome(id)
	if p.detti[id] == n {
		return
	}
	p.detti[id] = n
	manda("updateUser", O{"user": O{"id": id, "first_name": n, "last_name": ""}})
}

// nome: quello della rubrica, poi quello dell'azienda, poi quello che la persona si e' data, poi il numero.
func (p *Ponte) nome(id int64) string {
	if n, c := p.nomi[id]; c {
		return n
	}
	j := p.jid[id]
	n := ""
	if p.cli != nil && p.cli.Store.Contacts != nil {
		for jid, x := range p.ids {
			if x != id {
				continue
			}
			g, _ := parse(jid)
			i, _ := p.cli.Store.Contacts.GetContact(sfondo, g)
			for _, k := range []string{i.FullName, i.FirstName, i.BusinessName, i.PushName} {
				if k != "" && (n == "" || k == i.FullName) {
					n = k
				}
			}
		}
		if n == "" && id == p.io {
			n = p.cli.Store.PushName
		}
	}
	if n == "" {
		if numero(j) {
			n = "+" + j.User
		} else {
			n = parola("numero nascosto")
		}
	}
	p.nomi[id] = n
	return n
}

var tipoFile = map[string]string{"foto": "Photo", "video": "Video", "file": "Document", "audio": "Audio", "gif": "Animation", "vocale": "VoiceNote", "videomessaggio": "VideoNote", "sticker": "Sticker", "profilo": "ProfilePhoto"}

func (p *Ponte) formaFile(f *File) O {
	if f == nil {
		return nil
	}
	l, r := O{"path": f.Percorso, "is_downloading_completed": f.Percorso != "", "is_downloading_active": false}, O{"is_uploading_active": false}
	if g := p.guasti[f.ID]; g.testo != "" && f.Percorso == "" {
		l["guasto"], l["guasto_giro"] = g.testo, g.giro // non e' di TDLib: perche' l'ultimo scaricamento non e' riuscito
	}
	if t := p.traffico[f.ID]; t != nil {
		if t.sale {
			r = O{"is_uploading_active": true, "uploaded_size": t.fatti.Load()}
		} else {
			l = O{"path": "", "is_downloading_completed": false, "is_downloading_active": true, "downloaded_size": t.fatti.Load()}
		}
	}
	return O{"@type": "file", "id": f.ID, "size": f.Byte, "local": l, "remote": r}
}

func (p *Ponte) formaSticker(f *File) O {
	if f == nil {
		return O{"emoji": ""}
	}
	formato := "stickerFormatWebp"
	if strings.HasSuffix(f.Nome, ".was") {
		formato = "stickerFormatTgs"
	}
	return O{"@type": "sticker", "emoji": "", "width": f.Largo, "height": f.Alto, "format": O{"@type": formato}, "sticker": p.formaFile(f)}
}

func (p *Ponte) contenuto(m *Msg) O {
	did := testoF(m.Testo)
	var mini any
	if len(m.Mini) > 0 {
		mini = O{"data": base64.StdEncoding.EncodeToString(m.Mini)}
	}
	media := func(t, fuori, dentro string) O {
		f := p.file(m.File)
		if f == nil {
			return O{"@type": "messageUnsupported"}
		}
		return O{"@type": t, "caption": did, fuori: O{"file_name": f.Nome, "width": f.Largo, "height": f.Alto, "minithumbnail": mini, dentro: p.formaFile(f)}}
	}
	suono := func(t, fuori, dentro string) O {
		f := p.file(m.File)
		if f == nil {
			return O{"@type": "messageUnsupported"}
		}
		return O{"@type": t, "caption": did, fuori: O{"file_name": f.Nome, "duration": f.Largo, dentro: p.formaFile(f)}}
	}
	switch m.Tipo {
	case "testo":
		return O{"@type": "messageText", "text": did}
	case "foto":
		f := p.file(m.File)
		if f == nil {
			break
		}
		return O{"@type": "messagePhoto", "caption": did, "photo": O{"minithumbnail": mini, "sizes": []O{{"width": f.Largo, "height": f.Alto, "photo": p.formaFile(f)}}}}
	case "video":
		return media("messageVideo", "video", "video")
	case "file":
		return media("messageDocument", "document", "document")
	case "audio":
		return suono("messageAudio", "audio", "audio")
	case "gif":
		return media("messageAnimation", "animation", "animation")
	case "vocale":
		return suono("messageVoiceNote", "voice_note", "voice")
	case "videomessaggio":
		return media("messageVideoNote", "video_note", "video")
	case "sticker":
		return O{"@type": "messageSticker", "sticker": p.formaSticker(p.file(m.File))}
	case "chiamata":
		return O{"@type": "messageCall"}
	case "posizione":
		return O{"@type": "messageLocation"}
	case "contatto":
		return O{"@type": "messageContact"}
	case "sondaggio":
		return p.formaSondaggio(m)
	case "scaduto":
		return O{"@type": "messageSoloDalTelefono"}
	}
	return O{"@type": "messageUnsupported"}
}

func (p *Ponte) formaMsg(m *Msg) O {
	o := O{"@type": "message", "id": m.ID, "chat_id": m.Chat, "sender_id": O{"@type": "messageSenderUser", "user_id": m.Autore}, "is_outgoing": m.Mio, "date": m.Data, "edit_date": m.Modificato, "is_pinned": m.Fissato > time.Now().Unix(), "content": p.contenuto(m)}
	switch m.Stato {
	case 1:
		o["sending_state"] = O{"@type": "messageSendingStatePending"}
	case 2:
		o["sending_state"] = O{"@type": "messageSendingStateFailed"}
	}
	if m.Risponde != "" {
		var id int64
		p.una("select id from messaggio where chat=? and wid=?", []any{m.Chat, m.Risponde}, &id)
		o["reply_to"] = O{"@type": "messageReplyToMessage", "message_id": id}
	}
	if v := p.reazioni(m); len(v) > 0 {
		o["interaction_info"] = O{"reactions": O{"reactions": v}}
	}
	return o
}

func (p *Ponte) reazioni(m *Msg) (f []O) {
	r, e := p.db.QueryContext(sfondo, "select emoji,count(*),max(autore=?) from reazione where chat=? and wid=? group by emoji order by 2 desc,1", p.io, m.Chat, m.WID)
	if e != nil {
		return
	}
	defer r.Close()
	for r.Next() {
		var x string
		var n int64
		var mia bool
		if r.Scan(&x, &n, &mia) == nil {
			f = append(f, O{"type": O{"emoji": x}, "total_count": n, "is_chosen": mia})
		}
	}
	return
}

func (p *Ponte) formaMsgs(v []*Msg) O {
	f := make([]O, 0, len(v))
	for _, m := range v {
		p.presenta(m.Autore)
		f = append(f, p.formaMsg(m))
	}
	return O{"@type": "messages", "total_count": len(f), "messages": f}
}
