# Ticket: The record checks and meta self-tests that nuc covers or that found nothing go

## What to build

Forager stops running three scripts of its own that guard the record and the other self-tests:

- `scripts/check-inactive-adr-refs.sh`, with its self-test, its table
  `scripts/fixtures/check-inactive-adr-refs.txt`, and the library it alone sources,
  `scripts/lib/adr.sh`. The rule `docs/adr-refs` of nuc reports the same lines: the design revision
  of 2026-12-26 seeded a citation of a superseded ADR into `README.md` and a file under `crates/`,
  and both checks named both lines with the same successor. nuc also fails a citation of a rejected
  ADR, of which the record holds none.
- `scripts/test-merge-adr-index.sh`. The driver `.githooks/merge-adr-index` is nuc's shim, and nuc
  tests its cases.
- `scripts/test-fixture-git-env.sh`, 61 s of a local gate and 74 s in CI. The entry on git's
  repository variables in `docs/CONVENTIONS.md` stays and no longer names the script. The
  revision deleted its backlog entry, `fixture-git-self-test-runs-every-self-test-twice.md`.

No ADR binds any of them. The maintainer decided on 2026-12-26 that all three go.

## Acceptance criteria

- [ ] Given the tree after the change, when `git ls-files scripts/` runs, then it lists none of
      `check-inactive-adr-refs.sh`, `test-check-inactive-adr-refs.sh`,
      `fixtures/check-inactive-adr-refs.txt`, `lib/adr.sh`, `test-merge-adr-index.sh`, and
      `test-fixture-git-env.sh`.
- [ ] Given `nuc.toml`, when it is read, then no `[[check]]` table runs one of those scripts, and
      its comments name none of them.
- [ ] Given the tree, when `git grep -n` runs for each removed path, then no file outside
      `docs/adr/` and `docs/plan/` names it, and the entry of `docs/CONVENTIONS.md` on git's
      repository variables says that the review holds a script to it.
- [ ] Given the tree, when `nuc gate` runs, then every check passes.
- [ ] Given a copy of the tree with a line outside `docs/adr/` that cites a superseded ADR without
      its successor, when `nuc check` runs, then it fails with `[docs/adr-refs:inactive]`.

## Read first

- Touches: `scripts/check-inactive-adr-refs.sh`, `scripts/test-check-inactive-adr-refs.sh`,
  `scripts/fixtures/check-inactive-adr-refs.txt`, `scripts/lib/adr.sh`,
  `scripts/test-merge-adr-index.sh`, `scripts/test-fixture-git-env.sh`, `nuc.toml`,
  `docs/CONVENTIONS.md`
- `nuc.toml` is shared with tickets 02, 03, and 04, which wait for this one.
- `nuc explain docs/adr-refs`.
- Check with `git grep` that no remaining script sources `scripts/lib/adr.sh` before it goes.

## Blocked by

- None (can start immediately)

## Mode

unattended. The change only deletes files and the lines that name them, and `nuc gate` decides
each criterion. A wrong deletion shows as a red gate or a review finding, and a revert of the
ticket's commits undoes it. Stop: if a remaining script still needs `scripts/lib/adr.sh`, or
`nuc gate` fails for a reason the deletion does not explain after two attempts, leave the state
here and hand off.
