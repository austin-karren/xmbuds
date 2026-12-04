# Notices

## Ported code

### libmdr (MIT)

Source: mos9527/SonyHeadphonesClient @ `40f6d29`, directory `libmdr/`.

| Our file | Ported from |
|---|---|
| `crates/proto/src/frame.rs` | `libmdr/src/Command.cpp`, `libmdr/include/mdr/Command.hpp` (markers, escaping, checksum, pack/unpack); `libmdr/src/Headphones.cpp` (ACK sequence rule) |
| `crates/proto/src/read.rs` | `libmdr/include/mdr/Generated/ProtocolV2T1.hpp`, `ProtocolV2T2.hpp` (opcodes, inquiry types, reply layouts); `libmdr/src/HeadphonesV2.cpp` (request order) |
| `crates/daemon/src/bin/probe.rs` | `libmdr/include/mdr-c/Base.h` (`MDR_SERVICE_UUID_V2`); `libmdr-bt/src/Linux/ConnectionLinux.cpp` (SDP lookup of the RFCOMM channel, idea only) |

The libmdr licence text is at `LICENSE` in that repository (MIT).

### superultrainc/pods (MIT)

Source: superultrainc/pods @ `661ebdd`.

| Our file | Ported from |
|---|---|
| `frontends/omarchy/Model.js` | `Model.js` (status parsing, size cap, battery and low-level helpers, label constants) |
| `frontends/omarchy/Service.qml` | `Service.qml` (watch plus `head` read, directory re-arm; every setter dropped) |
| `frontends/omarchy/Panel.qml`, `PanelBody.qml` | `Panel.qml` (section order, bar button, KeyboardPanel wiring) |
| `frontends/omarchy/BatteryRow.qml`, `ModeRow.qml`, `LevelRow.qml`, `SwitchRow.qml`, `ToggleMark.qml`, `ValueRow.qml` | `PodRow.qml`, `ModeRow.qml`, `SliderRow.qml`, `ToggleRow.qml`, `ValueRow.qml` (row layouts, made display-only) |
| `frontends/omarchy/BudsIcon.qml` | `AirPodsIcon.qml` (ink-box fitting, device-pixel rasterisation, detail dropped below a pixel threshold; the art is our own two-tone XM6 drawing with a one-tone bar variant, no Apple art) |
| `frontends/omarchy/manifest.json`, `preview/` | `manifest.json`; `tests/harness/` (the run-in-a-temporary-state-home idea) |

The Pods licence text is at `LICENSE` in that repository (MIT).

## Planned sources, all MIT

- superultrainc/pods, the architecture and frontend design.
- VyomJain6904/sony-headphones-linux, Omarchy widget patterns.

## m2 ports (superultrainc/pods @ `661ebdd`, MIT)

| Our file | Ported from |
|---|---|
| `crates/daemon/src/state_file.rs` | `crates/daemon/src/daemon/state_file.rs` (path rule, temp file plus atomic rename, drop equal states, retry a failed write, remove on exit) |
| `crates/core/src/status.rs` | `crates/core/src/status.rs` (one value to one line of sorted-key JSON; `schema_version`); source comment added |
| `packaging/systemd/xmbudsd.service` | `packaging/systemd/podsd.service` (the sandbox directives) |
| `crates/daemon/src/cli.rs`, `src/bin/xmbuds.rs` | `pods status` / `pods watch` behaviour |
