<p align="center">
  <img src="docs/cover.png" alt="THE CHAT: WhatsApp and Telegram in one light window" width="100%">
</p>

<h1 align="center">THE CHAT</h1>

<p align="center">
  WhatsApp and Telegram in one light window.<br>
  <b>The same native app on Windows and Mac, at a fraction of the memory of the two official ones.</b>
</p>

<p align="center">
  <img alt="version" src="https://img.shields.io/badge/version-0.1.6-d31313?style=flat-square">
  <img alt="Windows" src="https://img.shields.io/badge/Windows-11-000?style=flat-square">
  <img alt="macOS" src="https://img.shields.io/badge/macOS-15%2B-000?style=flat-square">
  <img alt="Linux" src="https://img.shields.io/badge/Linux-not%20supported-555?style=flat-square">
  <img alt="license" src="https://img.shields.io/badge/license-PolyForm%20Noncommercial-000?style=flat-square">
</p>

<p align="center">
  <a href="#install"><b>Download</b></a> ·
  <a href="#what-it-does">What it does</a> ·
  <a href="#how-much-it-weighs">How much it weighs</a> ·
  <a href="#build-it">Build it</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

> [!WARNING]
> Unofficial app, not affiliated with WhatsApp or Telegram. **WhatsApp forbids unofficial apps and can ban your number**: if you use it, the risk is yours.

## What it is

I made it to replace the two official apps on my computer with a single light one. It is not a copy of them: several features are missing, some left out
to keep it light, others because I did not need them. If you do, the official apps are still the right choice.

The interface is in English; Italian is in the settings. A separate app, [THE CHAT with Discord](docs/with-discord.md), adds Discord to the same window:
it has its own, heavier warning, and THE CHAT has none of it inside.

## What it does

It holds for both services and both systems, unless noted.

**What you can do**

- **Chat** in private chats, groups, Telegram channels and groups split into topics, with the history back to the first message.
- **Write, reply, forward, react, edit and delete**, for you or for everyone. Forwarding works within the same service.
- **Send and see** photos, GIFs, videos and documents, also by pasting a screenshot, an image or a copied file.
- **Voice messages**: record them, and listen at 1.5× and 2×.
- **Stickers, emoji and polls**: animated stickers too, emoji searchable by name, polls to create and vote.
- **Find** messages, contacts, phone numbers, and Telegram users, groups and channels to join.
- **Keep order**: pin, archive, mute, mark as unread, leave a group, delete a chat.
- **Get notified** also with the window closed.

**What you can't do**

- **Call**, by voice or video, or record video messages.
- **Create groups**, or join them from an invite link.
- **See WhatsApp statuses and channels**, or Telegram secret chats.
- **Open "view once" photos**: they open only on the phone.
- **See locations and contacts**: only a note that they are there. People found by searching have no picture.
- **Use the WhatsApp sticker packs of your phone**: you get favourites, recent ones and those seen in chats.
- **Create polls in Telegram private chats, or vote as an anonymous admin**: Telegram does not allow it.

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

Taken from 0.1.7 on Windows, with made-up contacts and messages. On the Mac the window is the same.

## Good and not so good

**Good**

- **Light**: on Windows 54 MB of memory with both services connected, against 659 of WhatsApp and 303 of Telegram.
- **One window for two services**, the same on Windows and on the Mac.
- **Nothing in the middle**: no server of mine and no statistics.
- **It can be driven** from the terminal and by AI assistants, and sending stays off until you turn it on.

**Not so good**

- **WhatsApp can ban your number**, because it forbids unofficial apps.
- **Fewer features** than the official apps, calls first of all.
- **WhatsApp history may be incomplete**: you see what the phone sends, and some old photos and videos are gone.
- **Telegram asks for an extra step**: two codes to get from its website.
- **Not signed or notarized**: Windows and macOS show a warning the first time. On the Mac it uses a little more CPU at rest than the other two.

## How much it weighs

At rest, with real accounts connected and the window open:

| At rest | THE CHAT | WhatsApp | Telegram |
|---|---|---|---|
| Windows: committed memory | **54 MB** | 659 MB | 303 MB |
| Windows: CPU, of one core | **0.2%** | 0.6% | 5.6% |
| Windows: video card memory | **0 MB** | 133 MB | 16 MB |
| Windows: disk space | **84 MB** | 220 MB | 209 MB |
| Mac: memory | **53 MB** | 209 MB | 141 MB |
| Mac: CPU, of one core | 0.6% | 0.3% | **0.2%** |
| Mac: disk space | **68 MB** | 718 MB | 180 MB |

