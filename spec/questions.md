# Open questions for the owner

This file holds every question about a rule that only the owner can answer. A session that finds a contradiction or a gap in `GDD.md` does not resolve it. The session writes the question here, and the owner decides (`PLAN.md` Part 5.7 and Part 9.2). A question that is not about a rule belongs in the task file of the session, not here.

## Format

Questions are grouped by file. Each group has a heading of level 2 with the name of the specification file. A question that concerns no single file stands under the heading `## General`.

Each question has this form:

```markdown
### Q-W2-001: <the question in one sentence>

- Status: open
- Asked: <date as YYYY-MM-DD>, task <task code>; if the work that raised the question had no task code, a description of that work
- Rules: <rule identifiers the answer affects, or "none yet">
- Parameters: <identifiers of the entries of params.toml the answer affects; the line is left out if there is none>
- GDD says: <what GDD.md states, with section numbers>
- Options:
  1. <option>. Effect: <practical effect>.
  2. <option>. Effect: <practical effect>.
- Recommendation: <option number and reason>
- Decision: <empty while the question is open>
```

Rules for entries:

1. The question identifier is `Q-`, the code of the file (`W2` for `W2-water.md`, `GEN` for the group "General"), a hyphen and a number of three digits. The number is assigned once per file code, in order of creation, and is never reused.
2. "Status" is `open` or `answered`.
3. When the owner answers, the session that records the answer sets "Status" to `answered` and writes into "Decision" the date and the decision file in `docs/decisions/`. The entry stays in this file.
4. A specification file cannot be accepted while one of its questions is open.
5. An entry of `params.toml` that a question concerns cites the question with the key `question` (`README.md` section 5.1). The tool `tools/spec-index` fails if the cited question is not a heading of this file.
6. While the owner is not available (`docs/decisions/2026-12-09-pipeline.md`), a session writes the rule in `GDD.md` for the recommended option of an open question and marks that rule with the question identifier in brackets. The question stays open. If the owner chooses another option, the marked rule is corrected by the change procedure.

## Questions

## General

The questions `Q-GEN-001` to `Q-GEN-017` concern `params.toml` and GDD §23. `Q-GEN-001` to `Q-GEN-007` are the seven differences between §23 and the sections it cites that the result of `docs/tasks/PP0-08.md` lists. `Q-GEN-008` to `Q-GEN-011` are the four numbers that the rules use and §23 does not list. `Q-GEN-012` to `Q-GEN-017` come from the review `docs/tasks/PP0-08-review.md`. The owner answered `Q-GEN-001` to `Q-GEN-010` and `Q-GEN-012` to `Q-GEN-017` on 2026-12-09; `Q-GEN-011` has no effect in play, and a session settled it by a default without asking the owner (`CLAUDE.md`, "What the owner is asked"). "GDD says" in each of these 17 restates the GDD as it was before that date. `Q-GEN-018` to `Q-GEN-022` were found while the answers were applied to `GDD.md`. `Q-GEN-023` to `Q-GEN-040` come from the three reviews of the changed design document (`docs/tasks/PP1-00a-review.md`, `PP1-00b-review.md`, `PP1-00c-review.md`) and were recorded by task `PP1-00d` (`docs/decisions/2026-12-09-gdd-review-corrections.md`). For `Q-GEN-019`, `Q-GEN-021` and `Q-GEN-023` to `Q-GEN-040`, `GDD.md` is written for the recommended option and marks the rule with the identifier (rule 6 above); `Q-GEN-018`, `Q-GEN-020` and `Q-GEN-022` concern points on which `GDD.md` states nothing. The owner answers the open questions in one form (`docs/decisions/2026-12-09-pipeline.md`, item 3).

### Q-GEN-001: Is the ladder climbing speed settled or provisional?

- Status: answered
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `ladder.climb.up_percent`, `ladder.climb.down_percent`
- GDD says: §23 gives the row "Ladder climbing speed" (90% of normal speed up, 110% down) the status settled. §5.6 states: "All timing and damage values in this section are provisional and need playtesting." §5.6 also defines the climbing speed as the hill speed of §10.5, and §23 gives the hill speed the status settled. The entries follow §23 and are derived from the hill speed.
- Options:
  1. The climbing speed is settled and always equals the hill speed. Effect: a climb over a 4-level wall takes 2.2 s up and 1.8 s down at 2 cells per second, and a balance round cannot change it without changing hill movement too.
  2. The climbing speed is provisional and separate from the hill speed. Effect: a balance round can make ladders slower or faster than hills, for example to give defenders more time to react; the two entries then receive values of their own.
- Recommendation: Option 1. §5.6 defines the speed by reference to §10.5, so one number serves both, and the sentence about provisional values in §5.6 then applies to the other timings of the section.
- Decision: 2026-12-09, `docs/decisions/2026-12-09-form-answers.md` item SW-01. Option 2. The climbing speed is provisional and separate from the hill speed. The entries `ladder.climb.up_percent` (90) and `ladder.climb.down_percent` (110) hold values of their own; the hill speed changed to 61.8% and 161.8% under item TD-05.

### Q-GEN-002: Is the sluice discharge coefficient exactly 0.6?

- Status: answered
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `water.sluice.discharge_coefficient`
- GDD says: §23 gives 0.6 with the status settled. §7.8 writes \(C_d\approx0.6\), "about 0.6", in the formula \(Q=C_dA\sqrt{2g\,\Delta h}\). The entry holds 0.6.
- Options:
  1. The value is exactly 0.6. Effect: the flow through an open sluice is 60% of the ideal flow; the specification and the tests use 0.6.
  2. The value is provisional near 0.6. Effect: a balance round can change how fast a reservoir empties through a sluice; the status of the row in §23 becomes provisional.
- Recommendation: Option 1. The word "about" describes the physical constant of a sharp-edged opening; the game needs one exact number, and §23 already states it.
- Decision: 2026-12-09, `docs/decisions/2026-12-09-form-answers.md` item SW-02. Option 2. The coefficient is provisional at 0.6.

### Q-GEN-003: Is the ducking speed the exact value of the formula or the rounded percentage?

- Status: answered
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `gate.ducking.speed_fraction`
- GDD says: §5.5 gives the formula \(v=v_0e^{-k}\) and says one soldier over gives "about 37%" and two soldiers over "about 14%". §23 gives "37% for 1 soldier over, 14% for 2" without "about". The formula gives 36.79% and 13.53%. The entry holds the formula and no value.
- Options:
  1. The formula is the rule. Effect: a unit one soldier too tall passes at 36.79% of its speed, 0.736 cells per second at 2 cells per second; the percentages of §23 are rounded results that a test checks to the nearest percent.
  2. The percentages are the rule: exactly 37% and 14%. Effect: the speeds are 0.74 and 0.28 cells per second; the two numbers become entries with values, and the formula is an explanation only.
- Recommendation: Option 1. The difference in play is below 1% of the speed, and the formula also covers tunnels (§6.1) with one rule.
- Decision: 2026-12-09, `docs/decisions/2026-12-09-form-answers.md` item SW-03. Option 1. The formula is the rule; 37% and 14% are rounded results.

### Q-GEN-004: Is the surface deposit size \(S_0\) open or provisional?

- Status: answered
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `deposit.size.surface_amount`
- GDD says: §23 gives the row "Deposit size at level \(-d\)" the value "\(S_0\,2^d\); \(S_0\) open" and the status provisional. §8.5 says "\(S_0\) and the ratio of 2 per level are provisional" and states no value for \(S_0\). §21 lists \(S_0\) and the ratio as open decisions. The entry for \(S_0\) has no value.
- Options:
  1. \(S_0\) is open: the owner or a balance round supplies the first value. Effect: no deposit can be generated until the value exists; a deposit at level −7 holds 128 times this value.
  2. \(S_0\) receives a provisional value now. Effect: map generation can be programmed and tested at once; the value changes later by a balance change.
- Recommendation: Option 2, with a value proposed in the question of the file `E4-mining-recycling.md`, because the first playable version needs deposits. §8.5 should then state the value.
- Decision: 2026-12-09, `docs/decisions/2026-12-09-form-answers.md` item SW-04. Option 2: the owner's answer is "Give S0 a starting number now". The number, 10 cubes, is the proposal's (`docs/decisions/2026-12-09-gdd-change-proposal.md`), which the owner approved as a provisional number (`docs/decisions/2026-12-09-gdd-changes-approved.md`, section 1, rule 4). Every cube yields one load (item EC-03).

### Q-GEN-005: Which section defines the hit points of a sluice?

- Status: answered
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `structure.sluice.hit_points`
- GDD says: §23 has one row "Tower, gate, sluice, and building hit points" with no value, the status open and the section §5.7. §21 cites "§5.7, §7.8" for the same decision. §7.8 says of a sluice: "Its hit points are open (§21)." The entry cites §5.7, as the row does.
- Options:
  1. §5.7 defines the hit points of every structure, sluices included, and §7.8 only refers to it. Effect: none in play; the row of §23 stays as it is.
  2. §7.8 defines the hit points of a sluice. Effect: none in play; the row of §23 cites "§5.7, §7.8", and the entry follows.
- Recommendation: Option 2. It makes §23 and §21 cite the same sections. The owner approves the changed cell of §23.
- Decision: 2026-12-09, `docs/decisions/2026-12-09-form-answers.md` item SW-05. Option 2. §7.8 states the hit points of a sluice. §23 cites §5.7 in the row "Tower, gate, and building hit points" and §7.8 in the row "Sluice hit points", and the entry cites §7.8.

### Q-GEN-006: Does the wall fraction \(\beta\) apply to the depth cost of an underground wall?

- Status: answered
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `wall.underground.depth_cost`, `wall.build.cost_fraction`
- GDD says: §5.2: a wall costs \(\beta\) times the tower cost at the same height, with \(0<\beta<1\). §5.3 and §23: a wall extended \(D\) levels deep costs \(C\left(e^{D/a}-1\right)\) on top of its surface cost, "on the same curve as tower height (§4.2)". Neither states whether \(\beta\) multiplies the depth cost.
- Options:
  1. The depth cost is the full tower curve, without \(\beta\). Effect: one level of depth costs more than one level of height of the same wall, by the factor \(1/\beta\); deep walls are rare.
  2. The depth cost is \(\beta\) times the curve. Effect: a level of depth costs the same as a level of height counted from the ground; walling against tunnels is as cheap as walling against climbing.
- Recommendation: Option 1. It is what §5.3 and §23 write, and §5.3 states the intended consequence: "deep walls are possible but expensive".
- Decision: 2026-12-09, `docs/decisions/2026-12-09-form-answers.md` item WT-05. Option 2. The depth cost is \(\beta\) times the curve, and the depth is counted from the surface the wall is built on.

### Q-GEN-007: Are 100 hit points and 10 damage per second a rule for every soldier?

- Status: answered
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `soldier.base.hit_points`, `soldier.base.damage_rate` (named `soldier.reference.hit_points` and `soldier.reference.damage_rate` when the question was asked)
- GDD says: §23 has the row "Soldier hit points and damage, reference values": 100 hit points, 10 damage per second, provisional, §5.7. §5.7 uses the numbers in an example ("Example with soldiers of 100 hit points dealing 10 damage per second") and to set the wall hit points. §7.6 and §10.10 use the same numbers. No section states them as a rule, and no section states whether Melee, Ranged and Magic soldiers have the same numbers.
- Options:
  1. Every soldier of every type has 100 hit points and deals 10 damage per second; the types differ only by the resistance of §10.2. Effect: the examples of §5.7, §7.6 and §10.10 hold exactly, for example a single soldier dies 17 s after water reaches it.
  2. The numbers are reference values only, and each type receives its own hit points and damage. Effect: the examples hold only for a soldier with the reference values; six more numbers are needed before combat can be programmed.
- Recommendation: Option 1, with the status provisional. §10 should then state the two numbers as a rule, and the row of §23 should cite that section.
- Decision: 2026-12-09, `docs/decisions/2026-12-09-form-answers.md` item UC-01. Option 1. Every soldier of every type has 100 hit points and deals 10 damage per second, provisional. §10.2 states the rule. The entries are now `soldier.base.hit_points` and `soldier.base.damage_rate`.

### Q-GEN-008: What value has the gravitational acceleration \(g\) of the sluice formula?

- Status: answered
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `water.gravity.acceleration`
- GDD says: §7.8 gives the flow through a sluice as \(Q=C_dA\sqrt{2g\,\Delta h}\) and calls \(g\) the gravitational acceleration. The GDD states no value and no unit for \(g\), §23 has no row for it and §21 does not list it. `params.toml` has no entry for it.
- Options:
  1. \(g\) is a parameter of its own with a provisional value in game units (cells, levels, seconds). Effect: a balance round can change how fast every sluice discharges without changing \(C_d\).
  2. \(g\) is combined with \(C_d\) into one flow constant. Effect: the same in play; the formula of §7.8 then has one number to tune, and \(C_d=0.6\) loses its physical meaning.
