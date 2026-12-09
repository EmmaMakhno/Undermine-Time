# `PP1-00a` — Review of the changed design document, part 1: report

Date: 2026-12-09. Reviewed: `GDD.md` as it stands in the working tree, against the owner's answers for TD-01 to TD-05, WA-01, WA-02, WT-01 to WT-06 and UC-01 to UC-08.

## What was read

- `docs/decisions/2026-12-09-form-answers.md`: the 21 items, in full.
- `docs/decisions/2026-12-09-gdd-change-proposal.md`: the summary table, the lists "Answers that remove or replace an existing rule" and "New numbers", and the 21 entries, in full.
- `docs/decisions/2026-12-09-gdd-changes-approved.md` and `docs/decisions/2026-12-09-gdd-changes-applied.md`, in full.
- `GDD.md`: "How to read this document", §1 to §7, §8.1 to §8.3, §8.5 to §8.8, §9, §10.1, §10.2, the prose of §10.3, §10.4 to §10.11, §11.1, §11.2, §12, §13.11, §14, §15.2, §16, §17, §18.3 to §18.10, §19.4, §19.7, §21, §22 and §23 in full; §8.4, §19.1 and §20 by a search for the words of the 21 items. The whole document was searched for words of the replaced rules: spoil, 45°, true cube, half a level, swim, base ground level, structure weight, cavity, support failure, critical condition, projectile, heap, 20%, 90%, 110%.
- `spec/questions.md`, `Q-GEN-018` to `Q-GEN-022` only, to see which open points the applying session already recorded.

The conversation and notes of the applying session were not read. The text of the options A, B, C of the form is not in the files listed for this task; for TD-03 ("B. but ...") the report relies on the proposal's statement of what option B says.

Numbers were recomputed with `/tmp/claude-0/s/574049559915/scratchpad/PP1-00a/check.py`. All of these agree with the text: level height 0.618 and 31.7°, cell width 2.27 m, hill speeds 1.236 and 3.236 cells per second, average 89.4%, the test value 22.36 cells of §19.7, ladder times 4.0 s and 7.1 s, 55 units over a ladder, the uphill limit 0.27 cells of §10.2, the breach times 62 s and 54 s, a worker of 9 damage per second losing to a single with 10 hit points left, deposit size 1,280 cubes at −7.

## What decides

Order set by the approval: the owner's own words; then the proposal's text; a "Still unclear" point by its "Recommended" line; a number the proposal chose is provisional.

## Differences

Each difference names the item, the place, what the answer says, what the text says, and a proposed correction. Kinds: wrong, missing, left over, inconsistent, question for the owner.

### 1. TD-01 (also WA-01) — missing

- **Place.** §6.5, "**Support zone and roof.** ... where \(H\) is the structure's height in levels"; §6.6, "A building ... that water covers completely"; §11.2, "Undermining the combining center (§6.5) destroys the whole stack"; §16; §23.
- **Answer.** TD-01: no ground supports a building below "the buildings height number in depth"; the example is "a 2 story building". WA-01: water shuts a building down only "if it covers them completely". Both rules need the height of each building in levels.
- **Text.** The document gives a height in levels to towers, walls and gates only. No section states the height of a city center, barracks, combining center, university, granary, mine, quarry, lumber mill, hospital, market, pump or sluice. §23 has no row for it. The proposal (TD-01, "Follows from it") states that the roof of the stack of combining center and university is the height of both together; the document does not state this.
- **Correction.** Add to §16 a column or a sentence "Each ordinary building has a height in levels (open, §21)"; add to §21 Playtesting values "Height in levels of each ordinary building (§16)"; add to §23 the row "Building heights | — | open | §16"; add to §11.2 "The height of the stack, for the roof of §6.5 and for flooding (§6.6), is the height of the center and the university together."

### 2. TD-01 — question for the owner

