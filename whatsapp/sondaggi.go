package main

// I SONDAGGI: le scelte stanno nel messaggio che li ha creati (`crudo`); ogni voto e' un messaggio cifrato a parte, che
// dice le scelte con la loro impronta. In archivio resta l'ultimo voto di ognuno.

import (
	"encoding/hex"
	"strings"
	"time"

	"go.mau.fi/whatsmeow"
	"go.mau.fi/whatsmeow/proto/waE2E"
	"go.mau.fi/whatsmeow/types"
	"go.mau.fi/whatsmeow/types/events"
	"google.golang.org/protobuf/proto"
)

// sondaggio: la domanda e le scelte, in qualunque versione arrivino; nil se il messaggio e' altro.
func sondaggio(m *waE2E.Message) *waE2E.PollCreationMessage {
	if m == nil {
		return nil
	}
	for _, x := range []*waE2E.PollCreationMessage{m.PollCreationMessage, m.PollCreationMessageV2, m.PollCreationMessageV3, m.PollCreationMessageV5, m.PollCreationMessageV6} {
		if x != nil {
			return x
		}
	}
	if x := m.GetPollCreationMessageV4().GetMessage(); x != nil {
		return sondaggio(x)
	}
	return sondaggio(m.GetEphemeralMessage().GetMessage())
}

func (p *Ponte) sondaggioDi(m *Msg) *waE2E.PollCreationMessage {
	var crudo []byte
	x := &waE2E.Message{}
	if m.Tipo != "sondaggio" || !p.una("select crudo from messaggio where chat=? and id=?", []any{m.Chat, m.ID}, &crudo) || proto.Unmarshal(crudo, x) != nil {
		return nil
	}
	return sondaggio(x)
}

func nomiDi(s *waE2E.PollCreationMessage) (f []string) {
	for _, x := range s.GetOptions() {
		f = append(f, x.GetOptionName())
	}
	return
}

func impronte(v [][]byte) string {
	f := make([]string, len(v))
	for i, x := range v {
		f[i] = hex.EncodeToString(x)
	}
	return strings.Join(f, ",")
}

func scaduto(s *waE2E.PollCreationMessage) bool {
	fine := s.GetEndTime()
	if fine > 1e12 {
		fine /= 1000
	}
	return fine > 0 && fine <= time.Now().Unix()
}

func (p *Ponte) formaSondaggio(m *Msg) O {
	s := p.sondaggioDi(m)
	nomi := nomiDi(s)
	chiavi := make([]string, len(nomi))
	for i, x := range whatsmeow.HashPollOptions(nomi) {
		chiavi[i] = hex.EncodeToString(x)
	}
	conti, mie, votanti := map[string]int64{}, map[string]bool{}, int64(0)
	if r, e := p.db.QueryContext(sfondo, "select autore,scelte from voto where chat=? and wid=? and scelte<>''", m.Chat, m.WID); e == nil {
		for r.Next() {
			var chi int64
			var quali string
			if r.Scan(&chi, &quali) != nil {
				continue
			}
			votanti++
			for _, x := range strings.Split(quali, ",") {
				conti[x]++
				mie[x] = mie[x] || chi == p.io
			}
		}
		r.Close()
	}
	quiz := s.GetPollType() == waE2E.PollType_QUIZ
	genere, votato := O{"@type": "pollTypeRegular"}, false
	scelte := make([]O, len(nomi))
	for i, n := range nomi {
		k := chiavi[i]
		votato = votato || mie[k]
		percento := int64(0)
		if votanti > 0 {
			percento = (conti[k]*100 + votanti/2) / votanti
		}
		scelte[i] = O{"text": testoF(n), "voter_count": conti[k], "vote_percentage": percento, "is_chosen": mie[k]}
	}
	if quiz {
		genere = O{"@type": "pollTypeQuiz"}
		for i, n := range nomi {
			if votato && n == s.GetCorrectAnswer().GetOptionName() {
				genere["correct_option_ids"] = []int{i}
			}
		}
	}
	return O{"@type": "messagePoll", "poll": O{"question": testoF(m.Testo), "options": scelte, "total_voter_count": votanti, "is_anonymous": s.GetHideParticipantName(),
		"allows_multiple_answers": s.GetSelectableOptionsCount() != 1, "allows_revoting": !quiz, "is_closed": scaduto(s), "type": genere}}
}

