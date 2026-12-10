# Code starts now, and each specification file gets one review and one correction, 2026-12-10

The owner chose two changes on 2026-12-10, about 17:00 UTC, in session_01BsZbzUeWQeGbYzqHWib8AK. The owner's words: "do this", followed by points 1 and 2 of that session's proposal:

> 1. Start the code now, alongside the checking. The first code tasks (`PP1-06` to `PP1-16`) build the engine core: number math, the game clock, save and rewind, the server, and a Godot scene with one unit walking. They follow the five rule files that already exist. [...]
> 2. Cut the review rounds. Use one review and one fix per rule file instead of five to nine steps. [...] The cost is that more rule mistakes reach the code, where they get fixed when tests or play show them.

The owner also allowed the agents to take over the tasks claimed by the deleted session_01BsZbzXWZzc9Um7AZ5QnhBS and to push to `main` without asking for each step (`docs/decisions/2026-12-10-parallel-lanes.md`).

## 1. Code starts on the rule files as they stand

The build tasks `PP1-06` to `PP1-16` start now. Their "Depends on" lines ask for the acceptance of `F1`, `F2`, `F3`, `A1` and `N1`. That condition is replaced: a build task starts once the build tasks it depends on are done, and it reads the rule file as it stands on `main` when the task starts.

When `PP1-21c` or `PP1-21d` later changes a rule that code already implements, the code is corrected by the change procedure of `CLAUDE.md`: tests first, then code. A final task of the build lane compares the code with every rule changed since the code was written.

A build task that finds a rule it cannot program without a guess records a question in `spec/questions.md`, in the section of that file, with its recommended option. It then programs the recommended option, cites the question identifier in the code and the test, and counts the question in its line in `STATUS.md`. This follows `docs/decisions/2026-12-10-specification-model.md`, section 2, item 1, in place of the sentence "stop ... and do not decide it" in the task files.

A build task with check R gets one review session (`docs/tasks/<code>-review.md`) and one correction session, and no second review.

## 2. Three steps per specification file instead of five

From this date, every specification file not yet past step b passes three steps (`PLAN.md` Part 5.7):

| Step | Work |
|---|---|
| a | Writes the file, as before. |
| b | One review. It applies the checklist of step b (against the GDD, reading the GDD sections first) and the checklist of step c (as the programmer) in one report, `docs/tasks/<code>b-review.md`. |
| d | Corrects every difference of that report, as before. It then reads every changed rule against the nine conditions of 5.8, sets the status "reviewed", and writes the page for the owner, `docs/acceptance/<file code>.md`. |

Steps c and e are not performed. The second reviews `PP3-39` to `PP3-42` are not performed.

For the changes of 2026-12-10: `PP1-21b` and `PP1-21c` are each the one review of their own files, `PP1-21d` is the one correction, and `PP1-21e` is not performed. `PP1-21d` therefore also sets the five rule files to "reviewed" and rewrites `docs/acceptance/F1.md` to `N1.md`.

## 3. What the owner gives up

On file `F1` the procedure measured what the removed steps found (`PLAN.md` Part 5.7, "Counts"):

- **Step c:** found 25 differences that step b missed.
- **Closing reviews:** found 5 more differences, then 3 more.

With the new procedure, defects of these kinds reach the code. There they are found by tests, by build sessions that record questions, and by play. Risk `RP-09` is measured as before, from the questions that build sessions record.
