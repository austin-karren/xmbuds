# Handoff: start here

For the orchestrator and for any dispatcher that picks this repo up.

## What exists

- `~/workspaces/xmbuds`: a Cargo workspace stub, local git repo, no remote yet.
- `docs/PLAN.md`: the plan. Read it in full before any spawn.
- `docs/adr/0001-pods-is-the-reference.md`: the decision to follow Pods.
- `docs/tasks/`: m0 (this stub), m1 (the spike, owner's go needed for the LE
  Audio half). m2 to m5 are named in the plan, not yet written up.
- `knowledge/xm6-hfp-switch-failures.md`: the observed fault.
- `AGENTS.md`: rules. The two that matter most: no system-audio edits, and
  every device write is read back, and any pairing change needs the owner's go.

## Decisions already made by the owner

- Name: XMBuds (`xmbuds`, `xmbudsd`), chosen 2026-12-04 to say what it is for.
- Location: `~/workspaces/xmbuds`.
- LE Audio is the premier experience; all modes are supported.
- Follow Pods for UX and architecture; desktop-agnostic (Omarchy, GNOME, Plasma).
- The app owns the plugin and the daemon. No dependence on the Sony apps or
  on libmdr at runtime; libmdr is a port source only. (Owner's direction in
  chat; stated, not written as an ADR yet.)

## Decisions still open (owner)

1. Whether to create the GitHub remote.
2. Rust, as Pods uses. Not yet answered by the owner; the stub assumes it.
3. Scope: Sony Sound Connect headphones (shown per capability) with the XM6 as
   the tested device. Not "any headphones".
4. Whether `buds` may read the buds' state while Sony's Android app is in use.

## Next step

m1 part 1 (read-only MDR probe). It changes nothing on the system.
Part 2 (LE Audio test) waits for the owner's written go and its plan.

## Fleet start

Pack: `~/project-packs/xmbuds-pack` (not yet created; `pack-scaffold.sh` makes
it from the checkout once the remote exists, or by hand before that).
Suggested `choices.md`: `tasks: markdown`, `stage: none`, `comms: none`,
`sync: none`, `board: none`, `lanes: none`. The markdown task source reads
`docs/tasks/<milestone>/<NN>-<slug>.md`, which m0 and m1 already follow.
