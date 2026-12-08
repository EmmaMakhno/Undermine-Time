# Open questions for the owner

This file holds every question about a rule that only the owner can answer. A session that finds a contradiction or a gap in `GDD.md` does not resolve it. The session writes the question here, and the owner decides (`PLAN.md` Part 5.7 and Part 9.2). A question that is not about a rule belongs in the task file of the session, not here.

## Format

Questions are grouped by file. Each group has a heading of level 2 with the name of the specification file. A question that concerns no single file stands under the heading `## General`.

Each question has this form:

```markdown
### Q-W2-001: <the question in one sentence>

- Status: open
- Asked: <date as YYYY-MM-DD>, task <task code>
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

## Questions

## General

The questions `Q-GEN-001` to `Q-GEN-017` concern `params.toml` and GDD §23. `Q-GEN-001` to `Q-GEN-007` are the seven differences between §23 and the sections it cites that the result of `docs/tasks/PP0-08.md` lists. `Q-GEN-008` to `Q-GEN-011` are the four numbers that the rules use and §23 does not list. `Q-GEN-012` to `Q-GEN-017` come from the review `docs/tasks/PP0-08-review.md`.

### Q-GEN-001: Is the ladder climbing speed settled or provisional?

- Status: open
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `ladder.climb.up_percent`, `ladder.climb.down_percent`
- GDD says: §23 gives the row "Ladder climbing speed" (90% of normal speed up, 110% down) the status settled. §5.6 states: "All timing and damage values in this section are provisional and need playtesting." §5.6 also defines the climbing speed as the hill speed of §10.5, and §23 gives the hill speed the status settled. The entries follow §23 and are derived from the hill speed.
- Options:
  1. The climbing speed is settled and always equals the hill speed. Effect: a climb over a 4-level wall takes 2.2 s up and 1.8 s down at 2 cells per second, and a balance round cannot change it without changing hill movement too.
  2. The climbing speed is provisional and separate from the hill speed. Effect: a balance round can make ladders slower or faster than hills, for example to give defenders more time to react; the two entries then receive values of their own.
- Recommendation: Option 1. §5.6 defines the speed by reference to §10.5, so one number serves both, and the sentence about provisional values in §5.6 then applies to the other timings of the section.
- Decision:

### Q-GEN-002: Is the sluice discharge coefficient exactly 0.6?

- Status: open
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `water.sluice.discharge_coefficient`
- GDD says: §23 gives 0.6 with the status settled. §7.8 writes \(C_d\approx0.6\), "about 0.6", in the formula \(Q=C_dA\sqrt{2g\,\Delta h}\). The entry holds 0.6.
- Options:
  1. The value is exactly 0.6. Effect: the flow through an open sluice is 60% of the ideal flow; the specification and the tests use 0.6.
  2. The value is provisional near 0.6. Effect: a balance round can change how fast a reservoir empties through a sluice; the status of the row in §23 becomes provisional.
- Recommendation: Option 1. The word "about" describes the physical constant of a sharp-edged opening; the game needs one exact number, and §23 already states it.
- Decision:

### Q-GEN-003: Is the ducking speed the exact value of the formula or the rounded percentage?

- Status: open
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `gate.ducking.speed_fraction`
- GDD says: §5.5 gives the formula \(v=v_0e^{-k}\) and says one soldier over gives "about 37%" and two soldiers over "about 14%". §23 gives "37% for 1 soldier over, 14% for 2" without "about". The formula gives 36.79% and 13.53%. The entry holds the formula and no value.
- Options:
  1. The formula is the rule. Effect: a unit one soldier too tall passes at 36.79% of its speed, 0.736 cells per second at 2 cells per second; the percentages of §23 are rounded results that a test checks to the nearest percent.
  2. The percentages are the rule: exactly 37% and 14%. Effect: the speeds are 0.74 and 0.28 cells per second; the two numbers become entries with values, and the formula is an explanation only.
- Recommendation: Option 1. The difference in play is below 1% of the speed, and the formula also covers tunnels (§6.1) with one rule.
- Decision:

### Q-GEN-004: Is the surface deposit size \(S_0\) open or provisional?

- Status: open
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `deposit.size.surface_amount`
- GDD says: §23 gives the row "Deposit size at level \(-d\)" the value "\(S_0\,2^d\); \(S_0\) open" and the status provisional. §8.5 says "\(S_0\) and the ratio of 2 per level are provisional" and states no value for \(S_0\). §21 lists \(S_0\) and the ratio as open decisions. The entry for \(S_0\) has no value.
- Options:
  1. \(S_0\) is open: the owner or a balance round supplies the first value. Effect: no deposit can be generated until the value exists; a deposit at level −7 holds 128 times this value.
  2. \(S_0\) receives a provisional value now. Effect: map generation can be programmed and tested at once; the value changes later by a balance change.
- Recommendation: Option 2, with a value proposed in the question of the file `E4-mining-recycling.md`, because the first playable version needs deposits. §8.5 should then state the value.
- Decision:

### Q-GEN-005: Which section defines the hit points of a sluice?

- Status: open
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `structure.sluice.hit_points`
- GDD says: §23 has one row "Tower, gate, sluice, and building hit points" with no value, the status open and the section §5.7. §21 cites "§5.7, §7.8" for the same decision. §7.8 says of a sluice: "Its hit points are open (§21)." The entry cites §5.7, as the row does.
- Options:
  1. §5.7 defines the hit points of every structure, sluices included, and §7.8 only refers to it. Effect: none in play; the row of §23 stays as it is.
  2. §7.8 defines the hit points of a sluice. Effect: none in play; the row of §23 cites "§5.7, §7.8", and the entry follows.
- Recommendation: Option 2. It makes §23 and §21 cite the same sections. The owner approves the changed cell of §23.
- Decision:

### Q-GEN-006: Does the wall fraction \(\beta\) apply to the depth cost of an underground wall?

- Status: open
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `wall.underground.depth_cost`, `wall.build.cost_fraction`
- GDD says: §5.2: a wall costs \(\beta\) times the tower cost at the same height, with \(0<\beta<1\). §5.3 and §23: a wall extended \(D\) levels deep costs \(C\left(e^{D/a}-1\right)\) on top of its surface cost, "on the same curve as tower height (§4.2)". Neither states whether \(\beta\) multiplies the depth cost.
- Options:
  1. The depth cost is the full tower curve, without \(\beta\). Effect: one level of depth costs more than one level of height of the same wall, by the factor \(1/\beta\); deep walls are rare.
  2. The depth cost is \(\beta\) times the curve. Effect: a level of depth costs the same as a level of height counted from the ground; walling against tunnels is as cheap as walling against climbing.
- Recommendation: Option 1. It is what §5.3 and §23 write, and §5.3 states the intended consequence: "deep walls are possible but expensive".
- Decision:

### Q-GEN-007: Are 100 hit points and 10 damage per second a rule for every soldier?

- Status: open
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `soldier.reference.hit_points`, `soldier.reference.damage_rate`
- GDD says: §23 has the row "Soldier hit points and damage, reference values": 100 hit points, 10 damage per second, provisional, §5.7. §5.7 uses the numbers in an example ("Example with soldiers of 100 hit points dealing 10 damage per second") and to set the wall hit points. §7.6 and §10.10 use the same numbers. No section states them as a rule, and no section states whether Melee, Ranged and Magic soldiers have the same numbers.
- Options:
  1. Every soldier of every type has 100 hit points and deals 10 damage per second; the types differ only by the resistance of §10.2. Effect: the examples of §5.7, §7.6 and §10.10 hold exactly, for example a single soldier dies 17 s after water reaches it.
  2. The numbers are reference values only, and each type receives its own hit points and damage. Effect: the examples hold only for a soldier with the reference values; six more numbers are needed before combat can be programmed.
- Recommendation: Option 1, with the status provisional. §10 should then state the two numbers as a rule, and the row of §23 should cite that section.
- Decision:

### Q-GEN-008: What value has the gravitational acceleration \(g\) of the sluice formula?

- Status: open
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `water.sluice.discharge_coefficient`
- GDD says: §7.8 gives the flow through a sluice as \(Q=C_dA\sqrt{2g\,\Delta h}\) and calls \(g\) the gravitational acceleration. The GDD states no value and no unit for \(g\), §23 has no row for it and §21 does not list it. `params.toml` has no entry for it.
- Options:
  1. \(g\) is a parameter of its own with a provisional value in game units (cells, levels, seconds). Effect: a balance round can change how fast every sluice discharges without changing \(C_d\).
  2. \(g\) is combined with \(C_d\) into one flow constant. Effect: the same in play; the formula of §7.8 then has one number to tune, and \(C_d=0.6\) loses its physical meaning.
- Recommendation: Option 1. It keeps the formula of §7.8 as written. The value is proposed in the question of the file `W5-flooding-sluices-pumps.md`, and §23 receives a row.
- Decision:

### Q-GEN-009: Does §23 receive a row for the exponent 3 of the tree growth curve?

- Status: open
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `forest.growth.curve_exponent`, `forest.burn.harvest_stock_fraction`
- GDD says: §8.4 gives the growth curve \(B(t)=B_{\max}\left(1-e^{-kt}\right)^3\). The exponent 3 fixes the table of §8.4 (25% of \(B_{\max}\) at the harvest age) and the burned fertility \(B_h=B_{\max}(1-e^{-1})^3\). §23 says it holds "every number the rules use" and has no row for the exponent. `params.toml` has the entry `forest.growth.curve_exponent` with the value 3 and the origin `PLAN.md` Part 5.4.
- Options:
  1. §23 receives the row "Tree growth curve exponent, 3, settled, §8.4". Effect: none in play; the table for readers is complete and the test compares the entry with it.
  2. §23 stays as it is. Effect: none in play; the entry keeps its origin in the plan, and the test does not compare it with the GDD.
- Recommendation: Option 1. The owner approves the new row.
- Decision:

### Q-GEN-010: Does §23 receive a row for the number of players?

- Status: open
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- GDD says: §5.8: "A match has 2 to 8 players." §23 has no row for 2 or 8. `params.toml` has no entry for them.
- Options:
  1. §23 receives the row "Players in a match, 2 to 8, settled, §5.8", and `params.toml` two entries. Effect: none in play; the limits become parameters that the code reads.
  2. The limits stay outside §23 and `params.toml` and are stated only in the rule file. Effect: none in play; the code holds the two numbers, which rule 5 of `CLAUDE.md` forbids.
- Recommendation: Option 1.
- Decision:

### Q-GEN-011: Does §23 receive a row for the speed requirement of the server?

- Status: open
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- GDD says: §19.4: "The server must step the simulation at least 20 times faster than real time with no rendering." §23 has no row for 20. `params.toml` has no entry for it.
- Options:
  1. §23 receives the row "Server speed requirement, 20 times real time, settled, §19.4", and `params.toml` one entry. Effect: none in play; the performance test reads the number from the parameter file.
  2. The number stays a requirement on the program and is not a parameter. Effect: none in play; the performance test holds the number itself.
- Recommendation: Option 1. §19.4 derives a result from it (a rewind of 10 s takes at most 0.5 s), so a test needs the number.
- Decision:

### Q-GEN-012: Is the interval of the permaculture timber bonus settled?

- Status: open
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `farm.permaculture.timber_interval`
- GDD says: §8.2: "A permaculture farm also yields a small amount of timber every 15 minutes. The amount is open (§21)." §21 lists the amount. §23 has one row "Permaculture timber" with the value "every 15 minutes; amount open" and the single status open. The entry for the interval follows §23 and is provisional.
- Options:
  1. The interval of 15 minutes is settled; only the amount is open. Effect: the timber arrives every 15 minutes in every match; a balance round changes only the amount.
  2. Interval and amount are both open to balancing. Effect: a balance round can also give smaller amounts more often.
- Recommendation: Option 1. §8.2 states the interval without reservation. The status cell of the row then reads "settled; amount open".
- Decision:

### Q-GEN-013: Is one worker per cell of a human chain settled?

- Status: open
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `worker.chain.workers_per_cell`
- GDD says: §6.2: "A chain needs one worker per cell of the route and passes one cube every 0.5 s (provisional)". §21 lists only the passing time of 0.5 s. §23 has one row "Human chain" with both numbers and the single status provisional. The entry for the workers per cell follows §23 and is provisional.
- Options:
  1. One worker per cell is settled; only the 0.5 s is provisional. Effect: 20 workers always form a chain of at most 20 cells; a balance round changes only the cubes per second.
  2. Both numbers are provisional. Effect: a balance round can also change the spacing of a chain, for example one worker per 2 cells.
- Recommendation: Option 1. §6.2 marks only the passing time. The status cell of the row then reads "settled; passing time provisional".
- Decision:

### Q-GEN-014: Is the glider cost provisional?

- Status: open
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `glider.build.timber_cost`, `glider.build.food_cost`, `glider.build.metal_cost`
- GDD says: §13.6: "A glider costs 25 timber, 25 food, and 25 metal for each soldier in the unit it is built for." The section states no reservation, and §21 does not list the cost. §23 gives the row "Glider cost" the status provisional. The entries follow §23.
- Options:
  1. The cost is provisional. Effect: a balance round can change the three numbers; §13.6 receives the word "provisional".
  2. The cost is settled. Effect: the numbers change only by the change procedure; the row of §23 receives the status settled.
- Recommendation: Option 1. No balance match has been played yet, and the cost of a glider decides how often air attacks occur.
- Decision:

### Q-GEN-015: Are the gate times fixed numbers, or results of the formula of §5.5?

- Status: open
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `gate.close.time`, `gate.open.time`, `gate.open.time_divisor`
- GDD says: §5.5 gives \(T_{\mathrm{close}}=(w+d)/v_0\) and \(T_{\mathrm{open}}=T_{\mathrm{close}}/3\), where \(w\) is the wall thickness, \(d\) the spacing between units in a column and \(v_0\) the speed of a single soldier. It then says: "The target values are \(T_{\mathrm{open}}=1\) s and \(T_{\mathrm{close}}=3\) s. Tune \(w\), \(d\), and \(v_0\) together to reach them." §23 states 1 s and 3 s, provisional, and \(v_0=2\) cells per second, settled. The GDD states no value for \(w\) and \(d\). In `params.toml` the closing time has the value 3, the divisor 3 has an entry, and the opening time is derived from the two.
- Options:
  1. The closing time of 3 s is the parameter, and the opening time is the closing time divided by 3. \(w\) and \(d\) are not parameters. Effect: gates close in 3 s and open in 1 s whatever the wall thickness and the unit spacing are.
  2. \(w\) and \(d\) are parameters, and both times are computed from them. Effect: with 2 cells per second, \(w+d\) must be 6 cells to give 3 s; a change of unit spacing or wall thickness changes the gate times.
  3. Both times are separate parameters. Effect: a balance round can change one time without the other, and the ratio of 3 is no longer a rule.
- Recommendation: Option 1. It keeps the relation of §5.5 with the fewest numbers, and it does not tie the gate to a wall thickness that the GDD does not state.
- Decision:

### Q-GEN-016: Which resources does a soldier cost?

- Status: open
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `soldier.melee.cost`, `soldier.ranged.cost`, `soldier.magic.cost`, `worker.production.cost`
- GDD says: §5.6: "A siege brute costs timber on top of the food cost of its soldiers." §11.2: siege brutes "cost timber on top of food (§5.6)". §21 lists "Resource cost and production time of workers and of each soldier type (§11.1)" as open. §11.1, which the row of §23 cites, states no cost and does not mention workers. The GDD names food and does not say whether a soldier costs another resource. The entries have the unit food and no value.
- Options:
  1. A soldier costs food only. Effect: farms alone limit the size of an army; metal and timber go to buildings, gliders and siege brutes.
  2. A soldier costs food and a second resource that depends on its type. Effect: each soldier type needs its own supply, so a player who loses a mine can still produce some types; three more numbers are needed.
- Recommendation: Option 1. It is what §5.6 and §11.2 imply. The amounts stay open until the question of the file `P1-production-combining.md`.
- Decision:

### Q-GEN-017: Does §23 receive a row for the splitting time?

- Status: open
- Asked: 2026-12-08, task PP0-08 (correction)
- Rules: none yet
- Parameters: `unit.split.merge_time_divisor`, `unit.split.time_factor`
- GDD says: §10.8: "Splitting takes half as long as merging the same unit in the field, which equals the time the combining center takes to forge it." §23 states the result in the row "Forging time": "field merge 2×, split 1×". The divisor 2 has no row. `params.toml` has the entry `unit.split.merge_time_divisor` with the value 2 and the origin `PLAN.md` Part 5.4, and derives the split factor from it.
- Options:
  1. The rule is "half the field merge time", as §10.8 writes it. Effect: if a balance round changes the field merge factor from 2 to 3, splitting a 6-soldier unit takes 90 s in place of 60 s.
  2. The rule is "the forging time". Effect: splitting a 6-soldier unit always takes 60 s, whatever the field merge factor is; the split factor becomes an entry with the value 1 and the divisor is removed.
- Recommendation: Option 2. A player can then read the splitting time from the forging time alone, and §23 already states it as 1×.
- Decision:
