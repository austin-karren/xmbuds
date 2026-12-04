#!/usr/bin/env bash
# Renders the panel in a window for one fixture and, with a second argument, screenshots it.
#   preview/run.sh fixtures/nc.json [out.png]
# Reads only the fixture and the theme under ~/.local/state/omarchy. Installs nothing, opens no
# Bluetooth, and does not touch the live bar. Needs Quickshell and, for a screenshot, grim and jq.
# The daemon check is faked: XMBUDS_PREVIEW_DAEMON=active (default) or inactive (a stale file).
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
fixture=$(realpath "$1"); out=${2:-}
run=$(mktemp -d)
trap 'kill "${pid:-}" 2>/dev/null || true; rm -rf "$run"' EXIT
mkdir -p "$run/state/xmbuds" "$run/cfg/preview"
cp "$fixture" "$run/state/xmbuds/status.json"
# Quickshell resolves `qs.` imports inside its config folder, so the shell kit is copied in.
cp -r "${OMARCHY_PATH:-/usr/share/omarchy}/shell/Commons" "${OMARCHY_PATH:-/usr/share/omarchy}/shell/Ui" "$run/cfg/"
cp "$here"/*.qml "$here"/*.js "$run/cfg/"
cp "$here/preview/shell.qml" "$run/cfg/shell.qml"
sed -i 's#import "../"##' "$run/cfg/shell.qml"
XMBUDS_PREVIEW_DAEMON="${XMBUDS_PREVIEW_DAEMON:-active}" XDG_STATE_HOME="$run/state" qs --no-color -p "$run/cfg" >"$run/log" 2>&1 &
pid=$!
if [[ -z $out ]]; then wait "$pid"; exit; fi
for _ in $(seq 40); do
  geo=$(hyprctl clients -j | jq -r '.[]|select(.title=="xmbuds-preview")|"\(.at[0]),\(.at[1]) \(.size[0])x\(.size[1])"' || true)
  [[ -n $geo ]] && break; sleep 0.25
done
[[ -n ${geo:-} ]] || { cat "$run/log" >&2; echo "no window" >&2; exit 1; }
addr=$(hyprctl clients -j | jq -r '.[]|select(.title=="xmbuds-preview")|.address')
# Float and size the preview window; it is the preview's own window, no other client is touched.
hyprctl dispatch "hl.dsp.window.float({ action = 'enable', window = 'address:$addr' })" >/dev/null
hyprctl dispatch "hl.dsp.window.resize({ x = 420, y = 900, window = 'address:$addr' })" >/dev/null
# The theme loads after start; the preview logs its content height once it has.
for _ in $(seq 40); do h=$(grep -o 'content-height [0-9]*' "$run/log" | cut -d' ' -f2 || true); [[ -n $h ]] && break; sleep 0.25; done
hyprctl dispatch "hl.dsp.window.resize({ x = 420, y = ${h:-640}, window = 'address:$addr' })" >/dev/null
sleep 1.5
geo=$(hyprctl clients -j | jq -r '.[]|select(.title=="xmbuds-preview")|"\(.at[0]),\(.at[1]) \(.size[0])x\(.size[1])"')
grim -g "$geo" "$out"
# A shot that is not the size asked for means the resize had not landed.
[[ $geo == *" 420x${h:-640}" ]] || { echo "window is $geo, wanted 420x${h:-640}" >&2; exit 1; }
