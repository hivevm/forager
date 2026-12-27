#!/usr/bin/env bash
#
# Self-test of scripts/report-handoff-tests.sh.
# Verifies: OPS-toolchain-gated-by-nuc, NUC-checks-run-by-nuc
#
# Each case builds a throwaway repository under a temporary directory: a main with a test, and a
# branch whose commits name tests on their '- Tests:' or '- Tests changed:' lines. It runs the
# sensor on it, and asserts the exit code and the line a reader would meet. A case either names a
# test the tree does not define, with its commit, or holds the sensor silent on one it does: under
# crates/ or under fuzz/, on a line indented below the Tests line, or removed by the branch and
# named on a Tests changed line. Further cases hold what it does not read: a word with one
# underscore, a path, a file's name, a word with a capital letter, and a name on another line of
# the message; and a name a Tests changed line gives that neither tree defines. The last read the
# base: origin/main where no main is, a merge commit on origin/main as CI checks out, origin/main
# ahead of a local main, no main at all, a HEAD on main, no merge base, and a root that does not
# exist.
#
# Usage:
#     scripts/test-report-handoff-tests.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/selftest.sh"
# shellcheck source-path=SCRIPTDIR source=lib/expect.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/expect.sh"
SENSOR="$ROOT/scripts/report-handoff-tests.sh"

# repo <name> — a repository whose main holds the test a_kept_test_holds in crates/, printed as
# its path; HEAD is the branch 'work', at main.
repo() {
  local d="$work/$1"
  mkdir -p "$d/crates/engine/tests"
  git -C "$d" init -q -b main
  printf '#[test]\nfn a_kept_test_holds() {}\n' > "$d/crates/engine/tests/kept.rs"
  commit "$d" "feat: the kept test"
  git -C "$d" switch -q -c work
  echo "$d"
}

# put <dir> <path> <content> — write a file of the repository.
put() {
  mkdir -p "$(dirname "$1/$2")"
  printf '%s\n' "$3" > "$1/$2"
}

# expect_sensor <exit code> <name> <dir> <needle> — run the sensor on the repository; its output
# must contain the needle, and not $REJECT when that is set (expect, scripts/lib/expect.sh).
expect_sensor() {
  expect "$2" "$1" "$4" bash "$SENSOR" --root "$3"
}

NOTHING='— nothing to report.'

# --- cases -----------------------------------------------------------------------------------

d="$(repo missing)"
put "$d" "notes.txt" "a change"
commit "$d" "docs(handoff): the change

## Proof

- Tests: a_new_test_holds, seen to fail before the change.
- Tests changed: none."
expect_sensor 0 "a test the tree does not define is named with its commit" "$d" \
  "  - a_new_test_holds — "
REJECT="a_kept_test_holds" expect_sensor 0 "the line names the commit's subject" "$d" \
  "docs(handoff): the change"

d="$(repo defined)"
put "$d" "crates/engine/tests/new.rs" $'#[test]\nfn a_new_test_holds() {}'
commit "$d" "test: the new test