- Recommendation: Option 1. It keeps the formula of §7.8 as written. The value is proposed in the question of the file `W5-flooding-sluices-pumps.md`, and §23 receives a row.
- Decision: 2026-12-09, `docs/decisions/2026-12-09-form-answers.md` item SW-06. Option 1: the owner's answer is that \(g\) gets its own starting value and a row in §23. The number, 7.0 levels per second squared, is the proposal's (`docs/decisions/2026-12-09-gdd-change-proposal.md`), which the owner approved as a provisional number (`docs/decisions/2026-12-09-gdd-changes-approved.md`, section 1, rule 4). The entry is `water.gravity.acceleration`.

### Q-GEN-009: Does §23 receive a row for the exponent 3 of the tree growth curve?

- Status: answered
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `forest.growth.curve_exponent`, `forest.burn.harvest_stock_fraction`
- GDD says: §8.4 gives the growth curve \(B(t)=B_{\max}\left(1-e^{-kt}\right)^3\). The exponent 3 fixes the table of §8.4 (25% of \(B_{\max}\) at the harvest age) and the burned fertility \(B_h=B_{\max}(1-e^{-1})^3\). §23 says it holds "every number the rules use" and has no row for the exponent. `params.toml` has the entry `forest.growth.curve_exponent` with the value 3 and the origin `PLAN.md` Part 5.4.
- Options:
  1. §23 receives the row "Tree growth curve exponent, 3, settled, §8.4". Effect: none in play; the table for readers is complete and the test compares the entry with it.
  2. §23 stays as it is. Effect: none in play; the entry keeps its origin in the plan, and the test does not compare it with the GDD.
- Recommendation: Option 1. The owner approves the new row.
- Decision: 2026-12-09, `docs/decisions/2026-12-09-form-answers.md` item SW-07. Option 1. §23 has the row "Tree growth curve exponent".

### Q-GEN-010: Does §23 receive a row for the number of players?

- Status: answered
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `match.player.count_min`, `match.player.count_max`
- GDD says: §5.8: "A match has 2 to 8 players." §23 has no row for 2 or 8. `params.toml` has no entry for them.
- Options:
  1. §23 receives the row "Players in a match, 2 to 8, settled, §5.8", and `params.toml` two entries. Effect: none in play; the limits become parameters that the code reads.
  2. The limits stay outside §23 and `params.toml` and are stated only in the rule file. Effect: none in play; the code holds the two numbers, which rule 5 of `CLAUDE.md` forbids.
- Recommendation: Option 1.
- Decision: 2026-12-09, `docs/decisions/2026-12-09-form-answers.md` item SW-08. Option 1. §23 has the row "Players in a match"; the entries are `match.player.count_min` and `match.player.count_max`.

### Q-GEN-011: Does §23 receive a row for the speed requirement of the server?

- Status: answered
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `sim.server.speed_factor`
- GDD says: §19.4: "The server must step the simulation at least 20 times faster than real time with no rendering." §23 has no row for 20. `params.toml` has no entry for it.
- Options:
  1. §23 receives the row "Server speed requirement, 20 times real time, settled, §19.4", and `params.toml` one entry. Effect: none in play; the performance test reads the number from the parameter file.
  2. The number stays a requirement on the program and is not a parameter. Effect: none in play; the performance test holds the number itself.
- Recommendation: Option 1. §19.4 derives a result from it (a rewind of 10 s takes at most 0.5 s), so a test needs the number.
- Decision: 2026-12-09, `docs/decisions/2026-12-09-gdd-changes-applied.md`, section "Defaults". Option 1, taken by the session as a default. The owner did not answer this question and was not asked: it has no effect in play, and `CLAUDE.md` ("What the owner is asked") leaves such a point to the session. The row restates a sentence of §19.4. §23 has the row "Server speed requirement"; the entry is `sim.server.speed_factor`.

### Q-GEN-012: Is the interval of the permaculture timber bonus settled?

- Status: answered
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `farm.permaculture.timber_interval`
- GDD says: §8.2: "A permaculture farm also yields a small amount of timber every 15 minutes. The amount is open (§21)." §21 lists the amount. §23 has one row "Permaculture timber" with the value "every 15 minutes; amount open" and the single status open. The entry for the interval follows §23 and is provisional.
- Options:
  1. The interval of 15 minutes is settled; only the amount is open. Effect: the timber arrives every 15 minutes in every match; a balance round changes only the amount.
  2. Interval and amount are both open to balancing. Effect: a balance round can also give smaller amounts more often.
- Recommendation: Option 1. §8.2 states the interval without reservation. The status cell of the row then reads "settled; amount open".
- Decision: 2026-12-09, `docs/decisions/2026-12-09-form-answers.md` item SW-09. Option 1. The interval of 15 minutes is settled; the amount stays open. §23 has one row for each.

### Q-GEN-013: Is one worker per cell of a human chain settled?

- Status: answered
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: none; the entry `worker.chain.workers_per_cell` was removed with the answer
- GDD says: §6.2: "A chain needs one worker per cell of the route and passes one cube every 0.5 s (provisional)". §21 lists only the passing time of 0.5 s. §23 has one row "Human chain" with both numbers and the single status provisional. The entry for the workers per cell follows §23 and is provisional.
- Options:
  1. One worker per cell is settled; only the 0.5 s is provisional. Effect: 20 workers always form a chain of at most 20 cells; a balance round changes only the cubes per second.
  2. Both numbers are provisional. Effect: a balance round can also change the spacing of a chain, for example one worker per 2 cells.
- Recommendation: Option 1. §6.2 marks only the passing time. The status cell of the row then reads "settled; passing time provisional".
- Decision: 2026-12-09, `docs/decisions/2026-12-09-form-answers.md` item SW-10, and `docs/decisions/2026-12-09-gdd-changes-approved.md`, section 1, rule 2. The owner's answer left option 1 preselected and added a note that describes another chain ("they walk and pass to each other equidistant with no time penalty for passing") and ends "may need more work or be overcomplicated for benefit it brings to game". The proposal recommended to remove the human chain, and the owner approved every recommended reading. The human chain is removed from the GDD, and the two entries with it; §21 states when it is considered again.

### Q-GEN-014: Is the glider cost provisional?

- Status: answered
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `glider.build.timber_cost`, `glider.build.food_cost`, `glider.build.metal_cost`
- GDD says: §13.6: "A glider costs 25 timber, 25 food, and 25 metal for each soldier in the unit it is built for." The section states no reservation, and §21 does not list the cost. §23 gives the row "Glider cost" the status provisional. The entries follow §23.
- Options:
  1. The cost is provisional. Effect: a balance round can change the three numbers; §13.6 receives the word "provisional".
  2. The cost is settled. Effect: the numbers change only by the change procedure; the row of §23 receives the status settled.
- Recommendation: Option 1. No balance match has been played yet, and the cost of a glider decides how often air attacks occur.
- Decision: 2026-12-09, `docs/decisions/2026-12-09-form-answers.md` item SW-11. Option 1. The cost is provisional, and §13.6 says so.

### Q-GEN-015: Are the gate times fixed numbers, or results of the formula of §5.5?

- Status: answered
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `gate.close.time`, `gate.open.time`, `gate.open.time_divisor`
- GDD says: §5.5 gives \(T_{\mathrm{close}}=(w+d)/v_0\) and \(T_{\mathrm{open}}=T_{\mathrm{close}}/3\), where \(w\) is the wall thickness, \(d\) the spacing between units in a column and \(v_0\) the speed of a single soldier. It then says: "The target values are \(T_{\mathrm{open}}=1\) s and \(T_{\mathrm{close}}=3\) s. Tune \(w\), \(d\), and \(v_0\) together to reach them." §23 states 1 s and 3 s, provisional, and \(v_0=2\) cells per second, settled. The GDD states no value for \(w\) and \(d\). In `params.toml` the closing time has the value 3, the divisor 3 has an entry, and the opening time is derived from the two.
- Options:
  1. The closing time of 3 s is the parameter, and the opening time is the closing time divided by 3. \(w\) and \(d\) are not parameters. Effect: gates close in 3 s and open in 1 s whatever the wall thickness and the unit spacing are.
  2. \(w\) and \(d\) are parameters, and both times are computed from them. Effect: with 2 cells per second, \(w+d\) must be 6 cells to give 3 s; a change of unit spacing or wall thickness changes the gate times.
  3. Both times are separate parameters. Effect: a balance round can change one time without the other, and the ratio of 3 is no longer a rule.
- Recommendation: Option 1. It keeps the relation of §5.5 with the fewest numbers, and it does not tie the gate to a wall thickness that the GDD does not state.
- Decision: 2026-12-09, `docs/decisions/2026-12-09-form-answers.md` item WT-04. Option 1. The closing time of 3 s is the parameter that testing changes; the opening time is the closing time divided by 3; \(w\) and \(d\) are removed.

### Q-GEN-016: Which resources does a soldier cost?

- Status: answered
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `soldier.melee.food_cost`, `soldier.ranged.food_cost`, `soldier.magic.food_cost`, `worker.production.food_cost`, `unit.merge.food_cost`, `unit.merge.timber_cost`, `unit.merge.metal_cost` (the first four were named `soldier.melee.cost`, `soldier.ranged.cost`, `soldier.magic.cost` and `worker.production.cost` when the question was asked)
- GDD says: §5.6: "A siege brute costs timber on top of the food cost of its soldiers." §11.2: siege brutes "cost timber on top of food (§5.6)". §21 lists "Resource cost and production time of workers and of each soldier type (§11.1)" as open. §11.1, which the row of §23 cites, states no cost and does not mention workers. The GDD names food and does not say whether a soldier costs another resource. The entries have the unit food and no value.
- Options:
  1. A soldier costs food only. Effect: farms alone limit the size of an army; metal and timber go to buildings, gliders and siege brutes.
  2. A soldier costs food and a second resource that depends on its type. Effect: each soldier type needs its own supply, so a player who loses a mine can still produce some types; three more numbers are needed.
- Recommendation: Option 1. It is what §5.6 and §11.2 imply. The amounts stay open until the question of the file `P1-production-combining.md`.
- Decision: 2026-12-09, `docs/decisions/2026-12-09-form-answers.md` item UC-08. Option 1. Workers and soldiers cost food only. Merging costs food, timber and metal (entries `unit.merge.food_cost`, `unit.merge.timber_cost` and `unit.merge.metal_cost`, open).

### Q-GEN-017: Does §23 receive a row for the splitting time?

- Status: answered
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `unit.split.merge_time_divisor`
- GDD says: §10.8: "Splitting takes half as long as merging the same unit in the field, which equals the time the combining center takes to forge it." §23 states the result in the row "Forging time": "field merge 2×, split 1×". The divisor 2 has no row. `params.toml` has the entry `unit.split.merge_time_divisor` with the value 2 and the origin `PLAN.md` Part 5.4, and derives the split factor from it.
- Options:
  1. The rule is "half the field merge time", as §10.8 writes it. Effect: if a balance round changes the field merge factor from 2 to 3, splitting a 6-soldier unit takes 90 s in place of 60 s.
  2. The rule is "the forging time". Effect: splitting a 6-soldier unit always takes 60 s, whatever the field merge factor is; the split factor becomes an entry with the value 1 and the divisor is removed.
- Recommendation: Option 2. A player can then read the splitting time from the forging time alone, and §23 already states it as 1×.
- Decision: 2026-12-09, `docs/decisions/2026-12-09-form-answers.md` item SW-12. Neither option. Splitting takes a quarter of the field merging time: 30 s for a 6-soldier unit. The entry `unit.split.merge_time_divisor` holds 4, and `unit.split.time_factor` is removed.

### Q-GEN-018: When does the first hit of an attack land?

- Status: open
- Asked: 2026-12-09, application of the approved GDD changes
- Rules: none yet
- Parameters: `soldier.hit.interval`
- GDD says: §10.2: "Each attack of a unit deals one hit every \(t_{\mathrm{hit}}\) seconds" and "A hit lands at the moment it is dealt". §10.2 gives \(t_{\mathrm{hit}}\) = 1 s (provisional). The GDD does not state whether the first hit lands at the moment the target comes into range or \(t_{\mathrm{hit}}\) later. The fight tables of §10 were computed with damage as an even flow.
- Options:
  1. The first hit lands in the tick in which the target comes into range, and the next ones every \(t_{\mathrm{hit}}\) after it. Effect: with \(t_{\mathrm{hit}}\) = 1 s, a unit that reaches its range 1 s before its enemy lands 1 hit before the enemy's first hit, and its second hit in the same tick as the enemy's first; both of those land (§10.2). A longer range is worth one more hit than with option 2.
  2. The first hit lands \(t_{\mathrm{hit}}\) after the target comes into range. Effect: a unit that is in range for less than \(t_{\mathrm{hit}}\) deals no damage, so a unit can cross the edge of an enemy's range unharmed.
- Recommendation: Option 1. A player who gives an attack order sees damage at once, and the advantage of range that §10.2 describes stays at least as large as in the tables.
- Decision:

### Q-GEN-019: Is a player with two time towers eliminated when an enemy builds on the ruins of one of them?

