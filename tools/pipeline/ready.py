#!/usr/bin/env python3
"""List the tasks of the pipeline that can start now.

Reads the task states of STATUS.md (default: origin/main:STATUS.md) and prints one JSON
object per line for each task whose inputs are ready:

  {"kind": "spec", "task": "PP3-01", "fc": "W1", "name": "W1-terrain.md"}   steps a, b, d of a file
  {"kind": "impl", "code": "PP1-08", "review": true, "owner": false}        a build task
  {"kind": "review", "code": "PP1-07", "owner": false}                      review and fix of a build task

A specification file is ready when every file it reads has step d "waiting for the owner",
"done" or "accepted" (docs/decisions/2026-12-10-faster-procedure.md). The five files of PP1
count as reviewed once PP1-21d has one of these states. A build task is ready when every
build task it depends on is built (its state is past "in work"). Keys in the file given by
--launched are skipped, so a task is started once.

Usage: python3 tools/pipeline/ready.py [--status FILE] [--launched FILE]
"""
import json
import re
import subprocess
import sys

# File code, file name, files read (rule files only; reports of prototypes are read if present).
SPEC = {
    "PP3-01": ("W1", "W1-terrain.md", []),
    "PP3-02": ("U1", "U1-units.md", []),
    "PP3-03": ("W2", "W2-water.md", ["W1"]),
    "PP3-04": ("U2", "U2-movement.md", ["W1", "U1"]),
    "PP3-05": ("E1", "E1-resources.md", ["W1"]),
    "PP3-06": ("W3", "W3-channels.md", ["W2", "U2"]),
    "PP3-07": ("U4", "U4-combat.md", ["U1", "U2"]),
    "PP3-08": ("U3", "U3-workers-unit-behaviour.md", ["U2", "U4", "E1"]),
    "PP3-09": ("S1", "S1-buildings.md", ["W1", "U3", "E1"]),
    "PP3-10": ("X1", "X1-digging-tunnels.md", ["W1", "U2", "U3", "E1"]),
    "PP3-11": ("W4", "W4-soil.md", ["W1", "S1"]),
    "PP3-12": ("S2", "S2-towers.md", ["U4", "S1"]),
    "PP3-13": ("E2", "E2-farming.md", ["S1", "E1"]),
    "PP3-14": ("E3", "E3-forestry.md", ["S1", "E1"]),
    "PP3-15": ("E5", "E5-market.md", ["S1", "E1", "U2", "U4", "W3"]),
    "PP3-16": ("S3", "S3-walls.md", ["U2", "S2"]),
    "PP3-17": ("S4", "S4-structure-damage.md", ["W4", "U4", "S1", "S3"]),
    "PP3-18": ("S5", "S5-zone-victory.md", ["S1", "S3"]),
    "PP3-19": ("W5", "W5-flooding-sluices-pumps.md", ["W2", "W3", "U1", "S1", "S4", "X1"]),
    "PP3-20": ("W6", "W6-structural-support.md", ["W1", "S1", "S4", "X1"]),
    "PP3-21": ("W7", "W7-map-generation.md", ["W1", "W2", "S5", "E1", "E3"]),
    "PP3-22": ("U5", "U5-sight-fog.md", ["W1", "U1", "U3", "S2", "S3", "S5"]),
    "PP3-23": ("E4", "E4-mining-recycling.md", ["S1", "S4", "X1", "E1"]),
    "PP3-24": ("E6", "E6-population.md", ["U1", "U3", "S2", "S5"]),
    "PP3-25": ("T1", "T1-crystals-rewind.md", ["S5", "E1"]),
    "PP3-26": ("S6", "S6-gates-attack-alert.md", ["U4", "U5", "S3"]),
    "PP3-27": ("X2", "X2-spoil-underground-buildings.md", ["W4", "W5", "S1", "S3", "X1"]),
    "PP3-28": ("P1", "P1-production-combining.md", ["U1", "S1", "E1", "E6"]),
    "PP3-29": ("T2", "T2-time-worms.md", ["U2", "T1"]),
    "PP3-30": ("U7", "U7-siege-brutes.md", ["U4", "S3", "S4", "P1"]),
    "PP3-31": ("U8", "U8-mutants-healing.md", ["U1", "U4", "S1", "S4", "S5", "P1", "T1"]),
    "PP3-32": ("P2", "P2-research.md", ["S1", "S5", "E1", "P1"]),
    "PP3-33": ("G1", "G1-gliders-anti-air.md", ["U4", "U5", "S2", "S3", "S5", "S6", "E1", "E4"]),
    "PP3-34": ("U6", "U6-intelligence-field-merging.md", ["U1", "U5", "P1", "P2"]),
    "PP3-35": ("Y1", "Y1-spies-detection.md", ["U3", "U4", "U5", "S5", "E6", "P2"]),
    "PP3-36": ("Y2", "Y2-crystal-powers-explosives.md", ["W4", "W6", "S4", "Y1", "T1"]),
    "PP3-37": ("Y4", "Y4-sabotage-field-medic.md", ["W5", "U8", "E5", "Y1"]),
    "PP3-38": ("Y3", "Y3-conversion.md", ["U1", "P1", "P2", "Y1", "Y2"]),
    "PP4-01": ("V7", "V7-menus-setup-screen.md", []),
    "PP4-02": ("A6", "A6-statistics-crash-reports.md", []),
    "PP4-03": ("V2", "V2-terrain-water-drawing.md", ["W1"]),
    "PP4-04": ("V3", "V3-units-buildings-look.md", ["U1", "S1"]),
    "PP4-05": ("N2", "N2-player-views.md", ["U5"]),
    "PP4-06": ("V1", "V1-camera-views.md", ["U5", "V2"]),
    "PP4-07": ("N3", "N3-network-online-services.md", ["N2"]),
    "PP4-08": ("V4", "V4-effects-sound.md", ["S6", "V2", "V3"]),
    "PP4-09": ("V5", "V5-orders-drawing-tools.md", ["U2", "U4", "S3", "X1", "X2", "V1"]),
    "PP4-10": ("A2", "A2-computer-players-balance-matches.md", ["N2"]),
    "PP4-11": ("V6", "V6-panels.md", ["V5"]),
    "PP4-12": ("A3", "A3-saving-recordings-spectators.md", ["N2", "V6"]),
    "PP4-13": ("A4", "A4-tutorial.md", ["V6", "A2"]),
    "PP4-14": ("A5", "A5-accessibility-localization.md", ["V3", "V6", "V7"]),
}

