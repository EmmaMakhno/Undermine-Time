# Proposed changes to GDD.md and the specification from the answers of 2026-12-10

This file turns each answer in `docs/decisions/2026-12-10-form-answers.md` into the exact change to `GDD.md`, to `spec/params.toml`, to `spec/glossary.md` and to the rules of the five reviewed rule files. Task `PP1-20` wrote it. Nothing in it is in force: `GDD.md` and the specification files are unchanged, and `spec/questions.md` still shows every question as open. A later task applies the proposal by the change procedure of `CLAUDE.md`, and another task records the follow-up questions.

The form showed 47 questions. The owner answered 46 and left `Q-GEN-018` without a chosen option, with a note. The questions `Q-N1-001` to `Q-N1-004` were not in the form and are not part of this file.

## Rules under which the answers are applied

The owner approved the proposal of 2026-12-09 under four rules (`docs/decisions/2026-12-09-gdd-changes-approved.md`, section 1). This proposal is written so that the same four rules can be applied to it:

1. Every change in the proposal is approved together.
2. Every "Still unclear" point is decided by its "Recommended" reading.
3. Where the proposal and the owner's own words in the answers file differ, the owner's words apply.
4. A number that the proposal chose and the owner did not give is provisional.

The owner has not yet approved this proposal. Until the owner does, the pipeline decision holds (`docs/decisions/2026-12-09-pipeline.md`, item 3): a follow-up question is recorded in `spec/questions.md`, the rule is written for its recommended option and marked with the question.

## How to read the items

Each item has the heading of its question and these parts:

- **The owner's words**: the chosen option, and the text after "Own answer:" and "Notes:" as the answers file holds it, character for character.
- **What they decide**: what follows from the words alone. "Case 1" means that the owner chose the recommended option: the text that is already written stays, and only the mark of the question is removed.
- **Change to `GDD.md`**: for each sentence that changes, the section, the present sentence and the proposed sentence. "Present" quotes `GDD.md` exactly. Rows of §21 and §23 are listed with the section.
- **Parameters**: new and changed entries of `spec/params.toml`.
- **Glossary**: new, changed and withdrawn terms of `spec/glossary.md`.
- **Rules of the five rule files**: the rule identifiers of `F1-numbers-time-jobs.md`, `F2-state-snapshots.md`, `F3-parameters-match-setup.md`, `A1-automated-build.md` and `N1-protocol-server-bridge.md` that change, and how. A rule identifier stays the same when its rule changes. These five files have the status "reviewed"; their changes are recorded in the section "Change history" of each file.
- **Still unclear**: every point that the owner's words leave open, with its readings, the effect of each reading in a match and a recommended reading. A point that a player can see or use carries the identifier of a follow-up question, `FQ-01` to `FQ-34`. The section "Follow-up questions" at the end lists them. The task that records them gives each its identifier in `spec/questions.md`.

Proposed text that carries a mark such as (`FQ-08`) is written for the recommended option of that follow-up question.

Several answers change the same sentences. The paragraph "Surrender, pauses, messages" of §5.8 is rewritten once, in three parts: pauses in item `Q-F3-011` (with `Q-F3-005` to `Q-F3-008`), messages in item `Q-F3-012` (with `Q-F3-009`), surrender in item `Q-F3-013`. The paragraph "Teams" of §5.8 is rewritten in item `Q-GEN-031` (with `Q-F3-002`). The sentences of §5.8 and §15.7 on the ruins of a time tower are rewritten in item `Q-GEN-024` (with `Q-GEN-019`, `Q-GEN-025` and `Q-GEN-034`). The paragraph on a destroyed trade carrier of §8.8 is rewritten in item `Q-GEN-029`.

## The items in one table

"Stays" means case 1. "Changes" means that the owner's words replace text that is written. "New" means that the owner's words add content that no option held.

| Question | The owner chose | Decision in one line | GDD sections | Kind | Follow-up questions |
|---|---|---|---|---|---|
| `Q-GEN-018` | no option; note | Both options rejected. Every attack takes a strike time before its hit lands, and the hit lands when the drawn weapon reaches the target | §10.2, §21, §23 | replaced by `FQ-01` | `FQ-01` |
| `Q-GEN-019` | 2 (recommended) | Eliminated only when no time tower is left | §5.8, §15.7 | stays | — |
| `Q-GEN-020` | 1 (recommended) | The surface cube keeps its material and holds the record | §3.2, §6.2, §6.3 | stays; text added | `FQ-02` |
| `Q-GEN-021` | 1 (recommended) | Wall hit points for each cell | §5.4, §5.7, §10.10 | stays | — |
| `Q-GEN-022` | 1 (recommended) | A deal is made by an offer that the other player accepts; an offer ends after 60 s | §8.8, §21, §23 | stays; text added | `FQ-03` |
| `Q-GEN-023` | 2 (recommended) | Wall support for each cell | §5.4, §6.5 | stays | — |
| `Q-GEN-024` | Other | The ruins are the tower's crystals on its footprint; they are mined in the time a time tower takes to build, or captured by building on them while they hold the cost | §5.8, §15.2, §15.7 | changes | `FQ-04`, `FQ-05`, `FQ-06` |
| `Q-GEN-025` | Other | A breach opens only the triangle between the city center and the two sides of the hole, less the 5 cells around the city center | §5.8 | changes | `FQ-07` |
| `Q-GEN-026` | Other | Automatic assignment of free workers by supply; assigned workers are never moved | §9.4, §18.10, §21, §23 | changes; design | `FQ-08` to `FQ-12` |
| `Q-GEN-027` | Other | A carrier moves at 125% of the speed of a unit on the same ground | §8.8, §21, §23 | changes | `FQ-13` |
| `Q-GEN-028` | 1 (recommended) | A carrier is attacked only on an attack order | §8.8 | stays | — |
| `Q-GEN-029` | Other | Whoever destroys a carrier can be put under a trade embargo by its owner: increase for the destroyer, discount up to the loss for the owner, a lock on deals and alliances | §8.8, §15.2, §18.10, §21, §23 | changes; design | `FQ-14` to `FQ-18` |
| `Q-GEN-030` | Other | Every outcropping sits on a lode; pockets lie fully underground, equal in every player's share | §3.2, §8.5, §15.5, §21, §23 | changes; new | `FQ-19` |
| `Q-GEN-031` | Other | Each player chooses a cooperation level toward each other player (war, alliance, shared ground) and can lower it during the match | §5.8, §15.2, §18.10 | changes; new | `FQ-20` to `FQ-23` |
| `Q-GEN-032` | 3 (recommended) | The countdown starts at the loss of the last city center and at the landing of the starting glider | §5.8 | stays | — |
| `Q-GEN-033` | 2 (not recommended) | Annihilation is removed as a choice | §5.8 | changes | — |
| `Q-GEN-034` | 1 (recommended) | A player may rebuild on its own ruins | §15.7 | stays | — |
| `Q-GEN-035` | 1 (recommended) | One converted city center or time tower gives the whole ring | §5.8 | stays | — |
| `Q-GEN-036` | 1 (recommended) | The players see the map number and can enter it | §3.2 | stays | — |
| `Q-GEN-037` | 1 (recommended) | Used pauses are kept in the ledger | §19.5 | stays | — |
| `Q-GEN-038` | Other | Water takes no hit points from towers and walls; a tower level below water gives no housing; a tower fires while its top is above water | §4.4, §5.7, §6.6, §21, §23 | changes; new | `FQ-24` |
| `Q-GEN-039` | 1 (recommended) | "Full damage" is the rule | §21 | stays | — |
| `Q-GEN-040` | 1 (recommended) | A spy has a food cost and a recruiting time of its own | §12.1 | stays | — |
| `Q-F1-001` | 2 (recommended) | The first player changes with every tick | §19.4 | stays; sentence added | — |
| `Q-F1-002` | 2 (recommended) | Water and terrain update every 4 ticks | §19.4, §21, §23 | stays; value set | — |
| `Q-F1-003` | 3 (not recommended) | 500 soil slides, only in update ticks | §6.3, §19.4, §21, §23 | changes | — |
| `Q-F1-004` | Other; note | A charge is a box of whole cubes and destroys exactly it; a regular blast throws the soil onto the surface around; a warp explosion costs 1 crystal and moves the soil into the player's zone | §12.2, §12.4, §18.10, §21, §23 | changes; new | `FQ-25`, `FQ-26`, `FQ-27` |
| `Q-F1-005` | 2 (recommended) | A job reads the state as it is when the jobs of its rule start | §19.4 | stays; sentence changed | — |
| `Q-F2-001` | 2 (recommended) | Discarded commands are kept in a separate list | §19.5 | stays; sentence added | — |
| `Q-F2-002` | 2 (recommended) | Snapshots of 10 minutes for each player | §19.5, §23 | stays; sentence changed | — |
| `Q-F2-003` | 1 (recommended) | A command given before the player saw the rewind is rejected | §19.5 | stays; sentence added | — |
| `Q-F2-004` | 2 (not recommended); note | The replayed game time, up to 10 s, is shown to the players at the speed of play before their control starts again | §15.4, §19.4, §19.5 | changes; new | `FQ-28` |
| `Q-A1-001` | Other | "2." is option 2, the recommended option; the rest of the text belongs to `Q-F2-004` | §19.4 | stays | `FQ-29` |
| `Q-F3-001` | 2 (recommended) | The largest map is 512 cells on each side, provisional | §3.2, §21, §23 | stays; value set | — |
| `Q-F3-002` | 1 (recommended) | Every division with at least two teams | §5.8 | stays; sentence added | — |
| `Q-F3-003` | 1 (recommended) | A match with a human player uses the numbers as they stand | §23 | stays; sentence added | — |
| `Q-F3-004` | 3 (not recommended) | The match speed also scales the elimination countdown, the drying of mud and the times of the market | §5.8 | changes | — |
| `Q-F3-005` | 1 (recommended) | One human player pauses without limit | §5.8 | stays; sentence added | — |
| `Q-F3-006` | 2 (not recommended); note | Pauses are queued | §5.8, §19.5 | changes | — |
| `Q-F3-007` | Other | No orders during a pause; a match rule allows them | §5.8 | changes; new | — |
| `Q-F3-008` | Other; note | The pause comes first, then the rewind; no pause after the rewind | §5.8 | changes | `FQ-30` |
| `Q-F3-009` | Other | Match setup chooses whether a recording keeps no message, all, or only those to all players | §5.8 | changes; new | `FQ-31` |
| `Q-F3-010` | 1 (recommended) | The map follows from the number with the kind, the width, the height and the count of players | §3.2 | stays; sentence changed | — |
| `Q-F3-011` | Other; note | Only the player who paused ends its pause, unless it quits or disconnects or everyone agrees; eliminated players cannot pause; 60 s end every pause | §5.8, §15.8, §19.5 | changes | `FQ-32` |
| `Q-F3-012` | 1 (recommended); note | Eliminated players send and receive messages; a player can block another player's messages | §5.8, §18.10 | stays; new | `FQ-33` |
| `Q-F3-013` | 1 (recommended); note | A rewind undoes a surrender; match setup chooses whether a surrendered player's things are neutral or taken over by a computer player | §5.8 | stays; new | `FQ-34` |
| `Q-F3-014` | 1 (recommended) | The server forms the seed by chance; no player learns it during the match | §19.3 | stays; sentence added | — |

Count: 47 items. 27 answers chose the recommended option (case 1); of these, 11 need no new sentence in `GDD.md`, and 16 add or change a sentence that states the chosen option, two of them (`Q-F3-012`, `Q-F3-013`) with new content from a note. 5 answers chose another listed option. 14 answers are "Other". 1 question has no chosen option and is replaced. The proposal lists 34 follow-up questions.

## Answers that remove or replace an existing rule

1. **`Q-GEN-018`** replaces "A hit lands at the moment it is dealt" and "shots and whip strikes are drawn for show" (§10.2).
2. **`Q-GEN-024`** replaces the three sentences written for option 1 of the question: the ruins "stay its ruins whether or not their rubble (§6.3) has been recycled, dug away or built on" (§5.8); "recycling or digging the rubble neither recovers nor removes them"; "The owner can recover them only to build a new time tower" (§15.7). Crystals in ruins can now be mined by any player.
3. **`Q-GEN-025`** replaces "until it is repaired, the area is not enclosed, and each city center and time tower in it gives a zone of 5 cells around it only" (§5.8).
4. **`Q-GEN-026`** replaces the whole of §9.4, among it "the earliest queued open job goes to the nearest worker that has no job".
5. **`Q-GEN-027`** replaces "A carrier moves at unit speed on land (§10.5) and at water speed on water (§7.3)" (§8.8).
6. **`Q-GEN-029`** replaces the paragraph "Breaking a deal" of §8.8, among it "Only a party to the deal sets these factors: a third player who destroys a carrier changes no prices", and limits the discount, which had no limit of amount.
7. **`Q-GEN-030`** replaces "Stone and metal outcroppings (§8.1) sit on no lode" (§15.5).
8. **`Q-GEN-031`** replaces "A teammate cannot build in another teammate's zone of control" as a rule without exception, the fixed teams of match setup, and "the last team with a player, not eliminated wins" (§5.8).
9. **`Q-GEN-033`** removes the paragraph "Victory conditions" and the choice of match setup (§5.8).
10. **`Q-GEN-038`** replaces "The rule holds for every building type of §16, towers, walls and gates included" (§6.6) and makes tower housing depend on water (§4.4).
11. **`Q-F1-003`** replaces "at most a fixed number of slides per tick" (§19.4, §6.3): slides are processed in update ticks only.
12. **`Q-F1-004`** replaces the block of side \(\sqrt[3]{v}\) "centred on the charge" and "charges of any size it chooses" (§12.4); the cube root leaves the game.
13. **`Q-F2-004`** replaces "the world stops only for the short time the server needs to restore it, at most about 0.5 s" (§15.4) and "which then takes at most 0.5 s" (§19.4, §19.5).
14. **`Q-F3-004`** replaces the rule that the elimination countdown, the drying of mud and the times of the market are the same at every speed (§5.8, as F-SETUP.018 reads it).
15. **`Q-F3-006`** replaces the refusal of a pause during a pause (F-SETUP.024).
16. **`Q-F3-008`** replaces the order in which the rewind is carried out first and the match then stands paused at the restored moment (F-SETUP.028).
17. **`Q-F3-011`** replaces "and any player can resume it" (§5.8).
18. **`Q-F3-013`**, by its note, replaces "surrender counts as elimination" as a rule without exception (§5.8): with the choice "computer" a surrender does not eliminate.

## New numbers

A number that the owner gave is marked "owner". Every other number is chosen by the proposal and is provisional (rule 4 above).

| Name | Value | Unit | Status | From | Item |
|---|---|---|---|---|---|
| Strike time \(t_{\mathrm{strike}}\) | 0.5 | s | provisional | proposal | `Q-GEN-018` |
| Trade offer time | 60 | s | provisional | proposal | `Q-GEN-022` |
| Automatic assignment interval | 2 | s | provisional | proposal | `Q-GEN-026` |
| Free workers on jobs | 50 | percent at most | provisional | proposal | `Q-GEN-026` |
| Rebalancing limit | 20 | loads | provisional | proposal | `Q-GEN-026` |
| Reach of the automatic assignment | 30 | cells | provisional | proposal | `Q-GEN-026` |
| Trade carrier speed | 125 | percent of unit speed | provisional | proposal; the owner: "Slightly faster than all units" | `Q-GEN-027` |
| Embargo right time | 60 | s | provisional | proposal | `Q-GEN-029` |
| Embargo lock | 30 | minutes | provisional | proposal | `Q-GEN-029` |
| Pockets in each player's share | — | pockets | open | — | `Q-GEN-030` |
| Water and terrain update interval | 4 | ticks | provisional | owner (option 2) | `Q-F1-002` |
| Soil slides per update of terrain settling | 500 | slides | provisional | owner (option 3) | `Q-F1-003` |
| Largest side of a charge | 7 | cells and levels | provisional | proposal | `Q-F1-004` |
| Warp explosion cost | 1 | crystal for each charge | settled | owner: "cost a time crystal" | `Q-F1-004` |
| Largest map | 512 | cells on each side | provisional | owner (option 2) | `Q-F3-001` |

Numbers that stay: the price factors 1.5 and 0.5 and their 10 minutes (§8.8), the 5 cells of the unwalled zone, 3 pauses of 60 s.

## New choices of match setup

| Setup value | Values | Holds unless changed | Item |
|---|---|---|---|
| `pause_orders` | `refused`, `allowed` | `refused` | `Q-F3-007` |
| `recorded_messages` | `none`, `all`, `public` | `none` (`FQ-31`) | `Q-F3-009` |
| `surrendered_player` | `neutral`, `computer` | `neutral` | `Q-F3-013` |

Removed: `victory_condition` (`Q-GEN-033`). `teams` stays and states the alliances at the start (`Q-GEN-031`). The open question `Q-N1-002` decides who sets these values in a match of several people.

## Rules of the five rule files that change

Every rule that carries a line `Question:` with an answered question loses that line; this table lists only the rules whose statement changes or that are added or withdrawn. Changes to these files are made tests first (`CLAUDE.md`, change procedure, step 4), and each changed file gets a new version and a line in its change history.

| File | Rule | Change | Item |
|---|---|---|---|
| `F1` | F-TICK.029 | Soil slides are processed in update ticks only; a soil slide is terrain settling | `Q-F1-003` |
| `F1` | F-FIX.017 | Withdrawn: no rule uses the whole cube root | `Q-F1-004` |
| `F2` | F-SNAP.022 | Events to the view are reported in a replayed tick as in every other tick | `Q-F2-004` |
| `F2` | F-SNAP.009 | Names the reading of the pause as the act before it | `Q-F3-008` |
| `F3` | F-SETUP.001 | Loses `victory_condition`; gains `pause_orders`, `recorded_messages`, `surrendered_player` | `Q-GEN-033`, `Q-F3-007`, `Q-F3-009`, `Q-F3-013` |
| `F3` | F-SETUP.009 | Teammates are read from the cooperation level in force; new state value `match.cooperation` and a rule that sets it at match setup | `Q-GEN-031` |
| `F3` | F-SETUP.016 | Withdrawn, with the state value `setup.victory_condition` | `Q-GEN-033` |
| `F3` | F-SETUP.018 | Gains the elimination countdown, the drying of mud and the times of the market | `Q-F3-004` |
| `F3` | F-SETUP.022 | Names the strike time among what the speed factor never changes | `Q-GEN-018` |
| `F3` | F-SETUP.023 | Stays for `neutral`; a new rule states the surrender with `computer`; new values `match.computer_played` and `match.departed` | `Q-F3-013` |
| `F3` | F-SETUP.024 | A pause during a pause is queued; a pause of an eliminated player is rejected; new value `match.pause_queue` | `Q-F3-006`, `Q-F3-011` |
| `F3` | F-SETUP.026 | A queued pause counts as used when it is queued | `Q-F3-006` |
| `F3` | F-SETUP.028 | The pause is read before the rewind is carried out | `Q-F3-008` |
| `F3` | F-SETUP.029 | The next queued pause starts when a pause ends; a pause ends when its player surrenders, is eliminated or loses its connection | `Q-F3-006`, `Q-F3-011` |
| `F3` | F-SETUP.030 | Holds only with `pause_orders` = `refused` | `Q-F3-007` |
| `F3` | F-SETUP.032, F-SETUP.037 | Two further direct requests, `block` and `unblock`, and their rejections | `Q-F3-012` |
| `F3` | F-SETUP.033 | Only the player whose pause runs ends it; a `resume` of another player is its agreement; new value `match.pause_player` | `Q-F3-011` |
| `F3` | F-SETUP.034 | A player that blocks the sender is no recipient | `Q-F3-012` |
| `F3` | F-SETUP.038 | Messages are kept by the setup value `recorded_messages` | `Q-F3-009` |
| `N1` | N-SERVER.012, N-SERVER.014 | The pause is read before the rewind; views and events are sent after each replayed tick at the speed of play by a server with clients | `Q-F2-004`, `Q-F3-008` |
| `N1` | N-SERVER.021 | The end of a connection ends that player's pause, drops its queued pauses and sets `match.departed` for a surrendered player | `Q-F3-011`, `Q-F3-013` |
| `N1` | N-SERVER.022 | Lists the block sets among the values outside `crates/sim` | `Q-F3-012` |
| `N1` | N-PROTO.010 | The named values of a setup follow F-SETUP.001 | `Q-GEN-033`, `Q-F3-007`, `Q-F3-009`, `Q-F3-013` |
| `A1` | — | No statement changes; A-CI.030, A-CI.031 and A-CI.042 lose their lines `Question:` | `Q-A1-001`, `Q-F1-002`, `Q-F1-003` |

