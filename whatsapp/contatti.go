package main

// LA RUBRICA: chi si puo' cercare per nome o per numero, anche se non c'e' ancora una chat.

import (
	"cmp"
	"context"
	"slices"
	"strings"
	"time"

	"go.mau.fi/whatsmeow/types"
)

var senzaAccenti = strings.NewReplacer("à", "a", "á", "a", "â", "a", "ä", "a", "ã", "a", "è", "e", "é", "e", "ê", "e", "ë", "e", "ì", "i", "í", "i", "î", "i", "ï", "i", "ò", "o", "ó", "o", "ô", "o", "ö", "o", "õ", "o", "ù", "u", "ú", "u", "û", "u", "ü", "u", "ç", "c", "ñ", "n")

func liscia(t string) string { return senzaAccenti.Replace(strings.ToLower(t)) }

// comincia dice se ogni parola cercata comincia una parola del nome.
func comincia(nome string, parole []string) bool {
	suoi := strings.Fields(liscia(nome))
	for _, c := range parole {
		if !slices.ContainsFunc(suoi, func(p string) bool { return strings.HasPrefix(strings.TrimLeft(p, "(\"'"), c) }) {
			return false
		}
	}
	return true
}

// cifre: il numero cercato, "" se non e' un numero.
func cifre(t string) string {
	f := strings.NewReplacer(" ", "", "+", "", "-", "", "(", "", ")", "", ".", "", "/", "").Replace(t)
	if strings.Trim(f, "0123456789") != "" {
		return ""
	}
	return strings.TrimPrefix(f, "00")
}

// cercaContatti legge la rubrica dal disco, una riga alla volta: whatsmeow se la terrebbe tutta in memoria.
func (p *Ponte) cercaContatti(q string, quanti int) (O, error) {
	p.mu.Lock()
	db, cli, pronto := p.suo, p.cli, p.db != nil && p.pronto
	p.mu.Unlock()
	if !pronto {
		return nil, Guasto{401, "WhatsApp non è collegato: si entra dalla finestra"}
	}
	parole, n := strings.Fields(liscia(q)), cifre(q)
	r, e := db.QueryContext(sfondo, `select c.their_jid, coalesce(c.full_name,''), coalesce(c.first_name,''), coalesce(m.pn,'') from whatsmeow_contacts c left join whatsmeow_lid_map m on c.their_jid like '%@lid' and m.lid=replace(c.their_jid,'@lid','') where coalesce(c.full_name,'')<>'' or coalesce(c.first_name,'')<>''`)
	if e != nil {
		return nil, e
	}
	type persona struct {
		j    types.JID
		nome string
	}
	var v []persona
	for r.Next() {
		var jid, nome, primo, suo string
		if r.Scan(&jid, &nome, &primo, &suo) != nil {
			continue
		}
		if nome == "" {
			nome = primo
		}
		j, e := types.ParseJID(jid)
		if e == nil && nascosto(j) && suo != "" { // salvata con l'indirizzo nascosto: vale il numero, se si conosce
			j = types.NewJID(suo, types.DefaultUserServer)
		}
		if e != nil || !numero(j) && !nascosto(j) || !comincia(nome, parole) && !(len(n) > 2 && numero(j) && strings.Contains(j.User, n)) {
			continue
		}
		v = append(v, persona{j, nome})
	}
	r.Close()
	// la stessa persona puo' esserci col numero e con l'indirizzo nascosto
	visti, k := map[types.JID]bool{}, 0
	for _, x := range v {
		if !visti[x.j] {
			visti[x.j] = true
			v[k] = x
			k++
		}
	}
	v = v[:k]
	slices.SortFunc(v, func(a, b persona) int { return cmp.Compare(liscia(a.nome), liscia(b.nome)) })
	f := []O{}
	for _, x := range v[:min(len(v), quanti)] {
		f = append(f, p.trovato(x.j, x.nome, true))
	}
	if len(f) == 0 && len(n) >= 9 {
		// WhatsApp si interroga solo quando la persona lo apre: controllare tanti numeri puo' far bloccare il proprio
		if mio := cli.Store.GetJID().User; !strings.HasPrefix(strings.TrimSpace(q), "+") && !strings.HasPrefix(strings.TrimSpace(q), "00") && len(n) < len(mio) {
			n = mio[:len(mio)-len(n)] + n // senza prefisso si prova quello del proprio
		}
		f = append(f, p.trovato(types.NewJID(n, types.DefaultUserServer), "+"+n, false))
	}
	return O{"@type": "contatti", "contatti": f}, nil
}

