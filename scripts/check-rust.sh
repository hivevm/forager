#!/usr/bin/env bash
# Builds, tests, and lints the Rust workspace (OPS-toolchain-run-by-nuc-gate): formatting, clippy
# with warnings as errors, the tests, the style document's JSON Schema against its checked-in file
# (IR-schema-per-format-version), the load of the msautotest suite at the pinned MapServer release
# (G-1, fetched once into target/ by scripts/fetch-msautotest.sh) and the conformance harness over
# its cases, whose share of passing cases scripts/check-fidelity.sh holds against the last release
# (Q-4), and which render alike natively and in the bindings' wasm32 module run in wasmi (G-9,
# TST-wasm-renders-in-wasmi), the build of every crate that must run in the browser for
# wasm32-unknown-unknown (Q-1), the WebAssembly bindings and their size (Q-5) once they exist, and
# cargo deny (SEC-crates-locked-and-denied). scripts/check-toolchain.sh runs it, in CI too;
# the tools come from scripts/install-tools.sh. Two fixture workspaces show that cargo deny refuses
# a non-permissive licence, that clippy bans hash maps, clocks, and randomness on the output
# path, hosts and tooling free (Q-2), that it refuses a str sliced at an index it cannot see is a
# character's boundary, and that it refuses f64::min and f64::max in the crates that port
# MapServer's drawing.
#
# Usage: bash scripts/check-rust.sh [--root <dir>]
# Exit code 0 when every step passes, 2 on an argument it does not read or a root that is no
# directory, non-zero otherwise.
set -euo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"
usage="scripts/check-rust.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

# Crates that never run in the browser: hosts with a file system, and tooling.
NATIVE_ONLY=(forager-cli forager-dev-server forager-arch-test)
# The gzipped size of the browser bindings may not exceed this (Q-5).
WASM_BUDGET_BYTES=$((3 * 1024 * 1024))

step() { printf '\n--> %s\n' "$1"; }

step "Formatting"
cargo fmt --all --check

step "Clippy"
cargo clippy --workspace --all-targets --locked -- -D warnings

step "Tests"
# Without the variable the browser test returns at once: scripts/check-browser.sh opens the browser,
# after it has built the bundle.
env -u FORAGER_BROWSER_TEST cargo test --workspace --locked

step "The style document's JSON Schema is the one the IR derives (IR-schema-per-format-version)"
cargo clippy -p forager-style-ir --features schema --all-targets --locked -- -D warnings
cargo test -p forager-style-ir --features schema --locked --test schema
# The schema stays out of the browser bundle (Q-5): no crate the bindings build enables it.
if grep -q '^.*schemars ' <<< "$(cargo tree -p forager-bindings-wasm --locked -e normal)"; then
  echo "check-rust: the browser bindings depend on schemars; the schema feature is enabled" >&2
  exit 1
fi
step "The browser bindings' module of the conformance test (G-9, TST-wasm-renders-in-wasmi)"
# The bundle's crate and profile with the feature `conformance`, in a target directory of its own
# so that the bundle built below stays without it, then through the wasm-bindgen CLI as the bundle
# is, which gives its exports their names. Its exports for wasm32 alone are linted here, its input
# format tested natively.
cargo clippy --locked --target wasm32-unknown-unknown -p forager-bindings-wasm \
  --features conformance -- -D warnings
cargo test --locked -p forager-bindings-wasm --features conformance --lib conformance
cargo build --locked --profile wasm --target wasm32-unknown-unknown -p forager-bindings-wasm \
  --features conformance --target-dir target/conformance
if ! command -v wasm-bindgen > /dev/null 2>&1; then
  echo "check-rust: wasm-bindgen not found; running scripts/install-tools.sh" >&2
  bash scripts/install-tools.sh
fi
wasm-bindgen --target web --out-dir target/conformance/web \
  target/conformance/wasm32-unknown-unknown/wasm/forager_bindings_wasm.wasm

