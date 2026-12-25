# The green commits sensor runs no documentation check on a commit of v0.15.0

**Observed:** the take-up of NUC v0.15.0 (2026-12-25). `scripts/sensor-green-commits.sh` runs the
commit's own `scripts/check-docs.sh` as its fast check `docs`. A commit that does not have that
script is not checked for it. v0.15.0 removes the script, and `nuc check` holds its rules. On
every commit from the take-up on, the sensor runs no documentation check and reports none.

**Where:** the arrays `labels`, `scripts`, and `inputs` of `scripts/sensor-green-commits.sh`, and
its self-test `scripts/test-sensor-green-commits.sh`.

**What a change weighs:**

- **Run `nuc check --repo <clone>`** where a commit has no `scripts/check-docs.sh` but a
  `nuc.toml`. It holds every rule the commit's `nuc.toml` turns on, not only the documentation
  rules. A commit of an older template release is checked as that release by the installed nuc.
- **Leave it**: the hooks and CI still hold the head of a branch to `nuc check`.
