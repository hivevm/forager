# OPS-toolchain-steps-as-check-tables: The toolchain is pinned stable Rust with its cargo tools, the wasm-bindgen CLI, and the ShellCheck and jscpd release binaries, installed by `scripts/install-tools.sh` before `nuc gate`, whose `[[check]]` tables run each step, the shell lint among them

- **Status:** 🟡 proposed
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** `rust-toolchain.toml`, `.cargo/`, `rustfmt.toml`, `Cargo.toml`, `Cargo.lock`, `clippy.toml`, `crates/engine/clippy.toml`, `crates/label/clippy.toml`, `crates/symbolize/clippy.toml`, `deny.toml`, `scripts/install-tools.sh`, the installer of pinned release binaries it uses `scripts/lib/install.sh`, the `[[check]]` tables of `nuc.toml` that run the shell lint, `scripts/test-fuzz.sh`, `scripts/test-report-duplication.sh`, `scripts/check-rust.sh`, and `scripts/check-browser.sh`, the sensors of Forager's own that a `[[check]]` table of `nuc.toml` runs (`scripts/report-diagnostics-untested.sh`, `scripts/report-duplication.sh`) and their self-tests, the slow sensors `scripts/fuzz.sh` and `scripts/mutants.sh` with their self-tests `scripts/test-fuzz.sh` and `scripts/test-mutants.sh` and the fuzz targets `fuzz/`, `.jscpd.json`, the `postCreateCommand` of `.devcontainer/devcontainer.json`, the steps of `.github/workflows/checks.yml` that install and cache the tools, the scheduled workflows of the slow sensors (`.github/workflows/fuzz.yml`, `.github/workflows/mutants.yml`), and the **Build, Test & Run** section of `README.md`
- **Supersedes:** [OPS-toolchain-gated-by-nuc](OPS-toolchain-gated-by-nuc.md)
- **Role:** toolchain

## Context