- **Place.** §6.5, "A wall segment and a gate each have their own support zone." with "A structure stands while at least one column of its support zone supports it."
- **Answer.** The owner's rule speaks of a building and of towers. It does not speak of walls.
- **Text.** A wall segment has no greatest length (§5.1). Its support zone is its whole length and a ring of 1 cell. By the text, a segment 40 cells long stands while one column anywhere under those 42 × 3 cells is unbroken. A tunnel under one part of a wall therefore never brings any of it down.
- **Two readings and their effect in a match.**
  1. Support is counted for the whole segment, as the text states. Effect: undermining a wall needs a dug layer under its whole length, so long walls are in practice safe from undermining, and dividing a wall into short segments makes it weaker.
  2. Support is counted for each cell of a wall, with the 8 cells around that cell as its ring. Effect: a dug layer under 3 × 3 cells, deeper than the wall is tall, brings down that one cell of wall and opens a breach there. This matches option 1 of `Q-GEN-021`, which counts wall hit points for each cell.
- **Recommended.** Reading 2. §1.2 and §6.5 name walls among the structures that undermining brings down, and reading 1 makes that nearly impossible. The correction is a question in `spec/questions.md`, with the rule written for reading 2 and marked with the question.

### 3. TD-04 — inconsistent

- **Place.** §5.7, rule 3, "The rubble returns the recycling fraction \(q\approx63\%\) of the segment's stone (§8.7); the remaining 37% comes from the player's stock."
- **Answer.** Rubble records stone and metal; a recycle order "returns 63% of its stone and metal"; "rubble can be scavenged".
- **Text.** The same section, three paragraphs earlier, and §6.3 state that rubble records stone and metal and that any player's workers can recycle it. Rule 3 names stone only, and it states the 63% without condition. If an enemy has recycled the rubble, or a dig order has moved it (§6.3: "its record is lost"), the record is gone, and rule 3 still promises 63%.
- **Correction.** "The rubble returns the recycling fraction \(q\approx63\%\) of the stone and metal it still records (§8.7); the rest of the segment's cost comes from the player's stock. Rubble that was recycled or dug away returns nothing."

### 4. TD-04 — inconsistent

- **Place.** §8.7, "A worker ordered to a ruin, rubble, a dismantled building, or a scrapped glider"; §6.5, "Destroyed is a ruin or rubble."; §5.8, "A player who builds a time tower on the ruins of an enemy's time tower"; §15.7, "When a time tower is destroyed, its crystals stay in the ruins."
- **Answer.** A destroyed wall or tower leaves no material of its own: the soil cell changes its look to rubble and holds a record; when mined, "it just switches back to being soil".
- **Text.** §6.3 states this for "a wall, tower or other structure". The document still uses "ruin" and "ruins" as a second thing a destroyed structure leaves, and does not define it. The victory rule depends on it: if the ruins of a time tower are its rubble cubes, a player removes the victory site by recycling or digging that rubble; if they are something else, the document does not say what.
- **Correction.** Define in §5.8: "The ruins of a time tower are the cells it stood on. They stay its ruins whether or not their rubble has been recycled, dug away or built on by its owner." Replace "a ruin, rubble" in §8.7 by "rubble", and "a ruin or rubble" in §6.5 by "rubble". State in §15.7 where the crystals of a destroyed time tower are held (in the record of its rubble cubes, or in the cells). If the applying task cannot settle the definition from the text, it records a question in `spec/questions.md`.

### 5. TD-04 — inconsistent

- **Place.** §5.7, "The segment's cells become rubble (§6.3), which records the segment's stone and metal", against "A destroyed wall segment leaves a breach: an opening one unit wide".
- **Answer.** Rubble lies on the cells where the destroyed wall stood.
- **Text.** A segment has no greatest length (§5.1). If every cell of a destroyed segment becomes rubble, the opening is as wide as the segment, not one unit wide. `Q-GEN-021` asks how many cells a breach opens but does not name this sentence.
- **Correction.** Write the sentence for the recommended option of `Q-GEN-021` and mark it with that question: "The cells of the wall that were destroyed become rubble (§6.3), which records their stone and metal (`Q-GEN-021`)."

### 6. TD-05 — inconsistent

- **Place.** §23, Units, rows "Fall damage | 5% of maximum hit points per level | settled | §10.5" and "Fall without damage | 1 level | provisional | §10.5".
- **Answer and proposal.** A fall of one level does no damage. The proposal's row: "Fall damage | none for 1 level; 5% of maximum hit points per level from 2 levels | provisional | §10.5".
- **Text.** §10.5 states "A unit that falls or jumps 2 levels or more loses 5% ... for each level it falls, the first level included." The first row of §23 states 5% for each level with no limit, so read alone it contradicts §10.5 for a fall of 1 level.
- **Correction.** "Fall damage | 5% of maximum hit points per level, for a fall of 2 levels or more, the first level included | settled | §10.5". The second row stays.

### 7. WA-01 — inconsistent

- **Place.** §7.1, "Water never rises above the water level of its source"; §7.9, "A pump is a building that lifts water from its cell to any higher level."; §16, "Pump | Lifts water to any higher level".
- **Answer.** "water only fills to water level of its source".
- **Text.** §7.1 states the rule with "never". §7.9 states a case in which water rises above its source.
- **Correction.** §7.1: "Water never rises above the water level of its source by flowing: ... Only a pump lifts water higher (§7.9); pumped water then fills only up to the level the pump delivers it to." The same words in the row "Water depth" of §23.

### 8. WA-02 — inconsistent

- **Place.** §3.2, "A surface cell full of water is a channel cell (§7.2)"; §7.2, "A channel is any waterway."; against §7.5, "After draining, the channel becomes temporarily muddy" and the table row "Dry and recovered | ... subject to channel geometry"; §7.8, "A sluice gate is a building on a channel cell" and "A closed sluice ... holds water on its upstream side"; §18.6, "Each channel state has its own look: Filled with water. Drained. Muddy. Recovered."
- **Answer.** "a channel is ... a ditch full of water thats navigable so any squares full of water have the navigable property".
- **Text.** §3.2 and §7.2 define a channel cell by its water. §7.5, §7.8, §15.2 and §18.6 use "channel" for the dug trench also when it holds no water: a drained channel, a dry channel, the dry side of a closed sluice. By the definition these are not channels.
- **Correction.** One sentence in §7.2: "A trench or bed that held water and has drained is called a drained channel; it is not navigable." and in §7.8 "a building on a cell of a channel or of a trench dug for one". The rule itself (every cell full of water is navigable) is stated correctly.

### 9. WT-02 — question for the owner (departure 8 of the applied file)

- **Place.** §5.8, "**Closed rings.** ... A breach (§5.7) opens the ring: until it is repaired, the area is not enclosed, and each city center and time tower in it gives a zone of 5 cells around it only."
- **Answer.** "a hole in the wall means there is no ZOC in the cells between there and the other therefore no ZOC".
- **Text.** The sentence stands in the proposal in the same words, so it is not a departure from the proposal; it is a reading of the owner's words, which the applied file records as such.
- **Two readings and their effect in a match.**
  1. As the text states: a breached ring leaves a zone of 5 cells around each city center and time tower in it. Effect: an attacker who breaches the wall can build inside the ring but not within 5 cells of a city center or time tower; a time tower can be built on the ruins of the defender's time tower only if those ruins lie more than 5 cells from the defender's remaining centers.
  2. Literal: a breached ring has no zone at all until the breach is repaired. Effect: the attacker can build directly beside the defender's city center, and can build a time tower on the ruins of the defender's time tower even beside a standing city center, which eliminates the defender at once. Soldiers of the defender chase only to their sight radius inside their own walls (§10.11), a spy of the defender loses its double damage there (§12.2), and empty buildings inside see nothing (§10.6).
- **Recommended.** Reading 1. It is the rule §5.8 already has for a city center that no wall encloses, and under reading 2 a center inside a breached ring would have less zone than a center with no walls at all. The correction is a question in `spec/questions.md`; the text stays and is marked with the question.

### 10. WT-04 (also WA-01, TD-05, UC-07) — missing

- **Place.** §21, Playtesting values.
- **Answer.** WT-04: "The closing time of 3 s is the number to tune". The applied file states that §21 holds "the playtesting values with every new provisional number".
- **Text.** §21 lists some provisional numbers of the 21 items (support ring, roof, tower sinking damage, state limits, pile slope, shoring, level height, hill speeds, soldier damage, worker damage, spy damage taken). It does not list: gate closing time (§5.5); damage to a building that water covers (50%, §6.6); the fall without damage (1 level, §10.5); wall thickness, tower footprint and gate depth (§5.1); attackers on one wall cell (3 from each side, §5.7); soldier, worker and spy hit points (100) and spy damage (10 per second) (§10.2, §9.1, §12.1).
- **Correction.** Add these to the Playtesting values, each with its section, or change the statement of what §21 lists. The gate closing time is the one the owner named as a number to tune.

### 11. UC-02 — wrong status

- **Place.** §10.2, "\(t_{\mathrm{hit}}\) is the same for every unit and is set in testing (open, §21); the first tests use 1 s"; §23, "Time between hits \(t_{\mathrm{hit}}\) | — | open | §10.2"; §21, "Fight results with hits: every fight table of this document, computed again once \(t_{\mathrm{hit}}\) is set"; §19.7, first test.
- **What decides.** The approval, section 1, rule 4: "A number that the proposal chose and the owner did not give is provisional. Examples: worker damage 9 per second, 1 s between hits, surface deposit size 10 cubes, g = 7.0 levels/s², smallest map 128 cells per side." The proposal's own table called the value open with "1 s proposed for first tests"; the approval, which is later and in the owner's name, names 1 s as a provisional number.
- **Text.** The four other examples of the rule are written as provisional values (§9.1, §8.5, §7.8, §3.2). The time between hits is written as open, and the row of §23 leaves out even the "1 s in the first tests" of the proposal's row.
- **Correction.** §10.2: "\(t_{\mathrm{hit}}=1\) s (provisional), the same for every unit: one hit of 10 damage per attack." §23: "Time between hits \(t_{\mathrm{hit}}\) | 1 s | provisional | §10.2". §21: move the item from open to the provisional playtesting values. `spec/params.toml` follows.
- **Departure 11 of the applied file** (fight tables left as results for an even flow): the departure follows from the answer, because the owner gave no value and the tables cannot be final before testing. Its wording "computed again once \(t_{\mathrm{hit}}\) is set" changes with this correction to "computed again with the provisional \(t_{\mathrm{hit}}\) (task `PP3-50` of `PLAN.md`) and each time it changes".

### 12. UC-04 — missing

- **Place.** §10.5, "**Room on open ground.** Each unit stands on one cell, whatever its size."; §5.7, "One unit stands on one cell (§10.5), so at most 3 units attack one cell of a straight wall from each side".
- **Answer.** Option A: "Each unit stands on one cell, whatever its size; own and allied units pass each other, enemy units block each other". The proposal's summary: "One unit per cell on open ground".
- **Text.** Both sentences state how many cells a unit takes. Neither states how many units a cell holds. A player's own units pass each other, so the text allows two of them to stop on the same cell, and the limit of 3 attackers and 3 workers from each side (§5.7, §9.1) does not follow.
- **Correction.** §10.5: "Each unit stands on one cell, whatever its size, and a cell holds at most one standing unit. A player's own units and its teammates' units pass through each other's cells but do not stop there; ..."

### 13. UC-06 — wrong

- **Place.** §5.6, "When the player orders a selected group that holds two or more balanced brutes to an enemy wall".
- **Answer.** "when selecting a group with multiple siege brutes and you click a wall to attack or go over a screen comes up with list of brutes in the group". The proposal: "a selected group that holds two or more brutes".
- **Text.** The panel appears only for two or more balanced brutes. A group of one balanced brute and one or more other siege brutes gets no panel. The applied file does not list this as a departure.
- **Correction.** "When the player orders a selected group that holds two or more siege brutes to an enemy wall, ... a panel lists the group's brutes and the player sets the mode of each balanced brute; the others are listed in breach mode."

### 14. UC-06 — inconsistent

- **Place.** §5.6, "takes ladder mode on an order to cross the wall and breach mode on an order to attack it"; §18.10, the list of orders.
- **Answer.** "you click a wall to attack or go over".
- **Text.** §18.10 lists "attack, a unit or a structure" and "set a brute's ladder mode or breach mode". It lists no order to cross a wall, and no section states which order counts as one.
- **Correction.** Add to §5.6: "An order to cross the wall is a move order whose target is the wall segment or lies behind it." or add "cross a wall (§5.6)" to §18.10. §18.10 belongs to item UI-01, which another part of this review covers; the correction is made once.

### 15. UC-07 — question for the owner (departure 12 of the applied file)

- **Place.** §9.1, "Its damage is the highest at which a worker still loses a one-on-one fight to every soldier unit"; §12.1, "A spy attacks only spies, at 10 damage per second"; §10.11, "A spy attacks only spies (§12.1)."
- **Answer.** "workers have 100 hp and whatever the highest attack amount is that makes them lose to every other unit 1v1".
- **Text.** "every other unit" is written "every soldier unit", and a spy cannot attack a worker. By the text a worker ordered to attack a spy deals it 4.5 damage per second and kills it in 22 s without being hit back, so a worker beats a spy one-on-one. The proposal put this to the owner as unclear point 1 of UC-07 and recommended the text as written.
- **Two readings and their effect in a match.**
  1. As the text states: spies attack only spies; "every other unit" means every soldier unit. Effect: a discovered spy cannot defend itself against workers; a player's workers can kill it. A spy never kills workers.
  2. Literal: a worker loses one-on-one to a spy too, so a spy can attack workers and deals a worker more than 4.5 damage per second. Effect: a spy in an enemy base can kill single workers; each attack shows it as a spy for 30 s (§12.2, Seen acting).
- **Recommended.** Reading 1, as the approval decides for a "Still unclear" point; the question is recorded so that the owner sees that workers beat spies under it.

### 16. UC-07 — question for the owner

- **Place.** §12.1, "A spy has 100 hit points and takes 50% of the damage of every attack except attacks by spies"; §23, "Spy damage taken | 50% of every attack except attacks by spies".
- **Answer.** "spies have 100 hp but 50% resistance to everything except other spies".
- **Text.** The text follows the proposal and limits the 50% to attacks. Damage that is not an attack keeps its full amount: flooding (10 hit points per second, §7.6), falls (5% per level, §10.5), and the charge of a spy (§12.4), which is "by spies" in either reading.
- **Two readings and their effect in a match.**
  1. Attacks only, as the text states. Effect: a spy in a flooded tunnel dies 17 s after the water reaches it, like a single.
  2. All damage except from spies. Effect: the same spy dies after 27 s, and a fall costs it 2.5% per level.
- **Recommended.** Reading 2, because the owner wrote "everything" and the approval puts the owner's words before the proposal. Text for it: "takes 50% of all damage, from attacks, flooding and falls alike, except damage dealt by spies (provisional)". The effect is small in either reading.

### 17. UC-08 — missing

- **Place.** §23, Values defined elsewhere, "Worker and soldier cost and production time | — | open | §11.1".
- **Answer.** "workers cost food only and so does the single unit". The proposal: the row "becomes 'Worker and soldier cost (food) and production time'".
- **Text.** §11.1 and §21 state food only. The row of §23 does not name the resource.
- **Correction.** "Worker and soldier cost (food only) and production time | — | open | §11.1".

## The departures of the applied file that concern these items

