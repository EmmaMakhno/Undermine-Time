# What was changed in the design document on 2026-12-10

This file records how the owner's answers of 2026-12-10 (`2026-12-10-form-answers.md`, 46 of 47 questions answered and `Q-GEN-018` replaced) were applied to `GDD.md`, `spec/params.toml`, `spec/glossary.md` and `spec/questions.md`. Task `PP1-21a` applied them from the change proposal `2026-12-10-gdd-change-proposal.md` (task `PP1-20`).

The owner has not approved the proposal. The answers were applied under the four rules of `2026-12-09-gdd-changes-approved.md`, as `2026-12-09-pipeline.md` allows: the owner's own words come first, then the proposal; a point that the proposal marks "Still unclear" is decided by its recommended reading, the rule is written for that reading and marked with a follow-up question; a number that the proposal chose is provisional; every sentence that states a changed rule is changed. The owner reads this file, or approves the proposal, as check O of task `PP1-21a`. Until then every changed rule that carries a question identifier can change again.

The rule files `F1`, `F2`, `F3`, `A1` and `N1` are not corrected to the new rules. Task `PP1-22` corrects them. Section 5 lists what this task changed in them and what remains.

## 1. Changes to `GDD.md`, question by question

No section number changed. One section was replaced under its number and title: §9.4. No section is new.

