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

- One dark look with thin lines and square corners. Only photos of people and groups are round. A light look is in the settings.
- Unread chats are bright and carry their number in a square, also when they are muted. Read ones are quieter.
- Messages have no bubbles. Your own have a thin line beside them.
- Of several messages one person sends in the same minute, only the last shows the time. Point at another to see its own.
- Notifications can say who wrote without showing the message.
- A double-click anywhere beside a message replies to it, also in the space between two messages.
- Links you paste or send lose their tracking (`utm_source`, `fbclid` and the like), and AMP links become the real page. Nothing is
  looked up online.
- Long links are shown short, as `example.com/news/…/article-name`. A click or a copy uses the whole address.
- On Windows, closing the window quits the app. Files download only when you click them. Both can be changed in the settings.
- No GIF search, which would send every search to another company. GIFs people send you play as before.
- While a photo is open, the X in the corner closes the photo, not the app.
- It keeps fewer pictures in memory: 16 MB of them instead of 48, except while a photo is open.
- English and Spanish only.
- It never updates itself. "Check for updates" asks GitHub when you click it, and the download page opens in your browser.
- Emoji come from your system. Windows has no country flags, so they show as letters or not at all.
- Its own name, folders and settings. ZapDark and ZapFast can be on the same computer, and neither touches the other's chats.

### Fixes ZapFast doesn't have yet

They were proposed to ZapFast by the people named here, and ZapDark has them already:

- A message that was edited is forwarded and quoted with its new text
  ([#1798](https://github.com/crmne/zapfast/pull/1798), bhavaygrg).
- Chats no longer stay empty until the app is restarted ([#1806](https://github.com/crmne/zapfast/pull/1806), parixiit).
- Corrected Spanish texts ([#1862](https://github.com/crmne/zapfast/pull/1862), JeanCaicedo).
- A call answered or declined on the phone while the app was closed no longer shows as missed
  ([#1860](https://github.com/crmne/zapfast/pull/1860), z27mohammed).
- Copying one emoji copies that one, not another from the same chat
  ([#1874](https://github.com/crmne/zapfast/pull/1874), JeanCaicedo).
- The mouse wheel moves a long draft in small steps ([#1873](https://github.com/crmne/zapfast/pull/1873), DigitGram).
- Wide screenshots you paste look sharper before you send them
  ([#1867](https://github.com/crmne/zapfast/pull/1867), jay-tau).
- Ctrl+Shift+V pastes as plain text again, for example cells from a spreadsheet
  ([#1849](https://github.com/crmne/zapfast/pull/1849), UnityNimit).
- In the chat with yourself, only "Delete for me" is offered
  ([#1856](https://github.com/crmne/zapfast/pull/1856), bhavaygrg).

Everything ZapFast itself changed until 2 January 2027 is in as well.

![A photo open in ZapDark, with the X that closes it in the corner](docs/pictures/photo.png)

## Get it

ZapDark is made for **Windows on ARM** and for **Macs with Apple silicon** (M1 or newer). There is also a version for
**Linux** on 64-bit PCs (x86_64). All are in [Releases](https://github.com/t0ma5/zapdark/releases).

**Windows**

1. Download the zip and unpack it where you like.
2. Open `ZapDark.exe`. Windows may warn you, because the app is not signed: choose **More info**, then **Run anyway**.

**Mac**

1. Download the `.dmg`, open it, and drag ZapDark to Applications.
2. Open ZapDark. macOS blocks it the first time, because it has no paid Apple certificate. Go to **System Settings**,
   **Privacy & Security**, scroll down, and choose **Open Anyway**.

**Linux** (Debian 12, Ubuntu 22.10, Fedora 37 or newer)

1. Download the `.tar.gz` and unpack it.
2. Run `./install.sh` in the unpacked folder. It puts ZapDark in your app menu, without administrator rights.
   `./install.sh remove` takes it out again.

ZapDark keeps the key to your chats in the system's password store, such as GNOME Keyring or KWallet, so one must be running.
The Linux version is tested automatically, but nobody uses it every day yet.

Then, on your phone, open WhatsApp, go to **Settings**, **Linked devices**, **Link a device**, and scan the code.

To update, put the new app in the place of the old one (on Linux, run the new `./install.sh`). Your chats and settings stay.

## Good to know

ZapDark is not made by WhatsApp or Meta and has no connection to them. Using an app like this may be against WhatsApp's terms and
could get an account suspended. Use it at your own risk. WhatsApp is a trademark of WhatsApp LLC.

## For developers

GitHub builds the app: see [zapdark.yml](.github/workflows/zapdark.yml) for Windows,
[zapdark-macos.yml](.github/workflows/zapdark-macos.yml) for the Mac and
[zapdark-linux.yml](.github/workflows/zapdark-linux.yml) for Linux. To look at it without a WhatsApp account, with made-up chats:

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
