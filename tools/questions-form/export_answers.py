"""Writes the owner's answers, as the published form stored them, into a decision file.

Usage: python3 tools/questions-form/export_answers.py <dump of the form's answers> <output .md> <date>
The dump holds one JSON object per line: {"id": ..., "data": {c, w, n, question, option_text, recommended}}.
The answers are copied character for character; nothing is corrected or shortened.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
from parse import parse  # noqa: E402


def main():
    dump, out, date = sys.argv[1:4]
    ans = {}
    for line in open(dump, encoding="utf-8"):
        line = line.strip()
        if not line:
            continue
        d = json.loads(line[line.index("{"):])
        ans[d["id"]] = d["data"]
    qs = parse(os.path.join(ROOT, "spec", "questions.md"))
    shown = [q for q in qs if q["id"] in ans]
    later = [q["id"] for q in qs if q["id"] not in ans]
    answered = 0
    body = []
    group = None
    for q in shown:
        a = ans[q["id"]]
        if q["group"] != group:
            group = q["group"]
            body.append("## " + group + "\n")
        body.append("### %s %s" % (q["id"], q["title"]))
        c = a.get("c", -1)
        own = (a.get("w") or "").strip()
        note = (a.get("n") or "").strip()
        if c > 0:
            answered += 1
            opt = next((o for o in q["options"] if o["n"] == c), None)
            rec = " (recommended)" if c == q["rec"] else " (not the recommended option, which is %d)" % q["rec"]
            body.append("Chosen: Option %d%s: %s" % (c, rec, opt["name"] if opt else a.get("option_text", "")))
        elif c == 0 and own:
            answered += 1
            body.append("Chosen: Other")
            body.append("Own answer: " + own)
        else:
            body.append("Chosen: no answer")
        if note:
            body.append("Notes: " + note)
        body.append("")
    head = [
        "# Undermine Time: the owner's answers to the questions of the pipeline",
        "",
        "Exported %s from the form `docs/owner-questions-form.html` (published page, artifact `ca61be60-dc35-4c12-95a1-c595f450f92b`). The form showed %d questions; %d have an answer. The text after \"Own answer:\" and \"Notes:\" is the owner's, copied character for character. The option numbers are those of `spec/questions.md` on the day of export." % (date, len(shown), answered),
        "",
    ]
    if later:
        head.append("Open questions that the form did not yet show on that day, and that therefore have no answer here: " + ", ".join("`%s`" % i for i in later) + ".")
        head.append("")
    open(out, "w", encoding="utf-8").write("\n".join(head + body))
    print(len(shown), "shown,", answered, "answered,", len(later), "not shown:", later)


if __name__ == "__main__":
    main()
