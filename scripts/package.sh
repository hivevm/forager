#!/usr/bin/env bash
#
# Packages the three artefacts of Forager under target/package/, and holds each to the
# notices it must carry: W. Randolph Franklin's pnpoly licence asks in its second condition that a
# redistribution in binary form reproduces his notice, and THIRD-PARTY-NOTICES.md holds it with
# MapServer's. It runs on a human's instruction and in the host's workflow of a release tag; its
# self-test is a check of nuc.toml.
#
# - The CLI's archive, forager-<version>-<host>.tar.gz: the release build of the binary
#   `forager` for the host's target.
# - The browser bindings' package, forager-web-<version>.tar.gz: the bundle scripts/build-web.sh
#   writes to target/web/, the wasm and its JavaScript glue.
# - The demo, forager-demo-<version>.tar.gz: the page of examples/web/ with its files, and the same
#   bundle under pkg/, where the page imports it. A web site serves the directory as it stands.
#
# Each archive holds one directory named as the archive, without .tar.gz. That directory holds
# THIRD-PARTY-NOTICES.md, LICENSE, and LICENSE-APACHE beside the build's files. The check then
# reads each archive as it was written: an archive that lacks one of the three files, or whose
# THIRD-PARTY-NOTICES.md lacks Franklin's notice or MapServer's copyright line
# (scripts/lib/notice.sh, which scripts/check-notice.sh shares), fails, named.
#
# The script publishes nothing, and the workspace keeps `publish = false`. The host's workflow of a
# release tag runs it and attaches the archives to the release (OPS-releases-built-from-tags).
#
# Usage:
#     scripts/package.sh [--root <dir>]          build the three artefacts, then check them
#     scripts/package.sh --check <archive>...    check the archives only
# The root, this repository unless --root names another, is the workspace built and the one whose
# notices are packed; an archive to check is read from where the script is called.
# scripts/test-package.sh checks fixture archives with --check, and runs the build on a fixture
# tree with cargo, rustc, and scripts/build-web.sh stubbed.
# Exit code 0 when every artefact carries the notices, 1 when one does not or a build fails, 2 on
# a usage error: an argument it does not read, or a root that is no directory.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=lib/notice.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/notice.sh"

# shellcheck source-path=SCRIPTDIR source=lib/package.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/package.sh"

# The directory the script is called from, which an archive to check is read from: enter_root
# changes to the root.
caller="$PWD"
# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"
usage="scripts/package.sh [--root <dir>] [--check <archive>...]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
set -- "${ARGS[@]}"

if [[ "${1:-}" == --check ]]; then
  shift
  (($#)) || { echo "package: --check needs at least one archive" >&2; exit 2; }
  rest_args "${BASH_SOURCE[0]}" "$usage" "$#" "$@"
  archives=()
  for archive in "$@"; do
    [[ "$archive" == /* ]] || archive="$caller/$archive"
    archives+=("$archive")
  done
  check_archives "${archives[@]}"
  exit
fi
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "$@"

version="$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' Cargo.toml)"
host="$(rustc -vV | sed -n 's/^host: //p')"
[[ -n "$version" && -n "$host" ]] || { echo "package: no version or host target found" >&2; exit 1; }
out="$ROOT/target/package"
mkdir -p "$out"

cargo build --locked --release --target-dir "$ROOT/target" -p forager-cli || exit 1
bin="$(mktemp -d)"
demo="$(mktemp -d)"
trap 'rm -rf "$bin" "$demo"' EXIT
cp target/release/forager "$bin/" || exit 1
cli="$out/forager-$version-$host.tar.gz"
pack "$bin" "$cli" || { echo "package: the CLI's archive could not be written" >&2; exit 1; }

# A fresh build, so that no file an earlier build left in target/web/ is packed.
rm -rf target/web
bash scripts/build-web.sh || exit 1
web="$out/forager-web-$version.tar.gz"
pack target/web "$web" || { echo "package: the browser bindings' package could not be written" >&2; exit 1; }

cp -R examples/web/. "$demo/" && mkdir -p "$demo/pkg" && cp -R target/web/. "$demo/pkg/" || exit 1
site="$out/forager-demo-$version.tar.gz"
pack "$demo" "$site" || { echo "package: the demo could not be written" >&2; exit 1; }

check_archives "$cli" "$web" "$site"
