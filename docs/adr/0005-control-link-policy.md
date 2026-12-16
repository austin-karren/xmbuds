# 0005: Control link policy

Status: proposed, 2026-12-04 (owner ruling in chat; awaiting owner read of this ADR).

See ADR-0007: pairing and forgetting the buds are the frontend's, on the user's
press; this ADR's control-link policy is unchanged.

## Context

The buds take one MDR control client at a time. Two probes on this host:
the second got `EBUSY` while the first held RFCOMM channel 9
(`knowledge/xm6-mdr-reads.md`, question 6). Whether Sony's Android app and
this machine can hold the link together was not tested. The owner skipped that
step: "if connecting here kills the app connection that's fine, or the other
way around. Just put in the readme to only keep one open at a time."

## Decision

- `xmbudsd` holds the MDR link while the buds are connected. Live battery and
  mode updates need it.
- A second client gets busy. When the daemon cannot open the link, it reports
  "in use by another app" and retries on the next reconnect.
- The daemon never fights for the link: no steal, no kill, no tight retry loop.
- The README tells users to keep only one control client open at a time
  (XMBuds or Sony Sound Connect).

## Consequences

- If the phone app takes the link first, XMBuds shows "in use by another app"
  until the app lets go and the buds reconnect.
- If XMBuds holds it first, Sound Connect may fail to connect or lose its
  connection. The README is the only mitigation.
- This replaces the on-demand open-read-close policy in
  `knowledge/xm6-mdr-reads.md`. Android coexistence stays untested; if a later
  test shows both can share, revisit this ADR.
