# OPS-toolchain-gated-by-nuc: The toolchain is pinned stable Rust with its cargo tools, the wasm-bindgen CLI, and the ShellCheck and jscpd release binaries, installed by `scripts/install-tools.sh`, run by `nuc gate`, with every sensor it runs and a plain ShellCheck lint

- **Status:** ⚪ superseded by OPS-toolchain-steps-as-check-tables
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** `rust-toolchain.toml`, `.cargo/`, `rustfmt.toml`, `Cargo.toml`, `Cargo.lock`, `clippy.toml`, `crates/engine/clippy.toml`, `crates/label/clippy.toml`, `crates/symbolize/clippy.toml`, `deny.toml`, `scripts/install-tools.sh`, `scripts/install-shellcheck.sh`, `scripts/install-jscpd.sh`, the installer of pinned release binaries both use `scripts/lib/install.sh`, `scripts/check-toolchain.sh` and its self-test, `scripts/check-rust.sh`, the sensors of Forager's own that a `[[check]]` table of `nuc.toml` runs (`scripts/report-diagnostics-untested.sh`, `scripts/report-duplication.sh`) and their self-tests, the slow sensors `scripts/fuzz.sh` and `scripts/mutants.sh` with their self-tests `scripts/test-fuzz.sh` and `scripts/test-mutants.sh` and the fuzz targets `fuzz/`, `.jscpd.json`, the `postCreateCommand` of `.devcontainer/devcontainer.json`, the steps of `.github/workflows/checks.yml` that install and cache the tools, the scheduled workflows of the slow sensors (`.github/workflows/fuzz.yml`, `.github/workflows/mutants.yml`), and the **Build, Test & Run** section of `README.md`
- **Supersedes:** [OPS-toolchain-run-by-nuc-gate](OPS-toolchain-run-by-nuc-gate.md)
- **Role:** toolchain

## Context

OPS-toolchain-run-by-nuc-gate decided the toolchain on 2026-12-26, and its *Context* still holds.
The take-up of NUC v0.16.0 the same day moved two of its forces.

