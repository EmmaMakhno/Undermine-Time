# Open questions for the owner

This file holds every question about a rule that only the owner can answer. A session that finds a contradiction or a gap in `GDD.md` does not resolve it. The session writes the question here, and the owner decides (`PLAN.md` Part 5.7 and Part 9.2). A question that is not about a rule belongs in the task file of the session, not here.

## Format

Questions are grouped by file. Each group has a heading of level 2 with the name of the specification file. A question that concerns no single file stands under the heading `## General`.

Each question has this form:

```markdown
### Q-W2-001: <the question in one sentence>

- Status: open
- Asked: <date as YYYY-MM-DD>, task <task code>
- Rules: <rule identifiers the answer affects, or "none yet">
- GDD says: <what GDD.md states, with section numbers>
- Options:
  1. <option>. Effect: <practical effect>.
  2. <option>. Effect: <practical effect>.
- Recommendation: <option number and reason>
- Decision: <empty while the question is open>
```

Rules for entries:

1. The question identifier is `Q-`, the code of the file (`W2` for `W2-water.md`, `GEN` for the group "General"), a hyphen and a number of three digits. The number is assigned once per file code, in order of creation, and is never reused.
2. "Status" is `open` or `answered`.
3. When the owner answers, the session that records the answer sets "Status" to `answered` and writes into "Decision" the date and the decision file in `docs/decisions/`. The entry stays in this file.
4. A specification file cannot be accepted while one of its questions is open.

## Questions

There is no question yet.
