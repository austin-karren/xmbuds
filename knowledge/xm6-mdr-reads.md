---
type: observation
title: WF-1000XM6 MDR v2 reads over Classic RFCOMM (read-only probe)
description: Which MDR GET requests the WF-1000XM6 answers, what it returns for battery, listening mode, Speak-to-Chat, connection mode and codec, and how the RFCOMM channel behaves with two clients
verified:
  - by: xmbuds-probe (crates/daemon/src/bin/probe.rs) against the owner's WF-1000XM6, Classic, HFP profile active
    at: 2026-12-04T13:04-07:00 and 13:10-07:00
---

# Setup

Raw log: `knowledge/xm6-mdr-reads.log` (run 5 and the two-client check; MACs and
other devices' names redacted). Every row in the Reads table is a line there.

- Host: Intel AX210, BlueZ 5.87, PipeWire 1.6.9. Buds `58:18:62:xx:xx:xx`
  connected on Classic, card profile `headset-head-unit`, BlueZ battery 84%.
- Only reads were sent. The probe sends only the entries in
  `xmbuds_proto::READS`, and a test (`no_set_opcode_in_reads`) fails if any
  of them uses an opcode outside an allow-list of GET opcodes. The generic
  frame packer is crate-private.
- No root needed: the SDP lookup (L2CAP PSM 1) and the RFCOMM connect both ran
  as the user.
- Commands, in order, all from the worktree:
  `cargo build -p xmbuds-daemon --bin xmbuds-probe`, then
  `./target/debug/xmbuds-probe 58:18:62:xx:xx:xx` (runs 1 to 5), and
  `./target/debug/xmbuds-probe 58:18:62:xx:xx:xx --hold 30` with a second
  plain run 5 s later (the two-client check).
- Note: at about 12:41 the owner switched the buds to LE Audio from his
  phone while testing, and they dropped. A `--hold` run started then is
  not used as evidence. All evidence below is from 13:04 on, after the buds
  were back on Classic and the connection was re-checked.

# Transport

- The vendor UUID `956c7b26-d49a-4ba8-b03f-b17d393cb6e2` that BlueZ lists is
  libmdr's `MDR_SERVICE_UUID_V2`. SDP maps it to **RFCOMM channel 9**
  (descriptor bytes `19 00 03 08 09`).
- Framing, checksum, escaping and the ACK sequence rule are as in libmdr. Every
  request got an ACK, including those with no data reply.
- On connect, before any request, the buds push two frames: a table-2
  `0x39` frame holding the paired-device list, and a table-1 `0xF5 10 01 xx`
  frame.

# Reads

| Read (opcode, inquired type) | Reply | Meaning |
|---|---|---|
| protocol info `00 00` | `01 00 03 00 30 33 00 00` | protocol version 0x03003033; table 1 and 2 both enabled (`00` = ENABLE) |
| device info, model `04 01` | `WF-1000XM6` | identity |
| device info, firmware `04 02` | `2.0.5` | firmware |
| device info, series/color `04 03` | series `0x30`, color `0x01` | |
| capability info `02 00` | unique id = the buds' MAC as text | |
| support functions, tables 1 and 2 `06 00` | 49 and 17 entries | see below |
| battery `22 00` | 84%, not charging | single value; matches the right bud |
| left/right battery `22 01` | left 85%, right 84% | |
| case battery `22 02` | 48% | |
| left/right with threshold `22 09` | `55 00 54 00 64 64` | thresholds 100/100 |
| case with threshold `22 0A` | `30 00 1E` | threshold 30 |
| battery with threshold `22 08` | ACK, no reply | not supported |
| codec `12 02` | `02` | **AAC** |
| NC/ASM capability `60 19` | normal: 1..=20 step 1; voice: 1..=20 step 1 | **ambient level range is 1 to 20, step 1** |
| NC/ASM param `66 19` (the XM6's type) | `01 01 01 00 14 01 00` | **Ambient Sound, Auto**; level 20; voice off; noise-adaptive sensitivity standard |
| NC/ASM param `66 17` | all zeros | not this model's type; ignore |
| NC/ASM param `66 22` | ACK, no reply | not supported |
| NC/AMB toggle `66 30` | `02` | button cycles NC/ASM |
| connection mode `E6 05` (Classic/LE Audio variant) | `01` | **Priority on stable connection** |
| connection mode `E6 02`, `E6 00` | `01` | same value under the older types |
| connection mode capability `E0 05` | `03 00 01 02` | modes offered: sound quality, stable connection, low latency (beta) |
| upscaling (DSEE) `E6 01` | `00` | |
| BGM mode `E6 03` | ACK, no reply | not supported |
| Speak-to-Chat `F6 0C` | `01 01` | **off** by libmdr's enum (0 = on, 1 = off); the owner can confirm against the phone app |
| Speak-to-Chat ext `FA 0C` | `00 01` | |
| pause when removed `F6 01` | `00` | out of scope (ADR-0003); not interpreted |
| LE Audio status `42 00` | `00 02 02` | layout not decoded yet |
| LE Audio status `42 0C` (classic-only vs LE+classic) | `00` | |
| LE Audio status `42 02` | ACK, no reply | |
| pairing management status `32 00`, `32 02` (table 2) | `00 00` | |
| paired devices `36 02` (table 2, with class of device) | 7 devices | see below |
| source switch `36 01`, music hand-over `36 03` | `01`, `01` | |

The listening mode maps onto ADR-0003's three modes like this: total effect
`00` is **Off**; effect `01` with mode `00` is **Noise Canceling**; effect
`01` with mode `01` is **Ambient Sound**, where auto `01` is **Auto** and
otherwise the level byte (1 to 20) is the slider.

Support functions of interest (table 1, by libmdr's names):
`MODE_NC_ASM_..._NOISE_ADAPTATION` (0x6D), `SMART_TALKING_MODE_TYPE2` (0xFC),
`CONNECTION_MODE_CLASSIC_AUDIO_LE_AUDIO` (0xE7), `CODEC_INDICATOR` (0x12),
`LEFT_RIGHT_BATTERY_LEVEL_INDICATOR` (0x21 absent; `LR_BATTERY_LEVEL_WITH_THRESHOLD`
0x29 present), `CRADLE_BATTERY_LEVEL_WITH_THRESHOLD` (0x2A),
`TWS_SUPPORTS_A2DP_LEA_UNI_LEA_BROAD_WITH_CTKD` (0x40). Table 2 includes
`PAIRING_DEVICE_MANAGEMENT_WITH_BLUETOOTH_CLASS_OF_DEVICE_CLASSIC_LE` (0x33),
`LE_AUDIO_CONNECTION_STATE_NOTIFICATION` (0x60) and `GET_IDENTITY_RESOLVING_KEY` (0x63).
`LE_AUDIO_CONNECTION_MODE` (0x62) is **not** advertised.

## Multipoint and paired devices

The buds hold 7 pairings. The per-device status byte is 2 for this machine,
1 for the owner's phone and 0 for the other five. libmdr names the field
`connectedStatus` and does not document the values, so the reading "2 = this
host, 1 = another connected host" is **inferred**, not confirmed. If right,
the buds had two hosts connected, which would mean multipoint is on. The
source-switch read returns `01`. Names and MACs of the owner's other devices
are left out of this public file.

# Answers

## Question 5: is `connection_mode` writable over MDR?

**Not settled by reads.** MDR v2 has no "writable" flag for connection mode.
The capability read (`E0 05`) lists three modes the buds offer, and the
support list includes `CONNECTION_MODE_CLASSIC_AUDIO_LE_AUDIO`. That is the
condition libmdr uses to offer the setter. The WH-1000XM6 "false" in the
references is libmdr's own guess at a UI flag, not a device field. Whether a
write is applied can only be shown by a write plus read-back. That is an m3
step that needs the owner's go (AGENTS.md: writes can be accepted and not
applied). LE Audio itself is not one of the three listed modes. LE Audio vs
Classic is a separate setting (`LEA 0x0C` reads `00`).

## Question 6: does holding the channel block another client?

**On this machine, yes. One RFCOMM client at a time.** With one probe holding
channel 9 (`--hold 30`), a second probe's connect failed at once with
`EBUSY` ("Device or resource busy"). Once the first exited, a new connect
succeeded. This tested two clients on the same host. It does not show what
**Sony's Android app** on the phone (a different host, its own baseband link)
sees while this machine holds the channel. That needs the owner's phone (issue
#2 step 3).

Policy: ADR-0005 supersedes the on-demand idea. The daemon holds the link
while the buds are connected, and a second client gets `EBUSY` and reports
"in use by another app". Android coexistence stays untested.

# Not observed

- LE Audio mode: everything above is on Classic.
- Unsolicited notifications on a state change while held: the 30 s hold saw
  none, and nothing changed on the buds during it. ADR-0005's "live updates
  need the held link" is therefore **not yet observed**. Check it when the buds
  may be touched: hold the link, change the listening mode on the buds, and see
  whether a frame is pushed.
