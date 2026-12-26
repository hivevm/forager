#!/usr/bin/env bash
# Check: the steps that need the pinned tools, run after the tools are installed
# (OPS-toolchain-run-by-nuc-gate §3, TST-browser-test-in-ci-job).
#
# A [[check]] table of nuc.toml declares this script. Its steps run one after another, in
# this order:
#   1. scripts/install-tools.sh installs the pinned toolchain, the cargo tools, ShellCheck, and
#      jscpd; where it fails, no other step runs;
#   2. the shell lint: the pinned ShellCheck, with -x, over every shell script git tracks, each
#      '*.sh' file and the hooks under .githooks/ but their blob lists, and none git tracks but
#      the work tree lacks (OPS-toolchain-run-by-nuc-gate §4). A table of nuc.toml runs no pipe,
#      so the list of git cannot reach ShellCheck there;
#   3. scripts/test-fuzz.sh reads its fixture manifests with the pinned toolchain;
#   4. scripts/test-report-duplication.sh runs the pinned jscpd;
#   5. scripts/check-rust.sh builds, tests, and lints the workspace;
#   6. scripts/check-browser.sh, once the Rust build has ended, since both may build the bundle.
# The hooks and CI run the checks by 'nuc gate', which starts every [[check]] of nuc.toml side by
# side and knows no order between them (NUC-checks-run-by-nuc §3); the order stands here instead.
# Steps 2 to 6 all run, and the check fails where any of them fails.
#
# Usage: bash scripts/check-toolchain.sh [--root <dir>]
# The steps are the scripts under the root's scripts/, this repository unless --root names another;
# scripts/test-check-toolchain.sh passes fixtures.
# Exit code 0 when every step passes, 2 on an argument it does not read or a root that is no
# directory, 1 otherwise.
set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"
usage="scripts/check-toolchain.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

step() { printf '\n--> %s\n' "$1"; }

step "scripts/install-tools.sh"
if ! bash scripts/install-tools.sh; then
  echo "check-toolchain: the tools did not install, so no step that needs them ran" >&2
  exit 1
fi

failed=()

# shell_lint — step 2: ShellCheck over the scripts git tracks that the work tree holds.
# A list git cannot give is an error, not an empty lint.
shell_lint() {
  local f list files=()
  if ! list="$(git ls-files -z -- '*.sh' '.githooks/*' ':!:.githooks/*.blobs' | tr '\0' '\n')"; then
    echo "check-toolchain: git lists no files here, so the shell lint read none" >&2
    return 1
  fi
  while IFS= read -r f; do
    [[ -n "$f" && -f "$f" ]] && files+=("$f")
  done <<< "$list"
  if ((${#files[@]} == 0)); then
    echo "check-toolchain: no tracked shell script to lint"
    return 0
  fi
  echo "check-toolchain: ShellCheck reads ${#files[@]} tracked script(s)"
  shellcheck -x "${files[@]}"
}
step "shell lint: shellcheck -x over the tracked scripts"
shell_lint || failed+=("shell lint")

# Verifies: TST-browser-test-in-ci-job
for script in scripts/test-fuzz.sh scripts/test-report-duplication.sh scripts/check-rust.sh \
  scripts/check-browser.sh; do
  step "$script"
  bash "$script" || failed+=("$script")
done

if ((${#failed[@]})); then
  echo "check-toolchain: FAILED: ${failed[*]}" >&2
  exit 1
fi
echo "check-toolchain: passed (the tools, the shell lint, and 4 steps)."
