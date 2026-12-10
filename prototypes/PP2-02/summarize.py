#!/usr/bin/env python3
"""Prints one table row per file and unit count of results/*.csv (reporting only)."""
import csv, glob, sys

files = sys.argv[1:] or sorted(glob.glob("results/*.csv"))
print("| File | Units | Runs | Mean tick, mean of runs (ms) | Min run (ms) | Max run (ms) | p99 tick, max of runs (ms) | Largest tick (ms) | Search share (%) | Movement-only tick (ms) | Counted orders | Not arrived (%), mean / max of runs | Orders unreachable when given |")
print("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for f in files:
    if f.endswith("quality.csv"):
        continue
    rows = [r for r in csv.DictReader(l for l in open(f) if not l.startswith("#"))]
    by = {}
    for r in rows:
        by.setdefault(int(r["units"]), []).append(r)
    for n in sorted(by):
        rs = by[n]
        m = [float(r["mean_tick_ms"]) for r in rs]
        na = [float(r["not_arrived_pct"]) for r in rs]
        cnt = sum(int(r["ordered"]) - int(r["superseded"]) for r in rs)
        print(f"| {f.split('/')[-1]} | {n} | {len(rs)} | {sum(m)/len(m):.3f} | {min(m):.3f} | {max(m):.3f} | "
              f"{max(float(r['p99_tick_ms']) for r in rs):.2f} | {max(float(r['max_tick_ms']) for r in rs):.1f} | "
              f"{sum(float(r['search_share_pct']) for r in rs)/len(rs):.1f} | {sum(float(r['drain_mean_ms']) for r in rs)/len(rs):.3f} | "
              f"{cnt} | {sum(na)/len(na):.2f} / {max(na):.2f} | {sum(int(r['partial_routes']) for r in rs)} |")