## Glossary terms

New: strike, strike time, trade offer, open triangle, automatic assignment, assigned worker, free worker, supply, reach, release order, job, trade embargo, destroyer, loss, embargo right, lock, pocket, cooperation level, war, alliance, shared ground, defection, charge shape, regular blast, warp explosion, warp charge, shown replay, pause queue, block.

Changed: hit, rubble, trade deal, ruins, breach, closed ring, idle, switch order, priority list, trade carrier, lode, outcropping, teammate, enemy, team, housing, flooding, terrain settling, soil slide, charge, blast cube, rewind, replayed tick, pause, resume, surrender.

Withdrawn: breaking a deal, Annihilation, Standard, victory condition, blast size.

One term per concept: "regular blast" is the owner's word and is used for the explosion that §12.4 describes today; "trade embargo" replaces "breaking a deal"; "teammate" stays the one word for a player with whom alliance or shared ground is in force, and "ally" is not used.

---

# General questions

## Q-GEN-018 When does the first hit of an attack land?

**The owner's words.** Chosen: no answer. Notes: "You are trying to do something that doesn't make sense here . No game works like that. Reality doesn't work like that . Even gunfire requires time to aim and fire. The option you offer needs to make sense with the actual melee whip striking , the magic blast hitting and the arrow contacting the target"

**What they decide.**

1. No option of `Q-GEN-018` is chosen, and both are rejected. The question is closed as replaced by follow-up question `FQ-01`.
2. An attack needs time before its first hit lands: the attacker aims or swings first. A first hit in the tick in which the target comes into range (option 1 of the old question) is excluded.
3. The moment at which a hit lands is the moment at which the drawn whip strikes, the drawn magic blast hits and the drawn arrow touches the target. This replaces the words of §10.2 "A hit lands at the moment it is dealt" and "shots and whip strikes are drawn for show".

The words do not state how long the time is, nor whether it is the same for the three soldier types. The rule below is written for the recommended option of `FQ-01`.

**Change to `GDD.md`.**

§10.2, Hits. Present: "**Hits.** A unit deals its damage in separate hits. Each attack of a unit deals one hit every \(t_{\mathrm{hit}}\) seconds, of damage per second times \(t_{\mathrm{hit}}\), before resistance. \(t_{\mathrm{hit}}=1\) s (provisional) and is the same for every unit, so each attack deals one hit of 10 damage every second. Testing tunes it (§21). A hit lands at the moment it is dealt and cannot miss; shots and whip strikes are drawn for show. Hits that two units deal each other in the same tick both land."

Proposed: "**Hits.** A unit deals its damage in separate hits. Each attack of a unit is a row of strikes. A strike is the act that brings one hit to the target: a Melee soldier swings its whip, a Magic soldier forms and throws its blast, a Ranged soldier aims and shoots its arrow. A strike takes the strike time \(t_{\mathrm{strike}}=0.5\) s (provisional), which is the same for every unit and every damage type (`FQ-01`). The first strike of an attack starts in the tick in which the unit has its target in range. The hit lands in the tick in which the strike ends, and in that tick the drawing shows the whip striking, the blast hitting or the arrow touching the target. Each further strike starts \(t_{\mathrm{hit}}\) seconds after the start of the strike before it. \(t_{\mathrm{hit}}=1\) s (provisional) and is the same for every unit, so the first hit of an attack lands 0.5 s after the target came into range and each attack then deals one hit of 10 damage every second. A hit deals the damage per second times \(t_{\mathrm{hit}}\), before resistance. Testing tunes both times (§21); \(t_{\mathrm{strike}}\) is never above \(t_{\mathrm{hit}}\). A strike that has started cannot miss: its hit lands also when the target has left the range before the strike ends. A strike is broken off, and its hit does not land, when the attacking unit dies or receives another order or another target before the strike ends. Hits that land in the same tick all land, also the hit of a unit that another hit of that tick kills."

§10.2, Range head start. Present: "When a smaller unit walks up to a larger one, the larger unit fires first, for the range difference divided by the speed at which the smaller one approaches: 0.2 s per soldier of difference on flat ground." Proposed: "When a smaller unit walks up to a larger one, the larger unit starts its first strike first, earlier by the range difference divided by the speed at which the smaller one approaches: 0.2 s per soldier of difference on flat ground. Both units have the same strike time, so the first hit of the larger unit lands earlier by the same time." The other sentences of the paragraph stay.

§10.2, Fight results in this document: no change of text. The fight results are computed again with the strike time by the same task (`PP3-50`); with one strike time for both sides, every hit of a fight lands 0.5 s later than without it.

§21, Playtesting values. Present: "- Soldier hit points (100), soldier damage per second (10) and the time between hits, \(t_{\mathrm{hit}}\) (1 s) (§10.2)." Proposed: "- Soldier hit points (100), soldier damage per second (10), the time between hits, \(t_{\mathrm{hit}}\) (1 s), and the strike time, \(t_{\mathrm{strike}}\) (0.5 s) (§10.2)."

§23, Units, new row after "Time between hits": "| Strike time \(t_{\mathrm{strike}}\) | 0.5 s | provisional | §10.2 |".

**Parameters.** New entry `soldier.strike.time`, value 0.5, unit s, status provisional, question `FQ-01`. The entry `soldier.hit.interval` cites the new question in place of `Q-GEN-018`.

**Glossary.** New: "strike" (the act that brings one hit to the target and takes the strike time) and "strike time". Changed: "hit" (it lands when its strike ends).

**Rules of the five rule files.** F-SETUP.022 of `F3-parameters-match-setup.md` lists what the speed factor never changes ("no time between two hits"); the strike time is added to that list. No other rule changes.

**Still unclear.**

1. How does each attack land? Follow-up question `FQ-01`, which replaces `Q-GEN-018`. In every option a hit lands when the drawn whip, blast or arrow reaches the target.
   1. One strike time of its own, 0.5 s, the same for the whip, the blast and the arrow, and no flight time. Effect in a fight: two singles that meet both land their first hit 0.5 s after they came into range, and the winner is the same as without a strike time. A unit that crosses the edge of an enemy's range for less than 0.5 s takes no hit. A player who gives an attack order sees the first damage after half a second. The rule that rotating the type names changes no fight result (§10.2, Symmetry) holds.
   2. The strike time equals the time between hits, 1 s, and no number is added. Effect in a fight: a hit lands at the end of each second of attacking. A unit that is in range for less than 1 s takes no hit. When testing changes \(t_{\mathrm{hit}}\), the wait before the first hit changes with it.
   3. A strike time and, after it, a flight time that grows with the distance to the target, at one speed for the whip, the blast and the arrow, for example 20 cells per second. Effect in a fight: a target at 5 cells is hit 0.75 s after it came into range, a target at 1 cell after 0.55 s. A larger unit, which strikes from farther away, lands its first hit later by the flight over the extra distance, so the range head start of §10.2 becomes smaller, and the fight tables depend on the distance at which a fight starts.
   4. A strike time for all, and a flight time only for the blast and the arrow; the whip has none. Effect in a fight: at 5 cells a Melee soldier lands each first hit 0.25 s before a Magic or Ranged soldier. The symmetry rule of §10.2 no longer holds, and the fight results differ by type; all 195 fights that a smaller unit wins are computed again for each type.
   Recommended: option 1. Every attack takes time before it lands, as the owner requires, the moment of the hit is the moment at which the weapon is drawn reaching the target, and the three types stay equal, which §10.2 requires of every new rule.
2. Do workers, spies and the weapon of a tower have the same strike time? Readings: (a) yes, one strike time for every attack of the game; (b) each has a number of its own. Effect of (b): a tower or a spy could be tuned to land its first hit sooner or later than a soldier. Recommended: (a); the proposed sentence says "the same for every unit". The point is part of `FQ-01`.

---

## Q-GEN-019 Is a player with two time towers eliminated when an enemy builds on the ruins of one of them?

**The owner's words.** Chosen: option 2, the recommended option: the player is eliminated only when it has no time tower left and an enemy builds on the ruins of one.

**What they decide.** Case 1. The text of §5.8 ("if that enemy then has no time tower standing") and of §15.7 ("eliminates the player if the player then has no time tower standing") stays. The mark `Q-GEN-019` is removed in both places. No parameter, no glossary term and no rule of the five rule files changes. Item `Q-GEN-024` changes other words of the same two sentences.

---

## Q-GEN-020 What becomes rubble where a destroyed structure stood on a surface that is not soil?

**The owner's words.** Chosen: option 1, the recommended option: the record of stone and metal is kept on the surface cube whatever its material; the cube keeps its material and is drawn as rubble.

**What they decide.** `GDD.md` states nothing on this point, so the option is written into it.

**Change to `GDD.md`.**

§6.3, Rubble. Present: "When a wall, tower or other structure is destroyed, the soil cube at the surface of each cell it stood on becomes rubble. A rubble cube is a soil cube that is drawn as rubble and records the stone and metal of the structure that stood there." Proposed: "When a wall, tower or other structure is destroyed, the cube at the surface of each cell it stood on becomes rubble, whatever its material: soil, stone, metal ore or time crystal. A rubble cube is a cube that is drawn as rubble and records the stone and metal of the structure that stood there; it keeps its material."

§6.3, Rubble. Present: "the worker recovers the fraction \(q\approx63\%\) of the stone and metal it records, and the cube turns back into plain soil, in look and in rules, with no change of volume. A dig order moves a rubble cube as plain soil, and its record is lost." Proposed: "the worker recovers the fraction \(q\approx63\%\) of the stone and metal it records, and the cube turns back into a plain cube of its material, in look and in rules, with no change of volume. A dig order moves a rubble cube of soil as plain soil, and its record is lost. A rubble cube of stone, metal ore or time crystal cannot be dug (§6.2); a worker that mines it gains its resource, and its record is lost (`FQ-02`)."

§3.2, list of what a cell holds. Present: "- For a soil cube that is rubble: the stone and metal it records (§6.3)." Proposed: "- For a cube that is rubble: the stone and metal it records (§6.3)."

§6.2. Present: "Workers dig soil: ordinary ground, farmland, and rubble (§6.3)." Proposed: "Workers dig soil: ordinary ground, farmland, and rubble of soil (§6.3)."

**Parameters.** None. **Glossary.** Changed: "rubble" (a cube of any material). **Rules of the five rule files.** None.

**Still unclear.**

1. What happens to the record when a rubble cube of stone, ore or crystal is mined and not recycled? Follow-up question `FQ-02`.
   1. The record is lost, as it is for a rubble cube of soil that is dug. Effect: a player who wants the stone and metal of the destroyed structure gives a recycle order first; a mining order on the same cube gives only the resource of the cube.
   2. The mining worker recovers 63% of the record as well. Effect: one order gives both, and nothing is lost by a wrong order.
   Recommended: option 1, the same rule as for soil.

---

## Q-GEN-021 Does a wall segment have one count of hit points for its whole length?

**The owner's words.** Chosen: option 1, the recommended option: hit points are counted for each cell of a wall.

**What they decide.** Case 1. The text stays. The mark `Q-GEN-021` is removed in §5.4, in §5.7 (eight places) and in §10.10. The entries `structure.wall.level_hit_points` and `structure.attack.units_per_side` of `spec/params.toml` lose the key `question`. No rule of the five rule files changes.

---

## Q-GEN-022 How do two players agree a trade deal?

**The owner's words.** Chosen: option 1, the recommended option: "A player opens its market, chooses another player's market, what it gives and what it asks for, and sends the offer; the other player sees it in its market and accepts or refuses; an offer ends after a fixed time. The goods of both sides leave storage when the offer is accepted."

**What they decide.** `GDD.md` states nothing on this point, so the option is written into it. The owner gave no number for the fixed time; the proposal chooses 60 s, which is provisional.

**Change to `GDD.md`.**

§8.8, new paragraph after "**Trade between players.**": "**Making a deal.** A player opens one of its markets, chooses a market of another player, the resources and amounts that it gives and those that it asks for, and sends the offer. The other player sees the offer at that market and accepts it or refuses it. An offer ends when it is accepted, when it is refused, when its sender withdraws it, or 60 s after it was sent (provisional). The goods of both sides leave storage in the moment in which the offer is accepted, and the deal is then agreed. If one side does not hold its goods in that moment, the offer is not accepted and ends. A player can have one open offer to each other player. The goods of one side of an offer cannot be more than one trade carrier holds (`FQ-03`)."

§21, Playtesting values, the item of the nonplayer market. Present: "the price factors after a destroyed trade carrier and how long they last; hit points and capacity of a trade carrier (§8.8)." Proposed: the same, with "; the time after which a trade offer ends (60 s)" added before "(§8.8)". Items `Q-GEN-027` and `Q-GEN-029` change the same item.

§23, Economy, new row: "| Trade offer time | 60 s | provisional | §8.8 |".

**Parameters.** New entry `trade.offer.time`, value 60, unit s, status provisional. It is a time of the market, which the match speed scales (item `Q-F3-004`).

**Glossary.** New: "trade offer". Changed: "trade deal" (agreed by an accepted offer).

**Rules of the five rule files.** F-SETUP.018 names the new entry (item `Q-F3-004`).

**Still unclear.**

1. Can the sender withdraw an offer, how many offers can be open, and how large can a deal be? Follow-up question `FQ-03`.
   1. The sender can withdraw an offer until it is accepted; one open offer to each other player; one side's goods fit one carrier. Effect: a player who needs the offered goods for something else takes the offer back; no player can fill another player's market with offers; every deal travels in two carriers.
   2. An offer cannot be withdrawn and ends only by an answer or by time. Effect: for up to 60 s the sender must keep the goods or let the offer fail.
   3. As option 1, and a deal can be larger than one carrier: each side then sends several carriers. Effect: large deals are possible, and each carrier is a target of its own.
   Recommended: option 1. It has the fewest rules, and the load of one carrier limits what a raid can take.

---

## Q-GEN-023 Is the support of a wall counted for the whole segment or for each cell of the wall?

**The owner's words.** Chosen: option 2, the recommended option: support is counted for each cell of a wall.

**What they decide.** Case 1. The text of §5.4 and §6.5 stays. Every mark `Q-GEN-023` in `GDD.md` is removed. The entry `undermining.support.ring_width` loses the key `question`. No rule of the five rule files changes.

---

## Q-GEN-024 What are the ruins of a time tower, and what happens to them when their rubble is recycled, dug away or built on?

**The owner's words.** Chosen: Other. Own answer: "You can mine the crystals from where the time tower stood wherever it falls to if undermined or build on top which captures the crystals for your own control. Mining those crystals must take the same  amount of time as building time tower on it.  As long as the ruins crystal quantity remains above the cost to build time tower it's buildiable presuming it's flat. Workers can flatten the space the standard way the interface allows and it leaves the crystals in that spot on  the surface so tower can be built there undermined the crystals always fall and land in the same footprint as the tower that was destroyed"

**What they decide.**

1. The ruins of a time tower are its crystals, lying where the tower stood. They can be taken in two ways: by mining them, or by building on top, which captures them for the builder.
2. Mining the crystals takes the same time as building a time tower on them.
3. A time tower can be built on the ruins as long as the crystals in the ruins remain above the cost of a time tower and the ground is flat. Mining therefore can end the ruins as a building site.
4. Workers can flatten the place by the ordinary orders; the crystals stay at that place on the surface.
5. When the time tower was undermined, the crystals fall and land in the footprint of the destroyed tower.

These words replace three statements that §5.8 and §15.7 hold for option 1 of the question: that the ruins "stay its ruins whether or not their rubble (§6.3) has been recycled, dug away or built on"; that "recycling or digging the rubble neither recovers nor removes" the crystals; and that "The owner can recover them only to build a new time tower".

**Change to `GDD.md`.**

§5.8, Victory. Present: "The ruins of a time tower are the cells it stood on. They stay its ruins whether or not their rubble (§6.3) has been recycled, dug away or built on (`Q-GEN-024`)." Proposed: "The ruins of a time tower are the time crystals that the tower held when it was destroyed (§15.7). They lie on the surface of the cells of its footprint. Where the ground under the tower was dug away, the crystals fall with it and land on the same footprint, on its new surface (§6.5). Workers can dig and fill the cells of the footprint by the ordinary orders to make them flat (§3.3); the crystals stay on the surface of the footprint. A time tower can be built on the ruins while the footprint is flat and the ruins hold at least the crystal cost of a time tower (§15.7). Workers can mine the crystals out of the ruins (§15.7); ruins that hold less than that cost are no site for a time tower any more, and what is left of them is taken by mining only."

§5.8, the last paragraph. Present: "Destroying them all opens the enemy's land to building, and the attacker then races the defender: the attacker to build on a time tower's ruins, the defender to rebuild a city center or time tower first." Proposed: "Destroying them all opens the enemy's land to building, and the attacker then races the defender: the attacker to build on a time tower's ruins, the defender to rebuild a city center or time tower first, or to mine its ruins below the cost of a time tower, which takes the defender's workers as long as building on them takes the same number of the attacker's workers (§15.7)."

§15.7, Crystal storage, first item. Present: "When a time tower is destroyed, its crystals stay in the ruins. They are held by the cells of the ruins (§5.8), not by the record of the rubble, so recycling or digging the rubble neither recovers nor removes them (`Q-GEN-024`). The owner can recover them only to build a new time tower; until then they cannot pay for rewinds or spy abilities. A player may rebuild a time tower on the ruins of its own time tower whatever time towers it has, and then recovers the crystals in the ruins (`Q-GEN-034`)."

