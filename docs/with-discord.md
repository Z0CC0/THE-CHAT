# THE CHAT with Discord

> [!CAUTION]
> **Discord forbids modified clients and can ban your account.** This edition changes how Discord looks, Discord can notice it, and nothing here hides
> it. If you use it, the risk is yours. Not affiliated with Discord.

**THE CHAT with Discord** is a separate app, for people who want all three in one window. THE CHAT, the normal one, has none of this inside.
There is no download yet: it has to be [built](#build-it). On the Mac it has been used with the real Discord. On Windows only the docking is done, tried with a
fake Discord.

You bring Discord yourself: **THE CHAT does not contain Discord and does not download it.**

## How it starts

1. Get **Discord Phoenix**, Discord's own native client, and install it. Access to it is up to Discord.
2. Open THE CHAT with Discord and press the Discord button. The first time, macOS asks for the Accessibility permission, needed to move another app's
   window; on Windows the app shows the warning above and waits for your yes.
3. From then on THE CHAT does the rest: it opens Discord with the colours and shapes of THE CHAT and shows it inside its own window. On the Mac it opens
   a copy of the Discord you installed; on Windows the installed one, without changing its files. Servers and channels go in the sidebar.

| It does | It does not |
|---|---|
| Change how Discord looks, in memory, each time it opens | Change any file of Discord |
| Show Discord's window inside THE CHAT, with its unread count | Read, store or send your Discord messages; its commands do not reach Discord |
| Close Discord together with its window, calls included | Unlock paid features or access, add plugins, hide itself from Discord |

What to know before trying it:
- Discord stays a separate process with its own weight, and its own login;
- quit the Discord you installed first: if it is already open, the Mac shows it as it is, without the look of THE CHAT; Windows asks you to close it;
- on the Mac, a Discord signed with Apple's hardened runtime does not accept the look either, and is shown as it is;
- Phoenix changes often, and a new version can break the look until THE CHAT is updated. On the Mac it was tried with version 2.0.102043 on macOS 27.

To remove it, delete the app and the folder `~/Library/Application Support/THE CHAT Discord`; on Windows `%LOCALAPPDATA%\THE CHAT Discord`.

## Build it

**Mac**, after the steps in [Building and testing](building.md):

```
zsh discord-tema/costruisci.sh       # once: downloads Sunbird's source, applies our changes and builds the look
macos/costruisci.sh discord installa # THE CHAT with Discord, in Applications
python3.13 prove/discord.py          # the docking, with a fake Discord
```

An app built on your own Mac opens with a click. It is not notarized by Apple: copied to another Mac, it must be allowed in
System Settings → Privacy & Security.

**Windows**, from Git Bash, after the steps in [Building and testing](building.md). The look needs `clang-cl` and `llvm-lib`, from [LLVM](https://llvm.org):

```
sh discord-tema/costruisci-windows.sh   # once: downloads Sunbird's source, applies our changes and builds the look
sh strumenti/costruisci.sh discord finta # THE CHAT with Discord, in target/discord/release, plus the fake services
python prove/discord_windows.py         # the docking, with a fake Discord: it uses the main screen for a minute
python strumenti/pacco.py discord       # installer and zip, in target/pacco-discord
```

The licences of this edition are in the [README](../README.md#license).