step "msautotest: mapfiles load (G-1), cases hold their outcome and render alike on wasm32 (G-9)"
suite="$(bash scripts/fetch-msautotest.sh)"
fidelity="$ROOT/target/fidelity-counts.txt"
rm -f "$fidelity"
# The noise measurement needs MapServer, which only .github/workflows/noise.yml builds
# (TST-noise-measured-against-mapserver); without FORAGER_MAP2IMG and FORAGER_MAPSERVER_LABELS it
# skips itself.
FORAGER_MSAUTOTEST="$suite" FORAGER_FIDELITY="$fidelity" \
  FORAGER_CONFORMANCE_WASM="$ROOT/target/conformance/web/forager_bindings_wasm_bg.wasm" \
  cargo test -p forager-cli --locked --test msautotest -- --ignored

step "The share of the cases in scope that pass does not fall below the last release's (Q-4)"
# Verifies: Q-4
bash scripts/check-fidelity.sh "$fidelity"

step "Clippy bans hash maps, clocks, and randomness on the output path, hosts free (Q-2)"
# Verifies: Q-2
# A fixture workspace with this clippy.toml and these workspace lints: a crate that carries the line
# of an adapter's lib.rs, which every crate of the IR, the core, the ports, the frontend, and the
# adapters carries, must fail on every banned use, and one without it, as a host, must pass.
lints="$(mktemp -d)"
trap 'rm -rf "$lints"' EXIT
mkdir -p "$lints/held/src" "$lints/host/src" "$lints/slice/src" "$lints/nan/src"
cp clippy.toml rust-toolchain.toml "$lints/"
{
  printf '[workspace]\nmembers = ["held", "host", "slice", "nan"]\nresolver = "3"\n\n'
  awk '/^\[/ { keep = ($0 ~ /^\[workspace\.lints\./) } keep' Cargo.toml
} > "$lints/Cargo.toml"
for member in held host slice nan; do
  printf '[package]\nname = "%s"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n[lints]\nworkspace = true\n' \
    "$member" > "$lints/$member/Cargo.toml"
done
uses='pub fn uses() -> usize {
    let map = std::collections::HashMap::<u8, u8>::new();
    let set = std::collections::HashSet::<u8>::new();
    let _: std::hash::RandomState = std::hash::RandomState::new();
    let _: std::time::SystemTime = std::time::SystemTime::now();
    let _: std::time::Instant = std::time::Instant::now();
    map.len() + set.len()
}'
{
  grep -m 1 '^#!\[warn(clippy::disallowed_types' crates/adapter-geojson/src/lib.rs
  printf '%s\n' "$uses"
} > "$lints/held/src/lib.rs"
printf '%s\n' "$uses" > "$lints/host/src/lib.rs"
printf 'pub fn head(text: &str, at: usize) -> &str {\n    &text[..at]\n}\n' \
  > "$lints/slice/src/lib.rs"
cp crates/symbolize/clippy.toml "$lints/nan/"
{
  grep -m 1 '^#!\[warn(clippy::disallowed_types' crates/symbolize/src/lib.rs
  printf 'pub fn wider(a: f64, b: f64) -> f64 {\n    a.max(b)\n}\n'
} > "$lints/nan/src/lib.rs"
(cd "$lints" && cargo generate-lockfile --offline -q)
if output="$(cd "$lints" && cargo clippy -p held --offline -- -D warnings 2>&1)"; then
  echo "check-rust: clippy accepted hash maps, clocks, and randomness on the output path" >&2
  exit 1
fi
for banned in type:std::collections::HashMap type:std::collections::HashSet \
  type:std::hash::RandomState method:std::hash::RandomState::new \
  type:std::time::SystemTime method:std::time::SystemTime::now \
  type:std::time::Instant method:std::time::Instant::now; do
  if ! grep -qF "use of a disallowed ${banned%%:*} \`${banned#*:}\`" <<< "$output"; then
    printf 'check-rust: clippy did not name %s on the output path:\n%s\n' \
      "${banned#*:}" "$output" >&2
    exit 1
  fi
done
(cd "$lints" && cargo clippy -p host --offline -q -- -D warnings)
echo "banned on the output path, allowed in a host, as it should be"

step "Clippy refuses a str sliced at an index it cannot see is a character's boundary"
# The fixture workspace above, its crate that slices a str by a computed index.
if output="$(cd "$lints" && cargo clippy -p slice --offline -- -D warnings 2>&1)"; then
  echo "check-rust: clippy accepted a str sliced at a computed index" >&2
  exit 1
