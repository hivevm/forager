# Ticket: The Dev Container holds no GitHub CLI login

## What to build

The Dev Container binds no `gh` configuration of the host, creates no host directory for one,
and runs no `gh auth setup-git`. The maintainer's change to `.devcontainer/devcontainer.json`,
which removes the mount of `~/.config/gh-devcontainer` and is still uncommitted in the main
checkout, lands here. The `initializeCommand` entry `gh`, the `postCreateCommand` entry `gh-git`,
and the comment above `mounts` go too. `scripts/check-gh-login.sh`, its self-test
`scripts/test-check-gh-login.sh`, and its table `scripts/fixtures/check-gh-login.txt` go. The
proposed ADR SEC-no-gh-login-in-container decides this. The maintainer decided it on 2026-12-26.

`scripts/lib/check.sh` stays: `scripts/check-fuzz-variants.sh` sources it.

## Acceptance criteria

- [ ] Given `.devcontainer/devcontainer.json` after the change, when it is read, then no mount
      targets `/home/vscode/.config/gh`, and neither `initializeCommand` nor `postCreateCommand`
      names `gh`.
- [ ] Given the tree, when `git ls-files scripts/` runs, then it lists none of the check, its
      self-test, and its table, and `nuc.toml` runs none of them.
- [ ] Given the tree, when `git grep -n` runs for `gh-devcontainer` and for each removed path, then
      no file outside `docs/adr/` and `docs/plan/` names it.
- [ ] Given the tree, when `nuc gate` runs, then every check passes, the rules `devcontainer/*`
      included.
- [ ] Given a container rebuilt from the change, when the maintainer runs `gh auth status` in it,
      then it reports no login (demo).

## Read first

- Touches: `.devcontainer/devcontainer.json`, `scripts/check-gh-login.sh`,
  `scripts/test-check-gh-login.sh`, `scripts/fixtures/check-gh-login.txt`, `nuc.toml`
- The proposed ADR `docs/adr/SEC-no-gh-login-in-container.md`.
- The maintainer's uncommitted diff of `.devcontainer/devcontainer.json`: take it over, do not
  write it again.

## Blocked by

- None (can start immediately)

## Mode

with the human. The change starts from the maintainer's uncommitted edit, and the demo needs a
rebuild of the container, after which a session in it can no longer push.
