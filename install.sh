#!/usr/bin/env sh
set -e

REPO="Vicky404-git/sosei"
INSTALL_DIR="$HOME/.local/bin"

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
Linux) OS_TAG="linux" ;;
Darwin) OS_TAG="macos" ;;
*)
  echo "Unsupported OS: $OS"
  exit 1
  ;;
esac

case "$ARCH" in
x86_64 | amd64) ARCH_TAG="x86_64" ;;
arm64 | aarch64) ARCH_TAG="arm64" ;;
*)
  echo "Unsupported architecture: $ARCH"
  exit 1
  ;;
esac

ASSET="sosei-${OS_TAG}-${ARCH_TAG}"
mkdir -p "$INSTALL_DIR"

echo "Installing $ASSET into $INSTALL_DIR/sosei..."

# Uses `gh` automatically if available (works even while the repo is private)
if command -v gh >/dev/null 2>&1 && gh auth status >/dev/null 2>&1; then
  gh release download --repo "$REPO" --pattern "$ASSET" --dir /tmp --clobber
  mv "/tmp/$ASSET" "$INSTALL_DIR/sosei"
else
  URL="https://github.com/$REPO/releases/latest/download/$ASSET"
  curl -fsSL "$URL" -o "$INSTALL_DIR/sosei"
fi

chmod +x "$INSTALL_DIR/sosei"
"$INSTALL_DIR/sosei" init

echo ""
echo "Installed Sosei! Make sure $INSTALL_DIR is in your PATH."
