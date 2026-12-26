# Ticket: Find why the Fuzz and Mutants workflows show no scheduled run on main

## What to build

The scheduled runs sensor, `scripts/host/github/sensor-scheduled-runs.sh`, reported on
2026-12-26: "Fuzz (fuzz.yml): no scheduled run on main; Mutants (mutants.yml): no scheduled run
on main". `gh run list --workflow fuzz.yml` and `--workflow mutants.yml` list no run at all,
although both workflows are active with a weekly `schedule`. Checks shows a scheduled run on
2026-12-21. Q-3 rests on the weekly fuzz run, and OPS-toolchain-run-by-nuc-gate on the weekly
mutation run. Bulk deletions of old runs (`.scratch/runs-to-delete.txt`) may explain the empty
list. They do not explain a missing run after the last deletion.

The session finds the cause, and either shows that the runs happen or files the fix: a ticket, or
a change to the workflows if it is one line.

## Acceptance criteria

- [ ] Given the repository on GitHub, when the session reads the Actions history of `fuzz.yml`
      and `mutants.yml` with the maintainer, then the hand-off names the date of the last
      scheduled run of each, or that none ran since a named date.
- [ ] Given a cause found, when the hand-off is written, then it names the cause and the change
      or ticket that fixes it.
- [ ] Given a fix landed, when the hand-off is written, then it names the Sunday after which the
      maintainer runs the sensor to see both workflows with a scheduled run on main.

## Read first

- Touches: `.github/workflows/fuzz.yml`, `.github/workflows/mutants.yml`,
  `scripts/host/github/sensor-scheduled-runs.sh`
- Q-3 of `docs/SPECIFICATION.md`; `docs/adr/OPS-measurements-are-no-gate.md`.

## Blocked by

- None (can start immediately)

## Mode

with the human. The Actions settings and the history of deleted runs are the maintainer's to
read, and once SEC-no-gh-login-in-container is implemented the container holds no `gh` login.
