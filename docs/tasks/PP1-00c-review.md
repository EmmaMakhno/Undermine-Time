# `PP1-00c` — Review report: parameter file, glossary and questions file against `GDD.md`

Date: 2026-12-09. Reviewer: task `PP1-00c`. This report lists differences and corrects nothing; `PP1-00d` corrects.

## 1. What was read and how

Read completely: `GDD.md` (3,113 lines); `spec/README.md` sections 5 and 6; `spec/params.toml`; `spec/glossary.md`; `spec/questions.md`; sections 3 and 4 of `docs/decisions/2026-12-09-gdd-changes-applied.md`.

Also read, because two checks of the task file cannot be made without them:

- `docs/decisions/2026-12-09-form-answers.md`, the items that `spec/questions.md` and the glossary cite (SW-01 to SW-24, WT-04, WT-05, UC-01, UC-08, EC-03, TD-04, TD-05, TR-02, MS-01, MS-04). The check "the recorded answer is the owner's answer" needs the owner's answer.
- `docs/decisions/2026-12-09-gdd-changes-approved.md`, and seven lines of `docs/decisions/2026-12-09-gdd-change-proposal.md` that name SW-10 and SW-12, for the same check.
- The table "Different words" of the glossary at commit `e7b2cbb` (the version the owner saw when answering SW-22), for the check "each chosen word is the one SW-22 chose".

Not read: the conversation, the notes and the task files of the session that changed the three files; sections 1, 2 and 5 of `2026-12-09-gdd-changes-applied.md` (section 5 only as far as section 3 of `spec/questions.md` quotes it); the report of the reviewer that ran at the same time.

`GDD.md` is taken as given. Where a difference has its cause in `GDD.md` itself (for example §23 and a section disagree), the report says so, and the proposed correction is the one `spec/README.md` 5.3 prescribes for the specification files: a question in `spec/questions.md`.

Scripts used for counting and searching are in `/tmp/claude-0/s/574049559915/scratchpad/PP1-00c/` (`dump.py`, `gloss.py`, `words.py`, `counts.py`, `rev.py`, `sec.py`). They read the files and change nothing.

## 2. Numbers

| File | Entries checked | Differences |
|---|---|---|
| `spec/params.toml` | 214 of 214 entries (141 with a value, 59 with `value_missing`, 14 with `formula_only`), and the reverse check of §3 to §19 | 25 (numbers 1 to 25) |
| `spec/glossary.md` | 545 of 545 entries; 34 rows of "Chosen words"; 13 rows of "Short forms"; 17 items of "One word for two concepts"; 41 rows of "Terms used without definition"; 94 rows of "Symbols"; 10 rows of "Statements of the GDD that disagree" | 12 (numbers 26 to 37) |
| `spec/questions.md` | 22 of 22 questions (`Q-GEN-001` to `Q-GEN-022`) | 8 (numbers 38 to 45) |
| Total | | 45 |

State of the automated test on the files as reviewed: `cargo test --manifest-path tools/spec-index/Cargo.toml` passes (34 and 18 tests, 0 failed).

What passed without a difference:

- `params.toml`: every value equals the value in its row of §23 and in the section cited. Every unit is in the list of `spec/README.md` 5.4. Every status follows the row of §23. Every entry with `value_missing` belongs to a row whose value is "—" or whose status cell contains "open", except number 12. The counts 214, 141, 59 and 14 of the decision file are right.
- Glossary: the count 545 is right. No name occurs twice. Every section cited exists. Every entry that points to another entry points to an entry that exists. The order follows the rule of the header. The 34 chosen words are the chosen words of the table the owner accepted with SW-22; the 35th group, "counter (rewind)", is removed with its rule and the file says so. Each of the ten disagreements is settled in `GDD.md` as the last column states, and the answer cited for each exists and decides it.
- Questions: `GDD.md` follows the recorded decision of each of `Q-GEN-001` to `Q-GEN-017`. Each of `Q-GEN-018` to `Q-GEN-022` is still undecided in `GDD.md` in the sense of numbers 42 and 43, and each option states an effect in a match.

## 3. Differences in `spec/params.toml`

### 3.1 Entries

