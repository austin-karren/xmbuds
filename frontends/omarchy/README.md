# XMBuds Omarchy panel

The `xmbuds.panel` bar widget for the Omarchy shell. It shows what `xmbudsd` writes to
`$XDG_STATE_HOME/xmbuds/status.json` (`~/.local/state/xmbuds/status.json` when unset). The contract is
[`docs/status-json.md`](../../docs/status-json.md).

**Read-only in m2.** The panel watches the file and draws it. It never polls, never talks to the
earbuds or Bluetooth, runs no `xmbuds` command, and no row takes a click. Controls arrive in m3.

## Sections (Pods' order and style)

1. Header: model and connection state (`Connected`, `Not connected`, `In use by another app`,
   `Daemon not running`).
2. Battery: left, right, case, with `Charging`. A level at or below 20 percent and not charging draws
   in the theme's urgent colour. `available: false` is a dash, never 0 percent.
3. Listening mode: Noise Canceling, Ambient Sound, Off (ADR-0003). Ambient Sound shows `Auto` or the
   level, on a track scaled by the device's own `capabilities.ambient_level` range.
4. Speak-to-Chat, as a switch that shows state only.
5. Connection: the mode and the codec in use. When the codec is a Classic one (AAC, SBC, ...) a
   **Switch to LE Audio** hint explains how to switch in Sony's app. It is text. Nothing switches
   (ADR-0003).

The file is trusted only while `systemctl --user is-active xmbudsd` succeeds (docs/status-json.md: a
crash leaves a stale file that still says connected). Otherwise the panel shows "Daemon not running" and
no controls. The check runs at start and on each file change, never on a timer. The preview fakes it with
`XMBUDS_PREVIEW_DAEMON=inactive`; `fixtures/nc.json` is the stale file.

A section shows only when `capabilities` lists it, and the controls hide while `connected` is `false`.
With `in_use_by_other` set (ADR-0005) the header says so and a line explains it.

## Files

| File | What |
|---|---|
| `manifest.json` | The Omarchy plugin manifest (`barWidget`, id `xmbuds.panel`). |
| `Panel.qml` | The bar mark, tooltip, panel and shell IPC target `xmbuds` (`open`, `close`, `toggle`, `refresh`, `status`). |
| `PanelBody.qml` | The sections. Also what the preview draws. |
| `Service.qml` | Watches and reads `status.json`. No setters. |
| `Model.js` | Parses the document and holds every label. Plain JS, tested in node. |
| `*Row.qml` (the switch is the shell's own `ToggleSwitch`), `BudsIcon.qml`, `Palette.js` | Row types, the mark and the theme inks. |
| `fixtures/` | Sample `status.json` files. `tests/make-fixtures.js` writes them. |
| `preview/` | Renders the panel in a window for a screenshot. Installs nothing. |

## Check it

```bash
node --test frontends/omarchy/tests/            # parser and labels, no Quickshell
frontends/omarchy/preview/run.sh frontends/omarchy/fixtures/nc.json /tmp/nc.png
frontends/omarchy/preview/watch-check.sh        # swap, remove and re-create the file
```

`preview/run.sh` copies the shell kit and this folder into a temporary Quickshell config, points
`XDG_STATE_HOME` at a temporary directory holding the fixture, floats its own window and screenshots it
with `grim`. It reads the live Omarchy theme and nothing else of the machine. It needs a running
Hyprland session.

## Install (not done by this PR)

Not installed anywhere yet. Packaging is m5. The Pods route is a link at
`~/.config/omarchy/plugins/xmbuds.panel` to this folder (or `/usr/share/xmbuds/plugin`), then
`omarchy bar` to place the widget. That touches the live bar, so it waits for the owner's go.

## Where this differs from Pods

- The mark is a plain earbud pair, drawn in QML. Pods draws Apple's own outlines.
- No Contrast.js: inks come straight from the theme (`Palette.js`). Revisit if a theme reads badly.
- No keyboard cursor, no scrolling, no phrase rotation: nothing to act on yet.
