#!/usr/bin/env bash
#
# Check: the browser example in a real browser (G-14, TST-browser-test-in-gate-job).
#
# Runs the browser test crates/dev-server/tests/browser.rs alone. It opens examples/web/ in
# headless Chrome over ChromeDriver, served by the dev server with the bundle of
# scripts/build-web.sh, and compares the canvas and the list of diagnostics with the native render.
#
# Where FORAGER_BROWSER_TEST=required, as in the job of .github/workflows/checks.yml, this
# script builds the bundle first, and a missing ChromeDriver (CHROMEWEBDRIVER, else PATH), Chrome,
# or bundle fails the test. Elsewhere, as in the Dev Container, which has no browser
# (OPS-dev-container-adds-rust), the test's cases return at once with a note on stderr, and the
# bundle is not built.
#
# Usage: bash scripts/check-browser.sh [--root <dir>]
# Exit code 0 when the test passes or does not run, 2 on an argument it does not read or a root
# that is no directory, non-zero otherwise.
set -euo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"
usage="scripts/check-browser.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

if [[ "${FORAGER_BROWSER_TEST:-}" == required ]]; then
  bash scripts/build-web.sh
fi
# One case at a time: each starts a dev server, a ChromeDriver, and a Chrome of its own.
cargo test --locked -p forager-dev-server --test browser -- --test-threads=1
