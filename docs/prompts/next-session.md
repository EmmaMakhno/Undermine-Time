# Prompt for the next sessions: milestone `PP1`, from the review of the design document to the first specification files

Each session does one task. Start a new Claude Code session on your highest model with the `Undermine-Time` repository checked out, and paste the text below the line, with the task code of the table in its first line.

## One prompt for every session

The owner may paste this text unchanged into each new session instead of a task code. The session then selects the task itself.

```
Read `CLAUDE.md` first and follow it. Then open `STATUS.md` and `docs/prompts/next-session.md`.

Select one task: the first task in `STATUS.md` with the state "open" whose task file `docs/tasks/<code>.md` exists and whose "Depends on" line lists only tasks that are done or, for a specification file, accepted by the owner. If a task has the state "in work", another session holds it: skip it. Tell me in one sentence which task you selected and why, then do that one task and no other.

You do this work yourself, in the main model of this session. Do not give any part of the design document, the plan, the glossary, the parameter file or a specification file to a subagent or to a lower-priced model. Code for a form or for a tool may be given to one.

If the task is a review (its code ends in b, c or e, or it is `PP1-00a`, `PP1-00b` or `PP1-00c`): do not read the result sections, conversations or notes of the tasks you review, beyond what the task file lists. Report differences and correct nothing.

Ask me only about game rules and about what I see or hear in the game, in one form with the recommended option preselected, built like `docs/questions-form.html`. Do not ask a point I already answered. For money, stores, hosting and tools, take the option that costs nothing and record it in `docs/decisions/`. Write to me in plain, literal sentences. Never open a pull request; commit to `main` and push.

End by telling me in a few plain sentences what the task found or produced, what I have to do before the next session, and whether I can start the next session now.
```

## Order of the sessions

| Step | Task codes | Sessions that may run at the same time | What you do afterwards |
|---|---|---|---|
| 1 | `PP1-00a`, `PP1-00b`, `PP1-00c` | all three | Nothing. Each writes a report. |
| 2 | `PP1-00d` | one | Answer its form, if it shows you one. |
| 3 | `PP1-00e` | one | Nothing, unless it reports open points; then start the two tasks it lists. |
| 4 | `PP1-18` | one | Nothing. |
| 5 | `PP1-01a` | one | Answer its form. |
| 6 | `PP1-01b`, `PP1-01c` | both | Nothing. |
| 7 | `PP1-01d`, then `PP1-01e` | one after the other | Read the page `docs/acceptance/F1.md` and accept the file or return it. |
| 8 | `PP1-19` | one | Read the half page it writes. |
| 9 | `PP1-02a` and `PP1-03a`; later `PP1-04a` and `PP1-05a` | two at a time | As steps 5 to 7 for each file. `PP1-04a` and `PP1-05a` start when you have accepted `F2`. |

`STATUS.md` shows the state of every task. `docs/tasks/<code>.md` holds what each session does.

---

`PP1-00a`

Read `CLAUDE.md` first and follow it. Then read the line of this task in `STATUS.md` and the task file `docs/tasks/<task code>.md`, and do that one task.

You do this work yourself, in the main model of this session. Do not give any part of the design document, the plan, the glossary, the parameter file or a specification file to a subagent or to a lower-priced model. Code for a form or for a tool may be given to one.

If the task is a review (its code ends in b, c or e, or it is `PP1-00a`, `PP1-00b` or `PP1-00c`): do not read the result sections, conversations or notes of the tasks you review, beyond what the task file lists. Report differences and correct nothing.

## State of the repository on 2026-12-09

- `GDD.md` holds the owner's 67 answers of 2026-12-09. `docs/decisions/2026-12-09-gdd-changes-applied.md` records what was changed. No session has reviewed that change yet; `PP1-00a` to `PP1-00e` do.
- `PLAN.md` was revised on 2026-12-09. Part 5 states how a specification file is written and checked: five sessions for each file, steps a to e.
- `spec/README.md` and `tools/spec-index` still describe the file format of 2026-12-07 with ten sections. `PP1-18` brings both to the twelve sections of `PLAN.md` Part 5.2. No rule file is written before `PP1-18` is done.
- `spec/questions.md` holds five open questions about game rules, `Q-GEN-018` to `Q-GEN-022`. The session that writes the specification file each one concerns puts it to the owner.

## Rules for dealing with the owner

- Ask only about game rules and about what the owner sees or hears in the game. For money, stores, hosting and tools, take the option that costs nothing and record it in `docs/decisions/`.
- Do not ask a point the owner already answered. Collect new questions in one form with the recommended option preselected, built like `docs/questions-form.html`, which keeps answers outside the browser window.
- Write to the owner in plain, literal sentences: no metaphor, no terms of the plan, every number explained.
- Never open a pull request. Commit to `main` and push.
- End the session by telling the owner in a few plain sentences what the task found or produced, what the owner has to do next, and which task code to start next.
