#!/usr/bin/env bash
# Impacchetta una build release di RenameBot come app per Mac in uno zip: RenameBot-<versione>-macos-arm64.zip,
# con dentro RenameBot.app.
#
#   packaging/macos/build-app.sh <versione> [binario] [cartella di uscita]
#
# Il binario è target/release/renamebot e la cartella di uscita dist/, se non si dice altro. Gira su macOS: sips e
# iconutil fanno l'icona, codesign dà all'app una firma ad hoc (manca un certificato da sviluppatore, quindi
# Gatekeeper chiede una volta prima del primo avvio), ditto scrive lo zip senza rompere la firma.
set -euo pipefail

version=${1:?uso: build-app.sh <versione> [binario] [cartella di uscita]}
binary=${2:-target/release/renamebot}
out=${3:-dist}

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../.." && pwd)
mkdir -p "$out"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$work/RenameBot.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$binary" "$app/Contents/MacOS/renamebot"
sed "s/@VERSION@/$version/g" "$here/Info.plist" >"$app/Contents/Info.plist"

# Tutte le misure che il Mac chiede, dal disegno a 1024 px che ha già i margini di Apple attorno alla tessera.
iconset="$work/renamebot.iconset"
mkdir "$iconset"
for s in 16 32 128 256 512; do
    sips -z "$s" "$s" "$root/assets/icon-macos-1024.png" --out "$iconset/icon_${s}x${s}.png" >/dev/null
    sips -z $((s * 2)) $((s * 2)) "$root/assets/icon-macos-1024.png" --out "$iconset/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/renamebot.icns"

codesign --force --sign - "$app"
ditto -c -k --keepParent "$app" "$out/RenameBot-$version-macos-arm64.zip"
echo "$out/RenameBot-$version-macos-arm64.zip"
