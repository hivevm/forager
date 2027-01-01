#!/usr/bin/env bash
# Installs the pinned tools of the checks (OPS-toolchain-gated-by-nuc): the toolchain pinned in
# rust-toolchain.toml, cargo-deny at the version named below, and the wasm-bindgen CLI at exactly
# the version of the wasm-bindgen crate in Cargo.lock, which the generated glue must match, for
# scripts/check-rust.sh; ShellCheck at the version named below, for the shell lint of nuc.toml; and
# jscpd at the version named below, for the duplication sensor. ShellCheck and jscpd are release
# binaries for this machine's architecture, each verified against the SHA-256 pinned here, and go
# into a directory on PATH, ~/.local/bin unless SHELLCHECK_BIN_DIR or JSCPD_BIN_DIR names another;
# the download, the check, and the install are scripts/lib/install.sh. A tool already at its
# version is skipped. The Dev Container runs this after creation (OPS-dev-container-adds-rust), and
# CI before nuc gate, with ~/.cargo/bin cached; nuc gate does not run it.
#
# Usage: bash scripts/install-tools.sh [--root <dir>]
# The toolchain and the wasm-bindgen version are read from the root, this repository unless --root
# names another.
# Exit code 0 when every tool is installed, 2 on an argument it does not read or a root that is no
# directory, 1 otherwise.
set -euo pipefail

# shellcheck source-path=SCRIPTDIR source=lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=lib/install.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/install.sh"

# shellcheck source-path=SCRIPTDIR source=lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/root.sh"
usage="scripts/install-tools.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"
CARGO_DENY_VERSION="0.20.2"
SHELLCHECK_VERSION="0.11.0"
JSCPD_VERSION="5.4.3"

if ! command -v rustup > /dev/null 2>&1; then
  echo "install-tools: rustup is required (https://rustup.rs)" >&2
  exit 1
fi

# Without arguments, rustup installs the toolchain rust-toolchain.toml names, with its components
# and targets.
rustup toolchain install

# install_tool <crate> <version> <binary> — cargo install, unless <binary> --version already
# reports <version>.
install_tool() {
  local crate="$1" version="$2" binary="$3"
  if grep -qF " $version" <<< "$("$binary" --version 2> /dev/null)"; then
    echo "install-tools: $binary $version is installed"
    return
  fi
  cargo install --locked "$crate" --version "$version"
}

install_tool cargo-deny "$CARGO_DENY_VERSION" cargo-deny

# The version of the wasm-bindgen crate in Cargo.lock; empty while no crate depends on it.
wasm_bindgen_version="$(awk '
  $0 == "name = \"wasm-bindgen\"" { found = 1; next }
  found && /^version = / { gsub(/"/, "", $3); print $3; exit }
' Cargo.lock)"
if [[ -n "$wasm_bindgen_version" ]]; then
  install_tool wasm-bindgen-cli "$wasm_bindgen_version" wasm-bindgen
else
  echo "install-tools: no wasm-bindgen in Cargo.lock; the wasm-bindgen CLI is not needed yet"
fi

# The assets of ShellCheck and jscpd for this machine, with the SHA-256 of each: GitHub's record of
# the asset for ShellCheck v0.11.0, the release's checksums.txt for jscpd v5.4.3.
case "$(uname -s).$(uname -m)" in
  Linux.x86_64)
    shellcheck_asset="linux.x86_64"
    shellcheck_sha256="8c3be12b05d5c177a04c29e3c78ce89ac86f1595681cab149b65b97c4e227198"
    jscpd_asset="linux-x64-musl"
    jscpd_sha256="291452d6005e3fa17b531552bf76f87ff85bc4ae31533e0c17a7997f84079868"
    ;;
  Linux.aarch64 | Linux.arm64)
    shellcheck_asset="linux.aarch64"
    shellcheck_sha256="12b331c1d2db6b9eb13cfca64306b1b157a86eb69db83023e261eaa7e7c14588"
    jscpd_asset="linux-arm64-musl"
    jscpd_sha256="f363875348817f8e999ca090266b1265ba29322d6b5d1f6280aa0d136ab1ca9e"
    ;;
  *)
    echo "install-tools: no pinned ShellCheck or jscpd for $(uname -s) $(uname -m)" >&2
    exit 1
    ;;
esac

release="https://github.com/koalaman/shellcheck/releases/download/v$SHELLCHECK_VERSION"
install_release shellcheck "$SHELLCHECK_VERSION" "${SHELLCHECK_BIN_DIR:-$HOME/.local/bin}" \
  "version: $SHELLCHECK_VERSION" \
  "$release/shellcheck-v$SHELLCHECK_VERSION.$shellcheck_asset.tar.xz" "$shellcheck_sha256" \
  "shellcheck-v$SHELLCHECK_VERSION/shellcheck"

release="https://github.com/kucherenko/jscpd/releases/download/v$JSCPD_VERSION"
install_release jscpd "$JSCPD_VERSION" "${JSCPD_BIN_DIR:-$HOME/.local/bin}" "jscpd $JSCPD_VERSION" \
  "$release/jscpd-$jscpd_asset.tar.gz" "$jscpd_sha256" jscpd
