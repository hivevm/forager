#!/usr/bin/env bash
#
# Sensor: the tests a branch's commit messages name that the tree does not define (the hand-off's
# Proof, .agents/skills/review/handoff.md).
#
# Reads the messages of the commits from the merge base with main to HEAD: of main and origin/main,
# the one whose merge base with HEAD is the later, so that a local main behind the remote's reads no
# other branch's commits, and origin/main alone in a checkout of CI. On each message's '- Tests:'
# and '- Tests changed:' lines, and the lines indented below them, it takes each name of a Rust
# test: a word of lower case letters and digits joined by at least two underscores, such as
# a_ring_is_kept, in backticks or not, and not part of a path, a file's name, or a word with a
# capital letter. It names each that no 'fn <name>' defines in a .rs file under crates/ or fuzz/ of
# HEAD's tree. A name on a 'Tests changed:' line counts as defined where the merge base's tree
# defines it, since such a line may name a test the branch removed. Without a main or a merge base,
# or with HEAD on the merge base, it has nothing to read. It reports and never fails
# (NUC-checks-run-by-nuc §4): a name it lists is a test the reviewer looks for, or a message to
# correct before the merge.
#
# Pure bash + git + grep + coreutils. Usage:
#     scripts/report-handoff-tests.sh [--root <dir>]
# It reads the repository it lives in, as the checks do; --root names another repository, as its
# self-test does with each fixture.
# Exit code 0, except 2 on an argument it does not read or a root that is not a directory.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"
usage="scripts/report-handoff-tests.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

NAME="Hand-off tests sensor"
TEST_NAME='[a-z][a-z0-9]*(_[a-z0-9]+){2,}'

main_ref=""
base=""
refs=0
for ref in refs/heads/main refs/remotes/origin/main; do
  git rev-parse -q --verify "$ref^{commit}" > /dev/null || continue
  refs=$((refs + 1))
  b="$(git merge-base HEAD "$ref" 2> /dev/null)" || continue
  if [[ -z "$base" ]] || git merge-base --is-ancestor "$base" "$b"; then
    main_ref="$ref"
    base="$b"
  fi
done
if ((refs == 0)); then
  echo "$NAME: no main and no origin/main to read a branch against — nothing to report."
  exit 0
fi
if [[ -z "$base" ]]; then
  echo "$NAME: HEAD has no merge base with main or origin/main — nothing to report."
  exit 0
fi
mapfile -t commits < <(git rev-list --reverse "$base..HEAD")
if ((${#commits[@]} == 0)); then
  echo "$NAME: no commit since the merge base with ${main_ref#refs/*/} — nothing to report."
  exit 0
fi

# defined <tree> <name> — whether a .rs file under crates/ or fuzz/ of the tree defines fn <name>.
defined() {
  git grep -qE "(^|[^a-z0-9_])fn $2([^a-z0-9_]|$)" "$1" -- 'crates/*.rs' 'fuzz/*.rs'
}

# names <commit> — each name of a test on the message's Tests lines, as '<kind> <name>', where
# <kind> is 'tests' or 'changed'.
names() {
  local kind="" line
  while IFS= read -r line; do
    if [[ "$line" =~ ^-\ Tests\ changed: ]]; then
      kind=changed
      line="${line#*:}"
    elif [[ "$line" =~ ^-\ Tests: ]]; then
      kind=tests
      line="${line#*:}"
    elif [[ -n "$kind" && "$line" =~ ^[[:space:]]+[^[:space:]] ]]; then
      :
    else
      kind=""
      continue
    fi
    tr -c 'A-Za-z0-9_/.' '\n' <<< "$line" | sed -E 's/\.+$//' | grep -xE "$TEST_NAME" \
      | while IFS= read -r n; do printf '%s %s\n' "$kind" "$n"; done
  done < <(git log -1 --format=%B "$1")
}

missing=()
read_names=0
for c in "${commits[@]}"; do
  subject="$(git log -1 --format='%h %s' "$c")"
  while read -r kind n; do
    read_names=$((read_names + 1))
    defined HEAD "$n" && continue
    [[ "$kind" == changed ]] && defined "$base" "$n" && continue
    missing+=("  - $n — $subject")
  done < <(names "$c" | sort -u)
done

if ((${#missing[@]} == 0)); then
  echo "$NAME: the tree defines each of the $read_names name(s) of a test on the Tests lines of" \
    "${#commits[@]} commit(s) since ${main_ref#refs/*/} — nothing to report."
  exit 0
fi
echo "$NAME: ${#missing[@]} name(s) of a test on the Tests lines of ${#commits[@]} commit(s) since" \
  "${main_ref#refs/*/} that no fn under crates/ or fuzz/ defines — each is a test to add, or a" \
  "message to correct before the merge:"
printf '%s\n' "${missing[@]}"
exit 0