- Status: open
- Asked: 2026-12-09, application of the approved GDD changes
- Rules: none yet
- GDD says: §5.8: "A player who builds a time tower on the ruins of an enemy's time tower eliminates that enemy." §15.7: a player can hold more than one time tower, because building on an enemy's ruins is allowed whatever time towers the player already has. §5.8, Victory: "Building there is possible once the ruins lie outside the enemy's zone: after the enemy has lost every city center and time tower, or while its ring is breached and the ruins lie more than 5 cells from its remaining city centers and time towers." This sentence allows building on the ruins while the enemy has other time towers. Until task `PP1-00d` the sentence before it eliminated the enemy without exception, so the GDD stated option 1; no section stated that this was meant for a player that still has another time tower. Since `PP1-00d`, §5.8 and §15.7 are written for option 2 ("if that enemy then has no time tower standing") and marked with this question.
- Options:
  1. The player is eliminated as soon as an enemy builds on the ruins of any one of its time towers. Effect: a second time tower is a second place to defend, and losing either loses the match.
  2. The player is eliminated only when it has no time tower left and an enemy builds on the ruins of one. This changes the sentence of §5.8 as it stood. Effect: a player who took a second time tower from an eliminated enemy survives the loss of its first; a match of several players lasts longer.
- Recommendation: Option 2. Option 1 turns the reward for eliminating an enemy into a weakness.
- Decision:

### Q-GEN-020: What becomes rubble where a destroyed structure stood on a surface that is not soil?

- Status: open
- Asked: 2026-12-09, application of the approved GDD changes
- Rules: none yet
- GDD says: §6.3: "When a wall, tower or other structure is destroyed, the soil cube at the surface of each cell it stood on becomes rubble." A structure can stand on a cell whose surface cube is stone, ore or crystal, for example at the bottom of a quarry. No section states that case.
- Options:
  1. The record of stone and metal is kept on the surface cube whatever its material; the cube keeps its material and is drawn as rubble. Effect: no stone or metal is lost; recycling the record leaves the cube as it was.
  2. Only soil cubes hold a record; the share of the structure that stood on other cubes is lost. Effect: a structure built on bare stone returns nothing when destroyed.
- Recommendation: Option 1. §8.7 states that recycling returns 63% for every destroyed structure.
- Decision:

### Q-GEN-021: Does a wall segment have one count of hit points for its whole length?

- Status: open
- Asked: 2026-12-09, application of the approved GDD changes
- Rules: none yet
- Parameters: `structure.wall.level_hit_points`, `structure.attack.units_per_side`
- GDD says: until task `PP1-00d`, §5.7 stated: "A wall segment has 1,400 hit points per level"; "A destroyed wall segment leaves a breach: an opening one unit wide"; "The segment's cells become rubble (§6.3)"; "three Melee-magic-ranged brutes break a 4-level segment (5,600 hit points)". §5.1: "A segment has no greatest length." §5.7: at most 3 units attack one cell of a straight wall from each side. As written, a segment had 1,400 hit points per level whatever its length, its breach was one unit wide, and all its cells became rubble. For a long segment the statements "one unit wide" and "the segment's cells become rubble" do not fit each other; that contradiction is the question. Since `PP1-00d`, §5.7 is written for option 1 and marked with this question: hit points are counted for each cell, the breach is the cell whose hit points reached 0, and the destroyed cells become rubble. Until task `PP1-00f`, eight more sentences stated the rule for a segment: §5.4 "A destroyed tower does not weaken the segments joined to it: each keeps its hit points and its structural state"; §5.7 "three brutes attacking the same wall segment survive the fire of the two towers at its ends long enough to destroy the segment"; §5.7 "Three brutes breach a segment within that time if the segment's hit points are at most \(3\,D_b\,T_s\)"; §5.7 "so that a segment the attacker can climb is also one three brutes can breach"; §5.7 rule 1 "three Melee-magic-ranged brutes break a 4-level segment (5,600 hit points) in 62 s, and three 2 Melee · 2 Magic · 2 Ranged brutes break a 7-level segment (9,800 hit points) in 54 s"; §5.7 rule 3 "Defender workers rebuild a breached segment from the rubble on site"; §5.7 "attacking from both sides breaks the segment twice as fast"; §10.10 "A wall segment a mutant destroys leaves a breach that every unit passes at normal speed". Since `PP1-00f`, each of the eight is written for a cell of the wall and marked with this question; the numbers 5,600, 9,800, 62 s and 54 s did not change. An answer for option 2 changes these eight sentences too.
- Options:
  1. Hit points are counted for each cell of a wall: 1,400 per level in each cell, and a breach opens the cell that reaches 0. Effect: breaking through takes the same time anywhere on any wall; 3 brutes on one cell break a 4-level wall in 62 s, as §5.7 states; a wider breach needs more cells broken.
  2. Hit points are counted once for a whole segment, and the breach is one unit wide where the last hit landed; the other cells of the segment stay standing. Effect: attackers spread along a long segment add up their damage, so a long segment falls faster than a short one of the same height.
- Recommendation: Option 1. It makes the time to breach independent of how the defender divided the wall into segments.
- Decision:

### Q-GEN-022: How do two players agree a trade deal?

- Status: open
- Asked: 2026-12-09, application of the approved GDD changes
- Rules: none yet
- GDD says: §8.8: "When a deal is agreed, each market sends a trade carrier with its side's goods toward the other market". The GDD does not state how a deal is offered, how the other player accepts it, whether the goods are taken from storage when the deal is agreed or when the carrier leaves, nor whether a player can withdraw an offer.
- Options:
  1. A player opens its market, chooses another player's market, what it gives and what it asks for, and sends the offer; the other player sees it in its market and accepts or refuses; an offer ends after a fixed time. The goods of both sides leave storage when the offer is accepted. Effect: a deal needs two actions, one by each player, and neither side can spend the goods again after accepting.
  2. Each player posts standing offers at its market ("I give X for Y"), and any other player takes one with a single action. Effect: trade needs no waiting for the other player; a player must keep the offered goods in storage while the offer stands.
- Recommendation: Option 1. It has the fewest rules, and no goods are reserved for an offer that nobody takes.
- Decision:

### Q-GEN-023: Is the support of a wall counted for the whole segment or for each cell of the wall?

- Status: open
- Asked: 2026-12-09, task PP1-00d (difference 2 of `docs/tasks/PP1-00a-review.md`)
- Rules: none yet
- Parameters: `undermining.support.ring_width`
- GDD says: §6.5: "A structure stands while at least one column of its support zone supports it." §5.1: "A segment has no greatest length." Until task `PP1-00d`, §6.5 stated: "A wall segment and a gate each have their own support zone." A segment 40 cells long then stood while one column anywhere under its 42 × 3 cells was unbroken. The owner's answer TD-01 speaks of a building and of towers and does not speak of walls. §1.2 and §6.5 name walls among the structures that undermining brings down. §6.5 is now written for option 2 and marked with this question. Until task `PP1-00f`, §5.4 stated: "Each wall segment stands or falls by its own support (§6.5)." Since `PP1-00f`, §5.4 states "Each cell of a wall stands or falls by its own support" and is marked with this question. An answer for option 1 changes this sentence too.
- Options:
  1. Support is counted once for a whole segment. Effect: undermining a wall needs a dug layer under its whole length, so a long wall is in practice safe from undermining, and a wall divided into short segments is weaker than one long segment.
  2. Support is counted for each cell of a wall; the support zone of a wall cell is that cell and the 8 cells around it. Effect: a dug layer under 3 × 3 cells, deeper than the wall is tall, brings down that one cell of wall and opens a breach there.
- Recommendation: Option 2. Option 1 makes the undermining of walls nearly impossible, and option 2 fits the recommended option of `Q-GEN-021`, which counts wall hit points for each cell.
- Decision:

### Q-GEN-024: What are the ruins of a time tower, and what happens to them when their rubble is recycled, dug away or built on?

- Status: open
- Asked: 2026-12-09, task PP1-00d (difference 4 of `docs/tasks/PP1-00a-review.md`)
- Rules: none yet
- GDD says: §6.3 (answer TD-04): a destroyed structure leaves no material of its own; the soil cube at the surface of each cell it stood on becomes rubble, and a rubble cube that is recycled or dug turns back into plain soil. §5.8: a player who builds a time tower on the ruins of an enemy's time tower eliminates that enemy. §15.7: "When a time tower is destroyed, its crystals stay in the ruins." Until task `PP1-00d` no section stated what the ruins are. §5.8 and §15.7 are now written for option 1 and marked with this question.
- Options:
  1. The ruins of a time tower are the cells it stood on. They stay its ruins whether or not their rubble has been recycled, dug away or built on, and the crystals are held by the cells, not by the record of the rubble. Effect: no player can remove the victory site or the crystals by recycling or digging; an enemy who wants to build there must first destroy a building that stands on the ruins.
  2. The ruins are the rubble cubes. Recycling or digging the rubble removes the ruins, and the crystals go to the player whose worker recycles it. Effect: a player whose time tower fell can prevent its own elimination by recycling or digging its rubble before the enemy builds, and an enemy can take the crystals without building a time tower.
- Recommendation: Option 1. Under option 2 the race that §5.8 describes ("the attacker to build on a time tower's ruins, the defender to rebuild") is decided by one worker with a dig order.
- Decision:

### Q-GEN-025: Does a breached ring leave a zone of 5 cells around each city center and time tower in it, or no zone at all?

- Status: open
- Asked: 2026-12-09, task PP1-00d (difference 9 of `docs/tasks/PP1-00a-review.md`)
- Rules: none yet
- Parameters: `zone.unwalled.radius`
- GDD says: §5.8, Closed rings: "A breach (§5.7) opens the ring: until it is repaired, the area is not enclosed, and each city center and time tower in it gives a zone of 5 cells around it only." The owner's answer WT-02: "a hole in the wall means there is no ZOC in the cells between there and the other therefore no ZOC". The sentence of §5.8 is the proposal's reading of that answer (`docs/decisions/2026-12-09-gdd-changes-applied.md`, section 2, item 8). The text stays and is marked with this question.
- Options:
  1. A breached ring leaves a zone of 5 cells around each city center and time tower in it. Effect: an attacker who breaches the wall can build inside the ring, but not within 5 cells of a city center or time tower; it can build a time tower on the ruins of the defender's time tower only if the ruins lie more than 5 cells from the defender's remaining city centers and time towers.
  2. A breached ring has no zone at all until the breach is repaired. Effect: the attacker can build directly beside the defender's city center, and on the ruins of the defender's time tower even beside a standing city center. Inside its own walls the defender's soldiers chase only to their sight radius (§10.11), its spies lose their double damage (§12.2), and its empty buildings see nothing (§10.6).
- Recommendation: Option 1. It is the rule that §5.8 has for a city center that no wall encloses; under option 2 a center inside a breached ring would have less zone than a center with no walls.
- Decision:

### Q-GEN-026: In which order do workers without a job take jobs, and which workers can the switch order send?

- Status: open
- Asked: 2026-12-09, task PP1-00d (difference 2 of `docs/tasks/PP1-00b-review.md`)
- Rules: none yet
- Parameters: `worker.switch.window_time`, `worker.idle.time`
- GDD says: until task `PP1-00d`, §9.4 stated three rules without an order between them: "Jobs are done in the order they were queued (§18.9)"; "An idle worker takes the nearest open job"; and a worker that finishes a construction job waits idle and then "takes work from the priority list". It did not define "idle". The switch order sends "an idle one if there is any, otherwise the worker that delivered the least in the last 60 s"; a worker that builds or digs delivers nothing and is therefore always the one that delivered the least. The owner's answer EC-04 names the switch order for "the least productive worker" and the idle time after construction and does not state the order of the rules. §9.4 is now written for option 1 and marked with this question.
- Options:
  1. Open jobs are given out in the order they were queued: the earliest queued open job goes to the nearest worker that has no job. A worker is idle when it has no job and is not walking to one. The switch order chooses, when no worker is idle, only among the workers that gather or farm. Effect: what the player queued first is done first, and a switch order never takes a worker off a building site or a dig.
  2. Each worker without a job takes the open job nearest to it, whatever its place in the queue, and the switch order chooses among all workers. Effect: walking distances are shorter, but a job queued first can wait behind later jobs, and a switch order usually takes a builder or a digger, because those deliver nothing.
- Recommendation: Option 1. It keeps the queue of §18.9 meaningful and sends the worker that the owner's answer names, the least productive one among those that produce.
- Decision:

### Q-GEN-027: Does a trade carrier move at unit speed, or does it have a speed of its own?

- Status: open
- Asked: 2026-12-09, task PP1-00d (difference 3 of `docs/tasks/PP1-00b-review.md`, difference 12 of `docs/tasks/PP1-00c-review.md`)
- Rules: none yet
- Parameters: none with option 1; the entry `trade_carrier.move.speed` was removed and returns with option 2
- GDD says: §8.8: a carrier is "a wagon on land and a boat on water, moving at the speeds of §10.5 and §7.3", which is 2 cells per second on land and twice that on water. Until task `PP1-00d`, §21 and the row "Trade carrier hit points, speed and capacity" of §23 called the speed open. Both statements come from the approved proposal, and the owner's answer EC-05 does not mention the speed. §8.8, §21 and §23 are now written for option 1 and marked with this question.
- Options:
  1. A carrier moves at unit speed on land and at water speed on water. Effect: a carrier is exactly as fast as the soldiers that hunt it or escort it; the duration of a deal follows from the distance between the two markets.
  2. The speed of a carrier is a number of its own, open until testing. Effect: a balance round can make carriers slower than soldiers, so that they are easier to catch, or faster.
