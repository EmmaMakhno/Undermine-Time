# Corrections after the three reviews of the design document

Date: 2026-12-09. Task: `PP1-00d`. Written by an agent of the specification pipeline (`docs/decisions/2026-12-09-pipeline.md`), on the same model as the session the owner started.

This file states, for each numbered difference of the three review reports, what was done. The reports are `docs/tasks/PP1-00a-review.md` (17 differences), `docs/tasks/PP1-00b-review.md` (29 differences) and `docs/tasks/PP1-00c-review.md` (45 differences). Each difference carries one of two marks:

- **corrected**, with the section or the file that was changed;
- **not a defect**, with a reason that cites the owner's words.

The files changed are `GDD.md`, `spec/params.toml`, `spec/glossary.md`, `spec/questions.md` and, by the tool, `spec/index.md`. No section number of `GDD.md` changed. The file ends as "reviewed" material for task `PP1-00e`; no file was accepted for the owner.

## 1. What decided a correction

The order is the order of `docs/decisions/2026-12-09-gdd-changes-approved.md`:

1. The owner's own words in `docs/decisions/2026-12-09-form-answers.md`.
2. The text of the proposal `docs/decisions/2026-12-09-gdd-change-proposal.md`, which the owner approved with the words "i want you to approve it".
3. Where the proposal lists a point under "Still unclear", its line "Recommended". The owner's words for these points: "im not answering that. just do it."
4. A number that the proposal chose is provisional.

Where these four did not decide a difference that changes what happens in a match, the difference became a question in `spec/questions.md` (`Q-GEN-023` to `Q-GEN-040`, 18 questions). By the pipeline decision the owner was not asked and no form was built. The rule in `GDD.md` is written for the recommended option, and the sentence carries the question identifier in brackets. The reading guide of `GDD.md` now states this marking. When the owner answers a question with another option, the marked sentences are the ones to change, by the change procedure.

A correction for a difference that the reports call a question is marked "corrected" here when the text is written for the recommended option and marked. The question stays open in `spec/questions.md`.

## 2. Report A: `docs/tasks/PP1-00a-review.md`

| No. | Item | Mark | What was done |
|---|---|---|---|
| 1 | TD-01, WA-01 | corrected | The height of a building decides its roof (§6.5) and when water covers it (§6.6), and no section stated the heights of ordinary buildings. §16 now states that they are open; §11.2 states the stack height of a university on a combining center as part of that open value; §21 and §23 list "Building heights"; `params.toml` has `building.size.height` with no value. §6.6 states when water covers a building completely. |
| 2 | TD-01 | corrected | Question `Q-GEN-023`. §6.5 is written for the recommended option: the support of a wall is counted for each cell. |
| 3 | TD-04 | corrected | §5.7 rule 3: rubble returns the fraction \(q\) of the stone and metal it still records; rubble that was recycled or dug returns nothing. |
| 4 | TD-04 | corrected | Question `Q-GEN-024`. §5.8 defines the ruins of a time tower as the cells it stood on; §15.7 states that the cells hold the crystals; §6.5 and §8.7 no longer write "ruin" for rubble. |
| 5 | TD-04 | corrected | §5.7, Breaches: the destroyed cells of a wall become rubble, with `Q-GEN-021`, which decides whether a cell or a segment is destroyed. |
| 6 | TD-05 | corrected | §23, row "Fall damage": the cell now states the first level and the fall without damage, as §10.5 does. |
| 7 | WA-01 | corrected | §7.1 and §23, row "Water depth": water rises higher than its source only where a pump lifts it (§7.9). |
| 8 | WA-02 | corrected | §7.2 defines a drained channel; §7.8 writes "cell of a channel, or of a trench dug for one". |
| 9 | WT-02 | corrected | Question `Q-GEN-025`. The sentence of §5.8 on the 5-cell zone in a breached ring stays and is marked. |
| 10 | WT-04, WA-01, TD-05, UC-07 | corrected | §21 lists the provisional values that had no entry; see B 23. |
| 11 | UC-02 | corrected | §10.2, §19.7, §21 and §23: \(t_{\mathrm{hit}}\) is 1 s (provisional), as the proposal's recommendation for UC-02 states; `soldier.hit.interval` has the value 1 and cites `Q-GEN-018`. |
| 12 | UC-04 | corrected | §10.5: one standing unit per cell; units pass through a cell and do not stop on an occupied one; whether larger units take more than one cell is open (§21). |
| 13 | UC-06 | corrected | §5.6: the panel appears for two or more siege brutes, balanced or not; a brute that is not balanced is listed in breach mode. |
| 14 | UC-06 | corrected | §5.6 and §18.10: the order to cross a wall is given by clicking the wall, and §18.10 lists it. |
| 15 | UC-07 | not a defect | The report asks whether a spy can attack a worker. The proposal lists the point under "Still unclear" of UC-07 with the line "Recommended": a spy attacks only spies, and "every other unit" means every soldier unit. Rule 3 above applies, with the owner's words "im not answering that. just do it." §12.1 states the rule; a sentence "Consequence:" was added that a worker ordered to attack a spy is not attacked back. |
| 16 | UC-07 | corrected | §12.1 and §23: a spy takes 50% of all damage, from attacks, flooding and falls, except damage dealt by spies. The owner's answer UC-07 says "everything", and the proposal's own reading says "all damage". No question was needed. |
| 17 | UC-08 | corrected | §23, row "Worker and soldier cost (food only); time to recruit a worker and to produce a soldier": the row names the resource. |

