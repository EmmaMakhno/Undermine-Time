#!/usr/bin/env python3
"""Prints the tables of docs/measurements/PP2-02.md from results/r*/ (reporting only).

measure.sh writes one round of every command into results/r<i>/. For each file and
unit count this script computes the values of one round, then prints the mean of the
rounds and the range (smallest and largest round) of every timing. A column that does
not depend on timing (counts, not-arrived share) must be equal in all rounds; the
script prints it once and stops with an error if the rounds differ.
"""
import csv, glob, os, sys

rounds = sorted(glob.glob("results/r*/"), key=lambda d: int(d.rstrip("/").split("/r")[-1]))
if not rounds:
    sys.exit("no results/r*/ directory")


def read(f):
    return list(csv.DictReader(l for l in open(f) if not l.startswith("#")))


def per_round(f):
    """Values of one round per unit count."""
    by = {}
    for r in read(f):
        by.setdefault(int(r["units"]), []).append(r)
    out = {}
    for n, rs in by.items():
        m = [float(r["mean_tick_ms"]) for r in rs]
        na = [float(r["not_arrived_pct"]) for r in rs]
        out[n] = {
            "runs": len(rs),
            "mean": sum(m) / len(m),
            "minrun": min(m),
            "maxrun": max(m),
            "p99": max(float(r["p99_tick_ms"]) for r in rs),
            "largest": max(float(r["max_tick_ms"]) for r in rs),
            "share": sum(float(r["search_share_pct"]) for r in rs) / len(rs),
            "drain": sum(float(r["drain_mean_ms"]) for r in rs) / len(rs),
            "det": (
                sum(int(r["ordered"]) - int(r["superseded"]) for r in rs),
                f"{sum(na)/len(na):.2f} / {max(na):.2f}",
                sum(int(r["partial_routes"]) for r in rs),
            ),
            "over": sum(m) / len(m) > 0.75,
        }
    return out


def fmt(vals, d):
    return f"{sum(vals)/len(vals):.{d}f} ({min(vals):.{d}f} to {max(vals):.{d}f})"


names = sorted(os.path.basename(f) for f in glob.glob(rounds[0] + "*.csv"))
print(f"Rounds: {len(rounds)} ({', '.join(r.rstrip('/') for r in rounds)}).")
print()
print("| File | Units | Runs per round | Mean tick (ms) | Fastest run (ms) | Slowest run (ms) | p99 tick (ms) | Largest tick (ms) | Search share (%) | Movement-only tick (ms) | Rounds over 0.75 ms | Counted orders | Not arrived (%), mean / max of runs | Orders unreachable when given |")
print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for name in names:
    if name == "quality.csv":
        continue
    data = [per_round(r + name) for r in rounds]
    for n in sorted(data[0]):
        vs = [d[n] for d in data]
        dets = {v["det"] for v in vs}
        if len(dets) != 1:
            sys.exit(f"{name} units {n}: rounds differ in deterministic values: {dets}")
        det = vs[0]["det"]
        col = lambda k: [v[k] for v in vs]
        print(f"| {name} | {n} | {vs[0]['runs']} | {fmt(col('mean'), 3)} | {fmt(col('minrun'), 3)} | {fmt(col('maxrun'), 3)} | "
              f"{fmt(col('p99'), 2)} | {fmt(col('largest'), 1)} | {fmt(col('share'), 1)} | {fmt(col('drain'), 3)} | "
              f"{sum(col('over'))} of {len(vs)} | {det[0]} | {det[1]} | {det[2]} |")

q = [open(r + "quality.csv").read() for r in rounds]
print()
print("quality.csv equal in all rounds:", all(x == q[0] for x in q))
print(q[0])
