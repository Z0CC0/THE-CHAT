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
	r, e := db.QueryContext(sfondo, "select their_jid, coalesce(full_name,''), coalesce(first_name,'') from whatsmeow_contacts where coalesce(full_name,'')<>'' or coalesce(first_name,'')<>''")
	if e != nil {
		return nil, e
	}
	type persona struct {
		j    types.JID
		nome string
	}
	var v []persona
	for r.Next() {
		var jid, nome, primo string
		if r.Scan(&jid, &nome, &primo) != nil {
			continue
		}
		if nome == "" {
			nome = primo
		}
		j, e := types.ParseJID(jid)
		if e != nil || !numero(j) && !nascosto(j) || !comincia(nome, parole) && !(len(n) > 2 && numero(j) && strings.Contains(j.User, n)) {
			continue
		}
		v = append(v, persona{j, nome})
	}
	r.Close()
	// la stessa persona puo' esserci col numero e con l'indirizzo nascosto: vale il numero
	visti, k := map[types.JID]bool{}, 0
	for _, x := range v {
		if nascosto(x.j) {
			if a, _ := cli.Store.LIDs.GetPNForLID(sfondo, x.j); !a.IsEmpty() {
				x.j = a.ToNonAD()
			}
		}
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

func (p *Ponte) trovato(j types.JID, nome string, contatto bool) O {
	sotto := ""
	if !contatto {
		sotto = "Cerca su WhatsApp"
	} else if numero(j) {
		sotto = "+" + j.User
	}
	p.mu.Lock()
	defer p.mu.Unlock()
	return O{"jid": j.String(), "nome": nome, "sotto": sotto, "contatto": contatto, "chat": p.ids[j.String()]}
}

// apriContatto apre la chat con chi si e' trovato cercando, senza mandare niente: entra nell'elenco col primo messaggio.
// Un numero fuori dalla rubrica si controlla adesso, se chi chiede puo' farlo.
func (p *Ponte) apriContatto(jid string, puo bool) (O, error) {
	j, e := types.ParseJID(jid)
	if e != nil || j.User == "" || !numero(j) && !nascosto(j) {
		return nil, Guasto{400, "questo contatto non c'è"}
	}
	p.mu.Lock()
	cli, rete, pronto, noto := p.cli, p.rete, p.db != nil && p.pronto, p.ids[j.String()] != 0
	p.mu.Unlock()
	if !pronto {
		return nil, Guasto{401, "WhatsApp non è collegato: si entra dalla finestra"}
	}
	if !noto && numero(j) {
		if c, _ := cli.Store.Contacts.GetContact(sfondo, j); c.FullName == "" && c.FirstName == "" {
			if !puo {
				return nil, Guasto{403, "questo numero non è in rubrica, e cercarlo dal terminale è spento: serve l'interruttore ai_invia"}
			}
			if j, e = cercaNumero(rete, j.User); e != nil {
				return nil, e
			}
		}
	}
	p.mu.Lock()
	defer p.mu.Unlock()
	if p.db == nil {
		return nil, Guasto{401, "WhatsApp non è collegato: si entra dalla finestra"}
	}
	c := p.apriChat(j, types.EmptyJID)
	p.mostra(c)
	return p.formaChat(c), nil
}

// cercaNumero chiede a WhatsApp se un numero c'e'.
func cercaNumero(rete Rete, n string) (types.JID, error) {
	ctx, basta := context.WithTimeout(sfondo, 5*time.Second)
	defer basta()
	v, e := rete.IsOnWhatsApp(ctx, []string{"+" + n})
	if e != nil {
		return types.EmptyJID, Guasto{502, "WhatsApp non risponde: riprova fra poco"}
	}
	for _, x := range v {
		if x.IsIn && numero(x.PhoneNumber) {
			return x.PhoneNumber.ToNonAD(), nil
		} else if x.IsIn && numero(x.JID) {
			return x.JID.ToNonAD(), nil
		}
	}
	return types.EmptyJID, Guasto{404, "il numero +" + n + " non è su WhatsApp"}
}