- Recommendation: Option 1. It needs no new number, and the sentence of §8.8 states it.
- Decision:

### Q-GEN-028: Do soldiers without orders attack an enemy's trade carrier?

- Status: open
- Asked: 2026-12-09, task PP1-00d (difference 4 of `docs/tasks/PP1-00b-review.md`)
- Rules: none yet
- GDD says: §8.8: "A carrier can be attacked" and "a carrier is not a unit (§10.1)". §10.11: a soldier unit that has no order "attacks enemy units in its range". Until task `PP1-00d`, the attack order of §18.10 named "a unit or a structure" as its targets, so no order and no behaviour fitted a carrier. §18.10 now names the trade carrier as a target of the attack order. §8.8 is written for option 1 and marked with this question.
- Options:
  1. A carrier is attacked only on an attack order. Effect: a deal is broken only by a player's decision; soldiers that stand beside a trade route do not break their own player's deals by themselves.
  2. Soldiers without orders attack enemy carriers in range like enemy units. Effect: every carrier that passes within range of idle enemy soldiers is destroyed, and the price factors of §8.8 follow without the player's decision.
- Recommendation: Option 1. The price factors of §8.8 are a cost for a deliberate act, which the owner calls a "defector strategy".
- Decision:

### Q-GEN-029: Does a third player who destroys a trade carrier set the price factors?

- Status: open
- Asked: 2026-12-09, task PP1-00d (difference 5 of `docs/tasks/PP1-00b-review.md`)
- Rules: none yet
- Parameters: `trade.broken_deal.attacker_price_factor`, `trade.broken_deal.victim_price_factor`, `trade.broken_deal.price_time`
- GDD says: §8.8: "A player who destroys the other side's carrier during an agreed trade pays the nonplayer market 1.5 times its shared prices when buying, and the player whose carrier was destroyed pays half". The owner's answer EC-05: the price falls "for the side who's wagon was attacked during agreed trade" and rises "for the one who killed the trade wagons". §8.8 names only a party to the deal. The text now states option 1 in a sentence of its own and marks it with this question.
- Options:
  1. Only a party to the deal sets the factors. Effect: a third player can raid the carriers of two other players at no cost in prices, and the raided players get no better prices.
  2. Whoever destroys a carrier pays 1.5 times, and the owner of the carrier pays half. Effect: raiding any carrier costs the raider 10 minutes of higher prices and gives the raided player 10 minutes of lower prices.
- Recommendation: Option 1. The owner calls the act a "defector strategy", and only a party to a deal can defect from it.
- Decision:

### Q-GEN-030: Do stone and metal outcroppings sit on an underground lode, as time crystal outcroppings do?

- Status: open
- Asked: 2026-12-09, task PP1-00d (difference 7 of `docs/tasks/PP1-00b-review.md`)
- Rules: none yet
- GDD says: §15.5: "Every time crystal outcropping sits on top of an underground lode that runs downward and grows larger at each deeper level". §8.1 lists stone outcroppings and metal outcroppings as wild sources and states no lode for them. The owner's answer TR-01, to a question about time crystals: "all outcroppings are attached to underground lode that gets bigger with each deeper level but the total level of time crystals is fixed". §15.5 now states option 1 in a sentence of its own and marks it with this question.
- Options:
  1. Only time crystal outcroppings sit on a lode. Effect: a stone or metal outcropping tells a player nothing about the ground below it; deep stone and ore are found only by tunnels (§18.5).
  2. Every outcropping, of stone and metal too, sits on a lode of its material. Effect: each outcropping shows where to dig for a deep deposit of that material, and less scouting by tunnel is needed.
- Recommendation: Option 1. The question that the owner answered was about time crystals.
- Decision:

### Q-GEN-031: Can a player build in the zone of control of a teammate?

- Status: open
- Asked: 2026-12-09, task PP1-00d (difference 8 of `docs/tasks/PP1-00b-review.md`)
- Rules: none yet
- GDD says: §5.8: "A player's zone of control is the ground where that player can build and no enemy can build." The owner's answer MS-01: teammates share sight, cannot harm each other, pass each other and win together; "each keeps its own zone, economy and crystals". Until task `PP1-00d` no section stated that a teammate is not an enemy, so the sentence of §5.8 did not say whether a teammate can build there. §5.8 now defines an enemy as every player who is not on the player's team, is written for option 1 and marked with this question.
- Options:
  1. A teammate cannot build in a teammate's zone. Effect: each player decides alone what stands inside its walls; teammates help each other with units and with trade.
  2. A teammate can build in a teammate's zone. Effect: one teammate can place towers and walls inside the other's base, to help it or by mistake in its way; the two bases can grow into one.
- Recommendation: Option 1. It follows "each keeps its own zone".
- Decision:

### Q-GEN-032: Does the elimination countdown run from the start of a match?

- Status: open
- Asked: 2026-12-09, task PP1-00d (difference 11 of `docs/tasks/PP1-00b-review.md`)
- Rules: none yet
- Parameters: `match.elimination.countdown_time`
- GDD says: §5.8, Countdown: "When a player has no city center and no time tower, a countdown of 5 minutes starts (provisional)." §5.8, Start: each player starts with 3 workers on a glider and no building. As written, the countdown therefore starts for every player at the start of the match. The owner's answer MS-03: "if the player destroys all their city centers it starts a countdown and after 5 minutes they don't have another city center built they are out of the game .that way if they just go hide with a few people underground or something they can't stalemate teh game." §5.8 is now written for option 3 and marked with this question.
- Options:
  1. The countdown runs from the start of the match. Effect: the flight of the starting glider and the building of the first city center must fit into 5 minutes of game time, or the player is eliminated.
  2. The countdown starts only when a player loses its last city center. Effect: a player may fly and search without limit; a player who never builds a city center is never eliminated by the countdown.
  3. The countdown starts when a player loses its last city center and, at the start of a match, when its starting glider has landed. Effect: the first flight has no time limit beyond the altitude of the glider; after landing, the player has 5 minutes to complete the first city center.
- Recommendation: Option 3. It keeps the purpose the owner states, that a player cannot stall the match, and puts no time limit on the first flight.
- Decision:

### Q-GEN-033: What does the victory condition Annihilation change?

- Status: open
- Asked: 2026-12-09, task PP1-00d (difference 12 of `docs/tasks/PP1-00b-review.md`)
- Rules: none yet
- GDD says: §5.8, Victory conditions, until task `PP1-00d`: "**Standard** is the rule above. **Annihilation** eliminates a player whose every unit and building has been destroyed." §5.8, Players without a time tower (answer MS-03): under Standard, a player with no time tower is eliminated when every one of its units and buildings has been destroyed, or by the countdown. A player whose every building has been destroyed has no time tower, so Standard already contains the whole rule of Annihilation, and the text did not state what the choice changes. §5.8 is now written for option 1 and marked with this question.
- Options:
  1. Under Annihilation a player is eliminated only when every one of its units and buildings has been destroyed, or when it surrenders. A time tower built on ruins and the countdown do not eliminate. Effect: a match under Annihilation lasts until the last unit of each loser is found and killed; hiding units prolongs it.
  2. Annihilation is removed as a choice, because Standard contains it. Effect: every match uses the same rules.
- Recommendation: Option 1. It gives the second victory condition a meaning of its own; the owner chose in MS-03 to keep annihilation as a way to be eliminated.
- Decision:

### Q-GEN-034: Can a player that still has a time tower rebuild a time tower on the ruins of its own?

- Status: open
- Asked: 2026-12-09, task PP1-00d (difference 14 of `docs/tasks/PP1-00b-review.md`)
- Rules: none yet
- GDD says: §15.7: "A player may build a time tower on clear ground only while it has none." A player may hold two time towers (answer MS-04). "When a time tower is destroyed, its crystals stay in the ruins. The owner can recover them only to build a new time tower". No section stated whether a player with two time towers that loses one can rebuild on its own ruins or recover the crystals in them. §15.7 is now written for option 1 and marked with this question.
- Options:
  1. A player may rebuild a time tower on the ruins of its own time tower whatever time towers it has, and then recovers the crystals in the ruins. Effect: a player that lost one of two time towers can restore it and its crystals.
  2. A player that still has a time tower cannot rebuild on its own ruins. Effect: the crystals in those ruins stay out of reach of their owner until it has lost its other time tower too; an enemy can still build there and win them.
- Recommendation: Option 1. Under option 2 a player would have to lose its second time tower to recover what was in the first.
- Decision:

### Q-GEN-035: Does one converted city center or time tower of an eliminated player give the whole area its ring encloses?

- Status: open
- Asked: 2026-12-09, task PP1-00d (difference 16 of `docs/tasks/PP1-00b-review.md`)
- Rules: none yet
- GDD says: §5.8, Eliminated players' buildings: "A player who converts a neutral city center or time tower gains, as zone of control, the area that the eliminated player's standing walls, towers and gates enclose around it (Closed rings, above), and takes every neutral building in that area". The owner's answer MS-05: "taking over the vanquished city centers and time tower then extends your ZOC between their old walls and towers if they still stand and takes the rest of the buildings within that ZOC". The text stays and is marked with this question.
- Options:
  1. One converted city center or time tower gives the whole enclosed area and every neutral building in it. Effect: the first player whose spy converts one of them takes the whole ring, the other neutral city centers in it included.
  2. The area is gained only when all the neutral city centers and the time tower in the ring are converted by one player. Effect: two players can each hold one of them in the same ring, and neither gains the area until one holds all.
- Recommendation: Option 1. It needs no rule for a ring in which two players each hold a city center.
- Decision:

### Q-GEN-036: Does every generated map have a number from which the generator makes the same map again?

- Status: open
- Asked: 2026-12-09, task PP1-00d (difference 17 of `docs/tasks/PP1-00b-review.md`)
- Rules: none yet
- GDD says: §3.2, Map generation: "Every generated map has a number, and the generator makes the same map again from that number." §20, Phase 1, names "the map number". The owner's answer MS-07 chose "Other" and does not mention a number; the sentence comes from the text of an option the owner did not choose (`docs/decisions/2026-12-09-gdd-changes-applied.md`, section 2, item 10). The sentence stays and is marked with this question.
- Options:
  1. A generated map has a number that the players see and can enter at match setup to play the same map again. Effect: players can repeat a map they liked, learn it, and agree on a map for a match.
  2. No map number is shown. Effect: every match is played on a map that no player has seen before. The generator still starts from a stored value, because tests and recordings need the same map again (§19.4).
- Recommendation: Option 1. The value exists in the program in both options, and showing it costs nothing.
- Decision:

### Q-GEN-037: Does a rewind give a player its used pauses back?

- Status: open
- Asked: 2026-12-09, task PP1-00d (difference 18 of `docs/tasks/PP1-00b-review.md`)
- Rules: F-STATE.005
- Parameters: `match.pause.player_count_max`
- GDD says: §5.8 (answer MS-09): "each player may pause the match 3 times, for up to 60 s each". §19.5 lists in the ledger what a rewind must not undo. Until task `PP1-00d` the number of pauses a player has used stood neither in that list nor in §15.2, so by §19.5 it was reversible state. §19.5 is now written for option 1 and marked with this question.
- Options:
  1. The pauses a player has used are kept in the ledger; a rewind does not restore them. Effect: each player has 3 pauses in a match, whatever is rewound.
  2. The pauses used are reversible state. Effect: a rewind of 10 minutes gives back every pause used in those 10 minutes, so a player with crystals can pause more than 3 times.
- Recommendation: Option 1. The rewind seconds used are kept in the ledger for the same reason (§15.4).
- Decision:

### Q-GEN-038: Does water that covers a tower, a wall or a gate completely damage it and stop it working?

- Status: open
- Asked: 2026-12-09, task PP1-00d (difference 20 of `docs/tasks/PP1-00b-review.md`)
- Rules: none yet
- Parameters: `building.flood.damage_percent`
- GDD says: §6.6: "A building, underground or on the surface, that water covers completely loses 50% of its maximum hit points once per flooding (provisional) and stops working." §5.7 lists flooding among the six ways a structure is damaged. §16 lists the tower, the wall and the gate as building types; §3.3 and §6.3 separate "towers and walls" from "ordinary buildings". The owner's answer WA-01: "its a weapon that only shuts down buildings if it covers them completely". No section stated whether §6.6 holds for towers, walls and gates. §6.6 is now written for option 1 and marked with this question.
- Options:
  1. The rule holds for every building type, towers, walls and gates included. Effect: a tower, wall or gate that stands entirely under water, for example in a flooded pit or an underground wall in a flooded tunnel, loses 50% of its maximum hit points once; a covered tower does not fire and a covered gate does not open or close until drained and repaired.
  2. The rule holds for ordinary buildings only. Effect: water never damages fortifications; flooding is a weapon against the economy and against units only.
