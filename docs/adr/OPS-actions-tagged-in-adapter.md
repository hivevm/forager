# OPS-actions-tagged-in-adapter: Workflows reference actions by major version tag, held by a check of the GitHub adapter

- **Status:** ⚪ superseded by OPS-actions-on-major-tags
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl
- **Applies to:** every `uses:` line under `.github/workflows/`, `.github/dependabot.yml`, the check of the action references `scripts/host/github/check-action-refs.sh` with its self-test `scripts/host/github/test-check-action-refs.sh`, and the sensor it runs `scripts/host/github/sensor-action-refs.sh` with its self-test `scripts/host/github/test-sensor-action-refs.sh`
- **Supersedes:** [OPS-actions-by-major-tag](OPS-actions-by-major-tag.md)

## Context

The template references its actions by major version tag, updated by Dependabot; CI holds no secret
of the project ([SEC-no-secrets-of-its-own](SEC-no-secrets-of-its-own.md)).

The decision of 2026-10-24 chose this form. It named a script and a CI job that no longer exist:
[NUC-host-is-an-adapter](NUC-host-is-an-adapter.md) moves each script that reads the host's files
to `scripts/host/github/` and runs the checks in one CI job.

Since NUC v0.13.3 the workflow runs one action outside `actions/*`. `hivevm/nuc-tools@v0` installs
`nuc` for the git hooks ([NUC-hooks-and-index-run-nuc §4](NUC-hooks-and-index-run-nuc.md)). Whoever can move that tag
changes the code the required job runs. On 2026-12-19 one maintainer administers both that
repository and this one, so the tag gives no new party access. The job's token only reads the
contents. An action of any other owner raises the question again.

## Decision

We will keep the template's form and reference every action by its major version tag.

1. **Form.** Every `uses:` line must name a major version tag, that of `hivevm/nuc-tools` included.
2. **Updates.** Dependabot must raise the major versions, by the `github-actions` entry of
   `.github/dependabot.yml`.

**Out of scope:** nothing beyond the clauses above.

## Alternatives considered

- **A commit SHA for `hivevm/nuc-tools`, tags for `actions/*`.** A moved tag would not reach CI
  unseen. But the sensor knows no list of owners, so a check of the mixed rule has to be written.
  A tool that moves the pin also moves it to a release's source commit, which carries no checksums
  and installs nothing (the *Latitude* of [NUC-hooks-and-index-run-nuc](NUC-hooks-and-index-run-nuc.md)). The way
  without a tag is the installer of a `nuc` release.

## Sources / Prior art

- The catalogue entry *Action references* of the `propose-adr` skill, and the sources it cites on
  tags and commit SHAs.

## Consequences

- Positive: a fix within a major version reaches CI without a pull request.
- Negative: a moved tag of `actions/*` or `hivevm/nuc-tools` runs in CI before anyone sees a diff.

## Enforcement

`scripts/host/github/check-action-refs.sh` runs `sensor-action-refs.sh` beside it with
`--require major-tag`, and fails on a reference in another form. `scripts/check-all.sh` finds the
check by its name and runs it, locally and in CI. `scripts/host/github/test-check-action-refs.sh`
decides that the check refuses another form, and cites this ADR with `Verifies:`.
