# Impeccable in this project

A copy of the `impeccable` design skill (Apache 2.0, see LICENSE here), taken from
https://github.com/pbakaus/impeccable at commit ba1ff6f (2026-12-19). Only the skill
folder is copied: the upstream hooks that run its checker after every edit are left
out, so it runs only when asked.

Use it from Claude Code in this repo, for the glass panels in `apps/desktop/ui`:

    /impeccable critique the lab panels
    /impeccable audit apps/desktop/ui/src/glass

Its engine binary is downloaded on first use into `scripts/bin/` (ignored by git) and
checked against `scripts/engine-checksums.txt`. To update the skill, copy the
folder again from a newer commit and update the line above.