- Recommendation: Option 1. It is one rule for every structure, and the case is rare, because water must stand as deep as the tower or wall is tall.
- Decision:

### Q-GEN-039: Is the damage of a siege brute to structures "full damage", or 4 times the damage of ordinary units as a number of its own?

- Status: open
- Asked: 2026-12-09, task PP1-00d (difference 9 of `docs/tasks/PP1-00c-review.md`)
- Rules: none yet
- Parameters: `structure.damage.brute_set_factor`, `structure.damage.ordinary_percent`
- GDD says: §5.7: every unit deals 25% of its normal damage to a structure; a siege brute "deals full damage to structures with the soldiers that form complete Melee-Magic-Ranged sets, 4 times what ordinary soldiers deal". §21 lists "ordinary damage to structures (25%)" and "siege brute damage (4×)" as two playtesting values. The entry of `params.toml` derives the factor 4 from the 25% and cites this question.
- Options:
  1. The rule is "full damage"; the 4 times is a result of the 25%. Effect: if testing changes the 25% to 50%, the soldiers of a complete set still deal 100% of their damage, which is then 2 times what ordinary soldiers deal.
  2. The rule is "4 times ordinary damage", a number of its own. Effect: if testing changes the 25% to 50%, the soldiers of a complete set deal 200% of their damage to structures.
- Recommendation: Option 1. §5.7 states "full damage" first and the 4 times as its comparison. §21 then lists one value, the 25%.
- Decision:

### Q-GEN-040: Does a spy have a food cost and a recruiting time of its own?

- Status: open
- Asked: 2026-12-09, task PP1-00d (difference 25 of `docs/tasks/PP1-00c-review.md`)
- Rules: none yet
- Parameters: `spy.production.food_cost`, `spy.production.time`
- GDD says: until task `PP1-00d`, §12.1 stated: "A spy costs and is recruited like one soldier: food (§11.1), plus one time crystal for each researched ability (§12.2)." §11.1 and §23 hold a food cost and a production time for each of the three soldier types, all open. The GDD did not state which type "one soldier" means if the three differ. §12.1, §21 and §23 are now written for option 1 and marked with this question.
- Options:
  1. A spy costs food only, and its food cost and recruiting time are two values of their own, open until testing. Effect: a balance round can make a spy cheaper or dearer than a soldier without changing a soldier.
  2. A spy costs the food and takes the time of one soldier, and the three soldier types have one food cost and one production time in common. Effect: no new number; a balance round cannot give the three types different costs.
- Recommendation: Option 1. It does not tie the three soldier types to one cost.
- Decision:

## F1-numbers-time-jobs.md

`Q-F1-001` to `Q-F1-003` were recorded by task `PP1-01a`, and `Q-F1-004` and `Q-F1-005` by task `PP1-01d` from the reviews of the file. The file `F1-numbers-time-jobs.md` is written for the recommended option of each (`docs/decisions/2026-12-09-pipeline.md`, item 3).

### Q-F1-001: When two players give commands in the same tick, whose command is applied first?

- Status: open
- Asked: 2026-12-09, task PP1-01a
- Rules: F-TICK.008
- GDD says: §19.4: "The server applies each command at the start of its tick, in a fixed order by player and arrival, so simultaneous commands resolve the same way on replay." A tick lasts 0.05 s at the provisional 20 ticks per second. The GDD does not say which player comes first. The order matters only when two commands of one tick want the same thing: two players order a building onto the same free cell, or both buy the last units of a resource at the nonplayer market at the old price (§8.8). The command applied first succeeds or gets the better price. Simultaneous rewind requests are not affected: §15.4 resolves them by length and then at random.
- Options:
  1. The player with the lowest player number always comes first. Effect: in every such tie of a whole match the same player wins. In a match of 2 players, player 0 wins every tie against player 1.
  2. The first player changes with every tick: in tick n the player whose number is the remainder of n divided by the count of players comes first, and the others follow in ascending number. Effect: over a match each player wins the same share of such ties. No player can choose the tick in which a command arrives to within 0.05 s, so no player can use the order.
  3. The first player is drawn at random in every tick. Effect: over a long match each player wins the same share of such ties, as in option 2. Every tick uses one random number, and the order of a tie cannot be told from the tick number.
- Recommendation: Option 2. It is a fixed order by player and arrival, as §19.4 requires, it favours no player, and it needs no random number.
- Decision:

### Q-F1-002: How often do water flow and terrain settling update until the measurement fixes the interval?

- Status: open
- Asked: 2026-12-09, task PP1-01a
- Rules: F-TICK.027, F-TICK.028, F-TICK.035
- Parameters: `sim.slow_update.interval`
- GDD says: §19.4: "Water flow and terrain settling may update every few ticks instead of every tick, on a fixed schedule, so they stay deterministic. The interval is set by measurement in Phase 4 (§20)." §23 lists the interval without a value. A tick lasts 0.05 s at the provisional 20 ticks per second. Task `PP2-01` measures the speed of the water rules. Until then the entry has no value, and no test that uses it can be computed from the parameter file.
- Options:
  1. Every 2 ticks, 10 updates per second. Effect: a water surface that rises or falls moves in steps of 0.1 s, which looks continuous. The water rules cost half of what they cost in every tick.
  2. Every 4 ticks, 5 updates per second. Effect: water moves in steps of 0.2 s. A player who watches a flooding tunnel can see the steps when the camera is close; the speed of the water in game time is the same. The water rules cost a quarter.
  3. Every 10 ticks, 2 updates per second. Effect: water moves in steps of 0.5 s, which every player sees as steps. The water rules cost a tenth.
- Recommendation: Option 2, as the provisional value until `PP2-01` has measured. It leaves the most room for large maps among the options whose steps a player hardly sees. The file states the schedule by the parameter, so the measured value changes no rule. The entry keeps `value_missing` until the owner answers or the measurement is recorded. Every test parameter file holds 4 ticks unless its case states another value (`F1-numbers-time-jobs.md`, section 9, introduction); every case that builds a program uses such a file, except the first start of case 79 and case 62, and cases 90 to 92 state another value. The cases and the script `spec/calc/F1.py` (`TEST_INTERVAL`) keep this number when the entry receives another value.
- Decision:

### Q-F1-003: How many soil slides does one tick process until the measurement fixes the number?

- Status: open
- Asked: 2026-12-09, task PP1-01a
- Rules: F-TICK.029, F-TICK.035
- Parameters: `soil.slide.tick_count_max`
- GDD says: §19.4: "Soil sliding (§6.3) processes at most a fixed number of slides per tick, in a fixed order, so that a large slide costs the same time per tick as a small one. The number is set by measurement (§21); the owner's answer of 2026-12-09 suggests 500 to 1,000." §23 lists the number without a value. §19.4 also says that terrain settling may update every few ticks. The GDD does not say whether the limit then holds in every tick or only in the ticks in which terrain settling updates. The GDD does not define "terrain settling"; §12.4 writes that soil "settles by the pile rule (§6.3)", so the words can name the soil slides themselves. With options 1 and 2, soil slides are not terrain settling, and `W4-soil.md` states which other rule of the terrain, if any, waits for an update tick. One slide moves one cube of soil by one cell.
- Options:
  1. 500 slides in every tick. Effect: at 20 ticks per second, 10,000 cubes per second can slide. A collapse of 10,000 cubes of soil comes to rest within 1 s or a few seconds, depending on how far the soil slides.
  2. 1,000 slides in every tick. Effect: 20,000 cubes per second; the same collapse comes to rest in half the time, and one tick can cost twice as much computing time.
  3. 500 slides, and only in the ticks in which terrain settling updates (`Q-F1-002`). Effect: with an interval of 4 ticks, 2,500 cubes per second; a large collapse is seen sliding for several seconds.
- Recommendation: Option 1, as the provisional value until `PP2-01` has measured. It is the lower end of the range the owner suggested, so it is the safer value for the time of a tick, and it keeps "per tick" as §19.4 writes it. The entry keeps `value_missing` until the owner answers or the measurement is recorded. Every test parameter file holds 500 soil slides per tick unless its case states another value (`F1-numbers-time-jobs.md`, section 9, introduction); every case that builds a program uses such a file, except the first start of case 79 and case 62, and case 90 states another value. The cases and the script `spec/calc/F1.py` (`TEST_LIMIT`) keep this number when the entry receives another value. The reading of option 3 changes F-TICK.029 and cases 59 to 61.
- Decision:

### Q-F1-004: How large is the block that a charge destroys when its count of blast cubes is not the cube of a whole number?

- Status: open
- Asked: 2026-12-09, task PP1-01d
- Rules: F-FIX.017
- GDD says: §12.4: "A charge of \(v\) blast cubes destroys a block \(\sqrt[3]{v}\) cells wide, \(\sqrt[3]{v}\) cells deep and \(\sqrt[3]{v}\) levels high, centred on the charge." "A spy's full 343 cubes clear a block 7 cells wide, 7 cells deep, and 7 levels high." "A charge of 1 cube clears one cube." The spy "divides it into charges of any size it chooses". A block is made of whole cubes. The GDD gives no result for a charge such as 100 blast cubes, whose cube root is 4.64. §19.4 requires a fixed-point routine for each such function; the review `docs/tasks/PP1-01b-review.md`, difference 2, found that the file had none for the cube root.
- Options:
  1. The side of the block is the cube root rounded down. Effect: a charge of 100 cubes destroys a block 4 cells wide, 4 deep and 4 levels high, 64 cubes; the other 36 blast cubes are spent and destroy nothing. A charge never destroys more cubes than it holds. A spy gets the most from its 343 cubes with charges of 1, 8, 27, 64, 125, 216 or 343 cubes.
  2. The side of the block is the cube root rounded to the nearest whole number. Effect: a charge of 100 cubes destroys a block of side 5, 125 cubes, more than the charge holds; a charge of 91 cubes destroys 64. A charge of 43 cubes destroys as much as one of 64: a spy that divides its 343 cubes into seven charges of 43 and one of 42 destroys 475 cubes.
  3. The side of the block is the cube root rounded up. Effect: a charge of 2 cubes destroys 8 cubes, and one of 9 cubes destroys 27. A spy that divides its 343 cubes into 171 charges of 2 and one of 1 destroys 1,369 cubes, four times its volume of explosive.
  4. The interface offers only charges whose count is the cube of a whole number. Effect: the question does not arise in a match; a spy chooses among 1, 8, 27, 64, 125, 216 and 343 cubes.
- Recommendation: Option 1. It is the only rounding with which the total that a spy destroys never exceeds its 343 blast cubes, which is the limit that §12.4 states. Option 4 can be added to it later in the interface without a change of the rule. F-FIX.017 states the whole cube root rounded down; the espionage file states the block.
- Decision:

### Q-F1-005: Does a parallel job read the world as it was at the end of the previous tick, or as it is when its rule is evaluated in the present tick?

- Status: open
- Asked: 2026-12-09, task PP1-01d
- Rules: F-JOBS.003
- GDD says: §19.4: "A job — for example the water flow of one map region — reads the state of the previous tick and writes only its own region. The results merge in a fixed order. The outcome is therefore the same with 1 thread or 16". A tick lasts 0.05 s at the provisional 20 ticks per second. A tick has twelve steps (F-TICK.009); the water rules are evaluated in the seventh, after commands, movement, work, combat and terrain. The GDD does not say whether "the state of the previous tick" means the state before the whole tick or the state before the jobs start. The review `docs/tasks/PP1-01b-review.md`, difference 19, found that version 1 of the file had taken the second reading as a choice of the specification.
- Options:
  1. A job reads the state as it was at the end of the previous tick. Effect: a parallel rule does not see what the earlier steps of the same tick did. Water starts to flow into a cell one tick, 0.05 s, later than in option 2 after a worker has dug it open. The server keeps a second copy of every value that a parallel rule reads, which costs memory and computing time on large maps. A rule that is not parallel reads the present state, so two rules of one step can read two different worlds.
  2. A job reads the state as it is at the moment at which the jobs of its rule start, with what the earlier steps of the same tick changed. No job reads what another job of the same rule writes. Effect: water starts to flow into a cell in the tick in which a worker dug it open. No second copy of the world is kept. The outcome is the same for every thread count, as §19.4 requires.
- Recommendation: Option 2. It keeps what the sentence of §19.4 is there to secure: no job reads a value that another job is writing, so the result does not depend on the thread count. It needs no second copy of the world, and every rule of a tick reads the same world. The difference to option 1 is at most one tick, 0.05 s. If the owner chooses option 2, the sentence of §19.4 is changed to "reads the state as it is when the jobs start" by the change procedure; until then F-JOBS.003 carries the mark of this question.
- Decision:

## F2-state-snapshots.md

