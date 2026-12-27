# Ticket: A hand-off names only tests that exist

## What to build

In #243, several string replacements did not apply after `cargo fmt` rewrapped their lines. The
commit messages still named the tests those edits were to add. Review round 3 found the tests
missing. A review round is the dearest place to find a name that a search of the tree decides.

The session builds a report of Forager's own under `scripts/` that reads the messages of the
branch's commits since `main`. It lists each name of a Rust test on their `- Tests:` and
`- Tests changed:` lines, in the form of
[`handoff.md`](../../../.agents/skills/review/handoff.md), for which no `fn <name>` stands under
`crates/` or `fuzz/` in the tree of the head. A name of a removed test, on the `Tests changed:`
line, is read against the base instead. The report starts as a sensor: it reports and fails
nothing ([NUC-checks-run-by-nuc §4](../../adr/NUC-checks-run-by-nuc.md)). It becomes a check only
by the maintainer's decision, which this ticket asks for and does not take.

## Acceptance criteria

- [ ] Given a fixture repository whose branch's hand-off commit names a test under `- Tests:`
      that no `fn` of the tree defines, when the report runs on it, then it names that test and
      the commit.
- [ ] Given the same fixture with the test defined, when the report runs, then it reports
      nothing.
- [ ] Given a `- Tests changed:` line that names a test the branch deleted, when the report runs,
      then it does not list that test.
- [ ] Given the tree, when `nuc gate --verbose` runs, then the report's line is shown and every
      check passes.

## Read first

- Touches: `scripts/report-handoff-tests.sh` (new), `scripts/test-report-handoff-tests.sh` (new),
  `nuc.toml`, `CONTRIBUTING.md` (the layout of `scripts/`)
- The `[[check]]` tables of `nuc.toml` for Forager's other reports, `report-duplication.sh` and
  `report-diagnostics-untested.sh`, as the golden path, and their self-tests.
- [NUC-checks-run-by-nuc §2](../../adr/NUC-checks-run-by-nuc.md) and
  [NUC-checks-run-by-nuc §4](../../adr/NUC-checks-run-by-nuc.md);
  [OPS-measurements-under-not-gates](../../adr/OPS-measurements-under-not-gates.md).
- [`docs/CONVENTIONS.md`](../../CONVENTIONS.md): the entries on git's repository variables, on a
  self-test that asserts what it builds, and on an edit made by a script.

## Blocked by

- None (can start immediately)

## Mode

with the human. Two choices are the maintainer's: whether a report this narrow earns its place in
every gate, and how it learns the branch's base outside a pull request, where `nuc gate` runs a
table's `run` as a fixed list of arguments. The session asks both before it writes the script.
