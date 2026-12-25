#!/usr/bin/env bash
#
# Check: the vendored files of the browser example, its JavaScript and font
# (SEC-third-party-files-vendored).
#
# The example loads third-party code only from copies under examples/web/vendor/, and those copies
# are the published bytes. This check fails when:
#
#   1. a file listed in examples/web/vendor/SHA256SUMS is missing or its SHA-256 differs;
#   2. a file under examples/web/vendor/ is not listed there;
#   3. a <script> or <link> of examples/web/index.html, or an import of its module script, names
#      another origin ('http:', 'https:', or '//'), so that the page would load code the
#      repository does not hold. A link in an <a> is no load and passes; a url() in the inline
#      style is not read.
#
# Pure bash + coreutils (sha256sum, or shasum on macOS). Usage:
#     scripts/check-vendor.sh [--root <dir>]
# The root defaults to this repository; scripts/test-check-vendor.sh passes fixtures.
# Exit code 0 when everything matches, 1 otherwise, 2 on an argument it does not read
# or a root that is no directory.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"
usage="scripts/check-vendor.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"
VENDOR="$ROOT/examples/web/vendor"
PAGE="$ROOT/examples/web/index.html"

if command -v sha256sum >/dev/null 2>&1; then
  sha256() { sha256sum "$@"; }
else
  sha256() { shasum -a 256 "$@"; }
fi

failures=0
fail() { echo "ERROR: $*" >&2; failures=$((failures + 1)); }

if [[ -d "$VENDOR" ]]; then
  if [[ -f "$VENDOR/SHA256SUMS" ]]; then
    (cd "$VENDOR" && sha256 --check --quiet SHA256SUMS) \
      || fail "a vendored file differs from examples/web/vendor/SHA256SUMS"
    # Collected first, so that a failing find fails the check instead of listing nothing.
    files="$(cd "$VENDOR" && find . -type f ! -name SHA256SUMS)" \
      || fail "cannot list the files under examples/web/vendor/"
    while IFS= read -r file; do
      [[ -n "$file" ]] || continue
      file="${file#./}"
      awk -v f="$file" '$2 == f { found = 1 } END { exit !found }' "$VENDOR/SHA256SUMS" \
        || fail "examples/web/vendor/$file is not listed in SHA256SUMS"
    done <<< "$files"
  else
    fail "examples/web/vendor/ has no SHA256SUMS"
  fi
fi

if [[ -f "$PAGE" ]]; then
  # grep exits 1 when nothing matches, the passing case; 2 is an error and fails the check.
  refs="$(grep -oiE "<(script|link)[^>]*(src|href)[[:space:]]*=[[:space:]]*[\"']?(https?:|//)[^\"' >]*|(import|from)[[:space:]]*\(?[[:space:]]*[\"'](https?:|//)[^\"']*" "$PAGE")"
  (($? > 1)) && fail "cannot read examples/web/index.html"
  while IFS= read -r ref; do
    [[ -n "$ref" ]] && fail "examples/web/index.html loads from another origin: $ref"
  done <<< "$refs"
fi

if ((failures)); then
  exit 1
fi
echo "Vendor check passed."
