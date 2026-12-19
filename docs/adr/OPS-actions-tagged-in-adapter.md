# OPS-actions-tagged-in-adapter: Workflows reference actions by major version tag, held by a check of the GitHub adapter

- **Status:** 🟡 proposed
- **Date:** 2026-12-19
- **Deciders:** Markus Brigl
- **Applies to:** every `uses:` line under `.github/workflows/`, `.github/dependabot.yml`, the check of the action references `scripts/host/github/check-action-refs.sh` with its self-test `scripts/host/github/test-check-action-refs.sh`, and the sensor it runs `scripts/host/github/sensor-action-refs.sh` with its self-test `scripts/host/github/test-sensor-action-refs.sh`
- **Supersedes:** [OPS-actions-by-major-tag](OPS-actions-by-major-tag.md)

## Context

The template references `actions/*` by major version tag, updated by Dependabot; CI holds no secret
of the project ([SEC-no-secrets-of-its-own](SEC-no-secrets-of-its-own.md)).

The decision of 2026-10-24 chose this form. It named a script and a CI job that no longer exist:
[NUC-host-is-an-adapter](NUC-host-is-an-adapter.md) moves each script that reads the host's files
to `scripts/host/github/` and runs the checks in one CI job. The form stays.

## Decision

We will keep the template's form and reference every action by its major version tag.

**Out of scope:** nothing beyond the sentence above.

## Alternatives considered

None — cheap to reverse.

## Sources / Prior art

None — cheap to reverse.

## Consequences

None — cheap to reverse.

## Enforcement

`scripts/host/github/check-action-refs.sh` runs `sensor-action-refs.sh` beside it with
`--require major-tag`, and fails on a reference in another form. `scripts/check-all.sh` finds the
check by its name and runs it, locally and in CI. `scripts/host/github/test-check-action-refs.sh`
decides that the check refuses another form, and cites this ADR with `Verifies:`.
