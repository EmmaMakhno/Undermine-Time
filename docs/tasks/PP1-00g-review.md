# `PP1-00g` — Second closing review of the corrections to the design document: report

Date: 2026-12-09. Reviewed: commit `ba48944` (task `PP1-00f`) and the files as they stand after it.

**Result: 0 open differences.** The three differences E 1, E 2 and E 3 of `docs/tasks/PP1-00e-review.md` are closed. The corrections of `PP1-00f` introduced no new difference. The tests and the tool pass.

## 1. What was read and how

- `docs/tasks/PP1-00e-review.md`, in full.
- `docs/decisions/2026-12-09-gdd-review-corrections.md`, in full, with its new section 8; `docs/decisions/2026-12-09-gdd-changes-approved.md` and `docs/decisions/2026-12-09-pipeline.md`.
- The diff of commit `ba48944` for `GDD.md`, `spec/glossary.md`, `spec/questions.md`, `spec/params.toml` and the decision file: every hunk, word by word.
- The present text of `GDD.md` §5.4, §5.6, §5.7, §6.5 and §10.10; the changed entries of `spec/glossary.md`; the questions `Q-GEN-021` and `Q-GEN-023`; the ten changed entries of `spec/params.toml`; `spec/README.md` section 5.
- Of `docs/tasks/PP1-00f.md` only the part above the section "Result" (the read list and the rules of the correction). No conversation and no note of `PP1-00f` was read.

Checks made by script (the scripts read the files and change nothing):

- Every sentence of `GDD.md` and of `spec/glossary.md` that holds "segment" was listed and read (section 3.1).
- Every sentence of the two files that holds "wall" together with a word for hit points, destruction, collapse, support, a breach, breaking or weakening was listed and read (section 3.1).
- Every identifier that a question of `spec/questions.md` lists under "Parameters" was looked up in `spec/params.toml`, and its key `question` was compared with the question (section 3.2).
- Every count of the glossary table "Short forms" (25 counts) was taken again from `GDD.md`.

## 2. The three differences

| No. | Closed | Present text that closes it |
|---|---|---|
| E 1 | yes | Each of the five sentences of `GDD.md` and the two glossary entries that the report lists now states the rule for a cell of the wall and carries the mark of its question. 1: §5.4 "Each cell of a wall stands or falls by its own support (§6.5, `Q-GEN-023`)." 2: §5.7 "Three brutes breach a wall within that time if the hit points of the cell they attack are at most \(3\,D_b\,T_s\) … (`Q-GEN-021`)." 3: §5.7 "so that a wall the attacker can climb is also one in which three brutes can breach a cell (`Q-GEN-021`)." 4: §5.7 rule 1 "break one cell of a 4-level wall (5,600 hit points) in 62 s, and … break one cell of a 7-level wall (9,800 hit points) in 54 s (`Q-GEN-021`)." 5: §10.10 "For a wall, a hit removes 1/3 of the maximum hit points of the cell of the wall that the mutant hits, and a cell of a wall that a mutant destroys leaves a breach that every unit passes at normal speed (§5.7, `Q-GEN-021`)." 6: the glossary entries "survival time" and "tower protection targets" restate sentence 2 and the first target of §5.7 as they now read. The line "GDD says" of `Q-GEN-021` and of `Q-GEN-023` quotes each old sentence and states that an answer for the other option changes it. |
| E 2 | yes | Each of the ten entries has the key `question` with the identifier that the report names. No value, unit or status of the ten entries changed in the diff. |
| E 3 | yes | Section 2 of the decision file, mark of A 17: "§23, row 'Worker and soldier cost (food only); time to recruit a worker and to produce a soldier': the row names the resource." Section 3, mark of B 21 (c): names the row "Healing time". Both rows exist in §23 of `GDD.md` under these names. The diff removes two table lines of the file and no other. |

No difference is marked "not a defect".

## 3. The corrections of `PP1-00f` against the differences they cite

### 3.1 `GDD.md` and `spec/glossary.md`

The diff of `GDD.md` has eight hunks on nine lines. Each changed sentence was read against the recommended option of the question it is marked with: option 1 of `Q-GEN-021` (hit points are counted for each cell of a wall, and the breach is the cell that reaches 0) and option 2 of `Q-GEN-023` (support is counted for each cell of a wall).

- Five hunks hold the five sentences of E 1 (table above).
- Four more sentences were changed, as rule 1 of the task file of `PP1-00f` requires for "every other sentence that states hit points, support, destruction or a breach for a wall segment": §5.4 "A destroyed tower does not weaken the walls joined to it: each of their cells keeps its hit points and its structural state (`Q-GEN-021`)"; §5.7, first target, "three brutes attacking the same cell of a wall survive the fire of the two towers at the ends of its segment long enough to destroy the cell (`Q-GEN-021`)"; §5.7 rule 3 "Defender workers rebuild the destroyed cells of a wall from the rubble on site (`Q-GEN-021`)"; §5.7 "units that cross by a ladder can attack the same cell of the wall from the far side. With 3 attackers on each side of a cell, attacking from both sides breaks the cell twice as fast (`Q-GEN-021`)." Each states option 1 of `Q-GEN-021` and is marked.
- One sentence was reworded without a mark: §5.7 rule 4, "brutes at an unwatched segment breach it without warning" (before: "break it"). The new wording states no hit points and no destruction of a segment. It is true for both options of `Q-GEN-021`: with either option the brutes open a breach in the segment. A mark is required for a rule that is written for one option of a question; this sentence is not such a rule. Not a difference.
- No number changed: 1,400, 5,600, 9,800, 62 s, 54 s and 1/3 stand. No section number changed. Nothing else changed in any hunk.

