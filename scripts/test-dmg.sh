#!/usr/bin/env bash
# Vérifie dist/Baskul-macOS.dmg : la même app que celle du zip, dans une fenêtre mise en page.
set -euo pipefail
cd "$(dirname "$0")/.."

work=$(mktemp -d)
trap 'hdiutil detach -quiet "$work/image" || true' EXIT
ditto -x -k dist/Baskul-macOS.zip "$work/zip"
hdiutil attach -quiet -nobrowse -readonly -mountpoint "$work/image" dist/Baskul-macOS.dmg

codesign --verify --deep --strict "$work/image/Baskul.app"
diff -r "$work/zip/Baskul.app" "$work/image/Baskul.app"
echo "OK : même app dans le zip et dans l'image"

[[ "$(readlink "$work/image/Applications")" == "/Applications" ]]
# Écrit par le Finder quand Tauri met la fenêtre en page
grep -q "dmg-background" "$work/image/.DS_Store"
echo "OK : fenêtre mise en page"