Proposed: "When a time tower is destroyed, the crystals it stored and the crystals that its building cost lie in its ruins (§5.8). While they lie there they pay for no rewind and no spy ability. They are not part of the record of the rubble (§6.3): recycling the rubble does not take them. Two acts take them. (a) A player who builds a time tower on the ruins captures every crystal in them: the crystal cost of the new time tower is paid out of them, and the rest is stored in the new time tower. A player may do this on the ruins of an enemy's time tower (§5.8) and on the ruins of its own time tower, whatever time towers it has. (b) Workers of any player, the former owner included, mine the crystals out of the ruins and carry them to their player's storage (§8.1). Mining out all the crystals that the ruins held when the tower was destroyed takes one worker as long as building a time tower takes one worker; a part of the crystals takes the same part of that time, and the time divides by the number of workers (§9.1). No building other than a time tower can be placed on a footprint that holds ruins (`FQ-06`)."

§15.7, Crystal storage, second item. Present: "- An enemy who builds a time tower on the ruins of a player's time tower wins those crystals, and eliminates the player if the player then has no time tower standing (§5.8, `Q-GEN-019`)." Proposed: "- An enemy who builds a time tower on the ruins of a player's time tower wins the crystals that the ruins still hold, and eliminates the player if the player then has no time tower standing (§5.8)."

§15.7, first paragraph. Present: "A player may also build a time tower on the ruins of an enemy's time tower (§5.8) whatever time towers it already has, so a player can hold more than one." Proposed: the same sentence with "while the ruins hold at least the crystal cost of a time tower" added after "(§5.8)".

§15.2, list of reversible state, the item of city centers. Present: "- City centers, time towers, zones of control, and elimination countdowns (§5.8)." Proposed: "- City centers, time towers and the crystals in their ruins, zones of control, and elimination countdowns (§5.8)."

§16, row of the time tower: no change.

**Parameters.** None. The time to build a time tower has no entry yet (`STATUS.md`, defect line of `PP1-04a` on building times); the mining time of ruins is formed from that entry when it exists. Both are scaled durations (F-SETUP.018, parts (a) and (b)).

**Glossary.** Changed: "ruins" (the crystals of a destroyed time tower on its footprint).

**Rules of the five rule files.** None. The rule files that `PLAN.md` names for §5.8 and §15.7 state the rules.

**Still unclear.**

1. Which crystals do the ruins hold, and who pays for a time tower built on them? Follow-up question `FQ-04`. The owner's sentence "As long as the ruins crystal quantity remains above the cost to build time tower" presumes that the ruins hold at least the cost at first.
   1. The ruins hold the crystals that the tower stored and the crystals of its building cost; a time tower built on them is paid out of them. Effect: every fallen time tower leaves a site on which a time tower can be built, until mining lowers it below the cost. The builder needs no crystals of its own, so a player that lost its only time tower and all its stored crystals can rebuild on its own ruins.
   2. The ruins hold only the stored crystals; the builder pays the cost from its own crystals and captures the stored ones. Effect: a time tower that stored fewer crystals than a time tower costs leaves ruins on which nobody can build, so a player that spends its crystals before its tower falls cannot be eliminated by a tower on its ruins.
   Recommended: option 1. With option 2 a player removes the victory site by spending its crystals.
2. Is the limit "above the cost" or "at least the cost"? Readings: (a) at least the cost: ruins that hold exactly the cost pay for one time tower; (b) more than the cost: ruins that hold exactly the cost are no site. Effect: the readings differ only for ruins that hold exactly the cost, which with reading (b) are useless for building at the moment the tower falls with no stored crystals. Recommended: (a). The point is part of `FQ-04`.
3. Who can mine the ruins, and what is the mining time counted from? Follow-up question `FQ-05`.
   1. Workers of any player; mining all crystals that the ruins held at the destruction takes as long as building a time tower, whatever the amount. Effect: the defender and the attacker can both mine. Emptying rich ruins and emptying poor ruins take the same time, so mining never beats building on the same ruins with the same number of workers.
   2. Workers of any player; each crystal takes a fixed time, such that as many crystals as a time tower costs take as long as building one. Effect: ruins that hold three times the cost take three times as long to empty, and they stop being a building site after two thirds of that time.
   3. Only workers of enemies of the former owner mine; the owner can only rebuild. Effect: the defender cannot end the danger of elimination by mining its own ruins.
   Recommended: option 1. It is the plain reading of "Mining those crystals must take the same  amount of time as building time tower on it" and of "You can mine".
4. Can a building other than a time tower stand on the ruins? Follow-up question `FQ-06`.
   1. No. Effect: the site stays open for a time tower and for mining; no player closes it with a cheap building.
   2. Yes; the crystals stay under the building and cannot be mined or built on until it is gone. Effect: the former owner, while the ruins lie in its zone, can cover them with a cheap building, and an enemy must destroy that building first.
   Recommended: option 1. The owner names two acts on the ruins, mining and building a time tower on top.
5. Do the crystals lie on one cell or on the whole footprint when the cells of the footprint sink by different amounts? Readings: (a) each of the four cells holds a quarter, and each part lands on the surface of its own cell; (b) all lie on the lowest cell. Effect: none for a player beyond the drawing, because the footprint must be made flat before a time tower is built and mining takes the same time in both. Recommended: (a).

---

## Q-GEN-025 Does a breached ring leave a zone of 5 cells around each city center and time tower in it, or no zone at all?

**The owner's words.** Chosen: Other. Own answer: "You misunderstood. Between the city center and all walls that is zoc . Between hole and city center is not zoc.  imagine  one point of a triangle as the city center and the other two points as the left side of the hole in the wall and the right side of the hole in the wall , the entire area of the triangle would not be in ZOC except within the city centers natural minimum 5 squares ."

**What they decide.** A breached ring keeps its zone of control between the city center and the standing walls. Only the triangle between the city center and the two sides of the hole is outside the zone, and inside that triangle the 5 cells around the city center stay in the zone. This replaces the sentence of §5.8 that a breached ring "is not enclosed" and gives "a zone of 5 cells around it only". Neither option of the question is chosen.

**Change to `GDD.md`.**

§5.8, Closed rings. Present: "A breach (§5.7) opens the ring: until it is repaired, the area is not enclosed, and each city center and time tower in it gives a zone of 5 cells around it only (`Q-GEN-025`)." Proposed: "A breach (§5.7) opens a part of the area. For a breach and a city center or time tower inside the ring, the open triangle is the triangle whose three corners are the centre of that city center or time tower and the two sides of the breach: the centres of the two standing wall cells, towers or gates between which the wall is missing. Until the breach is repaired, every cell of the area whose centre lies in or on an open triangle is outside the zone, except the cells within 5 cells of a city center or time tower of the ring, which stay in the zone. Every other cell of the area stays in the zone. Wall cells that were destroyed side by side are one breach. A ring with several city centers or time towers has one open triangle for each of them at each breach (`FQ-07`)."

§5.8, the consequence after Closed rings. Present: "Consequence: an attacker who breaches a ring can build inside it, for example a tower, until the breach is repaired, so breach repair (§5.7) becomes urgent." Proposed: "Consequence: an attacker who breaches a ring can build in the open triangles, for example a tower, until the breach is repaired, so breach repair (§5.7) becomes urgent. A wider breach opens a wider triangle, and a breach far from the city center opens a longer one."

§5.8, Victory. Present: "Building there is possible once the ruins lie outside the enemy's zone: after the enemy has lost every city center and time tower, or while its ring is breached and the ruins lie more than 5 cells from its remaining city centers and time towers." Proposed: "Building there is possible once the ruins lie outside the enemy's zone: after the enemy has lost every city center and time tower, or while the ruins lie in an open triangle of a breach (Closed rings, above) and more than 5 cells from the enemy's remaining city centers and time towers."

**Parameters.** The entry `zone.unwalled.radius` loses the key `question`. No new number.

**Glossary.** New: "open triangle". Changed: "breach" and "closed ring" (a breach opens the open triangles, not the whole area).

**Rules of the five rule files.** None. §10.6 (sight of empty buildings in the zone), §10.11 (chasing inside the zone) and §12.2 (spy against spy by zone) read the zone and need no change of text.

**Still unclear.**

1. Which triangles open when the ring holds several city centers or time towers, and do inner walls stop a triangle? Follow-up question `FQ-07`.
   1. One triangle for each city center and time tower of the ring at each breach; a cell is outside the zone if it lies in at least one of them; standing walls inside the ring do not stop a triangle. Effect: a ring with three city centers loses three triangles to one breach, so more ground opens the more anchors the ring has, and the 5 cells around each stay.
   2. One triangle at each breach, to the city center or time tower nearest to the breach. Effect: less ground opens; an attacker gets a path of open ground only toward the nearest anchor.
   3. As option 1, and a triangle ends at a standing wall inside the ring. Effect: inner walls keep the ground behind them in the zone, so a defender limits the loss of a breach by walls inside the ring.
   Recommended: option 1. The owner's sentence "Between hole and city center is not zoc" holds for every city center, and the rule needs no test of what lies between.
2. Where exactly are "the left side of the hole" and "the right side of the hole"? Readings: (a) the centres of the two standing cells that bound the gap; (b) the outer corners of the destroyed cells. Effect: reading (a) makes the triangle wider by about half a cell on each side. Recommended: (a); it needs no geometry inside a cell.

---

## Q-GEN-026 In which order do workers without a job take jobs, and which workers can the switch order send?

**The owner's words.** Chosen: Other. Own answer: "There needs to be a well thought out worker assignment algo. One that keeps the economy pumping to the maximum but also is responsive to the actual players micromanagement without interfering in their strategic assignments of workers.  There are many scenarios common in rts 4x games that the system should account for like for example if the player has an over-abundance of wood but shortage of food any new or idle workers get assigned automatically to farm . If something needs to be built they help build etc... you need to think it though and design how it works so that it keeps the economy working at maximum efficiency"

**What they decide.**

1. Workers are assigned by a rule of the game that the owner asks to have designed. Neither option of the question is chosen.
2. The rule keeps the economy at the highest output.
3. The rule does not change a worker that the player assigned.
4. New workers and idle workers go by themselves to the resource that is short: with much timber and little food, to farms.
5. Where something is to be built, such workers help to build.

The design below replaces the whole text of §9.4. The owner stated none of its numbers; each is provisional. Every part that a player can see or use and that the owner did not state is a follow-up question.

**Change to `GDD.md`.**

§9.4, whole section. Present: the section from "Workers act on their own between orders:" to "and then takes work from the priority list." (four list items and the paragraphs Priorities, Switch order and After construction).

Proposed:

> ## 9.4 Workers without orders
>
> The automatic assignment gives work to the workers that have no order of the player, so that the player's economy produces as much as it can. It never changes what the player ordered.
>
> **Assigned and free workers.** A worker is assigned when the player gave it an order that names its work: a source to gather from, a farm, a structure to build or to repair, a volume to dig or to fill, a recycle order, a kind of work by the switch order (below), or a rally point on a source (§18.10). An assigned worker keeps that work until the work is complete or the player gives it another order. The automatic assignment never moves an assigned worker. Every other worker is free: a newly recruited worker without such a rally point, a worker whose assigned work is complete, and a worker that the player released with the release order (§18.10). A free worker is idle while it has no work and is not walking to work (`FQ-08`).
>
> **Assigned gathering and farming.** An assigned worker that gathers or farms repeats its work until the source is empty. It then moves to the nearest source of the same resource that it can see and stays assigned to that resource. When it sees none, it becomes free.
>
> **Jobs.** A job is a piece of work that the player queued with a drawing tool or a build order and gave to no worker: building, repairing, digging, filling or recycling (§18.9). Open jobs are given out in the order in which they were queued. A job that lacks a resource or that no worker can reach is a blocked job: it is set aside and tried again every 10 s (provisional), and the next job of the queue is given out.
>
> **Supply.** The automatic assignment counts, for food, timber, stone, metal and time crystals, the supply of the player in loads (§6.2). It counts every 2 s (provisional) and whenever a worker becomes free:
>
> \[
> \text{supply}=\text{stock}+\text{delivered}-\text{demand}
> \]
>
> Stock is the amount of the resource in the player's storage. Delivered is the amount that the player's workers carried into storage in the last 60 s (provisional). Demand is the cost in that resource of everything that the player has queued and not yet paid: jobs, units in production queues and research items. The resource with the lowest supply is the resource needed most. A resource is left out of the count while its storage is full, while no source of it with a free work place lies within reach (below), and while the player has switched it off in the priority list (below).
>
> **What a free worker does.** At each count the free workers are handled one after another, the worker created first coming first. Each does the first of these that applies:
>
> 1. A worker under attack runs to the nearest tower or city center of its player.
> 2. A worker that finished a construction job less than the idle time ago waits (After construction, below).
> 3. A worker that has no work takes the first open job of the queue that has a free work place (§9.1) and whose resources are in storage, while fewer than half of the player's free workers (provisional) are on jobs (`FQ-09`).
> 4. A worker that has no work goes to the resource needed most: to the nearest source of it within reach that has a free work place. For food it takes a farm of the player that no worker works before it forages. The supply of that resource then rises, for this count, by what one worker of that resource delivered on average in the last 60 s, or by one load if none delivered, so that the workers handled in one count spread over the resources.
> 5. A worker for which none of these applies stays idle. The interface shows the number of idle workers.
>
> **Rebalancing.** A free worker that the automatic assignment sent to a resource can be sent to another by it. At each count, if the highest supply is more than 20 loads (provisional) above the lowest, one free worker changes from the resource with the highest supply to the resource with the lowest: among the free workers of the first resource, the one nearest to a source of the second, after it has delivered the load that it carries. At most one worker changes at each count. A free worker on a job stays on it until the job is complete or blocked (`FQ-10`).
>
> **Reach.** The automatic assignment sends a worker only to a source that lies in the player's zone of control (§5.8) or within 30 cells (provisional) of a building of the player that stores the resource, and never to a source in an enemy's zone of control. An order of the player can send a worker to any source (`FQ-11`).
>
> **Priorities.** The player sets an order of priority among kinds of work: building, digging, and each of the five resources. Among resources of equal supply, the one higher in the list is needed most. Among resources whose supply is below 0, which are those that queued work waits for, the one higher in the list is needed most, whatever their supplies. The player can switch a kind of work off in the list; the automatic assignment then sends no free worker to it (`FQ-12`).
>
> **Switch order.** One order of the player sends one worker to the kind of work at the top of the priority list. The worker sent is an idle one if there is any; otherwise, among the free workers that gather or farm, the one that delivered the least in the last 60 s (provisional). It finds the nearest source of that work and starts, and it is then assigned to that kind of work. The switch order never sends an assigned worker.
>
> **After construction.** A worker that finishes a construction job and has no other construction job waits idle for a set time (open, §21), so that the player can give it a new construction job nearby. It is then free.
>
> Consequence: a player whose timber supply is high and whose food supply is the lowest sees every new worker and every idle worker go to farms, and one free timber worker change to food every 2 s until the two supplies are within 20 loads of each other. A worker that the player sent to a lumber mill by hand stays there. The automatic assignment builds nothing by itself: it mans the farms, sources and jobs that exist.

§18.10, Orders. Present: "the workers' switch order and priority list (§9.4);" Proposed: "the workers' switch order, release order and priority list (§9.4);".

§15.2: "Worker assignments" is in the list of reversible state; the amounts delivered in the last 60 s belong to it. No change of text.

§21, Playtesting values. Present: "- Idle time of a worker after construction before it takes work from the priority list; blocked job retry (10 s) and switch order look-back (60 s) (§9.4)." Proposed: "- Idle time of a worker after construction before it is free; blocked job retry (10 s); the look-back for deliveries (60 s); the interval of the automatic assignment (2 s), its share of free workers on jobs (half), its rebalancing limit (20 loads) and its reach (30 cells) (§9.4)."

§23, Economy. The row "Switch order look-back | 60 s" becomes "Delivery look-back | 60 s | provisional | §9.4". New rows: "| Automatic assignment interval | 2 s | provisional | §9.4 |", "| Free workers on jobs | at most half | provisional | §9.4 |", "| Rebalancing limit | 20 loads | provisional | §9.4 |", "| Reach of the automatic assignment | 30 cells from a storing building | provisional | §9.4 |".

**Parameters.** New entries, all provisional and all numbers that the proposal chose: `worker.assign.interval` (2, s), `worker.assign.job_share_percent` (50, percent), `worker.assign.rebalance_amount` (20, loads), `worker.assign.reach_distance` (30, cells). The entries `worker.switch.window_time` and `worker.idle.time` lose the key `question`; `worker.switch.window_time` keeps its identifier, and its note states that it is also the look-back of the supply. None of these times is a scaled duration: the waiting times of a worker are not scaled (item `Q-F3-004`).

**Glossary.** New: "automatic assignment", "assigned worker", "free worker", "supply", "reach", "release order", "job". Changed: "idle" (a free worker with no work), "switch order" (it sends only idle and free workers and assigns the worker sent), "priority list".

**Rules of the five rule files.** None; the rule file that `PLAN.md` names for §9.4 states the rules. All counts are whole numbers of loads, and the order of the workers is fixed, as §19.4 requires.

**Still unclear.**

1. Which workers does the automatic assignment leave alone, and how does a worker come back to it? Follow-up question `FQ-08`.
   1. Every worker that received an order naming its work is assigned and stays with that resource or structure until the work is complete or the player orders otherwise; a release order makes it free. Effect: what the player placed by hand stays for the whole match; the player gives workers back to the automatic assignment with one order.
   2. An order holds only for the named source or structure; when that source is empty or that structure is complete, the worker is free at once. Effect: fewer workers stay bound, and the automatic assignment has more workers to move; a player who wants ten workers on stone for the whole match must order them again at each new deposit.
   3. Every worker is free unless the player locks it with a lock order. Effect: the automatic assignment moves workers that the player placed by hand, unless the player took the extra step.
   Recommended: option 1. It is the reading of "without interfering in their strategic assignments of workers".
2. How many free workers help to build? Follow-up question `FQ-09`.
   1. Free workers take open jobs until half of the player's free workers are on jobs. Effect: construction is manned without an order, and at least half of the free workers keep gathering, so a large building order does not stop the income that pays for it.
   2. Every free worker takes a job while a job with a free work place is open. Effect: construction is as fast as possible, and gathering by free workers stops while much is queued.
   3. One free worker for each job. Effect: every job advances, slowly; the player adds workers by hand where speed matters.
   Recommended: option 1.
3. Does the automatic assignment move free workers that it placed earlier? Follow-up question `FQ-10`.
   1. Yes, one worker at each count while two supplies differ by more than 20 loads. Effect: the economy follows a change of need within seconds, for example after the player queues ten soldiers that cost food.
   2. No; a free worker stays where it was sent until its source is empty. Effect: only new and idle workers react to a shortage, so a shortage can last for minutes.
   Recommended: option 1; the owner asks for the highest output.
