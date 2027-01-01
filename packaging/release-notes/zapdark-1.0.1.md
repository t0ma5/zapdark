A small update that fixes a serious bug on Windows: from the second photo you opened, the X in the corner closed the whole app instead of the photo.

**Download:** [Windows on ARM](https://github.com/t0ma5/zapdark/releases/download/1.0.1/ZapDark-1.0.1-windows-arm64.zip) · [Mac with Apple silicon](https://github.com/t0ma5/zapdark/releases/download/1.0.1/ZapDark-1.0.1-apple-silicon.dmg) (M1 or newer)

- **Windows:** unpack the zip where you like and open `ZapDark.exe`. Windows may warn you, because the app is not signed: choose **More info**, then **Run anyway**.
- **Mac:** open the `.dmg` and drag ZapDark to Applications. macOS blocks it the first time, because it has no paid Apple certificate: go to **System Settings**, **Privacy & Security**, scroll down, and choose **Open Anyway**.

To update, close ZapDark and put the new app in the place of the old one. Your chats and settings stay.

## Changed

- **Closing the window quits ZapDark on Windows.** Nothing arrives until you open it again. To keep it in the tray, turn on "Keep running when the window closes" in the settings.
- **Photos, videos and files download when you click them,** not by themselves. "Download files automatically" in the settings brings the old way back.
- **No GIF search.** It needed a key from GIPHY and sent every search to them. GIFs people send you play as before.

The first two are for new setups. If you used 1.0.0, your settings stay as they are.

## Fixed

- **The X in the corner closes every photo,** not only the first one you open.
- **"Decline" is no longer cut off** when a call comes in and the window on a Mac is short.

These were proposed to ZapFast and are in ZapDark already:

- **A call you answered or declined on your phone while ZapDark was closed** no longer shows as missed. By z27mohammed. ([crmne/zapfast#1860](https://github.com/crmne/zapfast/pull/1860))
- **Copying one emoji copies that one,** not another from the same chat. By JeanCaicedo. ([crmne/zapfast#1874](https://github.com/crmne/zapfast/pull/1874))
- **The mouse wheel moves a long draft in small steps** instead of jumping from one end to the other. By DigitGram. ([crmne/zapfast#1873](https://github.com/crmne/zapfast/pull/1873))
- **Wide screenshots you paste look sharper** before you send them. By jay-tau. ([crmne/zapfast#1867](https://github.com/crmne/zapfast/pull/1867))
- **In the chat with yourself, only "Delete for me" is offered,** so no "deleted message" line stays behind. By bhavaygrg. ([crmne/zapfast#1856](https://github.com/crmne/zapfast/pull/1856))

## Good to know

- The Mac version was tested automatically, but not yet with a real account.
- Group calls are experimental.
- ZapDark is not made by WhatsApp or Meta. Using an app like this may be against WhatsApp's terms and could get an account suspended.

## Thanks

To the people named above, and to Carmine Paolino and everyone who made [ZapFast](https://github.com/crmne/zapfast).

**All changes:** [1.0.0 to 1.0.1](https://github.com/t0ma5/zapdark/compare/1.0.0...1.0.1)
