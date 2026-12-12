"""Task HX-21: median and range of the runs of each case, the determinism check against the
direct methods on one core, the verdict of each case and the largest passing combination per
core count (docs/measurements/hex-tick-fit.md)."""
import sys, collections, statistics

LIMIT = 2.5
runs = collections.defaultdict(list)
direct = {}
loads = []
for line in open(sys.argv[1]):
    p = line.split()
    if not p:
        continue
    if p[0] == "load":
        loads.append(float(p[1]))
    if p[0] in ("tickfit", "direct"):
        d = dict(kv.split("=", 1) for kv in p[1:])
        key = (int(d["side"]), int(d["entities"]))
        if p[0] == "direct":
            direct[key] = d
        else:
            runs[key + (int(d["threads"]),)].append(d)

HASHES = ["sight_hash", "targets_hash", "fog_hash", "blast_hash"]
SIDES, ENTS, THREADS = [512, 384, 256], [2400, 1600, 1000, 600], [1, 2, 4]


def med(rs, k):
    v = [float(r[k]) for r in rs]
    return statistics.median(v), min(v), max(v)


verdict = {}
print("| Map | Entities | Cores | Runs | Total per tick, ms | Water | Routes | Rebuilds | Sight | Targets | Fog | Blast | Same as direct, one core | Verdict |")
print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for s in SIDES:
    for e in ENTS:
        for n in THREADS:
            rs = runs[(s, e, n)]
            if not rs:
                continue
            m, lo, hi = med(rs, "total_ms")
            d = direct.get((s, e))
            same = d is not None and all(r[h] == d[h] for r in rs for h in HASHES)
            same &= all(r[h] == r1[h] for r in rs for r1 in runs[(s, e, 1)] for h in HASHES)
            same &= len({r["water_hash"] for r in rs}) == 1 and len({r["route_hash"] for r in rs}) == 1
            ok = same and m <= LIMIT
            verdict[(s, e, n)] = ok
            v = "pass" if ok else "**fail**"
            if ok and hi > LIMIT:
                v = "pass, range crosses 2.5 ms"
            if not same:
                v += " (result differs)"
            parts = " | ".join(f"{med(rs, k)[0]:.3f}" for k in ["water_ms", "routes_ms", "rebuild_ms", "sight_ms", "targets_ms", "fog_ms", "blast_ms"])
            print(f"| {s} | {e:,} | {n} | {len(rs)} | {m:.3f} ({lo:.3f} – {hi:.3f}) | {parts} | {'yes' if same else 'NO'} | {v} |")

print()
print("Largest passing combination per core count:")
for n in THREADS:
    best = None
    per_side = []
    for s in SIDES:
        ok_e = [e for e in ENTS if verdict.get((s, e, n))]
        per_side.append(f"{s}: {max(ok_e):,}" if ok_e else f"{s}: none")
        if ok_e and best is None:
            best = (s, max(ok_e))
    print(f"  {n} core(s): largest map {best[0] if best else 'none'} with {best[1]:,} entities" if best else f"  {n} core(s): none", "; per map", ", ".join(per_side))

print()
print("Work per case (from the first run; equal in every run where the hashes are equal):")
for s in SIDES:
    for e in ENTS:
        rs = runs[(s, e, 1)]
        if rs:
            r = rs[0]
            print(f"  {s} {e}: observers computed per tick {r['recomputed_per_tick']}, targets found {r['targets_found']}, routes found {r['routes_found']}")
print()
print("Direct references:", len(direct), "of", len(SIDES) * len(ENTS))
for k, d in sorted(direct.items()):
    print(f"  {k}: {' '.join(d[h] for h in HASHES)}")
if loads:
    print(f"load average (1 min) before the runs: median {statistics.median(loads):.2f}, lowest {min(loads):.2f}, highest {max(loads):.2f}")