# Build task: (build tasks it depends on, has check R, has check O).
BUILD = {
    "PP1-06": ([], False, False),
    "PP1-07": (["PP1-06"], True, False),
    "PP1-08": (["PP1-07"], True, False),
    "PP1-12": (["PP1-07"], False, False),
    "PP1-09": (["PP1-08"], True, False),
    "PP1-11": (["PP1-08"], True, False),
    "PP1-10": (["PP1-09"], True, False),
    "PP1-13": (["PP1-10"], True, False),
    "PP1-14": (["PP1-13"], False, True),
    "PP1-15": (["PP1-13"], False, False),
    "PP1-16": (["PP1-14", "PP1-15"], False, True),
}

FINISHED = ("waiting for the owner", "done", "accepted")
BUILT = ("waiting for review", "waiting for correction", "done", "waiting for the owner")


def states(text):
    out = {}
    for line in text.splitlines():
        m = re.match(r"^\| `([A-Z]{2}\d-\d\d[a-z]?)` \|[^|]*\| ([^|]*)\|", line)
        if m and m.group(1) not in out:
            out[m.group(1)] = m.group(2).strip()
    return out


def main():
    args = sys.argv[1:]
    status_file = args[args.index("--status") + 1] if "--status" in args else None
    launched_file = args[args.index("--launched") + 1] if "--launched" in args else None
    text = open(status_file).read() if status_file else subprocess.run(
        ["git", "show", "origin/main:STATUS.md"], capture_output=True, text=True, check=True).stdout
    st = states(text)
    launched = set()
    if launched_file:
        try:
            launched = {l.strip() for l in open(launched_file) if l.strip()}
        except FileNotFoundError:
            pass

    reviewed = set()
    if st.get("PP1-21d", "").startswith(FINISHED):
        reviewed |= {"F1", "F2", "F3", "A1", "N1"}
    for task, (fc, _, _) in SPEC.items():
        if st.get(task + "d", "").startswith(FINISHED):
            reviewed.add(fc)

    ready = []
    if {"F1", "F2", "F3", "A1", "N1"} <= reviewed:
        for task, (fc, name, deps) in SPEC.items():
            if task in launched or fc in reviewed:
                continue
            if st.get(task + "a", "open") in ("open",) or st.get(task + "a", "").startswith("in work"):
                if all(d in reviewed for d in deps):
                    ready.append({"kind": "spec", "task": task, "fc": fc, "name": name})
    for code, (deps, review, owner) in BUILD.items():
        s = st.get(code, "open")
        if code not in launched and (s == "open" or s.startswith("in work")):
            if all(st.get(d, "").startswith(BUILT) for d in deps):
                ready.append({"kind": "impl", "code": code, "review": review, "owner": owner})
        key = code + ":review"
        if review and key not in launched and s.startswith("waiting for review"):
            ready.append({"kind": "review", "code": code, "owner": owner})
    for r in ready:
        print(json.dumps(r))


if __name__ == "__main__":
    main()