4. How far from the player's buildings does the automatic assignment send a worker? Follow-up question `FQ-11`.
   1. To sources in the player's zone, or within 30 cells of a building that stores the resource, and never into an enemy's zone. Effect: free workers do not walk across the map into enemy fire by themselves; a far source needs an order or a storage building near it.
   2. To every source the player has seen. Effect: no source is left unused, and free workers can walk into ground that an enemy holds.
   3. Only to sources in the player's zone. Effect: a player with no walls has a zone of 5 cells around its city center and almost no automatic gathering.
   Recommended: option 1.
5. What does the priority list do, and are time crystals part of the automatic assignment? Follow-up question `FQ-12`.
   1. The supply decides. The list decides between equal supplies and among the resources that queued work waits for, and it has a switch for each kind of work. Time crystals are counted like the four ordinary resources. Effect: the player steers by queuing work and by the list, and can keep free workers off a kind of work, for example off crystal outcroppings outside its walls.
   2. The list decides before the supply: free workers fill the first kind of work until it has no free work place, then the second. Effect: the player has full control and must change the list whenever the need changes; the owner's example of timber and food then needs the player's action.
   Recommended: option 1.
6. Does the demand count work that the player has not queued, such as the food of soldiers that the player will order later? Readings: (a) no, only what is queued; (b) the automatic assignment also keeps a reserve of each resource that the player sets. Effect of (b): one more setting for each resource. Recommended: (a). The supply already holds the stock, so the resource with the smallest stock is served first when nothing is queued.

---

## Q-GEN-027 Does a trade carrier move at unit speed, or does it have a speed of its own?

**The owner's words.** Chosen: Other. Own answer: "Slightly faster than all units except gliders . As speed that makes them pull away from troops but still vulnerable when in their range of attack"

**What they decide.** A trade carrier has a speed of its own, slightly above the speed of every unit other than a glider. This replaces the sentence of §8.8 "A carrier moves at unit speed on land (§10.5) and at water speed on water (§7.3)". The owner gave no number; the proposal chooses 125%, which is provisional.

**Change to `GDD.md`.**

§8.8, Trade carriers. Present: "A carrier moves at unit speed on land (§10.5) and at water speed on water (§7.3) (`Q-GEN-027`)." Proposed: "A carrier moves at 125% (provisional) of the speed that a unit has on the same ground: 2.5 cells per second on flat land, where a unit moves 2, and 5 cells per second in water, where a unit moves 4 (§10.5, §7.3, `FQ-13`). Hills and mud change its speed by the factors that hold for a unit. Consequence: a carrier draws away from soldiers that follow it, and it takes their hits while it is within their range (§10.2): a single that a carrier passes on flat land keeps it within its range of 5 cells for 10 s."

§21, Playtesting values. Present: "hit points and capacity of a trade carrier (§8.8)." Proposed: "hit points, speed (125% of unit speed) and capacity of a trade carrier (§8.8)."

§23, Economy, new row: "| Trade carrier speed | 125% of the speed of a unit on the same ground | provisional | §8.8 |".

**Parameters.** New entry `trade_carrier.move.speed_percent`, value 125, unit percent, status provisional. The note of `trade_carrier.unit.hit_points`, which states that a carrier has no speed entry, is removed.

**Glossary.** Changed: "trade carrier" (its speed).

**Rules of the five rule files.** None.

**Still unclear.**

1. How fast is a carrier in water, where a unit moves as fast as a glider flies? Follow-up question `FQ-13`.
   1. 125% of a unit's speed on every ground: 5 cells per second in water. Effect: a carrier draws away from pursuers on land and in water alike; in water it is faster than a glider, which flies 4 cells per second.
   2. 125% on land, and in water the speed of a unit, 4 cells per second. Effect: a boat never passes a glider; soldiers that swim after a boat keep up with it and destroy it, which the owner's words exclude for "all units".
   Recommended: option 1. "Except gliders" is read as: a glider need not be slower than a carrier.

---

## Q-GEN-028 Do soldiers without orders attack an enemy's trade carrier?

**The owner's words.** Chosen: option 1, the recommended option: a carrier is attacked only on an attack order.

**What they decide.** Case 1. The text of §8.8 stays, and the mark `Q-GEN-028` is removed. No parameter, glossary term or rule of the five rule files changes.

---

## Q-GEN-029 Does a third player who destroys a trade carrier set the price factors?

**The owner's words.** Chosen: Other. Own answer: "A third party raid on trade transport gives the other players opportunity to trade embargo which gives the punishment and advantage to each player affected . Like if player C destroys the player A's caravan, player A lost goods they get the price discount and C gets the 50% increase. But player B would get their resources back if their caravan didn't make the trade  and just returned with the original it sent out so they stay neutral in it but if player C got both trade transports then they A and B both get the discount and C gets two 50% increase in market price. Just make it consistent and consider ways this system could be gamed by cooperating players to rig the market so we can rebalance it to be game theoretically balanced and safe from collaborators being unallied and then destroying caravans of the other team a bunch until they have extreme market price lows then allying and using that to their team advantage or something like that. Need to consider exploit edge cases ."

**What they decide.**

1. A player who destroys a trade carrier, whether or not it is a party to the deal, can be put under a trade embargo. This replaces the sentence of §8.8 "Only a party to the deal sets these factors: a third player who destroys a carrier changes no prices".
2. The player whose carrier was destroyed lost goods and gets the price discount; the player who destroyed it gets the 50% increase.
3. A player whose carrier was not destroyed stays neutral: if its carrier did not make the trade, the carrier returns with the goods that it set out with.
4. A player who destroys both carriers of a deal gives both owners the discount and gets two increases of 50%.
5. The rule is to be consistent and safe against players who cooperate to lower market prices, and the owner names one such plan: two players who are not allied destroy each other's carriers many times until their prices are very low, then ally and use the low prices.

The owner asks for a design. It follows as rule text, then the ways to abuse it, then the open points.

**Change to `GDD.md`.**

§8.8, Trade carriers. Present: "The deal is complete when both are back." Proposed: "The deal is complete when both are back. If a carrier is destroyed before the two have swapped goods, the deal is cancelled: the other carrier turns back and returns the goods that it set out with to its market. If a carrier is destroyed after the swap, the other carrier goes on to its market."

§8.8, the paragraph "**Breaking a deal.**" Present: the paragraph from "A player who destroys the other side's carrier during an agreed trade pays the nonplayer market 1.5 times its shared prices when buying" to "so that breaking a deal has a cost."

Proposed:

> **Trade embargo.** The destroyer of a carrier is the player whose attack, charge or mutant dealt the damage that destroyed it. A player whose carrier was destroyed by another player while it carried goods has lost goods, and gains the right to declare a trade embargo against the destroyer. It makes no difference whether the destroyer is a party to the deal. Each owner of a destroyed carrier gains its own right, so a player who destroys both carriers of a deal faces two rights. A player whose carrier was not destroyed gains no right and pays no changed price. A right lasts 60 s (provisional), and the player uses it by one order at one of its markets (`FQ-14`).
>
> From its declaration an embargo has these effects.
>
> - **Increase.** For 10 minutes of match clock (§15.8) the destroyer pays the nonplayer market 1.5 times its shared prices when buying (provisional). Embargoes of several players against one destroyer multiply: two embargoes give 2.25 times (`FQ-15`).
> - **Discount.** For 10 minutes of match clock the player who declared pays the nonplayer market half its shared prices when buying (provisional), until what it has saved equals its loss. The loss is the value, at the shared prices of the moment of destruction, of the load that the carrier dropped, less the value of the part of that load that workers of the declaring player or of its teammates pick up. A player has at most one discount: a further embargo that it declares while a discount runs adds its loss to the amount and starts the 10 minutes again, and the factor stays one half (`FQ-16`).
> - **Lock.** For 30 minutes of match clock (provisional) the two players can make no deal with each other and cannot raise the cooperation level between them (§5.8, Teams and cooperation), and the destruction of a further carrier of the declaring player by the same destroyer gives no new right (`FQ-17`).
>
> Only the destruction of a carrier gives a right; damage that does not destroy it changes nothing. A carrier that no player's attack, charge or mutant destroyed, for example one that drowned or fell with collapsing ground, gives no right. Both factors change buying prices only. The stated reason for this counter (§2.2): the nonplayer market charges a player who raided a trade more and makes good the loss of the raided player, so that raiding trade has a cost.

§8.8, Shared prices, no drift. Present: "multiplied by the factor of Breaking a deal for a player it applies to." Proposed: "multiplied by the factors of a trade embargo for a player to whom they apply."

§15.2, list of reversible state. Present: "- Trade carriers, their loads, and players' price factors (§8.8)." Proposed: "- Trade carriers, their loads, trade offers, and the rights, price factors, saved amounts and locks of trade embargoes (§8.8)."

§18.10, Orders. Present: "make a trade deal (§8.8);" Proposed: "make, accept, refuse and withdraw a trade offer and declare a trade embargo (§8.8);".

§21, Playtesting values. Present: "the price factors after a destroyed trade carrier and how long they last;" Proposed: "the price factors of a trade embargo, how long they last, how long the right to declare lasts (60 s) and how long the lock lasts (30 minutes);".

§23, Economy. Present: "| Price factor after a destroyed trade carrier | 1.5× for the player who destroyed it, 0.5× for the player who lost it, on buying prices, for 10 minutes | provisional | §8.8 |". Proposed: "| Price factors of a trade embargo | 1.5× for the destroyer, multiplied for each embargo; 0.5× for the player who declared, until the saving equals the loss; on buying prices, for 10 minutes | provisional | §8.8 |". New rows: "| Embargo right time | 60 s | provisional | §8.8 |" and "| Embargo lock | 30 minutes | provisional | §8.8 |".

**Parameters.** The entries `trade.broken_deal.attacker_price_factor`, `trade.broken_deal.victim_price_factor` and `trade.broken_deal.price_time` keep their identifiers and values; their notes and `gdd_rows` follow the new row, and their key `question` is removed. New entries, provisional and chosen by the proposal: `trade.embargo.right_time` (60, s) and `trade.embargo.lock_time` (30, minutes). The four times are times of the market, which the match speed scales (item `Q-F3-004`).

**Glossary.** New: "trade embargo", "destroyer" (of a carrier), "loss" (of a raided player), "embargo right", "lock". Withdrawn: "breaking a deal".

**Rules of the five rule files.** F-SETUP.018 names the four time entries (item `Q-F3-004`). No other rule changes; the rule file of the market states the rules.

**Ways in which cooperating players could abuse the rule, and what the design does about each.**

| No. | Plan of the cooperating players | What the present text of §8.8 allows | What the proposed rule does |
|---|---|---|---|
| 1 | Buying and selling in turns. A player with the discount buys a resource at half price and sells it at the full price. In the price formula of §8.8, goods bought for the value \(V\) at half price sell again for \(2V\). | For 10 minutes the player doubles its goods with every pair of trades, without limit. One destroyed carrier with one unit of food is enough to start it. | The discount ends when the saving equals the loss. The most that the player gains is the value of the load that it lost. |
| 2 | The plan that the owner names. Two players who are not allied destroy each other's carriers many times, collect very low prices, then ally and use them. | Each destruction starts a new 10 minutes at half price; nothing stops the two from allying. | A player has one discount at most, and the factor never falls below one half. The saving is limited to the loss. The lock forbids a deal and a higher cooperation level between the two for 30 minutes from each declaration, so they cannot ally while a discount runs, and a new right against the same destroyer arises only after the lock. |
| 3 | Taking the load back. The raided player picks up the load that its own carrier dropped and still has the discount. | The player loses nothing and buys at half price. | The value of what the raided player or its teammates pick up is taken off the loss. A load that is picked up in full gives no discount. |
| 4 | Bait. A deal of one unit is agreed so that its carrier is destroyed. | The discount does not depend on the load. | The loss of a load of one unit is the value of one unit. |
| 5 | Sharing the load. The destroyer picks up the dropped load and keeps it; the raided player is made good by the discount; later the two share. | Possible without limit. | This is the remaining gain: for each ordered pair of players, at most the value of one carrier load in 30 minutes, paid by the nonplayer market. For those 30 minutes the two can make no deal with each other and cannot ally, so the goods cannot be passed on between them in that time. The capacity of a carrier (open, §21) and the lock time set the size of this gain; testing sets them so that it stays below what one worker gathers in the same time. |
| 6 | Avoiding the increase. The destroyer does not buy at the nonplayer market for 10 minutes, or lets a teammate buy and pass the goods on by a deal. | Possible. | Possible. The increase costs only a player who needs the market. See `FQ-18`. |
| 7 | Using the lock against another player. A player destroys a carrier so that the raided player can no longer trade or ally with it. | Does not arise. | The raided player decides whether it declares the embargo. If it does not, there is no lock, no increase and no discount. |
| 8 | Many destroyers. Several cooperating players each destroy one carrier of the same player, so that it collects several losses. | Several discounts follow each other. | The losses add up in one discount of one half. The gain is the gain of plan 5 for each destroyer, and each destroyer pays the increase and stands under a lock. |
| 9 | Rewind. A player rewinds to a moment before the raid. | The price factors are reversible state (§15.2). | The same: rights, factors, saved amounts and locks are reversible state, so the raid and the embargo are both undone. |

**Still unclear.**

1. Does the raided player declare the embargo, or does it apply by itself? Follow-up question `FQ-14`.
   1. The raided player declares it by one order within 60 s. Effect: the player chooses between the discount and the freedom to trade and ally with the destroyer for the next 30 minutes; a player who misses the 60 s gets nothing.
   2. It applies by itself in the tick of the destruction. Effect: no player misses it; a destroyer can force the lock on a player with whom that player wanted to ally.
   Recommended: option 1. The owner's words are "gives the other players opportunity to trade embargo".
2. How do two increases on one destroyer add up? Follow-up question `FQ-15`.
   1. They multiply: 2.25 times with two embargoes, 3.375 times with three. Effect: raiding several players at once makes the market very dear for the raider.
   2. They add: 2 times with two embargoes, 2.5 times with three. Effect: a milder rise.
   3. One increase of 1.5 times, and each further embargo starts its 10 minutes again. Effect: the cost of a second raid is time, not a higher price.
   Recommended: option 1. Each embargo is then one factor of its own, and the owner's words are "two 50% increase".
3. Is the discount limited to the loss? Follow-up question `FQ-16`.
   1. Yes: half price until the saving equals the loss, at most 10 minutes. Effect: the raided player is made good and gains nothing beyond it; plan 1 of the table is closed.
   2. No limit: half price for 10 minutes, as §8.8 states today. Effect: plan 1 of the table is open, and one raid can give a player goods without limit.
   3. Half price until the saving equals half the loss. Effect: a raided player always ends with a loss, and the gain of plan 5 is halved.
   Recommended: option 1.
4. Does an embargo also forbid deals and alliances between the two players? Follow-up question `FQ-17`.
   1. Yes, for 30 minutes of match clock. Effect: plan 2 of the table is closed; a player who declares an embargo against a future ally must wait 30 minutes to ally with it.
   2. Yes, only for the 10 minutes of the price factors. Effect: a shorter wait; the two can ally directly after the discount has ended.
   3. No. Effect: the two can ally while the discount runs, which is the plan that the owner names.
   Recommended: option 1.
5. Do the teammates of the destroyer pay the increase too? Follow-up question `FQ-18`.
   1. No, only the destroyer. Effect: plan 6 of the table stays open: a teammate buys for the destroyer.
   2. Yes, every player who is a teammate of the destroyer at the moment of the declaration. Effect: plan 6 is closed; a player pays for a raid that its teammate made.
   Recommended: option 1. The owner's words give the increase to the player who destroyed the carrier.
6. Who is the destroyer when the carrier dies by water that a player let in, or by ground that a player dug away? Readings: (a) nobody, and no right arises; (b) the player who opened the sluice or dug the ground. Effect of (a): a player can destroy carriers by flooding their route without an embargo. Effect of (b): the rule needs a record of who caused each flood and each collapse, which no other rule of the game keeps. Recommended: (a).

---

## Q-GEN-030 Do stone and metal outcroppings sit on an underground lode, as time crystal outcroppings do?

**The owner's words.** Chosen: Other. Own answer: "2 , but there are also balanced random pockets fully underground that can be found with tunnel exploration"

**What they decide.** Option 2: every outcropping, of stone and of metal too, sits on a lode of its material. This replaces the sentence of §15.5 "Stone and metal outcroppings (§8.1) sit on no lode". In addition the map holds pockets: deposits that lie fully underground, placed at random and balanced between the players, which a player finds by digging tunnels.

**Change to `GDD.md`.**

§15.5. Present: "Every time crystal outcropping sits on top of an underground lode that runs downward and grows larger at each deeper level, by the deposit rule of §8.5. Stone and metal outcroppings (§8.1) sit on no lode (`Q-GEN-030`). These are the only sources, and no source regrows: the total of time crystals on a map is fixed when the map is made. Consequence: an outcropping shows where a lode lies, while other geology stays hidden until dug (§18.5)."

Proposed: "Every outcropping, of time crystal, of stone and of metal (§8.1), sits on top of an underground lode of its material that runs downward and grows larger at each deeper level, by the deposit rule of §8.5. The map also holds pockets. A pocket is a deposit of stone, of metal ore or of time crystal that lies fully underground, with no outcropping above it; its size follows the deposit rule of §8.5 for its level. The map generator places the pockets at random and gives every player's share (§3.2) the same number of pockets of each material at each level. A pocket is found only under ground: by a tunnel that reaches it (§18.5) or by the prospecting research item (§8.6). Outcroppings, lodes and pockets are the only sources of time crystals, and no source regrows: the total of time crystals on a map is fixed when the map is made. Consequence: an outcropping shows where a lode lies, while pockets and other geology stay hidden until dug (§18.5)."

§8.5, after "Deposits have finite quantities." Proposed new sentence: "Every stone outcropping and every metal outcropping sits on a lode, and further deposits lie in pockets fully underground (§15.5)."

§3.2, Map generation. Present: "On a balanced map, the shares differ in shape, but each holds identical amounts of every resource, water included". Proposed: the same sentence with ", the lodes and the pockets (§15.5) included" added after "water included".

§21, Playtesting values. Present: "- How much each wild source holds, and whether any wild source other than time crystal regrows (§8.1, §15.5)." Proposed: the same item with ", and the number and the levels of the pockets in each player's share" added before "(§8.1, §15.5)".

§23, Values defined elsewhere, new row: "| Pockets in each player's share | — | open | §15.5 |".

**Parameters.** New entry `map.pocket.share_count`, without a value, status provisional. `W7-map-generation.md` states the placing.

**Glossary.** New: "pocket". Changed: "lode" (under every outcropping), "outcropping".

**Rules of the five rule files.** None.

**Still unclear.**

