#!/bin/sh
# Task HX-27 (docs/measurements/hex-tick-exact.md): 5 rounds of the 6 cases, each run a separate
# process. Before each run the 1-minute load average must be below 0.5; the script checks again
# every 60 s, and after 3 hours of waiting in total it runs anyway. Each run holds the lock
# /tmp/hx-measure.lock. Run from prototypes/HX-01 after `cargo build --release`.
# Task HX-28: MODE=fast runs the water and the upkeep of task HX-28 (`tick ... fast`).
# Task HX-29: MODE=rules runs the route rules of task HX-29 (`tick ... rules`, implies fast).
# Task HX-30: MODE=sight runs the sight of task HX-30 (`tick ... sight`, implies rules).
ROUNDS=${ROUNDS:-5}
MODE=${MODE:-}
START=$(date +%s)
LIMIT=$((3 * 3600))
for round in $(seq 1 "$ROUNDS"); do
  for case in "2400 1" "2400 2" "2400 4" "1000 1" "1000 2" "1000 4"; do
    while :; do
      load=$(cut -d' ' -f1 /proc/loadavg)
      quiet=$(awk -v l="$load" 'BEGIN { print (l < 0.5) ? 1 : 0 }')
      waited=$(( $(date +%s) - START ))
      if [ "$quiet" = 1 ] || [ "$waited" -ge "$LIMIT" ]; then break; fi
      sleep 60
    done
    echo "round=$round utc=$(date -u +%H:%M:%S) load_checked=$load"
    flock /tmp/hx-measure.lock ./target/release/tick $case $MODE
  done
done
