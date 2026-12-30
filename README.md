<p align="center">
  <img src="docs/finestra.png" alt="THE CHAT con una chat di Telegram aperta" width="100%">
</p>

<h1 align="center">THE CHAT</h1>

<p align="center">
  WhatsApp e Telegram in una sola finestra leggera.<br>
  <b>La stessa app, nativa, su Windows e sul Mac.</b>
</p>

<p align="center">
  <img alt="versione" src="https://img.shields.io/badge/versione-0.1.2-ff1f1f?style=flat-square">
  <img alt="Windows" src="https://img.shields.io/badge/Windows-11%20completo-000?style=flat-square">
  <img alt="macOS" src="https://img.shields.io/badge/macOS-15%2B%20completo-000?style=flat-square">
  <img alt="Linux" src="https://img.shields.io/badge/Linux-non%20supportato-555?style=flat-square">
  <img alt="409 collaudi superati sul Mac" src="https://img.shields.io/badge/collaudi%20sul%20Mac-409%20verdi-000?style=flat-square">
  <img alt="licenza" src="https://img.shields.io/badge/licenza-PolyForm%20Noncommercial-000?style=flat-square">
</p>

<p align="center">
  <a href="https://github.com/Z0CC0/THE-CHAT/releases/latest"><b>Scarica</b></a> ·
  <a href="#cosa-sa-fare">Cosa sa fare</a> ·
  <a href="#quanto-pesa">Quanto pesa</a> ·
  <a href="#installarla">Installarla</a> ·
  <a href="#costruirla">Costruirla</a>
</p>

---

> [!WARNING]
> App non ufficiale, non legata né a WhatsApp né a Telegram. **WhatsApp vieta le app non ufficiali e può bloccare il
> numero**: se la usi, il rischio è tuo.

## Cos'è, e cosa non è

L'ho fatta per me, per togliere dal computer le due app ufficiali e averne una sola, leggera.

**Non è una copia di WhatsApp o di Telegram.** Mancano diverse funzioni: alcune le ho lasciate fuori per tenerla
leggera, altre perché non mi servivano. Se ti servono, le app ufficiali restano la scelta giusta.

## Cosa sa fare

Vale per tutti e due i servizi e per tutti e due i sistemi, salvo dove è scritto.

| C'è | Non c'è |
|---|---|
| Chat private e gruppi, canali di Telegram, gruppi di Telegram divisi in argomenti | Chiamate e videochiamate |
| Scrivere, rispondere, inoltrare, reagire, modificare, eliminare (per te o per tutti) | Cominciare una chat con chi non è nell'elenco, creare gruppi |
| Foto, GIF, video e videomessaggi, visti nell'app; documenti; invio di file | Registrare videomessaggi |
| Vocali e audio da ascoltare (anche a 1,5× e 2×); vocali da registrare | Sticker disegnati: si vedono come testo |
| Pannello delle emoji, con la ricerca | Voto nei sondaggi: si legge la domanda |
| Link che si aprono nel browser; copiare anche solo un pezzo di messaggio | Posizioni e contatti: si vede solo che ci sono |
| Fissare messaggi e chat, archiviare, silenziare, segnare da leggere | Stati e canali di WhatsApp |
| La storia fino al primo messaggio, la ricerca, le bozze, le spunte | Chat segrete di Telegram |
| Avvisi di sistema, e «Resta collegato» a finestra chiusa | «Visualizza una volta»: si apre solo dal telefono |
| Uscire da un gruppo, eliminare una chat | |

Si inoltra solo dentro lo stesso servizio. Di WhatsApp si vede la storia che manda il telefono, che può non essere completa.

## Schermate

<table>
  <tr>
    <td align="center"><img src="docs/whatsapp.png" width="420"><br><sub>WhatsApp: foto, link e vocali nella chat</sub></td>
    <td align="center"><img src="docs/menu.png" width="420"><br><sub>Il menu del tasto destro su una foto</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/emoji.png" width="420"><br><sub>Le emoji, da cercare per nome</sub></td>
    <td align="center"><img src="docs/registra.png" width="420"><br><sub>Un vocale mentre si registra</sub></td>
  </tr>
  <tr>
    <td align="center" colspan="2"><img src="docs/impostazioni.png" width="420"><br><sub>Le impostazioni: cosa resta sul computer, e cosa può fare un'AI dal terminale</sub></td>
  </tr>
</table>

Prese dalla 0.1.2 sul Mac, con contatti e messaggi inventati.

