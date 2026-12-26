"""Prova il ponte di WhatsApp da solo, col telefono finto: python prove/ponte.py <finta.exe>. Una riga per controllo."""
import base64, json, os, queue, subprocess, sys, tempfile, threading, time

EXE = os.path.abspath(sys.argv[1])
fuori = []

def ok(nome, vero, altro=""):
    fuori.append(bool(vero))
    print(("OK    " if vero else "ROTTO ") + nome + ("" if vero else f"  {altro}"))

class Ponte:
    def __init__(self, cartella, chiave):
        self.reg = os.path.join(cartella, "registro.txt")
        self.p = subprocess.Popen([EXE], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env={**os.environ, "THECHAT_WAFINTA_LOG": self.reg, "THECHAT_WAFINTA_QR": "0.2"})
        self.novita, self.risposte, self.n = [], {}, 0
        self.c = threading.Condition()
        self.errori = []
        threading.Thread(target=self.leggi, daemon=True).start()
        threading.Thread(target=lambda: self.errori.extend(self.p.stderr), daemon=True).start()
        self.dati = {"database_directory": cartella, "files_directory": os.path.join(cartella, "file"), "database_encryption_key": chiave}
    def leggi(self):
        for r in self.p.stdout:
            o = json.loads(r)
            with self.c:
                if "@extra" in o: self.risposte[o["@extra"]] = o
                else: self.novita.append(o)
                self.c.notify_all()
    def chiedi(self, tipo, **k):
        self.n += 1; n = self.n
        self.p.stdin.write((json.dumps({"@type": tipo, "@extra": n, **k}) + "\n").encode()); self.p.stdin.flush()
        with self.c:
            if not self.c.wait_for(lambda: n in self.risposte, 15): raise SystemExit(f"nessuna risposta a {tipo}: {self.errori}")
            return self.risposte[n]
    def aspetta(self, tipo, f=lambda o: True, da=0, attesa=6):
        with self.c:
            self.c.wait_for(lambda: any(o["@type"] == tipo and f(o) for o in self.novita[da:]), attesa)
            return next((o for o in self.novita[da:] if o["@type"] == tipo and f(o)), None)
    def stato(self, s, da=0): return self.aspetta("updateAuthorizationState", lambda o: o["authorization_state"]["@type"] == s, da)
    def registro(self): return [json.loads(x) for x in open(self.reg, encoding="utf-8")] if os.path.exists(self.reg) else []
    def chat(self):
        f = {}
        for o in self.novita:
            if o["@type"] == "updateNewChat": f[o["chat"]["id"]] = dict(o["chat"])
            elif o.get("chat_id") in f:
                c = f[o["chat_id"]]
                if o["@type"] == "updateChatTitle": c["title"] = o["title"]
                if o["@type"] == "updateChatReadInbox": c["unread_count"] = o["unread_count"]
                if o["@type"] == "updateChatReadOutbox": c["last_read_outbox_message_id"] = o["last_read_outbox_message_id"]
                if o["@type"] == "updateChatLastMessage": c["last_message"], c["positions"] = o["last_message"], o["positions"]
                if o["@type"] == "updateChatPosition": c["positions"] = [x for x in c["positions"] if x["list"] != o["position"]["list"]] + [o["position"]]
        return {c["title"]: c for c in f.values() if any(x["order"] != "0" for x in c["positions"])}
    def testi(self, id, **k):
        return [m["content"].get("text", m["content"].get("caption", {})).get("text", m["content"]["@type"]) for m in self.chiedi("getChatHistory", chat_id=id, from_message_id=0, limit=50, **k)["messages"]]
    def fine(self): self.p.stdin.close(); return self.p.wait(10)

