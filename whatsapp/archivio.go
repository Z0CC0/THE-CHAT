package main

// L'ARCHIVIO: chat, messaggi, reazioni e file di WhatsApp, in un database SQLite cifrato (Adiantum).
// Le chiavi del collegamento stanno in un altro database, quello di whatsmeow: `sql` non le puo' leggere.

import (
	"context"
	"database/sql"
	"encoding/base64"
	"fmt"
	"os"
	"strings"
	"time"

	_ "github.com/ncruces/go-sqlite3/driver"
	_ "github.com/ncruces/go-sqlite3/vfs/adiantum"
	"go.mau.fi/whatsmeow/types"
)

// Gli id di WhatsApp cominciano da qui: non si confondono con quelli di Telegram, e stanno nei 53 bit del JSON.
const base = int64(1) << 52

const schema = `
create table if not exists persona(jid text primary key, id integer not null) without rowid;
create index if not exists persona_id on persona(id);
create table if not exists chat(id integer primary key, jid text not null, gruppo integer not null, titolo text not null, non_letti integer not null, segnata integer not null,
 fissata integer not null, archiviata integer not null, muta_fino integer not null, bozza text not null, letti_da_me integer not null, letti_da_loro integer not null,
 ultimo integer not null, foto integer not null, membri integer not null, effimeri integer not null);
create table if not exists messaggio(chat integer not null, id integer not null, wid text not null, autore integer not null, indirizzo text not null, mio integer not null, data integer not null,
 modificato integer not null, tipo text not null, testo text not null, file integer not null, mini blob, risponde_a text not null, stato integer not null, scade integer not null, crudo blob,
 primary key(chat, id)) without rowid;
create unique index if not exists messaggio_wid on messaggio(wid, chat);
create index if not exists messaggio_scade on messaggio(scade) where scade > 0;
create table if not exists reazione(chat integer not null, wid text not null, autore integer not null, emoji text not null, primary key(chat, wid, autore)) without rowid;
create table if not exists voto(chat integer not null, wid text not null, autore integer not null, scelte text not null, quando integer not null, primary key(chat, wid, autore)) without rowid;
create table if not exists file(id integer primary key, chat integer not null, wid text not null, genere text not null, nome text not null, mime text not null, byte integer not null, largo integer not null,
 alto integer not null, percorso text not null, via text not null, chiave blob, sha blob, sha_cifrato blob);
create table if not exists scelta(nome text primary key, valore text not null) without rowid;` + tavolaSticker

func indirizzo(file, chiave string, altro string) string {
	return "file:" + strings.ReplaceAll(strings.ReplaceAll(file, "\\", "/"), "%", "%25") + "?vfs=adiantum&hexkey=" + chiave +
		"&_pragma=busy_timeout(10000)&_pragma=temp_store(memory)&_pragma=cache_size(-512)&_pragma=journal_mode(wal)&_pragma=synchronous(normal)" + altro
}

// La chiave arriva dal motore in base64: 32 byte.
func esadecimale(chiave string) (string, error) {
	b, e := base64.StdEncoding.DecodeString(chiave)
	if e != nil || len(b) != 32 {
		return "", fmt.Errorf("la chiave dell'archivio non è valida")
	}
	return fmt.Sprintf("%x", b), nil
}

type Chat struct {
	ID        int64
	JID       types.JID // come lo chiama WhatsApp in questa chat: a cui si risponde
	Gruppo    bool
	Titolo    string
	NonLetti  int64
	Segnata   bool
	Fissata   int64
	Arch      bool
	Muta      int64 // fino a quando, in secondi; -1 per sempre
	Bozza     string
	LettiMe   int64
	LettiLoro int64
	Ultimo    int64
	Foto      int64
	Membri    int64
	Fuori     bool // un gruppo da cui si e' usciti
	Effimeri  int64
}

type Msg struct {
	Chat, ID   int64
	WID        string
	Autore     int64
	Indirizzo  string
	Mio        bool
	Data       int64
	Modificato int64
	Tipo       string
	Testo      string
	File       int64
	Mini       []byte
	Risponde   string
	Stato      int64 // 0 a posto, 1 in invio, 2 non riuscito
	Scade      int64
	Fissato    int64 // fino a quando
	Crudo      []byte
}

type File struct {
	ID, Chat              int64
	WID, Genere, Nome     string
	Mime                  string
	Byte, Largo, Alto     int64 // di audio e vocali Largo sono i secondi
	Percorso, Via         string
	Chiave, Sha, ShaCifra []byte
	Onda                  []byte // di un vocale che parte; non si conserva
}

