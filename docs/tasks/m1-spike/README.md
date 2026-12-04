# m1-spike

Goal: answer the six open questions in `docs/PLAN.md` before any code depends
on the transport. Write each answer to `knowledge/` with the evidence.

Two parts, in order.

## 1. Read-only MDR probe (no system change, no pairing change)

Owner's go not needed for reads; still log every command run.

- Port the minimum of `libmdr` to read: identity, firmware, battery (main,
  left, right, case), noise mode, Speak-to-Chat, connection mode, codec, and
  the paired-device list, over RFCOMM on the currently connected XM6.
- Record which reads succeed, and what the buds return for `connection_mode`
  and `multipoint` on this hardware.
- Confirm the RFCOMM channel is free while Sony's Android app is running, and
  what happens when we hold it.
- Output: `knowledge/xm6-mdr-reads.md`.

## 2. LE Audio test (owner's go required; touches pairing)

Needs a written plan with the way back, approved first. Do not start without
it.

- Preconditions: note the current codec and mode from `xmbuds` read-only output,
  note the current `connection_mode`, export the buds' pairing list, and
  record the current BlueZ and WirePlumber state.
- Steps are in `docs/tasks/m1-spike/le-audio-plan.md` (to be written, with the
  owner, before running).
- Answer questions 1 to 4 from `docs/PLAN.md`.
- Output: `knowledge/xm6-le-audio.md`, and an ADR choosing the transport.

## Constraints

- No changes under `/etc`, `~/.config/wireplumber`, or the shokupan repo.
- Any write to the buds is read back before and after.
- Stop and report on the first unexpected state; do not improvise a fix.
