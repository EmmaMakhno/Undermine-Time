"""Task HX-19: median and range of 5 runs, identity of the hashes, thresholds and the per-tick
total (docs/measurements/hex-speed-gaps.md)."""
import sys, collections, statistics
runs = collections.defaultdict(list)
for line in open(sys.argv[1]):
    p = line.split()
    if len(p) > 3 and p[1] == "run":
        runs[p[0]].append(dict(kv.split("=", 1) for kv in p[3:]))

def med(sc, key):
    v = [float(r[key]) for r in runs[sc]]
    return statistics.median(v), min(v), max(v)

def same(sc, a, b):
    return all(r[a] == r[b] for r in runs[sc]) and len({r[a] for r in runs[sc]}) == 1

def show(sc, key, limit=None):
    m, lo, hi = med(sc, key)
    verdict = "" if limit is None else (" pass" if m <= limit else " FAIL")
    print(f"  {key}: median {m:.5f} (range {lo:.5f} - {hi:.5f})" + ("" if limit is None else f", threshold {limit}") + verdict)
    return m

ok = True
print("targets")
show("targets", "direct_tick_ms"); t = show("targets", "fast_tick_ms", 0.15)
show("targets", "blast_direct_query_ms"); b = show("targets", "blast_fast_query_ms", 0.01)
i1 = same("targets", "hash_direct", "hash_fast") and same("targets", "blast_hash_direct", "blast_hash_fast")
print(f"  identical results in every run: {i1}; targets found {runs['targets'][0]['targets_found']}, blast units found {runs['targets'][0]['blast_units_found']}")
ok &= i1 and t <= 0.15 and b <= 0.01
print("stillwater")
show("stillwater", "direct_tick_ms"); wtr = show("stillwater", "fast_tick_ms", 0.154)
i3 = same("stillwater", "hash_direct", "hash_fast") and same("stillwater", "moves_direct", "moves_fast")
i3m = same("stillwater", "moving_hash_direct", "moving_hash_fast") and same("stillwater", "moving_moves_direct", "moving_moves_fast")
print(f"  identical results in every run: still map {i3}, moving map {i3m}; moves {runs['stillwater'][0]['moves_fast']}, moving map moves direct {runs['stillwater'][0]['moving_moves_direct']} fast {runs['stillwater'][0]['moving_moves_fast']}")
ok &= i3 and i3m and wtr <= 0.154
print("sight on change")
show("sightfog", "sight_direct_tick_ms"); s = show("sightfog", "sight_fast_tick_ms", 1.332)
i4 = same("sightfog", "sight_hash_direct", "sight_hash_fast")
r0 = runs["sightfog"][0]
print(f"  identical results in every run: {i4}; observers computed per tick {r0['recomputed_per_tick']}, fast state bytes {r0['sight_fast_bytes']}")
ok &= i4 and s <= 1.332
print("fog memory")
show("sightfog", "fog_direct_tick_ms"); f = show("sightfog", "fog_fast_tick_ms", 0.05)
bd, bf = int(r0["fog_direct_bytes"]), int(r0["fog_fast_bytes"])
i2 = same("sightfog", "fog_hash_direct", "fog_hash_fast")
print(f"  bytes direct {bd}, fast {bf} = {100*bf/bd:.2f} % (threshold 10 %); entries {r0['fog_entries']}, cells entering sight per tick {r0['entered_per_tick']}, seen (player, cell) pairs {r0['seen_cells']}")
print(f"  identical results in every run: {i2}")
ok &= i2 and f <= 0.05 and bf <= 0.10 * bd
total = 2.241 - 1.332 + s + (max(0.154, wtr) - 0.154) + t + b + f
print(f"per tick total: 2.241 - 1.332 + sight {s:.3f} + water excess {max(0.154, wtr) - 0.154:.3f} + targets {t:.3f} + blast {b:.4f} + fog {f:.4f} = {total:.3f} ms (threshold 2.5)")
ok &= total <= 2.5
print("RESULT:", "fits" if ok else "does not fit")