const colMsg = "chat,id,wid,autore,indirizzo,mio,data,modificato,tipo,testo,file,mini,risponde_a,stato,scade,fissato"

var sfondo = context.Background()

func apri(file, chiave string) (*sql.DB, *sql.Conn, error) {
	db, e := sql.Open("sqlite3", indirizzo(file, chiave, "&_pragma=locking_mode(exclusive)"))
	if e != nil {
		return nil, nil, e
	}
	c, e := db.Conn(sfondo)
	if e == nil {
		_, e = c.ExecContext(sfondo, schema)
	}
	// le colonne nate dopo la prima versione
	for _, x := range [][2]string{{"messaggio", "fissato"}, {"chat", "fuori"}} {
		var n int
		if e == nil {
			e = c.QueryRowContext(sfondo, "select count(*) from pragma_table_info(?) where name=?", x[0], x[1]).Scan(&n)
		}
		if e == nil && n == 0 {
			_, e = c.ExecContext(sfondo, "alter table "+x[0]+" add column "+x[1]+" integer not null default 0")
		}
	}
	if e != nil {
		db.Close()
		return nil, nil, e
	}
	return db, c, nil
}

func (p *Ponte) fai(q string, a ...any) {
	if p.db == nil {
		return
	}
	if _, e := p.db.ExecContext(sfondo, q, a...); e != nil {
		fmt.Fprintln(os.Stderr, "archivio:", e) // l'errore di SQLite non contiene i testi
	}
}

// Una riga; falso se non c'e'.
func (p *Ponte) una(q string, a []any, dove ...any) bool {
	return p.db != nil && p.db.QueryRowContext(sfondo, q, a...).Scan(dove...) == nil
}

// Molti cambiamenti, una scrittura sola.
func (p *Ponte) insieme(f func()) {
	p.fai("begin immediate")
	defer p.fai("commit")
	f()
}

func (p *Ponte) caricaTutto() error {
	r, e := p.db.QueryContext(sfondo, "select jid,id from persona")
	if e != nil {
		return e
	}
	for r.Next() {
		var j string
		var id int64
		if r.Scan(&j, &id) == nil {
			p.ricorda(j, id)
		}
	}
	r.Close()
	r, e = p.db.QueryContext(sfondo, "select id,jid,gruppo,titolo,non_letti,segnata,fissata,archiviata,muta_fino,bozza,letti_da_me,letti_da_loro,ultimo,foto,membri,effimeri,fuori from chat")
	if e != nil {
		return e
	}
	for r.Next() {
		c, j := &Chat{}, ""
		if e := r.Scan(&c.ID, &j, &c.Gruppo, &c.Titolo, &c.NonLetti, &c.Segnata, &c.Fissata, &c.Arch, &c.Muta, &c.Bozza, &c.LettiMe, &c.LettiLoro, &c.Ultimo, &c.Foto, &c.Membri, &c.Effimeri, &c.Fuori); e == nil {
			c.JID, _ = types.ParseJID(j)
			p.chat[c.ID] = c
		}
	}
	r.Close()
	p.fai("update messaggio set stato=2 where stato=1") // interrotti da una chiusura
	var v string
	p.togliArchivio = p.una("select valore from scelta where nome='togli_archivio'", nil, &v) && v == "1"
	return nil
}

func (p *Ponte) salva(c *Chat) {
	p.fai("insert or replace into chat(id,jid,gruppo,titolo,non_letti,segnata,fissata,archiviata,muta_fino,bozza,letti_da_me,letti_da_loro,ultimo,foto,membri,effimeri,fuori) values(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)", c.ID, c.JID.String(), c.Gruppo, c.Titolo, c.NonLetti, c.Segnata, c.Fissata, c.Arch, c.Muta, c.Bozza,
		c.LettiMe, c.LettiLoro, c.Ultimo, c.Foto, c.Membri, c.Effimeri, c.Fuori)
}

func (p *Ponte) ricorda(jid string, id int64) {
	p.ids[jid] = id
	j, e := types.ParseJID(jid)
	if e == nil && (p.jid[id].IsEmpty() || j.Server != types.HiddenUserServer) {
		p.jid[id] = j // il numero, se c'e', vale piu' dell'indirizzo nascosto
	}
	if id > p.ultimoId {
		p.ultimoId = id
	}
}

func numero(j types.JID) bool   { return j.Server == types.DefaultUserServer }
func nascosto(j types.JID) bool { return j.Server == types.HiddenUserServer }

