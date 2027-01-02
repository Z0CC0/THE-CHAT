# Building and testing

The short version is in the [README](../README.md#build-it). THE CHAT with Discord is built as told in [its page](with-discord.md#build-it).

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

## What it is made of

The window is written in Rust with [Slint](https://slint.dev), and the engine is the same on Windows and on the Mac.
Telegram goes through [TDLib](https://github.com/tdlib/td), WhatsApp through [whatsmeow](https://github.com/tulir/whatsmeow), in a separate process written in Go.