// votato: qualcuno ha votato, ha cambiato idea o ha ritirato il voto (nessuna scelta). Vale l'ultimo, anche se arriva prima.
func (p *Ponte) votato(c *Chat, wid string, chi int64, scelte [][]byte, quando int64) {
	p.fai("insert into voto values(?,?,?,?,?) on conflict(chat,wid,autore) do update set scelte=excluded.scelte,quando=excluded.quando where excluded.quando>=voto.quando", c.ID, wid, chi, impronte(scelte), quando)
}

func (p *Ponte) mostraVoti(c *Chat, wid string) {
	if m := p.perWid(c.ID, wid); m != nil {
		manda("updateMessageContent", O{"chat_id": c.ID, "message_id": m.ID, "new_content": p.contenuto(m)})
	}
}

// arrivaVoto: un voto gia' decifrato.
func (p *Ponte) arrivaVoto(e *events.Message, v *waE2E.PollVoteMessage) {
	alt := e.Info.SenderAlt
	if e.Info.IsFromMe {
		alt = e.Info.RecipientAlt
	}
	if e.Info.IsGroup {
		alt = types.EmptyJID
	}
	c := p.chat[p.idDi(e.Info.Chat, alt)]
	if c == nil {
		return
	}
	u := e.Message.GetPollUpdateMessage()
	quando := u.GetSenderTimestampMS()
	if quando == 0 {
		quando = e.Info.Timestamp.UnixMilli()
	}
	wid := u.GetPollCreationMessageKey().GetID()
	p.votato(c, wid, p.autore(&e.Info), v.GetSelectedOptions(), quando)
	p.mostraVoti(c, wid)
}

// vota prepara il mio voto: le scelte sono posti, da 0; nessuna lo ritira. Chi chiama tiene il lucchetto.
func (p *Ponte) vota(c *Chat, m *Msg, posti []int64) (*types.MessageInfo, []string, error) {
	s := p.sondaggioDi(m)
	if s == nil {
		return nil, nil, Guasto{400, "questo messaggio non è un sondaggio"}
	}
	if scaduto(s) {
		return nil, nil, Guasto{400, "il sondaggio è chiuso"}
	}
	nomi, scelti := nomiDi(s), []string{}
	for _, i := range posti {
		if i < 0 || i >= int64(len(nomi)) {
			return nil, nil, Guasto{400, "il sondaggio non ha questa scelta"}
		}
		scelti = append(scelti, nomi[i])
	}
	if n := s.GetSelectableOptionsCount(); n > 0 && len(scelti) > int(n) {
		return nil, nil, Guasto{400, "il sondaggio non accetta così tante scelte"}
	}
	chi, _ := types.ParseJID(m.Indirizzo)
	return &types.MessageInfo{ID: m.WID, Timestamp: time.Unix(m.Data, 0), MessageSource: types.MessageSource{Chat: c.JID, Sender: chi, IsFromMe: m.Mio, IsGroup: c.Gruppo}}, scelti, nil
}

// nuovoSondaggio: quello che crea la persona, con la chiave che serve a leggerne i voti.
func (p *Ponte) nuovoSondaggio(in O) *waE2E.Message {
	var nomi []string
	v, _ := in["options"].([]any)
	for _, x := range v {
		if s, si := x.(map[string]any); si {
			nomi = append(nomi, txt(ogg(s, "text"), "text"))
		}
	}
	quante := 1
	if si(in, "allows_multiple_answers") {
		quante = 0 // quante se ne vuole
	}
	return p.cli.BuildPollCreation(txt(ogg(in, "question"), "text"), nomi, quante)
}
