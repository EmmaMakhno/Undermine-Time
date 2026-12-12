"""Reads the output of measure.sh and prints mean, low, high and the hex/square ratio."""
import sys, collections
t = collections.defaultdict(list); hashes = collections.defaultdict(set)
for line in open(sys.argv[1]):
    p = line.split()
    if len(p) > 6 and p[3] == "run":
        t[(p[0], p[1])].append(float(p[6])); hashes[(p[0], p[1])].add(p[10])
for sc in ["water", "routes", "sight"]:
    s, h = t[(sc, "Square")], t[(sc, "Hex")]
    ms, mh = sum(s)/len(s), sum(h)/len(h)
    print(f"{sc}: square {ms:.4f} ({min(s):.4f}-{max(s):.4f}) hex {mh:.4f} ({min(h):.4f}-{max(h):.4f}) ratio {mh/ms:.3f} "
          f"hashes square {len(hashes[(sc,'Square')])} hex {len(hashes[(sc,'Hex')])}")