**1. `gate.under_attack.time` — the identifier does not describe the number.**
GDD §5.5, §18.8: the 10 s belong to the under-attack state of a player, which also starts the attack alert and decides which way units leave a closing gate. File: the part `system` is `gate`. `spec/README.md` 5.4 requires the thing the number belongs to. Proposed: rename to `player.under_attack.window_time` (or `attack_alert.window.time`), unit `s` unchanged.

**2. `soldier.melee.cost`, `soldier.ranged.cost`, `soldier.magic.cost`, `worker.production.cost` — the quantity does not name the resource.**
GDD §11.1: "A worker and a single of each base type cost food only." `spec/README.md` 5.4 rule 4: a payment for one resource ends with the resource and `cost`, as `timber_cost`. File: `cost`. Proposed: `soldier.melee.food_cost`, `soldier.ranged.food_cost`, `soldier.magic.food_cost`, `worker.production.food_cost`.

**3. `worker.production.cost` — wrong unit, and the question is not cited.**
GDD §11.1: workers cost food only. File: unit `not stated in GDD`, no note, no key `question`; the three soldier entries have unit `food`, the note "Food only (§11.1)" and `question = "Q-GEN-016"`, and `Q-GEN-016` lists this entry under "Parameters". Proposed: unit `food`, the same note, `question = "Q-GEN-016"`.

**4. `unit.merge.cost` — one entry for three numbers.**
GDD §11.2: "Merging soldiers into a combined unit costs food, timber and metal (amounts open, §21)". `spec/README.md` 5.1: one entry per number. File: one entry with the unit `not stated in GDD`; the glider cost, which is stated the same way, has three entries. Proposed: `unit.merge.food_cost`, `unit.merge.timber_cost`, `unit.merge.metal_cost`, each `value_missing`, units `food`, `timber`, `metal`, all citing the row "Cost of merging". The GDD does not state whether the amounts are for one merge or for each soldier; that belongs in a question of file `P1`.

**5. `worker.job.retry_time` — a repetition is named as a duration.**
GDD §9.4: "A blocked job is set aside and tried again every 10 s". `spec/README.md` 5.4 rule 3: the time between two repetitions of one event ends with `interval`. Proposed: `worker.job.retry_interval`.

**6. `farm.permaculture.yield_max` — the same quantity word as `farm.standard.yield_max` with another scale.**
GDD §8.2: permaculture has its "yield capped at \(2Y_{\max}\)"; \(Y_{\max}\) is the yield of a standard farm on fresh land. File: `farm.standard.yield_max` is \(Y_{\max}\) itself (a yield, unit not stated); `farm.permaculture.yield_max` is the multiple 2 with the unit `none`. `spec/README.md` 5.4: the last word of the identifier fixes the scale, and a plain ratio that multiplies another quantity ends with `_factor`. Proposed: rename to `farm.permaculture.yield_max_factor` and add the formula "yield cap = 2 * Y_max".

**7. `glider.move.speed` — the formula names the wrong length.**
GDD §13.3: "\(T=D_{\mathrm{map}}/4\)", and \(D_{\mathrm{map}}\) "is the larger of the map's width and height". File: `formula = 'T = map width / v_g'`. Proposed: `'T = D_map / v_g, D_map = the larger of the width and the height of the map'`.

**8. Five entries that a question lists under "Parameters" do not cite the question.**
`spec/README.md` 5.1: the key `question` is required "for every entry that a question of `questions.md` concerns". File: `soldier.hit.interval` (`Q-GEN-018`), `structure.wall.level_hit_points` and `structure.attack.units_per_side` (`Q-GEN-021`), `wall.build.cost_fraction` (`Q-GEN-006`), `forest.burn.harvest_stock_fraction` (`Q-GEN-009`) have no key `question`. Proposed: add the key to each. (`worker.production.cost` is in number 3; `match.player.count_min`, `match.player.count_max` and `sim.server.speed_factor` are in number 41.)

**9. `structure.damage.brute_set_factor` — the entry decides a reading that the GDD leaves open.**
GDD §5.7: a siege brute "deals full damage to structures with the soldiers that form complete Melee-Magic-Ranged sets, 4 times what ordinary soldiers deal". §21 lists "siege brute damage (4×)" among the playtesting values, beside "ordinary damage to structures (25%)". File: `formula_only`, `factor = 100 / ordinary percent`: the factor 4 is a result of the 25%. Effect of the two readings: if testing changes the 25% to 50%, a complete set deals 100% under the file (factor 2) and 200% under a factor of its own. Proposed: record a question (file `S7`) with both readings; until it is answered keep the entry and cite the question.

