#!/usr/bin/env bash
#
# Check: every action of a workflow is referenced by its major version tag, kept current by
# Dependabot (OPS-actions-tagged-in-adapter). It is nuc's action references sensor, 'nuc sense
# action-refs', run with --require major-tag, whose 'nuc explain' says what is read and what fails.
# nuc must be on the PATH, as it is for the hooks and in CI.
#
# Usage:
#     scripts/host/github/check-action-refs.sh [--root <dir>]
# The root defaults to this repository; scripts/host/github/test-check-action-refs.sh passes
# fixtures. Exit code 0 when every reference has the form, 1 otherwise, and 2 on an argument it
# does not read or a root that is no directory.
#
# Verifies: OPS-actions-tagged-in-adapter

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../../.agents/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=../../../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../../.agents/lib/root.sh"
usage="scripts/host/github/check-action-refs.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

nuc sense action-refs --repo "$ROOT" --require major-tag
