# Prompt for the next session: apply the approved rule changes, then revise the plan

Paste everything below the line into a new Claude Code session, on the owner's highest model, with the `Undermine-Time` repository checked out.

---

Read `CLAUDE.md` first and follow it. You do this work yourself. Do not give any part of the design document, the plan, the glossary, the parameter file or a specification file to a subagent or to a lower-priced model.

## State of the repository

- `GDD.md` is the game design document. `PLAN.md` is the master plan. `STATUS.md` lists every task. `spec/` holds the glossary, the parameter file, the question list and the rule index. `tools/spec-index` checks them, and the automated build runs it on every push.
- The setup milestone `PP0` is finished.
- On 2026-12-09 the owner answered 67 open rule questions: `docs/decisions/2026-12-09-form-answers.md`.
- `docs/decisions/2026-12-09-gdd-change-proposal.md` turns the answers into changes to `GDD.md` and lists 45 open points with a recommended reading each.
- `docs/decisions/2026-12-09-gdd-changes-approved.md` records that the owner approved every change and every recommended reading.
- None of it is applied yet. A lower-priced model wrote the proposal, and nobody has reviewed it.

## Task 1: apply the approved changes to `GDD.md`

1. Read the answers file and the proposal completely, and every section of `GDD.md` they touch.
2. Check each proposed change against the owner's answer before you apply it. The owner's own words override the proposal. Where the proposal misreads an answer, apply the answer and record the difference.
3. Edit `GDD.md` for all 67 items, with the rules that follow from them. Keep the section numbers. Update §21 and §23. New numbers are provisional unless the owner called them settled.
4. Search `GDD.md` afterwards for rules the answers removed: spoil as a material, the rewind counter, hill speeds of 90% and 110%, "the map's base ground level", the gate formula with w and d, "no boats", the old human chain.
5. Bring `spec/params.toml` in line with the new §23. The tests of `tools/spec-index` must pass without weakening any check. Regenerate `spec/index.md`.
6. Correct `spec/glossary.md` for every changed or removed term. Close the settled questions in `spec/questions.md`.
7. Record in `docs/decisions/` what you changed, section by section, and every point where you departed from the proposal.

Commit and push to `main` after each step that leaves the build passing.

## Task 2: revise `PLAN.md`

The plan was written before the answers. Revise it so that it is true again:

- Part 0: add the owner's decisions of 2026-12-08 and 2026-12-09 (the approval, and who writes plan and specification).
- Part 1: the system inventory for rules that were added, removed or replaced (for example no rewind counter, trade carriers, the start by glider, the collapse rule, the slope model); the design gaps and contradictions that the answers closed; the risks that changed.
- Parts 3 to 7: milestones, tasks, specification files, the first playable version and the §21 items, wherever the changed rules alter them.
- Part 8: the estimates, with the rule that plan and specification work runs on the highest model only.
- Part 10: remove answered questions.
- Then bring `STATUS.md` in line and write the task files of milestone `PP1` in `docs/tasks/`.

## Task 3: hand over

End by writing `docs/prompts/next-session.md` anew: the prompt for the session after yours, which starts the specification files of `PP1`. Tell the owner in a few plain sentences what changed and give them that prompt.

## Rules for dealing with the owner

- Ask only about game rules and about what the owner sees or hears in the game. For money, stores, hosting and tools, take the option that costs nothing and record it.
- Do not ask a point the owner already answered. Collect new questions in one form with the recommended option preselected, built like `docs/questions-form.html`, which keeps answers outside the browser window.
- Write to the owner in plain, literal sentences: no metaphor, no jargon from the plan, numbers explained.
- Never open a pull request. Commit to `main` and push.
