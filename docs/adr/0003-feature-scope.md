# 0003: Feature scope

Status: proposed, 2026-12-04.

## Context

Sony's app offers far more than the owner wants on the desktop. The owner
wants a subset. Pods is the UX reference, but the XM6's features differ from
AirPods'.

## Decision

The panel offers four things:

1. **Battery**: left, right and case.
2. **Listening modes**, as the XM6 offers them, not Pods' list. The capability
   list comes from the device; a mode the buds do not report is not shown.
   Ambient level and focus on voice are settings of the Ambient mode (like the
   Adaptive slider in Pods), in scope for m3 with read-back, and shown only
   when the device reports them.
3. **Speak-to-Chat**.
4. **Connection mode**, with the rule below.

Anything else in Sony's app (equalizer, 360 Reality Audio, button remapping,
and so on) is out of scope until an ADR adds it. The multipoint device switcher
is out of scope because the mobile app handles it.

### Connection mode: prompt, never switch

On Linux the buds fall back to Classic ("Priority on stable connection" or
sound quality with AAC). The panel shows the current mode and the codec in
use, and when the buds are on Classic and LE Audio is available it **prompts**
the user to switch.

The app never switches the mode on its own. An automatic switch re-pairs or
drops the link and causes edge cases on the owner's primary call device. A
prompt tells the user what will happen and how to do it (a button that asks
first, or instructions for Sony's app); the user acts.

Whether the buds accept a connection-mode write over MDR is open (`docs/PLAN.md`
question 5). If they do not, the prompt is instructions only.

## Consequences

- m2 reads battery, listening mode, Speak-to-Chat and connection mode. m3
  writes listening mode, Speak-to-Chat and, if allowed, connection mode, each
  with read-back.
- The codec display is part of the connection mode readout.
- There is no multipoint device switcher in any milestone.
