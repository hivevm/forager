# Accepted ADRs still name the runner and the template's scripts that v0.15.0 removed

**Observed:** the take-up of NUC v0.15.0 (2026-12-25). The release removes `scripts/check-all.sh`
and the template's scripts under `scripts/`. `nuc gate` runs the list nuc carries and the
`[[check]]` tables of `nuc.toml` in their place. The template keeps the text of
NUC-checks-are-bash and of 15 further `NUC-` ADRs as it stands until v0.15.1, which proposes the
successor of NUC-checks-are-bash. Forager did the same for its own ADRs. It corrected only the
three links into `scripts/` that broke: OPS-dev-container-adds-rust,
OPS-parallel-sessions-capped-at-three, and OPS-measurements-are-no-gate.

**Where:** accepted ADRs whose text names `scripts/check-all.sh`, its `run`, `# Not a gate:`, and
`# On instruction:` lines, or a removed template script such as `scripts/check-docs.sh`,
`scripts/check-devcontainer.sh`, or `scripts/sensor-*.sh`:

- OPS-toolchain-in-one-ci-job, the sensors `scripts/check-all.sh` runs and its *Applies to*;
- TST-browser-test-in-ci-job, TST-browser-test-over-webdriver,
  TST-noise-measured-against-mapserver;
- OPS-measurements-are-no-gate, whose clause 2 names the `# On instruction:` lines, which no
  check holds since v0.15.0;
- OPS-actions-by-major-tag, OPS-actions-tagged-in-adapter, OPS-backlog-commits-are-sensed,
  OPS-container-reaches-no-engine, OPS-dev-container-adds-rust,
  OPS-parallel-sessions-capped-at-three;
- SEC-gh-login-outlives-rebuilds, SEC-gh-login-stays-on-host, SEC-no-secrets-of-its-own,
  SEC-third-party-files-vendored;
- GEO-proj-ported-with-libm, IR-c-ports-in-style-ir.

**What a change weighs:**

- **Supersede them together** once the template's successor of NUC-checks-are-bash lands, citing
  it. The record then names `nuc gate` and the tables of `nuc.toml`.
- **Leave them**: a reader maps the runner to `nuc gate` by the notes of v0.15.0.
