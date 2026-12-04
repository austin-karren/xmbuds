# Handoff: start here

For the owner, the orchestrator and any dispatcher that picks this repo up.

## What this is

XMBuds: a Linux daemon plus desktop frontends for Sony WF-1000XM6 earbuds,
built the way Superwhisper's [Pods](https://github.com/superultrainc/pods)
is built for AirPods. Omarchy, GNOME and Plasma frontends over one daemon.
LE Audio is the premier experience; Classic modes are supported.

Read `docs/PLAN.md` in full before any spawn. It holds the goal, the Pods
mapping, where we differ and why, the milestones and six open questions.

## State

- `~/workspaces/xmbuds`: a Cargo workspace stub (`xmbuds-proto`, `-core`,
  `-daemon` with `xmbudsd` and `xmbuds`, `-fake`). Builds; `fmt`, `clippy` and
  `test` pass. All crates are empty placeholders.
- Local git repo, two commits, **no remote**.
- `docs/adr/0001`: Pods is the reference.
- `knowledge/xm6-hfp-switch-failures.md`: the observed Classic switching fault.
- Nothing is ported from the reference projects yet (`NOTICE.md`).

## Decisions the owner has made

- Name XMBuds (`xmbuds`, `xmbudsd`), location `~/workspaces/xmbuds`.
- LE Audio first, every mode supported, with the real codec shown per mode.
- Follow Pods for UX and architecture; desktop-agnostic.
- The app owns the daemon and the plugin; `libmdr` is a port source, not a
  runtime dependency. (Said in chat; not yet an ADR.)
- Keep the machine's audio config near stock Omarchy. The app never edits it.

## Still open (owner)

1. **GitHub remote.** Blocks the fleet; see "Before a fleet can start".
2. **Rust.** Assumed because Pods uses it; never confirmed.
3. **Scope.** Written as Sony Sound Connect earbuds, shown per capability, with
   the XM6 as the tested device. Not "any headphones".
4. **Sony's Android app.** May the daemon hold the control link while the app is
   in use? The spike measures it; the owner decides the policy.

## Before a fleet can start

`project-resolve.sh` matches the `origin` remote against
`~/.agents/projects.toml`, so a pack cannot exist before a remote does. The
steps are `docs/tasks/m0-groundwork/01-remote-and-pack.md`: create the remote,
add a registry row, run `pack-check.sh`, set `choices.md` to `tasks: markdown`,
`stage: none`, `comms: none`, `sync: none`, `board: none`, `lanes: none`.
Then `/skill:fleet` from `~/workspaces/xmbuds`.

## What the fleet does first

`docs/tasks/m1-spike/01-mdr-read-probe.md`. It is read-only and changes
nothing on the system or the buds.

`02-le-audio-test.md` is blocked on a written plan and the owner's go, because
it re-pairs the owner's primary call device. A dispatcher must not start it.

Do not start m2 code that depends on the transport until m1's answers are in
`knowledge/`. `m2` to `m5` are in the plan only; write them up as task files
when m1 lands.

## Rules that matter most (full list in `AGENTS.md`)

- No edits to WirePlumber, PipeWire or Bluetooth config, ever, from the app.
- Every device write is read back; the XM6 can accept a write and not apply it.
- Pairing, LE Audio and any device setting change run only on the owner's go.
- Ported code keeps its source and commit in a comment and in `NOTICE.md`.

## Useful context from the owner's machine

- Intel AX210 (`8087:0032`) replaced the MediaTek MT7925; BlueZ 5.87,
  PipeWire 1.6.9, WirePlumber 0.5.18, Omarchy 4.5.0. The shokupan repo (shokupan
  ADR-0045) holds the current audio workarounds that this project should
  eventually let the owner remove.
- The Hex dictation app is in use (`release_microphone_while_idle` true) as a
  stopgap; see the knowledge note for what that cost.
- The buds currently offer only AAC, SBC and SBC-XQ to this machine (no LDAC),
  consistent with Sony's "Priority on stable connection" mode. A guess, not
  confirmed.
