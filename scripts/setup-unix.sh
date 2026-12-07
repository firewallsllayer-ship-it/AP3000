#!/usr/bin/env bash
set -euo pipefail
echo "Universal Monitor setup"
missing=0
for tool in git rustc cargo; do
  if command -v "$tool" >/dev/null 2>&1; then
    printf 'OK: %s - ' "$tool"
    "$tool" --version | head -n 1
  else
    echo "MISSING: $tool"
    missing=1
  fi
done
if [[ "$missing" -ne 0 ]]; then
  echo "Install Git (https://git-scm.com/downloads) and Rust (https://rustup.rs/), then reopen your terminal."
  exit 1
fi
echo "Fetching locked dependencies..."
cargo fetch --locked
echo "Building and launching..."
cargo run --locked --release
