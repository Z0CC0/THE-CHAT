# How much it weighs

All the measurements, and how to read them. The short version is in the [README](../README.md#how-much-it-weighs).

## Windows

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
chats (`python prove/peso.py`).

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

## Mac

**At rest.** All three apps together, for 22 minutes on 31 December 2026, on the same Mac (M5, 16 GB, macOS 27, non-Retina display),
with my real accounts connected, the windows open and left alone. THE CHAT keeps **both** services connected.

| Mac, at rest | THE CHAT 0.1.4 | WhatsApp 26.49.75 | Telegram 13.3.0 |
|---|---|---|---|
| Memory, all processes | **53 MB** | 209 MB | 141 MB |
| Processes | 3 | **2** | 4 to 7 |
| CPU, of one core | 0.6% | 0.3% | **0.2%** |
| Disk space of the program | **68 MB** | 718 MB | 180 MB |

**In use.** The same forty seconds as on Windows, with made-up chats (`python3.13 prove/peso.py`).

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
