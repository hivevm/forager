# OPS-major-tags-with-write-token: Workflows reference actions by major version tag, the release job's write token included, held by a `[[check]]` table that runs nuc's action references sensor

- **Status:** 🟡 proposed
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** every `uses:` line under `.github/workflows/`, `.github/dependabot.yml`, the `permissions:` and the caches of each workflow and job that runs an action, and the `[[check]]` table of `nuc.toml` that runs `nuc sense action-refs --require major-tag`
- **Supersedes:** [OPS-actions-on-major-tags](OPS-actions-on-major-tags.md)

## Context

Forager references its actions by major version tag, updated by Dependabot. The decision of
2026-10-24 chose this form. OPS-actions-on-major-tags restated it on 2026-12-26 with a
`[[check]]` table of `nuc.toml` that runs nuc's sensor `nuc sense action-refs --require
major-tag`.

Two facts that ADR rested on changed on 2026-12-31:

- **A write token.** OPS-actions-on-major-tags weighed the risk of a moved tag against a job token
  that only reads the contents. Since OPS-releases-built-from-tags, the job of
  `.github/workflows/release.yml` holds `contents: write`, and it runs `actions/checkout` by tag.
  A repointed tag could write the repository's contents: its releases and their assets, its tags,
  and every branch outside the protection of main. The catalogue entry *Action references* names
  a release pipeline and a write token as the case for commit SHAs.
- **The SHA pin of nuc's Action.** OPS-actions-on-major-tags rejected a SHA pin of
  `hivevm/nuc-tools` in part because a tool that moves the pin would move it to a source commit
  without checksums. The take-up of NUC v0.19.0 moved that citation to the *Latitude* of
  [NUC-hooks-and-index-run-nuc](NUC-hooks-and-index-run-nuc.md), which says the opposite: from
  nuc 0.16.1 on, the tag `vX.Y.Z` names the commit that carries the checksums, so a moved pin
  still installs `nuc`. That reason no longer holds.

A take-up may move a citation only where the cited section keeps its meaning
(NUC-decisions-are-proposed-then-accepted §6). So this ADR supersedes the old one and weighs the
form again.

The workflows run four actions. Three are GitHub's own, under `actions/*`: `checkout`, `cache`,
and `upload-artifact`. The fourth, `hivevm/nuc-tools@v0`, installs `nuc` in the gate job. On
2026-12-19 one maintainer administered both that repository and this one.

An action reaches a job by a cache too. The gate job runs `hivevm/nuc-tools@v0` and then saves
`~/.cargo/bin` on main. The release job restored the same cache, and a tag run may restore the
caches of the default branch. A tool planted in that cache by a repointed tag of `nuc-tools`
would have built the published archives, and `scripts/install-tools.sh` keeps a tool whose
`--version` names the pinned version. Since this ADR, the release job restores no cache and runs
only `actions/checkout`.

`nuc sense action-refs` decides one form for every workflow, by `--require major-tag` or
`--require sha`. It knows no list of owners and no rule per workflow or per job.

## Decision

We will keep referencing every action by its major version tag, the release job's included.

1. **Form.** Every `uses:` line must name a major version tag, that of `hivevm/nuc-tools`
   included.
2. **Updates.** Dependabot must raise the major versions, by the `github-actions` entry of
   `.github/dependabot.yml`.
3. **Write token.** A job whose token may write must run only actions of `actions/*`. It must
   restore no cache that a job running an action of another owner saves. An action of another
   owner in such a job needs a decision of its own.

**Out of scope:** nothing beyond the clauses above.

## Latitude

None.

## Alternatives considered

- **Commit SHAs everywhere, with Dependabot updating the pins.** Every change of the code that
  runs would be a reviewed diff, and `--require sha` would decide it. The release job's write
  token would run no code a tag can move. It costs a pull request for every release of each
  action, and every workflow is rewritten. Three of the four actions are GitHub's own and the
  fourth is the maintainer's, and the human weighed that cost above the risk of a repointed tag.
- **A commit SHA for `hivevm/nuc-tools`, tags for `actions/*`.** Since nuc 0.16.1 a moved pin
  installs `nuc`, so the old reason against it has gone. The sensor knows no list of owners, so a
  check of the mixed rule has to be written. One maintainer administered both repositories on
  2026-12-19, so the tag gave no new party access.
- **Keep the shared cache and record the path.** The release would stay a few minutes faster. A
  repointed tag of `nuc-tools` would reach the published archives through the cache, outside the
  bound of clause 3.
- **Tags, with the write token in a job that runs no action.** The release splits into a build
  job with a read token and a publish job that runs only the `gh` CLI. No action could reach the
  write token. No sensor decides the rule, and the release workflow grows by a job and a hand-over
  of its archives.
- **A script under `scripts/host/github/` or `.github/scripts/` around the sensor.** The table runs
  the sensor directly, as OPS-actions-on-major-tags decided. A script under `scripts/` is core
  ([NUC-host-is-an-adapter §1](NUC-host-is-an-adapter.md)), and one under `.github/scripts/` may
  not need `nuc` ([NUC-checks-run-by-nuc §6](NUC-checks-run-by-nuc.md)).

## Sources / Prior art

- The catalogue entry *Action references* of the `propose-adr` skill, and the sources it cites on
  tags, commit SHAs, and the repointed tags of `tj-actions/changed-files`.
- The *Latitude* of NUC-hooks-and-index-run-nuc at template release v0.19.0.
- `nuc explain action-refs` of nuc 0.16.12: one `--require` form for all workflows.
- OPS-releases-built-from-tags, the permissions of `.github/workflows/release.yml`.

## Consequences

- Positive: a fix within a major version reaches CI without a pull request.
- Positive: the check stays one table, with no script or self-test of Forager's own.
- Negative: a moved tag of `actions/checkout` runs in the release job with a token that may write
  the repository's contents, before anyone sees a diff. Clause 3 keeps that exposure to GitHub's
  own actions.
- Negative: the release job compiles its cargo tools on every run, without a cache.
- Negative: a moved tag of `hivevm/nuc-tools` runs in the gate job before anyone sees a diff.
- Follow-ups: an action of another owner in a job that may write, or a second maintainer of
  `hivevm/nuc-tools`, reopens the decision.

## Enforcement

A `[[check]]` table of `nuc.toml` runs nuc's action references sensor, `nuc sense action-refs`,
with `--require major-tag`. It fails on a reference in another form (clause 1). It fails on a
`.github/dependabot.yml` without a `github-actions` entry (clause 2). `nuc gate` runs the table
locally and in CI, and the rule `checks/declared` holds that the CI job runs it. The comment above
the table cites this ADR with `Verifies:`. nuc's own tests decide that the sensor refuses another
form.

**Not mechanically decidable:** clause 3, for now. No check of Forager's own reads the
`permissions:` or the caches of a workflow, and nuc's sensor reads no owner per job. The review of
a change to a workflow holds both parts of clause 3 for each job whose token may write.
