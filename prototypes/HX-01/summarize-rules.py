"""Task HX-29: summary of the route parts of results-tick-rules.txt (docs/measurements/hex-tick-exact.md,
third run).

Usage, from prototypes/HX-01: python3 summarize-rules.py results-tick-rules.txt
The times of the whole tick and of its parts come from summarize-tick.py on the same file. This
script prints, per case (entities, threads), the medians over the runs of the sub-parts of the
routes and the walking (ms per tick), the work counts per tick, and the state hashes of the
`rules` lines.
"""
import statistics
import sys

TIMES = ["tables_ms", "plan_ms", "orders_ms", "again_ms", "detours_ms"]
COUNTS = ["order_searches", "again_searches", "groups", "other_area", "unreached", "waits",
          "detours", "detours_found", "tables", "closed", "block_times", "places", "local_searches"]


def main(path):
    runs = {}
    for line in open(path):
        if not line.startswith("rules "):
            continue
        kv = dict(x.split("=", 1) for x in line.split()[1:])
        runs.setdefault((int(kv["entities"]), int(kv["threads"])), []).append(kv)
    keys = sorted(runs, key=lambda k: (-k[0], k[1]))
    print("| Entities | Threads | Runs | " + " | ".join(t[:-3] for t in TIMES) + " |")
    print("|---|---|---|" + "---|" * len(TIMES))
    for k in keys:
        rs = runs[k]
        print("| %d | %d | %d | %s |" % (k[0], k[1], len(rs), " | ".join(
            "%.3f" % statistics.median(float(r[t]) for r in rs) for t in TIMES)))
    print()
    print("| Entities | Threads | " + " | ".join(COUNTS) + " |")
    print("|---|---|" + "---|" * len(COUNTS))
    for k in keys:
        rs = runs[k]
        print("| %d | %d | %s |" % (k[0], k[1], " | ".join(
            "%.3f" % statistics.median(float(r[c]) for r in rs) for c in COUNTS)))
    print()
    for k in keys:
        r = runs[k][0]
        print("%d entities, %d threads: classes=%s openings=%s/%s/%s table_bytes=%s hashes=%s" % (
            k[0], k[1], r["classes"], r["openings_g1"], r["openings_g2"], r["openings_g3"],
            r["table_bytes"], ",".join(sorted(set(x["state_hash"] for x in runs[k])))))


if __name__ == "__main__":
    main(sys.argv[1])
