# Plan

The product is **XMBuds** (after Sony's WF-1000XM naming); the crates, commands
and directory are lowercase `xmbuds`.

## Goal

A Linux daemon plus desktop frontends for Sony Sound Connect earbuds, starting
with the WF-1000XM6, that matches the user experience and app design of
[superultrainc/pods](https://github.com/superultrainc/pods) (Superwhisper's
AirPods app). Desktop-agnostic: Omarchy, GNOME Shell, KDE Plasma, and a tray
icon for everything else. LE Audio is the premier experience. Classic modes
are supported.

The feature set is a subset of Sony's app (ADR-0003): battery, the XM6's
listening modes, Speak-to-Chat, and connection mode (the user switches in the app, never the app on its own;
ADR-0006). Dictation never enters call mode (ADR-0002).

UI reference: Pods' Omarchy panel,
[`docs/screenshots/omarchy-dictating.png`](https://github.com/superultrainc/pods/blob/661ebdd/docs/screenshots/omarchy-dictating.png)
in superultrainc/pods, styled with the Omarchy theme so it follows theme changes.

The owner's three pain points, which every milestone should move:

1. **Multipoint.** A dictation app holding the buds' mic kept them in HFP, so
   the phone could not take them. Separately, picking LE Audio on the phone
   falls back to "Priority on stable connection", probably because this machine
   holds them on Classic with AAC.
2. **Dictation.** On Classic, the mic needs HFP, which costs a start-up delay,
   call-quality playback, and a fragile A2DP→HFP switch (see
   `knowledge/xm6-hfp-switch-failures.md`).
3. **The phone app.** Battery, listening modes, Speak-to-Chat and connection
   mode should live in the desktop bar, not only on Android.

## Shape (copied from Pods on purpose)

| Pods | Here |
|---|---|
| `crates/proto`: AirPods wire format, no I/O | `crates/proto`: Sony MDR v2 wire format, no I/O |
| `crates/core`: state and policy as pure machines | `crates/core`: same |
| `crates/daemon`: `podsd` + `pods` CLI | `crates/daemon`: `xmbudsd` + `xmbuds` CLI |
| `crates/fake`: simulated AirPods | `crates/fake`: simulated XM6 |
| `crates/mic`, `aac`, `opus`: Apple's mic uplink | none: the mic is BlueZ/PipeWire's (LE Audio BAP, or HFP on Classic) |
| `status.json`, D-Bus `com.superwhisper.Pods1`, socket protocol | `$XDG_STATE_HOME/xmbuds/status.json`, a D-Bus API, a socket |
| Omarchy panel, GNOME extension, Plasma widget, SNI tray | same four, under `frontends/` |
| Install script, Omarchy package, hardened user unit | same |

Design rules taken from Pods' `knowledge/plugin-design-decisions.md`:

- The panel does not duplicate stock panels. Volume, output device and per-app
  mixer stay with `omarchy.audio`; connect, disconnect and pairing stay with
  `omarchy.bluetooth`. The panel owns device features only.
- No polling. Frontends watch `status.json`; the daemon writes it atomically,
  drops unchanged states, and removes it on exit.
- Optimistic UI with a settle hold: a click moves the control at once; incoming
  reads cannot overwrite a pending field until the device reports it.
- Capability-gated: a control appears only when the device reports it.

## Where we differ from Pods, and why

- **The mic** (ADR-0002). AirPods expose a private uplink (AACP/DoAP) so Pods
  never uses HFP. Sony has no known equivalent. The XM6's escape from HFP is
  LE Audio (BAP/LC3), which BlueZ and PipeWire carry, not this daemon.
  Dictation without call mode is part of the target UX. HFP switching
  (milestone 4) is only a fallback.
- **Connection mode** (ADR-0003). The panel shows the mode (LE Audio, Priority
  on sound quality, Priority on stable connection) and the codec actually in
  use, read from PipeWire, so a silent fallback (sound quality but AAC) is
  visible. When the buds are on Classic it suggests once that the user switch to
  LE Audio and never switches on its own (ADR-0006).
- **First-run setup** (ADR-0006). Pods needs no system change. We need BlueZ's
  LE Audio switched on, so the app does it on first run through one
  polkit-guarded helper, after a read-only capability check, and disables the
  LE Audio option with a reason when the hardware cannot. Classic is never
  enforced away.
- **Pairing** (ADR-0007). Pods leaves pairing to `omarchy.bluetooth`
  (`plugin-design-decisions.md` @661ebdd). The XM6 in LE mode advertises two
  same-named identities the stock menu cannot pair, so the app pairs and
  forgets the buds itself, on the user's press, from the frontend (never the
  daemon). Classic needs none of it; the LE option greys until LE is ready.
- **App-menu entry and setup window** (ADR-0007). Pods @661ebdd ships no
  `.desktop` file. We need one on every desktop (Omarchy, KDE, GNOME, SNI tray), opening
  one standalone setup window and relaunching the app into its home (top bar on
  Omarchy, the tray elsewhere): without paired buds, or after the user closes the
  tray item, no bar or tray entry exists to get back in. The Omarchy bar icon
  shows onboarding only while BlueZ holds no bonded XM6, in either mode (a live test).
- **Listening modes.** The XM6's list, from the device, not Pods' list.
- **Scope** (ADR-0003). A subset of Sony's app. Anything else needs an ADR.
- **The daemon** (ADR-0004). Ours; `libmdr` is a port source only.
- **Control link sharing.** Sony's phone app uses the same RFCOMM control
  channel. The daemon needs a sharing policy (on-demand like
  `VyomJain6904/sony-headphones-linux`, or held), decided after the spike.

## Milestones

GitHub issues are the task source; each milestone is a GitHub milestone
(`docs/tasks/README.md`).

- **m0 groundwork**: done when the pack exists, a fleet can start, and the
  scope ADRs are merged.
- **m1 spike**: answer the open questions before any real code. The LE Audio
  test (user-run, touches pairing) and the MDR read-only probe.
- **m2 readonly**: `proto`, `core`, `fake`, `xmbudsd`, `xmbuds status|watch`,
  `status.json`, Omarchy panel, all read-only.
- **m3 controls** (also ADR-0006: first-run LE Audio setup, then the switcher): writes with read-back, per ADR-0003: listening modes (Noise
  Canceling, Ambient Sound, Off) with Ambient Sound's Auto or level 1 to 20
  (only when the device reports them), Speak-to-Chat, connection mode (if the device allows it;
  otherwise a prompt only). First-run LE Audio setup (capability check,
  `main.conf` helper, setup state in `status.json`) before the connection-mode
  switcher, which is a state machine that expects the buds to drop and reconnect.
  LE onboarding and pairing (ADR-0007): guided LE-on step, app-driven pairing of
  the LE identity, forget, re-entry, and an app-menu entry.
  Codec display. No multipoint switcher (the mobile app handles it).
- **m4 dictation**: only if LE Audio fails or is not adopted. HFP switching
  around dictation, replacing the forked WirePlumber script in
  `~/shokupan` (shokupan ADR-0045).
- **m5 desktops**: GNOME extension, Plasma widget, SNI tray, packaging.

m1 decides the shape of m3 and m4. Do not start m2 code that depends on the
transport until m1's answers are in `knowledge/`.

## Open questions (m1 answers these)

1. Does the Intel AX210 (`8087:0032`, `ibt-0041-0041`) set up LE Audio CIS
   with the XM6? (The MediaTek MT7925 advertised it and failed at HCI LE Set
   CIG Parameters.)
2. With the XM6 in LE Audio mode, does MDR over Classic RFCOMM still work, or
   does control move to GATT only? (mos9527 issue #44 says GATT is not yet
   implemented anywhere.)
3. Does multipoint survive LE Audio, and must the phone also be on LE Audio?
4. With both hosts on LE Audio, does the phone keep LE Audio or still fall back?
5. Does the WF-1000XM6 report `connection_mode` as writable over MDR? (The
   WH-1000XM6 reports it `false`.) **Open:** MDR has no writable flag; the
   buds read it and offer three modes. Only an m3 write with read-back, on the
   owner's go, answers it (`knowledge/xm6-mdr-reads.md`).
6. Does holding the MDR RFCOMM channel block Sony's Android app? What sharing
   policy works? **Settled by owner ruling (2026-12-04):** the buds take one
   control client at a time; whichever connects second may lose, and the
   README says to keep one open. The daemon holds the link and never fights
   for it. Android coexistence was not tested (see ADR-0005,
   `docs/adr/0005-control-link-policy.md`).

## References (read, port with attribution, never vendor blindly)

- superultrainc/pods @ `661ebdd`: UX and architecture reference (MIT).
- mos9527/SonyHeadphonesClient @ `40f6d29`: `libmdr`, the MDR v2 protocol
  library, with a WF-1000XM6 support page (MIT).
- VyomJain6904/sony-headphones-linux @ `f6144b3`: a Linux daemon + Omarchy
  widget over `libmdr`; issue #2 holds a WH-1000XM6 test matrix (MIT).