| Question | Sections changed | What changed |
|---|---|---|
| `Q-GEN-018` (replaced by `Q-GEN-041`) | §10.2, §19.1, §20, §21, §22, §23 | "Hits": every attack takes a strike time of 0.5 s (provisional) before its hit lands; "Range head start" and "Fight results" use the strike time `t_strike`; the mark `Q-GEN-018` is replaced by `Q-GEN-041`; new §23 row "Strike time" |
| `Q-GEN-019` | none | The text of §5.8 and §15.7 already states the chosen option; the mark is removed |
| `Q-GEN-020` | §3.2, §6.2, §6.3 | The surface cube under a destroyed structure keeps its material and holds the rubble record; rubble on a surface that is not soil (`Q-GEN-042`) |
| `Q-GEN-021` | §5.7 | The mark is removed; hit points of a wall are counted for each cell |
| `Q-GEN-022` | §8.8, §18.10, §21, §23 | "Making a deal": an offer that the other player accepts, an offer ends after 60 s (provisional), cancelling a deal (`Q-GEN-043`); new §23 row "Trade offer time" |
| `Q-GEN-023` | §5.4, §6.5 | The mark is removed; support is counted for each cell of a wall |
| `Q-GEN-024` | §5.8, §15.2, §15.7, §16, §21 | The ruins of a time tower are its crystals on its footprint; mining them takes the building time of a time tower; a time tower built on them while they hold the cost captures them; "Victory with ruins" (`Q-GEN-044`, `Q-GEN-045`, `Q-GEN-046`) |
| `Q-GEN-025` | §5.8, §22 | "Closed rings": a breach opens the triangle between the city center and the two sides of the hole, less the 5 cells around the city center (`Q-GEN-047`) |
| `Q-GEN-026` | How to read, §9.4 (replaced), §18.10, §19.1, §20, §21, §22, §23 | Automatic assignment of free workers by the supply of each resource; an assigned worker is never moved; the release order; §23 rows "Automatic assignment interval", "Free workers on jobs", "Rebalancing limit", "Reach of the automatic assignment", "Delivery look-back" (`Q-GEN-048` to `Q-GEN-052`) |
| `Q-GEN-027` | §8.8, §17.1, §17.2, §21, §23 | A trade carrier moves at 125% of the speed of a unit on the same ground (`Q-GEN-053`); new §23 row "Trade carrier speed" |
| `Q-GEN-028` | §8.8 | The mark is removed; a carrier is attacked only on an attack order |
| `Q-GEN-029` | §8.8, §15.2, §16, §18.10, §19.1, §21, §22, §23 | "Trade embargo" replaces "Breaking a deal": the right to declare for 60 s, the price increase for the destroyer, the discount limited to the loss, the lock of 30 minutes on deals and alliances (`Q-GEN-054` to `Q-GEN-058`, `Q-GEN-068`); §23 rows "Price factors of a trade embargo", "Embargo right time", "Embargo lock" |
| `Q-GEN-030` | §3.2, §8.5, §15.5, §21, §23 | Every outcropping sits on a lode; pockets lie fully underground, the same count in every player's share (`Q-GEN-059`); new §23 row "Pockets in each player's share", open |
| `Q-GEN-031` | How to read, §5.1, §5.8, §15.2, §18.10, §19.1, §22 | "Teams and cooperation": each player chooses a cooperation level toward each other player (war, alliance, shared ground) and can lower it; "Building in a teammate's zone"; "Defection" (`Q-GEN-060` to `Q-GEN-063`) |
| `Q-GEN-032` | none | The text of §5.8 already states the chosen option; the mark is removed |
| `Q-GEN-033` | §5.8, §19.1, §20, §21 | The paragraph "Victory conditions" and every mention of Annihilation and of a victory condition as a choice of match setup are removed |
| `Q-GEN-034` | §15.7 | The mark is removed; a player may rebuild on its own ruins |
| `Q-GEN-035` | §5.8 | The mark is removed |
| `Q-GEN-036` | §3.2 | The mark is removed; the players see the map number and can enter it |
| `Q-GEN-037` | §19.5 | The mark is removed; used pauses are kept in the ledger |
| `Q-GEN-038` | §4.4, §5.7, §6.6, §16, §21, §23 | "Towers in water": water takes no hit points from towers and walls; a tower level below water houses nobody; a tower fires while its top position is above water; a gate (`Q-GEN-064`); a time tower in this rule (`Q-GEN-069`); §23 rows "Tower housing" and "Flooded building" |
| `Q-GEN-039` | §21 | The mark is removed; "full damage" is the rule |
| `Q-GEN-040` | §12.1 | The mark is removed |
| `Q-F1-001` | §19.4 | The first player in the command order changes with every tick |
| `Q-F1-002` | §19.4, §21, §23 | Water flow and terrain settling update every 4 ticks (provisional) |
| `Q-F1-003` | §6.3, §19.4, §21, §23 | 500 soil slides for each update of terrain settling (provisional); slides are processed only in update ticks; the §23 row is renamed "Soil slides per update of terrain settling" |
| `Q-F1-004` | §12.2, §12.4, §16, §18.10, §19.1, §20, §21, §22, §23 | "Charge shapes": a charge is a box of whole cubes and destroys exactly it; "Regular blast"; "Warp explosion" for 1 crystal (`Q-GEN-065`, `Q-GEN-066`, `Q-GEN-067`); §23 rows "Charge shape" and "Warp explosion" |
| `Q-F1-005` | §19.4 | A job reads the state as it is when the jobs of its rule start |
| `Q-F2-001` | §19.5 | Discarded commands are kept in a list of their own |
| `Q-F2-002` | §19.5, §23 | Snapshots of 10 minutes for each player; §23 row "Snapshots kept" |
| `Q-F2-003` | §19.5 | A command given before the player saw the rewind is rejected |
| `Q-F2-004` | How to read, §15.4, §19.4, §19.5, §20, §22 | "Shown replay": the replayed game time, up to 10 s, is shown at the speed of play before control starts again (`Q-F2-005`) |
| `Q-A1-001` | §19.4 | The speed requirement names the computer and the match of the measurement (`Q-A1-002`) |
| `Q-F3-001` | §3.2, §21, §23 | The largest map is 512 cells on each side (provisional) |
| `Q-F3-002` | §5.8 | Every division of the players with at least two teams |
| `Q-F3-003` | §23 | A match in which a person plays uses the numbers as they stand |
| `Q-F3-004` | §5.8 | "Match speed" also scales the elimination countdown, the drying of mud and the times of the market (`Q-F3-020`) |
| `Q-F3-005` | §5.8 | One human player pauses without limit |
| `Q-F3-006` | How to read, §5.8, §19.5 | "Pause queue" (`Q-F3-021`) |
| `Q-F3-007` | §5.8 | "Orders during a pause": none, unless the match rule allows them |
| `Q-F3-008` | §5.8 | "A pause and a rewind": the pause comes first, then the rewind; no pause after the rewind (`Q-F3-015`) |
| `Q-F3-009` | §5.8 | Match setup chooses whether a recording keeps no message, all messages, or those to all players (`Q-F3-016`) |
| `Q-F3-010` | §3.2 | The map follows from the number with the kind, the width, the height and the count of players |
| `Q-F3-011` | §5.8, §15.8, §18.10, §19.5 | Only the player who paused ends its pause, unless it quits, disconnects or all players agree; eliminated players cannot pause; every pause ends after 60 s (`Q-F3-017`) |
| `Q-F3-012` | §5.8, §18.10 | Eliminated players send and receive messages; a player can block another player's messages (`Q-F3-018`) |
| `Q-F3-013` | §5.8, §15.2 | A rewind undoes a surrender; match setup chooses whether the things of a surrendered player are neutral or taken over by a computer player (`Q-F3-019`) |
| `Q-F3-014` | §19.3 | The server forms the seed by chance; no player learns it during the match |

