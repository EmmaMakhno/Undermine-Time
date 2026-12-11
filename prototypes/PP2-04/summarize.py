#!/usr/bin/env python3
"""Mean and range of the timings of several runs of measure.sh (review round 1, differences 1 to 3).

Usage: python3 prototypes/PP2-04/summarize.py [results directory]

Reads every measure-<stamp>.txt and bench-<stamp>.txt of the directory (default: results/
beside this script), prints one row per run and, for each value, the mean of the runs and the
smallest and largest run. Values that are not timings (counts) are printed per run only.
"""
import glob
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DIR = sys.argv[1] if len(sys.argv) > 1 else os.path.join(HERE, "results")

# (label, file kind, regular expression, group names)
MEASURE = [
    ("all chunks, one thread, ms", r"All chunks on one thread: (\d+) ms"),
    ("all chunks, worker threads, ms", r"All chunks on worker threads: (\d+) ms"),
    ("generation, ms", r"Generation \(materials on worker threads\): (\d+) ms"),
    ("excavation before first frame and sight, ms", r"first frame, \d+ cubes, and sight: (\d+) ms"),
    ("one chunk, mean ms", r"Rebuild of one changed chunk[^:]*: \d+, mean ([\d.]+) ms"),
    ("one chunk, 95th percentile ms", r"Rebuild of one changed chunk[^:]*: .*95th percentile ([\d.]+) ms"),
    ("one chunk, longest ms", r"Rebuild of one changed chunk[^:]*: .*longest ([\d.]+) ms"),
    ("one dug cube, mean ms", r"Rebuild of all chunks one dug cube changes: \d+, mean ([\d.]+) ms"),
    ("one dug cube, 95th percentile ms", r"Rebuild of all chunks one dug cube changes: .*95th percentile ([\d.]+) ms"),
    ("one dug cube, longest ms", r"Rebuild of all chunks one dug cube changes: .*longest ([\d.]+) ms"),
    ("sight search, one thread, mean ms", r"Sight search, one thread[^:]*: \d+, mean ([\d.]+) ms"),
    ("sight search, one thread, longest ms", r"Sight search, one thread[^:]*: .*longest ([\d.]+) ms"),
    ("memory without a window, MiB", r"Resident memory of the process: ([\d.]+) MiB"),
]
BENCH = [
    ("frames per second, mean", r"Frames per second, mean: ([\d.]+)"),
    ("frames per second, 1% low", r"Frames per second, 1% low: ([\d.]+)"),
    ("frames per second, lowest", r"Frames per second, lowest: ([\d.]+)"),
    ("change to screen, mean ms", r"Time from a change to the rebuilt chunk on screen: \d+, mean ([\d.]+) ms"),
    ("change to screen, longest ms", r"Time from a change to the rebuilt chunk on screen: .*longest ([\d.]+) ms"),
    ("water update, mean ms", r"Water updates on a worker thread: \d+, mean ([\d.]+) ms"),
    ("water update, longest ms", r"Water updates on a worker thread: .*longest ([\d.]+) ms"),
    ("sight update, mean ms", r"Sight updates on the main thread: \d+, mean ([\d.]+) ms"),
    ("sight update, longest ms", r"Sight updates on the main thread: .*longest ([\d.]+) ms"),
    ("sight search, worker thread, mean ms", r"Sight searches on a worker thread: \d+, mean ([\d.]+) ms"),
    ("sight search, worker thread, longest ms", r"Sight searches on a worker thread: .*longest ([\d.]+) ms"),
    ("sight applied, main thread, mean ms", r"Sight updates applied on the main thread: \d+, mean ([\d.]+) ms"),
    ("sight applied, main thread, longest ms", r"Sight updates applied on the main thread: .*longest ([\d.]+) ms"),
    ("memory of the benchmark, MiB", r"Resident memory of the process: ([\d.]+) MiB"),
]


def table(kind, rows):
    files = sorted(glob.glob(os.path.join(DIR, kind + "-[0-9]*[0-9].txt")))
    if not files:
        return
    print("## %s files: %s" % (kind, ", ".join(os.path.basename(f) for f in files)))
    texts = [open(f, encoding="utf-8").read() for f in files]
    for label, rx in rows:
        vals = []
        for t in texts:
            m = re.search(rx, t)
            vals.append(float(m.group(1)) if m else None)
        got = [v for v in vals if v is not None]
        cells = " | ".join("-" if v is None else ("%g" % v) for v in vals)
        if got:
            print("%-45s %s || mean %.2f, range %g to %g (%d runs)" % (
                label, cells, sum(got) / len(got), min(got), max(got), len(got)))
    print()


table("measure", MEASURE)
table("bench", BENCH)
