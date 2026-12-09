# `PP1-00b` — Review of the changed design document, part 2: report

Reviewed: `GDD.md` at commit `9b9b306` (3,113 lines), against `docs/decisions/2026-12-09-form-answers.md` (the answers), `docs/decisions/2026-12-09-gdd-change-proposal.md` (the proposal), `docs/decisions/2026-12-09-gdd-changes-approved.md` (the approval) and `docs/decisions/2026-12-09-gdd-changes-applied.md` (the record of the applying session).

Scope: the 46 items EC-01 to EC-05, SP-01, SP-02, GL-01, GL-02, TR-01, TR-02, MS-01 to MS-09, UI-01, UI-02, SW-01 to SW-24, and the four checks of the whole document.

Order of authority used, from the approval: the owner's words; then the proposal; a "Still unclear" point is decided by its "Recommended" line; a number the proposal chose is provisional.

Marks: **wrong**, **missing**, **left over** (a remnant of a replaced rule or word), **inconsistent**, **question for the owner**. Line numbers are those of `GDD.md` at the commit named above.

Result: 29 differences: 23 in 15 of the items, 6 in the checks of the whole document. 31 of the 46 items have no difference. Nothing was corrected; `PP1-00d` corrects.

---

## Part 1. The items

### EC-01 Research items and order of research

Checked: §8.3, §8.6, §11.3 (Production research, Order of research, last sentence), §18.5 (Geology), §21, §23 (two rows). Departure 15 ("The combining center is researched first: every other building type needs it researched before") states the same rule as the proposal's sentence.

No difference in the item. The entry of §21 on cost and duration of research items is reported under check 1 (difference 22, part a).

### EC-02 Farm size, worker, distance to a granary

Checked: §8.2 (Farm size), §8.3, §16 (Farm, Granary), §21, §23 (Farm, \(Y_{\max}\)).

No difference.

### EC-03 Deposits as groups of cubes; one load per trip

Checked: §6.2 (One load per trip), §8.1 (Drop-off), §8.5 (Deposit size), §8.7, §21, §23.

**1. Left over.** EC-03. §3.2, list "Each cell holds, for each level", line 171: "Deposit size, for resource materials (§8.5)."
- The answer: a deposit is a group of cubes, and every mined cube yields the same fixed load.
- The text: §3.2 still stores a "deposit size" for each cube. Under the old rule a cube held an amount of its resource. Under the new rule a cube of a resource material yields exactly one load, so a cube has no size of its own to store. §18.9, line 2484, has the same remnant: "the workers mine them and the cubes go to storage"; a mined cube yields one load, and the load goes to storage.
- Correction: delete the line of §3.2, or replace it by "Which deposit the cube belongs to, for resource materials (§8.5)" if the specification needs the deposit as a group. In §18.9 write "and their loads go to storage".

### EC-04 What workers do on their own

Checked: new §9.4, §9.1 (last sentence), §18.10, §20 Phase 6, §21, §23 (three rows). The recommended reading of the one unclear point (the switch is an order of the player; the worker sent is an idle one, otherwise the one that delivered the least in the last 60 s) is written in.

**2. Inconsistent.** EC-04. §9.4, first bullet, line 1253: "Jobs are done in the order they were queued (§18.9). An idle worker takes the nearest open job."
- The answer: option A, plus a switch order for the least productive worker, plus an idle time after construction before a worker takes work "from priority list".
- The text: §9.4 gives an idle worker three rules and does not say which one applies. (a) Jobs are done in the order they were queued. (b) An idle worker takes the nearest open job; the nearest job is not always the first one queued. (c) After construction, a worker waits idle and then "takes work from the priority list". The switch order sends "an idle one if there is any", but by (b) a worker with an open job in reach is never idle. The word "idle" is not defined. A worker that builds or digs delivers nothing, so it is always the one "that delivered the least in the last 60 s"; the text does not say whether such workers can be sent.
- Correction: state the order of the rules in §9.4. Proposed: a worker with no job takes, first, the earliest queued open job of the kind of work it did last, the nearest worker to a job taking it; when no such job is open and the idle time has passed, the first kind of work in the priority list that has an open job or source. Define "idle" as "has no job and is not walking to one". State that the switch order chooses only among workers that gather or farm. The choice between these readings is a game rule; `PP1-00d` records it in `spec/questions.md` if it cannot be decided from the answer.

### EC-05 Trade carriers; breaking a deal

Checked: §7.3, §8.8 (Trade carriers, Breaking a deal, Shared prices), §15.2, §16 (Market), §17.1, §17.2, §19.1, §20 Phase 10, §21, §23 (two rows). The recommended reading of the unclear point (10 minutes of match clock, buying prices only, only destruction) is written in. The stated reason that §2.2 requires is present.

