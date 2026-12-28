#!/bin/sh
# GeoLab 1-Line Installer for macOS (Apple Silicon / Intel) & Linux (x64)
# Usage: curl -fsSL https://fcharles-wy.github.io/vloc/install.sh | sh
set -eu

REPO="FCharles-Wy/vloc"
INSTALL_DIR="${GEOLAB_INSTALL_DIR:-$HOME/.local/bin}"

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Darwin)
    case "$ARCH" in
      arm64|aarch64) TARGET="macos-arm64" ;;
      x86_64)        TARGET="macos-x64" ;;
      *) echo "Unsupported macOS architecture: $ARCH" >&2; exit 1 ;;
    esac
    ;;
  Linux)
    case "$ARCH" in
      x86_64|amd64)  TARGET="linux-x64" ;;
      *) echo "Unsupported Linux architecture: $ARCH (build from source via cargo)" >&2; exit 1 ;;
    esac
    ;;
  *)
    echo "Unsupported OS: $OS (on Windows, use install.ps1)" >&2
    exit 1
    ;;
esac

ARCHIVE="geolab-${TARGET}.tar.gz"
URL="https://github.com/${REPO}/releases/latest/download/${ARCHIVE}"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "==> Downloading GeoLab (${TARGET}) from GitHub Releases..."
curl -fL "$URL" -o "$TMP_DIR/$ARCHIVE"

echo "==> Extracting binary..."
tar -xzf "$TMP_DIR/$ARCHIVE" -C "$TMP_DIR"

mkdir -p "$INSTALL_DIR"
install -m 0755 "$TMP_DIR/geolab" "$INSTALL_DIR/geolab"

echo ""
echo "GeoLab installed successfully to: $INSTALL_DIR/geolab"
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *)
    echo "Note: Add $INSTALL_DIR to your PATH:"
    echo "  export PATH=\"$INSTALL_DIR:\$PATH\""
    ;;
esac
echo ""
echo "Launch the interactive Studio workbench:"
echo "  $INSTALL_DIR/geolab studio --open"