The clause added to §10.10, "a hit removes 1/3 of the maximum hit points of the cell of the wall that the mutant hits", adds no rule: the sentence before it states 1/3 of a structure's maximum hit points for each hit, and §5.7 rule 1 states that the hit points of a wall are counted for each cell. `GDD.md` does not state which cell of a wall a mutant hits when its path crosses more than one cell; it states only that a mutant hits every structure that stands in its path. This was so before `PP1-00f` and is not a difference of the correction. The specification file for mutants must state it, and records a question if the GDD does not decide it.

Search for sentences that are left. Every sentence of `GDD.md` that holds "segment" and does not concern a glider flight was read (22 sentences). None states hit points, support or destruction for a segment without a mark:

- §5.1, §5.2, §5.5, §18.9: how a segment is built, its length, its height, and the insertion of a gate.
- §5.6: "A brute in breach mode attacks the segment instead" names the target of the order; the ladder stands "across the segment".
- §5.7: "the ends of its segment" and "whatever the length of its segment", both in marked sentences; "A tower attached to the breached segment stays standing", which holds when one cell of the segment is destroyed; "at an unwatched segment" (twice), "Anywhere along any segment", "One segment, which the defender can gather at", "in sight of every segment", which state where an attack happens and what the defender sees.

Every sentence of `GDD.md` that holds "wall" with a word for hit points, destruction, collapse, support, a breach, breaking or weakening and does not hold "segment" was read (50 sentences). Each one either is written for a cell and marked, or names no count of hit points and no unit of support. Two were weighed: §10.10 "three hits destroy any building, wall, or tower" is followed at once by the marked sentence that states the cell for a wall; §23 "Wall repair time: 2× the time to breach it" names the breach, and the breach is one cell by §5.7.

`spec/glossary.md`: the diff changes four entries and the count of "segment". "survival time", "tower protection targets", "repair (of a breach)" and "mutant hit" restate the present sentences of §5.7 and §10.10 word for word, with the marks. The entry "repair (of a breach)" stated before "63% of the segment's stone, and the remaining 37%"; it now restates §5.7 rule 3. Every entry that holds "segment" was read: "breach mode", "conversion (of a brute into a ladder)", "ladder", "ladder mode", "wall", "wall segment" state no hit points, support or destruction; "wall hit points" states "for each cell of the wall, whatever the length of its segment (`Q-GEN-021`)". No glossary entry still holds a sentence in the wording that `PP1-00f` replaced in `GDD.md`. All 25 counts of the table "Short forms" agree with the present `GDD.md`; "segment" stands 36 times. The number of glossary entries did not change.

### 3.2 `spec/questions.md` and `spec/params.toml`

- The diff of `spec/questions.md` changes the line "GDD says" of `Q-GEN-021` and of `Q-GEN-023` and nothing else. The eight sentences quoted for `Q-GEN-021` and the one quoted for `Q-GEN-023` are the sentences that the diff of `GDD.md` removes. No option, no recommendation and no status changed.
- The 40 questions list 49 identifiers of existing entries under "Parameters". Each of the 49 entries has the key `question` with the identifier of the question that lists it. Eight more identifiers on these lines name no entry: `soldier.reference.hit_points`, `soldier.reference.damage_rate`, `soldier.melee.cost`, `soldier.ranged.cost`, `soldier.magic.cost` and `worker.production.cost` are the former names of entries, and `worker.chain.workers_per_cell` and `trade_carrier.move.speed` are entries that were removed; each line says so.
- The diff of `spec/params.toml` adds ten lines, one key `question` to each of the ten entries of E 2, and changes nothing else.

### 3.3 Other files

- `docs/decisions/2026-12-09-gdd-review-corrections.md`: the two marks of E 3 and the new section 8. Section 8 lists nine changed sentences, and the diff of `GDD.md` holds these nine and the unmarked rewording of rule 4, which section 8.1 also names.
- No file of `tools/` changed in the commit. `spec/index.md` did not change; the tool does not write the key `question` into it.

## 4. Open differences

None.

## 5. Tests and tool

- `cargo test --locked --manifest-path tools/spec-index/Cargo.toml`: 34 and 18 tests passed, 0 failed.
- `cargo run --locked --manifest-path tools/spec-index/Cargo.toml -- spec`: "wrote spec/index.md (0 rules, 0 rule files, 239 parameters: 154 with a value, 70 with a missing value, 15 formula only)". The file it wrote equals the file in the repository.

## 6. Numbers

| | Count |
|---|---|
| Differences of `PP1-00e` | 3 |
| Closed by a correction | 3 |
| Closed as "not a defect" | 0 |
| New differences from the corrections of `PP1-00f` | 0 |
| **Open differences** | **0** |

## 7. What this report settles

- The check R of the tasks `PP1-00a`, `PP1-00b`, `PP1-00c`, `PP1-00d`, `PP1-00e` and `PP1-00f` has passed: the 91 differences of the three reports and the 3 differences of the closing review are closed, and no difference is open.
- `PLAN.md`, Part 3, names `docs/tasks/PP1-00e-review.md` in the exit condition of milestone `PP1` ("lists no open difference"). That report lists three, and this report finds the three closed. The part of the exit condition that names `docs/tasks/PP1-00e-review.md` is met by this report.
- The files stay "reviewed", not accepted (`docs/decisions/2026-12-09-pipeline.md`, item 4). The 23 open questions `Q-GEN-018` to `Q-GEN-040` wait for the owner in `spec/questions.md`; `GDD.md` is written for the recommended option of each and marked.

Nothing was corrected by this task.
