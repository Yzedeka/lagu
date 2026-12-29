#!/usr/bin/env bash
# Build a single-file Flatpak bundle from the compiled Linux release binary.
# Usage: bash scripts/build-flatpak.sh [version]
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

VERSION="${1:-$(node -p "require('./src-tauri/tauri.conf.json').version")}"
BINARY="$ROOT/src-tauri/target/release/lagu"
MANIFEST_DIR="$ROOT/packaging/flatpak"

if [ ! -f "$BINARY" ]; then
  echo "Missing Linux release binary: $BINARY" >&2
  exit 1
fi

cp "$BINARY" "$MANIFEST_DIR/lagu"
rm -rf "$ROOT/packaging/flatpak/build-dir" "$ROOT/flatpak-repo"
mkdir -p "$ROOT/dist-packages"

flatpak-builder --user --disable-rofiles-fuse --force-clean \
  --repo="$ROOT/flatpak-repo" \
  "$MANIFEST_DIR/build-dir" \
  "$MANIFEST_DIR/com.lagu.musicplayer.yml"

OUT="$ROOT/dist-packages/Lagu Music Player_${VERSION}_x86_64.flatpak"
flatpak build-bundle \
  "$ROOT/flatpak-repo" \
  "$OUT" \
  com.lagu.musicplayer \
  --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo

echo "$OUT"
