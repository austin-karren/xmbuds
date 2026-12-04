# 0003: Feature scope

Status: proposed, 2026-12-04.

## Context

Sony's app offers far more than the owner wants on the desktop. The owner
wants a subset. Pods is the UX reference, but the XM6's features differ from
AirPods'.

## Decision

The panel offers four things:

1. **Battery**: left, right and case.
2. **Listening modes**, exactly three: Noise Canceling, Ambient Sound and Off
   (not Pods' list). Ambient Sound has two controls only: Auto, or a level
   slider from 1 to 20 (like the Adaptive slider in Pods). Both are in scope
   for m3 with read-back, and shown only when the device reports them. Focus on
   voice (voice passthrough) and the other Ambient sub-options stay in Sony's
   app and are out of scope.
3. **Speak-to-Chat**.
4. **Connection mode**, with the rule below.

Anything else in Sony's app (equalizer, 360 Reality Audio, button remapping,
and so on) is out of scope until an ADR adds it. The multipoint device switcher
is out of scope because the mobile app handles it.

### Connection mode: the user switches, never the app

*Amended by ADR-0006: the prompt below becomes a switch the user presses in the
app. It is still never automatic, and Classic stays fully supported.*

On Linux the buds fall back to Classic ("Priority on stable connection" or
sound quality with AAC). The panel shows the current mode and the codec in
use, and when the buds are on Classic and LE Audio is available it **suggests once**
that the user switch, with a control to do it (ADR-0006).

The app never switches the mode on its own. An automatic switch re-pairs or
drops the link and causes edge cases on the owner's primary call device. The
control tells the user what will happen (the buds may drop and reconnect) and
asks first; the user presses it (ADR-0006), or follows instructions for Sony's
app if the buds refuse the write.

Whether the buds accept a connection-mode write over MDR is open (`docs/PLAN.md`
question 5). If they do not, the control is instructions only.

## Consequences

- m2 reads battery, listening mode, Speak-to-Chat and connection mode. m3
  writes listening mode, Speak-to-Chat and, if allowed, connection mode, each
  with read-back.
- The codec display is part of the connection mode readout.
- There is no multipoint device switcher in any milestone.
