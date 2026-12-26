#!/usr/bin/env bash
#
# Self-test of scripts/check-toolchain.sh.
#
# Each case writes a fixture root whose scripts/ holds stand-ins of the five steps, each noting its
# name in a log, runs the check on it, and asserts the exit code, a line of its output, and the
# order of the log: the installation first, the browser test after the Rust build, and where the
# installation fails, no other step.
#
# Usage:
#     scripts/test-check-toolchain.sh
# Exit code 0 when every case passes, 1 otherwise.
# Inputs: scripts/check-toolchain.sh scripts/lib/
#
# Verifies: OPS-toolchain-in-one-ci-job

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/selftest.sh"
# shellcheck source-path=SCRIPTDIR source=lib/expect.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/expect.sh"

CHECK="$ROOT/scripts/check-toolchain.sh"
STEPS=(install-tools test-fuzz test-sensor-duplication check-rust check-browser)

# root <name> [failing step...] — a fixture root with a stand-in of each step that appends its name
# to the root's log and exits 1 where it is named, printed as the root's path. The installation's
# stand-in notes its start, waits, and notes its end, so a step started beside it lands between.
root() {
  local dir="$work/$1" s
  shift
  mkdir -p "$dir/scripts"
  for s in "${STEPS[@]}"; do
    printf 'echo %s >> "%s/log"\n' "$s" "$dir" > "$dir/scripts/$s.sh"
    [[ "$s" == install-tools ]] && printf 'sleep 0.5\necho %s-ended >> "%s/log"\n' "$s" "$dir" \
      >> "$dir/scripts/$s.sh"
    [[ " $* " == *" $s "* ]] && echo "exit 1" >> "$dir/scripts/$s.sh"
  done
  : > "$dir/log"
  echo "$dir"
}

# logged <dir> — the steps the root's log noted, on one line.
logged() { tr '\n' ' ' < "$1/log"; }

d="$(root green)"
expect "every step passes" 0 "check-toolchain: passed" bash "$CHECK" --root "$d"
check "the installation runs first and the browser test after the Rust build" \
  test "$(logged "$d")" == "install-tools install-tools-ended ${STEPS[*]:1} "

d="$(root install install-tools)"
expect "a failed installation fails the check" 1 "the tools did not install" \
  bash "$CHECK" --root "$d"
check "a failed installation runs no other step" \
  test "$(logged "$d")" == "install-tools install-tools-ended "

d="$(root rust check-rust)"
expect "a failed step fails the check and is named" 1 "FAILED: scripts/check-rust.sh" \
  bash "$CHECK" --root "$d"
check "the steps after a failed one still run" \
  test "$(logged "$d")" == "install-tools install-tools-ended ${STEPS[*]:1} "

expect "an argument it does not read is refused" 2 "" bash "$CHECK" --root "$d" --other

summary "Toolchain check self-test"
