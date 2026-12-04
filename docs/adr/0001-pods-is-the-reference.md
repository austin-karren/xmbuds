# 0001: Pods is the reference for UX and architecture

Status: accepted, 2026-12-04.

## Context

Superwhisper's Pods (AirPods on Linux) ships one daemon with frontends for
Omarchy, GNOME Shell, KDE Plasma and a tray. It is MIT-licensed. The owner
wants the same experience for Sony earbuds, with LE Audio as the premier path
and every mode supported, and wants to own the code.

## Decision

Use Pods as the reference for UX, architecture, packaging and state-file
design. Differences are allowed only where the hardware forces them, and each
one is recorded in `docs/PLAN.md`.

Two Sony projects are references for the protocol layer only:
`libmdr` (mos9527) and `sony-headphones-linux` (VyomJain6904). Code is ported
with attribution in `NOTICE.md`, not depended on.

## Consequences

- The crate layout mirrors Pods: `proto`, `core`, `daemon`, `fake`.
- Every frontend reads `status.json`; none talks to the device.
- The daemon never edits the system audio stack (see `AGENTS.md`).
