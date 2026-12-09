# `PP1-00e` — Closing review of the corrections to the design document: report

Date: 2026-12-09. Reviewed: commit `1ba9517` (task `PP1-00d`) and the files as they stand after it.

**Result: 3 open differences.** All 91 differences of the three reports are closed. The corrections introduced 3 new differences (E 1 to E 3 below). The tests and the tool pass. Tasks `PP1-00f` (correction) and `PP1-00g` (closing review) continue; this task is "split".

## 1. What was read and how

- The three reports `docs/tasks/PP1-00a-review.md` (17 differences), `PP1-00b-review.md` (29) and `PP1-00c-review.md` (45), in full.
- `docs/decisions/2026-12-09-gdd-review-corrections.md`, in full.
- The diff of commit `1ba9517` for `GDD.md` (every hunk, read word by word), `spec/params.toml`, `spec/glossary.md`, `spec/questions.md` and `STATUS.md`.
- `docs/decisions/2026-12-09-gdd-changes-approved.md` and `docs/decisions/2026-12-09-pipeline.md` in full; of `2026-12-09-form-answers.md` and `2026-12-09-gdd-change-proposal.md` the items that a mark of the decision file cites (UC-07, UC-08).
- The present text of the changed sections of `GDD.md`: §5.4 to §5.8, §6.5, §9.4, §10.2, §10.10, §11.1, §18.2, §18.10, §21, and the rows of §23 that changed.

Checks made by script (the scripts read the files and change nothing):

- Every count of the table "Short forms" of the glossary (25 counts) was taken again from `GDD.md`: all agree.
- The sections named in the nine corrected rows and the two new rows of "Terms used without definition" were taken again from `GDD.md`: all agree.
- Every replaced word of difference C 26 and C 27 was searched in `GDD.md`: none is left.
- Every identifier that a question of `spec/questions.md` lists under "Parameters" was looked up in `spec/params.toml` (difference E 2 comes from this check).
- The new rows of §23 were counted: 17, six of them in the part "Drawing". The tool counts 239 entries.

**Deviation.** The task file states "Do not read the conversation or the notes of `PP1-00d`". To find the read list and the rules of the correction, the first 40 lines of `docs/tasks/PP1-00d.md` were displayed, and they contain the first part of its section "Result" (the counts of what was changed, and the first deviation). No conversation and no other note of `PP1-00d` was read. No judgment below rests on that text: each one rests on the reports, the decision file, the diff and the present files.

## 2. The 91 differences of the three reports

### 2.1 Report A (17 differences): all closed

| No. | Closed | Present text that closes it |
|---|---|---|
| 1 | yes | §16 "Each ordinary building has a height in levels … The heights are open (§21)"; §11.2 states the height of the stack; §6.6 states when water covers a building; §21 and §23 list the heights; entry `building.size.height`. |
| 2 | yes | `Q-GEN-023`; §6.5 is written for the recommended option and marked. See E 1 for a sentence of §5.4 that still states the other option. |
| 3 | yes | §5.7 rule 3. |
| 4 | yes | `Q-GEN-024`; §5.8 defines the ruins; §15.7 states that the cells hold the crystals; "ruin" no longer stands for rubble in §6.5 and §8.7. |
| 5 | yes | §5.7, Breaches, marked with `Q-GEN-021`. See E 1 for sentences that still state hit points of a segment. |
| 6 | yes | §23, row "Fall damage". |
| 7 | yes | §7.1 and §23, row "Water depth". |
| 8 | yes | §7.2 and §7.8. |
| 9 | yes | `Q-GEN-025`; the sentence of §5.8 is marked. |
| 10 | yes | §21 holds every value that the report lists. |
| 11 | yes | §10.2, §19.7, §21, §23; entry `soldier.hit.interval` has the value 1. |
| 12 | yes | §10.5. |
| 13 | yes | §5.6. |
| 14 | yes | §5.6 and §18.10. |
| 15 | yes, "not a defect" | The reason cites the owner's words "im not answering that. just do it." The approval file records these words and puts in force, as its rule 2, that every "Still unclear" point is decided by its "Recommended" reading. The proposal lists the point as "Still unclear" 1 of UC-07 with the recommended reading "spies attack only spies … 'every other unit' in your answer then means every soldier unit". The words support the reason. |
| 16 | yes | §12.1 and §23: 50% of all damage. The owner's answer UC-07 says "everything", and rule 3 of the approval puts the owner's words before the proposal. |
| 17 | yes | §23, row "Worker and soldier cost (food only); time to recruit a worker and to produce a soldier". The mark in the decision file names another row: see E 3. |

### 2.2 Report B (29 differences): all closed