## 3. Report B: `docs/tasks/PP1-00b-review.md`

| No. | Item | Mark | What was done |
|---|---|---|---|
| 1 | EC-03 | corrected | §3.2: the line "Deposit size, for resource materials" is removed. §18.9: gathered loads go to storage. |
| 2 | EC-04 | corrected | Question `Q-GEN-026`. §9.4: open jobs are given out in queue order to the nearest worker without a job; "idle" is defined; the switch order chooses among workers that gather or farm. |
| 3 | EC-05 | corrected | Question `Q-GEN-027`. §8.8, §21, §23: a carrier moves at unit speed and at water speed; only its hit points and capacity are open. `trade_carrier.move.speed` is removed. |
| 4 | EC-05, UI-01 | corrected | §18.10: the attack order names a trade carrier as a target. Question `Q-GEN-028`: §8.8 states that a carrier is attacked only on an attack order. |
| 5 | EC-05 | corrected | Question `Q-GEN-029`. §8.8: only a party to the deal sets the price factors. |
| 6 | SP-02 | corrected | §4.4 and §9.3: population and the stop of recruitment name spies. |
| 7 | TR-01 | corrected | Question `Q-GEN-030`. §15.5: stone and metal outcroppings sit on no lode. |
| 8 | MS-01 | corrected | §5.8, Teams: an enemy is every player who is not on the player's team. Question `Q-GEN-031`: a teammate cannot build in a teammate's zone. |
| 9 | MS-02 | corrected | §5.8, Start: the wording on entry points agrees with §3.2. |
| 10 | MS-02 | corrected | §13.1: the starting glider is the one exception to the launch from a tower. §13.2: it first flies at altitude +14. |
| 11 | MS-03, MS-02 | corrected | Question `Q-GEN-032`. §5.8, Countdown: at the start of a match the countdown starts only when the starting glider has landed. |
| 12 | MS-03 | corrected | Question `Q-GEN-033`. §5.8, Victory conditions: under Annihilation only total destruction or surrender eliminates. |
| 13 | MS-04 | corrected | "the time tower" became "a time tower" or "time towers" in the seven places the report lists (§5.8, §15.7, §22). |
| 14 | MS-04 | corrected | Question `Q-GEN-034`. §15.7: a player may rebuild on the ruins of its own time tower and recovers the crystals. |
| 15 | MS-04 | corrected | The question existed as `Q-GEN-019`. §5.8 and §15.7 are written for its recommended option (the enemy is eliminated if it then has no time tower standing) and marked. |
| 16 | MS-05 | corrected | Question `Q-GEN-035`. The sentence of §5.8 stays and is marked. |
| 17 | MS-07 | corrected | Question `Q-GEN-036`. The sentence of §3.2 on the map number stays and is marked. The owner chose no option in MS-07 that names a number, so the owner's words do not decide it. |
| 18 | MS-09 | corrected | Question `Q-GEN-037`. §19.5: the pauses each player has used are kept in the ledger. |
| 19 | UI-01 | corrected | §18.10: the list of special orders holds every order that another section states. |
| 20 | SW-15 | corrected | §5.7: every building is a structure; burial destroys only ordinary buildings; flooding acts on a structure that water covers completely. Question `Q-GEN-038`: §6.6 holds for towers, walls and gates. |
| 21 | SW-22 | corrected | (a) "launchpad top" in §13.6 and §16. (b) §11.1: "base production building" once, and "barracks" in the list. (c) "recruited" for spies in §8.1 and §12.4; "recruit or produce" in §10.9 and in §23, row "Healing time": "90% of the time to recruit or produce the unit", as §10.9. (d) §10.8: "No unit merged in the field beats". |
| 22 | Check 1 | corrected | (a) §11.3, (b) §10.10, (c) §15.7, (d) and (e) §8.1, (f) §8.8, (g) §10.10, (h) §12.4, (j) §10.5, (k) §14.5, (l) §5.8 and §15.7, (m) §7.9: each section now states the value as open or provisional. (i) the entry of §21 on the human chain no longer cites §6.2 as the place of the rule; it states that the rule was removed and cites §6.2 only for the carrying rate. |
| 23 | Check 1 | corrected | §21 has 11 new entries for the provisional values the report lists, and the entries on \(t_{\mathrm{hit}}\), workers, spies, forestry multipliers and starting workers name their values. |
| 24 | Check 2 | corrected | (a) §5.8: "3 workers (provisional)", as the proposal lists it and as §23 states. (b) §8.4: the multipliers are provisional. (c) §10.10: 25% (provisional). |
| 25 | Check 2 | corrected | §23 has the three rows the report names, and `params.toml` has their entries. |
| 26 | Check 3 | corrected | (a) §5.7 rule 2 states that teammates pass in a breach, which §5.8 cites; the reading guide lists §5.7 under teams. (b) §3.2 states that the generator places the stone that sets the population target, which §9.2 cites. |
| 27 | Check 4 | corrected | §10.5: the sentence on separate movement characteristics is replaced by one that cites mud (§7.5) and water speed (§7.3). |
| 28 | MS-07 | corrected | §7.1: the map trait is set by the map generator. |
| 29 | MS-03 | corrected | §5.8, Countdown: a captured player's countdown is already running. |

