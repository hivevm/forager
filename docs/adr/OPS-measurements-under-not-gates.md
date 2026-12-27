# OPS-measurements-under-not-gates: A workflow that measures on a schedule is no gate, named under `not_gates`, and a script only it runs is declared by no table

- **Status:** 🟢 accepted
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl
- **Applies to:** `.github/workflows/fuzz.yml`, `.github/workflows/mutants.yml`, `.github/workflows/noise.yml`, `not_gates` of `nuc.toml`, and the comment above Forager's `[[check]]` tables in `nuc.toml` that names the scripts no table declares
- **Supersedes:** [OPS-measurements-are-no-gate](OPS-measurements-are-no-gate.md)
- **Extends:** NUC-host-is-an-adapter §4, NUC-checks-run-by-nuc §2

## Context

Forager measures on a schedule: the fuzz run of Q-3, the mutation testing of the toolchain ADR,
and the noise measurement of
[TST-noise-measured-against-mapserver](TST-noise-measured-against-mapserver.md). Each runs for
minutes to hours, and a push that waited for one would wait for a measurement, not a check.

OPS-measurements-are-no-gate decided this in 2026-11 against the runner `scripts/check-all.sh`.
It named such a workflow on a `# Not a gate:` line of the runner, and a script only it runs on an
`# On instruction:` line. It extended a clause of `NUC-checks-are-bash` that had the runner and CI
run every check.

The take-up of NUC v0.15.0 removed the runner, and `not_gates` of `nuc.toml` took the place of the
first line. Since then no check holds the second. NUC v0.16.0 supersedes `NUC-checks-are-bash` by
NUC-checks-run-by-nuc. Its map moves the clause the old ADR extended to
[NUC-checks-run-by-nuc §3](NUC-checks-run-by-nuc.md), without the runner. So
the old ADR rests on what the new clause does not carry, and the take-up of v0.16.0 supersedes it
(NUC-decisions-are-proposed-then-accepted §6).

Two clauses bound the forces now:

- NUC-host-is-an-adapter §4 has the host's CI run the checks in one job, by `nuc gate --ci`. The
  rule `github/check-lists` holds every job of every workflow to it, but a workflow `nuc.toml`
  names under `not_gates`.
- NUC-checks-run-by-nuc §2 has a check of a project's own be a `[[check]]` table, which
  `nuc gate` runs on every run. A measurement is no check: it runs for hours and fails no push.

## Decision

We will treat a workflow that measures on a schedule as no gate, and declare no table for a script
only it runs:

1. **No gate.** A workflow that measures on a schedule is no gate. `nuc.toml` names it under
   `not_gates`, and its jobs may run commands of their own.
2. **Its scripts.** A script that only such a workflow runs, or only another script, is declared
   by no `[[check]]` table. Its header names who runs it. The comment above Forager's tables in
   `nuc.toml` lists it, so a reader of the tables learns of it. Its self-test, where it has one,
   is a table, and runs in the gate.

**Out of scope:** what each measurement reports, which the ADR that adds it decides.

## Latitude

None.

## Alternatives considered

- **Restate the old ADR's lines** — the `# Not a gate:` and `# On instruction:` lines belonged to
  the runner, which no release carries. `not_gates` is the form nuc reads.
- **Declare every script as a table** — a push would wait for hours of fuzzing and mutation.
- **Run the measurements in the one job, under a condition** — NUC-host-is-an-adapter §4 forbids
  an `if:` on the job and on the gate step, and a gate that is skipped decides nothing.

## Sources / Prior art

- OPS-measurements-are-no-gate, which this restates for nuc.
- The release notes of NUC v0.15.0 and v0.16.0, and `nuc explain github/check-lists` of nuc
  0.13.0.

## Consequences

- Positive: a push waits only for checks; the measurements run where their time is spent.
- Positive: the record names `not_gates`, the form nuc reads, in place of the runner's lines.
- Negative / trade-offs: a red measurement reaches no pull request; the scheduled runs sensor
  reports it on instruction.
- Negative / trade-offs: no check holds the list of clause 2. A script left off it runs nowhere
  in the gate, and only the review sees it.

## Enforcement

The rule `github/check-lists` of nuc reads `not_gates` of `nuc.toml` and holds clause 1. It holds
every other workflow to the one gate job, and it fails an entry that is no workflow of the
repository.

**Not mechanically decidable:** the review holds two judgements:

- whether a new workflow measures or checks;
- whether the comment of clause 2 lists each script that no table declares, and whether each such
  script's header names who runs it.
