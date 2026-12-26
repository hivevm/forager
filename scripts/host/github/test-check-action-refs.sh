#!/usr/bin/env bash
#
# Self-test of scripts/host/github/check-action-refs.sh: a workflow that references its actions by
# major version tag passes, and one by commit SHA or by a full version tag fails. The forms
# themselves are decided by the tests of nuc's sensor, 'nuc sense action-refs', which the check
# runs; nuc must be on the PATH.
#
# Verifies: OPS-actions-tagged-in-adapter
# Inputs: scripts/host/github/check-action-refs.sh scripts/lib/expect.sh .agents/lib/ nuc.toml
#
# Usage:
#     scripts/host/github/test-check-action-refs.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../../.agents/lib/selftest.sh"
# shellcheck source-path=SCRIPTDIR source=../../lib/expect.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../lib/expect.sh"
CHECK="$ROOT/scripts/host/github/check-action-refs.sh"

# repo <name> <ref> — a fixture repository whose one workflow checks out by the reference, printed
# as its path.
repo() {
  local dir="$work/$1"
  mkdir -p "$dir/.github/workflows"
  git -C "$dir" init -q
  # nuc reads a tree only with a nuc.toml; the minimum of this repository's, and no rule.
  { grep '^minimum' "$ROOT/nuc.toml"; echo 'rules = []'; } > "$dir/nuc.toml"
  printf 'jobs:\n  checks:\n    steps:\n      - uses: actions/checkout@%s\n' "$2" \
    > "$dir/.github/workflows/checks.yml"
  printf 'updates:\n  - package-ecosystem: "github-actions"\n' > "$dir/.github/dependabot.yml"
  echo "$dir"
}

expect "a major version tag passes" 0 "" bash "$CHECK" --root "$(repo major v7)"
expect "a commit SHA fails" 1 "actions/checkout" \
  bash "$CHECK" --root "$(repo sha 9c091bb21b7c1c1d1991bb908d89e4e9dddfe3e0)"
expect "a full version tag fails" 1 "actions/checkout" bash "$CHECK" --root "$(repo full v7.0.1)"
expect "an argument it does not read exits 2" 2 "" bash "$CHECK" --strict

summary "Action references check self-test"