1. Which materials have pockets, and how are pockets placed on a symmetric map? Follow-up question `FQ-19`.
   1. Stone, metal ore and time crystal; on a symmetric map the pockets of every share lie at the same places of the share, and on a balanced map at random places with the same numbers. Effect: digging tunnels can find any of the three; on a symmetric map a player who finds its own pocket knows where each enemy's lies.
   2. Stone and metal ore only. Effect: every time crystal lies under an outcropping that all players see, so no player gains crystals that the others could not have known of.
   3. As option 1, and on a symmetric map each share has its pockets at random places of its own. Effect: finding a pocket tells nothing about the enemy's; the map is then symmetric in everything but its pockets.
   Recommended: option 1. The owner's "2" speaks of all three materials, and a symmetric map is defined by equal shares (§3.2).

---

## Q-GEN-031 Can a player build in the zone of control of a teammate?

**The owner's words.** Chosen: Other. Own answer: "Selectable by player what level of cooperation. It's risky because they can defect from alliance and have mixed bases at war"

**What they decide.**

1. Each player selects its level of cooperation. Whether a teammate can build in a player's zone follows from the level chosen. Neither option of the question is chosen.
2. A player can defect from an alliance during the match.
3. After a defection the buildings of the two players can stand mixed in one base, and the two are at war.

Points 2 and 3 replace the reading of §5.8 that teams are fixed at match setup for the whole match. The owner's answer to `Q-GEN-029` speaks in the same way of players "being unallied" and "then allying". The design below is written for the recommended readings; the owner stated neither the levels nor how a level changes.

**Change to `GDD.md`.**

§5.8, Teams. Present: "**Teams.** Match setup can put players in teams. An enemy of a player is every player who is not on its team; a teammate is not an enemy. A teammate cannot build in another teammate's zone of control (`Q-GEN-031`). Teammates share sight (§10.6), cannot harm each other, pass each other on wall tops, in breaches and on open ground (§5.1, §5.7, §10.5), and win together. Each teammate keeps its own zone of control, economy and time crystals."

Proposed:

> **Teams and cooperation.** Each player holds a cooperation level toward each other player, and chooses it: war, alliance or shared ground. War is the lowest level and shared ground the highest (`FQ-20`). The level in force between two players is the lower of the two levels that they chose toward each other. Match setup can put players in teams: the players of a team start with the level alliance toward each other, and every other pair of players starts at war. During the match a player raises or lowers its level toward another player by one order. A raise comes into force when the other player has chosen a level at least as high. A lowering comes into force at once, and both players see a notice of it (`FQ-21`). A raise is refused if it would leave no two players at war among the players that are not eliminated (`FQ-22`), and while a lock of a trade embargo holds between the two (§8.8).
>
> A teammate of a player is every player with whom alliance or shared ground is in force. Every other player is its enemy. The team of a player is the player and its teammates. Teammates share sight (§10.6), cannot harm each other, pass each other on wall tops, in breaches and on open ground (§5.1, §5.7, §10.5), and win together (Victory, above). Each teammate keeps its own zone of control, economy and time crystals.
>
> **Building in a teammate's zone.** With alliance in force, neither player can build in the other's zone of control. With shared ground in force, each can build in the other's zone every building type except a city center and a time tower (`FQ-23`).
>
> **Defection.** When the level between two players falls to war, each keeps its units and buildings where they stand, also those in the other's zone of control, and the two are enemies from that moment. A building that stands in an enemy's zone keeps working and gives its owner no zone there. Consequence: shared ground lets two bases grow into one, and a teammate who defects then holds towers and soldiers inside the other's walls.

§5.8, Victory. Present: "In a match of two players, eliminating the enemy wins. In a match of more than two, it eliminates only that enemy, and the last player, or the last team with a player, not eliminated wins." Proposed: "In a match of two players, eliminating the enemy wins. In a match of more than two, it eliminates only that enemy. The match ends when every player that is not eliminated is a teammate of every other player that is not eliminated, or when one player is left. Those players win, and with them every eliminated player that is a teammate of all of them (`FQ-22`)."

§5.8, first sentence. Present: "A player's zone of control is the ground where that player can build and no enemy can build." Proposed: "A player's zone of control is the ground where that player can build and no enemy can build; a teammate can build there only with shared ground in force (Teams and cooperation, below)."

§15.2, list of reversible state, new item: "- The cooperation levels that the players chose (§5.8)."

§18.10, Orders. Present: "surrender and pause (§5.8);" Proposed: "surrender, pause, and set the cooperation level toward a player (§5.8);".

**Parameters.** None.

**Glossary.** New: "cooperation level", "war", "alliance", "shared ground", "defection". Changed: "teammate", "enemy", "team" (defined by the level in force, which can change during a match).

**Rules of the five rule files.** `F3-parameters-match-setup.md`: F-SETUP.008 stays (`setup.team` is the division at the start). F-SETUP.009 changes: two players are teammates when the level in force between them is alliance or shared ground; the rule reads a new state value in place of `setup.team`. New state value `match.cooperation`, one of war, alliance and shared ground for each ordered pair of players, reversible; a new rule of match setup sets it from `setup.team` (alliance for two players of one team, war for every other pair). Section 4 and section 8 of the file gain the value. The command that changes a level and its rejections are rules of `S5-zone-victory.md`. F-SETUP.004 stays: a setup still needs two teams. F-SETUP.034 (messages to the team) reads the changed F-SETUP.009 and needs no change of text.

**Still unclear.**

1. Which cooperation levels exist? Follow-up question `FQ-20`.
   1. War, alliance, shared ground. Alliance gives what §5.8 gives teammates today; shared ground adds building in each other's zone. Effect: two decisions for a pair of players, to ally and to open their ground.
   2. As option 1, with a level truce between war and alliance: the two cannot attack each other and share nothing. Effect: neighbours can agree peace without showing each other their bases.
   3. As option 1, with a level above shared ground at which the two also draw on each other's storage. Effect: full sharing; a defecting teammate can first spend the other's resources.
   Recommended: option 1. The question was about building in a teammate's zone; these are the fewest levels that answer it.
2. Does a lowering come into force at once? Follow-up question `FQ-21`.
   1. At once, with a notice to both players. Effect: a player can attack a teammate without warning, with units that already stand inside the other's walls. This is the risk that the owner names.
   2. After a notice time, for example 60 s, in which both see the notice and the level still holds. Effect: both players can move their units and close their gates before the war starts; a surprise is not possible.
   Recommended: option 1.
3. How does a match end when alliances can be made during it? Follow-up question `FQ-22`.
   1. The match ends when all players that are not eliminated are teammates of each other; a raise that would make them so is refused. Effect: an alliance can win together, but only after every player outside it is eliminated; players cannot end a match by all allying.
   2. Only the teams of match setup can win together. Alliances made during the match give sight and passage, and the match ends only when the players that are not eliminated were one team at match setup or one player is left. Effect: every alliance made in play must end in a defection.
   3. Match setup offers the match rule fixed teams; when it is on, no level changes during the match. Effect: a group can play with teams that cannot defect; with the rule off, option 1 holds.
   Recommended: option 1. Option 3 can be added later without a change of option 1.
4. Which buildings can a teammate place on shared ground? Follow-up question `FQ-23`.
   1. Every building type except a city center and a time tower. Effect: each ring has the anchors of one player, so the zone rules of §5.8 need no rule for two players' anchors in one ring.
   2. Every building type. Effect: a teammate can anchor a zone of its own inside the other's ring; after a defection the ring belongs to two players, and the rule of §5.8 for overlapping zones decides cell by cell.
   Recommended: option 1.
5. Does a rewind undo a change of level? Readings: (a) yes, the levels are reversible state; (b) no, they are kept in the ledger. Effect of (a): a rewind to a moment before a defection restores the alliance, and the defector must defect again. Effect of (b): a defection stands whatever is rewound, and units restored inside an ally's walls are at war there at once. Recommended: (a), the rule of §15.2 for every order.
6. What happens to units that stand inside a tower of the other player at a defection? Recommended reading: no rule of the GDD lets a unit enter a teammate's tower, so the case does not arise; the question returns if such a rule is added.

---

## Q-GEN-032 Does the elimination countdown run from the start of a match?

**The owner's words.** Chosen: option 3, the recommended option: the countdown starts when a player loses its last city center and, at the start of a match, when its starting glider has landed.

**What they decide.** Case 1. The text of §5.8 stays, and the mark `Q-GEN-032` is removed. The entry `match.elimination.countdown_time` loses the key `question`; its note stays. Item `Q-F3-004` makes the countdown a scaled duration.

---

## Q-GEN-033 What does the victory condition Annihilation change?

**The owner's words.** Chosen: option 2, which is not the recommended option: "Annihilation is removed as a choice, because Standard contains it."

**What they decide.** Match setup offers no victory condition. Every match is played by the rule that §5.8 calls Standard. The sentences of §5.8 that were written for option 1 are removed.

**Change to `GDD.md`.**

§5.8, Victory conditions. Present: "**Victory conditions.** Match setup offers two victory conditions. **Standard** is the rule above. Under **Annihilation**, a player is eliminated only when every one of its units and buildings has been destroyed, or when it surrenders; a time tower built on ruins and the countdown do not eliminate (`Q-GEN-033`)." Proposed: the paragraph is removed.

§5.8, Players without a time tower. Present: "A player who has no time tower is eliminated when every one of its units and buildings has been destroyed, as under Annihilation (below), or by the countdown." Proposed: "A player who has no time tower is eliminated when every one of its units and buildings has been destroyed, or by the countdown."

No other section of `GDD.md` names Annihilation.

**Parameters.** None.

**Glossary.** Withdrawn: "Annihilation", "Standard" and "victory condition" as a choice of match setup.

**Rules of the five rule files.** `F3-parameters-match-setup.md`: F-SETUP.001 loses the setup value `victory_condition`, so a setup that holds it is rejected as a value under another name. F-SETUP.016 is withdrawn. The state value `setup.victory_condition` is removed from section 4, and act (g) of F-SETUP.002 no longer sets it. Every test case whose setup holds `victory_condition` loses that value, and the cases of F-SETUP.016 are removed. `N1-protocol-server-bridge.md`: no rule states the value; the base setup of its test cases, which holds it, is corrected. The text of the open question `Q-N1-002`, which lists "the victory condition" among the options of a match, is corrected by the task that records the answers.

**Still unclear.** Nothing.

---

## Q-GEN-034 Can a player that still has a time tower rebuild a time tower on the ruins of its own?

**The owner's words.** Chosen: option 1, the recommended option: a player may rebuild a time tower on the ruins of its own time tower whatever time towers it has, and then recovers the crystals in the ruins.

**What they decide.** Case 1. The rule stays. Its sentence in §15.7 is worded anew by item `Q-GEN-024` ("A player may do this on the ruins of an enemy's time tower (§5.8) and on the ruins of its own time tower, whatever time towers it has"), because the owner's answer to `Q-GEN-024` lets the ruins be mined; the mark `Q-GEN-034` is removed. The first sentence of §15.7, "A player may build a time tower on clear ground only while it has none", stays.

---

## Q-GEN-035 Does one converted city center or time tower of an eliminated player give the whole area its ring encloses?

**The owner's words.** Chosen: option 1, the recommended option.

**What they decide.** Case 1. The text of §5.8 stays, and the mark `Q-GEN-035` is removed.

---

## Q-GEN-036 Does every generated map have a number from which the generator makes the same map again?

**The owner's words.** Chosen: option 1, the recommended option: a generated map has a number that the players see and can enter at match setup to play the same map again.

**What they decide.** Case 1. The sentence of §3.2 stays, and the mark `Q-GEN-036` is removed. Item `Q-F3-010` adds to the same sentence what the number stands for.

---

## Q-GEN-037 Does a rewind give a player its used pauses back?

**The owner's words.** Chosen: option 1, the recommended option: the pauses a player has used are kept in the ledger.

**What they decide.** Case 1. The text of §19.5 stays, and the mark `Q-GEN-037` is removed. The entry `match.pause.player_count_max` loses the key `question`. The lines `Question: Q-GEN-037` are removed from F-STATE.005 and F-SNAP.017 of `F2-state-snapshots.md` and from F-SETUP.026 and F-SETUP.041 of `F3-parameters-match-setup.md`; the rules do not change. Items `Q-F3-006` and `Q-F3-011` add two values of the pause to the ledger.

---

## Q-GEN-038 Does water that covers a tower, a wall or a gate completely damage it and stop it working?

**The owner's words.** Chosen: Other. Own answer: "No , walls and towers don't lose hp from water but each level of a tower below water is no longer counting toward housing for population. A tower can still fire if it's top is above water"

**What they decide.**

1. Water never takes hit points from a wall or a tower. This replaces the sentence of §6.6 "The rule holds for every building type of §16, towers, walls and gates included".
2. Each level of a tower that is below water gives no housing.
3. A tower fires while its top is above water.

**Change to `GDD.md`.**

§6.6. Present: "A building, underground or on the surface, that water covers completely loses 50% of its maximum hit points once per flooding (provisional) and stops working. Water covers a building completely when it stands as deep as the building's height in levels (§16). The rule holds for every building type of §16, towers, walls and gates included (`Q-GEN-038`). It works again only after the water is drained (§7.9) and the building repaired. Water that does not rise over the building's top does it no harm." Proposed: "An ordinary building, underground or on the surface, that water covers completely loses 50% of its maximum hit points once per flooding (provisional) and stops working. Water covers a building completely when it stands as deep as the building's height in levels (§16). It works again only after the water is drained (§7.9) and the building repaired. Water that does not rise over the building's top does it no harm. Towers, walls and gates lose no hit points from water, however deep it stands; §4.4 states what water changes for a tower."

§4.4, new paragraph after "Room inside": "**Towers in water.** Water does not damage a tower. A level of a tower is below water when the water in a cell of the tower's footprint or next to it stands as high as the top of that level. A level below water gives no housing: the tower's housing is the number of its levels that are not below water, plus 1. A tower whose top position is below water gives no housing and cannot fire. A tower whose top position is above water fires as on dry ground (§4.5). The room inside falls with the housing: the units inside stay, and no unit enters while the tower holds as many soldiers and workers as its lowered room or more (`FQ-24`). When the water falls, the housing returns."

§4.4. Present: "If a tower is destroyed, its housing is lost. Existing workers and soldiers stay alive, and the player cannot recruit while population exceeds the new cap (§9.3)." Proposed: "If a tower is destroyed, or while water covers some of its levels, that housing is lost. Existing workers and soldiers stay alive, and the player cannot recruit while population exceeds the new cap (§9.3)."

§5.7, first paragraph. Present: "Burial destroys only ordinary buildings (§6.3); flooding acts on a structure that water covers completely (§6.6)." Proposed: "Burial destroys only ordinary buildings (§6.3); flooding damages only an ordinary building that water covers completely (§6.6), and never a tower, a wall or a gate."

§6.6, consequence: no change.

§21, Playtesting values. Present: "- Damage to a building that water covers completely, 50% (§6.6); height in levels of each ordinary building (§16)." Proposed: "- Damage to an ordinary building that water covers completely, 50% (§6.6); height in levels of each ordinary building (§16)."

§23. Present: "| Flooded building | loses 50% of maximum hit points once per flooding, when water covers it completely | provisional | §6.6 |". Proposed: "| Flooded building | an ordinary building loses 50% of maximum hit points once per flooding, when water covers it completely; towers, walls and gates lose none | provisional | §6.6 |". Present: "| Tower housing | height + 1; also the most soldiers and workers the tower holds in its lower levels | settled | §4.4 |". Proposed: "| Tower housing | levels not below water + 1, and 0 when the top position is below water; also the most soldiers and workers the tower holds in its lower levels | settled | §4.4 |".

**Parameters.** The entry `building.flood.damage_percent` loses the key `question`; its note states that it holds for ordinary buildings. No new number.

**Glossary.** Changed: "housing" (levels below water do not count), "flooding" of a building (ordinary buildings only). New: "ordinary building" if the glossary does not hold it: every building type of §16 except the tower, the wall and the gate.

**Rules of the five rule files.** None.

**Still unclear.**

1. What happens to the units inside the flooded levels of a tower, and does a gate under water work? Follow-up question `FQ-24`.
   1. The units inside stay and take no damage; no further unit enters while the tower holds more than its lowered room. A gate under water opens and closes as on dry ground. Effect: flooding a tower takes housing from its owner, which stops recruiting above the new cap, and it kills nobody inside.
   2. The units in the levels below water are flooded units (§7.6): after 7 s they lose 10 hit points per second until they leave the tower. A gate under water does not move. Effect: flooding becomes a weapon against the garrison of a low tower and against a gate, which the owner's "No" excludes for hit points of the structures but does not state for units.
   Recommended: option 1. The owner names one effect of water on a tower, the loss of housing.
2. Is a time tower a tower in this rule? Readings: (a) no, the rule names the tower of §4, and a time tower is an ordinary building that water covers and damages; (b) yes. Effect of (b): a time tower cannot be shut down by flooding. Recommended: (a); §16 lists the time tower as a building type of its own, and the answer speaks of housing and firing, which a time tower does not have.
3. Does "plus 1" stay while some levels are below water? Recommended reading: yes, while the top position is above water; the owner's words remove the levels below water only.

---

## Q-GEN-039 Is the damage of a siege brute to structures "full damage", or 4 times the damage of ordinary units as a number of its own?

**The owner's words.** Chosen: option 1, the recommended option: the rule is "full damage"; the 4 times is a result of the 25%.

**What they decide.** Case 1. The text stays, and the mark `Q-GEN-039` is removed in §21. The entries `structure.damage.brute_set_factor` and `structure.damage.ordinary_percent` lose the key `question`.

---

## Q-GEN-040 Does a spy have a food cost and a recruiting time of its own?

**The owner's words.** Chosen: option 1, the recommended option.

**What they decide.** Case 1. The text of §12.1 stays, and the mark `Q-GEN-040` is removed. The entries `spy.production.food_cost` and `spy.production.time` lose the key `question`. Item `Q-F1-004` adds a fourth ability, so a new spy can cost up to four time crystals.

---

# Questions of `F1-numbers-time-jobs.md`

## Q-F1-001 When two players give commands in the same tick, whose command is applied first?

**The owner's words.** Chosen: option 2, the recommended option: in tick n the player whose number is the remainder of n divided by the count of players comes first, and the others follow in ascending number.

**What they decide.** Case 1 for the rule file: F-TICK.008 stays, and the lines `Question: Q-F1-001` are removed from F-TICK.008 and F-JOBS.006. `GDD.md` gains the order.

**Change to `GDD.md`.** §19.4, third rule of determinism. Present: "The server applies each command at the start of its tick, in a fixed order by player and arrival, so simultaneous commands resolve the same way on replay." Proposed: "The server applies each command at the start of its tick, in a fixed order by player and arrival, so simultaneous commands resolve the same way on replay. The first player changes with every tick: in tick \(n\) the player whose number is the remainder of \(n\) divided by the count of players comes first, and the others follow in ascending number; the commands of one player are applied in the order of their arrival."

---

## Q-F1-002 How often do water flow and terrain settling update until the measurement fixes the interval?

**The owner's words.** Chosen: option 2, the recommended option: every 4 ticks, 5 updates per second.

**What they decide.** Case 1 for the rule file: F-TICK.027 and F-TICK.028 stay, and the lines `Question: Q-F1-002` are removed from them, from F-JOBS.006 and from A-CI.031 of `A1-automated-build.md`. The interval has a value from now on.

**Change to `GDD.md`.** §19.4, Slow systems. Present: "The interval is set by measurement in Phase 4 (§20)." Proposed: "The interval is 4 ticks, which gives 5 updates per second (provisional), until the measurement in Phase 4 (§20) sets it." §21, Technical values. Present: "- Water and terrain update interval (§19.4)." Proposed: "- Water and terrain update interval, 4 ticks (§19.4)." §23. Present: "| Water and terrain update interval | — | open | §19.4 |". Proposed: "| Water and terrain update interval | 4 ticks | provisional | §19.4 |".

**Parameters.** The entry `sim.slow_update.interval` receives the value 4 with the status provisional and loses `value_missing` and the key `question`. This is a balance change: one commit changes the entry and the row of §23. The test parameter files of `F1`, which hold 4 ticks, stay.

---

## Q-F1-003 How many soil slides does one tick process until the measurement fixes the number?

**The owner's words.** Chosen: option 3, which is not the recommended option: "500 slides, and only in the ticks in which terrain settling updates (`Q-F1-002`)."

**What they decide.** Soil slides are processed only in update ticks, at most 500 in each. With the interval of 4 ticks this is 2,500 slides per second. A soil slide is terrain settling. The rule file was written for option 1 and changes.

**Change to `GDD.md`.**

§19.4, Slow systems. Present: "Soil sliding (§6.3) processes at most a fixed number of slides per tick, in a fixed order, so that a large slide costs the same time per tick as a small one. The number is set by measurement (§21); the owner's answer of 2026-12-09 suggests 500 to 1,000." Proposed: "Soil sliding (§6.3) is terrain settling: slides are processed only in the ticks in which terrain settling updates, at most a fixed number in each such tick, in a fixed order, so that a large slide costs the same time per update as a small one. The number is 500 (provisional), which is 2,500 slides per second at an interval of 4 ticks, until the measurement sets it (§21)."

§6.3, Piles. Present: "Slides are processed in a fixed order and at most a fixed number per tick (§19.4), so a large slide spreads over several ticks." Proposed: "Slides are processed in a fixed order and at most a fixed number in each update of terrain settling (§19.4), so a large slide spreads over several updates and is seen sliding for several seconds."

§21, Technical values. Present: "- Soil slides processed per tick (§19.4)." Proposed: "- Soil slides processed in each update of terrain settling, 500 (§19.4)." §23. Present: "| Soil slides per tick | — | open | §19.4 |". Proposed: "| Soil slides per update of terrain settling | 500 | provisional | §19.4 |".

**Parameters.** The entry `soil.slide.tick_count_max` keeps its identifier, receives the value 500 with the status provisional, the unit "slides per update tick" and the new row name in `gdd_rows`, and loses `value_missing` and the key `question`. One commit changes the entry and the row of §23.

**Glossary.** Changed: "terrain settling" (it includes soil slides), "soil slide".

**Rules of the five rule files.** `F1-numbers-time-jobs.md`: F-TICK.029 changes. Present: "In `step_terrain` of every tick, whether or not the tick is an update tick, the soil slides that are due are processed … A soil slide is not terrain settling, and F-TICK.027 does not hold for it." Changed to: in `step_terrain` of an update tick (F-TICK.027) the soil slides that are due are processed in the order that `W4-soil.md` states until param:soil.slide.tick_count_max soil slides have been processed in that tick; in every other tick no soil slide is processed; a soil slide that is due and was not processed stays due; a soil slide is terrain settling. F-TICK.035 names the entry and does not change. Test cases 59 to 61 and case 90 are computed again; the script `spec/calc/F1.py` keeps `TEST_LIMIT` = 500. The lines `Question: Q-F1-003` are removed from F-TICK.029, F-JOBS.006 and A-CI.031. The rules change by the change procedure, tests first.

**Still unclear.** Nothing.

---

## Q-F1-004 How large is the block that a charge destroys when its count of blast cubes is not the cube of a whole number?

**The owner's words.** Chosen: Other. Own answer: "There is no rounding. There is only precise shapes available. Like a 3x3x7 column shaped charge for example". Notes: "I want to add two types of tech. First regular blasts which blow the soil out to land above ground on the surrounding tiles . And warp explosions which cost a time crystal and allow you to warp the entire selected blast area of soil to any position within your ZOC."

**What they decide.**

1. A charge has a precise shape, such as a column 3 cells wide, 3 cells deep and 7 levels high, and destroys exactly that shape. Nothing is rounded. This replaces the rule of §12.4 that a charge of \(v\) blast cubes destroys a block with the side \(\sqrt[3]{v}\). No option of the question is chosen.
2. Two kinds of explosion exist. A regular blast throws the soil out, and the soil lands above ground on the cells around the blast.
3. A warp explosion costs a time crystal and moves the soil of the whole selected blast area to any place in the player's zone of control.

**Change to `GDD.md`.**

§12.4, first paragraph. Present: "The spy divides it into charges of any size it chooses." Proposed: "The spy divides it into charges of the shapes that this section allows."

§12.4, the paragraph "**Blast size.**" Present: "**Blast size.** A charge of \(v\) blast cubes destroys a block \(\sqrt[3]{v}\) cells wide, \(\sqrt[3]{v}\) cells deep and \(\sqrt[3]{v}\) levels high, centred on the charge. The cubes inside it become open space. Their material lands as soil on the open cells around the blast and settles by the pile rule (§6.3); stone, metal ore and time crystal in the blast become soil too. Each structure loses the part of it inside the blast, and the support rule (§6.5) then decides whether the rest stands. A spy's full 343 cubes clear a block 7 cells wide, 7 cells deep, and 7 levels high: enough to bring down the largest structure and cave in a whole area. A charge of 1 cube clears one cube."

Proposed:

> **Charge shapes.** A charge has a shape: a box of whole cubes, \(a\) cells wide, \(b\) cells deep and \(c\) levels high. The player chooses each of the three numbers from 1 to 7 (provisional limit, `FQ-25`) and places the box in the world as an excavation volume is drawn (§18.9); the box must hold the cube in which the spy sets the charge. A charge uses \(a\,b\,c\) blast cubes and destroys exactly the cubes of its box. No number is rounded: a column 3 cells wide, 3 cells deep and 7 levels high uses 63 blast cubes and destroys those 63 cubes. A charge whose box holds more cubes than the spy has blast cubes left cannot be set. A spy's full 343 cubes clear a block 7 cells wide, 7 cells deep, and 7 levels high: enough to bring down the largest structure and cave in a whole area. A charge of 1 cube clears one cube.
>
> **Regular blast.** The cubes inside the box become open space. Their material is thrown out and lands as soil above ground: on the surface of the cells around the footprint of the box, one cube on each cell of the ring of cells next to the footprint, in a fixed order, then on the next ring outward, until every cube has landed (`FQ-26`). It then settles by the pile rule (§6.3). Stone, metal ore and time crystal in the blast become soil too. Each structure loses the part of it inside the blast, and the support rule (§6.5) then decides whether the rest stands.
>
> **Warp explosion.** The warp explosion is a researched spy ability, the fourth after stasis bombs (§12.2). A warp charge has a shape like every charge and uses the same blast cubes. Its explosion costs 1 time crystal, whatever its shape, drawn through the spy's crystal link (§12.2). When the player sets the charge, it chooses a target place in its own zone of control (§5.8). The cubes inside the box become open space, and nothing lands around the blast. The material arrives as soil at the target: the cubes of each column of the box are put down on the surface of the matching cell of a footprint of the same width and depth, and the soil then settles by the pile rule (§6.3). Stone, metal ore and time crystal in the blast become soil too, and a structure loses the part of it inside the blast, as in a regular blast. If, at the moment of the explosion, the target footprint does not lie wholly in the player's zone of control or holds a structure, the charge explodes as a regular blast and the crystal is not spent (`FQ-27`).

§12.2, Crystal link. Present: "Cloaking, phasing, and stasis bombs (§12.4) are each researched." Proposed: "Cloaking, phasing, stasis bombs and warp explosions (§12.4) are each researched." Present: "- The abilities are researched in order: cloaking, then phasing, then stasis bombs. A spy holding 1 crystal can cloak, 2 can also phase, and 3 can also set stasis bombs." Proposed: "- The abilities are researched in order: cloaking, then phasing, then stasis bombs, then warp explosions. A spy holding 1 crystal can cloak, 2 can also phase, 3 can also set stasis bombs, and 4 can also set warp charges."

§6.5, Collapse by explosives, and the last sentences of §12.4 ("a spy blows that column with a charge of 1 blast cube"): no change.

§18.10, Orders. Present: "cloak, phase, set a charge or a stasis bomb, and convert," Proposed: "cloak, phase, set a charge with its shape, as a regular blast or as a warp explosion with its target, set a stasis bomb, and convert,".

§21, Playtesting values, new item: "- Largest side of a charge, 7 cells and 7 levels (§12.4)." §23, Spies, gliders, time, new rows: "| Charge shape | a box of whole cubes, each side from 1 to 7 | provisional | §12.4 |" and "| Warp explosion | 1 crystal for each warp charge | settled | §12.4 |".

**Parameters.** New entries: `spy.charge.side_max` (7, cells and levels, provisional, a number that the proposal chose) and `spy.warp.crystal_cost` (1, crystals, settled by the owner's words "cost a time crystal").

**Glossary.** New: "charge shape", "regular blast", "warp explosion", "warp charge". Changed: "charge", "blast cube" (one blast cube destroys one cube of the box). Withdrawn: "blast size" as the cube root of the count.

**Rules of the five rule files.** `F1-numbers-time-jobs.md`: F-FIX.017 (the whole cube root) is withdrawn, because no rule of the GDD uses a cube root any more; its test cases are removed, and the line `Question: Q-F1-004` is removed from F-JOBS.006. If a session finds another rule that uses the whole cube root, F-FIX.017 stays and loses only its last sentence, "The formula of §12.4 uses the whole cube root".

**Still unclear.**

1. Which shapes can a charge have? Follow-up question `FQ-25`.
   1. Every box whose three sides are whole numbers from 1 to 7. Effect: 343 shapes; a spy can clear a column under one wall cell (1 × 1 × 7, 7 blast cubes) or a flat layer under a tower (4 × 4 × 1, 16 blast cubes); no charge reaches farther than the largest charge of today.
   2. Every box of whole numbers with no limit of a side, up to 343 cubes. Effect: a line 1 cell wide, 1 level high and 343 cells long is one charge; one spy can open the ground under a whole wall at once.
   3. A fixed list of shapes that the interface offers, for example cubes of side 1 to 7 and columns 1 × 1 and 3 × 3 of every height. Effect: fewer choices to learn; a shape that is not on the list cannot be used.
   Recommended: option 1. It is "precise shapes" with the reach of the present largest charge.
2. Where does the soil of a regular blast land when the blast is under ground, and is the regular blast a research item? Follow-up question `FQ-26`.
   1. Always on the surface above, around the footprint of the box; the regular blast needs no research, as today. Effect: every blast, also one deep under ground, leaves a ring of soil on the surface that shows where it was; soil that lands beside an ordinary building can cover it (§6.3).
   2. On the surface when the box reaches the surface; otherwise in the open space next to the box. Effect: a blast in a tunnel fills the tunnel beside it with soil and shows nothing on the surface.
   3. As option 1, and the regular blast is a research item that a player must research before its spies set charges. Effect: spies have no explosive use until the item is researched.
   Recommended: option 1. The owner's words are "land above ground on the surrounding tiles". They call both kinds "tech"; the regular blast is the ability that every spy has today, so only the warp explosion is written as a new research item.
3. What arrives at the target of a warp explosion, and what can stand at the target? Follow-up question `FQ-27`.
   1. Every cube arrives as soil; the target footprint must lie in the player's zone and hold no structure; units at the target stand on the new surface. Effect: a warp explosion is a way to bring a hill of soil into the player's own base in one moment, for a ramp or a dam, and it leaves no pile at the blast. It does not bring stone, ore or crystal home.
   2. Each cube arrives as its own material. Effect: one crystal moves up to 343 cubes of ore or of time crystal into the player's base without mining, which is worth far more than the crystal.
   3. As option 1, and the target may hold structures and units: the soil lands on them. Effect: a player can bury its own ordinary buildings, and units in its zone, an enemy's included, under up to 7 levels of soil.
   Recommended: option 1. The owner's words are "the entire selected blast area of soil".

---

## Q-F1-005 Does a parallel job read the world as it was at the end of the previous tick, or as it is when its rule is evaluated in the present tick?

**The owner's words.** Chosen: option 2, the recommended option.

**What they decide.** Case 1 for the rule file: F-JOBS.003 stays, and the lines `Question: Q-F1-005` are removed from F-JOBS.003 and F-JOBS.006. The sentence of `GDD.md` changes, as the question announced.

**Change to `GDD.md`.** §19.4, fourth rule of determinism. Present: "A job — for example the water flow of one map region — reads the state of the previous tick and writes only its own region." Proposed: "A job — for example the water flow of one map region — reads the state as it is at the moment at which the jobs of its rule start, with what the earlier steps of the same tick changed, and writes only its own region. No job reads what another job of the same rule writes."

---

# Questions of `F2-state-snapshots.md`

## Q-F2-001 Does the server keep the commands that a rewind discards, so that a match recording can show the match with its rewinds?

**The owner's words.** Chosen: option 2, the recommended option.

**What they decide.** Case 1 for the rule file: F-SNAP.017, F-SNAP.018 and F-SNAP.019 stay and lose the lines `Question: Q-F2-001`.

**Change to `GDD.md`.** §19.5. Present: "Commands after \(t\) are discarded, because the players act again from the restored world." Proposed: "Commands after \(t\) are discarded, because the players act again from the restored world. A discarded command is never applied again. The server keeps it in a separate list, together with a record of each rewind: the tick in which it was carried out and the tick to which it went. A match recording can therefore show the match with its rewinds."

---

## Q-F2-002 After one player's rewind, can another player rewind further back than 10 minutes before the latest moment that the match had reached?

**The owner's words.** Chosen: option 2, the recommended option: the server keeps the snapshots of 10 minutes for each player of the match.

**What they decide.** Case 1 for the rule file: F-SNAP.007 stays and loses the line `Question: Q-F2-002`, as does F-SNAP.017.

**Change to `GDD.md`.** §19.5. Present: "It saves a snapshot of the reversible state every 10 s (provisional) and keeps those of the last 10 minutes of game time." Proposed: "It saves a snapshot of the reversible state every 10 s (provisional) and keeps those of the last 10 minutes of game time for each player of the match: 20 minutes in a match of 2 players, 80 minutes in a match of 8." Present: "One rewind goes back at most 10 minutes from the moment of its request, because that is a player's whole allowance (§15.4), so no rewind needs a snapshot older than 10 minutes of game time." Proposed: "One rewind goes back at most 10 minutes from the moment of its request, because that is a player's whole allowance (§15.4). Rewinds of several players that follow each other go back at most the sum of their allowances, which is the time whose snapshots the server keeps." §23. Present: "| Snapshots | every 10 s, kept for the last 10 minutes of game time | provisional | §19.5 |". Proposed: "| Snapshots | every 10 s, kept for the last 10 minutes of game time for each player of the match | provisional | §19.5 |".

**Parameters.** The entry `snapshot.keep.window_time` loses the key `question`; its note states the rule without the words "for the recommended option".

---

## Q-F2-003 Is a command that a player gave before the player saw a rewind carried out in the restored world?

**The owner's words.** Chosen: option 1, the recommended option: such a command is not carried out.

**What they decide.** Case 1 for the rule files: F-SNAP.021 and F-SNAP.017 of `F2-state-snapshots.md` and N-SERVER.010 and N-FFI.011 of `N1-protocol-server-bridge.md` stay and lose the lines `Question: Q-F2-003`; section 10 of `N1-protocol-server-bridge.md` loses the words "(written for the recommended option)" for this question (`STATUS.md`, line of `PP1-05i`).

**Change to `GDD.md`.** §19.5, after the sentences proposed in item `Q-F2-001`, new sentence: "A command that a player gave before its game showed the rewind is not carried out: the server rejects every command that waited during the tick of the rewind, that reached it during the rewind, or that a client sent before it received the first view after the rewind." Item `Q-F2-004` makes "during the rewind" last up to 10 s.

---

## Q-F2-004 After a rewind, do the players see and hear again the events of the game time that the server replays?

**The owner's words.** Chosen: option 2, which is not the recommended option: "The events of the replayed ticks are shown again." Notes: "If I'm understanding this correctly you rewind farther back that the time requested then replay ten seconds of the last to get up to the point the person rewound to then play starts again from there ." The owner's text under `Q-A1-001` speaks of the same subject and is treated as a statement on this question: "But It doesn't have to replay those ten seconds over 0.5s , it can just display the ten seconds to the players before their control starts again. That would be a reasonable effect for game immersion."

**What they decide.**

1. The events of the replayed ticks are shown again.
2. The server need not compute the replay within 0.5 s. It displays the replayed game time, up to ten seconds, to the players, and their control starts again after it.
3. The owner calls this effect reasonable for immersion. It replaces the sentence of §15.4 "the world stops only for the short time the server needs to restore it, at most about 0.5 s" and the sentences of §19.4 and §19.5 that give the replay "at most 0.5 s".

**Change to `GDD.md`.**

§15.4, Request. Present: "There is no waiting pause: the world stops only for the short time the server needs to restore it, at most about 0.5 s (§19.5), and every player sees a notice of the rewind and of who made it." Proposed: "There is no waiting pause before a rewind. When a rewind is carried out, every player sees a notice of the rewind and of who made it. The server restores the last snapshot before the moment to which the rewind goes and then shows every player the game time from that snapshot up to that moment, at most 10 s, at the speed of play, with everything that was seen and heard in that time (§19.5). This is the shown replay. No player gives orders during it. Play starts again, and the players' control with it, at the moment to which the rewind goes."

§19.4, Speed requirement. Present: "The server must step the simulation at least 20 times faster than real time with no rendering. A rewind replays up to 10 s of recorded game time from the nearest snapshot (§19.5), which then takes at most 0.5 s." Proposed: "The server must step the simulation at least 20 times faster than real time with no rendering. A rewind does not need this speed, because its replay is shown at the speed of play (§19.5). The requirement stays as the measure by which the largest map and the population are set (§3.2, §21) (`FQ-29`)."

§19.5. Present: "A rewind replays at most 10 s of game time, at most 0.5 s at the required speed (§19.4)." Proposed: "A rewind replays at most 10 s of game time. The server computes the replayed ticks at the speed of play, one tick in the real time of one tick, and sends every player its view and the events of each replayed tick, so that the players see and hear that time again (§15.4). During the shown replay the server rejects every command of a client except a pause (§5.8). A server that runs without clients, in a test or in a match between computer players, computes the replayed ticks without waiting."

§15.6: no change.

**Parameters.** None. **Glossary.** New: "shown replay". Changed: "rewind" (it ends with the shown replay), "replayed tick" (its events reach the views).

**Rules of the five rule files.**

- `F2-state-snapshots.md`: F-SNAP.022 changes. Present: "an event that a rule reports to the view is not reported: the view of no player receives it." Changed to: an event that a rule reports to the view is reported in a replayed tick as in every other tick. Its test cases change. F-SNAP.015 stays: no value of the ledger changes in a replayed tick, so the match clock does not run during the shown replay. F-SNAP.021 stays; the time "during the rewind" now holds the shown replay. The lines `Question: Q-F2-004` are removed from F-SNAP.022 and F-SNAP.017.
- `N1-protocol-server-bridge.md`: N-SERVER.012, the order of the acts between two ticks, changes: after each replayed tick a server that is started with clients sends the views with the events of that tick and waits for the due time of the next tick, as after every other tick; a server that is started without clients does not wait. N-SERVER.014, which sends views, holds for replayed ticks. The view of a replayed tick carries a mark that it is replayed, so that a game can show that control is off; `N2-player-views.md` states it. N-SERVER.010 stays.
- `A1-automated-build.md`: A-CI.030 stays. Its speed mode runs without clients, so the real time of a rewind inside a window is the computing time, as before.

**Still unclear.**

1. How long is the shown replay? Follow-up question `FQ-28`.
   1. As long as the game time between the restored snapshot and the moment of the rewind: from 0 s to just under 10 s, by where the snapshot lies. Effect: after some rewinds play starts again at once, after others the players watch up to 10 s; on average 5 s. The server computes nothing that it does not need.
   2. Always the last 10 s before the moment of the rewind. The server restores an earlier snapshot where needed, computes forward without showing, and shows 10 s. Effect: every rewind has the same lead-in of 10 s, also a rewind of 5 s, so all players wait 10 s of real time at each rewind. Near the start of a match the lead-in is shorter.
   3. A fixed shorter time, for example the last 3 s. Effect: a short lead-in that is the same for every rewind; a snapshot interval of 10 s does not fit it, so the server computes up to 7 s without showing.
   Recommended: option 1. It is the reading of "replay ten seconds of the last to get up to the point the person rewound to", in which the ten seconds are the most that a snapshot interval allows.
2. Can a player pause during the shown replay? The point is part of `FQ-30` (item `Q-F3-008`). Recommended reading: yes; the proposed sentence of §19.5 excepts the pause.
3. Can players send text messages during the shown replay? Recommended reading: yes. A message is a direct request and no command (F-SETUP.032), and it changes nothing in the world.
4. Does the speed requirement of §19.4 stay? See item `Q-A1-001` and `FQ-29`.

---

# Question of `A1-automated-build.md`

## Q-A1-001 On which computer and with which match does the automated build measure that the server steps the simulation at least 20 times faster than real time?

**The owner's words.** Chosen: Other. Own answer: "2. But It doesn't have to replay those ten seconds over 0.5s , it can just display the ten seconds to the players before their control starts again. That would be a reasonable effect for game immersion."

**What they decide.**

1. The text after "2." speaks of the replay after a rewind. It is the owner's statement on `Q-F2-004` and is applied there.
2. The leading "2." is read as option 2 of this question, the recommended option: the automated build measures the speed on its Linux machine with a recorded match of its own, on the largest map and with the largest count of players that match setup allows. Case 1: A-CI.030 and A-CI.042 stay and lose the lines `Question: Q-A1-001`, as does A-CI.031.
3. The same words remove the reason that §19.4 gives for the requirement: the replay of a rewind no longer has to end within 0.5 s. Whether the requirement of 20 times real time stays is the doubt of this item, recorded as `FQ-29`.

**Change to `GDD.md`.** The sentences of §19.4 and §19.5 are stated in item `Q-F2-004`. §19.7 does not change. §23: the row "Server speed requirement | 20 times real time, with no rendering | settled | §19.4" stays until `FQ-29` is answered.

**Parameters.** The entry `sim.server.speed_factor` stays and cites `FQ-29` in place of `Q-A1-001`.

**Rules of the five rule files.** A-CI.030, A-CI.031 and A-CI.042 of `A1-automated-build.md`: no change of text.

**Still unclear.**

1. Does the server still have to compute 20 times faster than real time, now that a rewind shows its replay at the speed of play? Follow-up question `FQ-29`. The answer "2." may have been meant for `Q-F2-004` alone; both readings leave the rule of the automated build as it is written, so the doubt concerns only the requirement itself.
   1. The requirement stays, measured as option 2 of `Q-A1-001` states. Effect: the largest map and the population are limited to what the server computes 20 times faster than real time. A match between computer players of 2 hours of game time is computed in at most 6 minutes, which the balance matches of `PLAN.md` use.
   2. The requirement is lowered to the speed that play needs, for example 2 times real time. Effect: larger maps and more units are possible on the same computer; balance matches between computer players take up to ten times as long to compute; a server that falls behind has less reserve to catch up.
   Recommended: option 1, until the measurements of `PP2` show what the requirement costs in map size. The owner's words say that the replay "doesn't have to" take 0.5 s; they do not remove the requirement.

---

# Questions of `F3-parameters-match-setup.md`

## Q-F3-001 How many cells can the longer side of a map have until the server speed has been measured?

**The owner's words.** Chosen: option 2, the recommended option: 512 cells on each side until the measurement.

**What they decide.** Case 1 for the rule file: F-SETUP.005 stays, and the lines `Question: Q-F3-001` are removed from F-SETUP.005 and F-SETUP.041. The largest map has a provisional value from now on.

**Change to `GDD.md`.** §3.2, Map size. Present: "The largest size is open (§21): it is set by measured server speed and memory, since the server simulates every cube." Proposed: "The largest map is 512 cells on each side (provisional), until measured server speed and memory set it (§21), since the server simulates every cube." §21, Design decisions. Present: "- The largest map width and height (§3.2), set by measured server speed and memory." Proposed: "- The largest map width and height (§3.2), 512 cells on each side provisional, set by measured server speed and memory." §23. Present: "| Largest map | — | open | §3.2 |". Proposed: "| Largest map | 512 cells on each side | provisional | §3.2 |".

**Parameters.** The entry `map.size.side_max` receives the value 512 with the status provisional and loses `value_missing` and the key `question`. One commit changes the entry and the row of §23. The test parameter files keep 256 cells, a number that states nothing about the game; the defect line of `PP1-04d` in `STATUS.md` on these files stays valid.

---

## Q-F3-002 Which divisions of the players into teams does match setup allow?

**The owner's words.** Chosen: option 1, the recommended option: every division with at least two teams.

**What they decide.** Case 1 for the rule file: F-SETUP.004 stays and loses the line `Question: Q-F3-002`, as does F-SETUP.041. By item `Q-GEN-031` the teams of match setup are the alliances at the start of the match.

**Change to `GDD.md`.** §5.8, Teams and cooperation (item `Q-GEN-031`), after "Match setup can put players in teams", new sentence: "It accepts every division of the players into at least two teams, whatever the number of players of each team."

---

## Q-F3-003 Can a match in which a person plays use changed numbers?

**The owner's words.** Chosen: option 1, the recommended option: no; only matches between computer players can use a changed set.

**What they decide.** Case 1 for the rule files: F-PARAM.008 and F-SETUP.041 of `F3-parameters-match-setup.md` and N-BRIDGE.006 and N-FFI.011 of `N1-protocol-server-bridge.md` stay and lose the lines `Question: Q-F3-003`.

**Change to `GDD.md`.** §23, first paragraph, new last sentence: "A match with at least one human player uses the values of this table as they stand; only a match between computer players can use changed values of provisional numbers."

---

## Q-F3-004 Which timers and rates does the match speed scale?

**The owner's words.** Chosen: option 3, which is not the recommended option: "As option 2, and also the elimination countdown, the drying of mud and the times of the market."

**What they decide.** The match speed scales everything that option 2 lists and, in addition, the elimination countdown, the drying of mud and the times of the market. At the speed 2.5× a player who has lost every city center has 2 minutes in place of 5. The rule file was written for option 2 and changes.

**Change to `GDD.md`.** §5.8, Match speed. Present: "Match setup offers a match speed that scales every economic and construction timer together: farm fertility rates, tree growth, digging, mining, building, and production times." Proposed: "Match setup offers a match speed that scales every economic and construction timer together: farm fertility rates and farm yield, tree growth, digging, mining, building, the repairing and the recycling of structures, production times, research, glider building, forging with the merging and splitting in the field, the timber bonus of a permaculture farm, the elimination countdown, the drying of mud, and the times of the market: the time after which a trade offer ends and the times of a trade embargo (§8.8)." Present: "Combat, movement, and crystal costs are the same at every speed." Proposed: "Combat, movement, healing, water flow, gates, the waiting times of a worker, time worms, the conversion by a spy and crystal costs are the same at every speed."

§23: no row changes; the rows of the scaled durations state the values of the default speed.

**Parameters.** No value changes.

**Rules of the five rule files.** `F3-parameters-match-setup.md`: F-SETUP.018 gains three parts. (l) The elimination countdown: `match.elimination.countdown_time`. (m) The drying of mud: `water.mud.drying_time`. (n) The times of the market: `trade.offer.time`, `trade.broken_deal.price_time`, `trade.embargo.right_time` and `trade.embargo.lock_time`. The sentences of F-SETUP.022 and of the test cases that count the entries which F-SETUP.018 does not name (case 29) are corrected, and the cases that convert the three kinds of duration are added. The lines `Question: Q-F3-004` are removed from F-SETUP.018, F-SETUP.020 and F-SETUP.041. The change is made by the change procedure, tests first.

**Still unclear.**

1. Which durations are "the times of the market"? Readings: (a) every duration of §8.8: the time after which an offer ends, the 10 minutes of the price factors, the time of the right to declare an embargo and the lock; (b) only the 10 minutes of the price factors, the one market time that existed when the question was asked. Effect of (a): at 2.5× an offer ends after 24 s and the price factors after 4 minutes. Effect of (b): an offer lasts 60 s at every speed. Recommended: (a). The travelling time of a trade carrier is movement and is not scaled in either reading.

---

## Q-F3-005 Is the pause limited in a match with exactly one human player?

**The owner's words.** Chosen: option 1, the recommended option: one human player can pause as often and as long as the player likes; only that player's resume ends the pause.

**What they decide.** Case 1 for the rule file: F-SETUP.024, F-SETUP.026 and F-SETUP.029 keep what they state for a match with exactly one human player and lose the lines `Question: Q-F3-005`. The sentence enters `GDD.md` in the paragraph Pauses of item `Q-F3-011`.

---

## Q-F3-006 Can a player pause while the match is paused, or directly after a pause has ended?

**The owner's words.** Chosen: option 2, which is not the recommended option: "A pause command during a pause starts a new 60 s when the running pause ends, and uses one of the player's pauses." Notes: "Pause queue is good for human bathroom breaks"

**What they decide.** Pauses can be queued. A pause ordered during a pause uses one of the player's pauses and starts when the running pause ends. The rule file was written for option 1 and changes. The text for `GDD.md` stands in item `Q-F3-011`, which rewrites the paragraph on pauses.

**Rules of the five rule files.** `F3-parameters-match-setup.md`: F-SETUP.024, part (b), changes. Present: a `pause` is rejected if "`match.paused` is true, or `match.pause_ordered` is true". Changed to: in a match with more than one human player such a `pause` is accepted and is added to the pause queue; in a match with exactly one human player it is rejected, because the running pause has no end by time. New state value `match.pause_queue`, a list of player numbers in the order of the commands, in the ledger. F-SETUP.026 counts a queued pause as used at the moment at which it is queued. F-SETUP.029 changes: when a pause ends and the pause queue is not empty, the first pause of the queue starts at once, with a new pause time and with no tick computed between the two. The line `Question: Q-F3-006` is removed from F-SETUP.024 and F-SETUP.041.

**Still unclear.**

1. Can one player queue several pauses of its own? Recommended reading: yes, up to the 3 pauses that it has; the option says "uses one of the player's pauses" and sets no other limit. Effect: one player can stop a match for 3 minutes in a row.
2. Is a queued pause dropped when the player who queued it is eliminated or leaves before it starts? Recommended reading: yes, it is dropped and stays counted as used; item `Q-F3-011` ends a running pause in the same cases.

---

## Q-F3-007 Can a player give orders while the match is paused?

**The owner's words.** Chosen: Other. Own answer: "1 with 2 as option in match rules"

**What they decide.** Option 1 is the rule: the server refuses every order during a pause. Match setup offers a match rule that turns option 2 on: every order given during a pause is carried out in the first tick after it. The text for `GDD.md` stands in item `Q-F3-011`.

**Rules of the five rule files.** `F3-parameters-match-setup.md`: F-SETUP.001 gains the setup value `pause_orders`, which is the name `refused` or the name `allowed`; a new state value `setup.pause_orders` and a rule of match setup that sets it follow. F-SETUP.030 holds only while `setup.pause_orders` is `refused`; with `allowed`, a command that reaches the server during a pause is received as F-TICK.033 states and is stamped with the first tick after the pause. The line `Question: Q-F3-007` is removed from F-SETUP.030 and F-SETUP.041. `N1-protocol-server-bridge.md`: the named values of a setup (N-PROTO.010) gain the value.

**Still unclear.** Nothing. The owner's words name the rule and the match rule; "match rules" is read as the options of match setup, and the match rule is off unless it is chosen.

---

## Q-F3-008 What happens when a pause and a rewind are ordered at the same moment?

**The owner's words.** Chosen: Other. Own answer: "Pause happens first then the rewind". Notes: "It makes sense for pause to happen first because someone who needs to pause may not be able to wait for a rewind sequence to take place and may not want to pause after the rewind anyways"

**What they decide.** When a pause and a rewind are carried out in the same tick, the match pauses first. The rewind is carried out when the pause has ended, and no pause follows the rewind. This replaces option 1, for which the rule file is written: the rewind first, and then the pause at the restored moment. The text for `GDD.md` stands in item `Q-F3-011`.

**Rules of the five rule files.**

- `F3-parameters-match-setup.md`: F-SETUP.028 changes. Present: the server reads `match.paused` "after the reading of F-SNAP.009 and after the rewind that this reading carries out has ended". Changed to: the server reads `match.paused` before the reading of F-SNAP.009; if the value is true, the match is paused from that moment, and the reading of F-SNAP.009 with its rewind follows when the pause and every queued pause have ended. F-SETUP.027 stays: the two values are in the ledger, and a rewind changes neither. The line `Question: Q-F3-008` is removed from F-SETUP.027, F-SETUP.028 and F-SETUP.041. Test cases of the two rules change.
- `F2-state-snapshots.md`: F-SNAP.009 names the reading of F-SETUP.028 as the act before it.
- `N1-protocol-server-bridge.md`: N-SERVER.012, the order of the acts between two ticks, places the reading of the pause before the reading of the rewind.

**Still unclear.**

1. Can a player pause during the shown replay of a rewind (item `Q-F2-004`), and do the players learn during a pause that a rewind waits? Follow-up question `FQ-30`.
   1. A pause is the one command that the server accepts during the shown replay: the replay stops between two replayed ticks and goes on when the pause ends. During a pause that stands before a rewind, every player sees a notice that a rewind follows. Effect: a person who must leave is never made to wait for a rewind to finish, which is the owner's reason; nobody is surprised by the rewind after the pause.
   2. A pause given during the shown replay is refused, and the player pauses when play has started again. No notice of a waiting rewind is shown. Effect: a person waits up to 10 s before the pause can be ordered.
   Recommended: option 1.
2. Does a queued pause (item `Q-F3-006`) also come before the rewind? Recommended reading: yes; the rewind is carried out when no pause runs and none is queued. Effect: with full queues of 8 players a rewind can wait up to 24 minutes.

---

## Q-F3-009 Does a match recording keep the text messages of the players?

**The owner's words.** Chosen: Other. Own answer: "Toggleable choice of 1 and 2 and 3 per match"

**What they decide.** Match setup chooses for each match among the three options: the recording keeps no message; it keeps all messages; it keeps only the messages to all players. The text for `GDD.md` stands in item `Q-F3-012`.

**Rules of the five rule files.** `F3-parameters-match-setup.md`: F-SETUP.001 gains the setup value `recorded_messages`, which is one of the names `none`, `all` and `public`; a new state value `setup.recorded_messages` and a rule of match setup that sets it follow. F-SETUP.038 changes: with `none` the server keeps no message, as now; with `all` it keeps every message with its tick, its sender and its recipients; with `public` it keeps only the messages whose recipients are `all`. The kept messages are no state value; `A3-saving-recordings-spectators.md` states their stored form and who reads them. The line `Question: Q-F3-009` is removed from F-SETUP.038 and F-SETUP.041. `N1-protocol-server-bridge.md`: the named values of a setup gain the value.

**Still unclear.**

1. Which of the three is chosen when nobody changes the setting, and do the players see the setting? Follow-up question `FQ-31`.
   1. No message is kept unless the setting is changed, and the setup screen and the match show every player the setting. Effect: a text that a player wrote to its team is stored only in a match whose players could see that it would be.
   2. The messages to all players are kept unless the setting is changed. Effect: recordings show the public talk of a match by default; messages to a team are never stored by default.
   Recommended: option 1. It stores a person's text only by a choice that the players see.

---

## Q-F3-010 What does a player have to enter to play the same map again: the map number alone, or the number with the size, the kind and the count of players?

**The owner's words.** Chosen: option 1, the recommended option.

**What they decide.** Case 1 for the rule file: F-SETUP.010 stays and loses the line `Question: Q-F3-010`, as does F-SETUP.041.

**Change to `GDD.md`.** §3.2, Map generation. Present: "Every generated map has a number, and the generator makes the same map again from that number (`Q-GEN-036`)." Proposed: "Every generated map has a number. The players see it and can enter it at match setup. The generator makes the same map again from that number together with the kind of map, the width, the height and the count of players, which are chosen at match setup; the same number with another of these four gives another map." §3.2, Map size. Present: "The map's width and height in cells are set independently, in steps of one cell, at match setup or by the map generator." Proposed: "The map's width and height in cells are set independently, in steps of one cell, at match setup."

---

## Q-F3-011 Can an eliminated player end a pause?

**The owner's words.** Chosen: Other. Own answer: "Only the player who paused can end their own pause unless they quit or disconnect or everyone agrees to end the pause. Dead players can't pause . The timer ends any pauses in 60s". Notes: "I'm not sure I understand that you are asking there because a pause a player does that could be ended by other player isn't a pause that's useful for going potty if the other players play dirty"

**What they decide.**

1. Only the player who paused ends its own pause. This replaces the words of §5.8 "and any player can resume it" and option 1 of the question, for which F-SETUP.033 is written.
2. The pause also ends when that player quits or disconnects, or when everyone agrees to end it.
3. An eliminated player cannot pause.
4. The timer ends every pause after 60 s.

**Change to `GDD.md`.** This item holds the new text for the pauses with the answers to `Q-F3-005`, `Q-F3-006`, `Q-F3-007` and `Q-F3-008`.

§5.8, Surrender, pauses, messages. Present: "**Surrender, pauses, messages.** A player may surrender; surrender counts as elimination. In a match with more than one human player, each player may pause the match 3 times, for up to 60 s each (provisional), and any player can resume it. Players can send text messages to all players or to their teammates."

Proposed, the part on pauses (the parts on surrender and on messages stand in items `Q-F3-013` and `Q-F3-012`):

> **Pauses.** In a match with more than one human player, each player that is not eliminated may pause the match 3 times, for up to 60 s each (provisional). An eliminated player cannot pause. A pause ends at the first of these moments: the player who paused resumes; that player surrenders, leaves the match or loses its connection; every other human player that is connected and not eliminated has agreed to end the pause (`FQ-32`); 60 s have passed. No other player ends a pause. In a match with exactly one human player, that player can pause as often and as long as it likes, and only its resume ends the pause.
>
> **Pause queue.** A pause that is ordered while the match is paused is queued and uses one of that player's pauses. When the running pause ends, the first queued pause starts with a new 60 s, and the queued pauses follow each other in the order in which they were ordered. A queued pause of a player that is eliminated or has left before it starts is dropped.
>
> **Orders during a pause.** During a pause the server refuses every order. The players can look at the map, send messages, resume their own pause, agree to end a pause and order a pause. Match setup offers the match rule "orders during a pause": when it is on, the orders given during a pause are accepted and are all carried out in the first tick after the pause.
>
> **A pause and a rewind.** When a pause and a rewind are ordered for the same tick, the pause comes first: the match pauses, and the rewind is carried out when the pause has ended. No pause follows the rewind. A pause is the one order that a player can give during the shown replay of a rewind (§15.4, `FQ-30`). The pauses a player has used are not restored by a rewind (§19.5).

§15.8. Present: "The match clock does not run while the match is paused (§5.8)." Proposed: "The match clock does not run while the match is paused (§5.8), nor during the shown replay of a rewind (§15.4)."

§19.5, Ledger. Present: "the pauses each player has used (§5.8, `Q-GEN-037`)," Proposed: "the pauses each player has used, the running pause with its player, and the pause queue (§5.8),".

§23: the row "Player pauses | 3 per player, up to 60 s each" stays.

**Parameters.** None.

**Glossary.** New: "pause queue". Changed: "pause", "resume".

**Rules of the five rule files.**

- `F3-parameters-match-setup.md`: F-SETUP.033 changes. Present: "The client of every player of the match can send it, the client of an eliminated player included. When the server handles a `resume` that F-SETUP.037 does not reject while the match is paused (F-SETUP.028), the pause ends (F-SETUP.029)." Changed to: a `resume` of the player whose pause runs ends the pause; a `resume` of another human player that is not eliminated is that player's agreement, and the pause ends when every such player whose connection lasts has agreed during this pause; a `resume` of an eliminated player does nothing. In a match with exactly one human player the rule stays as it is. New state value `match.pause_player`, the player whose pause runs, in the ledger. F-SETUP.029 gains two ends of a pause: the player of `match.pause_player` has surrendered or is eliminated, and the connection of that player has ended. F-SETUP.024 states in a part of its own that a `pause` of an eliminated player is rejected. The line `Question: Q-F3-011` is removed from F-SETUP.033 and F-SETUP.041.
- `N1-protocol-server-bridge.md`: N-SERVER.021, the end of a connection, gains the act that a running pause of that player ends and that its queued pauses are dropped.

**Still unclear.**

1. Who has to agree, and how? Follow-up question `FQ-32`.
   1. Every other human player that is connected and not eliminated; each agrees by the same resume order, and each player sees who has agreed. Effect: in a match of 4 people, the 3 who wait can end a pause together, and one of them alone cannot; eliminated players who watch have no say.
   2. Every human player of the match, eliminated ones included. Effect: a person who was eliminated and went away without leaving the match makes the agreement impossible, and every pause then lasts its full 60 s.
   3. A majority of the other human players. Effect: 2 of 3 waiting players end a pause against the wish of the third.
   Recommended: option 1. "Everyone" is read as everyone whom the pause makes wait.
2. Can a computer player pause? Recommended reading: the rule stays as F-SETUP.024 states it, and the timer ends such a pause after 60 s; no computer player of the game is planned to order a pause.
3. Does "quit" mean surrender, leaving the match, or both? Recommended reading: both end the pause.

---

## Q-F3-012 Can an eliminated player send and receive text messages?

**The owner's words.** Chosen: option 1, the recommended option: yes, both. Notes: "Players should be able to block messages if they want so trolls can't blow it up after losing"

**What they decide.** Case 1 for the question: F-SETUP.034 keeps its rule on eliminated players. In addition, each player can block the messages of another player. This is new content.

**Change to `GDD.md`.** §5.8, the part on messages of the paragraph quoted in item `Q-F3-011`. Present: "Players can send text messages to all players or to their teammates." Proposed:

> **Messages.** Players can send text messages to all players or to their teammates. An eliminated player sends and receives messages like every other player. A player can block another player: from then on it receives no message of that player, to all players or to the team, until it removes the block. The blocked player is not told (`FQ-33`). Match setup chooses whether a match recording keeps no message, all messages, or only the messages to all players; unless it is changed, no message is kept, and every player sees the setting (`FQ-31`).

§18.10, Orders: "block and unblock the messages of a player (§5.8)" is added to the list.

**Parameters.** None. **Glossary.** New: "block" (of a player's messages).

**Rules of the five rule files.** `F3-parameters-match-setup.md`: F-SETUP.032 names two further direct requests, `block` and `unblock`, each with the argument `player`. A new rule states them: the server program holds, for each player, the set of the players that it blocks, outside `crates/sim`; the set is no state value, and a rewind does not change it. F-SETUP.034 changes: a player that blocks the sender is no recipient. F-SETUP.037 rejects a `block` or `unblock` that lacks its argument or names the sender itself or a player that the match does not have. The line `Question: Q-F3-012` is removed from F-SETUP.034 and F-SETUP.041. `N1-protocol-server-bridge.md`: N-SERVER.022, which lists the values that the server program keeps outside `crates/sim`, gains the sets.

**Still unclear.**

1. Is the blocked player told, and whom can a player block? Follow-up question `FQ-33`.
   1. Every player can block every other player at any time; the blocked player is not told. Effect: a person who is harassed stops seeing the messages, and the sender cannot tell whether its messages arrive.
   2. As option 1, and the blocked player sees a notice. Effect: the sender knows and can stop writing; a notice can itself provoke.
   3. Only eliminated players can be blocked. Effect: the block covers the case that the owner names and no other; a teammate that is still in the match cannot be blocked.
   Recommended: option 1. The owner's words are "Players should be able to block messages if they want".

---

## Q-F3-013 Does a rewind undo a surrender?

**The owner's words.** Chosen: option 1, the recommended option: a rewind to a moment before the surrender restores a player who has not surrendered. Notes: "If they surrendered and left the server their stuff is neutral and up for grabs or taken over by computer player as initial game setup option"

**What they decide.** Case 1 for the question: `match.surrendered` stays a value of the reversible state (F-SETUP.023). In addition, match setup chooses what becomes of the things of a player who surrendered and left the server: they are neutral, or a computer player takes them over. This is new content, and it answers the effect that option 1 names, a restored player whom nobody plays.

**Change to `GDD.md`.** §5.8, the part on surrender of the paragraph quoted in item `Q-F3-011`. Present: "A player may surrender; surrender counts as elimination." Proposed:

> **Surrender.** A player may surrender. Match setup chooses what a surrender does (`FQ-34`). With the choice "neutral", which holds unless it is changed, surrender counts as elimination: the player's units and buildings become neutral (Eliminated players' units, Eliminated players' buildings, below). With the choice "computer", a computer player takes over the player's units, buildings and stocks from the moment of the surrender and plays in its place; the player is not eliminated, and the person only watches. A rewind to a moment before a surrender restores the player as it was (§15.2). If the person has left the server by then, the same choice holds in the first tick after the rewind: with "neutral" the player is eliminated again, and with "computer" the computer player plays on.

**Parameters.** None. **Glossary.** Changed: "surrender". New: none; "computer player" is in use.

**Rules of the five rule files.** `F3-parameters-match-setup.md`: F-SETUP.001 gains the setup value `surrendered_player`, which is the name `neutral` or the name `computer`; a new state value `setup.surrendered_player` and a rule of match setup that sets it follow. F-SETUP.023 stays for `neutral`. For `computer` a new rule states that the command `surrender` sets a new reversible value `match.computer_played` of the player to true in place of `match.surrendered`, and that the computer player gives the commands of that player from the next tick. A new value of the ledger, `match.departed`, is true for a player whose connection ended after its surrender; a rewind does not change it. In the first tick after a rewind, for each player whose `match.departed` is true, the server sets `match.surrendered` or `match.computer_played` again by the setup value. The line `Question: Q-F3-013` is removed from F-SETUP.023 and F-SETUP.041. `N1-protocol-server-bridge.md`: N-SERVER.021 sets `match.departed` when the connection of a surrendered player ends; the named values of a setup gain the value. The rule that eliminates a player is a rule of `S5-zone-victory.md`.

**Still unclear.**

1. When does the computer player take over? Follow-up question `FQ-34`.
   1. With the choice "computer", at the surrender itself, whether or not the person leaves the server. Effect: a surrender never turns a base into neutral buildings; the enemies must still defeat it, now played by the computer; teammates keep a partner.
   2. With the choice "computer", the surrender eliminates as with "neutral", and the computer player takes the neutral units and buildings over when the person leaves the server. Effect: for as long as the person stays to watch, the things are neutral and can be converted or recycled by anyone; when the person leaves, what is left becomes a player again.
   3. The choice holds only after a rewind: a restored player whose person has left is neutral or computer-played; a surrender itself always eliminates. Effect: the setting matters only in matches in which a rewind goes back before a surrender.
   Recommended: option 1. It is one rule for the surrender and for the rewind, and it leaves no state in which things change from neutral back to a player.
2. What happens to a player who leaves the server without surrendering? This is the open question `Q-N1-003`, which the form of 2026-12-10 did not show. The owner's note speaks of players who "surrendered and left"; it is not applied to a player who only lost its connection. The task that records the answers adds the note to the text of `Q-N1-003`.

---

## Q-F3-014 Who chooses the seed of the random generator, and can a player know it during the match?

**The owner's words.** Chosen: option 1, the recommended option.

**What they decide.** Case 1 for the rule files: F-SETUP.011 and F-SETUP.041 of `F3-parameters-match-setup.md` and N-SERVER.007, N-SERVER.019 and N-FFI.011 of `N1-protocol-server-bridge.md` stay and lose the lines `Question: Q-F3-014`.

**Change to `GDD.md`.** §19.3, the item "Randomness". Present: "- **Randomness:** a seeded random generator whose state is part of the world state, so a replay from a snapshot draws the same numbers." Proposed: the same sentence, followed by: "The server forms the seed by chance when a match with at least one human player is set up, and no player learns it before the match has ended. A match between computer players and a test name their seed."

---

# Follow-up questions

Each follow-up question stands in full, with its options, the effect of each option in a match and the recommended option, under "Still unclear" of the item named here. The task that records them writes each into `spec/questions.md` in the form of that file, under the group named in the column "Group", with the next free number of the group, and marks the rule that is written for the recommended option. The owner is not asked a point twice: none of these points was a question of the form of 2026-12-10, except `FQ-01`, which replaces `Q-GEN-018` at the owner's request.

| No. | Question | Item, point | Group | Recommended |
|---|---|---|---|---|
| `FQ-01` | How does each attack land: with one strike time for the whip, the blast and the arrow, with the time between hits as the strike time, or with a flight time? Replaces `Q-GEN-018` | `Q-GEN-018`, 1 and 2 | General | 1: one strike time of 0.5 s, no flight time |
| `FQ-02` | Is the record of a rubble cube of stone, ore or crystal lost when the cube is mined? | `Q-GEN-020`, 1 | General | 1: lost |
| `FQ-03` | Can a trade offer be withdrawn, how many offers can be open, and how large can a deal be? | `Q-GEN-022`, 1 | General | 1: withdrawn until accepted; one offer to each player; one carrier load |
| `FQ-04` | Which crystals do the ruins of a time tower hold, and who pays for a time tower built on them? | `Q-GEN-024`, 1 and 2 | General | 1: stored crystals and building cost; paid out of the ruins; "at least the cost" |
| `FQ-05` | Who can mine the ruins of a time tower, and from what is the mining time counted? | `Q-GEN-024`, 3 | General | 1: any player; the whole content in the building time of a time tower |
| `FQ-06` | Can a building other than a time tower stand on the ruins? | `Q-GEN-024`, 4 | General | 1: no |
| `FQ-07` | Which triangles does a breach open in a ring with several city centers or time towers, and do inner walls stop a triangle? | `Q-GEN-025`, 1 | General | 1: one for each; inner walls do not stop it |
| `FQ-08` | Which workers does the automatic assignment leave alone, and how does a worker return to it? | `Q-GEN-026`, 1 | General | 1: every worker with an order that names its work; release order |
| `FQ-09` | How many free workers help to build? | `Q-GEN-026`, 2 | General | 1: at most half of the free workers |
| `FQ-10` | Does the automatic assignment move free workers that it placed earlier? | `Q-GEN-026`, 3 | General | 1: yes, one at each count |
| `FQ-11` | How far from the player's buildings does the automatic assignment send a worker? | `Q-GEN-026`, 4 | General | 1: the zone, or 30 cells from a storing building, never an enemy's zone |
| `FQ-12` | What does the priority list do, and are time crystals part of the automatic assignment? | `Q-GEN-026`, 5 | General | 1: the supply decides; the list decides ties and has a switch; crystals are counted |
| `FQ-13` | How fast is a trade carrier in water? | `Q-GEN-027`, 1 | General | 1: 125% of a unit's speed there |
| `FQ-14` | Does the raided player declare a trade embargo, or does it apply by itself? | `Q-GEN-029`, 1 | General | 1: declared within 60 s |
| `FQ-15` | How do two increases on one destroyer add up? | `Q-GEN-029`, 2 | General | 1: they multiply |
| `FQ-16` | Is the discount of a raided player limited to its loss? | `Q-GEN-029`, 3 | General | 1: yes |
| `FQ-17` | Does a trade embargo forbid deals and alliances between the two players, and for how long? | `Q-GEN-029`, 4 | General | 1: yes, 30 minutes |
| `FQ-18` | Do the teammates of the destroyer pay the increase? | `Q-GEN-029`, 5 | General | 1: no |
| `FQ-19` | Which materials have pockets, and how are pockets placed on a symmetric map? | `Q-GEN-030`, 1 | General | 1: stone, ore and crystal; the same places in every share |
| `FQ-20` | Which cooperation levels exist? | `Q-GEN-031`, 1 | General | 1: war, alliance, shared ground |
| `FQ-21` | Does a lowering of the cooperation level come into force at once? | `Q-GEN-031`, 2 | General | 1: at once, with a notice |
| `FQ-22` | How does a match end when alliances can be made during it? | `Q-GEN-031`, 3 | General | 1: when all players left are teammates; a raise that would make them so is refused |
| `FQ-23` | Which buildings can a teammate place on shared ground? | `Q-GEN-031`, 4 | General | 1: all but a city center and a time tower |
| `FQ-24` | What happens to the units inside the flooded levels of a tower, and does a gate under water work? | `Q-GEN-038`, 1 | General | 1: the units stay unharmed; the gate works |
| `FQ-25` | Which shapes can a charge have? | `Q-F1-004`, 1 | General | 1: every box with sides from 1 to 7 |
| `FQ-26` | Where does the soil of a regular blast under ground land, and is the regular blast a research item? | `Q-F1-004`, 2 | General | 1: on the surface above; no research |
| `FQ-27` | What arrives at the target of a warp explosion, and what can stand there? | `Q-F1-004`, 3 | General | 1: soil only; no structure at the target |
| `FQ-28` | How long is the shown replay after a rewind? | `Q-F2-004`, 1 | `F2-state-snapshots.md` | 1: from the restored snapshot, 0 s to 10 s |
| `FQ-29` | Does the server still have to compute 20 times faster than real time? Records the doubt about the "2." of `Q-A1-001` | `Q-A1-001`, 1 | `A1-automated-build.md` | 1: yes, until the measurements of `PP2` |
| `FQ-30` | Can a player pause during the shown replay, and do the players learn during a pause that a rewind waits? | `Q-F3-008`, 1 | `F3-parameters-match-setup.md` | 1: yes to both |
| `FQ-31` | Which messages does a recording keep when nobody changes the setting, and do the players see the setting? | `Q-F3-009`, 1 | `F3-parameters-match-setup.md` | 1: none; the players see it |
| `FQ-32` | Who has to agree to end another player's pause, and how? | `Q-F3-011`, 1 | `F3-parameters-match-setup.md` | 1: every other human player that is connected and not eliminated, by the resume order |
| `FQ-33` | Is a blocked player told, and whom can a player block? | `Q-F3-012`, 1 | `F3-parameters-match-setup.md` | 1: not told; every player |
| `FQ-34` | When does the computer player take over a surrendered player? | `Q-F3-013`, 1 | `F3-parameters-match-setup.md` | 1: at the surrender |

The "Still unclear" points without a follow-up question are decided by their recommended reading and are not put to the owner: `Q-GEN-024` point 5; `Q-GEN-025` point 2; `Q-GEN-026` point 6; `Q-GEN-029` point 6; `Q-GEN-031` points 5 and 6; `Q-GEN-038` points 2 and 3; `Q-F2-004` points 2 to 4; `Q-F3-004` point 1; `Q-F3-006` points 1 and 2; `Q-F3-008` point 2; `Q-F3-011` points 2 and 3; `Q-F3-013` point 2. Each concerns a case that follows from another rule or that changes nothing a player decides.

# What the next tasks do

1. One task records the answers in `spec/questions.md`: the status "answered" and the decision file for the 46 answered questions, "answered" with the words "replaced by" for `Q-GEN-018`, and the 34 follow-up questions with their identifiers. It adds the owner's note on `Q-F3-013` to the text of `Q-N1-003` and removes "the victory condition" from the text of `Q-N1-002`.
2. One task applies the changes to `GDD.md`, `spec/params.toml` and `spec/glossary.md`, in one commit for each balance change of §23, and cites this file and the approval.
3. One task for each of the five rule files corrects the rules listed above, tests first, and removes the lines `Question:` of the answered questions (`STATUS.md`, line of `PP1-05i`).
4. Review tasks check each of these against the owner's words.

The rule files that are not yet written (`S5-zone-victory.md`, `W4-soil.md`, `W7-map-generation.md`, `N2-player-views.md`, `A3-saving-recordings-spectators.md` and the files of §8, §9, §10 and §12) are written from the changed `GDD.md`.
