"""Task HX-27: summary of results-tick.txt (docs/measurements/hex-tick-exact.md, pass condition).

Usage, from prototypes/HX-01: python3 summarize-tick.py results-tick.txt
Per case (entities, threads): median of the run means with the lowest and highest run, the
99th-percentile and slowest tick as median and highest over the runs, the medians of the part
means, the state hashes, and the load average checked before each run.
"""
import statistics
import sys

PARTS = ["upkeep_ms", "routes_ms", "walking_ms", "water_ms", "sight_ms", "targets_ms"]


def main(path):
    runs = {}
    loads = {}
    load = None
    for line in open(path):
        line = line.strip()
        if line.startswith("round="):
            load = dict(kv.split("=", 1) for kv in line.split())["load_checked"]
            continue
        if not line.startswith("tick "):
            continue
        kv = dict(x.split("=", 1) for x in line.split()[1:])
        key = (int(kv["entities"]), int(kv["threads"]))
        runs.setdefault(key, []).append(kv)
        loads.setdefault(key, []).append(load)
    hashes = {}
    for (e, t), rs in runs.items():
        hashes.setdefault(e, set()).update(r["state_hash"] for r in rs)
    print("| Entities | Threads | Runs | Mean tick, ms | 99th percentile, ms | Slowest, ms | " + " | ".join(p[:-3] for p in PARTS) + " | Same state hash | Verdict | Load before runs |")
    print("|---|---|---|---|---|---|" + "---|" * len(PARTS) + "---|---|---|")
    for key in sorted(runs, key=lambda k: (-k[0], k[1])):
        rs = runs[key]
        f = lambda name: [float(r[name]) for r in rs]
        m = f("mean_ms")
        p99 = f("p99_ms")
        mx = f("max_ms")
        med = statistics.median(m)
        same = len(hashes[key[0]]) == 1
        verdict = "pass" if med <= 2.5 and same else "**fail**"
        parts = " | ".join("%.3f" % statistics.median(f(p)) for p in PARTS)
        print(
            "| %d | %d | %d | %.3f (%.3f – %.3f) | %.3f (highest %.3f) | %.3f (highest %.3f) | %s | %s | %s | %s |"
            % (key[0], key[1], len(rs), med, min(m), max(m), statistics.median(p99), max(p99), statistics.median(mx), max(mx), parts, "yes" if same else "no", verdict, ", ".join(loads[key]))
        )
    print()
    for e, hs in sorted(hashes.items(), reverse=True):
        print("state hashes, %d entities: %s" % (e, ", ".join(sorted(hs))))
    print()
    keys = ["orders_per_tick", "searches_per_tick", "join_per_tick", "found_per_tick", "blocks_per_tick", "steps_per_tick", "broken_per_tick", "observers_per_tick", "water_moves_per_tick", "water_bodies_per_tick", "water_prisms_per_tick", "targeted_per_tick", "fog_entries"]
    # Task HX-28: counts printed by `tick ... fast`.
    keys += ["water_taken_per_tick", "water_reformed_per_tick", "water_distance_per_tick", "areas_full_per_tick", "seeds_per_tick"]
    for e in sorted(hashes, reverse=True):
        r = runs[(e, 1)][0]
        print("work, %d entities: %s" % (e, " ".join("%s=%s" % (k, r[k]) for k in keys if k in r)))


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "results-tick.txt")