## 4. Report C: `docs/tasks/PP1-00c-review.md`

| No. | File | Mark | What was done |
|---|---|---|---|
| 1 | params | corrected | `gate.under_attack.time` is now `player.under_attack.window_time`. |
| 2 | params | corrected | The cost entries of soldiers and of the worker end in `food_cost`. |
| 3 | params | corrected | `worker.production.food_cost` has the unit `food` and cites `Q-GEN-016`. |
| 4 | params | corrected | `unit.merge.cost` is three entries: `unit.merge.food_cost`, `timber_cost`, `metal_cost`. Whether the cost is per merge or per soldier is noted in the entries for the file that specifies merging. |
| 5 | params | corrected | `worker.job.retry_interval`. |
| 6 | params | corrected | `farm.permaculture.yield_max_factor`, with its formula. |
| 7 | params | corrected | The formula of `glider.move.speed` names the right length. |
| 8 | params | corrected | The five entries cite their questions. |
| 9 | params | corrected | Question `Q-GEN-039`; `structure.damage.brute_set_factor` cites it, and §21 marks the 4×. |
| 10 | params | corrected | `structure.attack.units_per_side` is `formula_only` with the result "3 units". |
| 11 | params | corrected | The three entries carry a note that the GDD states no unit beyond "hit points". The unit itself stays `hit points`: the tool allows no other unit for an identifier that ends in `hit_points`, and a check of the tool is not weakened. |
| 12 | params | corrected | See B 3 and `Q-GEN-027`. |
| 13 | params | corrected | See B 24 (a): §5.8 now states "provisional". |
| 14 | params | corrected | The two notes state only what the GDD states. |
| 15 | params | corrected | `hospital.capacity.units_max`, `snapshot.save.interval`, `snapshot.keep.window_time`. |
| 16 | params | corrected | `unit.move.step_levels_max`, with a row in §23. |
| 17 | params | corrected | `tower.metal.free_levels_max` and three entries for the shares, with two rows in §23. |
| 18 | params | corrected | `ladder.mixed_stack.soldiers_max`, with a row in §23. |
| 19 | params | corrected | `combining_center.slot.type_count_max`, with a row in §23. |
| 20 | params | corrected | `spy.detection.radius`, with a row in §23. |
| 21 | params | corrected | `glider.launch.altitude_offset`, with a row in §23. |
| 22 | params | corrected | `map.size.side_max`, with a row in §23. |
| 23 | params | corrected | §8.8 states that the starting prices are open; §21 and §23 list them; four entries `market.start.<resource>_price`. No question: a missing number is an open value, not a choice between rules. |
| 24 | params | corrected | §23 has a new part "Drawing" with six rows for the numbers of §18.2, and `params.toml` has seven entries. See section 5, default 2. |
| 25 | params | corrected | Question `Q-GEN-040`. §12.1, §21, §23: a spy has a food cost and a recruiting time of its own, both open. |
| 26 | glossary | corrected | `GDD.md` was changed in the seven places, so the table "Chosen words" is now true. The row "Terrain levels" of §23 is "Levels", and `gdd_rows` follows. |
| 27 | glossary | corrected | §5.5 and §11.2 write "merged" and "merges" for units. The row "merging" names what stays: the combining center, "combined unit", and spies that "combine" into a combo spy (§12.1). |
| 28 | glossary | corrected | §11.1 writes "base production building" once (B 21 b), and the row quotes the sentence. |
| 29 | glossary | corrected | The counts were taken again on 2026-12-09 after the changes of this task. |
| 30 | glossary | corrected | Entry "carrier"; rows "rewind allowance" and "trade carrier" in "Short forms". |
| 31 | glossary | corrected | Entry "carrying". |
| 32 | glossary | corrected | Entry "housing". |
| 33 | glossary | corrected | Rows for \(M_n\), \(M_{n+1}\), \(x\), \(y\), \(V\), \(p_A\), \(p_B\), \(t\) (§8.2), \(v\) and \(e\). |
| 34 | glossary | corrected | Item "job" in "One word for two concepts"; entry "job (of a tick)"; row "job (of a worker)". |
| 35 | glossary | corrected | The nine cells were counted again in the present `GDD.md`, and with them "footprint" and "tunnel mouth". |
| 36 | glossary | corrected | Entry "attack (of a soldier)"; row "trench; pit". |
| 37 | glossary | corrected | The sentence on removed terms states that "swims" remains for mutants and that §21 still names the human chain. |
| 38 | questions | corrected | `Q-GEN-011`: the decision line states that a session took the default and that the owner did not answer. |
| 39 | questions | corrected | The decisions of `Q-GEN-004`, `Q-GEN-008` and `Q-GEN-013` name the file that holds the content. |
| 40 | questions | corrected | `Q-GEN-005`: the decision quotes the answer. |
| 41 | questions | corrected | `Q-GEN-010` and `Q-GEN-011` have a line "Parameters". |
| 42 | questions | corrected | `Q-GEN-019`: "GDD says" holds the sentence of §15.7. |
| 43 | questions | corrected | `Q-GEN-021`: "GDD says" holds the three statements, and option 2 no longer contradicts them. |
| 44 | questions | corrected | `Q-GEN-018`, option 1: the effect is stated for hits of 1 s. |
| 45 | questions | corrected | The format of the line "Asked" allows a description, and the header of the file says so. |

The glossary now has 550 entries. Besides the entries the report asks for, it has entries for three terms that `GDD.md` now defines ("drained channel", "idle", "ruins (of a time tower)"), and 32 entries were changed to restate the corrected sentences of `GDD.md`.

## 5. Defaults taken without a question

By `CLAUDE.md`, the owner is asked only about game rules and about what the owner sees or hears. These points change neither, and a default was taken.

1. **Rows of §23 for numbers that a section already states** (C 16 to C 22). The number is in the text; the row repeats it so that code can read it from `params.toml`. No rule changed.
2. **The numbers of the drawing rules of §18.2 are parameters** (C 24). The report proposes a question whether they are. The effect of either answer on what the owner sees is none: the figures are drawn at the same sizes. Rule 5 of `CLAUDE.md` forbids a number typed into code, so the numbers need entries. The rows are marked settled, as §18.2 states them without "provisional".
3. **The unit of the three hit point entries stays `hit points`** (C 11), because the tool allows no other unit there.

## 6. Cases where two reports differ

1. **A 10 and B 23.** Both list provisional values that §21 lacks; the lists overlap and are not equal. Every value of either list is now in §21.
2. **B 21 (c) and C 26, C 28, on "produce".** Report B wants "recruit" for every unit; the glossary, which report C checks, keeps "produce" for what a barracks does. The owner's answer SW-22 accepted the chosen words as the glossary lists them. "Produce" stays for barracks and soldiers; workers and spies are "recruited".
3. **B 3 and C 12, on the speed of a trade carrier.** Report B calls §8.8 and §21 inconsistent; report C calls the parameter entry wrong because §8.8 states the speed. The owner's answer EC-05 does not mention the speed. The point is question `Q-GEN-027`; the text follows §8.8.
4. **A 15 and A 16.** Both are called questions by report A. The first is decided by the proposal's line "Recommended" (rule 3), the second by the owner's word "everything" (rule 1). Neither became a question.

