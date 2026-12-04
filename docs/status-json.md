# status.json

The contract between `xmbudsd` and every frontend (Omarchy, GNOME, Plasma, the
CLI). A frontend reads this file and nothing else. It never talks to the buds.

Status: **draft 1**, schema_version 1. The orchestrator is told when it is
stable. Shape follows Pods' status file (`knowledge/pods-status-schema.md` in
superultrainc/pods @ `661ebdd`): one object, replaced whole, removed at stop.

## Where and how it is written

- Path: `$XDG_STATE_HOME/xmbuds/status.json`, falling back to
  `$HOME/.local/state/xmbuds/status.json` when `XDG_STATE_HOME` is unset, empty
  or not absolute.
- The daemon writes one line of compact JSON (keys sorted alphabetically,
  trailing newline) to a temporary file in the same directory and renames it
  over `status.json`. A reader never sees a half-written file.
- It writes an initial snapshot at start. A new state equal to the last one
  triggers no write (Pods' rule), so a file's mtime is not a heartbeat.
- It **removes the file on exit** (SIGTERM, SIGINT, normal stop). An absent file
  means the daemon is not running. A crash (SIGKILL, power loss) leaves a stale
  file that still says `connected: true`. The file carries no pid or
  timestamp, so a frontend **must treat it as unknown** unless the daemon is
  up (`systemctl --user is-active xmbudsd`), as Pods' panel does. The unit's
  `Restart=on-failure` starts a new daemon, which replaces the stale file at
  once.
- The file is created late. A frontend started before the daemon watches the
  directory and picks the file up when it appears.
- Created with mode `0600` in a `0700` directory.
- `xmbuds status` prints the same object, pretty or compact. `xmbuds watch`
  prints one compact line each time the file changes.

## The object

All keys are always present. Missing knowledge is `null` (scalars and
objects) or `available: false` (battery members), never an omitted key, so a
frontend needs no per-key fallback. New keys may be added without bumping
`schema_version`; a reader ignores keys it does not know. A change that would
break a reader (a renamed key, a changed type) bumps `schema_version`.

| Key | Type | Meaning |
|---|---|---|
| `schema_version` | int | `1` |
| `connected` | bool | the daemon holds the control link to the buds is up and the first reads finished. `false` while connecting, when the buds are away, or when the transport cannot open |
| `model` | string \| null | `"WF-1000XM6"` from the device; `null` until read |
| `firmware` | string \| null | e.g. `"2.0.5"`; `null` until read |
| `battery` | object | see below, always present |
| `listening_mode` | `"noise_canceling"` \| `"ambient"` \| `"off"` \| `null` | ADR-0003's three modes. `null` when unknown |
| `ambient_level` | `"auto"` \| int `1..=20` \| `null` | the Ambient Sound setting the buds hold, whatever the current mode is. Only meaningful while `listening_mode` is `"ambient"` |
| `speak_to_chat` | bool \| null | `true` = on |
| `connection` | object \| null | see below. `null` until read |
| `capabilities` | object | see below, always present |
| `in_use_by_other` | bool \| null | another client holds the control link, so the daemon could not open it (ADR-0005). `null` when unknown |

### `battery`

```json
"battery": {
  "case":  {"available": true,  "charging": false, "level": 48},
  "left":  {"available": true,  "charging": false, "level": 85},
  "right": {"available": true,  "charging": false, "level": 84}
}
```

Each member is `{available, charging, level}`. `level` is a percentage `0..=100`.
When `available` is `false`, `level` is `0` and `charging` is `false` and a
frontend must read the member as unknown (a level of 0 alone is not an empty
battery). The members are always `left`, `right`, `case`.

### `connection`

```json
"connection": {"codec": "AAC", "mode": "connection_quality"}
```

- `mode`: the buds' Bluetooth connection priority.
  `"sound_quality"`, `"connection_quality"` (Sony's "stable connection") or
  `"low_latency_beta"`; `"unknown"` for a value this version does not name.
- `codec`: the codec in use as the buds report it: `"SBC"`, `"AAC"`, `"LDAC"`,
  `"aptX"`, `"aptX HD"`, `"LC3"`, `"unsettled"` (no stream yet), `"other"`, or
  `"unknown"`. `"LC3"` is how a frontend tells that LE Audio is carrying the
  stream (ADR-0002); `"AAC"` or `"SBC"` means a silent fallback to Classic.
- The daemon reports; it never switches (ADR-0003: prompt, never switch).

### `capabilities`

A control appears only when its capability is listed. A frontend hides a
control whose capability is `false`, and hides all controls when `connected`
is `false`.

```json
"capabilities": {
  "ambient_level": {"max": 20, "min": 1},
  "battery_case": true,
  "battery_left_right": true,
  "connection_mode": true,
  "connection_modes": ["sound_quality", "connection_quality", "low_latency_beta"],
  "listening_mode": true,
  "speak_to_chat": true
}
```

| Key | Type | Meaning |
|---|---|---|
| `battery_left_right` | bool | left and right levels are reported |
| `battery_case` | bool | the case level is reported |
| `listening_mode` | bool | Noise Canceling / Ambient / Off are reported |
| `ambient_level` | `{min, max}` \| null | the Ambient level range the buds offer (1 to 20 on the XM6); `null` when not offered |
| `speak_to_chat` | bool | Speak-to-Chat is reported |
| `connection_mode` | bool | the connection mode is reported |
| `connection_modes` | string[] | the modes the buds offer, same names as `connection.mode`; empty when unknown |

In this version nothing is writable: m2 is read-only, so a `true` means
"shown", not "can be set". m3 adds writable flags in a new key without bumping
the version.

### `in_use_by_other`

`true` when the daemon could not take the control link because another client
holds it (the connect got `EBUSY`; ADR-0005). A frontend shows "in use by
another app" and no controls. The daemon does not fight for the link and
retries on the next reconnect. `false` while the daemon holds the link.
`null` when the buds are not connected at all or the daemon has not tried yet.

With `in_use_by_other: true`, `connected` is `false` (no control link), and
every other field is as in the not-connected example except
`in_use_by_other`.

## Examples

Connected, as the XM6 read on 2026-12-04 (`knowledge/xm6-mdr-reads.log`):

```json
{"ambient_level":"auto","battery":{"case":{"available":true,"charging":false,"level":48},"left":{"available":true,"charging":false,"level":85},"right":{"available":true,"charging":false,"level":84}},"capabilities":{"ambient_level":{"max":20,"min":1},"battery_case":true,"battery_left_right":true,"connection_mode":true,"connection_modes":["sound_quality","connection_quality","low_latency_beta"],"listening_mode":true,"speak_to_chat":true},"connected":true,"connection":{"codec":"AAC","mode":"connection_quality"},"firmware":"2.0.5","in_use_by_other":false,"listening_mode":"ambient","model":"WF-1000XM6","schema_version":1,"speak_to_chat":false}
```

Not connected (daemon running, buds away):

```json
{"ambient_level":null,"battery":{"case":{"available":false,"charging":false,"level":0},"left":{"available":false,"charging":false,"level":0},"right":{"available":false,"charging":false,"level":0}},"capabilities":{"ambient_level":null,"battery_case":false,"battery_left_right":false,"connection_mode":false,"connection_modes":[],"listening_mode":false,"speak_to_chat":false},"connected":false,"connection":null,"firmware":null,"in_use_by_other":null,"listening_mode":null,"model":null,"schema_version":1,"speak_to_chat":null}
```

Both are checked by golden tests in `crates/core` against the fake device.
