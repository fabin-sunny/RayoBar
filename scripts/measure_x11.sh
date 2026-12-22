#!/usr/bin/env bash
# Run from the workspace in a Wayland desktop. Use a private rootful Xwayland
# so synthetic hotkeys never go to applications in the host X11 session.
set -eu
app=${1:-target/release/rayobar}
renderer=${2:-cpu}
case "$renderer" in cpu|gpu) ;; *) exit 2;; esac
test -x "$app"
tmp=$(mktemp -d)
Xwayland -displayfd 3 -geometry 1160x840 -nolisten tcp -noreset 3>"$tmp/display" >"$tmp/server.log" 2>&1 &
server=$!
cleanup(){
    if [[ -n "${resident:-}" ]];then kill "$resident" 2>/dev/null || true;fi
    kill "$server" 2>/dev/null || true
    rm -rf -- "$tmp"
}
trap cleanup EXIT
for i in {1..100};do [[ -s "$tmp/display" ]] && break; sleep .05;done
read -r number < "$tmp/display"
export DISPLAY=":$number" XDG_SESSION_TYPE=x11 XDG_CONFIG_HOME="$tmp/config" XDG_CACHE_HOME="$tmp/cache" XDG_DATA_HOME="$tmp/data" DBUS_SESSION_BUS_ADDRESS="unix:path=$tmp/missing"
unset WAYLAND_DISPLAY WAYLAND_SOCKET
export WINIT_X11_SCALE_FACTOR=1
mkdir -p "$XDG_CONFIG_HOME/rayobar" "$tmp/root"
printf '[general]\nhide_on_blur=false\nhotkey="Ctrl+Space"\nrenderer="%s"\n[search]\nroots=["%s/root"]\n' "$renderer" "$tmp" > "$XDG_CONFIG_HOME/rayobar/config.toml"
visible(){ xdotool search --onlyvisible --pid "$resident" --name RayoBar >/dev/null 2>&1; }
timing(){
    for i in {1..2500}; do
        if visible;then echo "$((($(date +%s%N)-begin)/1000000))";return 0;fi
        kill -0 "$resident"
    done
    return 1
}
begin=$(date +%s%N)
"$app" &
resident=$!
cold=$(timing)
echo "Cold map $cold ms"
sleep 1.5
xdotool key Escape
sleep .3
bash scripts/measure_idle_rss.sh "$resident"
for i in {1..25};do
    begin=$(date +%s%N)
    xdotool key --delay 0 ctrl+space
    timing >> "$tmp/times"
    sleep .08
    xdotool key Escape
    sleep .12
    if visible;then echo "Window failed to hide" >&2;exit 3;fi
done
sort -n "$tmp/times"|awk 'NR==13{print "Warm median",$1,"ms"}NR==24{print "Warm p95",$1,"ms"}'
# Wait for placement as well as mapping. The 1160 × 840 test desktop is
# private, so these assertions are independent of the host monitor layout.
expect_geometry(){
    local id geometry
    for i in {1..100}; do
        id=$(xdotool search --onlyvisible --pid "$resident" --name RayoBar 2>/dev/null | head -1)
        if [[ -n "$id" ]]; then
            geometry=$(xdotool getwindowgeometry --shell "$id" 2>/dev/null |
                awk -F= '{v[$1]=$2} END {print v["X"],v["Y"],v["WIDTH"],v["HEIGHT"]}')
            if [[ "$geometry" == "$1" && "$id" == "$(xdotool getwindowfocus 2>/dev/null)" ]]; then
                return 0
            fi
        fi
        sleep .05
    done
    echo "Expected focused window at $1, got ${geometry:-none}" >&2
    return 1
}
for key in ctrl+m ctrl+comma; do
    xdotool key ctrl+space
    expect_geometry '330 392 500 56'
    xdotool key "$key"
    expect_geometry '240 174 680 492'
    xdotool key Escape
    for i in {1..100}; do visible || break; sleep .05; done
    if visible; then echo 'Panel failed to hide' >&2;exit 4;fi
done
xdotool key ctrl+space
expect_geometry '330 392 500 56'
echo 'Shortcut reopened a centered, focused search bar after both panels.'
"$app" quit
wait "$resident"
resident=
