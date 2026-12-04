---
type: observation
title: xmbudsd and xmbuds against the fake XM6 (no Bluetooth)
description: What the m2 daemon wrote to status.json for each fake scenario, and how the file behaves at start and stop
verified:
  - by: cargo build -p xmbuds-daemon --features fake, then ./target/debug/xmbudsd --fake <scenario> and ./target/debug/xmbuds status/watch, XDG_STATE_HOME=/tmp
    at: 2026-12-04
---

No real buds were contacted. `--fake` exists only in a build with `--features fake`; a default or release build rejects it and cannot link the simulator. The fake answers from `knowledge/xm6-mdr-reads.log`.

| `--fake` | `connected` | `connection.codec` | `in_use_by_other` |
|---|---|---|---|
| `connected` | true | AAC | false |
| `lc3` | true | LC3 | false |
| `busy` | false | none | true |
| `away` | false | none | null |

- The file is `0600` in a `0700` directory, one line, replaced by rename.
- `xmbuds status` with no daemon exits 1 and says the file is absent.
- `xmbuds watch` prints the current line, then each change, then
  `{"daemon":"stopped"}` once the file is removed.
- SIGTERM exits 0 and the file is gone.
- Not observed: the real buds. Whether they push frames while the link is held
  is still open (`knowledge/xm6-mdr-reads.md`, Not observed).
