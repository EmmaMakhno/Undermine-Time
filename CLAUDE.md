# Undermine Time

Repository for the video game Undermine Time. `GDD.md` holds the game design document. `PLAN.md` holds the master plan. `STATUS.md` holds the state of every task.

## Git workflow

- Never open pull requests in this repository.
- Commit and merge changes directly into `main`, then push `main`.
- If a session is assigned a working branch, push the work to `main` as well (for example `git push origin <branch>:main`), so `main` always holds the latest work.
- A session whose push is rejected fetches `main`, merges, runs the tests again and pushes.

## How a session starts

1. The owner starts a session with one line: a task code such as `PP0-02`.
2. Read this file, then the task's line in `STATUS.md`, then the task file `docs/tasks/<code>.md`.
3. Read every file in the task's read list completely. Find related rules through `spec/index.md`. Do not read the whole GDD or the whole codebase unless the read list says so.
4. Set the task to "in work" in `STATUS.md` before changing anything.

## Where work is recorded

| What | Where |
|---|---|
| Code, specification, tools | `main` |
| State of the task, commit, sessions used | `STATUS.md` |
| What was done, what was not, deviations, test results | The result section of the task file |
| A question about a game rule | `spec/questions.md`: what the GDD says, the options with their effects in play, a recommendation. The session does not decide. |
| A decision of the owner, or a default a session took | `docs/decisions/<date>-<topic>.md` |
| A measurement | `docs/measurements/` |
| A defect outside the task | A new line in `STATUS.md`. The session does not correct it. |

## What the owner is asked

The owner is asked only about game rules and about what the owner sees or hears in the game. For every question about money, subscriptions, stores, hosting, legal form and tools, take the option that costs nothing and record it in `docs/decisions/`. A question to the owner states the facts with their numbers in ordinary words, explains each option by its effect, and marks the recommended option.

## Who writes what

`GDD.md`, `PLAN.md`, `spec/glossary.md`, `spec/params.toml` and every specification file are written, reviewed and corrected by the main model of a session the owner starts on their highest model. This work is never given to a subagent on a lower-priced model (`docs/decisions/2026-12-09-gdd-changes-approved.md`). Forms, tools and other code may be given to one.

By the owner's decision of 2026-12-09 (`docs/decisions/2026-12-09-pipeline.md`), a session on the highest model may run tasks as a pipeline of agents. Each agent does one task on the same model as the session and counts as such a session. An agent records each question for the owner with its recommended option and continues. It never accepts a file for the owner: a file ends as "reviewed", and later tasks may start on reviewed files.

A specification file passes through five tasks, each a session of its own (`PLAN.md` Part 5.7): a writes the file, b reviews it against the GDD, c reads it as the session that will program it and does not read the GDD, d corrects it, e is the closing review. A session of step b, c or e reads no conversation and no notes of an earlier step. `spec/README.md` holds the format of a file and the checklists.

Questions for the owner are collected in a form that keeps answers outside the browser window (see `docs/questions-form.html`), with the recommended option preselected. The owner is not asked the same point twice.

## Rules of work

1. One task per session. Write only the files in the task's write list.
2. Never change a rule in `GDD.md`, and never change an accepted specification file, outside the change procedure.
3. Never change the expected numbers of a test to make the test pass. If the rule seems wrong, stop and record a question.
4. Every function that implements a rule and every test cites the rule identifier (`PLAN.md` Part 5.3), for example `W-WATER.014`.
5. No number is typed into code. Code reads parameters from `spec/params.toml` (`PLAN.md` Part 5.4).
6. `crates/sim` obeys §19.4: no floating-point types, no hash maps, no standard library. The build enforces this.
7. A task is done when its check has passed. Checks: T = the automated build passes on `main` after the push; R = a review session found no open difference; O = the owner has looked at the result. A session that cannot finish writes a continuation task file that states the remaining work, and sets its task to "split".
8. A review session starts without the conversation of the session it reviews. It reads the task file, the changes and the specification, and writes the differences into `docs/tasks/<code>-review.md`. A separate session corrects them.
9. Sessions that write different directories may run in parallel.
10. Signing keys and store passwords never enter the repository or a session.

## Change procedure

Authority has one order: `GDD.md`, then the specification in `spec/`, then the tests, then the code. A change is made in the same order.

1. A wrong, missing or contradictory rule is recorded as a question.
2. The owner decides. If the decision changes a rule of the GDD, the owner approves the new wording, and the commit that changes `GDD.md` cites the decision.
3. A session lists from `spec/index.md` every rule that cites the changed section. It corrects those rules, the parameters and the glossary, keeps the identifiers, adds a line to `spec/changes.md` and raises the version of each changed file.
4. For systems already built, the tests are corrected first, from the specification, and then the code.
5. The automated build passes, and `STATUS.md` records the change as done.

A balance change is a change of a parameter with the status "provisional". One commit changes `spec/params.toml` and §23 of the GDD together.

## Writing

All prose in this repository follows the same rules: state what a thing does first; define each term at first use; no metaphor and no idiom; one term per concept (`spec/glossary.md`); cite GDD rules as §x.y; check a claim about the outside world against a primary source or mark it unverified. No model identifier appears in any file.

## Defect classes

1. The match is lost or its result is wrong. 2. A system cannot be used as specified. 3. Something looks or reads wrong. 4. A wish. Classes 1 and 2 block a milestone exit.
