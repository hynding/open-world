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
# Names a step, after how long the one before it took.
began=$SECONDS
step() {
    if [ "$SECONDS" -gt "$began" ]; then printf '   %d s\n' "$((SECONDS - began))"; fi
    began=$SECONDS
    printf '\n== %s\n' "$1"
}

step "format"
cargo fmt --all -- --check

step "dependency policy and layering"
cargo run --quiet -p ow-ci -- deps .

step "decision records"
ci/records.sh > /dev/null

step "lints (warnings are errors)"
cargo clippy --workspace --all-targets --quiet -- -D warnings

step "tests"
# One run tells of every failure, and not only of those in the first crate that has one.
cargo test --workspace --quiet --no-fail-fast

if [ "$mode" != "quick" ]; then
    step "documentation (warnings are errors)"
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --quiet

    step "WebAssembly build of everything that ships"
    # Nobody runs it, so it is built as quickly as can be.
    CARGO_PROFILE_DEV_OPT_LEVEL=0 CARGO_PROFILE_DEV_DEBUG=false \
        cargo build --quiet --target wasm32-unknown-unknown \
        --workspace --exclude ow-ci --exclude ow-conformance
fi

printf '   %d s\n\nAll checks passed in %d minutes.\n' "$((SECONDS - began))" "$((SECONDS / 60))"
