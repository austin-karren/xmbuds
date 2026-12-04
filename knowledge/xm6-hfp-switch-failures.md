---
type: observation
title: WF-1000XM6 call-mode switch failures on the Intel AX210 (Linux, Framework Desktop)
description: The HFP switch on Classic fails under dictation, with kernel and WirePlumber signatures, and the self-heal limit gives up
verified:
  - by: journal and kernel logs on the owner's machine, 2026-11-30 to 2026-12-03, plus a live pw-record test
    at: 2026-12-04
---

# Observed

- Chip: Intel AX210, firmware `ibt-0041-0041.sfi`, 5.26. The MediaTek MT7925
  was replaced 2026-11-02.
- Buds: WF-1000XM6, on `bluez_card.58_18_62_xx_xx_xx`, on Classic with AAC for
  music and mSBC for the mic (LC3-SWB excluded by a drop-in in shokupan).
- Failures on 2026-11-30 (8), 12-01 (7), 12-02 (1), 12-03 (9) for
  `Failure in Bluetooth audio transport`. The kernel logs `SCO packet for unknown
  connection handle 257` at the same moments.
- Those days coincide with the owner's Hex change (`release_microphone_while_idle`
  true), which forces an HFP switch on every dictation. No failures before
  2026-11-30 in the logs we have (from 2026-11-29 19:39, after boot).
- Self-heal in shokupan's forked WirePlumber script gave up at 11:27:11 on
  12-03 ("Self-heal limit reached"), leaving the mic at digital silence.
- A live `pw-record` on the buds' source during the next check, with the profile
  switching to `headset-head-unit`, captured peak 23 and 52% zeros: switching
  works but the audio is weak. The fault is intermittent.

# Not established

- Whether the fault is in the firmware, in the Linux Bluetooth stack, or in the
  XM6's handling of the switch.
- Whether it happened before the logs' start.

# Related

- `docs/PLAN.md` § Goal, pain point 2.
- LE Audio would avoid the switch entirely. See GitHub issue #3 (LE Audio test plan).