`Q-F2-001` and `Q-F2-002` were recorded by task `PP1-02a`, and `Q-F2-003` and `Q-F2-004` by task `PP1-02d`. The file `F2-state-snapshots.md` is written for the recommended option of each, and for the recommended option of `Q-GEN-037` (`docs/decisions/2026-12-09-pipeline.md`, item 3).

### Q-F2-001: Does the server keep the commands that a rewind discards, so that a match recording can show the match with its rewinds?

- Status: open
- Asked: 2026-12-09, task PP1-02a
- Rules: F-SNAP.017, F-SNAP.018, F-SNAP.019
- GDD says: §19.5: "The server keeps every command the players gave, stamped with its tick, for the whole match." and, three sentences later: "Commands after \(t\) are discarded, because the players act again from the restored world." §19.4: "a match recording replays exactly". The two sentences of §19.5 do not say whether a discarded command is deleted or only no longer applied. A match recording is made from the commands that the server keeps. Example: a player loses a battle at minute 12 and rewinds 60 s. The commands of those 60 s, and the rewind request itself, are commands after \(t\).
- Options:
  1. A discarded command is deleted. Effect: a match recording holds only the commands of the time that was never rewound. A viewer of the recording sees a match without any rewind: the lost battle of the example and the rewind that undid it do not appear. The server holds less data.
  2. A discarded command is no longer applied, and the server keeps it in a separate list together with a record of each rewind (the tick in which it was carried out and the tick to which it went). Effect: a match recording can show the match as the players lived it, with every rewind and with what each rewind undid; the rule file of recordings decides what a viewer is shown. The server holds a few more bytes for each discarded command. The match itself is the same as with option 1.
- Recommendation: Option 2. It keeps both sentences of §19.5: every command is kept for the whole match, and no discarded command is applied again. Rewinds are the events that a viewer of a recording of this game most wants to see, and option 1 removes them from every recording for good. F-SNAP.013 removes the commands from the stored commands, F-SNAP.019 adds them to `snapshot.discarded_commands`, and F-SNAP.018 records each rewind in `snapshot.rewinds`. If the owner chooses option 1, the two state values, F-SNAP.018 and F-SNAP.019 are removed, F-SNAP.017 no longer names the two values, and F-SNAP.013 stays as it is.
- Decision:

### Q-F2-002: After one player's rewind, can another player rewind further back than 10 minutes before the latest moment that the match had reached?

- Status: open
- Asked: 2026-12-09, task PP1-02a
- Rules: F-SNAP.007
- Parameters: `snapshot.keep.window_time`
- GDD says: §19.5: the server "saves a snapshot of the reversible state every 10 s (provisional) and keeps those of the last 10 minutes of game time" and "One rewind goes back at most 10 minutes from the moment of its request, because that is a player's whole allowance (§15.4), so no rewind needs a snapshot older than 10 minutes of game time." §15.4: each player may rewind at most 600 s in total per match, and "a player answers an enemy's rewind only with a rewind of its own, out of its own allowance and crystals". The conclusion of §19.5 holds for one rewind. It does not hold for two rewinds one after the other: a rewind sets the game time back, and the second rewind is counted from the earlier game time. Example with 2 players: at minute 30 player A rewinds 8 minutes, to minute 22. Player B answers at once with a rewind of 5 minutes, to minute 17. Minute 17 lies 13 minutes before minute 30, and the server removed the snapshots older than minute 20 when the match reached minute 30. In a match of 8 players, rewinds one after another can go back up to 8 times 10 minutes.
- Options:
  1. The server keeps the snapshots of the last 10 minutes before the latest game time that the match reached, as §19.5 writes. A request that would go back further than the oldest kept snapshot cannot be made. Effect: in the example, player B can rewind at most 2 minutes, to minute 20, although it has allowance and crystals for 5. The player who rewinds first takes away part of what the others can still rewind, until the match has moved forward again.
  2. The server keeps the snapshots of 10 minutes for each player of the match: 20 minutes in a match of 2 players, 80 minutes in a match of 8. Effect: every request within the requester's allowance and crystals can be made at any moment, as §15.4 states; in the example, player B rewinds its 5 minutes. All players together cannot rewind further than this, because their allowances add up to exactly this time. The server holds up to 8 times as many snapshots; each snapshot stores only what changed, and task `PP2-03` measures the memory.
- Recommendation: Option 2. §15.4 names the allowance, the crystals and the time tower as the only limits of a request, and it names the rewind as the one answer to an enemy's rewind; with option 1 that answer fails exactly when a player needs it. F-SNAP.007 keeps the snapshots of `snapshot.keep.window_time` multiplied by the count of players. One rewind still goes back at most 10 minutes (F-SNAP.010). If the owner chooses option 1, F-SNAP.007 loses the count of players, and the rule file of rewind requests states the shorter limit.
- Decision:

### Q-F2-003: Is a command that a player gave before the player saw a rewind carried out in the restored world?

- Status: open
- Asked: 2026-12-09, task PP1-02d (difference 8 of `docs/tasks/PP1-02b-review.md`, difference 13 of `docs/tasks/PP1-02c-review.md`)
- Rules: F-SNAP.021, N-SERVER.010
- GDD says: §19.5: "Commands after \(t\) are discarded, because the players act again from the restored world." §15.4: "the world stops only for the short time the server needs to restore it, at most about 0.5 s (§19.5), and every player sees a notice of the rewind and of who made it". The GDD speaks of the commands that the server had stored. It does not speak of a command that is on its way when the rewind is carried out: a command that reached the server during the last tick before the rewind (0.05 s), a command that reaches it during the at most 0.5 s of the rewind, and a command that a client sent before it learned of the rewind. The player gave each of them while looking at the world that the rewind removed. Example: at minute 30 a player orders its soldiers to attack a tower; in the same tick an enemy's rewind of 8 minutes is carried out. At minute 22 the soldiers stand in the player's own city, and the tower does not exist yet; the place of its identifier can belong to another thing that is created after the rewind.
- Options:
  1. Such a command is not carried out. The server rejects every command of a client that waited during the tick of the rewind or reached the server during the rewind. `N1-protocol-server-bridge.md` states how the server recognises a command that a client sent before it learned of the rewind, and rejects it too. Effect: after a rewind every player starts from the restored world with the orders that the units had at that moment; an order of the last moments before the rewind has to be given again. No command acts on a thing that the player did not mean.
  2. Such a command is carried out in the restored world, in the first tick after the rewind. Effect: in the example the soldiers of minute 22 receive an attack order whose target does not exist, or the order goes to another thing that received the identifier after the rewind. The player sees units act on an order that it gave for another situation, up to 10 minutes of game time later. No order is lost.
- Recommendation: Option 1. It is what the reason of §19.5 states: the players act again from the restored world. Version 1 of `F2-state-snapshots.md` was written for option 2 without a question. F-SNAP.021 rejects the waiting commands of clients after a rewind that was carried out. If the owner chooses option 2, part (a) of F-SNAP.021 receives these commands as part (b) does, and the rule file `N1-protocol-server-bridge.md` rejects no command for a rewind.
- Decision:

### Q-F2-004: After a rewind, do the players see and hear again the events of the game time that the server replays?

- Status: open
- Asked: 2026-12-09, task PP1-02d (difference 11 of `docs/tasks/PP1-02b-review.md`, difference 15 of `docs/tasks/PP1-02c-review.md`)
- Rules: F-SNAP.022
- GDD says: §19.5: "To rewind to tick \(t\), the server restores the last snapshot at or before \(t\) and replays the recorded commands up to \(t\)" and "A rewind replays at most 10 s of game time, at most 0.5 s at the required speed". §15.4: "every player sees a notice of the rewind and of who made it". §15.2: "Every player must see the same restored world." The replay computes up to 10 s of game time a second time, and the rules of that time report their events a second time: a unit died, a tower fell, an attack alert. The GDD does not say whether these reports reach the players. Example: a rewind goes to a moment 7 s after a snapshot; in those 7 s a tower of the player fell and three units died.
- Options:
  1. The events of the replayed ticks are not shown: no view receives them. Events between the systems of the simulation are reported in a replayed tick as in every other tick, because the world would otherwise not be the world that the tick had. Effect: at the moment of a rewind a player sees the notice of the rewind and the restored world, and nothing else. In the example no sound and no message of the fallen tower appears.
  2. The events of the replayed ticks are shown again. Effect: at the moment of a rewind every player hears and sees, within at most 0.5 s, all sounds and messages of up to 10 s of game time that already happened before. In the example the alert of the fallen tower and three death sounds play at once, for things that happened before the moment to which the world returned.
- Recommendation: Option 1. §15.4 names the notice of the rewind as what a player sees, and the replay is a means of the server (§15.6) and no part of the match. F-SNAP.022 is written for it. If the owner chooses option 2, F-SNAP.022 reports the events to the view in a replayed tick as in every other tick.
- Decision:

## A1-automated-build.md

The question of this group was raised by the corrections of `spec/A1-automated-build.md` in task `PP1-03d`. The rules that it names are written for the recommended option.

### Q-A1-001: On which computer and with which match does the automated build measure that the server steps the simulation at least 20 times faster than real time?

- Status: open
- Asked: 2026-12-09, task PP1-03d (difference 24 of `docs/tasks/PP1-03b-review.md`, difference 34 of `docs/tasks/PP1-03c-review.md`)
- Rules: A-CI.030, A-CI.042
- Parameters: `sim.server.speed_factor`
- GDD says: §19.4: "The server must step the simulation at least 20 times faster than real time with no rendering. A rewind replays up to 10 s of recorded game time from the nearest snapshot (§19.5), which then takes at most 0.5 s." §19.7, on the determinism test: "the same recorded match runs on Windows, macOS and Linux, and the state at every tick compares equal across all three." §19.7 states no length for this recorded match and names no match for the speed; the length of the build match, at least one snapshot interval in ticks, is a choice of A-CI.014 of `spec/A1-automated-build.md`. §3.2: "The largest size is open (§21): it is set by measured server speed and memory, since the server simulates every cube." §21 lists the population, "300 per player provisional, to be confirmed by measuring how many units a low-performance computer can simulate (§9.2)". The GDD names neither the computer nor the map, the count of players and the commands with which the requirement is measured. The speed of a match depends on all four.
- Options:
  1. The automated build measures the speed on its Linux machine with the same recorded match that the determinism test computes: a short match on a small map. Effect: the automated build passes also when a match on the largest map with the largest count of players runs slower than the requirement. In such a match a rewind stops the world for longer than 0.5 s, and the players learn this only in play.
  2. The automated build measures the speed on its Linux machine with a recorded match of its own, on the largest map and with the largest count of players that match setup allows. Effect: every change that makes the largest match slower than the requirement on that machine fails the automated build before it reaches a player, so that a rewind stops the world for at most 0.5 s on a server computer that is as fast as that machine. A player who runs a local match on a slower computer can wait longer than 0.5 s. While the largest map is open (§21), the match uses the largest map that the specification allows at that time.
  3. The requirement holds on the low-performance computer that §21 names, and the owner names that computer. The automated build measures on its Linux machine against a speed that is higher by the measured ratio of the two computers. Effect: a rewind stops the world for at most 0.5 s also in a local match on the low-performance computer. The largest map and the population become smaller than with option 2, because both are set by measured server speed (§3.2, §21). The ratio is measured once per computer and again when the machine of the automated build changes.
- Recommendation: Option 2. It tests the requirement in the match that costs the most time, and it needs no computer that the automated build does not have. A-CI.030 and A-CI.042 are written for it: the speed match names the largest width, height and count of players, and the check states the speed for the Linux machine of the automated build and for no other machine. If the owner chooses option 1, A-CI.042 names the build match. If the owner chooses option 3, A-CI.030 divides the allowed real time by a parameter that holds the ratio.
- Decision:

## F3-parameters-match-setup.md

`Q-F3-001` to `Q-F3-009` were recorded by task `PP1-04a`, and `Q-F3-010` to `Q-F3-014` by task `PP1-04d` from the reviews `docs/tasks/PP1-04b-review.md` and `docs/tasks/PP1-04c-review.md`. The file `F3-parameters-match-setup.md` is written for the recommended option of each, and for the recommended option of `Q-GEN-037` (`docs/decisions/2026-12-09-pipeline.md`, item 3).

### Q-F3-001: How many cells can the longer side of a map have until the server speed has been measured?

- Status: open
- Asked: 2026-12-09, task PP1-04a
- Rules: F-SETUP.005
- GDD says: §3.2: "The smallest map is 128 cells on each side (provisional). The largest size is open (§21): it is set by measured server speed and memory, since the server simulates every cube." §23 has the row "Largest map" with the value "—" and the status "open". `spec/params.toml` holds the entry `map.size.side_max` without a value. Match setup needs an upper limit: without one a setup can name a map that no server can hold, and the speed check of the automated build (A-CI.042) reads the largest width and height that this file allows. The measurement that §21 names can be made only when the simulation of terrain and water exists.
- Options:
  1. 256 cells on each side until the measurement. Effect: the largest map is four times the area of the smallest. A unit crosses it in 128 s at 2 cells per second. Matches of 8 players have 8,192 cells for each player, an eighth of the area.
  2. 512 cells on each side until the measurement. Effect: the largest map is sixteen times the area of the smallest. A unit crosses it in 256 s. Matches of 8 players have 32,768 cells for each player, twice the area that each of 2 players has on the smallest map. The server holds 512 × 512 × 15 cubes, which are 3,932,160.
  3. 1024 cells on each side until the measurement. Effect: a unit crosses the map in 512 s, more than 8 minutes. The server holds 15,728,640 cubes; whether it computes a tick of such a map in time is not known.