**10. `structure.attack.units_per_side` — the note calls the number a result, and the entry holds a value.**
GDD §5.7: "One unit stands on one cell (§10.5), so at most 3 units attack one cell of a straight wall from each side". File: `value = "3"`, note "A result of two rules". `spec/README.md` 5.1: a number that the GDD states as a result of other numbers is `formula_only`. Proposed: `formula_only = true`, `formula = 'the cell straight in front and the two cells diagonal to it'`, `derived_from = []`, `gdd_results = ['3 units']`. (`Q-GEN-021` concerns the entry; see number 8.)

**11. `structure.tower.hit_points`, `structure.gate.hit_points`, `structure.building.hit_points` — the unit states more than the GDD.**
GDD §5.7: "A structure's hit points rise with its height"; the hit points of towers, gates and other buildings are open. File: unit `hit points`, a number that does not rise with height; the wall entry has `hit points per level`. `structure.building.hit_points` also stands for every building type (granary, mine, hospital and so on) and has no note that says so, as `research.item.cost` has. Proposed: unit `not stated in GDD` for the three, a note "§5.7: rises with the height of the structure; the GDD states no value and no form", and for the building entry the note "One value for each building type; the GDD states none."

**12. `trade_carrier.move.speed` — `value_missing`, but §8.8 states the speed.**
GDD §8.8: a carrier is "a wagon on land and a boat on water, moving at the speeds of §10.5 and §7.3". §21 and the row "Trade carrier hit points, speed and capacity" of §23 call the speed open. File: follows §23. `spec/README.md` 5.3: where §23 and the section disagree, a question states the disagreement and the entry cites it. No question exists. Proposed: a question (file `E5`): option 1, a carrier moves at the unit speed of §10.5 and at water speed, and the entry is removed; option 2, the speed is a number of its own, and §8.8 is changed. The entry cites the question.

**13. `match.start.workers` — provisional in §23, stated without reservation in §5.8, and no question.**
GDD §5.8: "Each player starts with 3 workers and nothing else"; the word "(provisional)" in that paragraph stands only after "altitude +14". §21 lists the starting altitude and not the number of workers. §23: "Starting units | 3 workers on one glider | provisional". File: `provisional`, as §23. Same rule of `spec/README.md` 5.3 as in number 12. Proposed: a question in the pattern of `Q-GEN-014` (settled, or provisional and §5.8 says so); the entry cites it.

**14. Two notes state what the GDD does not state.**
- `gate.close.time`: "It no longer follows from a wall thickness and a spacing of units." The GDD as it stands names neither. Proposed: delete the sentence.
- `gate.passage.depth`: "Cells a unit crosses to pass the gate." GDD §5.1 states only "A gate is 1 cell deep." Proposed: "Depth of a gate in cells (§5.1)."

**15. Two identifiers use a word that the GDD does not use.**
- `hospital.bed.units_max`: the GDD writes "capacity" (§10.9, §21, §23) and no "bed". Proposed: `hospital.capacity.units_max`.
- `snapshot.recent.interval`, `snapshot.recent.window_time`: "recent" separated these entries from `snapshot.old.interval`, which was removed; §19.5 now has one kind of snapshot. Proposed: `snapshot.save.interval`, `snapshot.keep.window_time`.

### 3.2 Reverse check: numbers that a rule of §3 to §19 uses and that have no entry

None of the numbers below has a row in §23 either. `GDD.md` ("Every number a rule uses is listed in the parameter table") and `spec/README.md` 5.1 ("A constant that a formula of the GDD uses and that §23 does not list has an entry with `origin`") both require an entry. For each, the proposed correction is an entry and, because §23 lacks the row, a question in the pattern of `Q-GEN-009` to `Q-GEN-011`.

**16. Largest step a unit walks.** GDD §10.5: "A step to a neighbouring cell 1 level higher or lower can be walked; a difference of 2 levels or more is a cliff". File: no entry (`unit.fall.free_levels` is another rule). Proposed: `unit.move.step_levels_max`, value 1, unit `levels`.

