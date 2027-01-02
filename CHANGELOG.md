# Changelog

## 0.1.7 — Unreleased

### Added
- A second app, **THE CHAT with Discord**, only built from source for now: Discord shows inside the window, next to WhatsApp and Telegram, with the look
  of THE CHAT. On the Mac it works with the real Discord; on Windows the docking is done and tried with a fake one. You bring your own Discord
  Phoenix: THE CHAT neither contains it nor downloads it. Discord forbids modified clients: read [the warning](docs/with-discord.md) first. THE CHAT
  itself does not change.

### Changed
- A shorter README, with a cover and sharper screenshots. Measurements, tests and the edition with Discord have their own pages in `docs`.

## 0.1.6 — 2027-01-01 (Windows and Mac)

### Added
- Ctrl+V (Cmd+V on the Mac) in the message box attaches what you copied: a screenshot, an image or a file. The preview appears above the box,
  and what you write becomes the caption.

### Fixed
- Attaching a file while replying no longer loses the reply, and replying no longer removes the attachment.

## 0.1.5 — 2027-01-01 (Windows and Mac)

### Fixed
- After the window closes, the engine turns off as soon as the archives are saved, instead of always waiting five seconds.

## 0.1.4 — 2026-12-31 (Windows and Mac)

The Mac catches up: same version, same window, same features as Windows.

### Added
- The app is now in English. Italian is complete and can be chosen in the settings; anyone already using the app keeps Italian.
- Emoji can be searched by their English names.
- Polls on Telegram and WhatsApp: creating them, voting, changing or retracting the vote.
- On Telegram, search has two separate buttons: your contacts, or the whole of Telegram.
- Commands `messaggi.sondaggio` and `messaggi.vota`; `lingua` in `settings.cambia`.
- On the Mac, everything Windows got in 0.1.3: stickers and their switch, text size, search for people you have no chat with yet,
  "Join" for public Telegram groups and channels, old WhatsApp files that download again.
- On the Mac, the menus follow the language of the app too.

### Changed
- When Telegram refuses a vote or a reaction, the app says why in plain words.

### Fixed
- Telegram contacts can also be found by number, and so can WhatsApp contacts saved only with their hidden address.
- A chat opened from the search or from a notification could fail to appear.
- Reading further up, older messages no longer disappear when new ones arrive.

### Security
- The engine now answers only to the window and the terminal of your account, which have a key, new at every start. Before, another program
  or another user of the same computer could read the chats, send messages and log out, even with the switches for the terminal off.
- The window and the terminal check that the engine is the real one before sending it anything: a program that takes its port receives nothing.
- With `THECHAT_DATA` or the default folder, `thechat` refuses an engine that works on another data folder, and says which.

## 0.1.3 — 2026-12-30 (Windows)

The Mac stays at 0.1.2 for now.

### Added
- Stickers, still and animated, shown in chats and sent from a panel next to the emoji. On WhatsApp the panel has your
  favourites, the recent ones and those seen in chats; on Telegram your installed packs.
- A switch to turn stickers off.
- Text size: small, medium or large, emoji included.
- Search finds people you have no chat with yet: WhatsApp contacts by name or number, Telegram contacts, users, public groups and
  channels. Opening one sends nothing.
- A phone number that is not in your contacts is checked on WhatsApp only when you click it.
- "Join" button for public Telegram groups and channels, also when an admin has to approve.
- Commands `sticker.list`, `sticker.pacchetti`, `contatti.cerca`, `contatti.apri`, `chat.unisciti`.

### Fixed
- More old WhatsApp photos, videos and stickers download again; when a file is gone the app says so instead of waiting.
- A chat that had just been opened could close by itself.

### Changed
- New license: PolyForm Noncommercial 1.0.0 with additional terms. The `whatsapp` folder stays under MIT.

## 0.1.2 — 2026-12-27 (Windows and Mac)
- Voice messages and audio played in the app, voice recording, emoji panel, clickable links, history back to the first message.

## 0.1.1 — 2026-12-26 (Windows)
- Message text can be selected.

## 0.1.0 — 2026-12-26 (Windows)
- First version.