In use, scrolling a chat of 600 messages and 40 photos with made-up chats:

| THE CHAT, in use | Windows | Mac |
|---|---|---|
| Memory, at most | 68 MB | 56 MB |
| CPU, of one core, on average | 10% | 5% |
| Video card memory | 0 MB | 0 MB |

THE CHAT 0.1.4, WhatsApp 2.2646 and Telegram Desktop 7.0.9 on Windows 11 (Ryzen 9 9950X3D, 32 GB), 26 to 31 December 2026; WhatsApp 26.49.75 and Telegram 13.3.0 on
macOS 27 (M5, 16 GB), 31 December 2026. The two systems count memory differently, so their rows cannot be compared. The official apps do more, and part of their
weight comes from that. [How it was measured](docs/weight.md).

## Install

| System | Download | Version |
|---|---|---|
| **Windows** 11 | [`THE-CHAT-0.1.6-installa.exe`](https://github.com/Z0CC0/THE-CHAT/releases/tag/v0.1.6), or `-portatile.zip` | 0.1.6 |
| **macOS** 15 or later, Apple Silicon | [`THE-CHAT-0.1.6-mac.zip`](https://github.com/Z0CC0/THE-CHAT/releases/tag/v0.1.6) | 0.1.6 |
| **Linux**, Macs with an Intel processor | — | Not supported |

**Windows.** Run the installer: it puts the app in `%LOCALAPPDATA%\Programs\THE CHAT` with its shortcuts, and asks for no administrator rights. Or extract the zip wherever you like and open `THE CHAT.exe`.

**Mac.** Extract the zip and move `THE CHAT.app` to Applications. macOS blocks it the first time: go to System Settings → Privacy & Security and press "Open
Anyway". Then allow notifications and, for voice messages, the microphone. It has been run on macOS 27 only, and recording only with a fake microphone.

**Your accounts.** For Telegram you need `api_id` and `api_hash`, free at [my.telegram.org](https://my.telegram.org); then your number and the code. For WhatsApp,
scan a QR code with your phone, as for WhatsApp Web.

**To remove it**, log out of both accounts from the settings, close the app, delete its folder and the shortcuts. On the Mac quit with Cmd+Q, then delete
`THE CHAT.app`, `~/Library/Application Support/THE CHAT` and the "THE CHAT" entry in Keychain Access.

## Your data

It stays on your PC, in the `data` folder next to the program; on the Mac in `~/Library/Application Support/THE CHAT`. The chat
archives are encrypted, with keys protected by your Windows account or by the Mac Keychain: this protects them from people who
do not log in as you, not from programs running as you. Downloaded photos and files are not encrypted, and neither is the action
log, which holds chat names but not messages. No server of mine, no statistics: the app talks only to WhatsApp and Telegram.

While it is on, the app answers on a port reachable only from this computer, and only to the programs of your account, which hold a key.

## From the terminal

Everything the window does is also a command:

```
.\thechat.cmd commands
.\thechat.cmd chat.list
.\thechat.cmd messaggi.bozza chat="Sara Esempio" testo="Arrivo alle 8"
```

By default you can read chats and prepare drafts from there, but **nothing can be sent**: sending is turned on only from the
window. Reading can be turned off for each service, in the settings. What you let an AI read reaches whoever provides it, and the [Telegram API terms](https://core.telegram.org/api/terms) limit the use of data with AI systems. Details are in
[AGENTS.md](AGENTS.md).

## Build it

**Windows.** You need Rust, Go, Python and Visual Studio with CMake and vcpkg. From Git Bash:

```
sh strumenti/tdlib.sh /c/td          # once: builds TDLib
sh strumenti/costruisci.sh finta     # the app, plus the fake services for the tests
python prove/prova.py                # the first test
```

**Mac.** You need Xcode and [Homebrew](https://brew.sh):

```
brew install rust go cmake openssl@3 python@3.13
sh strumenti/tdlib-mac.sh /tmp/td    # once: builds TDLib, about twenty minutes
macos/costruisci.sh finta installa   # the app in Applications, plus the fake services for the tests
python3.13 prove/finestra.py         # the window, off screen
```

All the tests, and what it is made of: [Building and testing](docs/building.md).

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
