"""Second measurement: mean, range, ratio, determinism, and the per-tick total of threshold 2."""
import sys, collections
t = collections.defaultdict(list); hashes = collections.defaultdict(set)
for line in open(sys.argv[1]):
    p = line.split()
    if len(p) > 6 and p[3] == "run":
        t[(p[0], p[1])].append(float(p[6])); hashes[(p[0], p[1])].add(p[10])
m = {}
for sc in ["water", "hpa", "sight2"]:
    for sh in ["Square", "Hex"]:
        v = t[(sc, sh)]; m[(sc, sh)] = sum(v) / len(v)
    s, h = t[(sc, "Square")], t[(sc, "Hex")]
    print(f"{sc}: square {m[(sc,'Square')]:.4f} ({min(s):.4f}-{max(s):.4f}) hex {m[(sc,'Hex')]:.4f} ({min(h):.4f}-{max(h):.4f}) "
          f"ratio {m[(sc,'Hex')]/m[(sc,'Square')]:.3f} distinct hashes square {len(hashes[(sc,'Square')])} hex {len(hashes[(sc,'Hex')])}")
for sh in ["Square", "Hex"]:
    water, routes, sight = m[("water", sh)], m[("hpa", sh)] / 1000 * 8, m[("sight2", sh)] * 300 / 2000
    print(f"per tick {sh}: water {water:.3f} + routes {routes:.3f} + sight {sight:.3f} = {water+routes+sight:.3f} ms (limit 2.5)")