No mark of an answered question is left in `GDD.md`. The file carries 38 marks of open questions: `Q-GEN-041` to `Q-GEN-069`, `Q-F2-005`, `Q-A1-002` and `Q-F3-015` to `Q-F3-021`.

## 2. Departures from the proposal

Each departure keeps the owner's words. The reason follows each.

1. **Identifiers of the follow-up questions.** `FQ-01` to `FQ-27` are `Q-GEN-041` to `Q-GEN-067`. `FQ-28` is `Q-F2-005`, `FQ-29` is `Q-A1-002`, `FQ-30` to `FQ-34` are `Q-F3-015` to `Q-F3-019`. Reason: `spec/questions.md` groups a question under the rule file whose rules it changes, and `tools/spec-index` requires section 10 of that file to list it.
2. **Four further questions.** `Q-GEN-068` (a carrier destroyed by water or by collapsing ground gives no right to an embargo), `Q-GEN-069` (a time tower is an ordinary building in the rule on flooding), `Q-F3-020` (the match speed scales all four times of §8.8) and `Q-F3-021` (one player can queue several of its pauses). The proposal decided these four points by a recommended reading without a follow-up question. Reason: each is a game rule that a player sees in a match and that the owner's words do not decide, so `CLAUDE.md` requires a question.
3. **Further options in four questions.** `Q-GEN-041` has a fifth option (own strike times for workers, spies and towers), `Q-GEN-044` a third (more crystals than the cost), `Q-GEN-052` a third (a reserve), `Q-GEN-064` a third (a gate as an ordinary building). Reason: the proposal listed these as sub-points of the same follow-up question; one question with one more option asks the owner once.
4. **Unit of the soil slides.** `soil.slide.tick_count_max` keeps the unit "slides per tick"; the proposal wrote "slides per update tick". Reason: a new unit needs a change of the tool and of `spec/README.md`, and the name and the note of the entry state that the count applies to an update.
5. **Charge shape.** The §23 cell reads "each side at most 7 cubes" and the entry `spy.charge.side_max` has the unit "cubes"; the proposal wrote "each side from 1 to 7". Reason: the test `params_gdd23` requires every number of a §23 value cell to belong to exactly one entry, and the lower bound 1 is no parameter.
6. **Free workers on jobs.** §9.4, §21 and §23 read "at most 50%"; the proposal wrote "half". Reason: the same test needs a number in the cell, and one wording is used in all three places.
7. **Tower housing.** The §23 cell ends "and none when the top position is below water"; the proposal wrote "and 0 when". Reason: the same test; 0 is no parameter.
8. **Unit "loads".** The entry `worker.assign.rebalance_amount` has the new unit "loads", added to `ALLOWED_UNITS` of `tools/spec-index` and to `spec/README.md` section 5.4, as that section requires for a new unit. The proposal named no unit.
9. **§15.7.** The crystals in the ruins are the tower's crystals "less those that a mutant ate (§10.10)". Reason: §10.10 lets a mutant eat the crystals of a time tower, and the sentence of the proposal contradicted it.
10. **§8.8, consequence of the carrier speed.** The sentence reads: a carrier that passes a single on flat land and is followed by it leaves the single's range of 5 cells after 10 s. Reason: the proposal's sentence gave the number without the case that it is computed for.
11. **§5.8, Teams.** The sentence that states what "cannot harm each other" covers is kept; the proposal's quotation omitted it without naming it as removed. The sentence "The cooperation levels are part of the reversible state (§15.2)" and the item "cooperation levels and surrenders" of §15.2 are added. Reason: the owner chose that a rewind undoes a surrender, and a level that a rewind did not restore would contradict §15.2.
12. **Recommended readings written without a question.** These sentences state a reading that follows from the owner's words or from a rule that stands, and carry no mark: a queued pause stays counted as used when the match ends before it starts; a rewind waits for every queued pause; the players are told that a rewind waits; each pause ends by its own resume order; a standing wall inside the ring does not end an open triangle; pockets lie at the same places in each share of a symmetric map; only the destroyer pays the price increase (under `Q-GEN-058`); the regular blast needs no research; no offer can be made to a player during a lock; the match rule that allows orders during a pause is off unless it is chosen; pauses and messages work during the shown replay.
13. **Match speed.** The list of what the match speed scales also names the strike time and the time between hits. Reason: the strike time is a new duration of combat, and combat durations were scaled before.
14. **Restatements changed beyond the proposal's list.** The table of "How to read this document"; the sentence on the housing formula in §4.4; "Fight results" in §10.2 and its item in §21; "one large charge or many small ones" in §12.4; rows of §16; §17.1 and §17.2; the lists of §19.1; the phase items of §20; the bullets of §22; the orders resume, agree, block, unblock and release in §18.10. Reason: each restated a changed rule.
15. **`sim.server.speed_factor`.** The entry cited `Q-GEN-011`, not `Q-A1-001` as the proposal assumed; it now cites `Q-A1-002`. The two price factors of a trade embargo cite `Q-GEN-055` and `Q-GEN-056`. `trade.offer.time` cites no question, because `Q-GEN-043` asks about cancelling a deal and not about the 60 s.

