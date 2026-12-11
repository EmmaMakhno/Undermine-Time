#!/usr/bin/env python3
"""Prints the tables of docs/measurements/PP2-05.md from results/r*/*.txt.

`python3 summarize.py [directory]` reads the sets <directory>/r*/ (default:
results/; the sets before the correction of review round 1 are in
results/v1/).

Reporting only; no rule of the game is computed here. The sizes are
deterministic: the script stops with an error if a size differs between
sets. Times are given as the mean of the set values, with the smallest and
largest set value in brackets.
"""
import glob
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
BASE = sys.argv[1] if len(sys.argv) > 1 else os.path.join(HERE, "results")
SETS = sorted(glob.glob(os.path.join(BASE, "r[0-9]*")), key=lambda d: int(re.sub(r"\D", "", os.path.basename(d)) or 0))
FILES = ["main", "single", "batch20", "motion", "motion-batch20", "single-motion-batch20"]


def parse(path):
    d = {"sizes": {}, "entries": {}, "run": "", "build": None, "other": {}, "counts": ""}
    with open(path) as f:
        for line in f:
            line = line.strip()
            if line.startswith("# run"):
                d["run"] = line[6:]
            elif line.startswith("build8_ms"):
                d["build"] = {k: float(v) for k, v in re.findall(r"(\w+)=([\d.]+)", line)}
            elif line.startswith("other_ms_per_tick"):
                d["other"] = {k: float(v) for k, v in re.findall(r"(\w+)=([\d.]+)", line)}
            elif line.startswith("counts"):
                d["counts"] = line[7:]
            elif line.startswith("player"):
                continue
            else:
                parts = line.split(",")
                if len(parts) == 8 and not parts[1][0].isdigit():
                    d["sizes"][(int(parts[0]), parts[1])] = [float(x) for x in parts[2:]]
                elif len(parts) == 13:
                    d["entries"][int(parts[0])] = [float(x) for x in parts[1:]]
    return d


def rng(vals, fmt="{:.3f}"):
    m = sum(vals) / len(vals)
    return (fmt + " ({} to {})").format(m, fmt.format(min(vals)), fmt.format(max(vals)))


def main():
    if not SETS:
        sys.exit("no results/r* directory")
    print("Sets:", ", ".join(os.path.basename(s) for s in SETS))
    for name in FILES:
        runs = [parse(os.path.join(s, name + ".txt")) for s in SETS if os.path.exists(os.path.join(s, name + ".txt"))]
        if not runs:
            continue
        r0 = runs[0]
        for r in runs[1:]:
            if r["sizes"] != r0["sizes"] or r["entries"] != r0["entries"] or r["counts"] != r0["counts"]:
                sys.exit(f"{name}: sizes differ between sets")
        print()
        print(f"## {name}.txt ({len(runs)} sets): {r0['run']}")
        print(f"counts: {r0['counts']}")
        players = sorted({p for p, _ in r0["sizes"]})
        top = max(players, key=lambda p: r0["sizes"][(p, "n1")][0])
        print(f"player with the largest mean N1 view: {top}")
        print("| Encoding | Mean per tick (B) | 95th percentile per tick (B) | Largest per tick (B) | Mean per second (kbit/s) | 95th percentile per second (kbit/s) | Largest per second (kbit/s) | Mean per second, all players (kbit/s) |")
        print("|---|---|---|---|---|---|---|---|")
        for enc in ["n1", "n1-zrle", "var-delta"]:
            v = r0["sizes"][(top, enc)]
            allp = [r0["sizes"][(p, enc)][3] for p in players]
            print(f"| {enc} | {v[0]:,.1f} | {v[1]:,.0f} | {v[2]:,.0f} | {v[3]:,.1f} | {v[4]:,.1f} | {v[5]:,.1f} | {min(allp):,.1f} to {max(allp):,.1f} |")
        e = r0["entries"][top]
        print("entries per tick of that player: thing_new {:.2f}, thing_move {:.2f}, thing_hp {:.2f}, thing_gone {:.2f}, terrain {:.2f}, water {:.2f}, visible {:.2f}, thing_motion {:.2f}; things seen {:.1f} mean, {:.0f} largest; columns seen {:.1f}; first view {:,.0f} B".format(*e))
        b = [r["build"] for r in runs]
        o = [r["other"] for r in runs]
        print("time to build and encode the 8 views of one tick: mean {} ms; 95th percentile {} ms; largest {} ms (largest single tick of all sets {:.4f} ms)".format(
            rng([x["mean"] for x in b], "{:.4f}"), rng([x["p95"] for x in b], "{:.4f}"), rng([x["max"] for x in b], "{:.4f}"), max(x["max"] for x in b)))
        print("other times per tick (ms): " + "; ".join(f"{k} {rng([x[k] for x in o], '{:.4f}')}" for k in ["zrle8", "var8", "things_fight", "water_soil", "sight"]))


if __name__ == "__main__":
    main()
