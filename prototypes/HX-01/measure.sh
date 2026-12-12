#!/bin/sh
# Runs every scenario of task HX-01 on both grids, 5 runs each, on the largest map (512 cells
# on each side), and prints the raw lines. Run from prototypes/HX-01.
set -e
cargo build --release -q
cargo build --release -q --lib --target aarch64-unknown-none && echo "no_std build aarch64-unknown-none: ok"
B=./target/release/hx-01
for sc in water routes sight; do
  for sh in square hex; do
    $B $sc $sh 512 5
  done
done
$B memory square 512 1
$B memory hex 512 1