## 7. Questions added

`Q-GEN-023` to `Q-GEN-040` in `spec/questions.md`. Each states what the GDD says, the options with their effect in a match, and the recommended option. None is answered.

| Question | Subject | Sections written for the recommended option |
|---|---|---|
| `Q-GEN-023` | Support of a wall per segment or per cell | §6.5 |
| `Q-GEN-024` | What the ruins of a time tower are | §5.8, §15.7 |
| `Q-GEN-025` | Zone in a breached ring | §5.8 |
| `Q-GEN-026` | Order in which workers take jobs; switch order | §9.4 |
| `Q-GEN-027` | Speed of a trade carrier | §8.8, §21, §23 |
| `Q-GEN-028` | Soldiers without orders and trade carriers | §8.8 |
| `Q-GEN-029` | A third player destroys a carrier | §8.8 |
| `Q-GEN-030` | Lodes under stone and metal outcroppings | §15.5 |
| `Q-GEN-031` | Building in a teammate's zone | §5.8 |
| `Q-GEN-032` | Countdown at the start of a match | §5.8 |
| `Q-GEN-033` | What Annihilation changes | §5.8 |
| `Q-GEN-034` | Rebuilding on the ruins of one's own time tower | §15.7 |
| `Q-GEN-035` | One converted anchor gives the whole ring | §5.8 |
| `Q-GEN-036` | Map number | §3.2 |
| `Q-GEN-037` | Pauses used and the rewind | §19.5 |
| `Q-GEN-038` | Flooding of towers, walls and gates | §6.6 |
| `Q-GEN-039` | Siege brute damage: "full" or 4 times | §5.7, §21 |
| `Q-GEN-040` | Food cost and recruiting time of a spy | §12.1, §21, §23 |

