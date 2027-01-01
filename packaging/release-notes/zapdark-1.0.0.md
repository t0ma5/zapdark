The first release of ZapDark: a small, fast WhatsApp app for Windows on ARM and for Macs with Apple silicon. It is a fork of [ZapFast](https://github.com/crmne/zapfast) 0.23.0 by Carmine Paolino, with a dark, flat look and less in it.

![A chat in ZapDark, with the list of chats beside it](https://raw.githubusercontent.com/t0ma5/zapdark/zapdark/docs/pictures/chats.png)

**Download:** [Windows on ARM](https://github.com/t0ma5/zapdark/releases/download/1.0.0/ZapDark-1.0.0-windows-arm64.zip) · [Mac with Apple silicon](https://github.com/t0ma5/zapdark/releases/download/1.0.0/ZapDark-1.0.0-apple-silicon.dmg) (M1 or newer)

- **Windows:** unpack the zip where you like and open `ZapDark.exe`. Windows may warn you, because the app is not signed: choose **More info**, then **Run anyway**.
- **Mac:** open the `.dmg` and drag ZapDark to Applications. macOS blocks it the first time, because it has no paid Apple certificate: go to **System Settings**, **Privacy & Security**, scroll down, and choose **Open Anyway**.

To update, put the new app in the place of the old one. Your chats and settings stay.

## New

**Look**

- **One dark look** with thin lines and square corners. A light one is in the settings.
- **Messages have no bubbles.** Your own have a thin line beside them.
- **The time shows once** when one person sends several messages in the same minute. Point at another message to see its own.
- **The X in the corner closes an open photo,** not the app.

**Links**

- **No tracking in the links you send:** `utm_source`, `fbclid` and the like are taken out, and AMP links become the real page. Nothing is looked up online.
- **Long links are shown short,** in messages, reply quotes and the list of chats. A click or a copy uses the whole address.

**Chats**

- **Notifications can say who wrote, but not what.** Turn off "Show message content in notifications" in the settings.
- **A double-click anywhere beside a message replies to it,** also in the space between two messages.

**Lighter**

- **Fewer pictures in memory:** 16 MB of them instead of 48, except while a photo is open.
- **English and Spanish only, and emoji from your system.** Windows has no country flags, so they show as letters or not at all.
- **It never updates itself.** "Check for updates" asks GitHub and opens the download page in your browser.

## Fixed

These were proposed to ZapFast and are in ZapDark already:

- **Forwarding or quoting an edited message uses its new text.** By bhavaygrg. ([crmne/zapfast#1798](https://github.com/crmne/zapfast/pull/1798))
- **Chats no longer stay empty until a restart.** By parixiit. ([crmne/zapfast#1806](https://github.com/crmne/zapfast/pull/1806))
- **Corrected Spanish texts.** By JeanCaicedo. ([crmne/zapfast#1862](https://github.com/crmne/zapfast/pull/1862))

Everything ZapFast itself changed until 30 December 2026 is in as well.

## Good to know

- ZapDark has its own folders and settings, and does not touch ZapFast's. You link it with your phone like a new device.
- Group calls are experimental.
- The Mac version is new. It was tested automatically, but not yet with a real account.
- ZapDark is not made by WhatsApp or Meta. Using an app like this may be against WhatsApp's terms and could get an account suspended.

## Thanks

To Carmine Paolino and everyone who made [ZapFast](https://github.com/crmne/zapfast), and to the people behind [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust) and [egui](https://www.egui.rs).
