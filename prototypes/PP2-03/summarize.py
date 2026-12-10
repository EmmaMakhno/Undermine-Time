#!/usr/bin/env python3
"""Summarizes results/<mode>-<k>.txt of measure.sh (reporting code only).
Usage: python3 summarize.py [results directory] [run numbers ...]
Without run numbers every run in the directory is used."""
import glob, os, re, sys
from collections import defaultdict

d = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "results")
runs = set(sys.argv[2:])

def read_lines(path):
    """Lines of a result file in UTF-8 or UTF-16, with or without a byte
    order mark (Windows PowerShell 5.1 writes UTF-16 with the operator >)."""
    b = open(path, "rb").read()
    if b.startswith(b"\xff\xfe") or b.startswith(b"\xfe\xff"):
        t = b.decode("utf-16")
    elif len(b) > 1 and b[1:2] == b"\x00":
        t = b.decode("utf-16-le")
    else:
        t = b.decode("utf-8-sig")
    return t.splitlines()

def kv(line):
    return dict(re.findall(r"(\w+)=([^\s]+)", line))

def rng(v):
    return f"{sum(v)/len(v):.3f} (min {min(v):.3f}, max {max(v):.3f}, n={len(v)})"

for mode in ("keep-old", "no-old"):
    files = sorted(glob.glob(os.path.join(d, f"{mode}-*.txt")))
    if runs:
        files = [f for f in files if os.path.basename(f)[len(mode) + 1:-4] in runs]
    if not files:
        continue
    print(f"## {mode}: {len(files)} runs: {', '.join(os.path.basename(f) for f in files)}")
    probes = defaultdict(lambda: defaultdict(list))
    mem = defaultdict(lambda: defaultdict(list))
    ticks = defaultdict(list)
    rew = defaultdict(lambda: defaultdict(list))
    steps = defaultdict(list)
    walls = defaultdict(list)
    for f in files:
        for line in read_lines(f):
            k = kv(line)
            if line.startswith("probe "):
                key = (int(k["depth_s"]), k["method"])
                for x in ("restore_ms", "replay_ms", "total_ms"):
                    probes[key][x].append(float(k[x]))
            elif line.startswith("memory "):
                label = line.split()[1]
                for x, v in k.items():
                    try:
                        mem[label][x].append(float(v))
                    except ValueError:
                        pass
            elif line.startswith("ticks "):
                for x, v in k.items():
                    ticks[x].append(float(v))
            elif line.startswith("steps "):
                for x, v in k.items():
                    steps[x].append(float(v))
            elif line.startswith("rewind "):
                key = (int(k["player"]), int(k["from"]), int(k["to"]))
                for x in ("restore_ms", "replay_ms", "replayed_ticks", "snapshot"):
                    rew[key][x].append(float(k[x]))
            elif line.startswith("wall_"):
                a, b = line.strip().split("=")
                walls[a].append(float(b))
    for label, m in mem.items():
        print(f"memory {label}: " + "; ".join(f"{x} {rng(v)}" for x, v in m.items() if x in ("sim_tick", "snapshots", "sum_MiB", "rss_MiB", "peak_rss_MiB", "diffs_new_MiB", "diffs_old_MiB", "command_log_MiB", "commands", "state_MiB", "full_snapshot_MiB", "shadow_MiB", "discarded_MiB")))
    for x, v in ticks.items():
        print(f"ticks {x}: {rng(v)}")
    for x, v in steps.items():
        print(f"steps {x}: {rng(v)}")
    for key, m in rew.items():
        print(f"rewind player={key[0]} from={key[1]} to={key[2]}: " + "; ".join(f"{x} {rng(v)}" for x, v in m.items()))
    for key in sorted(probes):
        m = probes[key]
        print(f"probe depth_s={key[0]} {key[1]}: " + "; ".join(f"{x} {rng(v)}" for x, v in m.items()))
    for x, v in walls.items():
        print(f"{x}: {rng(v)}")
