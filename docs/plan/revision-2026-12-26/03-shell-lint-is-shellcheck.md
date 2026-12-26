# Ticket: The shell lint is ShellCheck alone, run by a table of nuc.toml

## What to build

`scripts/check-shell.sh`, its self-test `scripts/test-check-shell.sh`, its table
`scripts/fixtures/check-shell.txt`, and the library `scripts/lib/host.sh` go. In their place, a
`[[check]]` of `nuc.toml` runs the pinned ShellCheck with `-x` over every shell script git
tracks: each `*.sh` file and the hooks under `.githooks/`, but their blob lists. The template's
ShellCheck table may stay and the new table cover the rest, or one table may cover all. The rules
`shell/bash-floor` and `shell/root` and the bans of `sed -i` and of a pipe into `grep -q` go with
the script. The proposed ADR OPS-toolchain-run-by-nuc-gate §4 decides this. The maintainer decided
it on 2026-12-26.

A script that ShellCheck newly reports, as one the old lint did not reach, is fixed in the same
change.

## Acceptance criteria

- [ ] Given the tree after the change, when `git ls-files scripts/` runs, then it lists none of
      `check-shell.sh`, `test-check-shell.sh`, `fixtures/check-shell.txt`, and `lib/host.sh`.
- [ ] Given a copy of the tree with a tracked script under `scripts/`, one under `.githooks/`, and
      one under `.agents/` that each hold a ShellCheck finding, when `nuc gate` runs, then it fails
      on all three, each by its file.
- [ ] Given a new tracked script anywhere in the tree, when `nuc gate` runs, then the lint reads it
      without a change to `nuc.toml`.
- [ ] Given the tree, when `git grep -n` runs for each removed path, then no file outside
      `docs/adr/` and `docs/plan/` names it, `CONTRIBUTING.md` and `scripts/install-shellcheck.sh`
      included.
- [ ] Given the tree, when `nuc gate` runs, then every check passes.

## Read first

- Touches: `scripts/check-shell.sh`, `scripts/test-check-shell.sh`,
  `scripts/fixtures/check-shell.txt`, `scripts/lib/host.sh`, `nuc.toml`, `CONTRIBUTING.md`,
  `scripts/install-shellcheck.sh`
- The proposed ADR [OPS-toolchain-run-by-nuc-gate §4](../../adr/OPS-toolchain-run-by-nuc-gate.md)
  and its *Enforcement*.
- `nuc explain shell/mode`, which stays nuc's.
- `nuc.toml` is shared with tickets 01 and 02, which land first, and with ticket 04, which waits
  for this one.

## Blocked by

- docs/plan/revision-2026-12-26/02-report-only-sensors-dropped.md

## Mode

unattended. The ticket implements a proposed ADR and changes nothing under `docs/adr/`: the
maintainer accepts it in a change of its own once the tickets of this revision have landed.
`nuc gate` and the seeded copy decide each criterion. A wrong table shows as a red gate or a
seeded script it misses, and a revert of the ticket's commits undoes it. Stop: if a `[[check]]`
table cannot reach the tracked scripts without a list that drifts, or ShellCheck newly reports
more than ten findings, leave the state here and hand off.

## Stopped: a table cannot reach the tracked scripts (2026-12-26)

The stop of the *Mode* holds. nuc 0.13.0 reads two keys in a `[[check]]` table, `label` and
`run`, and refuses an argument of `run` that holds a character outside ASCII letters, digits, and
`._-/=:,+@%` (`config/toml:unreadable`). A table therefore runs no pipe, no glob, and no `bash -c`
line, so it cannot hand the files `git ls-files` names to `shellcheck`. What a table can do:

- name each script, as the template's `ShellCheck` table does: a list that drifts;
- run a script of Forager's own that lists the tracked scripts and runs `shellcheck -x` on them,
  with no rule of its own: about ten lines, but a script beside the table that the proposed ADR's
  "plain `[[check]]`" does not name.

The maintainer decides between the two, or a nuc that runs such a lint itself. The prepared rest
of the change, the deletions and the prose, is the patch `.scratch/rev-tickets-03-prepared.patch`
of the session that stopped; ShellCheck finds nothing in any tracked script today (65 files, 20 s
on one processor).