d = tempfile.mkdtemp(prefix="the-chat-wa-")
chiave = base64.b64encode(os.urandom(32)).decode()
p = Ponte(d, chiave)
ok("chiede i parametri", p.stato("authorizationStateWaitTdlibParameters"))
ok("prima dell'accesso non fa niente", p.chiedi("getStorageStatisticsFast").get("code") == 401)
ok("parametri", p.chiedi("setTdlibParameters", **p.dati)["@type"] == "ok")
q = p.stato("authorizationStateWaitOtherDeviceConfirmation")
ok("il codice QR si aspetta che lo chieda la persona", q and q["authorization_state"]["link"] == "")
p.chiedi("requestQrCodeAuthentication")
ok("arriva il codice", p.aspetta("updateAuthorizationState", lambda o: "2@" in o["authorization_state"].get("link", "")))
ok("si collega", p.stato("authorizationStateReady"))
time.sleep(0.8)
c = p.chat()
ok("le chat", set(c) == {"Marta Esempio", "Gita al lago", "Luca V.", "Nadia Prova", "numero nascosto"}, list(c))
M, G, L, N, X = (c.get(k, {"id": 0}) for k in ["Marta Esempio", "Gita al lago", "Luca V.", "Nadia Prova", "numero nascosto"])
ok("gli stati non sono chat", "uno stato" not in json.dumps(p.novita))
ok("non letti", M["unread_count"] == 1, M["unread_count"])
ok("archiviata", [x["order"] != "0" for x in sorted(N["positions"], key=lambda x: x["list"]["@type"])] == [True, False], N["positions"])
t = p.testi(M["id"])
ok("storia, dal piu' recente", t[0].startswith("Ci vediamo") and "Il lago ieri sera" in t, t)
p.testi(M["id"]); time.sleep(0.6)
ok("la storia vecchia arriva dal telefono", p.testi(M["id"])[-1] == "messaggio vecchio dal telefono", p.testi(M["id"]))
time.sleep(0.2); p.testi(M["id"])
ok("senza ripetere le domande", len([x for x in p.registro() if x[0] == "storia" and x[2] == "M1"]) == 1, [x for x in p.registro() if x[0] == "storia"])
g = p.chiedi("getChatHistory", chat_id=G["id"], from_message_id=0, limit=50)["messages"]
ok("menzione col nome", any("@Marta Esempio porti" in json.dumps(m, ensure_ascii=False) for m in g))
ok("visualizza una volta: solo dal telefono", g[0]["content"]["@type"] == "messageSoloDalTelefono", g[0]["content"])
ok("risposta a un messaggio", g[1]["reply_to"]["message_id"] == g[2]["id"], g[1])
ok("numero e indirizzo nascosto sono la stessa persona", g[1]["sender_id"]["user_id"] == L["id"], (g[1]["sender_id"], L["id"]))
m = [x for x in p.chiedi("getChatHistory", chat_id=M["id"], from_message_id=0, limit=50)["messages"]]
bi = next(x for x in m if x["is_outgoing"])
ok("reazione", bi["interaction_info"]["reactions"]["reactions"][0]["type"]["emoji"] == "❤️")
f = next(x for x in m if x["content"]["@type"] == "messagePhoto")["content"]["photo"]
ok("foto con miniatura e misure", f["minithumbnail"]["data"][:4] == "/9j/" and f["sizes"][0]["width"] == 800)
s = p.chiedi("downloadFile", file_id=f["sizes"][0]["photo"]["id"], synchronous=True)
ok("foto scaricata", s["local"]["is_downloading_completed"] and os.path.getsize(s["local"]["path"]) == s["size"], s)
doc = next(x for x in m if x["content"]["@type"] == "messageDocument")["content"]["document"]
s2 = p.chiedi("downloadFile", file_id=doc["document"]["id"], synchronous=True)
ok("documento col suo nome", s2["local"]["path"].endswith("orari.csv"), s2)
p.chiedi("optimizeStorage", file_types=[{"@type": "fileTypePhoto"}], exclude_chat_ids=[])
ok("pulizia: via la foto, resta il documento", not os.path.exists(s["local"]["path"]) and os.path.exists(s2["local"]["path"]))
p.chiedi("viewMessages", chat_id=M["id"], message_ids=[m[0]["id"]]); time.sleep(0.2)
ok("letti: una ricevuta, e il conto a zero", ["letto", "390000000002@s.whatsapp.net", "390000000002@s.whatsapp.net", ["M5"]] in p.registro() and p.chat()["Marta Esempio"]["unread_count"] == 0, [x for x in p.registro() if x[0] == "letto"])
da = len(p.novita)
r = p.chiedi("sendMessage", chat_id=M["id"], input_message_content={"@type": "inputMessageText", "text": {"text": "Arrivo"}, "clear_draft": True}, reply_to={"message_id": m[0]["id"]})
ok("invio: subito in elenco", r["sending_state"]["@type"].endswith("Pending"))
ok("inviato", p.aspetta("updateMessageSendSucceeded", da=da))
v = [x for x in p.registro() if x[0] == "messaggio"][-1][3]
ok("la risposta cita il messaggio", v["extendedTextMessage"]["contextInfo"]["stanzaID"] == "M5" and "Ci vediamo" in json.dumps(v), v)
ok("letto da lei", p.aspetta("updateChatReadOutbox", lambda o: o["last_read_outbox_message_id"] == r["id"], da))
e = p.aspetta("updateNewMessage", da=da)
ok("arriva la risposta", e and e["message"]["content"]["text"]["text"] == "eco: Arrivo", e)
da = len(p.novita)
p.chiedi("sendMessage", chat_id=M["id"], input_message_content={"@type": "inputMessageText", "text": {"text": "RIFIUTA"}})
z = p.aspetta("updateMessageSendFailed", da=da)
ok("rifiutato: si vede", z and z["message"]["sending_state"]["@type"].endswith("Failed"))
ok("un messaggio mai partito si toglie", p.chiedi("deleteMessages", chat_id=M["id"], message_ids=[z["message"]["id"]], revoke=False)["@type"] == "ok" and p.testi(M["id"]).count("RIFIUTA") == 0)
suo = os.path.join(d, "mio documento.txt"); open(suo, "w").write("ciao")
da = len(p.novita)
p.chiedi("sendMessage", chat_id=G["id"], input_message_content={"@type": "inputMessageDocument", "document": {"document": {"path": suo}}, "caption": {"text": "ecco"}})
ok("documento inviato", p.aspetta("updateMessageSendSucceeded", da=da))
p.chiedi("optimizeStorage", file_types=[{"@type": "fileTypeDocument"}], exclude_chat_ids=[])
ok("i file inviati dalle cartelle della persona non si toccano", os.path.exists(suo) and not os.path.exists(s2["local"]["path"]))
da = len(p.novita)
p.chiedi("sendMessage", chat_id=G["id"], input_message_content={"@type": "inputMessageText", "text": {"text": "SPARISCI"}}); p.aspetta("updateDeleteMessages", da=da); time.sleep(0.2)
t = p.testi(G["id"])
ok("modificato e tolto dall'altro", "seconda stesura" in t and "prima stesura" not in t and "da togliere" not in t, t)
ult = p.chiedi("getChatHistory", chat_id=G["id"], from_message_id=0, limit=50)["messages"]
mia = next(x for x in ult if x["is_outgoing"] and x["content"]["@type"] == "messageText")
sua = next(x for x in ult if not x["is_outgoing"])
ok("modifico il mio", p.chiedi("editMessageText", chat_id=G["id"], message_id=mia["id"], input_message_content={"text": {"text": "cambiato"}})["@type"] == "ok" and "cambiato" in p.testi(G["id"]))
p.chiedi("addMessageReaction", chat_id=G["id"], message_id=sua["id"], reaction_type={"emoji": "👍"})
ok("reagisco", p.chiedi("getMessage", chat_id=G["id"], message_id=sua["id"])["interaction_info"]["reactions"]["reactions"][0]["is_chosen"])
p.chiedi("deleteMessages", chat_id=G["id"], message_ids=[sua["id"]], revoke=False)
ok("elimino solo per me", p.registro()[-1][0] == "stato" and p.registro()[-1][1][0] == "deleteMessageForMe" and p.registro()[-1][1][4] == "390000000002@s.whatsapp.net", p.registro()[-1])
p.chiedi("deleteMessages", chat_id=G["id"], message_ids=[mia["id"]], revoke=True)
ok("elimino per tutti", p.registro()[-1][0] == "messaggio" and "cambiato" not in p.testi(G["id"]), p.registro()[-1])
p.chiedi("addChatToList", chat_id=L["id"], chat_list={"@type": "chatListArchive"})
p.chiedi("toggleChatIsPinned", chat_id=G["id"], is_pinned=True)
p.chiedi("setChatNotificationSettings", chat_id=G["id"], notification_settings={"mute_for": 366 * 86400})
c = p.chat()
ok("archivio, fisso, silenzio", any(x["order"] != "0" and x["list"]["@type"] == "chatListArchive" for x in c["Luca V."]["positions"]) and any(x["is_pinned"] for x in c["Gita al lago"]["positions"]) and p.chiedi("getChat", chat_id=G["id"])["notification_settings"]["mute_for"] > 0)
p.chiedi("setChatDraftMessage", chat_id=L["id"], draft_message={"content": {"text": {"text": "una bozza"}}})
p.chiedi("openChat", chat_id=M["id"]); p.chiedi("setOption", name="online", value={"value": True}); time.sleep(0.3)
ok("online solo guardando", ["presenza", "available"] in p.registro() and ["segue", "390000000002@s.whatsapp.net"] in p.registro())
p.chiedi("closeChat", chat_id=M["id"]); time.sleep(0.2)
ok("e poi non piu'", p.registro()[-1] == ["presenza", "unavailable"], p.registro()[-1])
ok("cerca", len(p.chiedi("searchMessages", query="STAZIONE", limit=10)["messages"]) == 1 and p.chiedi("searchMessages", query="%", limit=10)["messages"] == [])
q = p.chiedi("sql", query="select titolo,non_letti from chat order by titolo", limit=2)
ok("sql", q["colonne"] == ["titolo", "non_letti"] and len(q["righe"]) == 2 and q["tagliate"], q)
ok("sql: solo domande", all(p.chiedi("sql", query=x, limit=5)["@type"] == "error" for x in ["delete from chat", "with x as (select 1) delete from chat", "select 1; delete from chat", "attach 'x' as y"]))
# inoltra, fissa, esci
da = len(p.novita); orig = p.chiedi("getChatHistory", chat_id=M["id"], from_message_id=0, limit=50)["messages"]
def tipo_di(t): return next(x for x in orig if x["content"]["@type"] == t)
def inoltra(t, a=L):
    da = len(p.novita); r = p.chiedi("forwardMessages", chat_id=a["id"], from_chat_id=M["id"], message_ids=[tipo_di(t)["id"]] if isinstance(t, str) else [t])
    ok("inoltro partito", r["@type"] == "messages" and p.aspetta("updateMessageSendSucceeded", da=da), r); return r["messages"][0], [x for x in p.registro() if x[0] == "messaggio"][-1]