// chatDi: la chat che c'e' gia' con una persona, anche se WhatsApp la conosce solo con l'indirizzo nascosto. 0 se non c'e'.
func (p *Ponte) chatDi(j types.JID) int64 {
	if id := p.ids[j.String()]; id != 0 {
		return id
	}
	if numero(j) {
		if a, _ := p.cli.Store.LIDs.GetLIDForPN(sfondo, j); !a.IsEmpty() {
			return p.ids[a.ToNonAD().String()]
		}
	}
	return 0
}

func (p *Ponte) trovato(j types.JID, nome string, contatto bool) O {
	sotto := ""
	if !contatto {
		sotto = "Cerca su WhatsApp"
	} else if numero(j) {
		sotto = "+" + j.User
	}
	p.mu.Lock()
	defer p.mu.Unlock()
	return O{"jid": j.String(), "nome": nome, "sotto": sotto, "contatto": contatto, "chat": p.chatDi(j)}
}

// apriContatto apre la chat con chi si e' trovato cercando, senza mandare niente: entra nell'elenco col primo messaggio.
// Un numero fuori dalla rubrica si controlla adesso, se chi chiede puo' farlo.
func (p *Ponte) apriContatto(jid string, puo bool) (O, error) {
	j, e := types.ParseJID(jid)
	if e != nil || j.User == "" || !numero(j) && !nascosto(j) {
		return nil, Guasto{400, "questo contatto non c'è"}
	}
	p.mu.Lock()
	cli, rete, pronto, noto := p.cli, p.rete, p.db != nil && p.pronto, p.db != nil && p.chatDi(j) != 0
	p.mu.Unlock()
	if !pronto {
		return nil, Guasto{401, "WhatsApp non è collegato: si entra dalla finestra"}
	}
	var alt types.JID
	if !noto && numero(j) {
		inRubrica := func(j types.JID) bool {
			c, _ := cli.Store.Contacts.GetContact(sfondo, j)
			return c.FullName != "" || c.FirstName != ""
		}
		if a, _ := cli.Store.LIDs.GetLIDForPN(sfondo, j); !a.IsEmpty() && inRubrica(a.ToNonAD()) { // salvato con l'indirizzo nascosto: e' in rubrica anche lui
			alt = a.ToNonAD()
		} else if !inRubrica(j) {
			if !puo {
				return nil, Guasto{403, "questo numero non è in rubrica, e cercarlo dal terminale è spento: serve l'interruttore ai_invia"}
			}
			if j, alt, e = cercaNumero(rete, j.User); e != nil {
				return nil, e
			}
		}
	}
	p.mu.Lock()
	defer p.mu.Unlock()
	if p.db == nil {
		return nil, Guasto{401, "WhatsApp non è collegato: si entra dalla finestra"}
	}
	c := p.apriChat(j, alt)
	p.salva(c)
	p.mostra(c)
	return p.formaChat(c), nil
}

// cercaNumero chiede a WhatsApp se un numero c'e'. Vale il numero che dice lei: in certi Paesi ne esistono due forme.
func cercaNumero(rete Rete, n string) (j, nascosta types.JID, _ error) {
	ctx, basta := context.WithTimeout(sfondo, 5*time.Second)
	defer basta()
	v, e := rete.IsOnWhatsApp(ctx, []string{"+" + n})
	if e != nil {
		return j, nascosta, Guasto{502, "WhatsApp non risponde: riprova fra poco"}
	}
	for _, x := range v {
		if x.IsIn && numero(x.PhoneNumber) {
			if nascosto(x.JID) {
				nascosta = x.JID.ToNonAD()
			}
			return x.PhoneNumber.ToNonAD(), nascosta, nil
		} else if x.IsIn && numero(x.JID) {
			return x.JID.ToNonAD(), nascosta, nil
		}
	}
	return j, nascosta, Guasto{404, "il numero +" + n + " non è su WhatsApp"}
}
