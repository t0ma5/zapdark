#!/bin/sh
# Puts ZapDark in the app menu, for this user only. No administrator needed.
# Run it from the unpacked folder: ./install.sh
# To take it out again: ./install.sh remove (your chats stay)
set -eu

here=$(cd "$(dirname "$0")" && pwd)
app="$HOME/.local/bin/zapdark"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
entry="$data/applications/zapdark.desktop"
icon="$data/icons/hicolor/scalable/apps/zapdark.svg"

if [ "${1:-}" = remove ]; then
  rm -f "$app" "$entry" "$icon"
  echo "ZapDark is out of the app menu. Your chats and settings are still there."
  exit 0
fi

mkdir -p "$HOME/.local/bin" "$data/applications" "$data/icons/hicolor/scalable/apps"
# Replaced in one step, so an update works also while ZapDark is open.
cp "$here/zapdark" "$app.new"
chmod 755 "$app.new"
mv -f "$app.new" "$app"
cp "$here/zapdark.svg" "$icon"
cat > "$entry" <<EOF
[Desktop Entry]
Type=Application
Name=ZapDark
GenericName=WhatsApp Client
GenericName[es]=Cliente de WhatsApp
Comment=A small, fast WhatsApp app
Comment[es]=Una aplicación de WhatsApp pequeña y rápida
Exec="$app" %U
Icon=zapdark
Terminal=false
Categories=Network;InstantMessaging;Chat;
Keywords=whatsapp;chat;messaging;
StartupWMClass=zapdark
MimeType=x-scheme-handler/whatsapp;
SingleMainWindow=true
Actions=quit;

[Desktop Action quit]
Name=Quit ZapDark
Name[es]=Salir de ZapDark
Exec="$app" quit
EOF
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$data/applications" 2>/dev/null || true
fi
echo "ZapDark is in your app menu now."
