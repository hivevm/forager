# Two accepted ADRs name the scheduled runs sensor, which is gone

**Observed:** The branch of #253 removed `.github/scripts/report-scheduled-runs.sh`, since its one
report, on 2026-12-26, led to no change. Two accepted ADRs still name it in their *Consequences*,
and the record does not edit an accepted ADR
([NUC-decisions-are-proposed-then-accepted §6](../adr/NUC-decisions-are-proposed-then-accepted.md)):

- [OPS-measurements-under-not-gates](../adr/OPS-measurements-under-not-gates.md): "a red
  measurement reaches no pull request; the scheduled runs sensor reports it on instruction." A
  human now reads the red run on the host's Actions page, or with `gh run list`.
- [SEC-no-gh-login-in-container](../adr/SEC-no-gh-login-in-container.md): the scheduled runs
  sensor among the scripts that need a login, and the follow-up on whether it needs one.

**Where:** the *Consequences* of the two ADRs. The next successor of either, or a normalization,
drops the sensor from its text.
