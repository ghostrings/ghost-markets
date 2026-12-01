#!/usr/bin/env bash
# Standalone, dependency-free read-only market admission tests; no wallet or RPC.
set -euo pipefail
ROOT=$(cd -- "$(dirname -- "$0")/.." && pwd)
python3 -I -B "$ROOT/tools/verify.py"
command -v rustup >/dev/null || { echo 'rustup and installed Rust 1.98.1 required' >&2; exit 1; }
command -v timeout >/dev/null || { echo 'GNU timeout required for this optional Linux/WSL check' >&2; exit 1; }
D=$(mktemp -d)
trap 'rm -rf -- "$D"' EXIT
rustup run 1.98.1 rustc --version | grep -E '^rustc 1\.98\.1([[:space:]]|$)'
timeout -k 2s 60s rustup run 1.98.1 rustc --edition 2024 --test "$ROOT/protocol/profile-v2/market-identity/host/src/market_config.rs" -o "$D/admission-tests"
timeout -k 2s 30s "$D/admission-tests" --test-threads=1
