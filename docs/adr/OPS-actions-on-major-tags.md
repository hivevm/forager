# OPS-actions-on-major-tags: Workflows reference actions by major version tag, held by a `[[check]]` table of the GitHub adapter that runs nuc's action references sensor

- **Status:** ⚪ superseded by OPS-major-tags-with-write-token
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** every `uses:` line under `.github/workflows/`, `.github/dependabot.yml`, and the `[[check]]` table of `nuc.toml` that runs `nuc sense action-refs --require major-tag`
- **Supersedes:** [OPS-actions-tagged-in-adapter](OPS-actions-tagged-in-adapter.md)

## Context

The template references its actions by major version tag, updated by Dependabot; CI holds no secret
of the project ([SEC-no-secrets-of-its-own](SEC-no-secrets-of-its-own.md)).

The decision of 2026-10-24 chose this form, and OPS-actions-tagged-in-adapter restated it on
2026-12-19. That ADR placed its check under `scripts/host/github/`, as NUC-host-is-an-adapter then
placed each script that reads the host's files. It had the runner `scripts/check-all.sh` find the
check by its name, beside a sensor script of its own.

NUC v0.16.0 changed the meaning of the clauses that ADR relied on:

- [NUC-host-is-an-adapter §2](NUC-host-is-an-adapter.md) makes the adapter the directory the host
  reads its files from, its scripts in a `scripts/` directory of it: for GitHub, `.github/scripts/`.
  A script that reads the host's files belongs there.
- [NUC-host-is-an-adapter §3](NUC-host-is-an-adapter.md) has each check of the adapter be a
  `[[check]]` table of `nuc.toml`, in place of a discovery under `scripts/host/`.

So the take-up of v0.16.0 supersedes the ADR
(NUC-decisions-are-proposed-then-accepted §6). The check reads the workflows, the host's files, so
it belongs to the adapter. Since NUC v0.15.0 its sensor is nuc's, `nuc sense action-refs`, and
the script did nothing but run it with `--require major-tag`. A script under `.github/scripts/`
must need nothing beyond bash and the base tools
([NUC-checks-run-by-nuc §6](NUC-checks-run-by-nuc.md)), but the host's CLI where it runs on
instruction ([NUC-checks-run-by-nuc §5](NUC-checks-run-by-nuc.md)). `nuc` is neither, and the check
runs in the gate. So the check is a `[[check]]` table that runs the sensor, with no script of its
own.

Since NUC v0.13.3 the workflow runs one action outside `actions/*`. `hivevm/nuc-tools@v0` installs
`nuc` for the git hooks ([NUC-hooks-and-index-run-nuc §4](NUC-hooks-and-index-run-nuc.md)).
Whoever can move that tag
changes the code the required job runs. On 2026-12-19 one maintainer administers both that
repository and this one, so the tag gives no new party access. The job's token only reads the
contents. An action of any other owner raises the question again.

## Decision

We will keep the template's form and reference every action by its major version tag.

1. **Form.** Every `uses:` line must name a major version tag, that of `hivevm/nuc-tools` included.
2. **Updates.** Dependabot must raise the major versions, by the `github-actions` entry of
   `.github/dependabot.yml`.

**Out of scope:** nothing beyond the clauses above.

## Latitude

None.

## Alternatives considered

- **A commit SHA for `hivevm/nuc-tools`, tags for `actions/*`.** A moved tag would not reach CI
  unseen. But the sensor knows no list of owners, so a check of the mixed rule has to be written.
  A tool that moves the pin also moves it to a release's source commit, which carries no checksums
  and installs nothing (the *Latitude* of
  [NUC-hooks-and-index-run-nuc](NUC-hooks-and-index-run-nuc.md)). The way
  without a tag is the installer of a `nuc` release.
- **Keep the script under `scripts/host/github/`.** nuc 0.13.0's rule `boundary/core` reads only
  `scripts/*.sh`, so it would pass. But
  [NUC-host-is-an-adapter §1](NUC-host-is-an-adapter.md) counts every script under `scripts/` as
  core, and [NUC-host-is-an-adapter §2](NUC-host-is-an-adapter.md) puts a script that reads the
  host's files into the adapter. A project ADR may extend or narrow a clause of a `NUC-` ADR, not
  contradict it ([NUC-base-is-fixed §1](NUC-base-is-fixed.md)).
- **Move the script to `.github/scripts/`.** It stands in the adapter then, but it needs `nuc`,
  which [NUC-checks-run-by-nuc §6](NUC-checks-run-by-nuc.md) does not allow a script there. Its
  own self-test held only that it passed the sensor's verdict on.

## Sources / Prior art

- The catalogue entry *Action references* of the `propose-adr` skill, and the sources it cites on
  tags and commit SHAs.
- The release notes of NUC v0.16.0, and `nuc explain` of the rules `boundary/core` and
  `checks/declared` of nuc 0.13.0.

## Consequences

- Positive: a fix within a major version reaches CI without a pull request.
- Positive: the check is one table, with no script or self-test of Forager's own; a project on
  another host deletes it with the adapter's tables.
- Negative: no test of Forager's own decides that the table refuses another form. nuc's tests of
  the sensor do, and the table runs it as they test it.
- Negative: a moved tag of `actions/*` or `hivevm/nuc-tools` runs in CI before anyone sees a diff.

## Enforcement

A `[[check]]` table of `nuc.toml` runs nuc's action references sensor, `nuc sense action-refs`,
with `--require major-tag`, which fails on a reference in another form. `nuc gate` runs the table
locally and in CI, and the rule `checks/declared` holds that the CI job runs it. The comment above
the table cites this ADR with `Verifies:`. nuc's own tests decide that the sensor refuses another
form.