- Recommendation: Option 2, as a provisional value that the measurement of §21 replaces. It gives 8 players room, and it is the middle of the three loads. Until the owner decides, `map.size.side_max` has no value, F-SETUP.005 cites the entry, and the tests of `F3-parameters-match-setup.md` use a test parameter file with 256 cells, a number that states nothing about the game. If the owner chooses an option, one commit gives the entry and the row of §23 that value with the status "provisional".
- Decision:

### Q-F3-002: Which divisions of the players into teams does match setup allow?

- Status: open
- Asked: 2026-12-09, task PP1-04a
- Rules: F-SETUP.004
- GDD says: §5.8: "A match has 2 to 8 players. Match setup can put players in teams. An enemy of a player is every player who is not on its team; a teammate is not an enemy." and "Teammates ... win together." The GDD does not say how many teams a match has, whether teams have equal counts of players, or whether all players can be in one team. In a match in which all players are teammates, no player has an enemy, and no player can be eliminated by another.
- Options:
  1. Every division with at least two teams. Effect: 3 players against 1, 2 against 2 against 1, and every player alone are all possible. Players can set a handicap match. A match always has at least two sides.
  2. Only divisions in which every team has the same count of players. Effect: 2 against 2, 4 against 4, 2 against 2 against 2 and every player alone are possible; 3 against 1 and every match of 3, 5 or 7 players with teams are not.
  3. Every division, also all players in one team. Effect: as option 1, and a group can play one match together against no enemy; such a match ends only when the players surrender or leave.
- Recommendation: Option 1. It allows every match that has two sides and refuses only the match that nobody can win. F-SETUP.004 is written for it. If the owner chooses option 2, part (e) of F-SETUP.004 also rejects teams of unequal counts; with option 3, part (e) is removed.
- Decision:

### Q-F3-003: Can a match in which a person plays use changed numbers?

- Status: open
- Asked: 2026-12-09, task PP1-04a
- Rules: F-PARAM.008, N-BRIDGE.006
- GDD says: §23: "Status: **settled** means decided by design; **provisional** means decided but expected to change in playtesting; **open** means no value yet (§21)." The GDD does not say how a value is tried in playtesting. `PLAN.md` plans balance matches between computer players that compare values. F-PARAM.005 lets a setup carry a changed set: other values of provisional numbers that hold for one match. The setup screen that the GDD describes (§5.8) offers the count of players, the teams, the map, the match speed and the victory condition, and no changed numbers.
- Options:
  1. No. A match with at least one human player uses the numbers of the game as they are; only matches between computer players can use a changed set. Effect: every match that a person plays follows the same numbers. A player never meets a tower that costs half as much because of a setting that someone else chose. To try a number with people, the owner has a build made with the changed parameter file.
  2. Yes, in every match. Effect: a setup tool, or a later setup screen, can start a match with changed provisional numbers for people. Players of such a match play by other numbers than the GDD states, and each such match has to tell its players so.
- Recommendation: Option 1. The GDD names no setting of this kind for players, and a second set of numbers in matches of people makes results hard to compare. F-PARAM.008 is written for it. If the owner chooses option 2, F-PARAM.008 is withdrawn, and `V7-menus-setup-screen.md` states how the players of a match are told of the changed numbers.
- Decision:

### Q-F3-004: Which timers and rates does the match speed scale?

- Status: open
- Asked: 2026-12-09, task PP1-04a
- Rules: F-SETUP.018, F-SETUP.020
- GDD says: §5.8: "Match setup offers a match speed that scales every economic and construction timer together: farm fertility rates, tree growth, digging, mining, building, and production times. The default speed uses the timings in this document, which suit matches of 1.5 to 3 hours. Faster speeds divide those timers by a fixed factor. ... Combat, movement, and crystal costs are the same at every speed." The sentence says "every economic and construction timer" and then names six. The GDD has further durations that are neither named there nor combat, movement or a crystal cost: the research of an item, the building of a glider, forging and the merging and splitting in the field that take a multiple of a production time, healing, the repairing of a wall (§23, "Wall repair time": 2× the time to breach it, for one worker), the recycling of a structure (§8.7), the time between two timber bonuses of a permaculture farm, the yield of a farm, the drying of mud, the closing of a gate, the elimination countdown, the times of the market, the waiting times of a worker, and the conversion by a spy. A program has to know for each whether the speed factor divides it.
- Options:
  1. The six named kinds and no other. Effect: at the speed 2.5×, soldiers are produced in 40% of the time, and the research of an item, the building of a glider and forging take as long as at the default speed. The economy outruns research, so a fast match is decided with fewer researched items.
  2. The six named kinds and every other duration of producing, building and growing: research, glider building, forging with the merging and splitting that take a multiple of a production time, the repairing of a structure by workers, the recycling of a structure, the timber bonus of a permaculture farm and the yield of a farm. Not scaled: mud, water, gates, the elimination countdown, the market, the waiting times of a worker, time worms, healing and the conversion by a spy. Effect: at a faster speed the whole economy, research included, runs faster in the same proportion, and a match keeps its order of events in less time. At the speed 2.5× a wall is built and repaired in 40% of the time. What an army does in the field takes the same time at every speed; a wounded unit heals in the same time at every speed, although its healing time is 90% of a production time that is scaled.
  3. As option 2, and also the elimination countdown, the drying of mud and the times of the market. Effect: a player who has lost every city center has 2 minutes in place of 5 at the speed 2.5× to build a new one.
- Recommendation: Option 2. It is the reading of "every economic and construction timer", and it keeps research in step with the economy that pays for it. F-SETUP.018 and F-SETUP.020 are written for it. Healing is not scaled, because §5.8 keeps combat the same at every speed and healing decides how long a fight lasts. Repairing and recycling are scaled, because both are work of workers on structures, which §5.8 calls construction, and a wall that is built in 40% of the time and repaired in 100% would change what a breach is worth. The rule files of the single systems cite F-SETUP.019 or F-SETUP.021 for the durations and rates that are scaled. Task `PP1-04d` added repairing, recycling and the sentence on the healing time to this question (differences 11 and 12 of `docs/tasks/PP1-04b-review.md`).
- Decision:

### Q-F3-005: Is the pause limited in a match with exactly one human player?

- Status: open
- Asked: 2026-12-09, task PP1-04a
- Rules: F-SETUP.024, F-SETUP.026, F-SETUP.029
- GDD says: §5.8: "In a match with more than one human player, each player may pause the match 3 times, for up to 60 s each (provisional), and any player can resume it." The sentence states the limits for a match with more than one human player. It does not say whether a person who plays alone against computer players can pause, how often, and for how long.
- Options:
  1. One human player can pause as often and as long as the player likes; only that player's resume ends the pause. Effect: a person who plays against the computer can leave the game and come back. No other person waits.
  2. The same limits hold in every match: 3 pauses of up to 60 s. Effect: a person who plays alone and is called away for 10 minutes finds the match running, and can have lost it.
  3. One human player cannot pause at all. Effect: a match against the computer runs without a stop from its start to its end, up to 3 hours.
- Recommendation: Option 1. The limits protect other people from waiting, and in such a match there is no other person. F-SETUP.024, F-SETUP.026 and F-SETUP.029 are written for it: with exactly one human player the count of pauses is not limited and not counted, and no pause ends by time. A match without a human player cannot be paused.
- Decision:

### Q-F3-006: Can a player pause while the match is paused, or directly after a pause has ended?

- Status: open
- Asked: 2026-12-09, task PP1-04a
- Rules: F-SETUP.024
- GDD says: §5.8: "each player may pause the match 3 times, for up to 60 s each (provisional), and any player can resume it." The GDD does not say what a pause command does while the match is paused, and it states no time that has to pass between two pauses. With 8 human players and 3 pauses of 60 s each, pauses that follow each other directly stop a match for 24 minutes.
- Options:
  1. A pause command during a pause is refused and uses none of the player's pauses. After a pause has ended, any player can pause again at once. Effect: a player cannot lengthen a running pause. A group that wants to wait for a player can pause again as soon as the match runs; the match then runs for one tick, 0.05 s, between two pauses.
  2. A pause command during a pause starts a new 60 s when the running pause ends, and uses one of the player's pauses. Effect: pauses can be queued, and the match stays stopped without a break.
  3. As option 1, and after a pause has ended no player can pause for a fixed time, such as 60 s. Effect: every pause is followed by at least that time of play. A player who needs a second minute cannot have it.
- Recommendation: Option 1. It needs no further number, and the count of 3 pauses for each player already limits the total. F-SETUP.024 is written for it. If the owner chooses option 3, the time is a new number of §23.
- Decision:

### Q-F3-007: Can a player give orders while the match is paused?

- Status: open
- Asked: 2026-12-09, task PP1-04a
- Rules: F-SETUP.030
- GDD says: §5.8 states who can pause and resume. It does not say what a player can do during a pause. §15.8: "The match clock does not run while the match is paused (§5.8)." During a pause the world stands still. If the server accepted commands in that time, they would all be carried out in the first tick after the pause.
- Options:
  1. No. The server refuses every command during a pause, in every match; a player can look at the map, send messages and resume. Effect: a pause is no time to act. In a match of several people nobody gains from a pause by giving 60 s of orders that all take effect at once.
  2. Yes. Every command given during a pause is carried out in the first tick after it. Effect: a player can plan a whole attack during a pause, and the player who pauses chooses the moment at which all players get this time.
  3. Only in a match with exactly one human player. Effect: a person who plays against the computer can stop the match to think and to give orders, as in many strategy games for one player; in a match of several people option 1 holds.
- Recommendation: Option 1. It is the same rule in every match, and it keeps the pause what §5.8 treats it as: a stop that any player can end. F-SETUP.030 is written for it. If the owner chooses option 3, F-SETUP.030 holds only when the count of human players is above 1.
- Decision:

### Q-F3-008: What happens when a pause and a rewind are ordered at the same moment?

- Status: open
- Asked: 2026-12-09, task PP1-04a
- Rules: F-SETUP.027, F-SETUP.028
- GDD says: §5.8 states the pause, §15.4 and §19.5 state the rewind. Neither says what happens when one player's pause and another player's rewind are carried out in the same tick, which lasts 0.05 s. `Q-GEN-037` (recommended option) keeps the count of used pauses outside the world that a rewind restores.
- Options:
  1. The rewind is carried out first, and then the match stands paused at the restored moment. The pause counts as used. Effect: the players see the notice of the rewind and the restored world, and the match waits there until a player resumes or the 60 s have passed. The player who paused gets the pause that was asked for.
  2. The rewind removes the pause: the match runs on from the restored moment, and the pause counts as used. Effect: the player who paused loses one of 3 pauses and gets no stop.
  3. The rewind removes the pause, and the pause does not count as used. Effect: as option 2, and the player keeps the pause. A count that a rewind lowers contradicts the recommended option of `Q-GEN-037`.
- Recommendation: Option 1. Both players get what they ordered. F-SETUP.027 and F-SETUP.028 are written for it: the two values that hold a pause are in the ledger, so a rewind does not change them, and the server reads the pause after the rewind has ended. For the same reason a pause that started before a rewind's target moment does not start a second time when the rewind is carried out.
- Decision:

### Q-F3-009: Does a match recording keep the text messages of the players?

- Status: open
- Asked: 2026-12-09, task PP1-04a
- Rules: F-SETUP.038
- GDD says: §5.8: "Players can send text messages to all players or to their teammates." The GDD says nothing more about messages. A match recording (§19.4) holds the starting state and the commands, from which the match is computed again. A message changes nothing in the world, so a recording does not need it.
- Options:
  1. No. The server passes a message to its recipients and keeps nothing. Effect: a person who watches a recording sees the match without the messages. No text that a player wrote to teammates is stored or shown to anyone else later.
  2. Yes, all messages, each with its moment. Effect: a person who watches a recording reads what the players wrote, the messages to teammates included; a player's former enemy can read them.
  3. Yes, only the messages to all players. Effect: a recording shows what every player could read during the match and nothing that was written to a team.
- Recommendation: Option 1. It stores no text of a person, which needs no rule about who can read it later and no decision about the storing of personal texts. F-SETUP.038 is written for it. If the owner chooses option 2 or 3, `A3-saving-recordings-spectators.md` states the stored form.
- Decision:

### Q-F3-010: What does a player have to enter to play the same map again: the map number alone, or the number with the size, the kind and the count of players?

