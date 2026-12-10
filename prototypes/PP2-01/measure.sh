#!/bin/sh
# Runs every measurement of docs/measurements/PP2-01.md, one command at a
# time, each under the lock that keeps measurements of other agents apart.
# Benchmarks run 5 times each; slide runs, which last only 1 to 40 ms, run
# 10 times each.
# Usage: sh prototypes/PP2-01/measure.sh > out.txt
set -e
cd "$(dirname "$0")"
L=/home/user/measure.lock
flock $L cargo build --release -q
for side in 128 256 512 1024; do
  for rule in A B C; do
    flock $L ./target/release/pp2-01-water-soil bench $rule $side 1200 5
  done
done
for side in 256 1024; do
  for limit in 500 5000 50000; do
    flock $L ./target/release/pp2-01-water-soil slides $side $limit 1000 10
  done
done
flock $L ./target/release/pp2-01-water-soil scenarios
