"""Task HX-30: summary of the sight steps and the slowest ticks of results-tick-sight.txt
(docs/measurements/hex-tick-exact.md, fourth run).

Usage, from prototypes/HX-01: python3 summarize-sight.py results-tick-sight.txt
The times of the whole tick and of its parts come from summarize-tick.py on the same file, the
route sub-parts from summarize-rules.py. This script prints, per case (entities, threads):
the medians over the runs of the steps of the sight (ms per tick) and of its counts; then the
parts of the 1 % slowest ticks (the 6 of 600 above the 99th percentile) of the first run of the
case, and the medians of the same over all runs.
"""
import statistics
import sys

STEPS = ["find_ms", "compute_ms", "diff_cpu_ms", "count_ms", "fog_ms"]
COUNTS = ["observers", "same_cell", "unchanged", "batches", "changed_per_observer"]
SLOW = ["total_ms", "upkeep_ms", "routes_ms", "walking_ms", "water_ms", "sight_ms", "targets_ms",
        "orders_ms", "again_ms", "find_ms", "compute_ms", "count_ms", "fog_ms"]
SLOW_WORK = ["water_ticks", "observers", "blocks", "areas_full", "seeds", "searches", "groups",
             "closed", "all_water_ticks_ms", "all_order_ticks_ms", "all_areas_full_ticks_ms",
             "areas_full_ticks"]


def parse(path, head):
    runs = {}
    for line in open(path):
        if not line.startswith(head + " "):
            continue
        kv = dict(x.split("=", 1) for x in line.split()[1:])
        runs.setdefault((int(kv["entities"]), int(kv["threads"])), []).append(kv)
    return runs


def table(runs, cols, pick):
    keys = sorted(runs, key=lambda k: (-k[0], k[1]))
    print("| Entities | Threads | " + " | ".join(c.replace("_ms", "") for c in cols) + " |")
    print("|---|---|" + "---|" * len(cols))
    for k in keys:
        rs = runs[k]
        print("| %d | %d | %s |" % (k[0], k[1], " | ".join("%.3f" % pick(rs, c) for c in cols)))
    print()


def main(path):
    sight = parse(path, "sight")
    slow = parse(path, "slow")
    med = lambda rs, c: statistics.median(float(r[c]) for r in rs)
    first = lambda rs, c: float(rs[0][c])
    print("Sight steps, medians over the runs (ms per tick):")
    table(sight, STEPS, med)
    print("Sight counts, medians over the runs (per tick; changed per observer computed):")
    table(sight, COUNTS, med)
    print("Slowest 1 % of the ticks, first run of each case (ms, mean over those ticks):")
    table(slow, SLOW, first)
    table(slow, SLOW_WORK, first)
    for k in sorted(slow, key=lambda k: (-k[0], k[1])):
        print("%d entities, %d threads, first run: slowest ticks (index among the measured) %s" % (
            k[0], k[1], slow[k][0]["which"]))
    print()
    print("Slowest 1 % of the ticks, medians over all runs:")
    table(slow, SLOW, med)
    table(slow, SLOW_WORK, med)
    for k in sorted(sight, key=lambda k: (-k[0], k[1])):
        print("%d entities, %d threads: hashes=%s" % (k[0], k[1], ",".join(sorted(set(x["state_hash"] for x in sight[k])))))


if __name__ == "__main__":
    main(sys.argv[1])
