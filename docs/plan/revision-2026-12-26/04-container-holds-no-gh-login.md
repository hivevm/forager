# Ticket: The Dev Container holds no GitHub CLI login

## What to build

The Dev Container binds no `gh` configuration of the host, creates no host directory for one,
and runs no `gh auth setup-git`. The maintainer's change to `.devcontainer/devcontainer.json`,
which removes the mount of `~/.config/gh-devcontainer` and is still uncommitted in the main
checkout, lands here. The `initializeCommand` entry `gh`, the `postCreateCommand` entry `gh-git`,
and the comment above `mounts` go too. `scripts/check-gh-login.sh`, its self-test
`scripts/test-check-gh-login.sh`, and its table `scripts/fixtures/check-gh-login.txt` go. The
proposed ADR SEC-no-gh-login-in-container decides this. The maintainer decided it on 2026-12-26.

The comment on the `github-cli` Feature no longer calls `gh` the git credential helper. The
Feature stays, for a login the harness lends. `scripts/lib/rows.sh` and its self-test
`scripts/test-rows.sh` go too: once ticket 01 and this one have landed, no other script sources
the library. `scripts/lib/check.sh` stays: `scripts/check-fuzz-variants.sh` sources it.

## Acceptance criteria

- [ ] Given `.devcontainer/devcontainer.json` after the change, when it is read, then no mount
      targets `/home/vscode/.config/gh`, and neither `initializeCommand` nor `postCreateCommand`
      names `gh`.
- [ ] Given the tree, when `git ls-files scripts/` runs, then it lists none of the check, its
      self-test, its table, `lib/rows.sh`, and `test-rows.sh`, and `nuc.toml` runs none of them.
- [ ] Given the tree, when `git grep -n` runs for `gh-devcontainer` and for each removed path, then
      no file outside `docs/adr/` and `docs/plan/` names it.
- [ ] Given the tree, when `nuc gate` runs, then every check passes, the rules `devcontainer/*`
      included.
- [ ] Given a container rebuilt from the change, when the maintainer looks in it, then
      `/home/vscode/.config/gh` holds no `hosts.yml`, and `gh auth status` with `GH_CONFIG_DIR`
      unset reports no login (demo).

## Read first

- Touches: `.devcontainer/devcontainer.json`, `scripts/check-gh-login.sh`,
  `scripts/test-check-gh-login.sh`, `scripts/fixtures/check-gh-login.txt`, `scripts/lib/rows.sh`,
  `scripts/test-rows.sh`, `nuc.toml`
- `nuc.toml` is shared with tickets 01, 02, and 03, which land first.
- The proposed ADR `docs/adr/SEC-no-gh-login-in-container.md`.
- The maintainer's uncommitted diff of `.devcontainer/devcontainer.json`: take it over, do not
  write it again.

## Blocked by

- docs/plan/revision-2026-12-26/03-shell-lint-is-shellcheck.md

## Mode

with the human. The change starts from the maintainer's uncommitted edit, and the demo needs a
rebuild of the container, after which a session in it can no longer push.
