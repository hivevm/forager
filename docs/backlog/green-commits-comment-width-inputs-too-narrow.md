# The green commits sensor carries a comment width failure to commits that fixed it

**Observed:** the take-up of NUC v0.14.2 (2026-12-20). Commit 7fe5d02b left a comment of 109
characters in `scripts/test-normalize-tree.sh`, and 15d63656 wrapped it. The sensor reported both
commits and 5c93c28f as failing the comment width check, although
`scripts/check-comment-width.sh` passes on 15d63656 and on 5c93c28f in a clone of each.

`scripts/sensor-green-commits.sh` takes a parent's verdict where a commit changes none of the
check's inputs. For the comment width check those inputs are `crates/*.rs fuzz/*.rs
scripts/check-comment-width.sh`. The check also reads the scripts under `scripts/` and
`.agents/skills/`, the files under `.githooks/`, and every `*.yml` file. A fix in one of those
files keeps the parent's failure.

**Where:** the `inputs` array of `scripts/sensor-green-commits.sh` and its self-test
`scripts/test-sensor-green-commits.sh`.

**What a change weighs:**

- **Widen the inputs** to the pathspecs of the check's `git ls-files` call. This is one line and a
  case of the self-test. A commit then runs the check more often, which costs about a second.
- **Leave it**: the sensor reports and fails nothing. A reader has to check a commit it names by
  hand.
