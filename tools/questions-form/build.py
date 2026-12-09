"""Builds docs/owner-questions-form.html from the open questions of spec/questions.md.

Usage: python3 tools/questions-form/build.py <date as YYYY-MM-DD>
The form shows one card per open question with its options and the recommended option.
Answers are stored by the page under the question identifier, so a rebuilt form keeps them.
"""
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
from parse import parse  # noqa: E402


def plain(t):
    """Turns the formula marks of the questions file into plain text."""
    t = t.replace("\\(", "").replace("\\)", "").replace("\\,", " ")
    t = re.sub(r"\\mathrm\{([^}]*)\}", r"\1", t)
    t = re.sub(r"\\sqrt\{([^}]*)\}", r"√(\1)", t)
    t = re.sub(r"\\sqrt\[3\]\{([^}]*)\}", r"∛(\1)", t)
    t = re.sub(r"_\{([^}]*)\}", r"_\1", t)
    t = re.sub(r"\^\{([^}]*)\}", r"^\1", t)
    return t


def main():
    date = sys.argv[1]
    qs = parse(os.path.join(ROOT, "spec", "questions.md"))
    data = []
    for q in qs:
        why = re.sub(r"^[Oo]ption \d+[.,]?\s*", "", q["Recommendation"])
        data.append({
            "id": q["id"],
            "group": "General" if q["group"] == "General" else "File " + q["group"],
            "title": plain(q["title"]),
            "gdd": plain(q["GDD says"]),
            "options": [{"n": o["n"], "name": plain(o["name"]), "effect": plain(o["effect"])} for o in q["options"]],
            "rec": q["rec"],
            "why": plain(why),
        })
    tpl = open(os.path.join(HERE, "template.html"), encoding="utf-8").read()
    blob = json.dumps(data, ensure_ascii=False).replace("<", "\\u003c")
    html = tpl.replace("__DATA__", blob).replace("__COUNT__", str(len(data))).replace("__DATE__", date)
    out = os.path.join(ROOT, "docs", "owner-questions-form.html")
    open(out, "w", encoding="utf-8").write(html)
    print(len(data), "questions,", len(html), "bytes ->", out)


if __name__ == "__main__":
    main()
