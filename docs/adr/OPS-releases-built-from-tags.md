# OPS-releases-built-from-tags: A release tag on main builds the CLI, the bundle, and the demo in a workflow, which attaches them to the host's release

- **Status:** 🟢 accepted
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** `.github/workflows/release.yml`, `not_gates` of `nuc.toml`, `scripts/package.sh` and its self-test `scripts/test-package.sh`, the names of the release's assets, and the line of each release in `crates/cli/tests/conformance/fidelity.txt`
- **Extends:** NUC-host-is-an-adapter §4

## Context

Forager has no release yet. `scripts/package.sh` packs the CLI's archive and the browser
bindings' package with the notices they must carry (Q-6), and its header says that nothing is
published. The human wants the browser build on the project's web site, `hivevm.org`. That site
is a Hugo site in the repository `hivevm/hivevm.github.io`, which deploys to GitHub Pages on every
push to its `main` and on a run started by hand.

A page cannot load the wasm of a GitHub release from the browser. A release asset redirects to a
host that sends no CORS header, and it is served as `application/octet-stream`, where
`WebAssembly.instantiateStreaming` needs `application/wasm`. The site must serve the files itself.
So the site's build has to fetch them, and the release is the unit it fetches.

Three things already tie to a release tag `v<semver>`:

- the fidelity record `crates/cli/tests/conformance/fidelity.txt`, to which each release adds its
  line (Q-4);
- the freeze of the schema files of IR-schema-per-format-version;
- the semantic version of the workspace in `Cargo.toml`.

NUC-host-is-an-adapter §4 has every workflow run the checks by `nuc gate --ci`. The rule
`github/check-lists` exempts a workflow that `nuc.toml` names under `not_gates`.
OPS-measurements-under-not-gates uses that list for the scheduled measurements. A release
workflow is no gate either: it runs once per tag, on a commit whose checks ran on its push to
`main`.

## Decision

We will build each release in a workflow that a tag `v<semver>` on `main` starts. It attaches
the CLI, the browser bindings' package, and the demo to the host's release.

1. **Cut.** Only a human tags a release. The tag must be annotated. Its annotation must say what
   changed. The host's release carries the annotation as its notes.
2. **Release pull request.** Before the tag, a pull request must prepare the release:
   - `version` of `[workspace.package]` in `Cargo.toml` must name the version of the tag;
   - `fidelity.txt` must hold the tag's line, with the counts the harness reports at that pull
     request.
3. **Workflow.** `.github/workflows/release.yml` must run on the push of a tag `v*.*.*`. Before it
   builds, it must refuse the tag when any of these fails:
   - the tag is annotated;
   - the tag's commit is on `main`;
   - the checks workflow passed on the tag's commit;
   - the tag names the version of `Cargo.toml`;
   - `fidelity.txt` holds the tag's line.
4. **Build.** The workflow must build the assets by `scripts/package.sh`. It must not build them by
   commands of its own.
5. **Assets.** The release must carry these three archives, named so:
   - `forager-<version>-x86_64-unknown-linux-gnu.tar.gz`, the CLI;
   - `forager-web-<version>.tar.gz`, the wasm and its JavaScript glue;
   - `forager-demo-<version>.tar.gz`, the page of `examples/web/` with its files, the bundle under
     `pkg/`.

   Each archive must carry the notices and the licences, as `scripts/package.sh` checks them.
6. **Not a gate.** `nuc.toml` must name `.github/workflows/release.yml` under `not_gates`.
7. **The site.** The site's build may fetch `forager-demo-<version>.tar.gz` of a release and serve
   its files. A change of an asset's name must be a change of this ADR.

**Out of scope:**

- the site's own workflow and pages, which its repository decides;
- a release for another target than `x86_64-unknown-linux-gnu`;
- a publication to crates.io or npm, which `publish = false` keeps out;
- signatures and provenance attestations of the assets.

## Alternatives considered

- **Forager deploys its own Pages site.** It would serve the demo at `hivevm.github.io/forager/`
  without a release. The human keeps the project's pages in the one Hugo site, so a second site
  would split them.
- **The site builds the bundle from Forager's source.** It needs the pinned Rust toolchain and the
  wasm-bindgen CLI in a second repository. The two would drift, and the site would serve a build
  that no check of Forager ran on.
- **A release built by hand.** A human runs `scripts/package.sh` and uploads the archives. It
  needs no workflow. It builds on a machine nobody else sees, and nothing holds the preconditions
  of clause 3.
- **The site's page loads the release asset directly.** The browser refuses it, as the Context
  says.
- **A workflow that runs `nuc gate` before it builds.** It repeats the checks that ran on the
  push to `main`, for an hour. Clause 3 reads their result instead.
- **A release tool, such as cargo-dist or release-plz.** It brings installers, a changelog, and
  version bumps, none of which Forager needs. It is one more tool to pin.

## Sources / Prior art

- GitHub, *About releases* —
  <https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases>.
- GitHub CLI manual, `gh release create` — <https://cli.github.com/manual/gh_release_create>:
  `--verify-tag` and `--notes-from-tag`.
- GitHub, *Events that trigger workflows*, `push` with `tags` —
  <https://docs.github.com/en/actions/writing-workflows/choosing-when-your-workflow-runs/events-that-trigger-workflows#push>.
- MDN, `WebAssembly.instantiateStreaming()` —
  <https://developer.mozilla.org/en-US/docs/WebAssembly/Reference/JavaScript_interface/instantiateStreaming_static>:
  the response must carry `application/wasm`.

## Consequences

- Positive: the site shows the browser build of a release that the checks passed on (G-9, G-14).
- Positive: every published archive carries the notices and the licences (Q-6).
- Positive: the first tag starts the fidelity floor of Q-4 and the freeze of the schema files.
- Negative: the workflow holds a token that may write releases. It runs only on a tag, which
  only a human with write access pushes.
- Negative: the site fetches a release only on a run started by hand, so it may show an older
  release for a while.
- Follow-ups: the site's workflow fetches the demo archive, in the site's repository.

## Enforcement

`scripts/test-package.sh` checks that `scripts/package.sh` writes the three archives of clause 5,
named by the version and, for the CLI, by the host's target. It checks that each carries the
notices and the licences, and that the demo holds the page and the bundle under `pkg/`. Its
comment cites this ADR with `Verifies:`. The rule `github/check-lists` of `nuc` fails on a
workflow that runs its own commands and is not named under `not_gates` (clause 6).

**Not mechanically decidable:** clauses 1, 2, 3, 4, and 7, and the target
`x86_64-unknown-linux-gnu` of clause 5, which the runner of the workflow decides. The workflow
runs only on a pushed tag, so no check runs it before the release. The review of the release pull
request holds that the workflow refuses each tag of clause 3 and builds by `scripts/package.sh`
alone. The review holds that the version and the line of `fidelity.txt` match the tag.
