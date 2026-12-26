# SEC-no-gh-login-in-container: The Dev Container holds no GitHub CLI login, and pushes and pull requests go from the host

- **Status:** 🟡 proposed
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl
- **Applies to:** the `mounts`, `initializeCommand`, and `postCreateCommand` of `.devcontainer/devcontainer.json`, and, until the ticket of the revision of 2026-12-26 deletes them, `scripts/check-gh-login.sh`, its self-test `scripts/test-check-gh-login.sh`, and its table `scripts/fixtures/check-gh-login.txt`
- **Supersedes:** [SEC-gh-login-outlives-rebuilds](SEC-gh-login-outlives-rebuilds.md)
- **Extends:** NUC-container-hides-host-daemon §2, NUC-main-only-via-pr §3

## Context

SEC-gh-login-outlives-rebuilds binds the host directory `~/.config/gh-devcontainer` to
`/home/vscode/.config/gh`, so that the GitHub CLI's login in the container outlives a rebuild. Its
check of Forager's own, `scripts/check-gh-login.sh`, fails on a wrong mount, not on a missing one.

On 2026-12-26 the maintainer removed that mount from `devcontainer.json`, and decided in the design
revision of that day that the container holds no GitHub login at all: `git push` and `gh` run on
the host or through the GitHub access of the harness the session runs in. The token then lies in no
host file the container can read, and the container needs neither the directory nor
`gh auth setup-git`.

## Decision

We will keep the Dev Container free of any GitHub CLI login. It binds no `gh` configuration of the
host, creates no host directory for one, and runs no `gh auth setup-git`.

**Out of scope:**

- how the host or the harness authenticates its pushes and `gh` calls;
- a token passed by environment (`GH_TOKEN`), which the rules forbid;
- the credential helpers VS Code injects;
- `gh` commands that read public data without a login.

## Latitude

None.

## Alternatives considered

- **Keep the login's mount** (SEC-gh-login-outlives-rebuilds) — one login per host that outlives
  rebuilds. But the OAuth token lies in a host file that anything in the container can read, and
  the maintainer pushes from the host.
- **Log in to `gh` inside the container after each rebuild** — the state before 2026-11-07: a new
  token each time, the oldest revoked.
- The other alternatives of SEC-gh-login-stays-on-host to the login itself still hold.

## Sources / Prior art

- The *Sources* of SEC-gh-login-stays-on-host.
- The maintainer's change to `.devcontainer/devcontainer.json` of 2026-12-26 and the design
  revision of that day.

## Consequences

- Positive: no GitHub token is readable from the container. A check, its self-test, and its table
  of Forager's own go.
- Negative / trade-offs: a session inside the container cannot push, open a pull request, or read
  CI runs with `gh`, unless the harness lends it access. The sensors that read the host through
  `gh`, such as the scheduled runs sensor and the work measures, then run only where a login is.
- Follow-ups: whether the scheduled runs sensor and the review's reading of CI need a login the
  container lacks.

## Enforcement

**Not mechanically decidable:** that `devcontainer.json` binds no `gh` configuration and runs no
`gh auth setup-git`, which the review of a change to the Dev Container decides. A check of a mount
that must not exist would hold one line of one file.
