# 02 LE Audio test

**Owner's go required.** It touches the pairing of the owner's primary call
device. Do not start until `le-audio-plan.md` exists, the owner has read it, and
said go.

## Do first

Write `le-audio-plan.md` in this directory, with a way back at every step. It
must cover: recording the starting state (codec, connection mode, pairing list,
BlueZ and WirePlumber state); what the owner does on the phone and in Sony's
app; the BlueZ `Experimental` setting and the `lc3` entry in
`zz-shokupan-bluetooth-headset.conf`, both of which are system changes the
owner makes, not the app; and the exact undo.

## Then

Answer questions 1 to 4 from `docs/PLAN.md`. Add a short ADR choosing the
transport (LE Audio first, Classic only, or both).

## Done when

`knowledge/xm6-le-audio.md` exists with the evidence and the ADR is written.

## Status

Blocked on the plan and the owner's go.
