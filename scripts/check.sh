#!/usr/bin/env bash
# Gate for tokens-color: formatting, lints (warnings are errors), tests, coverage.
set -euo pipefail

cd "$(dirname "$0")/.."

if ! command -v cargo >/dev/null 2>&1; then
  export PATH="$HOME/.cargo/bin:$PATH"
fi

cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo llvm-cov --workspace --all-targets --fail-under-lines 100 --fail-under-functions 100
