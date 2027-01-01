#!/usr/bin/env bash
# Rifà gli screenshot del README: RenameBot su un server X virtuale, con file finti, e clic e tasti dati da xdotool.
# Le coordinate valgono per la finestra della misura di partenza (1180×760) e per questa disposizione.
set -euo pipefail
bin="$PWD/target/release/renamebot"
out="$PWD/shots"
conf="$HOME/.local/share/RenameBot"
mkdir -p "$out" "$conf"

# Con un window manager che compone le finestre la cornice è quella di RenameBot, con attorno la sua ombra: 20 px, che
# qui si tolgono.
edge=20
Xvfb :99 -screen 0 1400x1000x24 -nolisten tcp &
export DISPLAY=:99 LIBGL_ALWAYS_SOFTWARE=1
sleep 2
dbus-launch xfwm4 --compositor=on --vblank=off &
sleep 3

# Prima di ogni scatto il puntatore va in un punto vuoto dell'anteprima, così niente resta evidenziato.
shot() {
    xdotool mousemove 720 680
    sleep "${2:-1.5}"
    import -window root -crop "1180x760+$edge+$edge" +repage "$out/$1.png"
}
click() { xdotool mousemove $(($1 + edge)) $(($2 + edge)) sleep 0.3 click 1; }
# Sostituisce il testo del campo che ha il fuoco.
typing() { ctrl a; xdotool type --delay 40 "$1"; }
# Ctrl tenuto a parte: con "key ctrl+a" i tasti arrivano tutti insieme e la finestra può non vederlo.
ctrl() { xdotool keydown ctrl sleep 0.2 key "$1" sleep 0.2 keyup ctrl; sleep 0.5; }
# $1: dati online (true o false); poi i file da aprire. Aspetto e colore in $look e $accent.
look=dark accent=teal
open_app() {
    pkill -x renamebot && sleep 1 || true
    printf '{"ui_lang":"en","meta_lang":"en","online":%s,"mode":"%s","accent":"%s"}\n' "$1" "$look" "$accent" > "$conf/config.json"
    shift
    "$bin" "$@" &
    sleep 25
    pgrep -x renamebot > /dev/null || { echo "RenameBot non è partito" >&2; exit 1; }
    xdotool search --sync --name '^RenameBot$' windowmove 0 0 windowfocus
    sleep 1
}

# Serie, con i titoli degli episodi da TVmaze.
series=/tmp/series
mkdir -p "$series"
for f in Breaking.Bad.S05E14.Ozymandias.1080p.mkv Breaking.Bad.S05E16.1080p.mkv \
    The.Wire.S03E05.720p.HDTV.mkv The.Wire.S03E06.720p.HDTV.mkv \
    Twin.Peaks.S02E07.1080p.WEB-DL.mkv Twin.Peaks.S02E08.1080p.WEB-DL.mkv twin.peaks.s02e09.720p.mkv; do
    touch "$series/$f"
done
open_app true "$series"/*
shot online
click 349 349 # la matita di Twin Peaks, nel riquadro del riconoscimento
click 137 349 # il campo del titolo
typing "Twin Peaks The Return"
shot query

# Film senza dati online: uno che esiste già, due nomi doppi, un file senza informazioni.
films=/tmp/films
mkdir -p "$films/Movies/Il Sorpasso (1962)"
touch "$films/Movies/Il Sorpasso (1962)/Il Sorpasso (1962).mkv"
names=(Blade.Runner.1982.Final.Cut.mkv Il.Sorpasso.1962.ITA.mkv "Solaris (1972).mkv" Solaris.1972.mkv
    Stalker.1979.1080p.mkv Stalker.1979.mkv "documentary no info.mp4" Twin.Peaks.S02E07.mkv)
for f in "${names[@]}"; do touch "$films/$f"; done
open_app false "${names[@]/#/$films/}"
ctrl comma # Options
shot options
xdotool key Escape
sleep 1
click 1090 561 # la matita della riga "documentary no info.mp4"
click 657 270
typing "Grizzly Man"
click 532 310
typing "2005"
shot edit
click 755 562 # Cancel
click 587 185 # "5 to review"
shot preview

# L'aspetto chiaro, con il colore di casa e con un altro.
look=light
open_app false "${names[@]/#/$films/}"
shot light
ctrl comma
shot light-options
accent=violet
open_app false "${names[@]/#/$films/}"
ctrl comma
shot light-violet
