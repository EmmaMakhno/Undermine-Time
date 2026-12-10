#!/bin/sh
# Runs measure.sh 5 times ("sets") and combines the sets with aggregate.py.
# Each set holds 5 benchmark runs and 10 slide runs per row, so each value
# of the report rests on 25 benchmark runs or 50 slide runs.
# Usage: sh prototypes/PP2-01/measure-sets.sh <directory for the outputs>
set -e
here="$(cd "$(dirname "$0")" && pwd)"
out="$1"
mkdir -p "$out"
for i in 1 2 3 4 5; do
  sh "$here/measure.sh" > "$out/set$i.txt"
done
python3 "$here/aggregate.py" "$out"/set1.txt "$out"/set2.txt "$out"/set3.txt "$out"/set4.txt "$out"/set5.txt
