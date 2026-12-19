#!/usr/bin/env bash
#
# Check: every action of a workflow is referenced by its major version tag, kept current by
# Dependabot (OPS-actions-tagged-in-adapter). It is the action references sensor beside it, run with
# --require major-tag, whose header says what is read and what fails.
#
# Usage:
#     scripts/host/github/check-action-refs.sh [--root <dir>]
# The root defaults to this repository; scripts/host/github/test-check-action-refs.sh passes
# fixtures. Exit code 0 when every reference has the form, 1 otherwise, and 2 on an argument it
# does not read or a root that is no directory.
#
# Verifies: OPS-actions-tagged-in-adapter

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../lib/bash.sh"

# The sensor beside this script, found before enter_root changes the directory.
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# shellcheck source-path=SCRIPTDIR source=../../lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../lib/root.sh"
usage="scripts/host/github/check-action-refs.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

bash "$HERE/sensor-action-refs.sh" --root "$ROOT" --require major-tag