**The names of the sensors.** NUC-checks-run-by-nuc supersedes `NUC-checks-are-bash`. Under nuc
0.13.0, the rule `traceability/sensor-tests` wants the self-test of each `scripts/sensor-<name>.sh`
to cite `NUC-checks-are-bash`, and two other rules fail that citation once it is superseded. No
`Verifies:` line passes all three (hivevm/nuc-tools#229, point 1). Step 7 of the release notes
renames each sensor of a project's own `scripts/report-<name>.sh`, and its self-test
`scripts/test-report-<name>.sh`. The take-up did so. The old ADR names the two sensors and the
self-test of the duplication sensor by their old paths, in its *Applies to*, its *Decision*, and
its *Enforcement*.

**The base image.** The old ADR left the other tools of the base image to `NUC-checks-are-bash`,
which named what the template's scripts need. NUC-checks-run-by-nuc §6 names that list now.

This ADR restates every clause of OPS-toolchain-run-by-nuc-gate in its wording, but these:

- the paths of the two sensors and of the duplication sensor's self-test, in the *Applies to*,
  clauses 3 and 8, and the *Enforcement*;
- the clause the *Out of scope* cites for the tools of the base image;
- the *Alternatives*, which cite NUC-checks-run-by-nuc for the self-tests and add the alternative
  of the old names, and the follow-ups of the *Consequences*, of which the first is now due.

## Decision

We will build, test, and lint with the pinned tools `scripts/install-tools.sh` installs, run by
`nuc gate` through the `[[check]]` tables of `nuc.toml`, with every sensor `nuc gate` runs:

1. **Rust.** `rust-toolchain.toml` pins stable Rust, 1.99.1 at setup, with the components
   `rustfmt` and `clippy` and the target `wasm32-unknown-unknown`. The workspace uses edition 2024.
2. **Tools.** `scripts/install-tools.sh` installs these, and skips a tool already at its version:
   - the toolchain of `rust-toolchain.toml`, with rustup;
   - `cargo-deny` at the version the script names, by `cargo install --locked`;
   - the `wasm-bindgen` CLI at the version of the `wasm-bindgen` crate in `Cargo.lock`, by
     `cargo install --locked`;
   - ShellCheck, through `scripts/install-shellcheck.sh`;
   - jscpd, through `scripts/install-jscpd.sh`.
3. **Where it runs.** The Dev Container runs `scripts/install-tools.sh` in its `postCreateCommand`.
   The job `checks` of `checks.yml` runs it in a step before `nuc gate`, and caches `~/.cargo/bin`
   with `actions/cache`. `scripts/check-toolchain.sh`, one `[[check]]` table, runs it too. It then
   runs in this order, since `nuc gate` starts its tables side by side:
   1. the shell lint of clause 4;
   2. `scripts/test-fuzz.sh`;
   3. `scripts/test-report-duplication.sh`;
   4. `scripts/check-rust.sh`;
   5. `scripts/check-browser.sh`.
4. **ShellCheck.** The shell lint is ShellCheck alone, with `-x`, over every shell script git
   tracks: each `*.sh` file and the hooks under `.githooks/`, but their blob lists. It runs as the
   first step of `scripts/check-toolchain.sh` after the install, locally and in CI, and adds no
   rule of its own. The ShellCheck
   it runs is the release binary of the version `scripts/install-shellcheck.sh` names, 0.11.0:
   - the script downloads it from the `koalaman/shellcheck` release on GitHub, through
     `scripts/lib/install.sh`;
   - the script refuses the download unless its SHA-256 matches the digest it pins per platform,
     checked by `scripts/lib/install.sh`.
5. **jscpd.** The duplication sensor, locally and in CI, must run jscpd's static Linux release
   binary of the version `scripts/install-jscpd.sh` names, 5.4.3:
   - the script downloads the `linux-x64-musl` or `linux-arm64-musl` archive from the
     `kucherenko/jscpd` release on GitHub, through `scripts/lib/install.sh`;
   - the script refuses the download unless its SHA-256 matches the digest it pins per platform,
     checked by `scripts/lib/install.sh`.
6. **Commands.** `scripts/check-rust.sh` runs every build, test, and lint command of the workspace.
   It must run these in this order:
   1. `cargo fmt --all --check`;
   2. `cargo clippy --workspace --all-targets -- -D warnings`, with `clippy::too_many_lines` and
      `clippy::cognitive_complexity` warned in the workspace lints;
   3. `cargo test --workspace`;
   4. `cargo build` for `wasm32-unknown-unknown` of every crate that must run in the browser;
   5. `wasm-bindgen --target web` on the browser bindings, and a check of the gzipped `.wasm`
      against Q-5;
   6. `cargo deny check`.

   Other ADRs add steps of their own to the script.
7. **Clippy's configuration.** `clippy.toml` holds the workspace's lists. The `clippy.toml` of
   `crates/engine`, `crates/label`, and `crates/symbolize` must hold the same lists, with the bans
   of `min` and `max` of `f64` and `f32` added. No other crate carries a `clippy.toml` of its own.
8. **Sensors.** The sensors of this ADR are the slow ones below and every sensor `nuc gate`
   runs. That is each sensor of the list nuc carries, and each sensor script a `[[check]]` table
   runs. A sensor that runs only on a human's instruction is none of them. By kind:
   - Behaviour: `cargo test`, whose tests cite goals and ADRs with `// Verifies:`.
   - Maintainability: the clippy lints above and rustc's `dead_code`, made errors by
     `-D warnings`, and the sensors above, nuc's tests-kept sensor among them.
   - Duplication: `scripts/report-duplication.sh` runs jscpd on the tracked Rust and bash files.
     It reports each clone with its two places, and fails on no count.
     `.jscpd.json` holds its formats, paths, and minimum clone size.
   - Architecture fitness: the dependency test of
     [ARCH-crates-as-ports-and-adapters](ARCH-crates-as-ports-and-adapters.md).
   - Slow, in scheduled workflows of their own:
     - `mutants.yml` runs `cargo-mutants` by `scripts/mutants.sh`;
     - `fuzz.yml` runs the fuzz targets of Q-3 under `fuzz/` with `cargo-fuzz` by
       `scripts/fuzz.sh`, on a nightly toolchain installed for that run.

**Out of scope:**

- the crates the code depends on, each chosen by the ADR that first needs it;
- releasing crates;
- how the wasm32 renders of G-9 run, which
  [TST-wasm-renders-in-wasmi](TST-wasm-renders-in-wasmi.md) decides;
- a platform other than Linux on x86_64 or aarch64, where `scripts/install-shellcheck.sh` and
  `scripts/install-jscpd.sh` fail and name the platform;
- the other tools of the base image, which
  [NUC-checks-run-by-nuc §6](NUC-checks-run-by-nuc.md) leaves to it;
- when the ShellCheck or jscpd pin moves. A move changes the script's version and digests, and
  fixes the findings of the new version in the same change;
- what each sensor reports, which the ADR or change that adds it decides;
- turning the duplication sensor into a check that fails, by `--threshold` or a baseline, which
  a later decision takes once its reports have been read;
- jscpd's semantic, language-server, and MCP modes.

## Latitude

None.

## Alternatives considered

- The alternatives of OPS-toolchain-in-one-ci-job to the tools, the pins, and the one CI job, and
  those of OPS-toolchain-run-by-nuc-gate below, still hold.
- **Keep the names `sensor-<name>.sh`** — the name says what the script is. But under nuc 0.13.0
  no `Verifies:` line of its self-test passes `traceability/sensor-tests`,
  `traceability/citations`, and `docs/adr-refs` at once, and NUC-checks-run-by-nuc §1 keeps every
  rule of the list on. The names come back once nuc knows the successor
  (hivevm/nuc-tools#229).
- **Keep `scripts/check-shell.sh` with its four rules** — the rules of the bash floor and the root
  hold the scripts that source `.agents/lib/`, and the bans catch two faults of portability and
  of load. But the template dropped the first two with v0.15.0, no finding of any of the four is
  recorded since 2026-11-19, and the lint and its self-test are the largest scripts of Forager's
  own tooling.
- **Plain ShellCheck and a small script for the `sed -i` and `grep -q` bans** — keeps the two rules
  that ShellCheck lacks, at one more check and self-test. Not chosen by the maintainer.
- **Keep the shell lint's version check** — `check-shell.sh` named a ShellCheck of another version
  and failed in CI. A step that only runs ShellCheck has no place for it. The install of step 2
  runs before the lint, in CI and on the container's creation, so both run the pinned version.
- **A `[[check]]` table of its own for the lint** — it would run beside the Rust step instead of
  before it. But a table runs no pipe, so it would list every script by name, and a new script
  would go unlinted until someone added it.
- **A script of its own for the lint, run by a table** — beside the Rust step too, but one more
  script and its self-test, for a step of a few lines.
- **Keep the green commits, refactor tests, and backlog commits sensors** — each reports and fails
  nothing. Together they found three things that led to a change, and the green commits sensor
  needed more fixes than it found faults.
- **Name each sensor script in this ADR** — the old ADR named them in its *Applies to* and the
  runner's `run` lines. A sensor nuc adds or drops would then supersede this ADR.

## Sources / Prior art

- The *Sources* of OPS-toolchain-in-one-ci-job and of OPS-toolchain-run-by-nuc-gate.
- The release notes of NUC v0.15.0 and its take-up in pull request #231.
- The release notes of NUC v0.16.0, step 7, and hivevm/nuc-tools#229.
- The design revision of 2026-12-26: the histories of the sensors, the run of `nuc gate --verbose`
  at ccf860dc, and the CI run of that commit.

## Consequences

- Positive: about 1,900 lines of Forager's own scripts, self-tests, tables, and copied libraries
  go. A take-up no longer merges a shell lint by hand.
- Positive: a sensor joins or leaves this ADR once `nuc gate` runs it or stops, without a
  supersession.
- Negative / trade-offs: nothing fails a script that sources `.agents/lib/` but stops above
  bash 4.4, a script without `enter_root`, a `sed -i`, or a pipe into `grep -q`. The review sees
  them, or nothing does.
- Negative / trade-offs: a ShellCheck of another version on `PATH` lints without a word, for
  example in a container created before ShellCheck came from the release. Where no ShellCheck is
  on `PATH`, the local gate fails, where the old lint skipped itself outside CI. The lint adds
  about 15 s before the Rust build of `scripts/check-toolchain.sh`, the slowest check.
- Negative / trade-offs: the review no longer gets a list of the commits that fail a fast check,
  of the refactors that change a test, or of the backlog entries that share a commit.
- Negative / trade-offs: a sensor of Forager's own is named `report-` for a rule of nuc, not for
  what it is.
- Follow-ups:
  - the other ADRs in force whose text names the removed runner, now that NUC v0.16.0 has
    released NUC-checks-run-by-nuc. The backlog entry on them lists them;
  - whether the template carries the rules of the bash floor and the root again, in nuc
    (hivevm/nuc-tools#218);
  - the names `sensor-<name>.sh` again, once nuc knows NUC-checks-run-by-nuc.

## Enforcement

- The golden path's tests cite this ADR with a `Verifies:` marker.
- The rule `github/check-lists` of nuc holds that each job of `checks.yml` runs `nuc gate --ci`
  and that the required checks of `CONTRIBUTING.md` name the job.
- `scripts/test-check-toolchain.sh` decides that `scripts/check-toolchain.sh` runs the install
  first and the five steps after it, in their order. It also decides which files the shell lint
  hands ShellCheck. A hook, a skill's script, and a new script anywhere are among them. A blob
  list, a file git does not track, and one the work tree lacks are not. Where git lists no files,
  the lint fails. It cites this ADR with
  `Verifies:`.
- `scripts/install-shellcheck.sh` and `scripts/install-jscpd.sh` fail on a digest that does not
  match, through the `sha256sum --check` of `scripts/lib/install.sh`.
- `scripts/test-report-duplication.sh` decides that the sensor names both places of a clone in a
  fixture of Rust and of bash, and exits 0 with clones found. It cites this ADR with `Verifies:`.
- `the_crates_that_port_mapservers_drawing_ban_what_the_workspace_bans` in
  `crates/arch-test/tests/dependencies.rs` decides that the `clippy.toml` of `engine`, `label`, and
  `symbolize` holds the workspace's lists with the min and max bans added, and that no other
  crate carries one. It cites this ADR with `Verifies:`.

**Not mechanically decidable:** that the ShellCheck on `PATH` is the pinned one. The review of a
change to the Dev Container or to the CI job decides it.
