# SEC-no-secrets-held: The project holds no secrets of its own, and secret scanning with push protection is the only control

- **Status:** ⚪ superseded by SEC-no-stored-secrets
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** the repository, its workflows, and their `secrets.*` references
- **Supersedes:** [SEC-no-secrets-of-its-own](SEC-no-secrets-of-its-own.md)

## Context

SEC-no-secrets-of-its-own decided this on 2026-10-24. The take-up of NUC v0.13.3 (2026-12-19) moved
the sensor of the repository settings from `scripts/` to `scripts/host/github/`, and the take-up of
NUC v0.15.0 moved it to `.github/scripts/sensor-repo-settings.sh`. The old ADR names it by its first
path in its *Context*. This ADR restates it, with the path of today. Its *Out of scope* names the
users' credentials in `CONNECTION` strings, as the specification names the asset. The old one used a
term that the plain rules fail in an ADR while it is proposed. Every other clause stands as it was.

The specification names credentials as an asset, but they are the users' — connection strings of
mapfiles at runtime — and Q-7 protects them by tests. The project itself needs no token in CI.
`.github/scripts/sensor-repo-settings.sh`, run on a human's instruction, reports push protection
unless it reads it enabled ([NUC-checks-run-by-nuc §5](NUC-checks-run-by-nuc.md)).

## Decision

We will keep no secret in the repository or its workflows and rely on GitHub secret scanning with
push protection, enabled in the repository settings.

**Out of scope:** the credentials in users' `CONNECTION` strings (Q-7); a token for publishing,
decided when a release is automated.

## Alternatives considered

None — cheap to reverse.

## Sources / Prior art

None — cheap to reverse.

## Consequences

None — cheap to reverse.

## Enforcement

**Not mechanically decidable:** push protection is a repository setting outside the tree, and a
credential of an unknown shape is recognized only in review.