**17. Level above which a tower costs metal, and the share of each resource.** GDD §4.2: "some timber for every level and some metal for every level above 7. The cost curve applies to each resource; the amounts of each are open (§21)"; §21: "the share of stone, timber, and metal (above level 7) in each level's cost". File: no entry for the 7 and none for the shares; the note of `tower.build.cost` mentions the shares. Proposed: `tower.build.metal_level_min` (value 7, unit `levels`) and three entries with `value_missing` for the shares.

**18. Size limit of a mixed ladder stack.** GDD §5.6: "Both Melee-magic-ranged and 2 Melee · 2 Magic · 2 Ranged brutes: units of up to 5 soldiers climb." The limits 3 and 6 are the sizes of the two brutes; 5 follows from no other number. File: no entry. Proposed: `ladder.mixed_stack.soldiers_max`, value 5, unit `soldiers`.

**19. Barracks at a combining center.** GDD §11.2: "The center has slots for two barracks of each type", on six faces. File: no entry. Proposed: `combining_center.slot.type_count_max`, value 2, unit `none`; the six faces are a result (3 types × 2).

**20. Radius of automatic spy detection.** GDD §12.2: "A spy also recognises, without inspecting, any spy that comes within one cell of it." File: no entry. Proposed: `spy.detection.radius`, value 1, unit `cells`.

**21. Altitude of a glider above its launch tower.** GDD §13.2: a glider "first flies one level above that tower's top"; §13.4: \(Z(t)=Z_{\mathrm{launch}}+1-\lfloor t/T\rfloor\). File: no entry for the constant 1 of the formula. Proposed: `glider.launch.altitude_offset`, value 1, unit `levels`, with the formula.

**22. Largest map.** GDD §3.2: "The largest size is open (§21)"; §21 lists it first. File: `map.size.side_min` exists; no entry for the largest size. Proposed: `map.size.side_max`, `value_missing`, unit `cells`.

**23. Starting prices of the nonplayer market.** GDD §8.8: "Each resource \(i\) has a price \(p_i\)"; prices "never drift back toward a starting value". The first trade of a match needs a price for each of the four resources; the GDD states none, and neither §21 nor §23 lists them. File: no entry. Proposed: a question (file `E5`) and four entries `market.price.<resource>_start` with `value_missing`.

**24. Numbers of the drawing rules of §18.2.** GDD §18.2: a 1-soldier figure is 1.28 levels tall; a head is 0.24 of the figure's height; the 6-soldier figure is 3 levels; every jump is at least 11% and falls by 3.05 points; an opening is drawn \(D(G)=0.6+0.8\,G\) levels tall; a mutant is drawn at twice the height of a 6-soldier figure. §18 lies within §3 to §19, and these numbers decide no outcome of the simulation. File: no entry. Proposed: a question whether numbers of drawing rules are parameters; if yes, entries under the system `figure` and `ui`.

**25. Cost and recruiting time of a spy.** GDD §12.1: "A spy costs and is recruited like one soldier: food (§11.1)". The file has a cost and a production time for each of the three soldier types and none for a spy; the GDD does not state which type "one soldier" means if the three differ. Proposed: a question (file `X1`), and either entries `spy.production.food_cost` and `spy.production.time` or a note in the three soldier entries that the spy uses them.

## 4. Differences in `spec/glossary.md`

**26. Table "Chosen words": six replaced words still occur in `GDD.md`.**
The file states: "`GDD.md` now writes only the chosen word". Found:

| Replaced word | Where `GDD.md` still writes it |
|---|---|
| siege ladder | heading "5.6 Siege ladders" |
| brute ladder | §15.2: "Brute ladder positions and stacks" |
| water channel | §16: "Water channels (§7.2) and drainage channels" |
| terrain level | §23, row "Terrain levels" (the name of the row, which `params.toml` cites in `gdd_rows`) |
| glider launchpad top | §13.6: "a glider launchpad top"; §16, row "Glider launchpad top" |
| merged unit | §10.8: "No field-merged unit beats" |