| Departure | Item | Does it follow from the owner's words? |
|---|---|---|
| 1. A sunk tower is destroyed when its top ends below the ground, not "at or below" | TD-01 | Yes. The owner wrote "top being below grade". |
| 2. The example of the 7-level tower replaced by "a structure so tall that its roof reaches level −7" | TD-01 | Yes. It states the recommended reading of unclear point 2 without a count of cubes; the owner's words do not concern it. |
| 3. "Structural support" and "or channel" removed from what §3.2 stores | TD-01, WA-02 | Yes. Both follow from the new rules of §6.5 and §7.2. |
| 4. "Every soil surface obeys the pile rule" in §6.3 | TD-05 | Yes. It is the recommended reading of unclear point 5, which the approval decides. |
| 5. A unit jumps only from a wall top; a fall of 2 levels or more counts the first level | TD-05 | Yes. It is the recommended reading of unclear point 4. |
| 6. Fractions of inflow counted up; flooded farm cell; water speed in flooded cells; swimming speed removed | WA-01, WA-02 | Yes. These are the recommended readings. No swimming speed is left in §21 or §23. |
| 7. "Attacking from a touching cell" in §5.7 | WT-06 | Yes. The owner wrote "3 units can attack a single wall square"; the recommended reading of unclear point 1 states it. |
| 8. 5-cell zone around each center in a breached ring | WT-02 | A reading of one of two possible ways. Difference 9. |
| 11. Fight tables left as results for an even flow | UC-02 | Yes, with the change of wording in difference 11. |
| 12. A spy attacks only spies at 10 per second; a worker attacks at 5 cells and only when ordered | UC-07 | The first half is a reading of one of two possible ways. Difference 15. The second half follows from the recommended reading of unclear point 2 and from EC-04. |
| 16. §6.5 countermeasures reworded | TD-01 | Yes. "Backfilling ... makes a broken column solid again" follows from the support column rule. |

A departure the applied file does not list: difference 13 (UC-06, "balanced").

## Points checked and found without a difference

- TD-02: §5.4 and §5.7 state that a destroyed or sunk tower does not weaken the joined segments; the item of §21 is gone.
- TD-03: §6.5 and §18.7 state that the state is shown only, follows hit points, and that lost support shows nothing; §18.8 does not count undermining as an attack; no sentence gives a state an effect on what a structure does.
- WT-01: §4.4, §13.11, §12.2 and §23 agree; the top unit does not count (recommended reading).
- WT-03: §5.1 and three rows of §23 agree with option A.
- WT-05: §5.3 and §23 count depth from the surface the wall is built on and price it with \(\beta\).
- WT-06: §9.1 and §5.7 agree with the answer; the repair time for one worker is in §23.
- UC-01: §10.2, §5.7 rule 1 and §23 agree.
- UC-03: §10.11 and §4.5 agree with the answer and the two recommended readings.
- UC-05: §4.1, §4.3, §10.6, §14.2, §22 and §23 agree; "map's base ground level" is gone.
- No use of "spoil" is left in the document. No sentence still gives hill speeds of 90% and 110%; the two values now stand only for ladders (§5.6, §23). No sentence still gives 20% for flooding or a cube as wide as it is tall.

## Table of items

| Item | Differences | Numbers |
|---|---|---|
| TD-01 | 2 | 1, 2 |
| TD-02 | 0, no difference | |
| TD-03 | 0, no difference | |
| TD-04 | 3 | 3, 4, 5 |
| TD-05 | 1 | 6 |
| WA-01 | 1 | 7 |
| WA-02 | 1 | 8 |
| WT-01 | 0, no difference | |
| WT-02 | 1 | 9 |
| WT-03 | 0, no difference | |
| WT-04 | 1 | 10 |
| WT-05 | 0, no difference | |
| WT-06 | 0, no difference | |
| UC-01 | 0, no difference | |
| UC-02 | 1 | 11 |
| UC-03 | 0, no difference | |
| UC-04 | 1 | 12 |
| UC-05 | 0, no difference | |
| UC-06 | 2 | 13, 14 |
| UC-07 | 2 | 15, 16 |
| UC-08 | 1 | 17 |
| **Total** | **17** | |

By kind: wrong 2 (11, 13); missing 4 (1, 10, 12, 17); inconsistent 7 (3, 4, 5, 6, 7, 8, 14); left over 0; question for the owner 4 (2, 9, 15, 16).

Nothing was corrected. `PP1-00d` corrects. The four questions for the owner are not yet in `spec/questions.md`, because this task writes only its report; `PP1-00d` records them.