**3. Inconsistent.** EC-05. §8.8, Trade carriers, line 1190: "a wagon on land and a boat on water, moving at the speeds of §10.5 and §7.3."
- The text: §8.8 states the speed of a carrier (2 cells per second on land, twice that in water). §21, line 2855, and §23, row "Trade carrier hit points, speed and capacity", state the speed as open and cite §8.8. §8.8 does not state that the hit points and the capacity of a carrier are open.
- Correction: in §8.8 add "The hit points and the capacity of a carrier are open (§21)." In §21 and §23 remove "speed" from the open entry, or, if the speed is to be tuned apart from unit speed, mark the speeds of §8.8 "(provisional)" and give §23 the value.

**4. Missing.** EC-05, UI-01. §18.10, line 2490: "attack, a unit or a structure".
- The text: §8.8 states "A carrier can be attacked" and "a carrier is not a unit (§10.1)". A carrier is not a structure either (§5.7). The attack order of §18.10 therefore has no target that fits a carrier, and §10.11 (a soldier without orders attacks "enemy units") never attacks one.
- Correction: in §18.10 write "attack, a unit, a structure or a trade carrier". In §8.8 add "A carrier is attacked only on an attack order; soldiers without orders do not attack it (§10.11)", or the opposite rule, as `PP1-00d` decides from the answer.

