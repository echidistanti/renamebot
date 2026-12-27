#!/usr/bin/env bash
# Impacchetta una build release di RenameBot come AppImage: RenameBot-<versione>-x86_64.AppImage, con accanto il suo
# .zsync.
#
#   packaging/linux/build-appimage.sh <versione> [binario] [cartella di uscita]
#
# Il binario è target/release/renamebot e la cartella di uscita dist/, se non si dice altro. Lo usano la CI e la
# release, così l'AppImage provata a ogni modifica è fatta come quella che si pubblica.
#
# L'AppImage porta con sé le informazioni di aggiornamento ("gh-releases-zsync": le release GitHub di questo repository
# e il file .zsync con i checksum dei blocchi), così Gear Lever, AppImageUpdate e simili vedono una release più nuova e
# scaricano solo ciò che è cambiato. Il .zsync va allegato alla release insieme all'AppImage; per scriverlo serve il
# pacchetto zsync.
set -euo pipefail

version=${1:?uso: build-appimage.sh <versione> [binario] [cartella di uscita]}
binary=${2:-target/release/renamebot}
out=${3:-dist}

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../.." && pwd)
command -v zsyncmake >/dev/null || { echo "manca zsyncmake (pacchetto zsync)" >&2; exit 1; }
mkdir -p "$out"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$work/AppDir"
install -Dm755 "$binary" "$app/usr/bin/renamebot"
sed "s/^Type=Application$/Type=Application\nX-AppImage-Version=$version/" "$here/renamebot.desktop" >"$app/renamebot.desktop"
cp "$root/assets/icon-256.png" "$app/renamebot.png"
ln -s usr/bin/renamebot "$app/AppRun"

curl -fsSL --retry 3 -o "$work/appimagetool" \
    https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
chmod +x "$work/appimagetool"

# appimagetool scrive il .zsync nella cartella in cui gira.
name="RenameBot-$version-x86_64.AppImage"
cd "$out"
ARCH=x86_64 "$work/appimagetool" --appimage-extract-and-run \
    -u "gh-releases-zsync|echidistanti|renamebot|latest|RenameBot-*-x86_64.AppImage.zsync" "$app" "$name"
test -f "$name.zsync"
echo "$PWD/$name"
