#!/usr/bin/env python3
"""Combines the "summary" lines of several outputs of measure.sh.

Usage: python3 prototypes/PP2-01/aggregate.py <output of set 1> <output of set 2> ...

Each output of measure.sh is one "set". A set holds, for every row, the
mean of 5 benchmark runs or of 10 slide runs. For every value this script
prints the mean of the set means, the lowest and the highest set mean, and
the lowest and the highest single run of all sets. It then computes the
derived values of the report from the means. This is reporting code only;
no game rule is computed here.
"""
import re
import sys

BENCH = re.compile(
    r"rule (\w) side (\d+) summary \| mean per tick: mean ([\d.]+) ms, min ([\d.]+) ms, max ([\d.]+) ms"
    r" \| mean per tick in the first 10 s: mean ([\d.]+) ms, min ([\d.]+) ms, max ([\d.]+) ms"
    r" \| largest update: mean ([\d.]+) ms, min ([\d.]+) ms, max ([\d.]+) ms")
SLIDES = re.compile(
    r"slides side (\d+) limit (\d+) summary \| ns per slide: mean ([\d.]+), min ([\d.]+), max ([\d.]+)"
    r" \| largest update: mean ([\d.]+) ms, min ([\d.]+) ms, max ([\d.]+) ms")


def combine(triples):
    means = [t[0] for t in triples]
    return (sum(means) / len(means), min(means), max(means),
            min(t[1] for t in triples), max(t[2] for t in triples))


def fmt(c, digits):
    f = "{:.%df}" % digits
    return "%s (sets %s – %s; runs %s – %s)" % tuple(f.format(x) for x in c)


def main(paths):
    bench = {}
    slides = {}
    for p in paths:
        for line in open(p):
            m = BENCH.search(line)
            if m:
                g = m.groups()
                v = [float(x) for x in g[2:]]
                bench.setdefault((g[0], int(g[1])), []).append(v)
            m = SLIDES.search(line)
            if m:
                g = m.groups()
                v = [float(x) for x in g[2:]]
                slides.setdefault((int(g[0]), int(g[1])), []).append(v)
    print("sets:", len(paths))
    res = {}
    for side in (128, 256, 512, 1024):
        for rule in "ABC":
            rows = bench.get((rule, side), [])
            if not rows:
                continue
            tick = combine([r[0:3] for r in rows])
            first = combine([r[3:6] for r in rows])
            largest = combine([r[6:9] for r in rows])
            res[(rule, side)] = (tick, first, largest)
            d = 4 if tick[0] < 1 else 3
            print("bench %s %4d n=%d | per tick %s | first 10 s %s | largest update %s"
                  % (rule, side, len(rows), fmt(tick, d), fmt(first, d), fmt(largest, 3)))
    sres = {}
    for side in (256, 1024):
        for limit in (500, 5000, 50000):
            rows = slides.get((side, limit), [])
            if not rows:
                continue
            ns = combine([r[0:3] for r in rows])
            lu = combine([r[3:6] for r in rows])
            sres[(side, limit)] = (ns, lu)
            print("slides %4d %5d n=%d | ns per slide %s | largest update ms %s"
                  % (side, limit, len(rows), fmt(ns, 1), fmt(lu, 3)))
    if ("C", 256) in res and sres:
        tick_c, _, largest_c = res[("C", 256)]
        ns_mean_max = max(v[0][0] for v in sres.values())
        ns_mean_min = min(v[0][0] for v in sres.values())
        ns_run_max = max(v[0][4] for v in sres.values())
        budget_ms = 4.0
        left = budget_ms - 4 * tick_c[0]
        fit = int(left * 1e6 / ns_mean_max)
        left_l = budget_ms - largest_c[0]
        fit_l = int(left_l * 1e6 / ns_mean_max)
        print("derived | mean ns per slide over rows: %.1f – %.1f; highest single run %.1f ns"
              % (ns_mean_min, ns_mean_max, ns_run_max))
        print("derived | C 256 mean per tick %.4f ms -> %.3f ms per update, left %.3f ms,"
              " slides that fit at %.1f ns: %d" % (tick_c[0], 4 * tick_c[0], left, ns_mean_max, fit))
        print("derived | C 256 mean largest update %.3f ms, left %.3f ms, slides that fit: %d"
              % (largest_c[0], left_l, fit_l))
        print("derived | 500 slides at %.1f ns: %.3f ms per update; at the highest single run %.1f ns: %.3f ms"
              % (ns_mean_max, 500 * ns_mean_max / 1e6, ns_run_max, 500 * ns_run_max / 1e6))
        # Lower bound: highest single runs of all sets taken together.
        left_w = budget_ms - 4 * tick_c[4]
        print("derived | worst observed: C 256 highest run %.4f ms per tick, left %.3f ms, at %.1f ns: %d slides;"
              " with highest largest update %.3f ms: %d slides"
              % (tick_c[4], left_w, ns_run_max, int(left_w * 1e6 / ns_run_max), largest_c[4],
                 int((budget_ms - largest_c[4]) * 1e6 / ns_run_max)))


if __name__ == "__main__":
    main(sys.argv[1:])
