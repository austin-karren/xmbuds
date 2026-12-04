# m1-spike

Goal: answer the six open questions in `docs/PLAN.md` before any code depends
on the transport. Each answer goes to `knowledge/` with its evidence.

Tasks, in order: `01-mdr-read-probe.md`, then `02-le-audio-test.md`.

Constraints for both:
- No changes under `/etc`, `~/.config/wireplumber`, or the shokupan repo.
- Any write to the buds is read back before and after.
- Stop and report on the first unexpected state; do not improvise a fix.

## Status

Not started.