OPS-toolchain-gated-by-nuc decided the toolchain on 2026-12-26, and its *Context* still holds.
A survey of the bash scripts of the projects on the template, on 2027-01-01, asked Forager to
thin its own (#253). Two of its points move that ADR.

**The order of the steps.** `scripts/check-toolchain.sh` installs the tools and then runs five
steps in an order, since `nuc gate` starts its tables side by side. It holds 79 lines, and its
self-test 109. nuc 0.14.0 gave a `[[check]]` table three keys that the script predates:

- `files`, git pathspecs whose files `nuc gate` appends to `run`, as `git ls-files` lists them.
  The old ADR kept the shell lint in the script because a table runs no pipe, so a table would
  have listed every script by name. `files` lists them.
- `alone = true`, which starts a check only once every other check has ended, and nothing beside
  it. The browser check must not run beside `scripts/check-rust.sh`, since both may build the
  bundle. It is the only step whose order matters once the tools are there.
- `sensor = true`, which no step here needs.

**The install in the gate.** The script installs the tools before its steps. The Dev Container
runs `scripts/install-tools.sh` in its `postCreateCommand`. The job `checks` runs it in a step
before `nuc gate`, since the shell lint needs ShellCheck from the start. So the install inside the
gate installs nothing in either place, but after a move of a pin in an existing container.

**The installers.** `scripts/install-shellcheck.sh` and `scripts/install-jscpd.sh` are about 50
lines each. Each parses `--root` it does not need, picks an asset and a digest by the platform,
and calls `install_release` of `scripts/lib/install.sh`. Nobody runs them but
`scripts/install-tools.sh`. A Dev Container Feature of devcontainers-extra installs ShellCheck at
a pinned version, but checks no digest. No Feature installs jscpd. CI runs no Dev Container, so
it needs the script either way.

This ADR restates every clause of OPS-toolchain-gated-by-nuc in its wording, but these:

- clause 2, where `scripts/install-tools.sh` pins ShellCheck and jscpd itself;
- clause 3, where the gate installs nothing and a table runs each step;
- clause 4, where the shell lint is a table;
- the *Applies to*, the *Alternatives*, the *Consequences*, and the *Enforcement*, for the same.

## Decision

We will build, test, and lint with the pinned tools `scripts/install-tools.sh` installs before
`nuc gate` runs, with a `[[check]]` table of `nuc.toml` for each step, and with every sensor
`nuc gate` runs:

1. **Rust.** `rust-toolchain.toml` pins stable Rust, 1.99.1 at setup, with the components
   `rustfmt` and `clippy` and the target `wasm32-unknown-unknown`. The workspace uses edition 2024.
2. **Tools.** `scripts/install-tools.sh` installs these, and skips a tool already at its version:
   - the toolchain of `rust-toolchain.toml`, with rustup;
   - `cargo-deny` at the version the script names, by `cargo install --locked`;
   - the `wasm-bindgen` CLI at the version of the `wasm-bindgen` crate in `Cargo.lock`, by
     `cargo install --locked`;
   - ShellCheck at the version the script names, by clause 4;
   - jscpd at the version the script names, by clause 5.
3. **Where it runs.** The Dev Container runs `scripts/install-tools.sh` in its `postCreateCommand`.
   The job `checks` of `checks.yml` runs it in a step before `nuc gate`, and caches `~/.cargo/bin`
   with `actions/cache`. `nuc gate` does not run it. A `[[check]]` table of `nuc.toml` runs each
   of these steps:
   1. the shell lint of clause 4;
   2. `scripts/test-fuzz.sh`;
   3. `scripts/test-report-duplication.sh`;
   4. `scripts/check-rust.sh`;
   5. `scripts/check-browser.sh`, with `alone = true`, so that it starts once every other check
      has ended.
4. **ShellCheck.** The shell lint is ShellCheck alone, with `-x`, over every shell script git
   lists: each `*.sh` file and the hooks under `.githooks/`, but their blob lists. Its table names
   them by `files`, and adds no rule of its own. The ShellCheck it runs is the release binary of
   the version `scripts/install-tools.sh` names, 0.11.0:
   - the script downloads it from the `koalaman/shellcheck` release on GitHub, through
     `scripts/lib/install.sh`;
   - the script refuses the download unless its SHA-256 matches the digest it pins per platform,
     checked by `scripts/lib/install.sh`.
5. **jscpd.** The duplication sensor, locally and in CI, must run jscpd's static Linux release
   binary of the version `scripts/install-tools.sh` names, 5.4.3:
   - the script downloads the `linux-x64-musl` or `linux-arm64-musl` archive from the
     `kucherenko/jscpd` release on GitHub, through `scripts/lib/install.sh`;
   - the script refuses the download unless its SHA-256 matches the digest it pins per platform,
     checked by `scripts/lib/install.sh`;
   - the sensor installs nothing. It fails on a jscpd of another version than the pin.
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
- a platform other than Linux on x86_64 or aarch64, where `scripts/install-tools.sh` fails for
  ShellCheck and jscpd and names the platform;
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

- The alternatives of OPS-toolchain-in-one-ci-job, of OPS-toolchain-run-by-nuc-gate, and of
  OPS-toolchain-gated-by-nuc to the tools, the pins, the one CI job, and the sensors still hold.
  Those on where the shell lint runs are answered below.
- **Keep `scripts/check-toolchain.sh`** — the gate installs a moved pin by itself, in a container
  created before the move. But the script and its self-test are 188 lines that order five steps,
  of which one needs an order. The Dev Container and CI install before the gate already.
- **Keep the script for the install and the order, and move only the shell lint to a table** — the
  gate still installs a moved pin. But the lint would then run beside the install, and might run
  before ShellCheck is there. So it needs the install before the gate anyway, as every other
  step does once the script goes.
- **`alone = true` on `scripts/check-rust.sh` too** — both would then run after the rest, in the
  order of the file. But `scripts/check-rust.sh` is the slowest check, and nothing beside it
  builds the bundle. The gate would take its whole time on top of the others.
- **Keep `scripts/install-shellcheck.sh` and `scripts/install-jscpd.sh`** — each tool has a script
  of its own to run by hand. Nobody runs one but `scripts/install-tools.sh`, and each repeats the
  parsing of arguments the other holds.
- **The Dev Container Feature of devcontainers-extra for ShellCheck** — it pins a version, but it
  checks no digest, and CI, which runs no container, would still need the script. No Feature
  installs jscpd.

## Sources / Prior art

- The *Sources* of OPS-toolchain-in-one-ci-job, of OPS-toolchain-run-by-nuc-gate, and of
  OPS-toolchain-gated-by-nuc.
- Issue #253, the survey of the bash scripts of the projects on the template, 2027-01-01.
- The `README.md` of hivevm/nuc-tools at v0.16.14, section on `nuc.toml`: `files`, `sensor`, and
  `alone`, from 0.14.0, and the ADR of that repository on its command line, clause 9, which
  decides that no other check runs while a check with `alone = true` runs.
- devcontainers-extra/features, `src/shellcheck`, read 2027-01-01: the Feature installs
  `koalaman/shellcheck` through its `gh-release` Feature at a version it takes as an option, and
  checks no digest. The repository holds no Feature for jscpd.

## Consequences

- Positive: `scripts/check-toolchain.sh`, its self-test, and two installers go, about 290 lines of
  Forager's own scripts. Each step shows as a check of its own in the gate's report.
- Positive: the shell lint, the fuzz self-test, and the duplication self-test run beside the Rust
  build, and no longer before it.
- Positive: a new script under any path is linted as soon as git lists it, untracked ones that git
  does not ignore among them.
- Negative / trade-offs: the gate no longer installs a moved pin. In a container created before
  the move, the gate runs the old tool until someone runs `scripts/install-tools.sh`. rustup
  installs a moved Rust toolchain by itself, and CI installs every pin before its gate. The
  duplication sensor fails on a jscpd of another version and names the installer. A moved
  ShellCheck or cargo-deny pin can pass locally and fail in CI.
- Negative / trade-offs: the browser check runs with nothing beside it, and adds its whole time to
  the gate's. In the Dev Container it returns at once. In CI it builds the bundle first.
- Negative / trade-offs: a ShellCheck of another version on `PATH` lints without a word, as
  before. Where no ShellCheck is on `PATH`, the local gate fails.
- Follow-ups:
  - the other ADRs in force whose text names `scripts/check-toolchain.sh`, such as
    IR-c-ports-in-one-crate. The hand-off of this change lists them;
  - whether the template carries the rules of the bash floor and the root again, in nuc
    (hivevm/nuc-tools#218);
  - the names `sensor-<name>.sh` again, once nuc knows NUC-checks-run-by-nuc.

## Enforcement

- The golden path's tests cite this ADR with a `Verifies:` marker.
- The tables of `nuc.toml` that run the shell lint and the five steps cite this ADR with
  `Verifies:`. nuc's tests hold `files` and `alone`; the tables hold the form.
- The rule `github/check-lists` of nuc holds that each job of `checks.yml` runs `nuc gate --ci`
  and that the required checks of `CONTRIBUTING.md` name the job. The rule `checks/declared`
  holds that the job runs each table.
- `scripts/install-tools.sh` fails on a digest of ShellCheck or jscpd that does not match, through
  the `sha256sum --check` of `scripts/lib/install.sh`.
- `scripts/test-report-duplication.sh` decides that the sensor names both places of a clone in a
  fixture of Rust and of bash, and exits 0 with clones found. It also decides that the sensor
  fails on a jscpd of another version than the pin. It cites this ADR with `Verifies:`.
- `the_crates_that_port_mapservers_drawing_ban_what_the_workspace_bans` in
  `crates/arch-test/tests/dependencies.rs` decides that the `clippy.toml` of `engine`, `label`, and
  `symbolize` holds the workspace's lists with the min and max bans added, and that no other
  crate carries one. It cites this ADR with `Verifies:`.

**Not mechanically decidable:** that the ShellCheck on `PATH` is the pinned one, and that the
tools of a container are at the pins. The review of a change to a pin, to the Dev Container, or to
the CI job decides it.