Proposed: either `GDD.md` is changed in these seven places (and `gdd_rows` of the three entries of the row "Terrain levels" with it), or each word moves to the column "Still used" with its place. `PP1-00d` decides which; the owner's answer SW-22 accepted the chosen words.

**27. Row "merging": the verb "combine" for units still occurs.**
File: "merging | combining (as a verb for units)", column "Still used" names only the combining center. GDD §5.5: "A unit made of \(n\) combined soldiers", table heading "Soldiers combined"; §11.2: "**Types it can combine.** The center combines only the soldiers it has received". Proposed: as in number 26.

**28. Row "barracks": "base production building" occurs twice, not once.**
GDD §11.1: "Each base production building produces its associated unit type. A base production building is a barracks." File: "once, in §11.1". Proposed: "twice, in §11.1".

**29. Table "Short forms": the counts of 2026-12-08 differ from the counts of the present `GDD.md`.**
Counted in any letter case, the short form "in all" as every occurrence of the word.

| Term | Count in the file | Count now |
|---|---|---|
| "brute" in all | 110 | 116 |
| "sluice" in all | 28 | 30 |
| "time crystal" | 30 | 37 |
| "crystal" in all | 112 | 114 |
| "zone of control" | 14 | 21 |
| "segment" in all | 45 | 55 |
| "sight radius" (with "sight radii") | 9 | 12 |
| "charge" in all (the word "charge", "charges") | 14 | 18 |
| "spy charge" | 2 | 3 |
| "reversible state" | 7 | 8 |
| "base type" | 4 | 5 |

Unchanged: "siege brute" 35, "sluice gate" 14, "type symbol" 1, "torso symbol" 4, "symbol" 20, "intelligence count" 6, "reversible world state" 3, "base unit type" 4, "complete Melee-Magic-Ranged set" 4, "complete set" 3. In every row the short form is still used more often than the full name, except "type symbol", as before. Proposed: write the new counts and the date 2026-12-09 in the sentence above the table and in the header of the file.

**30. Short forms without an entry or without a row.**
The header: "every short form has an entry that points to it". The entry "trade carrier" states the short form "carrier" (`GDD.md` writes "carrier" alone 8 times in §8.8); no entry "carrier" exists. The entries "allowance" (short form of "rewind allowance") and "trade carrier" have no row in the table "Short forms". Proposed: add the entry "carrier" and the two rows; the number of entries becomes 546.

**31. Entry "carrying": states more than the GDD.**
GDD §6.2: "Carrying, at 2 cells/s, moves \(N/L\) loads per second for \(N\) workers on a route of \(L\) cells." File: "A worker carrying one load the whole way along a route." The words "the whole way" separated carrying from the human chain, which is removed. Proposed: "A worker moving one load at a time along a route. At 2 cells/s, …".

**32. Entry "housing": says something else than the GDD.**
GDD §4.4: "Each tower level houses one unit of population, and every tower adds one more"; "A player's population cap is the sum of the housing of its towers and city centers". File: "The population cap that towers and city centers provide." Housing is the amount one tower or city center houses; the population cap is their sum, as the entry "population cap" states. Proposed: "The population that one tower or one city center houses. A tower houses its height plus one: P_tower = H + 1. The population a city center houses is open."

**33. Table "Symbols": symbols of GDD formulas without a row.**
The header: "The section 'Symbols' lists every symbol of a GDD formula". Missing: \(M_n\), \(M_{n+1}\) (§8.7, material after \(n\) recycling cycles); \(x\), \(y\), \(V\), \(p_A\), \(p_B\) (§8.8, units sold, units bought, value, prices of the two resources); \(t\) (§8.2, minutes under a farming method); \(v\) (§5.5, ducking speed); \(e\) (§5.5, "\(e\approx2.718\)"; φ has a row and an entry). Proposed: add the rows, each with the entry that explains it ("recycling fraction", "price", "F_0", "ducking speed"), and an entry or a row for \(e\).

**34. "One word for two concepts": "job" is missing.**
GDD §9.4: "Jobs are done in the order they were queued", "A blocked job", "construction job": a piece of work of a worker. GDD §19.3, §19.4: "independent jobs", "Parallel jobs write separate data": a part of a tick's work. File: the entry "job" defines only the second, and the list does not name the word. Proposed: an item "job" in the list, the entry renamed "job (of a tick)", and "job (of a worker)" added to "Terms used without definition" (§9.4, §18.9).

