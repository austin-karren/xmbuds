# 01 Read-only MDR probe

Changes nothing on the system or the buds. Owner's go not needed for reads;
log every command run.

## Do

- Port the minimum of `libmdr` (mos9527/SonyHeadphonesClient, MIT) to read over
  RFCOMM from the connected WF-1000XM6: identity, firmware, battery (main,
  left, right, case), noise mode, Speak-to-Chat, connection mode, active codec,
  and the paired-device list.
- Record which reads succeed, and what the buds return for `connection_mode`
  and multipoint.
- Check whether the RFCOMM channel is free while Sony's Android app runs, and
  what happens to the app when the probe holds it.
- Add the ported source to `NOTICE.md`.

## Done when

`knowledge/xm6-mdr-reads.md` exists with the evidence, and answers questions
5 and 6 from `docs/PLAN.md`.

## Status

Open.
