#!/bin/sh
# Task HX-21: one tick within 2.5 ms, hex only (docs/measurements/hex-tick-fit.md). 36 cases
# (map side 512 / 384 / 256, entities 2400 / 1600 / 1000 / 600, threads 1 / 2 / 4), 5 runs each
# as separate processes, the runs of all cases interleaved; then the direct methods on one core
# once per map side and entity count. Run from prototypes/HX-01. Each run holds the lock
# /tmp/hx-measure.lock, so that no other timed run on the shared machine runs at the same time.
set -e
cargo build --release -q
cargo build --release -q --lib --target aarch64-unknown-none && echo "no_std build aarch64-unknown-none: ok"
B=./target/release/hx-01
L=/tmp/hx-measure.lock
nproc | sed 's/^/cores /'
for r in 0 1 2 3 4; do
  for s in 512 384 256; do
    for e in 2400 1600 1000 600; do
      for n in 1 2 4; do
        flock $L sh -c "echo load \$(cut -d' ' -f1 /proc/loadavg) before side=$s entities=$e threads=$n round=$r; $B tickfit $s $e $n 1"
      done
    done
  done
done
for s in 512 384 256; do
  for e in 2400 1600 1000 600; do
    flock $L $B tickfit-direct $s $e
  done
done
