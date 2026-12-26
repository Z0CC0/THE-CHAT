<p align="center">
  <img src="docs/finestra.png" alt="THE CHAT con una chat di WhatsApp aperta" width="100%">
</p>

<h1 align="center">THE CHAT</h1>

<p align="center">
  WhatsApp e Telegram in una sola finestra leggera, nativa per Windows.
</p>

<p align="center">
  <img alt="versione" src="https://img.shields.io/badge/versione-0.1.0-ff1f1f?style=flat-square">
  <img alt="Windows" src="https://img.shields.io/badge/Windows-11-000?style=flat-square">
  <img alt="licenza" src="https://img.shields.io/badge/licenza-MIT-000?style=flat-square">
</p>

> [!WARNING]
> App non ufficiale, non legata né a WhatsApp né a Telegram. **WhatsApp vieta le app non ufficiali e può bloccare il
> numero**: se la usi, il rischio è tuo.

## Cos'è, e cosa non è

L'ho fatta per me, per togliere dal PC le due app ufficiali e averne una sola, leggera.

**Non è una copia di WhatsApp o di Telegram.** Mancano diverse funzioni: alcune le ho lasciate fuori per tenerla
leggera, altre perché non mi servivano. Se ti servono, le app ufficiali restano la scelta giusta.

| C'è | Non c'è |
|---|---|
| Chat private e gruppi, anche quelli di Telegram divisi in argomenti | Chiamate e videochiamate |
| Scrivere, rispondere, inoltrare, reagire, modificare, eliminare (per te o per tutti) | Registrare vocali |
| Fissare messaggi e chat, archiviare, silenziare | Stati e canali di WhatsApp |
| Foto, GIF, video e documenti; invio di file | Sticker disegnati: si vedono come testo |
| Ricerca, bozze, spunte, avvisi di Windows | Voto nei sondaggi |
| Uscire da un gruppo, eliminare una chat | «Visualizza una volta»: si apre solo dal telefono |

Si inoltra solo dentro lo stesso servizio. Di WhatsApp si vede la storia che manda il telefono, che può non essere completa.

<p align="center">
  <img src="docs/menu.png" alt="Il menu del tasto destro su una foto" width="80%">
</p>

## Quanto pesa

Misurata il 26/12/2026 sullo stesso PC (Windows 11, Ryzen 9 9950X3D, 32 GB), con i miei account collegati, le finestre
aperte e senza toccarle. THE CHAT tiene collegati **tutti e due** i servizi.

| | THE CHAT 0.1.0 | WhatsApp 2.2646 | Telegram Desktop 7.0.9 |
|---|---|---|---|
| Memoria impegnata | **48 MB** | 659 MB | 303 MB |
| RAM usata solo da lei | **33 MB** | 425 MB | 173 MB |
| Memoria della scheda video | **0 MB** | 133 MB | 16 MB |
| Processi | 3 | 7 | **1** |
| Processore, su un core | **0,0%** | 0,6% | 5,6% |
| Spazio del programma | **79 MB** | 220 MB | 209 MB |

Come leggerla:
- THE CHAT e Telegram sono stati avviati insieme e letti sei volte in un minuto, a partire da 40 secondi dopo, con valori
  uguali; il processore di Telegram comprende quindi il lavoro dell'avvio. WhatsApp è stato letto una volta sola, un paio di
  minuti dopo averne aperto la finestra;
- col tempo cambia: dopo più di dieci ore Telegram impegnava 582 MB, ma solo 23 erano ancora nella RAM, perché Windows
  sposta altrove ciò che non serve; il processore era sceso allo 0,4%;
- è a riposo e con poche chat: scorrendo chat piene di foto i numeri salgono, per tutti;
- le app ufficiali fanno più cose, e parte del loro peso viene da lì.

## Installarla

Da [Releases](https://github.com/Z0CC0/THE-CHAT/releases/latest):

- **`THE-CHAT-0.1.0-installa.exe`**: la mette in `%LOCALAPPDATA%\Programs\THE CHAT`, col collegamento sul desktop e nel
  menu Start. Non chiede permessi di amministratore.
- **`THE-CHAT-0.1.0-portatile.zip`**: si estrae dove vuoi e si apre `THE CHAT.exe`.

Gli eseguibili non sono firmati: al primo avvio Windows può mostrare un avviso.

**Telegram**: servono `api_id` e `api_hash`, gratis su [my.telegram.org](https://my.telegram.org); poi numero e codice.
**WhatsApp**: si inquadra un codice QR dal telefono, come per WhatsApp Web.

Per toglierla: esci dai due account dalle impostazioni, chiudi l'app, elimina la cartella e i collegamenti.

## I tuoi dati

Restano sul PC, nella cartella `data` accanto al programma. Gli archivi delle chat sono cifrati, con le chiavi protette
dal tuo account di Windows; foto e file scaricati no, e nemmeno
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

Servono Rust, Go, Python e Visual Studio con CMake e vcpkg. Da Git Bash:

```
sh strumenti/tdlib.sh /c/td          # una volta sola: compila TDLib
sh strumenti/costruisci.sh finta     # l'app, più i servizi finti per le prove
python prove/prova.py                # Telegram finto
python prove/due.py                  # i due servizi insieme
python strumenti/pacco.py            # installatore e zip, in target/pacco
```

La finestra è in Rust con [Slint](https://slint.dev), Telegram passa da [TDLib](https://github.com/tdlib/td), WhatsApp da
[whatsmeow](https://github.com/tulir/whatsmeow), in un processo a parte scritto in Go.

## Licenza

Il codice è sotto licenza [MIT](LICENSE). Le librerie hanno ognuna la sua: i testi sono in `LICENZE-TERZI.txt`, dentro il
pacchetto. In particolare `thechat-whatsapp.exe` contiene
[libsignal](https://github.com/tulir/libsignal-protocol-go), che è GPL-3.0: quell'eseguibile si distribuisce secondo la GPL-3.0.

WhatsApp e Telegram sono marchi dei rispettivi proprietari.

<a href="https://slint.dev"><img alt="Made with Slint" src="https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-light.svg" height="50"></a>
