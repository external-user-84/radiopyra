#!/usr/bin/env bash
# Checks on X11 that menus open in windows of their own instead of being cut
# off at the edge of the program's window (third_party/i-slint-backend-winit).
#
#   xvfb-run -a -s "-screen 0 1280x900x24" packaging/linux/test-menus.sh target/debug/radiopyra
#
# Needs xdotool, openbox, xwininfo (x11-utils), libxkbcommon-x11 and python3;
# import (ImageMagick) for the optional folder of screenshots. Nothing is
# downloaded: the test profile sends all traffic to a closed local port.
set -euo pipefail
exe=$(realpath "$1")
shots=${2:-}
tmp=$(mktemp -d)
export RADIOPYRA_DATA="$tmp/data" LANG=C.UTF-8
unset WAYLAND_DISPLAY
mkdir -p "$RADIOPYRA_DATA"
python3 - "$RADIOPYRA_DATA/piwnica.pyra" <<'PY'
import sqlite3, sys
c = sqlite3.connect(sys.argv[1])
c.execute("CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL)")
c.executemany("INSERT INTO settings VALUES (?, ?)", {
    "initialized": "1", "autoplay": "0", "check_updates": "0", "check_app_updates": "0",
    "language": "pl", "proxy_on": "1", "proxy_host": "127.0.0.1", "proxy_port": "9",
}.items())
c.commit()
PY

openbox >/dev/null 2>&1 &
sleep 1
"$exe" --new-instance 2>"$tmp/err" &
app=$!
finish() {
    code=$?
    if [ $code -ne 0 ]; then echo "--- program output"; tail -20 "$tmp/err"; fi
    kill $app 2>/dev/null || true
    kill %1 2>/dev/null || true
    rm -rf "$tmp"
    exit $code
}
trap finish EXIT

main=
for _ in $(seq 60); do
    main=$(xdotool search --onlyvisible --name '^RadioPyra$' 2>/dev/null | head -1) && [ -n "$main" ] && break
    sleep 0.5
done
[ -n "$main" ] || { echo "FAILED: the program's window did not appear"; exit 1; }
sleep 1

# menu windows as "id x y width height", the newest last
menus() {
    local id
    for id in $(xdotool search --onlyvisible --pid $app 2>/dev/null | sort -n); do
        [ "$id" = "$main" ] && continue
        xwininfo -id "$id" | awk -v id="$id" '
            /Absolute upper-left X/ {x=$NF} /Absolute upper-left Y/ {y=$NF}
            /Width:/ {w=$NF} /Height:/ {h=$NF} /Override Redirect State: yes/ {o=1}
            END {if (o && w > 20 && h > 20) print id, x, y, w, h}'
    done
}
count() { menus | wc -l; }
fail() { echo "FAILED: $1"; echo "menus now:"; menus; exit 1; }
expect() { # number of menus, what happened
    local i
    for i in $(seq 20); do [ "$(count)" = "$1" ] && { echo "ok: $2 ($1)"; return; }; sleep 0.1; done
    fail "$2: expected $1 menu windows, found $(count)"
}
shot() { [ -z "$shots" ] || { mkdir -p "$shots"; import -window root "$shots/$1.png"; }; }
# position and size of the contents of the program's window
place() {
    read -r MX MY MWIDTH MHEIGHT < <(xwininfo -id "$main" | awk '
        /Absolute upper-left X/ {x=$NF} /Absolute upper-left Y/ {y=$NF}
        /Width:/ {w=$NF} /Height:/ {h=$NF} END {print x, y, w, h}')
}
focus() { timeout 5 xdotool windowfocus --sync "$1" || true; }
right_click() { xdotool mousemove --window "$main" 400 60 click 3; sleep 0.6; }
keys() { for k in "$@"; do xdotool key "$k"; sleep 0.08; done; }

xdotool windowmove "$main" 200 60; sleep 0.5
focus "$main"
place
right_click
expect 1 "right click opens the menu"
read -r _ x y w h < <(menus)
echo "window $MX,$MY ${MWIDTH}x$MHEIGHT, menu $x,$y ${w}x$h"
[ "$h" -gt "$MHEIGHT" ] || fail "the menu is no taller than the window"
[ $((x + w)) -gt $((MX + MWIDTH)) ] || fail "the menu ends inside the window"
[ $((x - MX)) -ge 398 ] && [ $((x - MX)) -le 402 ] || fail "the menu is not at the pointer"
keys Down Down Down Down Down Down Down Down Right
expect 2 "arrow keys open a submenu"
read -r _ sx sy sw sh < <(menus | awk -v x="$x" '$2 != x')
echo "submenu $sx,$sy ${sw}x$sh"
[ $((sx - x - w)) -ge -2 ] && [ $((sx - x - w)) -le 2 ] || fail "the submenu is not beside the menu"
shot submenu
keys Left; expect 1 "Left closes the submenu"
keys Escape; expect 0 "Escape closes the menu"

right_click; expect 1 "open again"
xdotool mousemove --window "$main" 60 150 click 1
expect 0 "a click in the window closes the menu"

right_click; expect 1 "open again"
# (the heights are shares of the menu: 7th and 8th of its 17 entries)
xdotool mousemove $((x + 90)) $((y + h * 255 / 572)); sleep 1
expect 2 "resting on an entry opens its submenu"
xdotool mousemove $((x + 90)) $((y + h * 214 / 572)) click 1; sleep 0.5
expect 0 "a click on an entry closes the menus"
timeout 10 xdotool search --sync --onlyvisible --name '^Historia utwor' >/dev/null || fail "the entry did nothing"
songs=$(xdotool search --onlyvisible --name '^Historia utwor' | head -1)
echo "ok: the entry opened its window"

focus "$main"; right_click; expect 1 "open again"
focus "$songs"
expect 0 "the menu closes when another window gets the focus"

# at the lower right corner everything has to stay on the screen
read -r sw sh < <(xdotool getdisplaygeometry)
xdotool windowmove "$main" $((sw - 500)) $((sh - 380)); sleep 0.5
focus "$main"; right_click; expect 1 "open in the corner"
keys Down Down Down Down Down Down Down Down Right
expect 2 "submenu in the corner"
menus | while read -r _ x y w h; do
    echo "corner menu $x,$y ${w}x$h on ${sw}x$sh"
    [ "$x" -ge 0 ] && [ "$y" -ge 0 ] && [ $((x + w)) -le "$sw" ] && [ $((y + h)) -le "$sh" ] || exit 1
done || fail "a menu leaves the screen"
shot corner
keys Escape Escape; expect 0 "closed"
kill -0 $app || fail "the program ended"
echo "all menu checks passed"