- Status: open
- Asked: 2026-12-09, task PP1-04d (difference 10 of `docs/tasks/PP1-04b-review.md`)
- Rules: F-SETUP.010
- GDD says: §3.2: "The map's width and height in cells are set independently, in steps of one cell, at match setup or by the map generator." and "Every generated map has a number, and the generator makes the same map again from that number (`Q-GEN-036`)." §5.8: "The map sets one entry point per player on its edge." The GDD does not say whether the number alone fixes the size of the map, its kind (symmetric or balanced) and the count of players for which it has entry points, or whether the same number gives another map when one of these is changed. `Q-GEN-036` asks whether the players see the number at all; this question asks what the number stands for.
- Options:
  1. The map follows from the map number together with the kind, the width, the height and the count of players, which are chosen at match setup. Effect: a player who wants the same map again enters the number and the same four choices; the setup screen can show all five as one line to note. The same number with another size or another count of players gives another map. The size is always chosen at match setup and never by the generator.
  2. The map number alone fixes the map: the generator takes the kind, the width, the height and the count of players from the number, and match setup offers these choices only when no number is entered. Effect: a player notes one number. A group that enters a number cannot change the size or play the map with another count of players.
- Recommendation: Option 1. §3.2 lets the width and the height be set independently at match setup, and the two kinds of map and 2 to 8 players are choices of match setup too (§5.8); one number that overrides them would take these choices away. F-SETUP.010 is written for it: the rules of the map receive the five setup values, and the map does not depend on the seed of the random generator, so the draws of a match do not change the map. If the owner chooses option 2, `W7-map-generation.md` states how the number holds the other four values, and F-SETUP.001 lets a setup leave them out.
- Decision:

### Q-F3-011: Can an eliminated player end a pause?

- Status: open
- Asked: 2026-12-09, task PP1-04d (difference 14 of `docs/tasks/PP1-04b-review.md`)
- Rules: F-SETUP.033
- GDD says: §5.8: "each player may pause the match 3 times, for up to 60 s each (provisional), and any player can resume it." and "When a player is eliminated, that player's units stay on the map". The GDD does not say whether "any player" includes a player who has been eliminated. An eliminated player cannot pause: its commands are refused.
- Options:
  1. Yes. Every player of the match can end a pause, an eliminated player included. Effect: a player who was eliminated and still watches can end the pause of the players who still play, at once. A pause is never held by fewer people than started the match.
  2. No. Only a player who is not eliminated can end a pause. Effect: the players who still play decide about their pauses alone. In a match in which the only human player is eliminated and a computer player pauses, no person can end the pause.
- Recommendation: Option 1. It is the wording of §5.8, "any player", and ending a pause only shortens a wait of at most 60 s. F-SETUP.033 is written for it. If the owner chooses option 2, F-SETUP.037 rejects the `resume` of an eliminated player.
- Decision:

### Q-F3-012: Can an eliminated player send and receive text messages?

- Status: open
- Asked: 2026-12-09, task PP1-04d (difference 16 of `docs/tasks/PP1-04b-review.md`)
- Rules: F-SETUP.034
- GDD says: §5.8: "Players can send text messages to all players or to their teammates." and "Teammates ... win together." The GDD does not say whether a player who has been eliminated can still write to all players and to its team, or whether messages still reach it.
- Options:
  1. Yes, both. An eliminated player sends messages to all players and to its team, and receives the messages to all players and those of its team. Effect: an eliminated teammate can go on advising its team, which still can win for it. An eliminated enemy can go on writing to all players.
  2. An eliminated player receives messages and sends none. Effect: it can follow what is written and cannot advise its team or write to its former enemies.
  3. An eliminated player sends and receives messages only to and from its team. Effect: the team keeps its adviser, and the messages to all players come only from players who still play.
- Recommendation: Option 1. §5.8 gives messages to "players", and an eliminated player stays a player of the match whose team can still win. F-SETUP.034 is written for it. If the owner chooses option 2 or 3, F-SETUP.037 rejects the messages that the option excludes.
- Decision:

### Q-F3-013: Does a rewind undo a surrender?

- Status: open
- Asked: 2026-12-09, task PP1-04d (difference 23 of `docs/tasks/PP1-04b-review.md`)
- Rules: F-SETUP.023
- GDD says: §5.8: "A player may surrender; surrender counts as elimination." §15.2 lists what a rewind restores, the elimination countdowns among it; it does not name a surrender. §19.5 lists what a rewind never undoes: the crystals spent, the rewind seconds used, the pauses used, the match clock and the time-worm window. A surrender is in neither list.
- Options:
  1. Yes. A rewind to a moment before the surrender restores a player who has not surrendered, with its units and buildings as they were. Effect: a player who surrendered and left is in the match again, and nobody plays it until it surrenders again or is eliminated in another way. A player can surrender and be brought back by the rewind of a teammate or of an enemy.
  2. No. A surrender is final: after a rewind to a moment before it, the player is eliminated again at once. Effect: a player who has surrendered stays out, whatever is rewound. The units and buildings that the rewind restored for that player become neutral again in the first moment after the rewind.
- Recommendation: Option 1. A rewind restores the whole world as it was at the earlier moment (§15.2), and a surrender is a command like every other command after that moment, which a rewind discards (§19.5). F-SETUP.023 is written for it: `match.surrendered` is a value of the reversible state. If the owner chooses option 2, `match.surrendered` becomes a value of the ledger, and `S5-zone-victory.md` states the elimination that follows a rewind.
- Decision:

### Q-F3-014: Who chooses the seed of the random generator, and can a player know it during the match?

- Status: open
- Asked: 2026-12-09, task PP1-04d (difference 22 of `docs/tasks/PP1-04b-review.md`)
- Rules: F-SETUP.011, N-SERVER.007, N-SERVER.019
- GDD says: §19.3: "Randomness: a seeded random generator whose state is part of the world state, so a replay from a snapshot draws the same numbers." §15.8: "A unit that touches a portal teleports to a random other portal." The GDD does not say who chooses the seed. A player who knows the seed and the rules can compute every draw of the match beforehand, such as the portal to which a unit teleports.
- Options:
  1. The server forms the seed by chance when a match with at least one human player is set up, and no player learns it before the match has ended. Effect: no player can compute a draw beforehand. A recording holds the seed, so the match can be computed again afterwards. Matches between computer players and tests name their seed.
  2. A player can enter the seed at match setup, like the map number, and all players see it. Effect: a group can repeat a match with the same draws. A player who computes the draws beforehand knows where each portal leads.
- Recommendation: Option 1. It keeps every draw unknown to all players alike. F-SETUP.011 is written for it; `N1-protocol-server-bridge.md` states how the server program forms the seed and that no client receives it during the match.
- Decision:

## N1-protocol-server-bridge.md

`Q-N1-001` and `Q-N1-002` were recorded by task `PP1-05a`, and `Q-N1-003` and `Q-N1-004` by task `PP1-05d`. The file `N1-protocol-server-bridge.md` is written for the recommended option of each, and for the recommended options of `Q-F2-003`, `Q-F3-003` and `Q-F3-014` (`docs/decisions/2026-12-09-pipeline.md`, item 3).

### Q-N1-001: How long can one text message be?

- Status: open
- Asked: 2026-12-10, task PP1-05a
- Rules: N-PROTO.007
- Parameters: message.text.character_count_max
- GDD says: §5.8: "Players can send text messages to all players or to their teammates." The GDD states no length. The server has to refuse a text above some length, because a client could otherwise send texts of any size to every player. A player who types more than the limit cannot send the text in one message.
- Options:
  1. At most 200 characters, and at least 1. Effect: a message holds two or three sentences. A longer text has to be sent as several messages. A message fits into two or three lines of a message panel.
  2. At most 500 characters, and at least 1. Effect: a message holds a short paragraph. One message can cover a large part of the screen in a match of 8 players.
  3. At most 80 characters, and at least 1. Effect: a message holds one short sentence, and it always fits into one line. A plan for the team often needs several messages.
- Recommendation: Option 1. It is long enough for a plan in two sentences and short enough that one message cannot cover the screen. N-PROTO.007 and the entry `message.text.character_count_max` are written for it. Another option changes the value of the entry and no rule.
- Decision:

### Q-N1-002: Who sets the options of a match that several people play?

- Status: open
- Asked: 2026-12-10, task PP1-05a
- Rules: N-SERVER.005
- GDD says: §5.8 lists what match setup offers: the map, the count of players, the teams, the four match speeds and the victory condition. §19.6: "Single-player and local matches run the same server inside the game process, through `godot-bridge`, so there is one code path for every kind of match." The GDD does not say which person chooses these options when several people play one match, and the screens of the lobby are a later file (`V7-menus-setup-screen.md`). The server has to know from whom it accepts the options. With 4 people in a match there are 4 games that could each send a different choice.
- Options:
  1. One person sets the options: the person whose game connected to the server first among the games that are still connected. In a match that one game hosts this is the person who hosts it. The other players see the options and cannot change them. Effect: one person decides the map, the teams, the speed and the victory condition and starts the match; a player who disagrees can only leave.
  2. Every player can change every option until the match starts, and the last change holds. Effect: no player is above the others, and two players who disagree can change an option back and forth without end.
  3. The options are fixed before the players meet: the person or the service that opens the match names them, and no player changes them afterwards. Effect: a player joins a match whose map, teams and speed are already known. This needs the online services of §21, which are not chosen yet.
- Recommendation: Option 1. It works in a match of one person, in a match that one game hosts and on a server without a player, and it needs no rule for two players who disagree. N-SERVER.005 is written for it: the server accepts the setup only from the setup connection, which is the connection with the smallest connection number among the connections that are welcomed at that moment. This is the first connection while it lasts, and the next one after it has ended. If the owner chooses option 2, the rule accepts the setup from every welcomed connection, and `V7-menus-setup-screen.md` states how the players see each other's changes.
- Decision:

### Q-N1-003: Can a player whose connection ended during a match come back?

- Status: open
- Asked: 2026-12-10, task PP1-05d
- Rules: N-SERVER.003, N-SERVER.021
- GDD says: §19.6: "The server is the only authority (§19.1). Each client sends commands and receives a view: the part of the world that its player sees, with fogged cells as last seen and black cells empty (§10.6)." The GDD has no rule for a game that loses its connection to the server during a match. `PLAN.md` lists the point as the gaps `GW-05` (a disconnected player returning to a running match) and `GO-09` (how long the match waits, and whether a computer player takes over). The server needs a rule now for the tick in which a connection ends: without one, a programmer has to choose between ending the match, eliminating the player and going on. In a match of 4 players, 1 lost connection concerns 3 other people.
- Options:
  1. The player stays in the match and can come back. The server keeps the seat; the units and buildings of the player keep their orders and stay in the world, and the match goes on at the same speed. A later file (`A3-saving-recordings-spectators.md`) states how the person comes back and whether a computer player gives orders in between. Effect: a player whose network fails for 30 seconds loses 30 seconds of orders and not the match. The other players go on playing against things that receive no new order until the person is back.
  2. The player is eliminated at the moment the connection ends. Effect: a network failure of 1 second loses the match for that player. The other players go on at once, with one opponent or teammate fewer.
  3. The match pauses for every player until the person is back or a waiting time has passed. Effect: no player gains from the failure of another. Every player waits, and one person can hold up a match of 8 by leaving.
- Recommendation: Option 1. It takes no decision away from the later file: the seat is kept, so both a return and a computer player in between stay possible, and no player loses a match through a short network failure. N-SERVER.021 is written for it. If the owner chooses option 2, the rule eliminates the player through the rules of `S5-zone-victory.md`; if the owner chooses option 3, the rule pauses the match as F-SETUP.028 does.
- Decision:

### Q-N1-004: After a match has ended, do the players keep the world on screen?

- Status: open
- Asked: 2026-12-10, task PP1-05d
- Rules: N-SERVER.024
- GDD says: §5.8 lists the victory conditions, and §19.6: "The server is the only authority (§19.1). Each client sends commands and receives a view: the part of the world that its player sees, with fogged cells as last seen and black cells empty (§10.6)." The GDD does not say what the server does with a match after a victory condition has ended it. The server has to do one of two things after the last tick: keep the match and go on sending views, or remove it. The screens after a match are a later file (`V7-menus-setup-screen.md`).
- Options:
  1. The server sends each player the views of the last tick, with the events of that tick, and then removes the match. Each game keeps the last picture that it received and can show a result over it. Effect: a player sees the moment of the victory and the result. The player cannot move the camera to parts of the map that the team did not see, and nothing moves any more. To watch the match again, the player uses a recording (`A3-saving-recordings-spectators.md`).
  2. The server keeps the ended match and goes on computing ticks until every player has left. Effect: the players can go on looking at a world that still moves, and units go on fighting after the result is fixed. The server stays occupied for as long as one person stays.
  3. The server keeps the ended match without computing ticks and sends every player a view of the whole map. Effect: every player can look at the whole map after the end, also at what the opponents had hidden. The server stays occupied for as long as one person stays.
- Recommendation: Option 1. The server is free for the next match at once, no rule is needed for orders after the end, and what a player may see of the opponents after the end stays a decision of the file about recordings. N-SERVER.024 is written for it. If the owner chooses option 2 or 3, the rule keeps the match until the last connection has ended, and `N2-player-views.md` states the view after the end.
- Decision:
