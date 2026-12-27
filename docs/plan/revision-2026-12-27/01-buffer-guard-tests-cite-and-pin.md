# Ticket: The tests of the buffer guard `vanishes` cite its ADR and pin what the mutants left alive

## What to build

The guard `vanishes` of `crates/symbolize/src/geometry.rs` (#243) is a bounded change of
[ARCH-third-party-failures-guarded](../../adr/ARCH-third-party-failures-guarded.md). Its
*Enforcement* asks that the two tests of each guard cite that ADR with `Verifies:`. The seven tests
#243 added cite Q-9 and GEO-own-circle-for-buffer, and none cites ARCH-third-party-failures-guarded.
The guards `magnification` and `floored` beside it have tests that cite it.

The scheduled Mutants run 52099878536 of 2026-12-27 on d9f11867 left six mutants of the guard
alive:

- `geometry.rs:394:30`, `&&` for `||` in `strip_bounds`: a ring with one coordinate that is no
  finite number and one that is;
- `geometry.rs:402:63`, `*` for `/`, and `geometry.rs:402:70`, `+` for `-`, in `strip_bounds`: the
  margin of 1 + 10⁻⁹ on the half width of the straight strips;
- `geometry.rs:410:33`, `>` for `>=` in `strip_bounds`: a shrink of exactly the half width;
- `geometry.rs:213:35`, the match guard `distance < 0.0` replaced by `true`, and
  `geometry.rs:213:44`, `<` for `<=`, in `buffer`.

The session cites the ADR on the guard's failing-input test and on its ordinary-input test. It
pins each mutant of `strip_bounds` by a test through `buffer`, or names it as equivalent with the
reason. It does the same for the two of `buffer`, which look equivalent: `vanishes` keeps every
area for a distance not below 0.

## Acceptance criteria

- [ ] Given `crates/symbolize/src/geometry/tests.rs`, when it is read, then the test of the input
      of fuzz run 52043374061 and the test of the area shrunk short of its inner circle each
      carry `ARCH-third-party-failures-guarded` on their `Verifies:` line.
- [ ] Given each of the four mutants of `strip_bounds` applied by hand, when
      `cargo test -p forager-symbolize` runs, then a test fails, or the hand-off names the mutant
      as equivalent and why.
- [ ] Given each of the two mutants of `buffer` applied by hand, when the same tests run, then a
      test fails, or the hand-off names it as equivalent and why.
- [ ] Given the tree, when `nuc gate` runs, then every check passes.

## Read first

- Touches: `crates/symbolize/src/geometry.rs` (read only, unless a mutant shows a defect),
  `crates/symbolize/src/geometry/tests.rs`
- [ARCH-third-party-failures-guarded](../../adr/ARCH-third-party-failures-guarded.md),
  *Enforcement*.
- The hand-off of #243 (`gh pr view 243`), *Proof* and *Doubts*.
- The log of the Mutants run 52099878536 (`gh run view 52099878536 --log`, lines with `MISSED`).
- [`docs/CONVENTIONS.md`](../../CONVENTIONS.md): the entries on a test that holds a value it
  states and on a bound computed from coordinates.

## Blocked by

- None (can start immediately)

## Mode

unattended. Each criterion is decided by a test or by `nuc gate`. The ticket adds tests and a
citation in one file, so a wrong result costs one revert, and the review of its pull request
notices a test that asserts what the code computes. Stop: where a mutant shows that the guard is
wrong, not merely unpinned, the session changes no code of the guard, leaves the finding here, and
hands off to the human.
