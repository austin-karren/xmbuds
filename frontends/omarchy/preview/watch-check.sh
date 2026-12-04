#!/usr/bin/env bash
# Proves the panel follows status.json with no polling: swap, remove and re-create the file under
# a throwaway XDG_STATE_HOME and read what the Service reports. Reads fixtures only; no device.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
run=$(mktemp -d)
trap 'kill "${pid:-}" 2>/dev/null || true; rm -rf "$run"' EXIT
mkdir -p "$run/state/xmbuds" "$run/cfg"
sd="${OMARCHY_PATH:-/usr/share/omarchy}/shell"
cp -r "$sd/Commons" "$sd/Ui" "$run/cfg/"
cp "$here"/*.qml "$here"/*.js "$run/cfg/"; cp "$here/preview/shell.qml" "$run/cfg/shell.qml"
sed -i 's#import "../"##' "$run/cfg/shell.qml"
state="$run/state/xmbuds/status.json"
publish() { cp "$here/fixtures/$1.json" "$state.new" && mv -f "$state.new" "$state"; }
# Waits until the log holds at least $2 lines holding $1, for at most 10 s.
await() { for _ in $(seq 50); do [[ $(grep -c -F -- "$1" "$run/log") -ge ${2:-1} ]] && return 0; sleep 0.2; done; echo "FAIL: fewer than ${2:-1} lines holding $1" >&2; cat "$run/log" >&2; exit 1; }
publish nc
XDG_STATE_HOME="$run/state" qs --no-color -p "$run/cfg" >"$run/log" 2>&1 &
pid=$!
await '"connected":true,"mode":"noise_canceling"'
publish ambient-12;       await '"mode":"ambient"'
publish in-use-by-other;  await '"inUse":true'
rm -- "$state";           await '"reachable":false}'
publish nc;               await '"reachable":true,"connected":true,"mode":"noise_canceling","inUse":false}' 2
grep -h 'watch ' "$run/log" | sed 's/^.*qml: //'
echo "PASS: the Service followed swap, removal and re-creation by watch alone"
