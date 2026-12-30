# Changelog

## 0.1.4 — Unreleased

### Added
- The app is now in English. Italian is complete and can be chosen in the settings; anyone already using the app keeps Italian.
- Emoji can be searched by their English names.
- Polls on Telegram and WhatsApp: creating them, voting, changing or retracting the vote.
- On Telegram, search has two separate buttons: your contacts, or the whole of Telegram.
- Commands `messaggi.sondaggio` and `messaggi.vota`; `lingua` in `settings.cambia`.

### Changed
- When Telegram refuses a vote or a reaction, the app says why in plain words.

### Fixed
- Telegram contacts can also be found by number.
- A chat opened from the search or from a notification could fail to appear.
- Reading further up, older messages no longer disappear when new ones arrive.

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
