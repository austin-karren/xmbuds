# 01 Remote and pack

Needs the owner. Not a dispatcher task: the fleet cannot start until it is done,
because `project-resolve.sh` matches the `origin` remote against
`~/.agents/projects.toml`.

## Steps

1. Create the GitHub repo and add it as `origin` (owner's go; outward action).
2. Add a row to `~/.agents/projects.toml` (it links to
   `~/agent-config/projects.toml`, a tracked repo):
   `[xmbuds]`, `remote = "https://github.com/<owner>/xmbuds"`,
   `pack = "/home/austinkarren/project-packs/xmbuds-pack"`.
3. Run `~/.agents/skills/workflow/bin/pack-check.sh ~/workspaces/xmbuds`. It
   creates the pack files. Set `choices.md` to: `tasks: markdown`,
   `stage: none`, `comms: none`, `sync: none`, `board: none`, `lanes: none`.
4. Re-run `pack-check.sh` until it exits 0.

## Status

Open.
