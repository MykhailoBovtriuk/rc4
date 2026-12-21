#!/bin/sh
# Installs or updates rc4 on a Mac:
#   curl -fsSL https://mykhailobovtriuk.github.io/rc4/install.sh | sh
#
# A browser marks what it downloads with com.apple.quarantine, and macOS then blocks rc4 until
# «Open Anyway» in Privacy & Security. curl does not mark the download, so rc4 opens at once.
set -eu

REPO="https://github.com/MykhailoBovtriuk/rc4/releases/latest/download"
APP="/Applications/rc4.app"

case "$(uname -s)" in
  Darwin) ;;
  *) echo "rc4: this script is for macOS. On Windows download the installer from the site." >&2; exit 1 ;;
esac

case "$(uname -m)" in
  arm64) ARCH=arm64 ;;
  x86_64) ARCH=x64 ;;
  *) echo "rc4: unknown processor $(uname -m)" >&2; exit 1 ;;
esac

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

echo "Downloading rc4 for $ARCH…"
curl -fL --progress-bar -o "$TMP/rc4.app.tar.gz" "$REPO/rc4-macos-$ARCH.app.tar.gz"
tar -xzf "$TMP/rc4.app.tar.gz" -C "$TMP"
if [ ! -d "$TMP/rc4.app" ]; then
  echo "rc4: the download has no rc4.app inside" >&2
  exit 1
fi

# A running copy would keep the old files open.
if pgrep -x rc4-desktop >/dev/null 2>&1; then
  echo "Closing the running rc4…"
  osascript -e 'tell application id "io.github.mykhailobovtriuk.rc4" to quit' >/dev/null 2>&1 || true
  sleep 2
  pkill -x rc4-desktop >/dev/null 2>&1 || true
fi

SUDO=""
if [ ! -w /Applications ] || { [ -e "$APP" ] && [ ! -w "$APP" ]; }; then
  echo "Your Mac password is needed to write to /Applications."
  SUDO="sudo"
fi
$SUDO rm -rf "$APP"
$SUDO mv "$TMP/rc4.app" "$APP"
# Nothing should carry the mark, but a copy made from a browser download would.
$SUDO xattr -dr com.apple.quarantine "$APP" 2>/dev/null || true

echo "rc4 is installed in /Applications. Opening it…"
open "$APP"
