# Ticket: The `# Inputs:` lines of Forager's self-tests go

## What to build

Six self-tests under `scripts/` still carry an `# Inputs:` line:
`test-check-fuzz-variants.sh`, `test-check-guards.sh`, `test-check-toolchain.sh`,
`test-package.sh`, `test-report-diagnostics-untested.sh`, and `test-report-duplication.sh`. The
line told the runner of NUC v0.15.0 which paths a change had to touch for `nuc gate --changed` to
run the self-test. Since NUC v0.16.0, `nuc gate` runs every check `nuc.toml` declares on every
run, with `--changed` too ([NUC-checks-run-by-nuc §2](../../adr/NUC-checks-run-by-nuc.md)), and
the template dropped the line from its own self-tests. The hand-off of #238 named the lines as
inert. They prevent nothing and tell a reader something that no longer happens. No ADR and no
criterion cites them.

The session deletes the six lines, and the blank comment line beside each where it is left
doubled. The overview's sentence on `comments/width` no longer names the `# Inputs:` line among
what the rule skips.

## Acceptance criteria

- [ ] Given the tree, when `git grep -n '^# Inputs:' -- scripts/` runs, then it prints nothing.
- [ ] Given `docs/ARCHITECTURE.md`, when it is read, then it no longer names an `# Inputs:` line.
- [ ] Given the tree, when `nuc gate --verbose` runs, then every check passes and each of the six
      self-tests reports the same number of cases as before.

## Read first

- Touches: the six self-tests above, `docs/ARCHITECTURE.md` (the paragraph on the fuzz targets
  and the checks beside them)
- [NUC-checks-run-by-nuc §2](../../adr/NUC-checks-run-by-nuc.md).

## Blocked by

- None (can start immediately)

## Mode

unattended. The ticket deletes comment lines only, `nuc gate` decides each criterion, and a wrong
result costs one revert. The maintainer decides the drop at its pull request. Stop: where a
self-test or a tool is found to read the line, the session keeps it, leaves the finding here, and
hands off.
