# One orchestrating session, two machines, and an earlier start of `PP3`, 2026-12-10

The owner's words, 16:37 UTC: "figure out how to continue building undermine time game with as many parallel agents as needed use this computer and cloud both to do it as convenient and needed. stop all other sessions and checkpoint what they were doing first to not lose work then start it here".

## 1. Sessions stopped and work saved

| Session | What it was doing | What happened to its work |
|---|---|---|
| "Undermine Time specification pipeline" (session_01BsZbzXWZzc9Um7AZ5QnhBS) | Workflow 3: the reviews `PP1-21b` and `PP1-21c`, claimed at 16:30 UTC | The session was deleted at about 16:35 UTC, before either report reached `main`. Its claims are released to session_01BsZbzUeWQeGbYzqHWib8AK on the owner's order, and both reviews start again. Its hourly scheduled task was disabled, then deleted. |
| "Undermine Time prototype tasks" (session_01BsZbzWUKmn6XFZk864tpv8) | A first review of `PP2-03`, repeating the 3-hour match | Stopped at 16:39 UTC. The rewritten result files of runs 3 and 4 are on branch `checkpoint/prototype-tasks-main` (commit f273cad); no review report was written. |
| "Undermine Time specification pipeline" (session_01BsZbzX8Xvkb6qkLpHkhSES) | Nothing; waiting for the owner | No unsaved work; every branch it pushed is contained in `main`. |

## 2. Two lanes on two machines

1. Session_01BsZbzUeWQeGbYzqHWib8AK runs the specification and the code: `PP1-21b` to `PP1-21e` with any further correction rounds, then the build tasks `PP1-06` to `PP1-16`, the `PP3` files, and `PP1-17`. It runs them as workflows of agents on its own model, each agent in its own git worktree. An hourly scheduled task, approved by the owner, resumes it after a stop by the usage limit.
2. Session_01BsZbzTqYej41s3Mzi2kNMk, a second cloud machine approved by the owner, runs the prototype tasks: the review of `PP2-03`, then `PP2-04` to `PP2-07` and the summary `PP2-08`. Timing measurements need a machine on which no build runs at the same time, so they do not share a machine with the code tasks. `PP2-09` waits for the owner's decisions on `PP2-08`.

The two lanes write different files. Both follow the claim rule and the shared-file rules of `CLAUDE.md`.

## 3. `PP3` starts before `PP1-17`

`PLAN.md` Part 4 lets `PP1-17` write the task files of the first `PP3` files after every other `PP1` task. Step a of a `PP3` file needs only the files in its "Files read" column, with the status "reviewed" (`docs/decisions/2026-12-09-pipeline.md`, item 4). `PP3-01` (`W1`) and `PP3-02` (`U1`) read only `F2` and `F3`.

Decision, to run as many agents in parallel as the owner asked: once the closing review of the changes of 2026-12-10 has set `F1`, `F2`, `F3`, `A1` and `N1` to "reviewed", the specification lane writes the task files of each `PP3` file whose files read are "reviewed". It starts their steps a to e alongside the build tasks. Each task file is written in the form of `docs/tasks/PP1-05a.md` to `PP1-05e.md`, from the row of `PLAN.md` Part 4, after a check that it does not exist on `origin/main`. `PP1-17` keeps its audit. It writes only the task files that do not exist by then.
