# SEC-no-stored-secrets: The project stores no secrets, its release writes with the workflow's own token, and secret scanning with push protection is the only control

- **Status:** 🟡 proposed
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** the repository, its workflows, their `secrets.*` and `github.token` references, and the repository's Actions, Dependabot, and Codespaces secrets and its environments
- **Supersedes:** [SEC-no-secrets-held](SEC-no-secrets-held.md)

## Context

SEC-no-secrets-of-its-own decided this on 2026-10-24, and SEC-no-secrets-held restated it on
2026-12-27. Two of its statements changed on 2026-12-31:

- The take-up of NUC v0.19.0 deleted `.github/scripts/sensor-repo-settings.sh`, which its Context
  names. nuc carries the sensor as `nuc sense repo-settings`, run on a human's instruction
  ([NUC-checks-run-by-nuc §5](NUC-checks-run-by-nuc.md)). It reports push protection unless it
  reads it enabled.
- Its *Out of scope* left "a token for publishing" until a release is automated.
  OPS-releases-built-from-tags automated the release. Its workflow creates the GitHub release
  with the token GitHub issues to each job, `github.token`, with `contents: write` and
  `actions: read`. That token expires when its job finishes, and the repository stores it nowhere.

A decided ADR changes only by a supersession (NUC-decisions-are-proposed-then-accepted §6). This
ADR restates the old one with the sensor of today and decides the token of the release.

The specification names credentials as an asset, but they are the users': the connection strings
of mapfiles at runtime, which Q-7 protects by tests. On 2026-12-31 the repository holds no Actions,
Dependabot, or Codespaces secret and no environment, and secret scanning with push protection is
enabled. No workflow references `secrets.*`, so a secret of the organization reaches none.

## Decision

We will store no secret in the repository, its workflows, its secrets, or its environments, and
rely on GitHub secret scanning with push protection.

1. **No stored secret.** No workflow may reference `secrets.*`. The repository's Actions,
   Dependabot, and Codespaces secrets must stay empty, and so must its environments.
2. **The release's token.** A workflow that writes to the repository must use `github.token`,
   with the narrowest `permissions:` it needs.
3. **Push protection.** Secret scanning with push protection must stay enabled in the repository
   settings.

**Out of scope:**

- the credentials in users' `CONNECTION` strings (Q-7);
- a publication outside GitHub, such as to crates.io, which `publish = false` keeps out, or to
  npm, which would need a token GitHub does not issue.

## Alternatives considered

- **A personal access token or an app's token for the release, stored as a secret.** It could do
  what `github.token` cannot, such as trigger other workflows. The release needs nothing beyond
  the repository's own contents, and a stored token outlives the run and widens what a leak
  reaches.
- **Keep SEC-no-secrets-held and leave the token open.** The release is automated, so the open
  item is decided by the workflow whether or not a record says so. A reader would take the stale
  path of the sensor for a mistake.

## Sources / Prior art

- GitHub, *Automatic token authentication* —
  <https://docs.github.com/en/actions/security-for-github-actions/security-guides/automatic-token-authentication>:
  the `GITHUB_TOKEN` expires when the job finishes, and `permissions:` narrows it.
- OPS-releases-built-from-tags and `.github/workflows/release.yml`.
- `nuc sense repo-settings` of nuc 0.16.12.

## Consequences

- Positive: nothing in the repository or its settings can leak a credential that outlives its job.
- Positive: the release needs no rotation of a token.
- Negative: an automation that needs more than `github.token` grants, such as a publication outside
  GitHub, needs a decision of its own first.

## Enforcement

**Not mechanically decidable:** the repository's secrets and its push protection are settings
outside the tree (clauses 1 and 3). No check of Forager's own reads GitHub.
`nuc sense repo-settings`, run on a human's instruction, reports push protection unless it reads
it enabled. A search of `.github/workflows/` decides whether a workflow references `secrets.*`.
Forager runs no such search as a check, and the review of a change to a workflow holds it. The
same review holds that the workflow writes only with `github.token` and the narrowest
`permissions:` it needs (clause 2). A credential of an unknown shape is recognized only in review.
