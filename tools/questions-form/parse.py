"""Reads spec/questions.md and returns the open questions as a list of dicts."""
import re

FIELDS = ("Status", "Asked", "Rules", "Parameters", "GDD says", "Options", "Recommendation", "Decision")


def parse(path):
    text = open(path, encoding="utf-8").read()
    start = text.index("\n## Questions")
    group = ""
    out = []
    cur = None
    field = None
    for line in text[start:].split("\n"):
        if line.startswith("## "):
            group = line[3:].strip()
            continue
        m = re.match(r"### (Q-[A-Z0-9]+-\d{3}): (.*)", line)
        if m:
            cur = {"id": m.group(1), "title": m.group(2).strip(), "group": group, "options": []}
            for f in FIELDS:
                cur.setdefault(f, "")
            out.append(cur)
            field = None
            continue
        if cur is None:
            continue
        m = re.match(r"- (%s):\s?(.*)" % "|".join(FIELDS), line)
        if m:
            field = m.group(1)
            cur[field] = m.group(2).strip()
            continue
        m = re.match(r"\s+(\d+)\. (.*)", line)
        if m and field == "Options":
            body = m.group(2).strip()
            if " Effect: " in body:
                name, effect = body.split(" Effect: ", 1)
            else:
                name, effect = body, ""
            cur["options"].append({"n": int(m.group(1)), "name": name.strip(), "effect": effect.strip()})
            continue
        if line.strip() and field and field != "Options":
            cur[field] += " " + line.strip()
    res = []
    for q in out:
        if q["Status"] != "open":
            continue
        m = re.search(r"[Oo]ption (\d+)", q["Recommendation"])
        q["rec"] = int(m.group(1)) if m else 0
        res.append(q)
    return res


if __name__ == "__main__":
    import sys
    qs = parse(sys.argv[1])
    for q in qs:
        print(q["id"], len(q["options"]), "rec", q["rec"], "|", q["Recommendation"][:60])
    blob = " ".join(q["title"] + q["GDD says"] + q["Recommendation"] + " ".join(o["name"] + o["effect"] for o in q["options"]) for q in qs)
    print(sorted(set(re.findall(r"\\[a-zA-Z]+|\\[^a-zA-Z]", blob))))
    print(len(blob))
