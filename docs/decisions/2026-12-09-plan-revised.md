# Revision of the plan, 2026-12-09

This file records what the owner decided for the revision of `PLAN.md` on 2026-12-09 and which defaults the session took.

## 1. The owner's decision on the quality of the specification

The owner's words at the start of the session: "I want the plan for the specs written so that the specs are developed with the utmost quality".

In force from this date (`PLAN.md` Part 0, decision 16; Part 5):

1. Every specification file passes through five sessions: writing; a review against the GDD; a reading by a session that has not read the GDD and reports what a programmer would have to guess; correction; a closing review. The plan of 2026-12-07 had three: writing, review, correction.
2. Every file holds a table that accounts for every sentence of the GDD sections it covers, and a list of the details the file fixed where the GDD is silent and a player cannot see the difference.
3. Every expected number of a test that follows from a formula is computed by a script from the parameter file. The reviewing session computes it a second time without reading the first script.
4. `tools/spec-index` checks the form of every file on every change (`PLAN.md` Part 5.9).
5. The first file, `F1`, is finished alone. Task `PP1-19` corrects the procedure from its results before the other files start.
6. Six matches are walked through by hand against the finished specification (`PP4-26` to `PP4-31`).
7. Three review tasks check the changes that were made to `GDD.md`, the parameter file and the glossary on 2026-12-09 before any specification file is written (`PP1-00a` to `PP1-00e`).

## 2. What the decisions of 2026-12-09 cost

Both numbers are estimates from assumptions (`PLAN.md` Part 8); task `PP1-17` replaces them with measured values.

- Pre-production: 540 to 650 sessions and 18 to 29 weeks. The plan of 2026-12-07 gave 370 to 440 sessions and 9 to 15 weeks.
- To version 1.0: 880 to 1,170 sessions and 34 to 56 weeks. The plan of 2026-12-07 gave 700 to 950 sessions and 25 to 42 weeks.

Two causes add up. A specification file takes five sessions instead of three. The plan and the specification run on the highest model only (`2026-12-09-gdd-changes-approved.md`, section 2), and on a subscription that model may use at most half of the weekly limit.

## 3. Defaults that the session took

These points are not game rules. The session took the option below, as `CLAUDE.md` requires.

1. **Systems and files.** The rules added and removed on 2026-12-09 are assigned to the 88 systems and 57 files that existed. No system and no file was added, so no identifier changed.
2. **The identifier `X-SPOIL`.** The GDD no longer has a material called spoil. The system identifier `X-SPOIL`, the file name `X2-spoil-underground-buildings.md` and the directory `sim/spoil` keep the word, because an identifier never changes and the tool holds the list. Rule text uses "dug soil" and "pile site".
3. **The start by glider.** §5.8 starts every match with a glider flight. The flight rules of `G-FLIGHT` are therefore built in the first playable version (`PP5-48`, `PP5-49`); launch towers, glider building and anti-air fire stay in `PR5`.
4. **The low-performance computer.** §21 asks how many units a low-performance computer simulates. `PP2-02` measures on the machine of the automated build, which costs nothing, and on the owner's Windows PC, and records the processor and memory of both.
5. **Numbering of Part 5.** Sections 5.3 to 5.7 of `PLAN.md` keep their numbers, because `CLAUDE.md` and `spec/README.md` cite them. The new sections are 5.8 to 5.12.
6. **`spec/README.md` and the tool** still describe the ten sections of 2026-12-07. Task `PP1-18` brings both to the twelve sections of `PLAN.md` Part 5.2 before the first rule file is written.
