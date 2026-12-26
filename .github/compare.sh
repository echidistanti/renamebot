#!/usr/bin/env bash
# Temporaneo: le stesse schermate, con gli stessi clic, per la finestra di prima (egui) e per quella nuova (GPUI).
# compare.sh <programma> <cartella delle immagini> <old|new>
set -uo pipefail
bin="$1"; out="$2"; kind="$3"
conf="$HOME/.local/share/RenameBot"
mkdir -p "$out" "$conf"
# La finestra nuova ha attorno 20 px d'ombra; quella di prima parte dall'angolo dello schermo.
off=0; [ "$kind" = new ] && off=20
W=1180; H=760
Xvfb :99 -screen 0 1700x1000x24 -nolisten tcp &
export DISPLAY=:99 LIBGL_ALWAYS_SOFTWARE=1
sleep 2
if [ "$kind" = new ]; then
    dbus-launch xfwm4 --compositor=on --vblank=off > "$out/wm.txt" 2>&1 &
    sleep 3
fi
win=
pos() { xdotool mousemove $(($1 + off)) $(($2 + off)); }
shot() { import -window root -crop "${W}x${H}+$off+$off" +repage "$out/$1.png"; }
# Il puntatore in un punto vuoto dell'anteprima, così niente resta evidenziato.
calm() { pos 700 $((H - 100)); sleep "${1:-1}"; }
click() { pos "$1" "$2"; sleep 0.3; xdotool click "${3:-1}"; sleep 0.6; }
ctrl() { xdotool keydown ctrl sleep 0.1 key "$1" sleep 0.1 keyup ctrl; sleep 0.5; }
typing() { ctrl a; xdotool type --delay 30 "$1"; sleep 0.5; }
size() {
    W=$1; H=$2
    xdotool windowsize "$win" $((W + 2 * off)) $((H + 2 * off)); sleep 1
    [ "$kind" = new ] && xdotool windowmove "$win" 0 0
    sleep 1
}
# $1: impostazioni in JSON; poi i file da aprire.
open_app() {
    pkill -x renamebot && sleep 1
    printf '%s\n' "$1" > "$conf/config.json"; shift
    W=1180; H=760
    RUST_LOG=warn "$bin" "$@" >> "$out/log.txt" 2>&1 &
    sleep "${wait:-8}"
    pgrep -x renamebot > /dev/null || { echo "RenameBot non è partito" >&2; tail -20 "$out/log.txt"; exit 1; }
    win=$(xdotool search --name '^RenameBot$' | tail -1)
    [ "$kind" = new ] && xdotool windowmove "$win" 0 0
    xdotool windowfocus "$win"; sleep 1
}

en='"ui_lang":"en","meta_lang":"en"'
films=/tmp/films; rm -rf "$films"
mkdir -p "$films/Movies/Il Sorpasso (1962)"
touch "$films/Movies/Il Sorpasso (1962)/Il Sorpasso (1962).mkv"
names=(Blade.Runner.1982.Final.Cut.mkv Il.Sorpasso.1962.ITA.mkv "Solaris (1972).mkv" Solaris.1972.mkv
    Stalker.1979.1080p.mkv Stalker.1979.mkv "documentary no info.mp4" Twin.Peaks.S02E07.mkv)
for f in "${names[@]}"; do touch "$films/$f"; done
paths=("${names[@]/#/$films/}")
rm -f "$conf/history.json"

# Elenco vuoto, nelle due lingue, alla misura minima e in grande.
open_app "{$en,\"online\":false}"
calm; shot empty
size 960 620; calm; shot empty-min
size 1600 900; calm; shot empty-big
open_app '{"online":false}'
calm; shot empty-it

