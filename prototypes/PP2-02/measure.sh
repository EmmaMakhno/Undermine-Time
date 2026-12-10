#!/bin/sh
# Runs every measurement of docs/measurements/PP2-02.md and writes results/*.csv.
# Each command holds the lock of the machine so that no other build or run overlaps.
set -e
cd "$(dirname "$0")"
B=./target/release/pp2-02-path
L="flock /home/user/measure.lock"
[ -e /home/user/measure.lock ] || L=""
mkdir -p results
$L cargo build --release
S=1,2,3,4,5
$L $B quality 200 > results/quality.csv
$L $B --strategy astar  --h-weight 100 --units 2400 --seeds $S > results/astar-w100.csv
$L $B --strategy astar  --h-weight 110 --units 2400 --seeds $S > results/astar-w110.csv
$L $B --strategy shared --h-weight 100 --units 2400 --seeds $S > results/shared-w100.csv
$L $B --strategy field  --h-weight 110 --units 2400 --seeds $S > results/field-w110.csv
$L $B --strategy shared --h-weight 110 --units 1200,1800,2400,3000,3600,4200,4800,6000 --seeds $S > results/shared-w110-sweep.csv
$L $B --strategy astar  --h-weight 100 --units 300,600,900,1200,1800 --seeds $S > results/astar-w100-sweep.csv
$L $B --strategy shared --h-weight 110 --units 2400 --seeds $S --reorder-s 30 > results/shared-w110-reorder30.csv
$L $B --strategy shared --h-weight 110 --units 2400 --seeds $S --changes 0 > results/shared-w110-changes0.csv
$L $B --strategy shared --h-weight 110 --units 2400 --seeds 1,1,1 > results/shared-w110-repeat-seed1.csv
$L $B --strategy astar  --heuristic admissible --units 2400 --seeds 1,2,3 > results/astar-exact.csv
