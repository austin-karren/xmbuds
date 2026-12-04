# 0004: The app owns the daemon; libmdr is a port source

Status: accepted, 2026-12-04 (the owner said so in chat).

## Context

`libmdr` (mos9527/SonyHeadphonesClient) implements the Sony MDR v2 protocol.
`sony-headphones-linux` wraps it in a Linux daemon.

## Decision

`xmbudsd` is this project's own daemon. It does not link, bundle or spawn
`libmdr` or `sony-headphones-linux` at runtime. `libmdr` is a port source:
the pieces we need are ported into `crates/proto` in Rust, each with a comment
naming the source file and commit and an entry in `NOTICE.md`.

## Consequences

- No C++ toolchain or submodule in the build.
- We carry the protocol code and its tests ourselves, against `xmbuds-fake`.
- Upstream fixes are ported by hand, with attribution.
