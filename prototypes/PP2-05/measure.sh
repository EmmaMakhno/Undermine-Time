#!/bin/sh
# Runs every measurement of docs/measurements/PP2-05.md once (one set) and writes
# the output files into the directory given as first argument (default: results/r1).
# Each command holds the lock /home/user/measure.lock, so that no other build or
# measurement runs at the same time.
set -e
cd "$(dirname "$0")"
O=${1:-results/r1}
B=./target/release/pp2-05-view-size
L="flock /home/user/measure.lock"
[ -e /home/user/measure.lock ] || L=""
mkdir -p "$O"
$L cargo build --release --locked
$L $B > $O/main.txt
$L $B --unit-sizes 1 > $O/single.txt
$L $B --batch 20 > $O/batch20.txt
$L $B --motion > $O/motion.txt
$L $B --motion --batch 20 > $O/motion-batch20.txt
$L $B --unit-sizes 1 --motion --batch 20 > $O/single-motion-batch20.txt
