#!/usr/bin/env bash
# wayland-drop.sh <program> <app id> <drop x> <drop y> [files...]: opens the program in a real Wayland session without a
# screen (sway), drags two files onto it from a GTK window, as from a file manager, and photographs each step in shots/.
set -euo pipefail
bin="$1"; app="$2"; x="$3"; y="$4"; shift 4
here="$(cd "$(dirname "$0")" && pwd)"
out="$PWD/shots"; mkdir -p "$out"
export XDG_RUNTIME_DIR="$(mktemp -d)"; chmod 700 "$XDG_RUNTIME_DIR"
cat > /tmp/sway.conf <<CONF
output HEADLESS-1 resolution 1500x860 position 0 0
xwayland disable
for_window [app_id="$app"] floating enable, border csd, move absolute position 0 0
for_window [app_id="drag-source"] floating enable, border none, resize set 200 200, move absolute position 1260 100
CONF
unset DISPLAY WAYLAND_DISPLAY
WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDERER=pixman dbus-run-session sway -c /tmp/sway.conf > "$out/sway.txt" 2>&1 &
sleep 3
export WAYLAND_DISPLAY="$(cd "$XDG_RUNTIME_DIR" && ls -d wayland-? | head -1)"
export SWAYSOCK="$(ls "$XDG_RUNTIME_DIR"/sway-ipc.*.sock)"
# wayvnc gives the session a pointer, moved by vncdo.
wayvnc 127.0.0.1 5900 > "$out/vnc.txt" 2>&1 &
sleep 1
RUST_LOG=info "$bin" "$@" > "$out/wayland-log.txt" 2>&1 &
sleep 12
GDK_BACKEND=wayland python3 "$here/drag-source.py" > "$out/source.txt" 2>&1 &
sleep 4
swaymsg -t get_tree | grep -E '"(app_id|name)"|"rect"' -A0 > "$out/tree.txt" || true
grim "$out/wayland-before.png"
# One gesture in one go: a vncdo that ends takes its pointer away, and the drag with it.
vncdo -s 127.0.0.1::5900 move 1360 200 pause 0.5 mousedown 1 pause 0.3 move 1340 210 pause 0.2 move 1200 260 pause 0.2 \
    move 1000 300 pause 0.2 move $((x + 60)) $((y + 20)) pause 0.3 move "$x" "$y" pause 0.3 move $((x + 5)) $((y + 5)) \
    pause 6 mouseup 1 pause 2 move $((x + 9)) $((y + 9)) pause 1 &
gesture=$!
for _ in $(seq 1 40); do grep -q asked "$out/source.txt" && break; sleep 0.25; done
sleep 3
grim "$out/wayland-over.png"
wait $gesture || true
sleep 2
grim "$out/wayland-after.png"
pgrep -x "$(basename "$bin")"
