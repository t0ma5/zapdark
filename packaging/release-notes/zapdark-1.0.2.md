Unread chats are easy to spot now, photos of people and groups are round, and everything ZapFast fixed until 2 January 2027 is in. ZapDark is now there for Linux too.

**Download:** [Windows on ARM](https://github.com/t0ma5/zapdark/releases/download/1.0.2/ZapDark-1.0.2-windows-arm64.zip) · [Mac with Apple silicon](https://github.com/t0ma5/zapdark/releases/download/1.0.2/ZapDark-1.0.2-apple-silicon.dmg) (M1 or newer) · [Linux](https://github.com/t0ma5/zapdark/releases/download/1.0.2/ZapDark-1.0.2-linux-x86_64.tar.gz) (64-bit PC)

- **Windows:** unpack the zip where you like and open `ZapDark.exe`. Windows may warn you, because the app is not signed: choose **More info**, then **Run anyway**.
- **Mac:** open the `.dmg` and drag ZapDark to Applications. macOS blocks it the first time, because it has no paid Apple certificate: go to **System Settings**, **Privacy & Security**, scroll down, and choose **Open Anyway**.
- **Linux** (Debian 12, Ubuntu 22.10, Fedora 37 or newer): unpack the file and run `./install.sh`. It puts ZapDark in your app menu, without administrator rights. A password store such as GNOME Keyring or KWallet must be running.

To update on Windows or a Mac, close ZapDark and put the new app in the place of the old one. Your chats and settings stay.

## Changed

- **Unread chats stand out,** also when they are muted: name, message and time are bright, and the number sits in a square. In a muted chat the square is only an outline. Chats you have read are quieter.
- **Photos of people and groups are round.** Everything else keeps its square corners.
- **Changing or clearing the code for locked chats asks for the current code.** Before, anyone at your computer could replace it and open those chats. If you forget it, unlinking the last account clears it, together with the chats stored on this computer.

## Fixed

From ZapFast, by Carmine Paolino. Many of these were first found by Parth Khandelwal in whats-rs:

- **An attachment no longer stays on "sending" for good** when the connection goes silent.
- **Saving a file that fails halfway** no longer breaks the file that was there before.
- **People who are mentioned show with their name** in the chat list and in quotes, not as a long number.
- **Comments, newer polls and the results of a poll** are shown instead of "unsupported message".
- **The second, HD copy of a photo** no longer shows beside the first one.
- **Message info keeps the time of every receipt,** and a message that did arrive is no longer marked as failed.
- **When a chat is locked or gone, every window about it closes.**
- **Clearing the cache** says so when some files could not be deleted, and the button works again afterwards.
- **Asking to join a community group** that an admin must approve no longer looks like an error.
- **Signal sticker packs** are imported whole, also when their name has characters Windows doesn't allow.
- **On a Mac,** stickers and GIFs that need Homebrew's ffmpeg move again.
- A security update of a library ZapDark uses on Linux.

Proposed to ZapFast, and in ZapDark already:

- **Ctrl+Shift+V pastes as plain text again,** for example cells from a spreadsheet. By UnityNimit. ([crmne/zapfast#1849](https://github.com/crmne/zapfast/pull/1849))

## Good to know

- The Mac and Linux versions were tested automatically, but not yet with a real account.
- On Windows, an enlarged video can slow down, and scrolling can stop after the screen wakes. ZapFast has both bugs too, and there is no fix yet.
- Group calls are experimental.
- ZapDark is not made by WhatsApp or Meta. Using an app like this may be against WhatsApp's terms and could get an account suspended.

## Thanks

To the people named above, and to everyone who made [ZapFast](https://github.com/crmne/zapfast).

**All changes:** [1.0.1 to 1.0.2](https://github.com/t0ma5/zapdark/compare/1.0.1...1.0.2)
