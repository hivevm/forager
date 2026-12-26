# Accepted ADRs still name the runner and the template's scripts that v0.15.0 removed

**Observed:** the take-up of NUC v0.15.0 (2026-12-25). The release removes `scripts/check-all.sh`
and the template's scripts under `scripts/`. `nuc gate` runs the list nuc carries and the
`[[check]]` tables of `nuc.toml` in their place. Forager kept the text of its own ADRs as it
stood. It corrected only the three links into `scripts/` that broke: OPS-dev-container-adds-rust,
OPS-parallel-sessions-capped-at-three, and OPS-measurements-are-no-gate.

The take-up of NUC v0.16.0 (2026-12-26) brings NUC-checks-run-by-nuc, the successor the template
promised. That take-up moved the citations its map allows and proposed successors for the ADRs
whose citation it could not move: OPS-measurements-are-no-gate, OPS-actions-tagged-in-adapter,
TST-browser-test-in-ci-job, and OPS-toolchain-run-by-nuc-gate. The maintainer's acceptance of
2026-12-26 had already superseded three more: the ADRs of the toolchain, of the backlog's commits,
and of the gh login.

**Where:** accepted ADRs whose text still names `scripts/check-all.sh`, its `run`,
`# Not a gate:`, and `# On instruction:` lines, or a removed template script such as
`scripts/check-docs.sh`, `scripts/check-devcontainer.sh`, or `scripts/sensor-*.sh`:

- TST-noise-measured-against-mapserver;
- OPS-container-reaches-no-engine, OPS-dev-container-adds-rust,
  OPS-parallel-sessions-capped-at-three;
- SEC-no-secrets-of-its-own, SEC-third-party-files-vendored;
- GEO-proj-ported-with-libm, IR-c-ports-in-style-ir.

Their citations of the template rest on clauses whose meaning v0.16.0 kept, so no take-up forces
their supersession.

**What a change weighs:**

- **Supersede them together**, citing NUC-checks-run-by-nuc. The record then names `nuc gate`
  and the tables of `nuc.toml`.
- **Leave them**: a reader maps the runner to `nuc gate` by the notes of v0.15.0.
