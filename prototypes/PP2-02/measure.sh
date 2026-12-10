#!/bin/sh
# Runs every measurement of docs/measurements/PP2-02.md once and writes the CSV files
# into the directory given as first argument (default: results/r1).
# docs/measurements/PP2-02.md runs it 5 times: results/r1 to results/r5.
# Each command holds the lock of the machine so that no other build or run overlaps.
set -e
cd "$(dirname "$0")"
O=${1:-results/r1}
B=./target/release/pp2-02-path
L="flock /home/user/measure.lock"
[ -e /home/user/measure.lock ] || L=""
mkdir -p "$O"
$L cargo build --release
S=1,2,3,4,5
$L $B quality 200 > $O/quality.csv
$L $B --strategy astar  --h-weight 100 --units 2400 --seeds $S > $O/astar-w100.csv
$L $B --strategy astar  --h-weight 110 --units 2400 --seeds $S > $O/astar-w110.csv
$L $B --strategy shared --h-weight 100 --units 2400 --seeds $S > $O/shared-w100.csv
$L $B --strategy field  --h-weight 110 --units 2400 --seeds $S > $O/field-w110.csv
$L $B --strategy shared --h-weight 110 --units 1200,1800,2400,3000,3600,4200,4800,6000 --seeds $S > $O/shared-w110-sweep.csv
$L $B --strategy astar  --h-weight 100 --units 300,600,900,1200,1800 --seeds $S > $O/astar-w100-sweep.csv
$L $B --strategy shared --h-weight 110 --units 2400 --seeds $S --reorder-s 30 > $O/shared-w110-reorder30.csv
$L $B --strategy shared --h-weight 110 --units 2400 --seeds $S --changes 0 > $O/shared-w110-changes0.csv
$L $B --strategy shared --h-weight 110 --units 2400 --seeds 1,1,1 > $O/shared-w110-repeat-seed1.csv
$L $B --strategy astar  --heuristic admissible --units 2400 --seeds 1,2,3 > $O/astar-exact.csv
