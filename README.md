<p align="center">
  <img src="docs/finestra.png" alt="THE CHAT with a Telegram chat open" width="100%">
</p>

<h1 align="center">THE CHAT</h1>

<p align="center">
  WhatsApp and Telegram in one light window.<br>
  <b>The same native app on Windows and on the Mac.</b>
</p>

<p align="center">
  <img alt="Windows version" src="https://img.shields.io/badge/Windows%2011-0.1.6-ff1f1f?style=flat-square">
  <img alt="Mac version" src="https://img.shields.io/badge/macOS%2015%2B-0.1.6-000?style=flat-square">
  <img alt="Linux" src="https://img.shields.io/badge/Linux-not%20supported-555?style=flat-square">
  <img alt="license" src="https://img.shields.io/badge/license-PolyForm%20Noncommercial-000?style=flat-square">
</p>

<p align="center">
  <a href="#installing-it"><b>Download</b></a> ·
  <a href="#what-it-does">What it does</a> ·
  <a href="#how-much-it-weighs">How much it weighs</a> ·
  <a href="#building-it">Building it</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

---

> [!WARNING]
> Unofficial app, not affiliated with WhatsApp or Telegram. **WhatsApp forbids unofficial apps and can ban your
> number**: if you use it, the risk is yours.

## What it is, and what it is not

I made it for myself, to replace the two official apps on my computer with a single light one.

**It is not a copy of WhatsApp or Telegram.** Several features are missing: some I left out to keep it light, others
because I did not need them. If you need them, the official apps are still the right choice.

The interface is in English; Italian is in the settings.

## What it does

It holds for both services and both systems, unless noted.

| Yes | No |
|---|---|
| Private chats and groups, Telegram channels, Telegram groups split into topics | Calls and video calls |
| Writing, replying, forwarding, reacting, editing, deleting (for you or for everyone) | Creating groups |
| Photos, GIFs, videos and video messages, shown in the app; documents; sending files, also by pasting a screenshot, an image or a copied file | Recording video messages |
| Voice messages and audio, also at 1.5× and 2×; recording voice messages | WhatsApp sticker packs installed on the phone |
| Stickers, also animated, to see and send. On WhatsApp: favourites, recent ones and those seen in chats | Polls in Telegram private chats: Telegram does not allow them |
| Emoji panel with search; small, medium or large text | Voting on Telegram as an anonymous admin: Telegram does not allow it |
| Polls: creating them, voting, changing or retracting the vote | Pictures of the people found |
| Search in chats; starting a chat from your contacts or a phone number, and finding Telegram users, groups and channels | Joining from an invite link |
| Joining public Telegram groups and channels; leaving a group, deleting a chat | Locations and contacts: only a note that they are there |
| Links open in the browser; copying even a piece of a message | WhatsApp statuses and channels |
| Pinning messages and chats, archiving, muting, marking as unread | Telegram secret chats |
| History back to the first message, drafts, read marks | "View once": it opens only on the phone |
| System notifications, also with the window closed | |

Forwarding works only within the same service. For WhatsApp you see the history sent by the phone, which may be
incomplete; some old photos and videos are no longer available.

## The edition with Discord

> [!CAUTION]
> **Discord forbids modified clients and can ban your account.** This edition changes how Discord looks, Discord can notice it, and nothing here hides
> it. If you use it, the risk is yours. Not affiliated with Discord.