- Tests: \`a_new_test_holds\`, seen to fail before the change; a_kept_test_holds, a pin."
expect_sensor 0 "a test the tree defines, in backticks or not, is not named" "$d" \
  "each of the 2 name(s) of a test on the Tests lines of 1 commit(s) since main $NOTHING"

d="$(repo fuzz)"
put "$d" "fuzz/fuzz_targets/render.rs" 'fn a_fuzz_helper_holds(data: &[u8]) {}'
commit "$d" "test: the fuzz helper

- Tests: a_fuzz_helper_holds."
expect_sensor 0 "a fn under fuzz/ counts" "$d" "each of the 1 name(s) of a test on the Tests lines of 1 commit(s) since main $NOTHING"

d="$(repo indented)"
put "$d" "notes.txt" "a change"
commit "$d" "docs(handoff): the change

- Tests: a_kept_test_holds, a pin, and
  a_second_missing_test, seen to fail before.
- Checks: the gate passed, an_unread_name_here."
expect_sensor 0 "a name on a line indented below the Tests line is read" "$d" \
  "  - a_second_missing_test — "
REJECT="an_unread_name_here" expect_sensor 0 "a name on another line of the message is not read" \
  "$d" "1 name(s) of a test"

d="$(repo removed)"
git -C "$d" rm -q crates/engine/tests/kept.rs
commit "$d" "test: the kept test goes

- Tests changed: a_kept_test_holds, removed, as the behaviour it pinned went."
expect_sensor 0 "a test the branch removed, on a Tests changed line, is not named" "$d" \
  "each of the 1 name(s) of a test on the Tests lines of 1 commit(s) since main $NOTHING"

d="$(repo removed-under-tests)"
git -C "$d" rm -q crates/engine/tests/kept.rs
commit "$d" "test: the kept test goes

- Tests: a_kept_test_holds."
expect_sensor 0 "a test the branch removed, on a Tests line, is named" "$d" \
  "  - a_kept_test_holds — "

d="$(repo changed-never)"
put "$d" "notes.txt" "a change"
commit "$d" "test: a test renamed

- Tests changed: a_test_never_written, renamed."
expect_sensor 0 "a name on a Tests changed line that neither tree defines is named" "$d" \
  "  - a_test_never_written — "

d="$(repo one-underscore)"
put "$d" "notes.txt" "a change"
commit "$d" "docs(handoff): the change

- Tests: the some_word of the list, and none_else."
expect_sensor 0 "a word with one underscore is no name of a test" "$d" "each of the 0 name(s)"

d="$(repo paths)"
put "$d" "notes.txt" "a change"
commit "$d" "docs(handoff): the change

- Tests: the target in fuzz_targets/parse_mapfile_yaml.rs, the file parse_map_file.rs,
  Some_capital_word, and a_kept_test_holds."
expect_sensor 0 "a path, a file's name, and a word with a capital letter are no name of a test" \
  "$d" "each of the 1 name(s) of a test on the Tests lines of 1 commit(s) since main $NOTHING"

d="$(repo origin)"
put "$d" "notes.txt" "a change"
commit "$d" "docs(handoff): the change

- Tests: a_new_test_holds."
git -C "$d" update-ref refs/remotes/origin/main main
git -C "$d" branch -q -D main
expect_sensor 0 "origin/main is the base where no main is" "$d" "since origin/main"

d="$(repo ci-merge)"
put "$d" "notes.txt" "a change"
commit "$d" "docs(handoff): the change

- Tests: a_new_test_holds."
git -C "$d" update-ref refs/remotes/origin/main main
git -C "$d" switch -q --detach main
git -C "$d" -c user.name=fixture -c user.email=fixture@example.invalid merge -q --no-ff \
  -m "Merge the branch" work
git -C "$d" branch -q -D main
expect_sensor 0 "a merge commit on origin/main, as CI checks out, reads the branch's commits" \
  "$d" "  - a_new_test_holds — "

d="$(repo stale-main)"
git -C "$d" switch -q main
put "$d" "crates/engine/tests/other.rs" "// a_test_later_renamed lived here"
commit "$d" "test: another branch's test

- Tests: a_test_later_renamed."
git -C "$d" update-ref refs/remotes/origin/main main
git -C "$d" reset -q --hard HEAD~1
git -C "$d" switch -q work
git -C "$d" reset -q --hard origin/main
put "$d" "notes.txt" "a change"
commit "$d" "docs(handoff): the change

- Tests: a_kept_test_holds."
REJECT="a_test_later_renamed" expect_sensor 0 "origin/main ahead of a local main is the base" \
  "$d" "each of the 1 name(s) of a test on the Tests lines of 1 commit(s) since origin/main"

d="$(repo no-main)"
git -C "$d" branch -q -m work other
git -C "$d" branch -q -D main 2> /dev/null
git -C "$d" switch -q other 2> /dev/null
expect_sensor 0 "without a main there is nothing to read" "$d" "no main and no origin/main"

d="$(repo on-main)"
git -C "$d" switch -q main
expect_sensor 0 "a HEAD on main has no commit to read" "$d" "no commit since the merge base"

d="$(repo unrelated)"
git -C "$d" switch -q --orphan alone
put "$d" "notes.txt" "a change"
commit "$d" "docs(handoff): an unrelated root"
expect_sensor 0 "a HEAD without a merge base with main has nothing to read" "$d" \
  "no merge base with main or origin/main"

expect_sensor 2 "a root that does not exist fails" "$work/no-such-root" "is not a directory"

# --- summary ---------------------------------------------------------------------------------

summary "Hand-off tests sensor self-test"