// idDi da' sempre lo stesso id a una persona, che si presenti col numero o con l'indirizzo nascosto (LID).
func (p *Ponte) idDi(j types.JID, alt ...types.JID) int64 {
	j = j.ToNonAD()
	id, c := p.ids[j.String()]
	if c && !(nascosto(j) && nascosto(p.jid[id])) {
		return id
	}
	var altro types.JID
	if len(alt) > 0 && !alt[0].IsEmpty() {
		altro = alt[0].ToNonAD()
	} else if p.cli != nil && p.cli.Store.LIDs != nil {
		if nascosto(j) {
			altro, _ = p.cli.Store.LIDs.GetPNForLID(sfondo, j)
		} else if numero(j) {
			altro, _ = p.cli.Store.LIDs.GetLIDForPN(sfondo, j)
		}
		altro = altro.ToNonAD()
	}
	if altro == j || altro.Server == j.Server {
		altro = types.EmptyJID
	}
	if !altro.IsEmpty() {
		b, cb := p.ids[altro.String()]
		switch {
		case c && cb && b != id:
			if nascosto(j) {
				p.unisci(id, b)
				return b
			}
			p.unisci(b, id)
			return id
		case cb && !c:
			p.impara(j, b)
			return b
		}
	}
	if !c {
		id = max(p.ultimoId, base) + 1
		p.impara(j, id)
	}
	if !altro.IsEmpty() {
		p.impara(altro, id)
	}
	return id
}

func (p *Ponte) impara(j types.JID, id int64) {
	p.ricorda(j.String(), id)
	p.fai("insert or replace into persona values(?,?)", j.String(), id)
}

// unisci: si e' scoperto che due id sono la stessa persona.
func (p *Ponte) unisci(da, a int64) {
	for j, id := range p.ids {
		if id == da {
			x, _ := types.ParseJID(j)
			p.impara(x, a)
		}
	}
	delete(p.jid, da)
	p.fai("update messaggio set autore=? where autore=?", a, da)
	p.fai("update or ignore reazione set autore=? where autore=?", a, da)
	p.fai("update or ignore voto set autore=? where autore=?", a, da)
	p.fai("delete from voto where autore=?", da)
	v := p.chat[da]
	if v == nil {
		return
	}
	for _, t := range []string{"messaggio", "reazione", "voto"} {
		p.fai("update or ignore "+t+" set chat=? where chat=?", a, da)
		p.fai("delete from "+t+" where chat=?", da)
	}
	p.fai("update file set chat=? where chat=?", a, da)
	p.fai("delete from chat where id=?", da)
	delete(p.chat, da)
	manda("updateChatPosition", O{"chat_id": da, "position": posizione("chatListMain", 0, false)})
	manda("updateChatPosition", O{"chat_id": da, "position": posizione("chatListArchive", 0, false)})
	c := p.chat[a]
	if c == nil {
		v.ID = a
		p.chat[a], c = v, v
	} else {
		c.Ultimo, c.LettiMe, c.LettiLoro = max(c.Ultimo, v.Ultimo), max(c.LettiMe, v.LettiMe), max(c.LettiLoro, v.LettiLoro)
		c.JID = v.JID
		p.conta(c)
	}
	p.salva(c)
	p.mostra(c)
}

func (p *Ponte) conta(c *Chat) {
	p.una("select count(*) from messaggio where chat=? and id>? and mio=0", []any{c.ID, c.LettiMe}, &c.NonLetti)
}

func leggiMsg(r interface{ Scan(...any) error }) (*Msg, error) {
	m := &Msg{}
	e := r.Scan(&m.Chat, &m.ID, &m.WID, &m.Autore, &m.Indirizzo, &m.Mio, &m.Data, &m.Modificato, &m.Tipo, &m.Testo, &m.File, &m.Mini, &m.Risponde, &m.Stato, &m.Scade, &m.Fissato)
	return m, e
}

func (p *Ponte) messaggi(dove string, a ...any) (f []*Msg) {
	if p.db == nil {
		return
	}
	r, e := p.db.QueryContext(sfondo, "select "+colMsg+" from messaggio where "+dove, a...)
	if e != nil {
		return
	}
	defer r.Close()
	for r.Next() {
		if m, e := leggiMsg(r); e == nil {
			f = append(f, m)
		}
	}
	return
}

