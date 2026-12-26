#!/usr/bin/env bash
# The whole of continuous integration for this repository, run locally or on
# any cloud machine. There are deliberately no hosted workflow files: a change
# is ready when this script exits 0.
#
#   ci/check.sh          run every check
#   ci/check.sh quick    skip the WebAssembly build and the documentation build
set -euo pipefail
cd "$(dirname "$0")/.."

mode="${1:-full}"
step() { printf '\n== %s\n' "$1"; }

step "format"
cargo fmt --all -- --check

step "dependency policy and layering"
cargo run --quiet -p ow-ci -- deps .

step "lints (warnings are errors)"
cargo clippy --workspace --all-targets --quiet -- -D warnings

step "tests"
cargo test --workspace --quiet

if [ "$mode" != "quick" ]; then
    step "documentation (warnings are errors)"
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --quiet

    step "WebAssembly build of everything that ships"
    cargo build --quiet --target wasm32-unknown-unknown \
        --workspace --exclude ow-ci --exclude ow-conformance
fi

printf '\nAll checks passed.\n'