| No. | Closed | Present text that closes it |
|---|---|---|
| 1 | yes | The line of §3.2 is removed; §18.9 "their loads go to storage". |
| 2 | yes | `Q-GEN-026`; §9.4 states the order, defines "idle" and limits the switch order. |
| 3 | yes | `Q-GEN-027`; §8.8, §21, §23; the entry `trade_carrier.move.speed` is removed. |
| 4 | yes | §18.10 names the trade carrier; `Q-GEN-028`; §8.8. |
| 5 | yes | `Q-GEN-029`; §8.8. |
| 6 | yes | §4.4 and §9.3. |
| 7 | yes | `Q-GEN-030`; §15.5. |
| 8 | yes | §5.8, Teams, defines an enemy; `Q-GEN-031` for building in a teammate's zone. The second point of the report, a teammate's gate, needs no question: §5.5 states "The owner opens and closes a gate" and "A closed gate blocks every unit", and a teammate is not the owner. |
| 9 | yes | §5.8, Start. |
| 10 | yes | §13.1 and §13.2. |
| 11 | yes | `Q-GEN-032`; §5.8, Countdown. |
| 12 | yes | `Q-GEN-033`; §5.8, Victory conditions. |
| 13 | yes | The seven places write "time towers" or "a time tower". |
| 14 | yes | `Q-GEN-034`; §15.7. |
| 15 | yes | §5.8 and §15.7 are marked with `Q-GEN-019`. |
| 16 | yes | `Q-GEN-035`; §5.8. |
| 17 | yes | `Q-GEN-036`; §3.2. |
| 18 | yes | `Q-GEN-037`; §19.5. |
| 19 | yes | §18.10 holds each of the eleven orders that the report lists. |
| 20 | yes | §5.7, first paragraph; `Q-GEN-038`; §6.6. |
| 21 | yes | (a) §13.6, §16. (b) §11.1. (c) §8.1, §12.4, §10.9, §11.1, §21, §23. (d) §10.8. |
| 22 | yes | Parts (a) to (m): each cited section now states the value as open or provisional; the entry of §21 on the human chain no longer cites §6.2 as the place of the rule. |
| 23 | yes | §21 holds every value of the list. |
| 24 | yes | (a) §5.8. (b) §8.4. (c) §10.10. |
| 25 | yes | §23 has the rows "Automatic spy detection", "Glider launch altitude" and "Largest unit on a mixed ladder stack". The report names the limits 3, 5 and 6; the row holds 5. The limits 3 and 6 are the soldier counts of the two brutes, as difference C 18 states, and the note of `ladder.mixed_stack.soldiers_max` says so. |
| 26 | yes | (a) §5.7 rule 2 and the reading guide. (b) §3.2. |
| 27 | yes | §10.5. |
| 28 | yes | §7.1. |
| 29 | yes | §5.8, Countdown. |

### 2.3 Report C (45 differences): all closed

| No. | Closed | Note |
|---|---|---|
| 1 to 8 | yes | The identifiers, units, formulas and `question` keys are as the report proposes. |
| 9 | yes | `Q-GEN-039`; the entry and §21 cite it. |
| 10 | yes | The entry is `formula_only` with the result "3 units". |
| 11 | yes | The three notes state what the GDD states. The unit stays `hit points`: the tool allows only `hit points` and `hit points per level` for an identifier that ends in `hit_points` (`tools/spec-index/src/lib.rs`), and a check of the tool is not weakened. The decision file records this as default 3. |
| 12, 13 | yes | See B 3 and B 24 (a). |
| 14 to 22 | yes | The notes and the new entries agree with the sections; each new entry has its row in §23. |
| 23 | yes | §8.8, §21, §23; four entries `market.start.<resource>_price`. |
| 24 | yes | §23, part "Drawing", six rows; seven entries. Each value was compared with §18.2 and agrees. The decision file records, as default 2, why no question was asked. |
| 25 | yes | `Q-GEN-040`; §12.1, §21, §23; two entries. |
| 26 to 28 | yes | No replaced word is left in `GDD.md`; "base production building" stands once. |
| 29 | yes | All 25 counts agree with the present `GDD.md`. |
| 30 to 34 | yes | The entries and rows exist; the glossary has 550 entries. |
| 35 | yes | The sections of each corrected row agree with the present `GDD.md`. |
| 36, 37 | yes | Entry "attack (of a soldier)"; row "trench; pit"; the sentence on removed terms. |
| 38 to 45 | yes | The eight entries of `spec/questions.md` read as the report proposes. |

## 3. The hunks of the diff against the items they cite

Every hunk of the diff of `GDD.md` was read against the difference it belongs to. Each changed sentence states what the answer, the approved proposal or the recommended option of the cited question states, and each hunk changes nothing besides. Three kinds of change stand in no difference by number and follow from the corrections:

- the reading guide states the marking of a rule with a question identifier, and §21 lists the open questions as a design decision;
- §21 states that §23 lists every provisional value;
- §18.10 lists the order "open and close a sluice (§7.8)", which difference B 19 does not name and §7.8 contains.

No section number changed. No test file of `tools/spec-index` changed in the commit.

## 4. Open differences

### E 1. `GDD.md` and `spec/glossary.md` — inconsistent (new, from the corrections for A 2 and A 5)