## 8. The three differences of the closing review `PP1-00e`

Date: 2026-12-09. Task: `PP1-00f`. Written by an agent of the specification pipeline (`docs/decisions/2026-12-09-pipeline.md`), on the same model as the session the owner started.

The closing review `docs/tasks/PP1-00e-review.md` found the 91 differences above closed and found three new differences, E 1 to E 3, that the corrections of `PP1-00d` introduced. Each carries a mark of the same two kinds.

| No. | File | Mark | What was done |
|---|---|---|---|
| E 1 | `GDD.md`, `spec/glossary.md`, `spec/questions.md` | corrected | §5.4, §5.7 and §10.10: nine sentences that stated hit points, support or destruction for a wall segment are written for a cell of the wall, for the recommended options of `Q-GEN-021` and `Q-GEN-023`, and marked. The table below lists them. Glossary: the entries "survival time", "tower protection targets", "repair (of a breach)" and "mutant hit" restate the new sentences, and the count of "segment" in "Short forms" is 36. `spec/questions.md`: the line "GDD says" of `Q-GEN-021` and of `Q-GEN-023` quotes the old sentences. |
| E 2 | `spec/params.toml` | corrected | The ten entries carry the key `question`: `undermining.support.ring_width` (`Q-GEN-023`); `zone.unwalled.radius` (`Q-GEN-025`); `worker.switch.window_time` and `worker.idle.time` (`Q-GEN-026`); `trade.broken_deal.attacker_price_factor`, `trade.broken_deal.victim_price_factor` and `trade.broken_deal.price_time` (`Q-GEN-029`); `match.pause.player_count_max` (`Q-GEN-037`); `building.flood.damage_percent` (`Q-GEN-038`); `structure.damage.ordinary_percent` (`Q-GEN-039`). No value, unit or status changed. No entry of the ten is listed by two questions. The tool wrote `spec/index.md` again, and the file did not change, because it does not list the key. |
| E 3 | this file | corrected | Section 2, mark of A 17: it names the row "Worker and soldier cost (food only); time to recruit a worker and to produce a soldier". Section 3, mark of B 21 (c): it names the row "Healing time". No other mark changed. |

### 8.1 Sentences of `GDD.md` changed for E 1

The first five are the sentences that the review lists. The other four were found by the search that the task file requires: every line of `GDD.md` that holds "segment", and every line that holds "wall" together with a word for hit points, destruction, collapse, support, a breach, rubble, flooding or a charge.

| No. | Section | Sentence as it now reads | Question |
|---|---|---|---|
| 1 | §5.4 | "Each cell of a wall stands or falls by its own support (§6.5, `Q-GEN-023`)." | `Q-GEN-023` |
| 2 | §5.7, Tower protection targets | "Three brutes breach a wall within that time if the hit points of the cell they attack are at most \(3\,D_b\,T_s\) …" | `Q-GEN-021` |
| 3 | §5.7, below the table | "… so that a wall the attacker can climb is also one in which three brutes can breach a cell" | `Q-GEN-021` |
| 4 | §5.7 rule 1 | "three Melee-magic-ranged brutes break one cell of a 4-level wall (5,600 hit points) in 62 s, and three 2 Melee · 2 Magic · 2 Ranged brutes break one cell of a 7-level wall (9,800 hit points) in 54 s" | `Q-GEN-021` |
| 5 | §10.10, Destruction | "For a wall, a hit removes 1/3 of the maximum hit points of the cell of the wall that the mutant hits, and a cell of a wall that a mutant destroys leaves a breach that every unit passes at normal speed (§5.7, `Q-GEN-021`)." | `Q-GEN-021` |
| 6 | §5.4 | "A destroyed tower does not weaken the walls joined to it: each of their cells keeps its hit points and its structural state (`Q-GEN-021`)." Before: "the segments joined to it: each keeps its hit points". | `Q-GEN-021` |
| 7 | §5.7, Tower protection targets, target 1 | "three brutes attacking the same cell of a wall survive the fire of the two towers at the ends of its segment long enough to destroy the cell (`Q-GEN-021`)" | `Q-GEN-021` |
| 8 | §5.7 rule 3 | "Defender workers rebuild the destroyed cells of a wall from the rubble on site (`Q-GEN-021`)." Before: "rebuild a breached segment". | `Q-GEN-021` |
| 9 | §5.7, last consequences | "units that cross by a ladder can attack the same cell of the wall from the far side. With 3 attackers on each side of a cell, attacking from both sides breaks the cell twice as fast (`Q-GEN-021`)." | `Q-GEN-021` |

