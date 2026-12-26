# OPS-backlog-commits-left-to-review: The review, not a sensor, finds a backlog entry that shares a commit with other work

- **Status:** 🟡 proposed
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl
- **Applies to:** a commit that adds a file under `docs/backlog/`, and, until the ticket of the revision of 2026-12-26 deletes them, `scripts/sensor-backlog-commits.sh` and its self-test
- **Supersedes:** [OPS-backlog-commits-are-sensed](OPS-backlog-commits-are-sensed.md)
- **Extends:** NUC-large-work-is-planned §7

## Context

[NUC-large-work-is-planned §7](NUC-large-work-is-planned.md) has a session create each backlog entry
in a commit of its own. OPS-backlog-commits-are-sensed added a sensor of Forager's own,
`scripts/sensor-backlog-commits.sh`, that lists each commit adding an entry beside a change outside
the backlog. It fails nothing, and the reviewer asks for the split.

The design revision of 2026-12-26 read what the sensor found since 2026-11-14. One listed commit
was split in review (#217). The others were noted and left on `main`: of the last 40 commits it
lists six, none split. The sensor, its self-test, and the library `scripts/lib/git.sh` it sources,
a copy of NUC v0.14.5 that no release updates, are Forager's to carry through every take-up. The
maintainer decided on 2026-12-26 to drop it.

## Decision

We will leave the backlog's own commit of NUC-large-work-is-planned §7 to the review, with no
sensor of Forager's own.

**Out of scope:** the backlog's form and triage, which
[NUC-large-work-is-planned](NUC-large-work-is-planned.md) decides.

## Latitude

None.

## Alternatives considered

- **Keep the sensor** — it costs about 4 s a run with its self-test, but its reports were acted on
  once in six weeks, and the reviewer reads the diff of a commit anyway.
- **A check that fails such a commit** — the rule would then hold, but a commit already on a
  branch would need a rewrite of its history to pass, for a fault that a revert rarely meets.
- **Ask the template for the sensor** — nuc carries a backlog sensor that lists the entries, not
  their commits. A finding about the template stays possible if the fault comes back.

## Sources / Prior art

- OPS-backlog-commits-are-sensed and its *Sources*.
- The design revision of 2026-12-26: the history of the sensor's reports in the hand-offs and
  reviews since 2026-11-14.

## Consequences

- Positive: one sensor, its self-test, and a copied library less to carry through a take-up.
- Negative / trade-offs: an entry that rides along with other work is found only when a reviewer
  reads the commit, and a later revert or cherry-pick may carry it with it.
- Follow-ups: none.

## Enforcement

**Not mechanically decidable:** whether a commit that adds a backlog entry beside other work is to
be split. The reviewer decides it from the commit's diff.