## 3. §23 and `spec/params.toml`

§23 and `spec/params.toml` agree; the 18 tests of `params_gdd23` pass. `spec/params.toml` held 256 entries and holds 268.

| Change | Entries |
|---|---|
| Value set, provisional | `map.size.side_max` = 512; `soil.slide.tick_count_max` = 500; `sim.slow_update.interval` = 4 |
| New, provisional | `trade.embargo.right_time` = 60 s; `trade.embargo.lock_time` = 30 minutes; `trade.offer.time` = 60 s; `trade_carrier.move.speed_percent` = 125; `worker.assign.interval` = 2 s; `worker.assign.job_share_percent` = 50; `worker.assign.rebalance_amount` = 20 loads; `worker.assign.reach_distance` = 30 cells; `soldier.strike.time` = 0.5 s; `spy.charge.side_max` = 7 cubes |
| New, decided by the owner | `spy.warp.crystal_cost` = 1 |
| New, value missing | `map.pocket.share_count` (`Q-GEN-059`) |
| Row of §23 renamed, identifier kept | `trade.broken_deal.*` under "Price factors of a trade embargo"; `worker.switch.window_time` under "Delivery look-back"; `tower.housing.offset` under the new cell of "Tower housing" |
| Key `question` removed | every entry that cited an answered question |
| Key `question` changed | `soldier.hit.interval` to `Q-GEN-041`; `sim.server.speed_factor` to `Q-A1-002`; the price factors to `Q-GEN-055` and `Q-GEN-056` |

