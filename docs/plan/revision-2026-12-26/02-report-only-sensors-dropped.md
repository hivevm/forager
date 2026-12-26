# Ticket: The green commits, refactor tests, and backlog commits sensors go

## What to build

The gate stops running three report-only sensors of Forager's own, with their self-tests:

- `scripts/sensor-green-commits.sh`: acted on twice since 2026-11-18, about ten fixes of its own,
  and four false positives among the five commits it names on the last 28. Its backlog entry
  `docs/backlog/green-commits-comment-width-inputs-too-narrow.md` goes in the same change.
- `scripts/sensor-refactor-tests.sh`: it named only commits the hand-offs explained as moves. The
  entry of `docs/CONVENTIONS.md` on a commit typed `refactor` stays and no longer names it.
- `scripts/sensor-backlog-commits.sh`: one split in review since 2026-11-14.

`scripts/lib/git.sh`, a copy of NUC v0.14.5, goes once no script sources it. The diagnostics
untested sensor and the duplication sensor stay. The proposed ADRs OPS-toolchain-run-by-nuc-gate
and OPS-backlog-commits-left-to-review decide this. The maintainer decided it on 2026-12-26.

## Acceptance criteria

- [ ] Given the tree after the change, when `git ls-files scripts/` runs, then it lists none of
      the three sensors and their self-tests `scripts/test-sensor-green-commits.sh`,
      `scripts/test-sensor-refactor-tests.sh`, and `scripts/test-sensor-backlog-commits.sh`.
- [ ] Given `nuc.toml`, when it is read, then no `[[check]]` table runs one of them.
- [ ] Given the tree, when `git grep -n` runs for each removed path, then no file outside
      `docs/adr/` and `docs/plan/` names it.
- [ ] Given the tree, when `git grep -l lib/git.sh -- scripts/` runs, then either it lists no
      script and `scripts/lib/git.sh` is gone, or it lists the scripts that still need it.
- [ ] Given the tree, when `nuc gate --verbose` runs, then every check passes, and the
      diagnostics untested and duplication sensors still run.

## Read first

- Touches: `scripts/sensor-green-commits.sh`, `scripts/test-sensor-green-commits.sh`,
  `scripts/sensor-refactor-tests.sh`, `scripts/test-sensor-refactor-tests.sh`,
  `scripts/sensor-backlog-commits.sh`, `scripts/test-sensor-backlog-commits.sh`,
  `scripts/lib/git.sh`, `nuc.toml`, `docs/CONVENTIONS.md`,
  `docs/backlog/green-commits-comment-width-inputs-too-narrow.md`
- The proposed ADRs
  [OPS-toolchain-run-by-nuc-gate §8](../../adr/OPS-toolchain-run-by-nuc-gate.md) and
  [OPS-backlog-commits-left-to-review](../../adr/OPS-backlog-commits-left-to-review.md).

## Blocked by

- None (can start immediately)

## Mode

unattended. The ticket implements two proposed ADRs, which the maintainer accepts or rejects on
its pull request. It only deletes files and the lines that name them, and `nuc gate` decides each
criterion. Stop: if the gate fails for a reason the deletion does not explain after two
attempts, leave the state here and hand off.
