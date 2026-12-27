#!/usr/bin/env bash
# Construit dist/Baskul.app (et dist/Baskul-macOS.zip) avec Tauri : un seul
# exécutable, Baskul et sa fenêtre de réglages (Vue 3).
# Nécessite Rust, Node.js et les outils Xcode en ligne de commande.
#
#   ./scripts/build-macos.sh                 # pour l'architecture de ce Mac
#   UNIVERSAL=1 ./scripts/build-macos.sh     # Apple Silicon + Intel
#   INSTALLER=1 ./scripts/build-macos.sh     # avec l'image disque dist/Baskul-macOS.dmg
#   CODESIGN_IDENTITY="Baskul" ./scripts/build-macos.sh
#       signe avec un certificat (nom ou empreinte SHA-1) : les autorisations
#       macOS (Accessibilité) sont alors conservées d'une version à l'autre.
#       C'est ce que fait le CI avec le secret MACOS_CERTIFICATE.
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' Cargo.toml)
APP=dist/Baskul.app

rm -rf "$APP" dist/Baskul-macOS.zip dist/Baskul-macOS.dmg
mkdir -p dist

if [[ "${UNIVERSAL:-0}" == "1" ]]; then
  rustup target add aarch64-apple-darwin x86_64-apple-darwin
  target=(--target universal-apple-darwin)
  out=target/universal-apple-darwin/release/bundle
else
  target=()
  out=target/release/bundle
fi
if [[ "${INSTALLER:-0}" == "1" ]]; then
  bundles=app,dmg
else
  bundles=app
fi

(cd app && corepack yarn install --immutable && corepack yarn tauri build --no-bundle ${target[@]+"${target[@]}"})

# Tauri signe l'app avant de la mettre dans l'image : celle du zip et celle du dmg sont la même, et
# macOS garde ses autorisations de l'une à l'autre. "-" : signature ad hoc, sans certificat.
export APPLE_SIGNING_IDENTITY="${CODESIGN_IDENTITY:--}"
# Sur les machines de GitHub, Tauri ne met pas en page la fenêtre de l'image sans cette variable.
export TAURI_BUNDLER_DMG_IGNORE_CI=true
bundle() {
  (cd app && corepack yarn tauri bundle --bundles "$bundles" ${target[@]+"${target[@]}"})
}
# macOS garde parfois l'image occupée ("Resource busy") : jusqu'à trois essais.
bundle || { sleep 5; bundle; } || { sleep 5; bundle; }

cp -R "$out/macos/Baskul.app" "$APP"
codesign --verify --deep --verbose "$APP"

(cd dist && ditto -c -k --keepParent Baskul.app Baskul-macOS.zip)
if [[ "${INSTALLER:-0}" == "1" ]]; then
  # Recopiée sans la signature que Tauri lui met : macOS ouvre une image non signée, mais peut en
  # refuser une signée par un éditeur qu'il ne connaît pas. L'app qu'elle contient garde la sienne.
  hdiutil convert "$out"/dmg/*.dmg -format UDZO -imagekey zlib-level=9 -o dist/Baskul-macOS.dmg
fi
echo
echo "OK : $APP (version $VERSION)"
echo "Installation : glissez Baskul.app dans /Applications."
