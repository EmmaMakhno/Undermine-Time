#!/bin/sh
# Second measurement of task HX-01: water, hierarchical route search (hpa), sight with one
# comparison per cell (sight2), memory; 5 runs each on 512 x 512 cells. Run from prototypes/HX-01.
set -e
cargo build --release -q
cargo build --release -q --lib --target aarch64-unknown-none && echo "no_std build aarch64-unknown-none: ok"
cargo test --release -q 2>&1 | grep "test result" | tail -1
B=./target/release/hx-01
for sc in water hpa sight2; do
  for sh in square hex; do
    $B $sc $sh 512 5
  done
done
$B memory square 512 1
$B memory hex 512 1