fi
if ! grep -qF 'clippy::string_slice' <<< "$output"; then
  printf 'check-rust: clippy did not name clippy::string_slice:\n%s\n' "$output" >&2
  exit 1
fi
echo "refused, as it should be"

step "Clippy refuses f64::min and f64::max in the crates that port MapServer's drawing"
# The fixture workspace above, its crate with symbolize's clippy.toml and the line of its lib.rs.
if output="$(cd "$lints" && cargo clippy -p nan --offline -- -D warnings 2>&1)"; then
  echo "check-rust: clippy accepted f64::max with symbolize's clippy.toml" >&2
  exit 1
fi
if ! grep -qF "use of a disallowed method \`f64::max\`" <<< "$output" \
  || ! grep -qF 'nan/src/lib.rs:3' <<< "$output"; then
  printf 'check-rust: clippy did not name f64::max at its site:\n%s\n' "$output" >&2
  exit 1
fi
echo "refused, as it should be"

step "Fuzz targets: formatting, clippy, and the test of the render seeds"
# The fuzz workspace is not a member of the main one; built here, an API change of the crates it
# fuzzes breaks the push, not next week's fuzz run. Its test holds each seed of the render target
# to the path it was made for, which a change of the target's decoding can take from it.
cargo fmt --manifest-path fuzz/Cargo.toml --check
cargo clippy --manifest-path fuzz/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path fuzz/Cargo.toml --locked

step "Build for wasm32-unknown-unknown"
browser=()
while IFS= read -r manifest; do
  name="$(sed -n 's/^name = "\(.*\)"$/\1/p' "$manifest" | head -n 1)"
  [[ " ${NATIVE_ONLY[*]} " == *" $name "* ]] || browser+=(-p "$name")
done < <(find crates -mindepth 2 -maxdepth 2 -name Cargo.toml | sort)
cargo build --locked --target wasm32-unknown-unknown "${browser[@]}"

if [[ -d crates/bindings-wasm ]]; then
  step "WebAssembly bindings and their size"
  bash scripts/build-web.sh
  # Verifies: Q-5
  size="$(gzip -9 -c target/web/forager_bindings_wasm_bg.wasm | wc -c)"
  echo "gzipped .wasm: $size bytes (budget $WASM_BUDGET_BYTES)"
  if ((size > WASM_BUDGET_BYTES)); then
    echo "check-rust: the WebAssembly bundle exceeds its budget (Q-5)" >&2
    exit 1
  fi
fi

step "cargo deny"
cargo deny --locked check

step "cargo deny refuses a non-permissive licence"
# Verifies: SEC-crates-locked-and-denied, Q-6
# A fixture workspace whose dependency declares GPL-3.0-only; the licence check must fail on it.
fixture="$(mktemp -d)"
trap 'rm -rf "$lints" "$fixture"' EXIT
mkdir -p "$fixture/app/src" "$fixture/gpl/src"
cp deny.toml rust-toolchain.toml "$fixture/"
printf '[workspace]\nmembers = ["app"]\nresolver = "3"\n' > "$fixture/Cargo.toml"
printf '[package]\nname = "app"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n[dependencies]\ngpl = { path = "../gpl" }\n' \
  > "$fixture/app/Cargo.toml"
printf '[package]\nname = "gpl"\nversion = "0.1.0"\nedition = "2024"\nlicense = "GPL-3.0-only"\n' \
  > "$fixture/gpl/Cargo.toml"
touch "$fixture/app/src/lib.rs" "$fixture/gpl/src/lib.rs"
(cd "$fixture" && cargo generate-lockfile --offline -q)
# The check must fail, and fail on the licence: any other failure would pass for a refusal.
if output="$(cd "$fixture" && cargo deny check licenses 2>&1)"; then
  echo "check-rust: cargo deny accepted a GPL-3.0-only dependency" >&2
  exit 1
fi
if ! grep -q 'GPL-3.0-only' <<< "$output" || ! grep -q 'rejected' <<< "$output"; then
  printf 'check-rust: cargo deny failed for another reason than the licence:\n%s\n' "$output" >&2
  exit 1
fi
echo "refused, as it should be"