r, v = inoltra(next(x["id"] for x in orig if "Ci vediamo" in json.dumps(x)))
ok("testo inoltrato, segnato come tale", v[1].startswith("390000000003") and v[3]["extendedTextMessage"]["text"].startswith("Ci vediamo") and v[3]["extendedTextMessage"]["contextInfo"] == {"forwardingScore": 1, "isForwarded": True}, v)
r, v = inoltra("messagePhoto")
ok("foto inoltrata senza ricaricarla", v[3]["imageMessage"]["contextInfo"]["isForwarded"] and p.chiedi("downloadFile", file_id=r["content"]["photo"]["sizes"][0]["photo"]["id"], synchronous=True)["local"]["is_downloading_completed"], v)
q = next(x for x in p.chiedi("getChatHistory", chat_id=N["id"], from_message_id=0, limit=50)["messages"] if x["content"]["@type"] == "messagePhoto")
da = len(p.novita); r = p.chiedi("forwardMessages", chat_id=L["id"], from_chat_id=N["id"], message_ids=[q["id"]])
z = p.aspetta("updateMessageSendSucceeded", da=da); v = [x for x in p.registro() if x[0] == "messaggio"][-1][3]
ok("un file vecchio si ricarica prima di inoltrarlo", z and v["imageMessage"]["directPath"] != "/v/vecchia" and p.chiedi("downloadFile", file_id=q["content"]["photo"]["sizes"][0]["photo"]["id"], synchronous=True)["local"]["is_downloading_completed"], v)
da = len(p.novita); q = tipo_di("messagePhoto")["id"]
p.chiedi("pinChatMessage", chat_id=M["id"], message_id=q)
v = [x for x in p.registro() if x[0] == "messaggio"][-1][3]
ok("fisso un messaggio", v["pinInChatMessage"]["type"] == 1 and v["messageContextInfo"]["messageAddOnDurationInSecs"] == 2592000 and p.chiedi("getMessage", chat_id=M["id"], message_id=q)["is_pinned"] and p.aspetta("updateMessageIsPinned", da=da), v)
p.chiedi("unpinChatMessage", chat_id=M["id"], message_id=q)
ok("e lo tolgo", not p.chiedi("getMessage", chat_id=M["id"], message_id=q)["is_pinned"])
da = len(p.novita)
p.chiedi("sendMessage", chat_id=M["id"], input_message_content={"@type": "inputMessageText", "text": {"text": "FISSA"}})
z = p.aspetta("updateMessageIsPinned", da=da)
ok("fissato dall'altra persona", z and z["is_pinned"], z)
da = len(p.novita)
ok("esco dal gruppo", p.chiedi("leaveChat", chat_id=G["id"])["@type"] == "ok" and ["lascia", "120000000000000001@g.us"] in p.registro() and p.aspetta("updateBasicGroup", lambda o: o["basic_group"]["status"]["@type"] == "chatMemberStatusLeft", da) and "Gita al lago" in p.chat())
ok("due volte no", p.chiedi("leaveChat", chat_id=G["id"]).get("code") == 400)
p.chiedi("deleteChatHistory", chat_id=G["id"], remove_from_chat_list=True, revoke=False)
ok("elimino la chat", "Gita al lago" not in p.chat() and [x for x in p.registro() if x[0] == "stato"][-1][1][0] == "deleteChat", list(p.chat()))
da = len(p.novita)
p.chiedi("sendMessage", chat_id=X["id"], input_message_content={"@type": "inputMessageText", "text": {"text": "NASCOSTO"}}); time.sleep(0.9)
c = p.chat()
ok("due chat della stessa persona diventano una", "numero nascosto" not in c and "sono Nadia" in p.testi(N["id"]) and "Buon compleanno!" in p.testi(N["id"]), list(c))
t0 = time.time(); ok("si chiude da solo", p.fine() == 0 and time.time() - t0 < 3); ok("nessun errore", not p.errori, p.errori)
b = b"".join(open(os.path.join(d, n), "rb").read() for n in os.listdir(d) if ".db" in n)
ok("sul disco non si legge niente", b"SQLite format" not in b and b"stazione" not in b and "Marta".encode() not in b and len(b) > 10000, len(b))

