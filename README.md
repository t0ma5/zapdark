<p align="center">
  <img src="docs/pictures/logo.svg" alt="ZapDark logo: a light speech bubble with a dark Z" width="96" height="96">
</p>

<h1 align="center">ZapDark</h1>

<p align="center">A small, fast WhatsApp app for your computer. Dark, flat and quiet.</p>

![A chat in ZapDark, with the list of chats beside it](docs/pictures/chats.png)

ZapDark is a real desktop app, not a browser with WhatsApp Web in it. It is a fork of
[ZapFast](https://github.com/crmne/zapfast) by Carmine Paolino, who made almost everything in it. ZapDark changes how it looks and
leaves out what a small app doesn't need.

## What it does

- **Messages**: text, replies, edits, reactions, photos, files, stickers, GIFs, polls and voice messages.
- **Calls**: voice and video. Group calls are experimental.
- **Your history**: kept encrypted on this computer. Older messages come from your phone when you ask for them.
- **Several numbers**: link more than one and switch between them in one window.
- **Privacy**: a lock for the app, a code for locked chats, no tracking and no server of ours.

## What is different from ZapFast

- One dark look with thin lines and square corners. A light one is in the settings.
- A photo closes with the arrow in the corner opposite the window's own X, so you don't close the app by mistake.
- English and Spanish only.
- It never updates itself. "Check for updates" asks GitHub when you click it, and the download page opens in your browser.
- Emoji come from your system. Windows has no country flags, so they show as letters or not at all.
- Its own name, folders and settings. ZapDark and ZapFast can be on the same computer, and neither touches the other's chats.

![A photo open in ZapDark, with the arrow that closes it at the top left](docs/pictures/photo.png)

## Get it

ZapDark is made for **Windows on ARM**. A version for Macs with Apple silicon comes later.

1. Download the zip from [Releases](https://github.com/t0ma5/zapdark/releases) and unpack it where you like.
2. Open `ZapDark.exe`. Windows may warn you, because the app is not signed: choose **More info**, then **Run anyway**.
3. On your phone, open WhatsApp, then **Settings**, **Linked devices**, **Link a device**, and scan the code.

To update, put the new `ZapDark.exe` in the place of the old one. Your chats and settings stay.

GIF search needs a free [GIPHY](https://developers.giphy.com/) key, which you can enter in the settings.

## Good to know

ZapDark is not made by WhatsApp or Meta and has no connection to them. Using an app like this may be against WhatsApp's terms and
could get an account suspended. Use it at your own risk. WhatsApp is a trademark of WhatsApp LLC.

## For developers

GitHub builds the app: see [zapdark.yml](.github/workflows/zapdark.yml). To look at it without a WhatsApp account, with made-up chats:

```sh
cargo run --features demo -- --demo
```

[AGENTS.md](AGENTS.md) describes how the code is organized and [DEMO.md](DEMO.md) the demo pages. Both come from ZapFast, like the
folders `docs` and `packaging`. They stay here unchanged where possible, so that new versions of ZapFast are easy to bring in, and
some of what they say is only true for ZapFast.

## Thanks and license

[MIT](LICENSE), like ZapFast. Thanks to Carmine Paolino for [ZapFast](https://github.com/crmne/zapfast) and
[fastframe](https://fastframe.dev), and to the people behind [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust) and
[egui](https://www.egui.rs). The typefaces are [Montserrat](https://github.com/JulietaUla/Montserrat) and
[Inter](https://rsms.me/inter/) (OFL), the icons are from [Lucide](https://lucide.dev) (ISC), and the sounds are from
[Pidgin](https://pidgin.im) (GPL-2.0, see `assets/sounds/`).
