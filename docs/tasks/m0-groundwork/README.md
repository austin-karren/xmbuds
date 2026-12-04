# m0-groundwork

Goal: the repo exists, builds, and a fleet can start on it.

Done when:
- `cargo build`, `cargo test` and `cargo clippy --all-targets -- -D warnings` pass.
- `docs/PLAN.md`, `AGENTS.md` and `NOTICE.md` are committed.
- The pack `~/project-packs/xmbuds-pack` passes `workflow/bin/pack-check.sh`.
- A GitHub remote exists (not created yet; needs the owner's go).

## Status

- [x] Cargo workspace stub: proto, core, daemon (`xmbudsd`, `xmbuds`), fake.
- [x] PLAN.md, AGENTS.md, NOTICE.md, README.md.
- [x] Local commit (`git log`).
- [ ] Pack (`xmbuds-pack`) with `choices.md`.
- [ ] Remote, owner's go.