func (p *Ponte) messaggio(chat, id int64) *Msg {
	if v := p.messaggi("chat=? and id=?", chat, id); len(v) > 0 {
		return v[0]
	}
	return nil
}
func (p *Ponte) perWid(chat int64, wid string) *Msg {
	if v := p.messaggi("chat=? and wid=?", chat, wid); len(v) > 0 {
		return v[0]
	}
	return nil
}
func (p *Ponte) ultimo(chat int64) *Msg {
	if v := p.messaggi("chat=? order by id desc limit 1", chat); len(v) > 0 {
		return v[0]
	}
	return nil
}

// nuovoId: gli id crescono col tempo, come quelli di TDLib.
func (p *Ponte) nuovoId(chat, data int64) int64 {
	var n sql.NullInt64
	da := data << 20
	if p.una("select max(id) from messaggio where chat=? and id>=? and id<?", []any{chat, da, da + 1<<20}, &n) && n.Valid {
		return n.Int64 + 1
	}
	return da
}

func (p *Ponte) scriviMsg(m *Msg) {
	p.fai("insert or ignore into messaggio("+colMsg+",crudo) values(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)", m.Chat, m.ID, m.WID, m.Autore, m.Indirizzo, m.Mio, m.Data, m.Modificato, m.Tipo, m.Testo, m.File, m.Mini, m.Risponde, m.Stato, m.Scade, m.Fissato, m.Crudo)
}

func (p *Ponte) togliMsg(m *Msg) {
	if m.File != 0 {
		if f := p.file(m.File); f != nil {
			p.togliDalDisco(f)
		}
		p.fai("delete from file where id=?", m.File)
	}
	p.fai("delete from reazione where chat=? and wid=?", m.Chat, m.WID)
	p.fai("delete from voto where chat=? and wid=?", m.Chat, m.WID)
	p.fai("delete from messaggio where chat=? and id=?", m.Chat, m.ID)
}

const colFile = "id,chat,wid,genere,nome,mime,byte,largo,alto,percorso,via,chiave,sha,sha_cifrato"

func (p *Ponte) file(id int64) *File {
	f := &File{}
	if p.una("select "+colFile+" from file where id=?", []any{id}, &f.ID, &f.Chat, &f.WID, &f.Genere, &f.Nome, &f.Mime, &f.Byte, &f.Largo, &f.Alto, &f.Percorso, &f.Via, &f.Chiave, &f.Sha, &f.ShaCifra) {
		return f
	}
	return nil
}

func (p *Ponte) salvaFile(f *File) {
	if f.ID == 0 {
		var n sql.NullInt64
		p.una("select max(id) from file", nil, &n)
		f.ID = max(n.Int64, base) + 1
	}
	p.fai("insert or replace into file("+colFile+") values(?,?,?,?,?,?,?,?,?,?,?,?,?,?)", f.ID, f.Chat, f.WID, f.Genere, f.Nome, f.Mime, f.Byte, f.Largo, f.Alto, f.Percorso, f.Via, f.Chiave, f.Sha, f.ShaCifra)
}

// Una lettura per chi usa i comandi: solo domande, una sola, con un limite di righe e di tempo.
func (p *Ponte) sql(q string, limite int64) (O, error) {
	q = strings.TrimRight(strings.TrimSpace(q), "; \n\t")
	prima := strings.ToLower(q)
	if !(strings.HasPrefix(prima, "select") || strings.HasPrefix(prima, "with") || strings.HasPrefix(prima, "values")) {
		return nil, Guasto{400, "solo domande: la query comincia con select, with o values"}
	}
	ctx, basta := context.WithTimeout(sfondo, 10*time.Second)
	defer basta()
	p.fai("pragma query_only=on")
	defer p.fai("pragma query_only=off")
	r, e := p.db.QueryContext(ctx, q)
	if e != nil {
		return nil, Guasto{400, e.Error()}
	}
	defer r.Close()
	col, _ := r.Columns()
	righe, tagliate := []any{}, false
	for r.Next() {
		if int64(len(righe)) >= limite {
			tagliate = true
			break
		}
		v, dove := make([]any, len(col)), make([]any, len(col))
		for i := range v {
			dove[i] = &v[i]
		}
		if e := r.Scan(dove...); e != nil {
			return nil, Guasto{400, e.Error()}
		}
		for i := range v {
			if b, si := v[i].([]byte); si {
				v[i] = fmt.Sprintf("[%d byte]", len(b))
			}
		}
		righe = append(righe, v)
	}
	if e := r.Err(); e != nil {
		return nil, Guasto{400, e.Error()}
	}
	return O{"@type": "righe", "colonne": col, "righe": righe, "tagliate": tagliate}, nil
}