## Quanto pesa

### Versione per Windows

THE CHAT 0.1.2 misurata il 27/12/2026, le altre due il 26/12/2026, sullo stesso PC (Windows 11, Ryzen 9 9950X3D, 32 GB), con i
miei account collegati, le finestre aperte e senza toccarle. THE CHAT tiene collegati **tutti e due** i servizi.

| Windows | THE CHAT 0.1.2 | WhatsApp 2.2646 | Telegram Desktop 7.0.9 |
|---|---|---|---|
| Memoria impegnata | **51 MB** | 659 MB | 303 MB |
| RAM usata solo da lei | **35 MB** | 425 MB | 173 MB |
| Memoria della scheda video | **0 MB** | 133 MB | 16 MB |
| Processi | 3 | 7 | **1** |
| Processore, su un core | **0,2%** | 0,6% | 5,6% |
| Spazio del programma | **81 MB** | 220 MB | 209 MB |

Come leggerla:
- THE CHAT e Telegram sono stati letti per un minuto, a partire da 40 secondi dopo l'avvio: il processore di Telegram comprende
  quindi il lavoro dell'avvio. WhatsApp è stato letto una volta sola, un paio di minuti dopo averne aperto la finestra;
- la 0.1.0 impegnava 48 MB: i 3 in più sono vocali, emoji e storia lunga;
- col tempo cambia: dopo più di dieci ore Telegram impegnava 582 MB, ma solo 23 erano ancora nella RAM, perché Windows
  sposta altrove ciò che non serve; il processore era sceso allo 0,4%;
- è a riposo e con poche chat: scorrendo chat piene di foto i numeri salgono, per tutti;
- le app ufficiali fanno più cose, e parte del loro peso viene da lì.

### Versione per Mac

THE CHAT 0.1.2 misurata il 27/12/2026 (M5, macOS 27): la sola finestra, a 1280×760 su uno schermo non Retina, con chat inventate.

| Mac | THE CHAT 0.1.2 |
|---|---|
| Memoria, da ferma e dopo l'uso | **23 MB**, 28 al massimo |
| Processore, su un core, da ferma | **0,5%** |
| Processore, su un core, mentre si scorre | 25% |
| Spazio del programma | **67 MB** |

Motore e ponte di WhatsApp sono due processi a parte, non contati qui. La memoria è letta con `footprint` di macOS, che non conta
come Windows: le due tabelle non si confrontano.

## Installarla

| Sistema | Cosa scaricare | Cosa funziona |
|---|---|---|
| **Windows** 11 | `THE-CHAT-0.1.2-installa.exe`, o `-portatile.zip` | Tutto |
| **macOS** 15 o successivo, Apple Silicon | `THE-CHAT-0.1.2-mac.zip` | Tutto |
| **Linux**, Mac con processore Intel | — | Non supportati |

