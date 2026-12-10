#!/bin/sh
# Runs the measurements of docs/measurements/PP2-03.md on this machine.
# Usage: sh measure.sh <run number>
# Each run builds the prototype, then runs the 3-hour match twice:
# with old values in the difference snapshots (default) and without (--no-old).
# Each command holds the lock /home/user/measure.lock, so that no other
# measurement runs at the same time.
set -e
cd "$(dirname "$0")"
k="$1"
mkdir -p results
flock /home/user/measure.lock cargo build --release --locked
flock /home/user/measure.lock ./target/release/pp2-03-rewind > "results/keep-old-$k.txt"
flock /home/user/measure.lock ./target/release/pp2-03-rewind --no-old > "results/no-old-$k.txt"