- **What the corrections state.** §6.5: "For a wall, support is counted for each cell of the wall … a wall cell whose last supporting column breaks collapses alone (`Q-GEN-023`)." §5.7 rule 1: "The hit points are counted for each cell of the wall, whatever the length of its segment (`Q-GEN-021`)." §5.7, Breaches: the breach is the one cell whose hit points reached 0.
- **Sentences that still state the other option**, each unchanged by the commit:
  1. §5.4: "Each wall segment stands or falls by its own support (§6.5)."
  2. §5.7, Structure hit points: "Three brutes breach a segment within that time if the segment's hit points are at most \(3\,D_b\,T_s\)".
  3. §5.7, the same paragraph: "so that a segment the attacker can climb is also one three brutes can breach".
  4. §5.7 rule 1: "three Melee-magic-ranged brutes break a 4-level segment (5,600 hit points) in 62 s, and three 2 Melee · 2 Magic · 2 Ranged brutes break a 7-level segment (9,800 hit points) in 54 s". With hit points counted for each cell, 5,600 and 9,800 are the hit points of one cell of a 4-level and of a 7-level wall, not of a segment.
  5. §10.10: "A wall segment a mutant destroys leaves a breach". The sentence before it removes 1/3 of "a structure's maximum hit points" with each hit; for a wall the text does not say whether that is a cell or a segment.
  6. `spec/glossary.md`, the two entries that restate sentence 2 and the breach by three brutes (lines 937 and 1005 of the file as it stands).
- **Effect.** A session that programs §5.4 or §10.10 reads a rule for a segment, and a session that programs §5.7 rule 1 or §6.5 reads a rule for a cell.
- **Proposed correction.** Write each sentence for a cell of the wall and mark it with `Q-GEN-021` (sentences 2 to 5) or `Q-GEN-023` (sentence 1); for example "Each cell of a wall stands or falls by its own support (§6.5, `Q-GEN-023`)" and "break one cell of a 4-level wall (5,600 hit points)". Add the sentences to the line "GDD says" of the two questions, so that an answer for the other option finds them. Correct the two glossary entries with them. The numbers 62 s and 54 s do not change: 3 units attack one cell from one side (§5.7).

### E 2. `spec/params.toml` — missing (new, the kind of difference C 8)

- **Rule.** `spec/README.md` 5.1: the key `question` is required "for every entry that a question of `questions.md` concerns".
- **File.** Ten entries that a question added by `PP1-00d` lists under "Parameters" have no key `question`: `undermining.support.ring_width` (`Q-GEN-023`); `zone.unwalled.radius` (`Q-GEN-025`); `worker.switch.window_time` and `worker.idle.time` (`Q-GEN-026`); `trade.broken_deal.attacker_price_factor`, `trade.broken_deal.victim_price_factor` and `trade.broken_deal.price_time` (`Q-GEN-029`); `match.pause.player_count_max` (`Q-GEN-037`); `building.flood.damage_percent` (`Q-GEN-038`); `structure.damage.ordinary_percent` (`Q-GEN-039`).
- **Proposed correction.** Add the key to each of the ten entries, then run the tool so that `spec/index.md` follows. If an entry is concerned by two open questions and the format allows one identifier only, record which one the entry cites and name the other in the note.

### E 3. `docs/decisions/2026-12-09-gdd-review-corrections.md` — wrong (new)

- **File.** Section 2, the mark of difference A 17: "§23, row 'Healing time': '90% of the time to recruit or produce the unit', as §10.9."
- **What was done.** Difference A 17 concerns the row "Worker and soldier cost and production time" of §23, and that row was corrected: it now reads "Worker and soldier cost (food only); time to recruit a worker and to produce a soldier". The row "Healing time" belongs to difference B 21 (c).
- **Effect.** None in a match. The record states for A 17 a change that belongs to another difference.
- **Proposed correction.** Mark of A 17: "§23, row 'Worker and soldier cost (food only); time to recruit a worker and to produce a soldier': the row names the resource." Name the row "Healing time" under B 21 (c), where the mark already names "§10.9 and §23".

## 5. Tests and tool

- `cargo test --locked --manifest-path tools/spec-index/Cargo.toml`: 34 and 18 tests passed, 0 failed.
- `cargo run --locked --manifest-path tools/spec-index/Cargo.toml -- spec`: "wrote spec/index.md (0 rules, 0 rule files, 239 parameters: 154 with a value, 70 with a missing value, 15 formula only)". The file it wrote equals the file in the repository.

## 6. Numbers

| | Count |
|---|---|
| Differences of the three reports | 91 |
| Closed by a correction | 90 |
| Closed as "not a defect", with a reason that the owner's words support | 1 |
| Still open of the 91 | 0 |
| New differences from the corrections | 3 |
| **Open differences** | **3** |

By kind: inconsistent 1 (E 1); missing 1 (E 2); wrong 1 (E 3). None is a question for the owner: E 1 and E 2 apply questions that are already recorded.

Check O of the task file ("the owner has answered the form of `PP1-00d`, if one exists"): no form exists. By `docs/decisions/2026-12-09-pipeline.md`, item 3, the 23 open questions `Q-GEN-018` to `Q-GEN-040` wait for the owner in `spec/questions.md`.

Nothing was corrected. `PP1-00f` corrects, and `PP1-00g` is the closing review.
