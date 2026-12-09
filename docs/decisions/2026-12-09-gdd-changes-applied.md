# What was changed in the design document on 2026-12-09

This file records how the owner's 67 answers (`2026-12-09-form-answers.md`) were applied to `GDD.md`, `spec/params.toml`, `spec/glossary.md` and `spec/questions.md`. The owner approved the changes in `2026-12-09-gdd-changes-approved.md`: every change of the proposal (`2026-12-09-gdd-change-proposal.md`) is approved, every point the proposal marked "Still unclear" is decided by its "Recommended" line, the owner's own words override the proposal, and every number the proposal chose is provisional.

The codes in brackets are the items of the answers file.

## 1. Changes to `GDD.md`, section by section

No section number changed. Four sections are new: §9.4, §10.11, §14.5, §18.10. One section was replaced under its number: §15.4. One title changed with the words of its section: §6.3 "Material conservation and piles", §6.4 "Piles and terrain interaction", §9.3 "Population loss and the population cap", §10.3 "Unit merging and mixed duals", §15.4 "Rewind requests".

| Section | What changed | Items |
|---|---|---|
| How to read this document | Rows for movement in flooded cells and gliders; new rows "Units without orders, and orders" and "Teams" | WA-02, GL-01, EC-04, UC-03, UI-01, MS-01 |
| §1.1, §1.2, §2.1, §2.3 | No counter to a rewind; each player may rewind at most 10 minutes per match; "dug soil" for "spoil" | TR-02, TD-04 |
| §2.5, §6.4, §13.8, §15.2 | "every player" for "both players" | MS-01 |
| §3.2 | Level height 1/φ ≈ 0.618 of a cell's width; smallest map 128 cells on each side; new paragraph "Map generation" (symmetric and balanced maps, identical resources and water in every share, the map made again from its number); no material "spoil"; rubble record; water full or dry; structural support and channel are not stored | TD-05, MS-07, TD-04, SW-14, WA-01, WA-02, TD-01 |
| §4.1, §4.3 | Tower range and sight count the height of the tower's top above the ground of the target, never below 0 | UC-05 |
| §4.4 | "Room inside": a tower holds in its lower levels as many soldiers and workers as its housing, H + 1 | WT-01 |
| §4.5 | The unit in the top position picks targets by §10.11 | UC-03 |
| §5.1 | Wall 1 cell thick, no gaps at corners, no greatest length; tower on 2 × 2 cells; gate 1 cell deep; teammates pass each other on wall tops | WT-03, MS-01 |
| §5.3 | Depth counted from the surface the wall is built on; depth cost β·C(e^(D/a) − 1); an underground wall counts as solid in its columns | WT-05, TD-01 |
| §5.4 | A destroyed or sunk tower does not weaken the segments joined to it | TD-02 |
| §5.5 | "zone of control" for "territory"; closing time 3 s is the number that testing changes, opening time a third of it; w and d removed; the ducking formula is the rule | SW-19, WT-04, SW-03 |
| §5.6 | Cost: the cost of merging, plus timber for the ladder; ladder mode and breach mode with a panel and a default; ladder climbing speed 90% and 110% as its own provisional values | UC-08, UC-06, SW-01 |
| §5.7 | Six ways to damage a structure; sluice hit points stated in §7.8; "Attacking from a touching cell"; rubble; repair time divides by the number of workers and uses up the rubble's record; wall hit points change in proportion to soldier damage | SW-15, SW-05, WT-06, TD-04, UC-01 |
| §5.8 | "Closed rings"; victory with a breached ring and with teams; "Players without a time tower"; "Countdown" of 5 minutes; "Teams"; "Start" by glider with 3 workers and a first city center at no cost; "Surrender, pauses, messages"; four match speeds; eliminated players' units and buildings | WT-02, MS-01, MS-03, MS-02, MS-09, MS-06, MS-05 |
| §6.1, §6.2 | Tunnel cost includes 1 timber per cube; "Excavation" defined; only soil is dug; "One load per trip"; "Shoring"; the human chain removed | TD-05, SW-18, TD-04, EC-03, SW-10 |
| §6.3, §6.4 | No material for dug soil; rubble as a soil cube with a record; piles checked against 8 neighbours, 1 level along the grid and 2 on the diagonal; "Every soil surface obeys the pile rule"; pile sites | TD-04, TD-05 |
| §6.5 | Support zone, roof, support column; collapse when the last supporting column breaks; what falls; towers sink and lose 1/7 of their hit points per level; structural states are shown only and follow hit points; lost support shows nothing | TD-01, TD-03 |
| §6.6 | A building that water covers completely loses 50% once per flooding, underground or on the surface | WA-01 |
| §7.1 to §7.7 | Water in whole levels, never above its source; a channel is any waterway; every cell full of water doubles speed; trade carriers are the only wagons and boats; mud for every drained water cell; movement at water speed in flooded cells; no swimming speed | WA-01, WA-02, EC-05 |
| §7.8 | g = 7.0 levels per second squared; C_d provisional; sluice hit points open here | SW-06, SW-02, SW-05 |
| §8.1 | First city center at no cost; crystals go to the nearest time tower | MS-02, MS-04 |
| §8.2, §8.3 | Depleted land defined; farm of 3 × 3 cells with one worker at any distance; permaculture and slash and burn both restore land; irrigated fields and improved seed | SW-23, EC-02, SW-13, EC-01 |
| §8.5, §8.6 | A deposit is a group of cubes, one load each; S_0 = 10 cubes; faster mining and prospecting | EC-03, SW-04, EC-01 |
| §8.7, §8.8 | Recycling rubble leaves the soil; trade carriers; breaking a deal | TD-04, EC-05 |
| §9.1, §9.2 | Any number of workers on one structure; worker hit points and damage; spies count toward population; population target of about 300 per player | WT-06, UC-07, SP-02, MS-08 |
| §9.4 (new) | Workers without orders, priorities, the switch order, idle time after construction | EC-04 |
| §10.1, §10.2 | Soldier, unit and hit points defined; 100 hit points and 10 damage per second for every soldier; hits and t_hit; the fight results of the document are stated for an even flow of damage; hill speeds 61.8% and 161.8% | SW-21, UC-01, UC-02, TD-05 |
| §10.3, §10.4 | Attack round defined; garrison and housed units | UC-02, SW-20 |
| §10.5 | Cliff of 2 levels or more; hill speed factors 1/φ and φ; one unit per cell, teammates pass; falling: 1 level free, 5% per level from 2 levels | TD-05, UC-04 |
| §10.6 | Teammates share sight; sight height relative to the ground looked at; underground observers; the starting glider | MS-01, UC-05, MS-02 |
| §10.8 | Splitting takes a quarter of the field merging time; field merging costs the same as merging at the center | SW-12, UC-08 |
| §10.10 | Several time towers | MS-04 |
| §10.11 (new) | Soldier behaviour without orders: target choice, chasing, hold position, attack-move | UC-03 |
| §11.1 to §11.3 | Workers and singles cost food only; cost of merging; new research items; the combining center is researched first | UC-08, EC-01 |
| §12.1, §12.2 | Spy cost, population, hit points and fighting; "Seen acting" for 30 s; "Solids" | SP-02, UC-07, SP-01, SW-24 |
| §12.4 | A blast block; its material lands as soil | TD-04, TD-01 |
| §13.3, §13.6, §13.11 | Glider speed 4 cells per second; glider cost provisional; the starting glider; room inside a tower | GL-01, SW-11, MS-02, WT-01 |
| §14.2, §14.3, §14.5 (new) | Tower range counted toward the ground below the glider; a hit turns a glider and does no damage | UC-05, GL-02 |
| §15.2, §15.4 | Recorded state for the new rules; rewind requests with no pause and no counter; allowance of 600 s kept in the ledger | TR-02, SW-16 |
| §15.5, §15.7, §15.8 | Lodes below outcroppings, no regrowth; several time towers; spy-held crystals as an exception; the match clock stops in pauses | TR-01, MS-04, SW-17, MS-09 |
| §16, §17 | Farm, granary, market, city center and university rows; pile sites; trade carriers; towers turn gliders | EC-02, EC-05, TD-04, GL-02 |
| §18.4, §18.5, §18.7, §18.9 | Rubble; several levels at once; F1 to F8 for control groups; effects show only what sight reaches; ghost shows shoring timber and the pile | TD-04, UI-02, TD-03, TD-05 |
| §18.10 (new) | The list of orders | UI-01 |
| §19.1, §19.2, §19.4, §19.5, §19.7 | Lists of server systems; "godot-rust" only; soil slides per tick; snapshots every 10 s kept for 10 minutes; ledger holds rewind seconds used; three tests changed or added | SW-22, TD-05, TR-02, SW-12, TD-01 |
| §20 | A sentence that `PLAN.md` holds the plan in force; the phase lists follow the new rules | all |
| §21 | Rewritten: seven design decisions, the playtesting values with every new provisional number, two technical decisions, four technical values | all |
| §22 | Dug soil, gliders turned off course, the rewind allowance, the start by glider | TD-04, GL-02, TR-02, MS-02 |
| §23 | Rewritten row by row; see section 3 | all |
| Whole document | The glossary's chosen word for each of the 35 groups | SW-22 |

## 2. Where the applied text departs from the proposal

Each line states what the proposal wrote, what `GDD.md` now states, and why.

1. **TD-01, when a sunk tower is destroyed.** The proposal: when its top ends "at or below" the surrounding ground. Applied: when its top ends below it. The owner wrote "top being below grade".
2. **TD-01, example.** The proposal's example of a 7-level tower on level 0 is replaced by "a structure so tall that its roof reaches level −7 has no ground below its roof and cannot be undermined". The count of cubes per column belongs to the specification.
3. **TD-01, §3.2.** "Structural support" is removed from the list of what is stored for each cube, and "or channel" from the occupancy. Both now follow from other stored state. The proposal did not list these two lines.
4. **TD-05, point 5 of its unclear points.** Written as the new paragraph "Every soil surface obeys the pile rule" in §6.3, with its consequence for open trenches. The proposal had the rule only as a recommendation.
5. **TD-05, point 4.** §10.5 states that a unit jumps only from a wall top and never down a cliff, and that a fall of 2 levels or more counts the first level too.
6. **WA-01, WA-02.** The recommended readings are written in: fractions of a cube of inflow are counted up until a whole cube moves; a flooded farm cell produces nothing and loses no fertility; a unit in a flooded cell moves at water speed; the swimming speed is removed from §21 and §23.
7. **WT-06.** New paragraph "Attacking from a touching cell" in §5.7. The proposal had the rule only under "Still unclear".
8. **WT-02.** In a breached ring each city center and time tower keeps a zone of 5 cells around it. The owner wrote "no ZOC" for the ground between the hole and the walls; the 5 cells around each center are the rule that §5.8 already had for unwalled centers. This is a reading of the answer, recorded here so that the owner can correct it.
9. **SW-10.** The human chain is removed, as the proposal recommended, because a chain with no time lost in passing moves no more loads than the same workers carrying. §21 states when it is considered again. The sentence on the carrying rate N/L stays in §6.2.
10. **MS-07.** Added from the text of the chosen option: the generator makes the same map again from its number. Smallest map: 128 cells on each side.
11. **UC-02.** The fight tables of §5.7, §10.3, §10.7, §10.8, §10.10 and `docs/matchups.html` are left as results for an even flow of damage, and §10.2 says so. They are computed again when t_hit is set. `PLAN.md` holds the task.
12. **UC-07.** A spy attacks only spies, at 10 damage per second before the zone factor; a worker attacks at a single's range of 5 cells and only when ordered to.
13. **MS-03.** The countdown runs only while the player has neither a city center nor a time tower.
14. **MS-05.** "take over" in the proposed text is written "convert" (SW-22).
15. **EC-01.** The order of research is written as "The combining center is researched first: every other building type needs it researched before."
16. **§6.5, countermeasures; §15.4, consequence; §8.1.** Sentences reworded to fit the new rules; no rule added.
17. **SW-22.** "single soldier" is written "single" everywhere. "defeats" stays as the verb for one unit type beating another; only "defeated player" became "eliminated". "base production building" stays once in §11.1, where it defines the barracks. "cancel" stays in §15.4 and §18.9 in its ordinary sense.
18. **§10.11.** The section was first inserted before the last two paragraphs of §10.10 and was moved behind them in the next commit.

## 3. §23 and `spec/params.toml`

§23 was rewritten so that every number of the new rules has a row, and `spec/params.toml` follows it: 214 entries, of which 141 have a value, 59 have none yet and 14 are results of a formula.

- **Rows removed:** Human chain; Swimming speed; Rewind pause; Soldier hit points and damage, reference values; Fall damage, every fall; Gate opening and closing time; Movement in a filled channel; Flooded underground building; Permaculture timber; Cubes a worker carries; Tower, gate, sluice, and building hit points.
- **Rows added or renamed:** Level height; Smallest map; Players in a match; Soil slides per tick; Server speed requirement; Wall thickness; Tower footprint; Gate depth; Gate closing time; Gate opening time; Attackers on one cell of a straight wall; Undermining support zone; Roof thickness; Tower sinking damage; Structural states; Load a worker carries; Size of a load; Shoring; Flooded building; Water depth; Movement in water; Gravitational acceleration; Farm; Yield of a standard farm; Permaculture timber interval; Permaculture timber amount; Agricultural research effects; Tree growth curve exponent; Mining research effects; Price factor after a destroyed trade carrier; Trade carrier hit points, speed and capacity; Population target; Blocked job retry; Switch order look-back; Idle time after construction; Soldier hit points and damage; Time between hits; Hill speed; Fall damage; Fall without damage; Splitting time; Worker hit points; Worker damage; Spy hit points; Spy damage taken; Spy damage; Spy seen acting; Glider speed; Starting units; Starting glider altitude; Elimination countdown; Match speeds; Player pauses; Control groups; Several-level view hold time; Rewind allowance; Cost of merging; Research item cost and duration; Tower, gate, and building hit points; Sluice hit points.
- **Entries renamed:** `soldier.reference.hit_points` and `soldier.reference.damage_rate` are now `soldier.base.hit_points` and `soldier.base.damage_rate`; `unit.move.channel_factor` is `unit.move.water_factor`; `building.underground.flood_damage_percent` is `building.flood.damage_percent`.
- **Entries removed:** `worker.chain.workers_per_cell`, `worker.chain.pass_time`, `unit.swim.speed`, `unit.split.time_factor`, `rewind.counter.cost_rate`, `rewind.pause.time_max`, `snapshot.old.interval`.
- **Hill speed.** `unit.move.uphill_percent` and `unit.move.downhill_percent` hold the values 61.8 and 161.8, the rounded results that §23 states, and cite the formula with φ. The simulation uses fixed-point numbers, so it needs a stated number; how many decimal places the simulation uses is a matter for the specification file of movement.
- **Units.** Three units were added to the list of the tool and to `spec/README.md` 5.4: `players`, `slides per tick`, `levels per second squared`. `spec/README.md` 5.1 now states that φ, like e and pi, is not a parameter.
- **Tests.** No check was removed or weakened. Two tests of `tools/spec-index/tests/params_gdd23.rs` quote cells of §23 and now quote the new cells: test 1 (gate times exchanged) and test 2 (uphill and downhill exchanged). Each still proves that the exchanged values fail.

## 4. `spec/questions.md` and `spec/glossary.md`

- `Q-GEN-001` to `Q-GEN-017` are answered, each with the item that settled it.
- `Q-GEN-018` to `Q-GEN-022` are new and open: when the first hit of an attack lands; whether a player with two time towers is eliminated when it loses one; what becomes rubble on a surface that is not soil; whether wall hit points are counted for each cell or for a whole segment; how two players agree a trade deal. Each is a question about a game rule. The session that writes the specification file each one concerns puts it to the owner in a form.
- `spec/glossary.md`: 59 entries removed, 71 added, about 110 changed; 545 entries. The tables of words, short forms, undefined terms and symbols are corrected, and the ten disagreements are recorded as settled. The correction has not been reviewed; task `PP1-00` reviews it.

## 5. Defaults that the session took

These points have no effect in play. The session took the option below and records it here, as `CLAUDE.md` requires for a point that is not a game rule.

1. **`Q-GEN-011`.** §23 receives the row "Server speed requirement, 20 times real time, with no rendering, settled, §19.4", and `spec/params.toml` the entry `sim.server.speed_factor`. The row restates a sentence of §19.4, and a test needs the number.
2. **§20.** One sentence states that `PLAN.md` holds the plan in force. The phase lists of §20 are kept and follow the new rules.
3. **Glossary counts.** The counts of how often the GDD writes a short form were taken on 2026-12-08 and were not taken again; the glossary says so.
