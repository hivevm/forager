#!/usr/bin/env bash
#
# Self-test of scripts/check-toolchain.sh.
#
# Each case writes a fixture root, a git repository whose scripts/ holds stand-ins of the five
# script steps, each noting its name in a log, and puts a stand-in of shellcheck on PATH that notes
# the files it is handed. It runs the check on it, and asserts the exit code, a line of its output,
# and the order of the log: the installation first, then the shell lint over the tracked scripts,
# the browser test after the Rust build, and where the installation fails, no other step.
#
# Usage:
#     scripts/test-check-toolchain.sh
# Exit code 0 when every case passes, 1 otherwise.
# Inputs: scripts/check-toolchain.sh scripts/lib/
#
# Verifies: OPS-toolchain-in-one-ci-job, OPS-toolchain-run-by-nuc-gate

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
  git -C "$dir" init -q
  git -C "$dir" add scripts
  echo "$dir"
}

# A stand-in of shellcheck that notes 'shellcheck' and each file it is handed, by name, in the log
# of the root it runs in, and fails where the root holds a file 'lint-fails'.
mkdir -p "$work/bin"
cat > "$work/bin/shellcheck" <<'STUB'
#!/usr/bin/env bash
echo shellcheck >> log
for a in "$@"; do [[ "$a" == -* ]] || echo "  $a" >> log; done
[[ ! -e lint-fails ]]
STUB
chmod +x "$work/bin/shellcheck"
export PATH="$work/bin:$PATH"
LINT="shellcheck   scripts/check-browser.sh   scripts/check-rust.sh   scripts/install-tools.sh   scripts/test-fuzz.sh   scripts/test-sensor-duplication.sh"
SCRIPTS=(test-fuzz test-sensor-duplication check-rust check-browser)

# logged <dir> — the steps the root's log noted, on one line.
logged() { tr '\n' ' ' < "$1/log"; }

d="$(root green)"
expect "every step passes" 0 "check-toolchain: passed" bash "$CHECK" --root "$d"
check "the installation runs first, the lint next, and the browser test after the Rust build" \
  test "$(logged "$d")" == "install-tools install-tools-ended $LINT ${SCRIPTS[*]} "

d="$(root install install-tools)"
expect "a failed installation fails the check" 1 "the tools did not install" \
  bash "$CHECK" --root "$d"
check "a failed installation runs no other step" \
  test "$(logged "$d")" == "install-tools install-tools-ended "

d="$(root rust check-rust)"
expect "a failed step fails the check and is named" 1 "FAILED: scripts/check-rust.sh" \
  bash "$CHECK" --root "$d"
check "the steps after a failed one still run" \
  test "$(logged "$d")" == "install-tools install-tools-ended $LINT ${SCRIPTS[*]} "

d="$(root lint)"
: > "$d/lint-fails"
expect "a ShellCheck finding fails the check and is named" 1 "FAILED: shell lint" \
  bash "$CHECK" --root "$d"
check "the steps after a failed lint still run" \
  test "$(logged "$d")" == "install-tools install-tools-ended $LINT ${SCRIPTS[*]} "

d="$(root reach)"
mkdir -p "$d/.githooks" "$d/.agents/skills/x" "$d/deep/er"
printf '#!/bin/sh\n' > "$d/.githooks/pre-push"
: > "$d/.githooks/nuc.blobs"
: > "$d/.agents/skills/x/new.sh"
: > "$d/deep/er/new.sh"
: > "$d/untracked.sh"
git -C "$d" add .githooks .agents deep
rm "$d/scripts/test-fuzz.sh"
expect "the lint reads what git tracks" 1 "FAILED: scripts/test-fuzz.sh" bash "$CHECK" --root "$d"
check "the lint reads a hook, a skill's script, and a new script anywhere, but no blob list, no file git does not track, and none the work tree lacks" \
  test "$(logged "$d")" == "install-tools install-tools-ended shellcheck   .agents/skills/x/new.sh   .githooks/pre-push   deep/er/new.sh   scripts/check-browser.sh   scripts/check-rust.sh   scripts/install-tools.sh   scripts/test-sensor-duplication.sh ${SCRIPTS[*]:1} "

d="$(root nogit)"
rm -rf "$d/.git"
expect "a root git lists no files of fails the lint rather than reading none" 1 "FAILED: shell lint" \
  bash "$CHECK" --root "$d"
check "a root git lists no files of hands ShellCheck nothing" \
  test "$(logged "$d")" == "install-tools install-tools-ended ${SCRIPTS[*]} "

expect "an argument it does not read is refused" 2 "" bash "$CHECK" --root "$d" --other

summary "Toolchain check self-test"
