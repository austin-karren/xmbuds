# 0002: Dictation without call mode

Status: proposed, 2026-12-04.

## Context

The target UX is Pods': dictation starts fast, and the buds never switch into
call mode to do it. Pods gets this from a private AirPods mic uplink. Sony has
no known equivalent.

On Classic Bluetooth the XM6's mic exists only in HFP. Using it means an
A2DP→HFP profile switch: a start-up delay, call-quality playback, and a switch
that fails often (`knowledge/xm6-hfp-switch-failures.md`). It also holds the
buds in HFP, which blocked the phone under multipoint.

## Decision

Dictation without call mode is part of the target UX and is carried by
**LE Audio (BAP/LC3)**. BlueZ and PipeWire carry the audio, with a bidirectional
stream and no profile switch. This daemon does not touch the audio path.

HFP switching (m4) is only a fallback, built if LE Audio fails or is not
adopted. It is not the default design and no milestone before m4 depends on it.

Whether LE Audio works on this machine is open until the m1 LE Audio test
answers it (`docs/PLAN.md` questions 1 to 4). If it does not, this ADR is
revisited, not worked around in code.

## Consequences

- The daemon gains no mic code. Recording is the dictation app's job, through
  PipeWire.
- The panel shows the active connection mode and codec, so a silent fallback
  to Classic is visible (see ADR-0003).
- Per `AGENTS.md`, nothing here edits WirePlumber or PipeWire config. The app
  enables BlueZ LE Audio (`Experimental`, ISO `KernelExperimental` in
  `main.conf`) itself on first run, through one privileged path (ADR-0006,
  which amends this ADR). Anything else LE Audio needs from the system (an
  `lc3` entry in WirePlumber) is still the owner's change, written as an ADR.