**35. "Terms used without definition": the column "Sections that use it" is wrong in nine rows.**

| Term | File | `GDD.md` |
|---|---|---|
| foundation | §3.3, §3.4, §5.3, §6.5 | §2.2, §3.3, §3.4, §4.3, §6.1, §6.3, §13.2, §14.1, §18.5, §18.9; not in §5.3 and not in §6.5 |
| underground chamber | §3.1, §6.5, §16, §18.5 | §3.1, §16, §18.5; not in §6.5 |
| carrying capacity | §7.3, §17.1 | §7.3 only; §17.1 writes "carrying characteristics" |
| soldier unit | §10.6, §18.2 | §9.1, §10.1, §10.6, §10.11, §18.2, §23; §10.1 states it as "a soldier unit of 1 to 6 soldiers" |
| territory | §1.1, §1.2, §10.10 | also §9.2 and §22 |
| infrastructure | §1.1, §5.8, §16 | also §1.2 and §9.1 |
| ruin; ruins | §5.8, §8.7, §15.7 | also §6.5 ("Destroyed is a ruin or rubble"), §16 and §22 |
| composition; make-up | §10.7, §10.9, §18.2 | also §10.6 |
| map generator | §3.2, §9.2 | §3.2 only; §9.2 writes "map generation" |

Proposed: correct the nine cells.

**36. Terms that the GDD uses as fixed concepts and that have neither an entry nor a row.**
- "attack", as the one attack that each soldier of a unit adds: §10.2 "Each attack of a unit deals one hit", §10.3 "two attacks of its type", "keeps the attacks of both soldiers". The entries "attack round" and "hit" use the word.
- "trench": §6.3 (three times), §7.2, §18.9.
Proposed: an entry "attack (of a soldier)" that restates §10.3 ("hit points and attacks add up"; each soldier keeps its attack), and a row "trench; pit" in "Terms used without definition".

**37. Sentence on removed terms: "swimming" is not fully removed.**
File: "Terms that the changes of 2026-12-09 removed from the GDD … swimming and swimming speed (movement at water speed)". GDD §10.10: a mutant "swims through water"; the entry "mutant speed" restates it. Proposed: "swimming speed (movement at water speed); 'swims' remains for mutants (§10.10)". The same sentence lists "human chain (none)"; §21 still names the human chain as an open design decision, and the sentence should say so.

## 5. Differences in `spec/questions.md`

**38. `Q-GEN-011` has the status "answered", and the owner did not answer it.**
File, introduction: "The owner answered `Q-GEN-001` to `Q-GEN-017` on 2026-12-09". File, "Decision" of `Q-GEN-011`: "taken by the session as a default". The answers file has no item for it (SW-08 is `Q-GEN-010`, SW-09 is `Q-GEN-012`). Rule 3 of the file: the status changes "when the owner answers". Proposed: the introduction says "`Q-GEN-001` to `Q-GEN-010` and `Q-GEN-012` to `Q-GEN-017`"; `PP1-00d` decides whether `Q-GEN-011` keeps the status "answered" with the words "session default, no effect in play" or returns to "open" with option 1 recommended and applied.

**39. Three decisions name the answers file for a content that the answer does not hold.**
- `Q-GEN-013`: "item SW-10. Neither option. The human chain is removed". Answer SW-10: "Chosen: A … [left at the preselected answer]", with a note that describes another chain and ends "may need more work or be overcomplicated". The removal is the recommended reading of the proposal, which `2026-12-09-gdd-changes-approved.md` item 2 approves.
- `Q-GEN-004`: "\(S_0\) is 10 cubes". Answer SW-04: "Give S0 a starting number now"; the number 10 is the proposal's (`gdd-changes-approved.md` item 4 names it).
- `Q-GEN-008`: "7.0 levels per second squared". Answer SW-06: "g gets its own starting value"; the number is the proposal's (same item 4).
Proposed: each decision cites both files and says which part is the owner's answer and which is the approved proposal.