One more sentence was reworded without a mark, because the new wording holds for both options of `Q-GEN-021`: §5.7 rule 4, "brutes at an unwatched segment breach it without warning" (before: "break it").

No number changed: 1,400 hit points per level, 5,600 and 9,800 hit points, 62 s and 54 s stand. No section number changed. No rule was added: each sentence applies the recommended option that §5.7 rule 1 and §6.5 already state. Sentence 5 does not state which cell of a wall a mutant hits; `GDD.md` states only that the mutant hits every structure in its path, and the file that specifies mutants takes the point up.

### 8.2 Sentences that name a wall segment and stand

| Section | Sentence | Why it stands |
|---|---|---|
| §5.1, §5.2, §5.5, §18.9 | A segment joins two nodes, has no greatest length, has a height of its own, and takes an inserted gate | These state how a wall is built. They state no hit points, no support and no destruction. |
| §5.6 | "A brute in breach mode attacks the segment instead"; a ladder stands "across the segment" | The first names the target of the order; the hit points that the attack lowers are those of a cell, by §5.7 rule 1. The second states where a ladder stands. |
| §5.7, Breaches | "A tower attached to the breached segment stays standing" | A breached segment is a segment that holds a breach. The sentence holds when one cell is destroyed. |
| §5.7, table "Ladders against breaches", and the consequence after it | "silent at an unwatched segment"; "One segment, which the defender can gather at"; "in sight of every segment" | These state where an attack takes place and what the defender sees. A breach of one cell lies in one segment. |
| §5.7, table of survival times | Column "Wall hit points 3 brutes can breach" | The column names no segment. With rule 1 the hit points are those of one cell. |
| §6.5 | "An ordinary building, wall cell, gate or sluice that collapses is destroyed" | Already written for a cell. |
| §6.6 | A flooded building "loses 50% of its maximum hit points … towers, walls and gates included (`Q-GEN-038`)" | The sentence names no segment and is marked with its own question. With §5.7 rule 1 the hit points of a wall are those of its cells. |
| §6.3, §8.7, §9.2 | Rubble on "each cell it stood on"; walls "broken and rebuilt from their rubble" | Stated for cells, or without a count of hit points. |
| §12.4 | "Each structure loses the part of it inside the blast, and the support rule (§6.5) then decides whether the rest stands" | Names no segment; the support rule of §6.5 is the rule for a cell. |
| §13 | "altitude segment" and "segment" of a flight | Another concept (glossary, "One word for two concepts"). |

In `spec/glossary.md`, every entry that holds "segment" or that holds "wall" or "breach" with one of the words above was read. Besides the four changed entries, the entries "breach", "breach size", "collapse by undermining", "structure hit points", "support zone" and "wall hit points" already state the rule for a cell, and the entries "breach mode", "conversion (of a brute into a ladder)", "ladder", "ladder mode", "wall", "wall segment" and "wall thickness" state no hit points, support or destruction. The entry "repair (of a breach)" also stated "63% of the segment's stone, and the remaining 37%", which §5.7 rule 3 no longer states; it now restates rule 3.

No question was added. Each point is decided by the recommended option of a recorded question.
