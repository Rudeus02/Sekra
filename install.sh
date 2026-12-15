#!/bin/sh
# Install Sekra on Linux:
#   curl -fsSL https://raw.githubusercontent.com/Rudeus02/Sekra/main/install.sh | sh
# Puts the AppImage in ~/.local/bin/sekra and adds a menu entry. macOS: use Homebrew.
set -eu

REPO="Rudeus02/Sekra"
case "$(uname -s)" in
  Linux) ;;
  Darwin) echo "On macOS install with Homebrew:"; echo "  brew tap rudeus02/sekra https://github.com/$REPO"; echo "  brew install --cask sekra"; exit 1 ;;
  *) echo "Unsupported system. Download Sekra from https://github.com/$REPO/releases"; exit 1 ;;
esac
[ "$(uname -m)" = "x86_64" ] || { echo "Only x86_64 Linux builds are available for now."; exit 1; }

TAG=$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -n 1)
[ -n "$TAG" ] || { echo "Could not find the latest release."; exit 1; }
VER=${TAG#v}

BIN="${XDG_BIN_HOME:-$HOME/.local/bin}"
APPS="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
ICONS="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/128x128/apps"
mkdir -p "$BIN" "$APPS" "$ICONS"

echo "Downloading Sekra $VER…"
curl -fL --progress-bar "https://github.com/$REPO/releases/download/$TAG/Sekra_${VER}_amd64.AppImage" -o "$BIN/sekra.part"
chmod +x "$BIN/sekra.part"
mv "$BIN/sekra.part" "$BIN/sekra"
curl -fsSL "https://raw.githubusercontent.com/$REPO/$TAG/app/src-tauri/icons/128x128.png" -o "$ICONS/sekra.png" || true

cat > "$APPS/sekra.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Sekra
Comment=Password manager
Exec=$BIN/sekra
Icon=sekra
Categories=Utility;Security;
Terminal=false
DESKTOP

echo "Installed Sekra $VER to $BIN/sekra"
case ":$PATH:" in *":$BIN:"*) ;; *) echo "Add $BIN to your PATH to start it with: sekra" ;; esac