**40. `Q-GEN-005`: the recorded decision differs in wording from the answer.**
Answer SW-05: "§7.8 states them; §23 cites both sections". File: "§23 has the row 'Sluice hit points' with the section §7.8". `GDD.md` has two rows, one citing §5.7 and one citing §7.8, so §23 cites both sections in two rows; no row cites both. No effect in play. Proposed: add the sentence "§23 cites §5.7 in the row 'Tower, gate, and building hit points' and §7.8 in the row 'Sluice hit points'."

**41. `Q-GEN-010` and `Q-GEN-011` have no line "Parameters".**
Format of the file: the line lists "the entries of params.toml the answer affects". The decisions name `match.player.count_min`, `match.player.count_max` and `sim.server.speed_factor`. `Q-GEN-016` names `unit.merge.cost` in its decision and not under "Parameters". Proposed: add the lines, and add `question` to the four entries (`spec/README.md` 5.1).

**42. `Q-GEN-019`: "GDD says" leaves out the sentence that bears on the case.**
File: "No section states the case of an enemy that still has another time tower." GDD §5.8, Victory: "Building there is possible once the ruins lie outside the enemy's zone: after the enemy has lost every city center and time tower, or while its ring is breached and the ruins lie more than 5 cells from its remaining city centers and time towers." This sentence allows building on the ruins while the enemy has remaining time towers, and the sentence before it says that building there "eliminates that enemy", without exception. As written, the GDD states option 1. The question remains a question (whether that is intended), but it must quote the sentence and say that option 2 changes §5.8. Proposed: add the quotation; reword the last sentence to "As written, §5.8 eliminates the player; no section states that this is meant for a player that still has another time tower."

**43. `Q-GEN-021`: "GDD says" leaves out three statements, and option 2 contradicts one of them.**
File: "The GDD does not state whether a segment of 50 cells has the same hit points as a segment of 2 cells, nor how many cells of a segment a breach opens." GDD §5.7: "A destroyed wall segment leaves a breach: an opening one unit wide"; "The segment's cells become rubble (§6.3)"; "three Melee-magic-ranged brutes break a 4-level segment (5,600 hit points)". As written, a segment has 1,400 hit points per level whatever its length, the breach is one unit wide, and all cells of the segment become rubble; the three statements do not fit each other for a long segment. Option 2 ("a breach opens a fixed number of cells") contradicts "one unit wide". Proposed: quote the three sentences; state the contradiction between "one unit wide" and "the segment's cells become rubble" as the question; option 2 reads "a breach one unit wide where the last hit landed".

**44. `Q-GEN-018`, option 1: the effect is stated wrongly.**
File: "with \(t_{\mathrm{hit}}\) = 1 s, a unit that reaches its range 1 s before its enemy lands 2 hits before the enemy lands its first". Under option 1 the unit hits at 0 s and at 1 s, and the enemy hits first at 1 s: the second hit and the enemy's first hit land in the same tick, and GDD §10.2 states "Hits that two units deal each other in the same tick both land." Proposed: "lands 1 hit before the enemy's first hit and its second hit in the same tick as the enemy's first".

**45. `Q-GEN-018` to `Q-GEN-022`: the line "Asked" names no task.**
Format of the file: "Asked: <date>, task <task code>". File: "2026-12-09, application of the approved GDD changes". Proposed: name the task code under which the changes were applied, or change the format line to allow a description.

## 6. Points that are not differences

- `Q-GEN-006`: answer WT-05 ("Cost increases per unit of depth underground from starting surface its built on. same as height.") is recorded as option 2, \(\beta\) times the curve. The answer does not name \(\beta\); "same as height" for a wall means the wall cost, which has \(\beta\). `GDD.md` follows the record.
- `Q-GEN-017`: answer SW-12 has "Chosen: A" and the note "splitting takes 1/4th the merge time"; the record follows the note, as `gdd-changes-approved.md` item 3 requires.
- Disagreement 10 of the glossary cites TR-02, whose sources do not name the disagreement; the answer (10 minutes of rewind for each player) is what §19.5 now gives as the reason, so the citation holds.
- `soldier.hit.interval` is `value_missing` although §10.2 writes "the first tests use 1 s": §10.2 and §23 call the value open, and the note of the entry states the 1 s.
- `terrain.cube.volume`, `undermining.roof.thickness`, `spy.phasing.cost` and four more `formula_only` entries hold no constant; `spec/README.md` 5.1 allows them.
