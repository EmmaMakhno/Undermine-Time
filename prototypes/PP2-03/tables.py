#!/usr/bin/env python3
"""Prints the tables of docs/measurements/PP2-03.md from results/ (reporting code only).
Usage: python3 tables.py [results directory] [run numbers ...]
Each cell is "mean (min to max)". A probe cell is over every repetition of
every run; any other cell is over the runs."""
import glob, os, re, sys
from collections import defaultdict

d = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "results")
runs = sys.argv[2:]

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

def cell(v, nd=1):
    return f"{sum(v)/len(v):.{nd}f} ({min(v):.{nd}f} to {max(v):.{nd}f})"

for mode in ("keep-old", "no-old"):
    files = sorted(glob.glob(os.path.join(d, f"{mode}-*.txt")))
    if runs:
        files = [f for f in files if os.path.basename(f)[len(mode) + 1:-4] in runs]
    files = [f for f in files if any("wall_total_s=" in x for x in read_lines(f))]
    print(f"\n### {mode}: runs {', '.join(os.path.basename(f) for f in files)}\n")
    probes = defaultdict(lambda: defaultdict(list))
    mem = defaultdict(list)
    peak = []
    ticks = defaultdict(list)
    steps = defaultdict(list)
    walls = defaultdict(list)
    rew = defaultdict(lambda: defaultdict(list))
    for f in files:
        maxrss = 0.0
        for line in read_lines(f):
            k = kv(line)
            if line.startswith("probe "):
                key = (int(k["depth_s"]), k["method"])
                for x in ("restore_ms", "replay_ms", "total_ms"):
                    probes[key][x].append(float(k[x]))
            elif line.startswith("memory "):
                maxrss = max(maxrss, float(k["peak_rss_MiB"]))
                if line.split()[1] == "end":
                    for x, v in k.items():
                        try:
                            mem[x].append(float(v))
                        except ValueError:
                            pass
            elif line.startswith("ticks "):
                for x, v in k.items():
                    ticks[x].append(float(v))
            elif line.startswith("steps "):
                for x, v in k.items():
                    steps[x].append(float(v))
            elif line.startswith("rewind "):
                key = (int(k["player"]), int(k["from"]), int(k["to"]), int(k["replayed_ticks"]))
                for x in ("restore_ms", "replay_ms"):
                    rew[key][x].append(float(k[x]))
            elif line.startswith("wall_"):
                a, b = line.strip().split("=")
                walls[a].append(float(b))
        peak.append(maxrss)
    print("| Memory at the end of the match (MiB) | Value |\n|---|---|")
    for x in ("state_MiB", "of_which_map_states_MiB", "full_snapshot_MiB", "diffs_new_MiB", "diffs_old_MiB", "shadow_MiB", "command_log_MiB", "discarded_MiB", "sum_MiB", "rss_MiB"):
        print(f"| {x} | {cell(mem[x])} |")
    print(f"| peak_rss_MiB (highest of the whole run) | {cell(peak)} |")
    print("\n| Timing per tick (ms) | Value |\n|---|---|")
    for x in ("mean_tick_ms", "max_tick_ms", "mean_save_ms", "max_save_ms", "mean_prune_ms", "max_prune_ms"):
        print(f"| {x} | {cell(ticks[x], 3)} |")
    for x, v in steps.items():
        print(f"| step {x} | {cell(v, 3)} |")
    for x, v in walls.items():
        print(f"| {x} (s) | {cell(v)} |")
    print("\n| Rewind (player, from tick, to tick, replayed ticks) | Restore (ms) | Replay (ms) |\n|---|---|---|")
    for key in sorted(rew, key=lambda k: (k[0])):
        m = rew[key]
        print(f"| {key[0]}, {key[1]}, {key[2]}, {key[3]} | {cell(m['restore_ms'])} | {cell(m['replay_ms'])} |")
    print("\n| Depth (s) | Restore | Restore (ms) | Replay of 199 ticks (ms) | Restore and replay (ms) | Repetitions |\n|---|---|---|---|---|---|")
    for key in sorted(probes):
        m = probes[key]
        print(f"| {key[0]} | {key[1]} | {cell(m['restore_ms'])} | {cell(m['replay_ms'])} | {cell(m['total_ms'])} | {len(m['total_ms'])} |")
