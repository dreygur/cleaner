#!/usr/bin/env bash
# Builds packaging/AppIcon.icns from the drawing in packaging/make_icon.swift.
#
#   scripts/make-icon.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/packaging/AppIcon.icns"
SIZES=(16 32 128 256 512)

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
set="$work/AppIcon.iconset"
mkdir "$set"

swift "$ROOT/packaging/make_icon.swift" "$work/icon-1024.png"

for s in "${SIZES[@]}"; do
  sips -z "$s" "$s" "$work/icon-1024.png" --out "$set/icon_${s}x${s}.png" >/dev/null
  sips -z $((s * 2)) $((s * 2)) "$work/icon-1024.png" --out "$set/icon_${s}x${s}@2x.png" >/dev/null
done

iconutil -c icns "$set" -o "$OUT"
echo "[+] $OUT"