# Film senza dati online.
open_app "{$en,\"online\":false}" "${paths[@]}"
calm; shot films
click 285 388; xdotool type --delay 30 "Mine"; calm; shot saveas
xdotool key Escape; sleep 0.5
click 155 388; sleep 0.5; shot preset-open; xdotool key Escape; sleep 0.5
click 190 532; sleep 0.5; shot dest-open; xdotool key Escape; sleep 0.5
pos 160 62; sleep 1.5; shot tip
click 700 17 3; shot title-menu; xdotool key Escape; sleep 0.5
click 130 282; calm; shot mask
click 130 338; typing '{n}.{y'; calm; shot mask-error
open_app "{$en,\"online\":false}" "${paths[@]}"
click 130 426; calm; shot formats
size 1180 960; click 130 640; calm; shot placeholders
pos 200 600; xdotool click 5 click 5 click 5 click 5; calm; shot placeholders-end
open_app "{$en,\"online\":false}" "${paths[@]}"
click 1123 62; calm; shot options
click 900 172; sleep 0.5; shot options-lang; xdotool key Escape; sleep 0.5
[ "$kind" = new ] && { click 900 332 3; sleep 0.5; shot secret-menu; xdotool key Escape; sleep 0.5; shot secret-menu-closed; }
open_app "{$en,\"online\":false}" "${paths[@]}"
click 1090 561; click 657 270; typing "Grizzly Man"; click 532 310; typing "2005"; calm; shot edit
click 657 270 3; sleep 0.5; shot field-menu; xdotool key Escape Escape; sleep 0.5
click 1090 561; click 532 310; typing "20x5"; calm; shot edit-error
typing "2005"; click 827 562; calm; shot edited
click 1090 561; calm; shot edit-again; xdotool key Escape; sleep 0.5
click 1123 124; calm; shot clear; xdotool key Escape; sleep 0.5
size 960 620; calm; shot films-min
click 903 62; calm; shot options-min; xdotool key Escape; sleep 0.5
size 1600 900; calm; shot films-big
size 1180 760
click 138 124; calm; shot subs
click 200 733; sleep 0.5; shot subs-lang; xdotool key Escape; sleep 0.5
# I sottotitoli senza chiave: ogni riga dice l'errore, e l'avviso sta sopra la barra.
open_app "{$en,\"online\":false,\"sub_lang\":\"it\"}" "${paths[@]}"
click 138 124; click 985 733; sleep 5; calm; shot subs-rows
# Rinomina e annulla.
open_app "{$en,\"online\":false}" "${paths[@]}"
click 587 187; calm; shot preview
click 587 187; click 1096 733; sleep 1; calm; shot done
pos 100 733; sleep 1.5; shot tip-undo
click 100 733; sleep 1; calm; shot undone
ctrl plus; ctrl plus; calm; shot zoom
ctrl plus; calm; shot zoom-narrow
ctrl 0; calm; shot zoom-reset
# Cartella di destinazione, preset proprio, italiano.
open_app '{"online":false,"dest":"/srv/media/library/films and series/new arrivals","recent_dests":["/srv/media/library/films and series/new arrivals","/mnt/nas"],"presets":[{"name":"Mio","episode":"{n} {sxe}","movie":"{n}"}],"fmt_episode":"{n} {sxe}","fmt_movie":"{n}","action":"Copy"}' "${paths[@]}"
calm; shot dest-it
click 190 532; sleep 0.5; shot dest-open-it; xdotool key Escape
# Serie, con i titoli degli episodi da TVmaze.
series=/tmp/series; mkdir -p "$series"
for f in Breaking.Bad.S05E14.Ozymandias.1080p.mkv Breaking.Bad.S05E16.1080p.mkv \
    The.Wire.S03E05.720p.HDTV.mkv The.Wire.S03E06.720p.HDTV.mkv \
    Twin.Peaks.S02E07.1080p.WEB-DL.mkv Twin.Peaks.S02E08.1080p.WEB-DL.mkv twin.peaks.s02e09.720p.mkv; do
    touch "$series/$f"
done
wait=25 open_app "{$en,\"online\":true}" "$series"/*
calm; shot online
click 180 268; sleep 0.5; shot cand-open; xdotool key Escape; sleep 0.5
click 349 349; click 137 349; typing "Twin Peaks The Return"; calm; shot query
xdotool key Escape; sleep 0.5
click 300 188; sleep 0.2; shot searching
pkill -x renamebot
exit 0