The identifiers `trade.broken_deal.*` keep the name of a rule that no longer exists. They are kept because `spec/README.md` does not let a session rename an identifier outside the change of the rule file that cites it; task `PP1-22` decides whether to rename them.

## 4. `spec/questions.md` and `spec/glossary.md`

`spec/questions.md`: the 46 answered questions carry the status "answered", the date 2026-12-10, the decision file and this file. `Q-GEN-018` carries the status "answered" as replaced by `Q-GEN-041`. 38 questions are new and open: the 34 follow-up questions of the proposal and the four of departure 2. Each states what the GDD says, the options with their effect in a match and a recommendation; `GDD.md` is written for the recommended option. The file holds 106 questions, 64 answered and 42 open, beside the template at its head. The text of `Q-N1-002`, `Q-N1-003` and `Q-N1-004`, which stay open, was corrected where it named the victory condition or a rule that the answers changed.

`spec/glossary.md`: 5 entries removed (Annihilation, blast size, breaking a deal, Standard, victory condition); 32 entries added (alliance, assigned worker, automatic assignment, block, charge shape, cooperation level, defection, destroyer, embargo right, free worker, job of a worker, lock, loss, open triangle, pause queue, pocket, reach of the automatic assignment, rebalancing, regular blast, release order, shared ground, shown replay, strike, strike time, supply, towers in water, trade embargo, trade offer, `t_strike`, war, warp charge, warp explosion); "reach" renamed "reach (of a ladder)"; about 60 entries rewritten. The glossary holds 723 entries. An entry whose rule file still states the old rule says so and names task `PP1-22`. No session has reviewed these glossary changes.

## 5. The five rule files

`tools/spec-index` rejected the directory `spec` with 74 errors after sections 1 to 4, all in rule files: a line `Question:` that cites an answered question, a mark "(written for the recommended option)" on an answered question in section 10, and a new question of the file that section 10 did not list. This task made the smallest change that removes each error. No statement of a rule, no test case, no version and no change history was changed.

| File | Lines `Question:` removed | Marks removed in section 10 | Lines added in section 10 |
|---|---|---|---|
| `spec/F1-numbers-time-jobs.md` | 6 | 5 | none |
| `spec/F2-state-snapshots.md` | 7 | 5 | `Q-F2-005` |
| `spec/F3-parameters-match-setup.md` | 19 | 15 | `Q-F3-015` to `Q-F3-021` |
| `spec/A1-automated-build.md` | 2 | 1 | `Q-A1-002` |
| `spec/N1-protocol-server-bridge.md` | 4 | 3 | none |

What task `PP1-22` still has to do:

1. Correct the rules that now contradict `GDD.md` and carry no mark: F-TICK.029 and F-FIX.017 of `F1`; F-SNAP.009 and F-SNAP.022 of `F2`; F-SETUP.001, .009, .016, .018, .022, .023, .024, .026, .028, .029, .030, .032, .033, .034, .037 and .038 of `F3`; N-SERVER.012, .014, .021 and .022 and N-PROTO.010 of `N1`; and every further rule that the proposal lists under "Rules of the five rule files that change".
2. Write the rules for the recommended options of `Q-F2-005`, `Q-A1-002` and `Q-F3-015` to `Q-F3-021`. Section 10 of `F2`, `A1` and `F3` already lists them as "written for the recommended option", which is not yet true of the rules.
3. Correct the coverage tables of `F1` and `F3` that quote sentences and §23 cells which `GDD.md` no longer holds, and that cite answered questions.
4. Raise the version of each file, add the line to its change history and to `spec/changes.md`, and correct the test cases and the calculations in `spec/calc/`.

## 6. Defaults taken

1. The answers are applied before the owner has approved the proposal (`2026-12-09-pipeline.md`). The task ends as "waiting for the owner".
2. Every number that the proposal chose is provisional.
3. `PLAN.md` is not in the write list of the task. Its lines 128, 189, 988 and 1498, which name the victory condition, breaking a deal and the Standard victory condition, are recorded as a defect in `STATUS.md`.
