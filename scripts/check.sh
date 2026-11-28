#!/usr/bin/env bash
# Runs the checks for every language in the repo: Rust, JavaScript, and Python.
# Works on Linux, macOS, WSL, and inside `nix develop`. Stops at the first failure.
#
# The Windows-only parts (the registry tweaks and the window) are checked by scripts/check.ps1.

set -euo pipefail
cd "$(dirname "$0")/.."

step() { printf '\n== %s\n' "$1"; }

step "rust: formatting"
cargo fmt --check

step "rust: clippy"
cargo clippy --all-targets -- -D warnings

step "rust: tests"
cargo test --all-targets

step "rust: catalog data matches the code"
cargo run -q --example catalog_json | diff -q - site/data/catalog.json

step "typescript: the browser builds the same .reg as the program"
node site/test/build-reg.test.ts

step "python: versions agree, and the patch checker"
python3 tools/check_versions.py
python3 -m unittest discover -s tools -p 'test_*.py'
python3 tools/check_patch.py patches/safe.reg --catalog site/data/catalog.json --preset safe
python3 tools/check_patch.py patches/all.reg --catalog site/data/catalog.json --preset all

printf '\nall checks passed\n'