p = Ponte(d, chiave)
p.chiedi("setTdlibParameters", **p.dati)
ok("riacceso: gia' dentro", p.stato("authorizationStateReady"))
c = p.chat()
ok("con tutto quello che c'era", c["Luca V."]["draft_message"]["content"]["text"]["text"] == "una bozza" and len(c) == 3 and "eco: Arrivo" in p.testi(M["id"]), list(c))
da = len(p.novita)
p.chiedi("sendMessage", chat_id=M["id"], input_message_content={"@type": "inputMessageText", "text": {"text": "TELEFONO"}})
ok("tolto dal telefono: esce", p.stato("authorizationStateClosed", da)); time.sleep(0.5)
ok("e dal PC sparisce tutto", not [n for n in os.listdir(d) if ".db" in n or n == "file"], os.listdir(d))
p.chiedi("getOption"); p.chiedi("setTdlibParameters", **p.dati)
ok("e si puo' ricominciare dal codice", p.stato("authorizationStateWaitOtherDeviceConfirmation", da)); p.fine()
p = Ponte(d, base64.b64encode(os.urandom(32)).decode())
ok("con un'altra chiave non si apre", p.chiedi("setTdlibParameters", **p.dati)["@type"] == "error"); p.fine()
print("tutto OK" if all(fuori) else f"{fuori.count(False)} rotti"); sys.exit(not all(fuori))
