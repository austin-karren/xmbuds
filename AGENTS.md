# Working agreements

Read `docs/PLAN.md` first. Decisions are in `docs/adr/`; facts observed on a
running machine are in `knowledge/`; tasks are GitHub issues (see `docs/tasks/README.md`).

## The reference is Pods

When a UX or architecture question comes up, check how
[superultrainc/pods](https://github.com/superultrainc/pods) does it first and
follow it unless the hardware forces a difference. Record each difference in
`docs/PLAN.md` § "Where we differ from Pods".

## Never touch the system audio stack

This app does not write WirePlumber or PipeWire config and never calls
`SetCardProfile` as a side effect. It edits `/etc/bluetooth/main.conf` only
through the first-run LE Audio setup of ADR-0006: one polkit-guarded helper,
two keys, a backup, an undo and a read-back, on the user's press. The machine's
audio config is meant to drift back to stock Omarchy. Anything else that would
need a system change is a decision for the owner, written as an ADR, not code.

## Hardware is the owner's

The WF-1000XM6 is the owner's primary call device. Any step that unpairs,
re-pairs, switches LE Audio on or off, or writes a device setting must be
reversible, read back the device state before and after, and run only on the
owner's explicit go. Reads are fine. The app itself pairs and forgets the buds
only on the user's press in onboarding (ADR-0007), never from the daemon, a
test or CI.

## Every write is read back

The XM6 can accept an MDR write and not apply it (seen on the WH-1000XM6 in
VyomJain6904/sony-headphones-linux#2). A write is done only when a re-read
shows the new value.

## Ported code keeps its attribution

Protocol code ported from `libmdr` or Pods keeps a comment naming the source
file and commit, and `NOTICE.md` lists every source.

## Checks

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
`cargo test`. Tests run against `xmbuds-fake`, never real hardware.