**5. Question for the owner.** EC-05. §8.8, Breaking a deal, line 1192: "A player who destroys the other side's carrier during an agreed trade pays …".
- The owner's words: the price falls "for the side who's wagon was attacked during agreed trade" and rises "for the one who killed the trade wagons".
- The text: both factors apply only when a party to the deal destroys the other party's carrier. A third player who destroys a carrier sets no factor for anyone.
- Reading 1 (the text): only a party to the deal can break it. In a match, a third player can raid carriers at no price penalty, and the raided player gets no better prices.
- Reading 2 (the owner's words taken literally): whoever destroys a carrier pays 1.5 times, and the owner of the carrier pays half. In a match, raiding any carrier costs the raider 10 minutes of higher prices.
- Recommended: reading 1, because the owner calls the act a "defector strategy", and only a party to a deal can defect. `PP1-00d` records the question.

### SP-01 Further ways to discover a spy

Checked: §12.2 (Detection mode, Seen acting, Enemy control), §20 Phase 10, §21, §23.

No difference.

### SP-02 Spies and the population cap; spy cost

Checked: §9.2 (Population count), §12.1, §12.2 (Crystal link), reading guide (Population). The recommended reading (the enemy's count leaves the spy out; the spy counts toward its owner's cap) is written in.

**6. Inconsistent.** SP-02. §4.4, line 298: "Population counts one per soldier and one per worker (§9.2)."; §9.3, line 1247: "Recruitment of workers and soldiers stops until population is back under the cap."
- The answer: each spy counts 1 toward the population cap.
- The text: §9.2 and §12.1 state it. §4.4 and §9.3 still name soldiers and workers only, so by §9.3 a player over its cap can still recruit a spy.
- Correction: §4.4 "Population counts one per soldier, one per worker and one per spy (§9.2)." §9.3 "Recruitment of workers, soldiers and spies stops …".

### GL-01 Glider speed

Checked: §13.3, §13.2 (duration \(T\)), §21, §23. 200 cells / 4 cells per second = 50 s is correct.

No difference.

### GL-02 Effect of a tower's hit on a glider

Checked: new §14.5, §14.2, §14.3, §17.4, §20 Phase 9, §21 (two entries), §22. The recommended reading (heading most directly away from the tower; 90° clockwise if that is the present heading; the forced turn costs no level) is written in, and the rule is marked provisional. The owner's note on a later research item is recorded in §21. Search for a glider being damaged, destroyed or shot down by fire: none found.

No difference.

### TR-01 Sources of time crystals

Checked: §15.5, §8.1 (wild sources), §8.5, §21.

**7. Question for the owner.** TR-01. §15.5, line 2133: "Every time crystal outcropping sits on top of an underground lode …".
- The owner's words: "all outcroppings are attached to underground lode that gets bigger with each deeper level but the total level of time crystals is fixed".
- The text: only time crystal outcroppings sit on a lode. Stone outcroppings and metal outcroppings (§8.1) do not.
- Reading 1 (the text and the proposal): "all outcroppings" means all time crystal outcroppings, because the question was about time crystals. In a match, a stone or metal outcropping tells a player nothing about the ground below it.
- Reading 2: every outcropping, of stone and metal too, sits on a lode of its material. In a match, each outcropping shows where to dig for a deep deposit of that material, and less scouting by tunnel is needed.
- Recommended: reading 1. `PP1-00d` records the question.

### TR-02 No counter to a rewind; allowance of 10 minutes

Checked: §1.1, §1.2, §2.1, §2.3, §15.4 (all paragraphs), §15.7, §15.8, §19.4, §19.5, §19.7, §20 Phase 11, §21, §22, §23 (Rewind cost, Rewind allowance, Snapshots; the row "Rewind pause" is gone). The recommended reading (no waiting pause) is written in. Search for "counter", "cancel", "contest", "pause" in the sense of the removed rule: none left.

No difference.

### MS-01 Teams

Checked: §2.5, §5.1 (Wall-top traffic), §5.8 (Teams, Victory), §6.4, §10.5, §10.6, §13.8, §15.2, reading guide (Teams). "Both players": none left.

**8. Missing.** MS-01. §5.8, Teams, line 639: "Match setup can put players in teams."
- The answer: teammates share sight, cannot harm each other, pass each other, and win together; each keeps its own zone, economy and crystals.
- The text: the document writes "enemy" in most of its rules and never states that a teammate is not an enemy. Rules that need the statement: §5.8 "the ground where that player can build and no enemy can build" (may a teammate build in a teammate's zone?); §5.5 "An open gate lets any unit pass" and a closed gate blocks every unit (a teammate's unit at a closed gate); §10.11 "attacks enemy units"; §10.7 "counts the enemy units"; §12 (spies in "an enemy's zone").
- Correction: add to §5.8, Teams: "An enemy of a player is every player who is not on its team. A teammate is not an enemy: it cannot build in a teammate's zone of control, and it cannot open or close a teammate's gate." The two parts after the colon are game rules that the answer does not decide ("each keeps its own zone" supports the first); `PP1-00d` records them as a question if it does not write them.

The reference from §5.8 Teams to §5.7 is reported under check 3 (difference 26).

### MS-02 Start with 3 workers on one glider

Checked: §5.8 (Start), §8.1, §10.6 (Map states), §13.6, §20 Phase 2, §21, §22, §23. The three recommended readings (first city center at no cost; one entry point per player; the glider stays as a glider built for 3 soldiers) are written in.

**9. Inconsistent.** MS-02. §5.8, Start, line 641: "The map sets one entry point per player on its edge, equally far from the other players' entry points".
- The text: with 2 to 8 players (§5.8), more than three points on the edge of a rectangle cannot each be equally far from all the others. The sentence can hold only for 2 or 3 players.
- Correction: "The map sets one entry point per player on its edge. Each entry point is as far from its nearest neighbour as every other entry point is from its nearest neighbour."

**10. Inconsistent.** MS-02. §13.1, line 1824: "A glider must be launched from the top of a tower. Units cannot launch gliders from arbitrary ground locations."
- The answer: the starting glider flies in from off the map at +14.
- The text: §13.6 names the starting glider as an exception to "one unit per glider". §13.1 does not name it as an exception to the launch from a tower, and §13.2 and §13.4 define altitude only from a launch tower's top (\(Z_{\mathrm{launch}}\)).
- Correction: §13.1 "The starting glider of §5.8 is the one exception: it enters from outside the map." §13.2 or §5.8: "The starting glider flies its first segment at altitude +14 and then descends by the rule of §13.2."

The status of the number 3 is reported under check 2 (difference 24, part a).

### MS-03 Elimination of a player without a time tower; countdown

Checked: §5.8 (Players without a time tower, Countdown, Capture, Victory conditions), §15.2, §21, §23. Departure 13 (the countdown runs only while the player has neither a city center nor a time tower) is the recommended reading of the unclear point and agrees with the owner's words, which answer a question about a player who has no time tower.

**11. Question for the owner.** MS-03, MS-02. §5.8, Countdown, line 635: "When a player has no city center and no time tower, a countdown of 5 minutes starts".
- The owner's words: "if the player destroys all their city centers it starts a countdown".
- The text: at the start of a match every player has no city center and no time tower (§5.8, Start), so by the sentence as written the countdown starts for every player at the start.
- Reading 1 (the text as written): the countdown runs from the start. In a match, a player who has not completed its first city center after 5 minutes of game time is eliminated; the flight of the starting glider and the building time must fit into 5 minutes.
- Reading 2 (the owner's words): the countdown starts only when a player loses its last city center. In a match, a player may fly and search without limit; a player who never builds a city center is never eliminated by the countdown, only by annihilation.
- Recommended: the countdown starts when a player loses its last city center, and also when its starting glider has landed. This keeps the purpose the owner states ("they can't stalemate the game") and puts no time limit on the first flight. `PP1-00d` records the question and writes the recommended rule.

**12. Inconsistent.** MS-03. §5.8, Victory conditions, line 647: "**Standard** is the rule above. **Annihilation** eliminates a player whose every unit and building has been destroyed."
- The text: the new paragraph "Players without a time tower" (line 633) eliminates, under Standard, a player with no time tower whose every unit and building has been destroyed. A player whose every building has been destroyed has no time tower. Standard therefore already contains the whole rule of Annihilation, and the text no longer states what the choice of Annihilation changes: whether a time tower built on ruins still eliminates, and whether the countdown still runs.
- Correction: state the difference. Proposed: "Under Annihilation, a player is eliminated only when every one of its units and buildings has been destroyed, or when it surrenders; a time tower built on ruins and the countdown do not eliminate." This is a game rule that the answer does not decide; `PP1-00d` records it as a question.

### MS-04 A second time tower on an enemy's ruins

Checked: §5.8, §8.1 (Drop-off), §10.10 (Path), §12.2 (Crystal link), §12.4, §15.7, §16.

**13. Inconsistent.** MS-04. §5.8, line 612: "City centers and the time tower (§15.7) anchor it."
- The answer: a player may hold two time towers.
- The text: these sentences still speak of one time tower per player: §5.8 line 612; §5.8 Extent, line 621, "its city centers and its time tower" (twice in the paragraph); §5.8 Consequence, line 653, "city centers and the time tower"; §15.7 line 2148, "serve only to build the time tower"; §15.7 line 2149, "A mutant that reaches the time tower"; §22 line 2918, "its maker's city centers and time tower"; §22 line 2919, "City centers and the time tower anchor a zone of control". §5.8 Closed rings and Victory, §8.1, §10.10 and §15.7 line 2150 already write "time towers" or "each time tower".
- Correction: write "time towers" or "each time tower" in the seven places.

**14. Missing.** MS-04. §15.7, Crystal storage, line 2145: "When a time tower is destroyed, its crystals stay in the ruins. The owner can recover them only to build a new time tower".
- The text: a player with two time towers who loses one still has a time tower, and may build on clear ground "only while it has none" (line 2141). The text does not say whether that player can rebuild on its own ruins or recover the crystals in them.
- Correction: add "A player may rebuild a time tower on the ruins of its own time tower whatever time towers it has, and then recovers the crystals in the ruins." This is a game rule; `PP1-00d` records it as a question.

**15. Question for the owner.** MS-04. §5.8, Victory, line 631: "A player who builds a time tower on the ruins of an enemy's time tower eliminates that enemy."
- The text: as written, a player who holds two time towers is eliminated when an enemy builds on the ruins of one of them, although its other time tower stands. The record of the applying session states that this point is open as `Q-GEN-019`. The text of §5.8 and §15.7 does not mark it and reads as decided.
- Reading 1 (the text): the player is eliminated. Reading 2: the player is eliminated only when an enemy has built on the ruins of every time tower it had.
- Correction: mark the sentence with `Q-GEN-019`, or add the open point to §21, so that the document and `spec/questions.md` agree.

### MS-05 Buildings, stocks and gliders of an eliminated player

Checked: §5.8 (Eliminated players' units, Eliminated players' buildings), §12.5, §21, §23. Both recommended readings are written in. Departure 14 ("convert" for "take over") follows SW-22.

**16. Question for the owner.** MS-05. §5.8, Eliminated players' buildings, line 651: "A player who converts a neutral city center or time tower gains, as zone of control, the area …".
- The owner's words: "taking over the vanquished city centers and time tower then extends your ZOC between their old walls and towers if they still stand".
- Reading 1 (the text and the proposal): one converted city center or time tower gives the whole area that the standing ring encloses around it, and every neutral building in it. In a match, the first player whose spy converts one anchor takes the whole ring, the other neutral city centers in it included.
- Reading 2: the area is gained only when all the neutral city centers and the time tower in the ring are converted. In a match, two players can each hold one anchor in the same ring, and neither gains the area until one holds all.
- Recommended: reading 1; it needs no rule for a ring whose anchors two players hold. `PP1-00d` records the question.

### MS-06 Match speeds

Checked: §5.8 (Match speed), §21, §23.

No difference.

### MS-07 Map generation; smallest map

Checked: §3.2 (Map size, Map generation), §7.1 (Renewal), §9.2, §20 Phase 1, §21, §23. The recommended smallest map of 128 cells is written in and marked provisional.

**17. Wrong (says more than the answer).** MS-07. §3.2, Map generation, line 165: "Every generated map has a number, and the generator makes the same map again from that number."; §20 Phase 1, line 2683, "the map number".
- The owner's words: "option for symmetric and balanced but not symmetric. it needs to have identical amounts of resources on each side per player. that includes water resources". The owner chose "Other", not one of the offered options.
- The text: departure 10 of the record states that the sentence was "added from the text of the chosen option". The owner chose no option, and the proposal does not contain the sentence. The rule has no effect inside a match; it lets players play one map again.
- Correction: remove the sentence and the words in §20, or keep it and record it in `spec/questions.md` as a point the owner has not decided, with the recommendation to keep it (a map made again from its number is also needed for tests and recordings, §19.4).

### MS-08 Population target

Checked: §9.2, §21, §23. The recommended reading (300 per player) is written in. 8 × 300 = 2,400 is correct.

No difference.

### MS-09 Surrender, pauses, messages

Checked: §5.8, §15.8 (last sentence), §18.10, §20 Phase 2, §21, §23.

**18. Missing.** MS-09. §19.5, Ledger, line 2608; §15.2.
- The answer: each player may pause 3 times.
- The text: §19.5 lists what a rewind must not undo. The number of pauses a player has used is not in the list and not in §15.2, so by §19.5 it is reversible state: a rewind gives a player its used pauses back. The rewind seconds used are in the ledger (TR-02).
- Correction: add "the pauses each player has used (§5.8)" to the ledger of §19.5, or state in §5.8 that a rewind restores them. This is a game rule of small effect; `PP1-00d` records it as a question if it does not take the ledger.

### UI-01 Orders

Checked: new §18.10 against the list of option A. All 19 general orders are present. The reading guide has the new row.

**19. Missing.** UI-01. §18.10, line 2490: "Special orders stated in their own rules: …".
- The answer: the orders of the list "plus the special orders already in the rules".
- The text: the list of special orders reads as complete and leaves out orders that the rules contain: turn a glider (§13.9); choose a farming method (§8.2); burn a forest cell (§8.4); set a stasis bomb (§12.4); heal as a field medic (§12.6); combine spies into a combo spy (§12.1); relaunch from or take an enemy tower (§13.11); jump down from a wall top (§5.1); choose how long a building stays converted (§12.5); make a trade deal (§8.8); start research (§11.3).
- Correction: add the missing orders, or write "Special orders stated in their own rules include:" so that the list does not claim to be complete.

### UI-02 Keys for control groups; several levels at once

Checked: §18.5 (Several levels at once, Key layout), §21 (the entry on default keys is gone), §23 (two rows). The recommended reading (the other levels are hidden entirely) is written in.

No difference.

### SW-01 Ladder climbing speed

Checked: §5.6 (Climbing), §5.7 (Movement through breaches and over ladders), §10.5 (last sentence of Falling), §19.7, §20 Phase 2, §23. 4.0 s, 7.1 s and 55 units are correct for 90% and 110%.

No difference.

### SW-02 Sluice discharge coefficient

Checked: §7.8, §23.

No difference.

### SW-03 Ducking speed

Checked: §5.5 (sentence below the table), §5.7 (Breaches), §23.

No difference.

### SW-04 Surface deposit size \(S_0\)

Checked: §8.5, §21, §23. 10 × 128 = 1,280 is correct. The value is the recommended one and is marked provisional.

No difference.

### SW-05 Hit points of a sluice

Checked: §5.7 (Structure hit points), §7.8, §21, §23 (two rows, citing §5.7 and §7.8).

No difference. §5.7 writes that the hit points of sluices "are stated in §7.8", and §7.8 states that they are open; this is the wording of the chosen option.

### SW-06 Gravity \(g\)

Checked: §7.8, §7.1, §3.2 (level of 1.4 m), §23. 9.81 / 1.4 = 7.0 is correct.

No difference.

### SW-07 Tree growth exponent in §23

Checked: §8.4, §23.

No difference.

### SW-08 "2 to 8 players" in §23

Checked: §5.8, §23.

No difference.

### SW-09 Permaculture timber every 15 minutes

Checked: §8.2 (Timber bonus), §21, §23 (two rows).

No difference.

### SW-10 Human chain

Checked: §6.2, §6.1, §20 Phase 3, §21, §23 (the row is gone). The human chain is removed, as the recommended reading of the unclear point decides; the owner's note allows both keeping and removing it ("may need more work or be overcomplicated"). The sentence on the carrying rate \(N/L\) stays in §6.2 and is correct.

No difference in the item. The entry of §21 that cites §6.2 is reported under check 1 (difference 22, part i).

### SW-11 Glider cost provisional

Checked: §13.6, §23.

No difference.

### SW-12 Splitting time

Checked: §10.8, §11.2 (Forging time), §19.7, §22, §23 (two rows). The owner's note "splitting takes 1/4th the merge time" is written as a quarter of the field merging time; "merging" is the document's word for the field operation, so the reading follows the owner's words. 120 s and 30 s are correct.

No difference.

### SW-13 Restoring land

Checked: §8.2 (three sentences), §8.4, §1.3, §22.

No difference.

### SW-14 Spoil

Checked: §3.2 (list of materials). The word "spoil" does not occur in the document.

No difference.

### SW-15 Six ways to damage a structure

Checked: §5.7 (first paragraph), reading guide (Damage to structures).

**20. Inconsistent.** SW-15. §5.7, line 519: "Towers, walls, and gates are structures. … A structure is damaged in six ways: … burial under soil (§6.3), flooding (§6.6) …".
- The answer: §5.7 lists all six.
- The text: the list is present. The sentence before it names towers, walls and gates as the structures, and two of the six ways do not apply to them: §6.3 "Towers and walls never collapse from soil, however deep", and §6.6 damages "a building … that water covers completely". The paragraph does not say that ordinary buildings are structures too, although §6.5, §7.8 and §7.9 call them structures.
- Correction: "Towers, walls, gates and every other building are structures." and after the list: "Burial destroys only ordinary buildings (§6.3). Whether flooding damages towers, walls and gates is stated in §6.6." §6.6 then needs one sentence for towers, walls and gates; that sentence belongs to WA-01, which `PP1-00a` reviews.

### SW-16 Crystals that stay spent; refunds

Checked: §15.4 (Crystals stay spent, Simultaneous requests).

No difference.

### SW-17 Crystals held by spies

Checked: §15.7 (first bullet), §12.2.

No difference.

### SW-18 Excavation includes mining

Checked: §6.2 (first sentence), §6.1, §6.3.

No difference.

### SW-19 "Territory" and "zone of control"

Checked: §5.5 (Access), §12.2 (three places). "Territory" remains in §1.1, §1.2, §9.2, §10.3, §10.10 and §22, in sentences that state no rule; the proposal leaves these.

No difference.

### SW-20 Garrison

Checked: §10.4, §12.2 (Consequence), §4.5, §4.6, §5.1, §5.7, §6.5, §10.6, §13.11, §16.

No difference.

### SW-21 Definitions of soldier, unit, hit points

Checked: §10.1 (first paragraph), §8.8 (a carrier is not a unit).

No difference.

### SW-22 The chosen word of each group

Checked by search for every word that the table "Chosen words" of `spec/glossary.md` (lines 1113 to 1153) lists as no longer used. That table is the only part of the glossary that was read. Departure 17 agrees with the table.

**21. Left over.** SW-22. Four groups still show a word that the answer replaced:
- (a) "glider launchpad top" for "launchpad top": §13.6, line 1924, "Only a tower with a glider launchpad top"; §16, line 2182, row "Glider launchpad top".
- (b) "base production building" for "barracks": §11.1, line 1638, twice ("Each base production building produces its associated unit type. A base production building is a barracks."); the record and the glossary state that it stays once. The list of §11.1, lines 1632 to 1634, writes "Melee production building", "Ranged production building", "Magic production building".
- (c) "produce" for units that are recruited ("recruit" is the chosen word; "produce" stays only for what a barracks does): §8.1, line 984, "spy production"; §12.4, line 1770, "Each newly produced spy"; §10.9, line 1568, "the time it takes to produce a new unit" and §23 "Healing time … production time", which cover workers and spies too; §11.1, line 1640, §21 line 2859 and §23 row "Worker and soldier cost and production time", which name workers.
- (d) "merged unit" for "combined unit": §10.8, line 1557, "No field-merged unit beats …".
- Correction: (a) "launchpad top" in both places. (b) "A barracks produces the soldiers of its type." once, and "Melee barracks", "Ranged barracks", "Magic barracks" in the list. (c) "recruited" for spies and workers; "the time it takes to recruit or produce". (d) "No unit merged in the field beats …".

### SW-23 Depleted land

Checked: §8.2 (second sentence), §8.4, §18.4.

No difference.

### SW-24 Solids for spy phasing

Checked: §12.2 (Solids). The recommended reading (ground counts as a solid; walking speed in any direction; connected ground is one solid) is written in. 10 s cost 55 crystals is correct.

No difference.

---

## Part 2. The 18 departures of the record, as far as they concern these items

| Departure | Item | Follows from the owner's words? |
|---|---|---|
| 9 | SW-10 | The owner's note allows both keeping and removing the chain. The removal follows from the recommended reading, which the approval puts in force. No difference. |
| 10 | MS-07 | No. The smallest map of 128 cells is the recommended reading. The sentence on the map number comes from an option the owner did not choose: difference 17. |
| 13 | MS-03 | Yes, in the context of the question (a player with no time tower), and it is the recommended reading. The start of the match is not covered: difference 11. |
| 14 | MS-05 | Yes; it applies SW-22. |
| 15 | EC-01 | Yes; the sentence states the proposal's rule in other words. |
| 16 | TR-02 (§15.4, consequence), MS-02 (§8.1) | Yes; the reworded sentences add no rule. |
| 17 | SW-22 | Yes for "single", "defeats" and "cancel". "base production building" stands twice, not once: difference 21, part b. |
| 18 | — | Concerns §10.11 (UC-03); the section stands behind §10.10. No effect on these items. |

Departures 1 to 8, 11 and 12 concern items of `PP1-00a`.

---

## Part 3. Checks of the whole document

### Check 1. §21 against the sections

Every entry of §21 was compared with the section it cites, and every sentence before §21 that contains "provisional", "provisionally" or "open" was compared with §21.

**22. Inconsistent.** Check 1 (touches EC-01, EC-05, SW-10, GL-02). Entries of §21 whose cited section does not state the same thing as open or provisional:
- (a) "cost and duration of every research item (§11.3)": §11.3 does not state them as open. §23 row "Research item cost and duration" has the same gap.
- (b) "Mutant damage taken (25%) … (§10.10)": §10.10 states 25% without "provisional".
- (c) "Crystal cost of a time tower (§15.7)": §15.7 names the cost and does not state it as open.
- (d) "How much each wild source holds, and whether any wild source other than time crystal regrows (§8.1, §15.5)": §8.1 states neither as open.
- (e) "Storage maximum of each resource building, and the city center's bare minimum (§8.1)": §8.1 does not state them as open.
- (f) "hit points, speed and capacity of a trade carrier (§8.8)": see difference 3.
- (g) "Rate of a mutant's hits on structures (§10.10)": §10.10 does not state it as open.
- (h) "Trigger range of a proximity mine (§12.4)": §12.4 does not state it as open.
- (i) "Whether the human chain returns … (§6.2)": §6.2 no longer mentions the human chain.
- (j) "Whether units larger than a given size take more than one cell and block by size (§10.5)": §10.5 does not state it as open.
- (k) "Whether a later research item lets towers drop a glider one level per hit (§14.5)": §14.5 does not mention it.
- (l) "Cost of city centers after the first and of the time tower, and the population a city center houses (§5.8, §15.7)": neither section states them as open.
- (m) "Pump flow rate, and whether it depends on the lift height (§7.9)": §7.9 states the flow rate as open, not the dependence.
- Correction: add "(open, §21)" or "(provisional)" to the sentence of each cited section. For (i), (j) and (k), add one sentence to the cited section ("Whether … is open (§21)"), or cite no section in §21.

**23. Missing.** Check 1 (touches MS-07, SW-01, SW-02, SW-06, SW-11, SW-12, UI-02, EC-04). Values that a section calls provisional and that have no entry in §21:
- smallest map, 128 cells (§3.2);
- wall thickness, tower footprint, gate depth (§5.1);
- gate closing time, 3 s (§5.5);
- ladder climbing speed, 90% and 110% (§5.6);
- attackers on one cell of a wall, 3 from each side (§5.7);
- flooded building, 50% (§6.6);
- water in whole levels (§7.1);
- \(g\) = 7.0 and \(C_d\) = 0.6 (§7.8);
- worker hit points, 100 (§9.1); spy hit points, 100, and spy damage, 10 per second (§12.1);
- blocked job retry, 10 s, and switch order look-back, 60 s (§9.4);
- fall without damage, 1 level (§10.5);
- splitting time, a quarter of the field merging time (§10.8);
- spy against spy, 2× and 0.5× (§12.2);
- glider cost, 25 of each resource per soldier (§13.6);
- launch time, about 1 s (§13.7);
- hold time of the several-level view, 1 s, and the keys of the control groups (§18.5).
- Correction: add each to "Playtesting values" of §21 with its section, or change the sentence of the reading guide and of §21 to state that §21 lists the open items and §23 lists every provisional value. The second correction is smaller and matches what §23 already does.

### Check 2. §23 against the sections

Every row of §23 was compared with the section it cites: value, unit and status. All values and units agree. The sums and results restated in §19.7 for the changed rules (ladder times, 55 units, 120 s and 30 s, 600 s, 2/7, 22.36 cells) are correct.

**24. Inconsistent.** Check 2 (touches MS-02). Rows whose status differs from the cited section:
- (a) "Starting units | 3 workers on one glider | provisional | §5.8": §5.8 marks only the altitude +14 as provisional; "Each player starts with 3 workers" stands without a mark, and §21 names only the altitude. The proposal lists the 3 workers as provisional.
- (b) "Forestry research multipliers | … | provisional | §8.4": §8.4 does not call them provisional; it states only that they must be rechecked against the papers.
- (c) "Mutant damage taken | 25% | provisional | §10.10": see difference 22, part b.
- Correction: (a) §5.8 "Each player starts with 3 workers (provisional) and nothing else", and "the number of starting workers" in the last entry of §21. (b) §8.4 "The multipliers are provisional." (c) §10.10 "25% (provisional)".

**25. Missing.** Check 2. Numbers that a rule uses and that have no row in §23:
- automatic detection of a spy within 1 cell (§12.2);
- a glider's first altitude, 1 level above its launch tower's top (§13.2);
- the largest unit that climbs each kind of ladder stack: 3, 5 and 6 soldiers (§5.6).
- Correction: add the three rows, each "settled" and citing its section. These numbers were in the document before 2026-12-09; the tool test `params_gdd23.rs` then needs the same entries in `spec/params.toml`.

### Check 3. Cross-references

A script (`/tmp/claude-0/s/574049559915/scratchpad/PP1-00b/xref.py`) read every `§x` and `§x.y` of the document: 831 references to 103 different sections, and every one of them leads to a heading that exists. The references in the sections that the 46 items changed were then read against their targets.

**26. Wrong.** Check 3 (touches MS-01, MS-08). References whose target does not state what the referring sentence says:
- (a) §5.8, Teams, line 639: teammates pass each other "in breaches … (§5.1, §5.7, §10.5)". §5.7, rule 2 (Blocking), states only that a unit cannot pass an enemy unit in a breach; it does not state that teammates pass each other there. The row "Teams" of the reading guide does not list §5.7.
- (b) §9.2, line 1241: "map generation (§3.2) sets it too". The paragraph "Map generation" of §3.2 does not mention stone or population; the rule for the amount of stone is stated only in §9.2.
- Correction: (a) §5.7, rule 2: "A player's own units and its teammates' units pass each other in a breach (§5.8)." and add "§5.7 breaches" to the row "Teams". (b) Add to §3.2, Map generation: "The generator places the stone that sets the population target (§9.2)."

No other difference.

### Check 4. Removed rules

Searched by word and read for the idea, in the whole document:

| Removed rule | Words searched | Result |
|---|---|---|
| Human chain | chain, hand to hand, pass | Only the entry of §21 that records the removal (difference 22, part i). No rule relies on it. No difference. |
| Swimming speed | swim | §10.10: a mutant "swims through water" at its own 50% speed; this is the mutant's rule, not the removed speed. No difference. |
| Pause and counter at a rewind request | pause, counter, cancel, contest | None left in the sense of the removed rule. No difference. |
| Material called spoil | spoil, heap | None. No difference. |
| Cavity span | cavity, span, weight | None. No difference. |
| Wall thickness \(w\) and unit spacing \(d\) | spacing, thickness, \(w\), \(d\) | None; "Wall thickness" is the new size of 1 cell. No difference. |
| Fall damage for every fall | fall damage | §5.1, §5.6 and §13.5 refer to §10.5, which holds the new rule; §5.1's examples (10 levels: half; 20 levels: death) agree with it. No difference. |
| Structural states that change behaviour | state, Compromised, Critical | §5.7, §6.5, §7.8, §18.7 agree: shown only. No difference. |
| Damage to a glider by a hit | glider with damage, destroy, shot | None. No difference. |

**27. Left over.** Check 4 (the idea of a separate speed in flooded cells). §10.5, lines 1458 to 1460: "Ordinary land, muddy channels, flooded tunnels, and water transport have different movement characteristics."
- The rule in force: a unit in a flooded cell moves at water speed, as in every cell full of water (§7.3, §7.6).
- The text: the sentence lists "flooded tunnels" and "water transport" as two things with different movement. Since 2026-12-09 they have the same speed.
- Correction: "Ordinary land, mud and water have different movement speeds (§7.3, §7.5); a flooded tunnel is water."

### Inconsistencies found outside the four checks

**28. Inconsistent.** MS-07. §7.1, Renewal, line 832: "Whether a map's water is scarce or abundant is a map trait chosen by the map's designer."
- The text: §3.2 states that maps come from the map generator and names no map designer. The proposal kept the sentence because the trait applies to the whole map; the words "the map's designer" still name a person that no other rule knows.
- Correction: "… is a map trait set at match setup or by the map generator (§3.2)."

**29. Inconsistent.** MS-03. §5.8, Countdown, line 635: "A player who is captured (Capture, above) has neither, so it is eliminated after 5 minutes unless it rebuilds."
- The text: Capture applies only to "a player who has neither" a city center nor a time tower, so that player's countdown started when it lost the last of them, before the capture. "Eliminated after 5 minutes" reads as 5 minutes after the capture.
- Correction: "A player who is captured has neither, so its countdown is already running, and it is eliminated when the countdown ends unless it rebuilds."

---

## Part 4. Table of all items and checks

| Item | Differences | Numbers |
|---|---|---|
| EC-01 | 0 | — |
| EC-02 | 0 | — |
| EC-03 | 1 | 1 |
| EC-04 | 1 | 2 |
| EC-05 | 3 | 3, 4, 5 |
| SP-01 | 0 | — |
| SP-02 | 1 | 6 |
| GL-01 | 0 | — |
| GL-02 | 0 | — |
| TR-01 | 1 | 7 |
| TR-02 | 0 | — |
| MS-01 | 1 | 8 |
| MS-02 | 2 | 9, 10 |
| MS-03 | 3 | 11, 12, 29 |
| MS-04 | 3 | 13, 14, 15 |
| MS-05 | 1 | 16 |
| MS-06 | 0 | — |
| MS-07 | 2 | 17, 28 |
| MS-08 | 0 | — |
| MS-09 | 1 | 18 |
| UI-01 | 1 | 19 |
| UI-02 | 0 | — |
| SW-01 | 0 | — |
| SW-02 | 0 | — |
| SW-03 | 0 | — |
| SW-04 | 0 | — |
| SW-05 | 0 | — |
| SW-06 | 0 | — |
| SW-07 | 0 | — |
| SW-08 | 0 | — |
| SW-09 | 0 | — |
| SW-10 | 0 | — |
| SW-11 | 0 | — |
| SW-12 | 0 | — |
| SW-13 | 0 | — |
| SW-14 | 0 | — |
| SW-15 | 1 | 20 |
| SW-16 | 0 | — |
| SW-17 | 0 | — |
| SW-18 | 0 | — |
| SW-19 | 0 | — |
| SW-20 | 0 | — |
| SW-21 | 0 | — |
| SW-22 | 1 | 21 |
| SW-23 | 0 | — |
| SW-24 | 0 | — |
| Check 1, §21 against the sections | 2 | 22, 23 |
| Check 2, §23 against the sections | 2 | 24, 25 |
| Check 3, cross-references | 1 | 26 |
| Check 4, removed rules | 1 | 27 |
| **Total** | **29** | |

By mark: wrong 2 (17, 26); missing 7 (4, 8, 14, 18, 19, 23, 25); left over 3 (1, 21, 27); inconsistent 12 (2, 3, 6, 9, 10, 12, 13, 20, 22, 24, 28, 29); question for the owner 5 (5, 7, 11, 15, 16).

Differences whose correction contains a game rule that the answers do not decide, to be recorded in `spec/questions.md` by `PP1-00d`: 2, 4, 5, 7, 8, 11, 12, 14, 15 (already `Q-GEN-019`), 16, 17, 18.