I file sono in [Releases](https://github.com/Z0CC0/THE-CHAT/releases/latest).

### Windows

- **`THE-CHAT-0.1.2-installa.exe`**: la mette in `%LOCALAPPDATA%\Programs\THE CHAT`, col collegamento sul desktop e nel
  menu Start. Non chiede permessi di amministratore.
- **`THE-CHAT-0.1.2-portatile.zip`**: si estrae dove vuoi e si apre `THE CHAT.exe`.

Gli eseguibili non sono firmati: al primo avvio Windows può mostrare un avviso.

### Mac

1. Estrai `THE-CHAT-0.1.2-mac.zip` e sposta `THE CHAT.app` in Applicazioni.
2. Aprila. Non è autenticata da Apple, quindi la prima volta macOS la ferma: vai in Impostazioni di Sistema → Privacy e
   sicurezza e premi «Apri comunque».
3. Quando macOS lo chiede, permetti gli avvisi e, se registri vocali, il microfono.

Sul Mac la registrazione dei vocali è stata provata finora solo con un microfono finto.

### Collegare gli account

**Telegram**: servono `api_id` e `api_hash`, gratis su [my.telegram.org](https://my.telegram.org); poi numero e codice.
**WhatsApp**: si inquadra un codice QR dal telefono, come per WhatsApp Web.

Per toglierla: esci dai due account dalle impostazioni, chiudi l'app, elimina la cartella e i collegamenti. Sul Mac: esci dai
due account, chiudi con Cmd+Q, elimina `THE CHAT.app`, la cartella `~/Library/Application Support/THE CHAT` e la voce
«THE CHAT» in Accesso Portachiavi.

## I tuoi dati

Restano sul PC, nella cartella `data` accanto al programma; sul Mac in `~/Library/Application Support/THE CHAT`. Gli archivi
delle chat sono cifrati, con le chiavi protette dal tuo account di Windows, o dal Portachiavi del Mac: le protegge da chi non
entra col tuo account, non dai programmi che ci girano. Foto e file scaricati no, e nemmeno
il registro delle azioni, che riporta i nomi delle chat ma non i messaggi. Nessun server mio, nessuna statistica: l'app
parla solo con WhatsApp e Telegram.

## Da terminale

Tutto ciò che si fa dalla finestra è anche un comando, per script e assistenti AI:

```
.\thechat.cmd commands
.\thechat.cmd chat.list
.\thechat.cmd messaggi.bozza chat="Sara Esempio" testo="Arrivo alle 8"
```

Di serie da lì si leggono le chat e si preparano bozze, ma **non si invia niente**: l'invio si accende solo dalla
finestra. La lettura si spegne per ogni servizio, dalle impostazioni. Attenzione: ciò che fai leggere a un'AI arriva a
chi la fornisce, e i [termini dell'API di Telegram](https://core.telegram.org/api/terms) limitano l'uso dei dati con
sistemi di AI. I dettagli sono in [AGENTS.md](AGENTS.md).

## Costruirla

**Windows.** Servono Rust, Go, Python e Visual Studio con CMake e vcpkg. Da Git Bash:

```
sh strumenti/tdlib.sh /c/td          # una volta sola: compila TDLib
sh strumenti/costruisci.sh finta     # l'app, più i servizi finti per le prove
python prove/prova.py                # Telegram finto
python prove/due.py                  # i due servizi insieme
python prove/scelta.py               # il testo scelto col mouse, nella finestra
python prove/audio.py                # vocali, link e non letti, nella finestra
python prove/fissa.py                # i messaggi fissati, nella finestra
python prove/storia.py               # la storia lunga e le reazioni, nella finestra
python prove/faccine.py              # il pannello delle emoji, nella finestra
python strumenti/pacco.py            # installatore e zip, in target/pacco
```

**Mac.** Il codice sta nel ramo `macos`, che ha la stessa finestra di Windows più ciò che serve a macOS. Servono Xcode e [Homebrew](https://brew.sh):

```
git clone -b macos https://github.com/Z0CC0/THE-CHAT && cd THE-CHAT
brew install rust go cmake openssl@3 python@3.13
sh strumenti/tdlib-mac.sh /tmp/td    # una volta sola: compila TDLib, una ventina di minuti
macos/costruisci.sh finta installa   # l'app in Applicazioni, più i servizi finti per le prove
python3.13 prove/due.py              # i due servizi insieme
python3.13 prove/finestra.py         # la finestra, fuori dallo schermo
```

L'app costruita sul proprio Mac si apre con un clic. Non è autenticata da Apple: copiata su un altro, va sbloccata in
Impostazioni di Sistema → Privacy e sicurezza.

La finestra è in Rust con [Slint](https://slint.dev), e il motore è lo stesso su Windows e sul Mac. Nel ramo `macos` c'è anche quella di prima, in SwiftUI: `macos/costruisci.sh nativa`.
Telegram passa da [TDLib](https://github.com/tdlib/td), WhatsApp da [whatsmeow](https://github.com/tulir/whatsmeow), in un processo a parte scritto in Go.

## Licenza

La licenza è la [PolyForm Noncommercial 1.0.0 con condizioni aggiuntive](LICENSE): si può usare, copiare con un fork e modificare per
scopi non commerciali, il credito a Z0CC0 è obbligatorio e non si può vendere. Le versioni fino alla 0.1.2 restano sotto MIT, e così il
codice della cartella [`whatsapp`](whatsapp/LICENSE). Le librerie hanno ognuna la sua: i testi sono in `LICENZE-TERZI.txt`, dentro il
pacchetto (sul Mac in `THE CHAT.app/Contents/Resources`). In particolare `thechat-whatsapp` contiene
[libsignal](https://github.com/tulir/libsignal-protocol-go), che è GPL-3.0: quell'eseguibile si distribuisce secondo la GPL-3.0.

WhatsApp e Telegram sono marchi dei rispettivi proprietari.

<a href="https://slint.dev"><img alt="Made with Slint" src="https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-light.svg" height="50"></a>
