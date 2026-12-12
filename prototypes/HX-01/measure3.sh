#!/bin/sh
# Task HX-19: the speed rules missing from the specification, hex only, 512 x 512 cells,
# 5 runs each (docs/measurements/hex-speed-gaps.md). Run from prototypes/HX-01.
set -e
cargo build --release -q
cargo build --release -q --lib --target aarch64-unknown-none && echo "no_std build aarch64-unknown-none: ok"
cargo test --release -q 2>&1 | grep "test result" | tr '\n' ' '; echo
B=./target/release/hx-01
$B targets hex 512 5
$B stillwater hex 512 5
$B sightfog hex 512 5
