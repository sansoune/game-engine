#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(git rev-parse --show-toplevel)"
cd "$ROOT_DIR"

echo "  • Checking formatting"
cargo fmt --all -- --check

echo "  • Running Clippy"
cargo clippy --workspace --all-targets -- -D warnings

echo "  • Running tests"
cargo test --workspace --all-targets

echo "✔ All verification checks passed"