**THE CHAT with Discord** is a separate app, for people who want all three in one window. THE CHAT, the normal one, has none of this inside.
It runs only on the Mac for now, and there is no download yet: it has to be [built](#the-edition-with-discord-1).

You bring Discord yourself: **THE CHAT does not contain Discord and does not download it.**

1. Get **Discord Phoenix**, Discord's own native client, and install it. Access to it is up to Discord.
2. Open THE CHAT with Discord and press the Discord button. The first time, macOS asks for the Accessibility permission, needed to move another app's window.
3. From then on THE CHAT does the rest: it makes a copy of the Discord you installed, opens the copy with the colours and shapes of THE CHAT, and shows it inside its
   own window. Servers and channels go in the sidebar.

| It does | It does not |
|---|---|
| Change how Discord looks, in memory, each time it opens | Touch the Discord you installed, or change the files of the copy |
| Show Discord's window inside THE CHAT, with its unread count | Read, store or send your Discord messages; its commands do not reach Discord |
| Close Discord together with its window, calls included | Unlock paid features or access, add plugins, hide itself from Discord |

What to know before trying it:
- Discord stays a separate process with its own weight, and its own login;
- quit the Discord you installed first: if it is already open it is shown as it is, without the look of THE CHAT;
- a Discord signed with Apple's hardened runtime does not accept the look either, and is shown as it is;
- Phoenix changes often, and a new version can break the look until THE CHAT is updated. It was tried with version 2.0.102043 on macOS 27, and nothing else.

To remove it, delete the app and the folder `~/Library/Application Support/THE CHAT Discord`.

## Screenshots

<table>
  <tr>
    <td align="center"><img src="docs/whatsapp.png" width="420"><br><sub>WhatsApp: photos, links and voice messages in the chat</sub></td>
    <td align="center"><img src="docs/menu.png" width="420"><br><sub>The right-click menu on a photo</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/emoji.png" width="420"><br><sub>Emoji, searchable by name</sub></td>
    <td align="center"><img src="docs/registra.png" width="420"><br><sub>A voice message being recorded</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/sondaggi.png" width="420"><br><sub>Polls, with one or more answers</sub></td>
    <td align="center"><img src="docs/impostazioni.png" width="420"><br><sub>Settings: language, text size, and what stays on the computer</sub></td>
  </tr>
</table>

Taken from 0.1.4 on Windows, with made-up contacts and messages. On the Mac the window is the same.

## How much it weighs

### Windows

**At rest.** THE CHAT 0.1.4 measured on 30 December 2026, the other two on 26 December 2026, on the same PC (Windows 11, Ryzen 9 9950X3D,
32 GB), with real accounts connected, the windows open and left alone. THE CHAT keeps **both** services connected.

| Windows, at rest | THE CHAT 0.1.4 | WhatsApp 2.2646 | Telegram Desktop 7.0.9 |
|---|---|---|---|
| Committed memory | **54 MB** | 659 MB | 303 MB |
| RAM used only by it | **38 MB** | 425 MB | 173 MB |
| Video card memory | **0 MB** | 133 MB | 16 MB |
| Processes | 3 | 7 | **1** |
| CPU, of one core | **0.2%** | 0.6% | 5.6% |
| Disk space of the program | **84 MB** | 220 MB | 209 MB |

**In use.** Forty seconds of scrolling a chat of 600 messages and 40 photos, opening four chats and the emoji panel, with made-up
chats (`python prove/peso.py`). The two official apps were not measured in use.

| Windows, THE CHAT 0.1.4 | Before | In use | Right after |
|---|---|---|---|
| Committed memory | 45 MB | up to 68 MB | 49 MB |
| CPU, of one core | 0.6% | 10% on average | 0.3% |
| Video card memory | 0 MB | 0 MB | 0 MB |

The two tables cannot be compared: the made-up chats do without the real Telegram library.

How to read it:
- in use it was measured on 30 and 31 December 2026, and the higher figures are shown;
- at rest THE CHAT and Telegram were read for one minute, shortly after start: Telegram's CPU includes its startup work. WhatsApp was
  read once, a couple of minutes after opening its window;
- the CPU depends on how much your chats move: with no news coming in, THE CHAT stays at 0%;
- these are figures at rest: chats full of photos weigh more, for every app. In THE CHAT, scrolling through 40 stickers adds
  about 8 MB; stickers can be turned off in the settings;
- after more than ten hours Telegram had 582 MB committed but only 23 still in RAM, and its CPU was down to 0.4%;
- the official apps do more, and part of their weight comes from that.

### Mac

**At rest.** All three apps together, for 22 minutes on 31 December 2026, on the same Mac (M5, 16 GB, macOS 27, non-Retina display),
with my real accounts connected, the windows open and left alone. THE CHAT keeps **both** services connected.

| Mac, at rest | THE CHAT 0.1.4 | WhatsApp 26.49.75 | Telegram 13.3.0 |
|---|---|---|---|
| Memory, all processes | **53 MB** | 209 MB | 141 MB |
| Processes | 3 | **2** | 4 to 7 |
| CPU, of one core | 0.6% | 0.3% | **0.2%** |
| Disk space of the program | **68 MB** | 718 MB | 180 MB |

**In use.** The same forty seconds as on Windows, with made-up chats (`python3.13 prove/peso.py`). The two official apps were not
measured in use.

| Mac, THE CHAT 0.1.4 | Before | In use | Right after |
|---|---|---|---|
| Memory, all processes | 44 MB | up to 56 MB | 46 MB |
| CPU, of one core | 0.3% | 5% on average | 0.3% |
| Video card memory | 0 MB | 0 MB | 0 MB |

The two tables cannot be compared: the made-up chats do without the real Telegram library.

How to read it:
- at rest the apps were read every minute, from shortly after start, and the table shows the median. THE CHAT stayed between 53 and
  54 MB, WhatsApp between 209 and 233, Telegram between 60 and 179;
- the official apps change from day to day: on 27 December, after 22 minutes, WhatsApp had 253 MB and Telegram 231;
- at rest THE CHAT uses a little more CPU than the other two;
- of its 53 MB, 23 are the window, 11 the engine with Telegram and 19 the WhatsApp bridge;
- in use it was measured twice on 31 December 2026, and the higher figures are shown;
- on a Retina display the window weighs more, because there are four times as many pixels to draw;
- memory is read with macOS `footprint`, which does not count like Windows: the tables of the two systems cannot be compared;
- the official apps do more, and part of their weight comes from that.

## Installing it

| System | What to download | Version |
|---|---|---|
| **Windows** 11 | [`THE-CHAT-0.1.6-installa.exe`](https://github.com/Z0CC0/THE-CHAT/releases/tag/v0.1.6), or `-portatile.zip` | 0.1.6 |
| **macOS** 15 or later, Apple Silicon | [`THE-CHAT-0.1.6-mac.zip`](https://github.com/Z0CC0/THE-CHAT/releases/tag/v0.1.6) | 0.1.6 |
| **Linux**, Macs with an Intel processor | — | Not supported |

### Windows

- **`THE-CHAT-0.1.6-installa.exe`**: installs it in `%LOCALAPPDATA%\Programs\THE CHAT`, with a shortcut on the desktop and in
  the Start menu. It does not ask for administrator rights.
- **`THE-CHAT-0.1.6-portatile.zip`**: extract it wherever you like and open `THE CHAT.exe`.

The executables are not signed: Windows may show a warning the first time.

### Mac

1. Extract `THE-CHAT-0.1.6-mac.zip` and move `THE CHAT.app` to Applications.
2. Open it. It is not notarized by Apple, so macOS blocks it the first time: go to System Settings → Privacy & Security and
   press "Open Anyway".
3. When macOS asks, allow notifications and, if you record voice messages, the microphone.

So far the app has only been run on macOS 27, and voice recording only tested with a fake microphone.

### Connecting your accounts

**Telegram**: you need `api_id` and `api_hash`, free at [my.telegram.org](https://my.telegram.org); then your number and the code.
**WhatsApp**: scan a QR code with your phone, as for WhatsApp Web.

To remove it: log out of both accounts from the settings, close the app, delete the folder and the shortcuts. On the Mac: log out
of both accounts, quit with Cmd+Q, delete `THE CHAT.app`, the folder `~/Library/Application Support/THE CHAT` and the
"THE CHAT" entry in Keychain Access.

## Your data

It stays on your PC, in the `data` folder next to the program; on the Mac in `~/Library/Application Support/THE CHAT`. The chat
archives are encrypted, with keys protected by your Windows account or by the Mac Keychain: this protects them from people who
do not log in as you, not from programs running as you. Downloaded photos and files are not encrypted, and neither is the action
log, which holds chat names but not messages. No server of mine, no statistics: the app talks only to WhatsApp and Telegram.

While it is on, the app answers on a port reachable only from this computer, and only to the programs of your account: the window and the
terminal have a key that the other users of the computer cannot read. What the terminal can do is limited by its switches, in the settings.

## From the terminal

Everything the window does is also a command, for scripts and AI assistants:

```
.\thechat.cmd commands
.\thechat.cmd chat.list
.\thechat.cmd messaggi.bozza chat="Sara Esempio" testo="Arrivo alle 8"
```

By default you can read chats and prepare drafts from there, but **nothing can be sent**: sending is turned on only from the
window. Reading can be turned off for each service, in the settings. Beware: what you let an AI read reaches whoever provides
it, and the [Telegram API terms](https://core.telegram.org/api/terms) limit the use of data with AI systems. Details are in
[AGENTS.md](AGENTS.md).

## Building it

**Windows.** You need Rust, Go, Python and Visual Studio with CMake and vcpkg. From Git Bash:

```
sh strumenti/tdlib.sh /c/td          # once: builds TDLib
sh strumenti/costruisci.sh finta     # the app, plus the fake services for the tests
python prove/prova.py                # fake Telegram
python prove/due.py                  # both services together
python prove/scelta.py               # selecting text with the mouse
python prove/incolla.py              # pasting screenshots, images and files
python prove/audio.py                # voice messages, links and unread counts
python prove/fissa.py                # pinned messages
python prove/storia.py               # long history and reactions
python prove/faccine.py              # the emoji panel
python prove/cerca.py                # contact search and joining groups
python prove/figure.py               # stickers, text size and files that are gone
python prove/sondaggi.py             # polls
python prove/lingue.py               # every screen in the two languages
python prove/peso.py                 # memory and CPU, at rest and in use
python strumenti/schermate.py        # the screenshots of this page
python strumenti/pacco.py            # installer and zip, in target/pacco
```

**Mac.** The window is the same as on Windows, plus what macOS needs. You need Xcode and [Homebrew](https://brew.sh):

```
git clone https://github.com/Z0CC0/THE-CHAT && cd THE-CHAT
brew install rust go cmake openssl@3 python@3.13
sh strumenti/tdlib-mac.sh /tmp/td    # once: builds TDLib, about twenty minutes
macos/costruisci.sh finta installa   # the app in Applications, plus the fake services for the tests
python3.13 prove/due.py              # both services together
python3.13 prove/finestra.py         # the window, off screen
```

The tests listed for Windows run here too, except `scelta.py`. Those of the window need the Python package Pillow.

### The edition with Discord

On the Mac, after the steps above. Read [the warning](#the-edition-with-discord) first.

```
zsh discord-tema/costruisci.sh       # once: downloads Sunbird's source, applies our changes and builds the look
macos/costruisci.sh discord installa # THE CHAT with Discord, in Applications
python3.13 prove/discord.py          # the docking, with a fake Discord
```

An app built on your own Mac opens with a click. It is not notarized by Apple: copied to another Mac, it must be allowed in
System Settings → Privacy & Security.

The window is written in Rust with [Slint](https://slint.dev), and the engine is the same on Windows and on the Mac.
Telegram goes through [TDLib](https://github.com/tdlib/td), WhatsApp through [whatsmeow](https://github.com/tulir/whatsmeow), in a separate process written in Go.

## License

[PolyForm Noncommercial 1.0.0 with additional terms](LICENSE): you may use, fork and change it for noncommercial purposes, credit
to Z0CC0 is required, and it may not be sold. Versions up to 0.1.2 stay under MIT, and so does the code in the
[`whatsapp`](whatsapp/LICENSE) folder. Each library has its own license: the texts are in `THIRD-PARTY-LICENSES.txt`, inside the package
(on the Mac in `THE CHAT.app/Contents/Resources`). In particular `thechat-whatsapp` contains
[libsignal](https://github.com/tulir/libsignal-protocol-go), which is GPL-3.0: that executable is distributed under the GPL-3.0.

The look of the edition with Discord comes from a library built from [Sunbird](https://github.com/sunbird-tools/sunbird), with most of it left out. That
library and our changes to it, [`solo-aspetto.patch`](discord-tema/solo-aspetto.patch), are under the [EUPL-1.2](discord-tema/LICENSE-EUPL-1.2.txt).

WhatsApp, Telegram and Discord are trademarks of their respective owners.

<a href="https://slint.dev"><img alt="Made with Slint" src="https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-light.svg" height="50"></a>
