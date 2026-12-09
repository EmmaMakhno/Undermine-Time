# Proposed changes to GDD.md from the answers of 2026-12-09

This file turns each answer in `docs/decisions/2026-12-09-form-answers.md` into the exact change to `GDD.md`. Nothing here is in force until the owner approves it; `GDD.md` has not been edited.

| Code | Decision in one line | GDD sections changed | State |
|---|---|---|---|
| TD-01 | A structure stands while one unbroken column of ground below its roof (roof = its height in levels) remains in its footprint plus a 1-cell ring; towers sink and lose 1/7 of their hit points per level | §5.3, §6.5, §12.4, §21, §23 | needs one more answer |
| TD-02 | A destroyed tower does not weaken the wall segments joined to it | §5.4, §5.7, §21 | clear |
| TD-03 | Structural states are shown only and follow hit points; undermining shows nothing until the collapse | §6.5, §18.7 | needs one more answer |
| TD-04 | No spoil: dug soil stays soil; rubble is a soil cell that records stone and metal and returns 63% when recycled, with no change of volume | §1.3, §3.2, §5.7, §6.1–§6.4, §7.4, §7.5, §7.7, §8.5, §8.7, §9.1, §12.4, §15.2, §16, §18.4, §18.9, §19.1, §20, §22, §23 | needs one more answer |
| TD-05 | A level is 0.618 of a cell wide; piles slope 1 level per cell (about 31.7°) and settle by 8 neighbours; hill speeds from the golden ratio; a 1-level fall does no damage; each underground cube dug costs 1 timber | §3.2, §5.1, §6.1, §6.2, §6.3, §10.2, §10.5, §12.4, §19.4, §21, §23 | needs one more answer |
| WA-01 | Water depth counts in whole levels and never rises above its source; a building covered completely loses 50% and stops working | §3.2, §6.6, §7.1, §7.6, §7.7, §23 | needs one more answer |
| WA-02 | Every cell full of water is navigable; a channel is any waterway, usually a dug trench 1 cell wide | §3.2, §7.2, §7.3, §7.5, §18.9 | needs one more answer |
| WT-01 | A tower holds inside as many soldiers and workers as its housing | §4.4, §13.11, §23 | needs one more answer |
| WT-02 | A breach opens a ring of walls; the area it enclosed loses its zone until repaired | §5.8 | needs one more answer |
| WT-03 | Walls 1 cell thick with no corner gaps; no longest segment; towers on 2 × 2 cells; gates 1 cell deep | §5.1, §23 | clear |
| WT-04 | Gates close in 3 s (the tuned number) and open in a third of that; w and d are dropped | §5.5, §23 | clear |
| WT-05 | Depth is counted from the surface the wall stands on and priced like height | §5.3, §23 | needs one more answer |
| WT-06 | Any number of workers; time divides by their number; workers and attackers work from the 8 cells around, diagonals included | §5.7, §9.1 | needs one more answer |
| UC-01 | Every soldier has 100 hit points and deals 10 damage per second, as starting values; damage is expected to come down | §10.2, §23 | clear |
| UC-02 | Damage arrives in separate hits; the time between hits is tuned in testing | §10.2, §15.2, §21, §23 | needs one more answer |
| UC-03 | An idle soldier attacks the enemy in range it beats with the most hit points kept, nearest first; it chases anywhere in its zone, and outside it no farther than its sight from where it started | new §10.11, §4.5 | needs one more answer |
| UC-04 | One unit per cell on open ground; own and allied units pass each other, enemies block | §5.1, §6.1, §10.5 | clear |
| UC-05 | Sight height is counted relative to the ground looked at; higher ground blocks sight; underground observers see by the same rule | §4.1, §4.3, §10.6, §23 | clear |
| UC-06 | Each brute has a ladder mode and a breach mode; a panel sets the mode of each brute in a group | §5.6, new §18.10 | needs one more answer |
| UC-07 | Workers have 100 hit points and fight just too weakly to beat any soldier; spies have 100 hit points and 50% resistance to all but spies | §9.1, §12.1, §23 | needs one more answer |
| UC-08 | Workers and single soldiers cost food only; merging costs food, timber and metal | §5.6, §10.8, §11.1, §11.2, §21, §23 | needs one more answer |
| EC-01 | Four research items added (irrigated fields, improved seed, faster mining, prospecting); building types need only the combining center first; more items later | §8.3, §8.6, §11.3, §18.5, §21, §23 | clear |
| EC-02 | A farm is a fixed 3 × 3 field with one worker, at any distance; food goes to the nearest granary | §8.2, §8.3, §16, §21, §23 | clear |
| EC-03 | A deposit is a group of cubes; every cube yields one load; food and timber also move one load per trip | §6.2, §8.5, §21, §23 | clear |
| EC-04 | Workers act on their own (option A) plus a priority list, a switch order, and an idle wait after construction | new §9.4, §21 | needs one more answer |
| EC-05 | Traded goods travel in wagons and boats that meet halfway; destroying the other side's carrier changes both players' nonplayer market prices by 50% | §7.3, §8.8, §15.2, §16, §17, §19.1, §21, §23 | needs one more answer |
| SP-01 | Any unit that sees a spy phase, set a charge or attack shows it as a spy for 30 s | §12.2, §21, §23 | clear |
| SP-02 | A spy counts 1 toward population and costs like one soldier plus its crystals; a disguised spy in enemy ground does not show in the population count | §9.2, §12.1 | needs one more answer |
| GL-01 | Gliders fly 4 cells per second | §13.3, §23 | clear |
| GL-02 | A tower hit turns a glider to a new heading; the player's turns back cost altitude | new §14.5, §14.3, §22 | needs one more answer |
| TR-01 | No further crystal sources, no regrowth; every outcropping sits on a lode that grows with depth | §15.5, §21 | clear |
| TR-02 | The counter to a rewind is removed; each player may rewind at most 10 minutes per match | §1.1, §1.2, §2.1, §2.3, §15.4, §15.7, §19.5, §19.7, §20, §21, §22, §23 | needs one more answer |
| MS-01 | Teams are a setup option; teammates share sight, cannot harm each other, pass each other and win together | §2.5, §5.1, §5.8, §6.4, §10.6, §13.8, §15.2 | clear |
| MS-02 | A player starts with 3 workers on one glider that enters from off the map at +14 and lands where the player builds the first city center | §5.8, §8.1, §10.6, §13.6, §23 | needs one more answer |
| MS-03 | A player without a time tower is eliminated by annihilation, or 5 minutes after losing its last city center unless it builds a new one | §5.8, §23 | needs one more answer |
| MS-04 | A player may hold a second time tower built on an enemy's ruins | §8.1, §10.10, §12.2, §15.7, §16 | clear |
| MS-05 | An eliminated player's buildings stay as neutral structures; taking over its city center or time tower gives the walled area and its buildings | §5.8 | needs one more answer |
| MS-06 | Match speeds 1×, 1.5×, 2×, 2.5× | §5.8, §21, §23 | clear |
| MS-07 | Symmetric maps and balanced non-symmetric maps; every player's share holds identical resources, water included | §3.2, §21 | needs one more answer |
| MS-08 | 300 units is the provisional population target; a measurement on a low-performance computer will confirm or change it | §9.2, §21, §23 | needs one more answer |
| MS-09 | Surrender counts as elimination; 3 pauses of up to 60 s per player; text messages | §5.8, §15.8, §23 | clear |
| UI-01 | The full order list of option A | new §18.10 | clear |
| UI-02 | F1 to F8 for control groups; holding several number keys for 1 s shows those levels together | §18.5, §21, §23 | needs one more answer |
| SW-01 | Ladder climbing speed is provisional and tuned apart from hills | §5.6, §5.7, §10.5, §20, §23 | clear |
| SW-02 | C_d is provisional near 0.6 | §7.8, §23 | clear |
| SW-03 | The ducking formula is the rule; 37% and 14% are rounded | §5.5, §23 | clear |
| SW-04 | S0 gets a starting number now | §8.5, §23 | needs one more answer |
| SW-05 | §7.8 states sluice hit points; §23 cites both sections | §5.7, §23 | clear |
| SW-06 | g gets its own value in game units and a row in §23 | §7.8, §23 | clear |
| SW-07 | Add the tree growth exponent 3 to §23 | §23 | clear |
| SW-08 | Add "2 to 8 players" to §23 | §23 | clear |
| SW-09 | The 15 minutes are settled; the amount stays open | §23 | clear |
| SW-10 | Human chain rewritten as you describe it: equal spacing, no time lost in passing | §6.2, §21, §23 | needs one more answer |
| SW-11 | Glider cost is provisional, and §13.6 says so | §13.6 | clear |
| SW-12 | Splitting takes a quarter of the field merging time | §10.8, §11.2, §19.7, §23 | clear |
| SW-13 | §8.2 names permaculture and slash and burn | §8.2 | clear |
| SW-14 | Spoil is not a material of its own (replaced in full by TD-04) | §3.2 | clear |
| SW-15 | §5.7 lists all six ways to damage a structure | §5.7 | clear |
| SW-16 | "Stays spent" applies to requests that go ahead; dropped simultaneous requests are refunded | §15.4 | clear |
| SW-17 | §15.7 names spy-held crystals as an exception | §15.7 | clear |
| SW-18 | Excavation means digging and mining | §6.2 | clear |
| SW-19 | "Territory" becomes "zone of control" where a rule depends on it | §5.5, §12.2 | clear |
| SW-20 | Garrison is the top unit only; units inside are housed units | §10.4, §12.2 | clear |
| SW-21 | Definitions of soldier, unit and hit points added | §10.1 | clear |
| SW-22 | The glossary's chosen word is used for all 35 groups | whole document | clear |
| SW-23 | Depleted land is land with fertility below 1 | §8.2 | clear |
| SW-24 | Walls, gates, towers, buildings and unexcavated ground are solids | §12.2 | needs one more answer |

Count: 38 clear, 29 need one more answer.

## Answers that remove or replace an existing rule

1. **TD-01** replaces the open span-and-weight rule of §6.5 with the support-zone and roof rule; "structure weight" leaves the document; towers no longer simply collapse but sink.
2. **TD-02** replaces "part of the open support model" in §5.4 with "no weakening".
3. **TD-03** removes the warning that undermining gave: §18.7 "Dust and falling debris indicate support failure" no longer shows anything before the collapse.
4. **TD-04** removes spoil as a material and as a word everywhere; removes "rubble is spoil" (§6.3); replaces "Terrain inside it caves in and becomes spoil" (§12.4).
5. **TD-05** replaces "a cell is as wide as a level is tall" and the 45° slope (§3.2); replaces the hill speeds 90% and 110% (§10.2, §10.5, §23); replaces the 4-neighbour pile rule (§6.3); removes fall damage for a fall of 1 level (§10.5); adds a timber cost to every underground cube dug or mined.
6. **WA-01** replaces 20% with 50% (§6.6, §7.6, §23) and replaces "flooded" with "covered completely" as the condition for a building to stop working.
7. **WA-02** removes "channel" as a stored surface condition (§3.2).
8. **WT-04** removes the gate formula \(T_{\mathrm{close}}=(w+d)/v_0\) and the quantities \(w\) and \(d\) (§5.5).
9. **UC-02** replaces the even flow of damage that §10.2 and §10.3 assume with separate hits; the tables of §10.2, §10.3, §10.7 and §5.7 must be recomputed.
10. **UC-05** replaces "elevation above the map's base ground level" (§4.3, §10.6) with height above the ground looked at; replaces "An underground observer sees along open tunnel only".
11. **UC-06** replaces the automatic conversion of every balanced brute at an enemy wall (§5.6).
12. **UC-08** replaces "A siege brute costs timber on top of the food cost of its soldiers" (§5.6, §11.2).
13. **EC-02** replaces "farms are worked from it" (§8.3).
14. **EC-05** replaces "There are no boats or other vessels" (§7.3) and the single shared price for every player (§8.8).
15. **TR-02** removes the counter to a rewind (§1.1, §1.2, §15.4, §15.7, §23), removes "No cap" (§2.1, §15.4, §19.5), and removes the purpose of the 5 s rewind pause.
16. **MS-04** replaces "Each player has at most one time tower" (§15.7).
17. **WT-02** makes the sentence of §5.8 "this is possible only after the enemy has lost every city center and time tower" untrue while a ring is breached.
18. **SW-01** ends the tie between ladder climbing speed and hill speed (§5.6, §10.5, §23).
19. **SW-10** replaces the human chain of one worker per cell passing a cube every 0.5 s (§6.2).
20. **SW-12** replaces "Splitting takes half as long as merging ... which equals the time the combining center takes to forge it" (§10.8, §11.2, §19.7).
21. **SW-13** replaces "the only way to bring depleted land back" (§8.2).
22. **SW-15** replaces "Direct attack by units is the third" (§5.7).

## New numbers

Status follows the rule given for this proposal: a new number is provisional unless the owner called it settled or chose an option that called it settled.

| Name | Value | Unit | Status | Item |
|---|---|---|---|---|
| Undermining support ring | 1 | cell around the footprint | provisional | TD-01 |
| Roof thickness | the structure's height | levels | provisional | TD-01 |
| Tower sinking damage | 1/7 (14.285%) | of maximum hit points per level sunk | provisional | TD-01 |
| Level height | \(1/\varphi\approx0.618\) | of a cell's width | provisional | TD-05 |
| Pile slope | 1 along the grid, 2 diagonally (about 31.7°) | levels per neighbouring cell | provisional | TD-05 |
| Uphill speed factor | \(1/\varphi\approx61.8\%\) (1.236 cells/s) | of flat speed | provisional | TD-05 |
| Downhill speed factor | \(\varphi\approx161.8\%\) (3.236 cells/s) | of flat speed | provisional | TD-05 |
| Fall without damage | 1 | level | provisional | TD-05 |
| Shoring cost | 1 | timber per underground cube dug or mined | provisional | TD-05 |
| Soil slides per tick | open (the answer names 500 to 1,000) | slides | open | TD-05 |
| Flooded building damage | 50% | of maximum hit points, once per flooding | provisional | WA-01 |
| Water depth | whole | levels | provisional | WA-01 |
| Wall thickness | 1 | cell | provisional | WT-03 |
| Tower footprint | 2 × 2 | cells | provisional | WT-03 |
| Gate depth | 1 | cell | provisional | WT-03 |
| Gate closing time | 3 (unchanged; now the tuned number) | s | provisional | WT-04 |
| Workers or attackers on one wall cell | 3 per side (the 8 cells around, less the wall's own) | units | provisional | WT-06 |
| Time between hits | open (1 s proposed for first tests) | s | open | UC-02 |
| Worker hit points | 100 | hit points | provisional | UC-07 |
| Worker damage | highest that still loses to every soldier unit; 9 proposed | per second | provisional | UC-07 |
| Spy hit points | 100 | hit points | provisional | UC-07 |
| Spy resistance | 50% | of all damage except from spies | provisional | UC-07 |
| Irrigated fields | +30% | farm yield | provisional | EC-01 |
| Improved seed | +20% | farm yield | provisional | EC-01 |
| Faster mining | −30% | time to mine a cube | provisional | EC-01 |
| Prospecting reach | 2 | cells from an open cell in sight | provisional | EC-01 |
| Farm size | 3 × 3 | cells, 1 worker | provisional | EC-02 |
| Load | open | resource units per trip | open | EC-03 |
| Blocked job retry | 10 | s | provisional | EC-04 |
| Idle wait after construction | open | s | open | EC-04 |
| Price change after a destroyed trade carrier | −50% for the victim, +50% for the attacker | nonplayer market price | provisional | EC-05 |
| Spy revealed by an act | 30 | s | provisional | SP-01 |
| Glider speed | 4 | cells per second | provisional | GL-01 |
| Rewind allowance | 10 (600 s) | minutes per player per match | provisional | TR-02 |
| Starting workers | 3 | workers on 1 glider | provisional | MS-02 |
| Starting glider altitude | +14 | level | provisional | MS-02 |
| Elimination countdown | 5 | minutes | provisional | MS-03 |
| Match speeds | 1×, 1.5×, 2×, 2.5× | factor | provisional | MS-06 |
| Population target | 300 | units (per player, to be confirmed) | provisional | MS-08 |
| Player pauses | 3 per player, up to 60 s each | pauses | provisional | MS-09 |
| Control groups | F1 to F8 | keys | provisional | UI-02 |
| Several-level view hold time | 1 | s | provisional | UI-02 |
| Ladder climbing speed | 90% up, 110% down | of normal speed | provisional | SW-01 |
| Sluice discharge coefficient | 0.6 | — | provisional | SW-02 |
| Surface deposit size \(S_0\) | to be set (10 recommended) | cubes | provisional | SW-04 |
| Gravity \(g\) | 7.0 (9.81 m/s² with a level of 1.4 m) | levels per second squared | provisional | SW-06 |
| Tree growth curve exponent | 3 | — | settled | SW-07 |
| Players in a match | 2 to 8 | players | settled | SW-08 |
| Permaculture timber interval | 15 | minutes | settled | SW-09 |
| Splitting time | 1/4 of field merging time (30 s for 6 soldiers) | s | provisional | SW-12 |
| Depleted land | fertility below 1 | fertility | provisional | SW-23 |

## How to read the entries

"Current" quotes `GDD.md` exactly. "Proposed" is the replacement or addition. Where only a few words change, the entry gives the sentence before and after. A section number written "new §x.y" is the next free number in its chapter (reading guide of the GDD: numbers are permanent). After approval, the change procedure of `CLAUDE.md` applies: the specification files that cite each changed section, `spec/params.toml` and `spec/glossary.md` follow the GDD. Those files are not listed in each entry.

Several answers touch the same sentences. Where two answers change one sentence, the entry of the later answer gives the combined text: SW-14 with TD-04; SW-01 with TD-05; SW-16 with TR-02; MS-01 with TR-02; SW-17 with MS-04.

---

# Terrain and digging

## TD-01 When does digging under a structure make it collapse?

**Your answer, as I read it.** A structure is held up by the ground under its footprint and under a ring one cell wide all around it. The top layers of that ground, as many levels as the structure is tall, do not count as support; the structure stands as long as at least one unbroken column of ground runs down from below those layers, and collapses as soon as every column has a gap. When it collapses, the ground left above the gaps drops into them, so no material disappears. A tower is the exception: it sinks by the levels the ground under it drops and keeps working, losing 14.285% (1/7) of its maximum hit points per level, and it is destroyed only if its top ends below the surrounding ground.

**Change to the document.**

§6.5, current:

> **Collapse by undermining.** Ground removed under a structure leaves a cavity: open space beneath its footprint, roofed by the ground still left between the cavity and the structure's foundation. A structure collapses under its own weight when the cavity under it is wide enough and its roof thin enough. The span that a roof can carry is larger for a thicker roof and smaller for a heavier structure. The exact limit, as a function of roof thickness in levels and structure weight, is open (§21).

Proposed:

> **Support zone and roof.** A structure's support zone is the cells of its footprint and every cell next to the footprint, diagonals included: a ring one cell wide all around it. A tower on 2 × 2 cells (§5.1) has a support zone of 4 × 4 cells. In each column of the support zone, the roof is the top \(H\) cubes of ground below the surface the structure stands on, where \(H\) is the structure's height in levels. A wall segment and a gate each have their own support zone.
>
> **Support column.** A column of the support zone supports the structure while every cube in it from the bottom of the roof down to level −7 is solid: soil, stone, metal ore, time crystal, or part of a structure such as an underground wall (§5.3). One open cube anywhere below the roof breaks the column.
>
> **Collapse by undermining.** A structure stands while at least one column of its support zone supports it. When the last supporting column breaks, the structure collapses at once. A single column left standing holds the whole structure up.
>
> **What falls.** In each column of the support zone, the solid cubes above the open cubes drop into them, so the column keeps all its material and its surface sinks by the number of open cubes it held. The ground of the roof and of any broken column fills the space beneath it; nothing disappears. An ordinary building, wall segment, gate or sluice that collapses is destroyed and leaves rubble (§6.3) on the cells where it stood.
>
> **Towers sink.** A collapse does not destroy a tower by itself. The tower sinks by as many levels as the ground under its footprint sank (the most that any of its four cells sank), keeps its height, its garrison and its housed units, and goes on working. It loses \(1/7\) of its maximum hit points, 14.285%, for each level it sinks (provisional). A tower whose top ends at or below the level of the ground around its support zone is destroyed.

§6.5, current:

> **Collapse by explosives.** A spy charge set beneath a structure (§12.4) blows out a cube of ground, which counts as cavity under the same rule. A charge large enough to open a cavity past the limit brings the structure down at once.

Proposed:

> **Collapse by explosives.** A spy charge (§12.4) blows out cubes of ground, which count as open cubes under the same rule. A charge that breaks the last supporting column brings the structure down at once.

§6.5, current:

> Consequence: an attacker undermines either slowly, by digging a wide chamber close under the foundation, or at once, with a spy charge in a tunnel beneath it. A defender extends walls and foundations deep (§5.3), so that a tunnel must go deeper and further to get beneath them, and watches for tunnels.

Proposed:

> Consequence: an attacker undermines by digging out a layer under the whole support zone, deeper than the structure is tall, or by digging out everything but one column and blowing that column with a charge of 1 blast cube. A taller structure needs a deeper layer. A structure at least as tall as the ground beneath it is deep has no ground below its roof and cannot be undermined. A defender extends walls deep (§5.3), whose underground part counts as a supporting column, and watches for tunnels.

§23, Towers, walls, gates, new rows:

| Parameter | Value | Status | Section |
|---|---|---|---|
| Undermining support zone | footprint and a ring 1 cell wide | provisional | §6.5 |
| Roof thickness | the structure's height in levels | provisional | §6.5 |
| Tower sinking damage | 1/7 (14.285%) of maximum hit points per level sunk | provisional | §6.5 |

**Follows from it.**

- §21, Design decisions, current: "- Largest cavity span a roof can carry, as a function of roof thickness and structure weight (§6.5); and how much a destroyed tower weakens the wall segments joined to it (§5.4)." Proposed: delete the whole item (TD-02 settles its second half).
- §5.3, current: "Deep foundations and underground wall extensions raise a structure's resistance to undermining (§6.5) but never make it immune." Proposed: "An underground wall extension counts as a supporting column (§6.5), so a wall extended to −7 cannot be undermined by digging alone. It is never immune: units in a tunnel can attack its underground part, and spy charges can blow it out (§12.4)."
- §12.4, current: "For example, a spy can reduce a tower to critical condition while an underground force removes its supporting terrain. The combined effects can cause collapse." Proposed: "For example, workers dig out everything below a tower's roof except one column, and a spy blows that column with a charge of 1 blast cube. The tower collapses at once."
- §11.2: "Undermining the combining center (§6.5) destroys the whole stack: center and university." stays true; the roof of the stack is the height of center and university together.
- §6.3, "Covered buildings collapse" is a separate rule (burial) and stays.
- The glossary terms "structure weight" and "cavity" lose or change their meaning (specification, after approval).

**Still unclear.**

1. Under the proposal, one dug layer that spans the whole support zone anywhere below the roof brings the structure down, even with solid ground between that layer and the roof. Is that what you mean, or must the dug space reach up to the bottom of the roof? Recommended: anywhere below the roof, as proposed; it is the simplest to check and matches "no tiles supporting".
2. A structure at least as tall as the ground beneath it is deep (for example a tower of 7 levels on ground at level 0, which has 7 levels of ground below it) has no ground below its roof, so digging can never bring it down. Is that intended? Recommended: yes; such a structure can still be destroyed by attack and by spy charges.
3. Does a tower lose 1/7 of its maximum hit points per level it sinks whatever its height, or 1/H for a tower of H levels, so that sinking its own height always destroys it? Recommended: 1/7 for every tower, as you wrote; a tower whose top reaches the surrounding ground is destroyed in either case. (Example: a 3-level tower on level 0 whose ground sinks 2 levels loses 2/7, 29%, and stands with its top at +1.)

## TD-02 How much does a destroyed tower weaken the walls joined to it?

**Your answer, as I read it.** Not at all. Each wall segment keeps its hit points and its state when a tower joined to it is destroyed.

**Change to the document.**

§5.4, current:

> How much a failed tower weakens the segments joined to it is part of the open support model (§21).

Proposed:

> A destroyed tower does not weaken the segments joined to it: each keeps its hit points and its structural state.

§5.7, current: "A tower attached to the breached segment stays standing, and the walls on its other sides are unaffected unless the structural support rules of §5.4 say otherwise." Proposed: "A tower attached to the breached segment stays standing, and the walls on its other sides are unaffected unless they lose their own support (§6.5)."

**Follows from it.** §21: the second half of the first design decision goes (deleted with TD-01). A tower that sinks under TD-01 also leaves its joined segments as they were.

## TD-03 What do the five structural states mean?

**Your answer, as I read it.** Option B: the states are only shown, and a structure works fully until it is destroyed. In addition, undermining does not show as structural damage: a structure being undermined looks undamaged until it collapses, so that undermining stays a surprise; the owner can learn of it only by seeing the digging underground.

**Change to the document.**

§6.5, after the list "1. Stable. … 5. Destroyed.", proposed addition:

> The state is shown only: a structure works fully in every state until it is destroyed. The state follows the structure's hit points: Stable above 2/3 of its maximum hit points, Compromised from 1/3 to 2/3, Critical below 1/3 (provisional limits). Collapsing is shown while a structure falls; in the rules it is already destroyed. Destroyed is a ruin or rubble.
>
> Lost support never changes the state. A structure that is being undermined shows the state of its hit points until the moment it collapses. Its owner learns of the digging only by seeing the dug cells (§10.6, §18.5).

§18.7, current:

> - Cracks and deformation indicate structural damage.
> - Dust and falling debris indicate support failure.

Proposed:

> - Cracks and deformation show the structural state, which follows hit points only (§6.5).
> - Dust and falling debris show a collapse while it happens. Lost support shows nothing before the collapse (§6.5).

**Follows from it.**

- §18.7, "No effect hides simulation state." Proposed addition: "No effect shows what the player's sight does not reach (§10.6)." Without it the sentence reads as requiring a visible sign of undermining.
- §12.4's old example of a spy bringing a tower "to critical condition" is replaced under TD-01.
- §5.7, "A structure has hit points and moves through the structural states of §6.5 as it takes damage." stays true.

**Still unclear.**

1. Option B gives no limits between the states. Are Stable above 2/3, Compromised 1/3 to 2/3 and Critical below 1/3 of maximum hit points right, with Collapsing shown only while the structure falls? Recommended: yes.

## TD-04 Does clearing rubble recover its stone and metal?

**Your answer, as I read it.** There is no spoil: soil is soil, the same when dug and moved anywhere. Rubble is not a material of its own: when a wall or tower is destroyed, the soil cells where it stood change their look to rubble and keep a record of its stone and metal. A recycle order mines a rubble cell and returns 63% of that stone and metal; the cell's volume does not change, and it turns back into a plain soil cell in look and in rules. Rubble can also be built on again, and any player can scavenge it.

**Change to the document.**

§3.2, current:

> - Material: soil, stone, metal ore, time crystal, spoil, or open space (§6.2).

Proposed:

> - Material: soil, stone, metal ore, time crystal, or open space (§6.2).
> - For a soil cube that is rubble: the stone and metal it records (§6.3).

§6.2, current: "**Only soil is dug.** Workers dig soil: ordinary ground, farmland, spoil, and fill." Proposed: "**Only soil is dug.** Workers dig soil: ordinary ground, farmland, and rubble. Dug soil stays soil wherever it is put."

§6.2, current: "A mined cube becomes the resource, not spoil." Proposed: "A mined cube becomes the resource, and its place becomes open space."

§6.2, current: "A worker carries one cube at a time: dug soil to a spoil site (§6.3), a mined cube to the nearest building that stores it (§8.1)." Proposed: "… dug soil to a pile site (§6.3), …" (EC-03 adds loads to this paragraph.)

§6.3, title, current "## 6.3 Material conservation and spoil". Proposed "## 6.3 Material conservation and piles".

§6.3, current "- Deposited as spoil heaps." Proposed "- Deposited as piles."

§6.3, current:

> Spoil, fill, and rubble are one material. Fill is spoil placed to raise ground, and rubble is what a collapse or a blast leaves; both are spoil and are dug and moved as spoil.

Proposed:

> Dug soil is soil. It is the same material wherever it is dug and wherever it is put; no separate material exists for dug or moved soil. Fill is soil placed to raise ground.
>
> **Rubble.** When a wall, tower or other structure is destroyed, the soil cube at the surface of each cell it stood on becomes rubble. A rubble cube is a soil cube that is drawn as rubble and records the stone and metal of the structure that stood there. Rubble adds no volume: the structure's material does not become cubes. A rubble cube can be built on like any soil. A worker of any player given a recycle order mines it (§8.7): the worker recovers the fraction \(q\approx63\%\) of the stone and metal it records, and the cube turns back into plain soil, in look and in rules, with no change of volume.

§6.3, current: "**Moving spoil.** Workers carry spoil out of a tunnel through its mouth to a spoil site. A worker carrying spoil through a filled channel moves at the water speed (§7.3)." Proposed: "**Moving dug soil.** Workers carry dug soil out of a tunnel through its mouth to a pile site. A worker carrying soil through water moves at the water speed (§7.3)."

§6.3, current: "**Spoil sites.** By default the workers choose the spoil site: …" Proposed: "**Pile sites.** By default the workers choose the pile site: …" (rest of the paragraph unchanged).

§6.3, current: "Consequence: heaps beside a tunnel mouth show anyone who sees them that a tunnel exists. To hide a tunnel, a player assigns a spoil site away from it and pays the extra carrying time." Proposed: "Consequence: piles beside a tunnel mouth … a player assigns a pile site away from it …"

§6.4, title, current "## 6.4 Spoil and terrain interaction", proposed "## 6.4 Piles and terrain interaction". Current "Spoil changes the surface environment." Proposed "Piled soil changes the surface environment."

§5.7, current:

> The rubble stays on the terrain as spoil (§6.3), and the stone and metal in it can be recovered by recycling (§8.7).

Proposed:

> The segment's cells become rubble (§6.3), which records the segment's stone and metal; a recycle order recovers 63% of them (§8.7).

§5.7, rule 3, after "The rubble returns the recycling fraction \(q\approx63\%\) of the segment's stone (§8.7); the remaining 37% comes from the player's stock.", proposed addition: "Repair uses up the rubble's record, and the cells turn back into plain soil."

§8.7, after "It recovers the fraction \(q\) of the stone and metal in it.", proposed addition: "Mining rubble removes no soil: the rubble cube turns back into plain soil (§6.3). Any player's workers can recycle rubble."

Word changes, same meaning:

| Section | Current | Proposed |
|---|---|---|
| §1.3 | "recycling losses, spoil disposal, and water transportation" | "recycling losses, disposal of dug soil, and water transportation" |
| §6.1 | "which costs more excavation and produces more spoil" | "which costs more excavation and produces more dug soil" |
| §6.2 | "a big dig with a short haul to its spoil site" | "… to its pile site" (see also SW-10) |
| §7.4 | "blocking them with spoil" | "blocking them with soil" |
| §7.5 | "A worker dries a mud cell at once by laying spoil on it." | "… by laying soil on it." |
| §7.5 | "A defender who needs a crossing sooner lays spoil across it." | "… lays soil across it." |
| §7.7 | "- Spoil deposited into a channel can block it." | "- Soil deposited into a channel can block it." |
| §8.5 | "at the cost of excavation, spoil, and flooding risk" | "at the cost of excavation, carrying the dug soil, and flooding risk" |
| §9.1 | "- Moving spoil." | "- Moving dug soil." |
| §15.2 | "- Spoil deposition." | "- Soil deposition and rubble records." |
| §16 | "- Spoil sites (§6.3)." | "- Pile sites (§6.3)." |
| §18.4 | "- Spoil: heaps and fill, one material (§6.3)." | "- Rubble: soil that records stone and metal (§6.3)." |
| §18.9 | "and its spoil site with the pile it will make" | "and its pile site with the pile it will make" |
| §18.9 | "fills a volume with spoil instead (§6.3)" | "fills a volume with soil instead (§6.3)" |
| §18.9 | "sees its full cost and spoil before committing a worker" | "sees its full cost and its pile before committing a worker" |
| §19.1 | "- Material conservation and spoil." / "- Spoil deposition." | "- Material conservation and piles." / "- Soil deposition." |
| §20 Phase 3 | "automatic safe spoil sites"; "spoil transport and deposition"; "spoil effects on building placement" | "automatic safe pile sites"; "transport and deposition of dug soil"; "pile effects on building placement" |
| §22 | "- Spoil changes the surface and must be managed." | "- Dug soil changes the surface and must be deposited somewhere." |
| §23 | "## Digging, spoil, water" | "## Digging, piles, water" |

**Follows from it.**

- §12.4, current: "Terrain inside it caves in and becomes spoil (§6.3)." Spoil no longer exists, so this sentence needs a new end; see question 2.
- "Spoil site" becomes "pile site" (a new term built from the glossary's chosen word "pile"). The glossary entries "spoil", "spoil site", "fill" and "rubble" change after approval.
- SW-14 is answered in full by this change.

**Still unclear.**

1. When a worker digs a rubble cube away with a dig order, or a building is placed on rubble, what happens to its record of stone and metal? Recommended: a dig order moves it as plain soil and the record is lost; a building placed on rubble keeps the record under it, to be recycled once the building is gone.
2. What does a spy charge leave of the ground it blows out, now that there is no spoil? Recommended: the blown-out cubes become open space and their material lands as soil on the open cells around the blast, settling by the pile rule (§6.3); stone, ore and crystal in the blast become soil, as they became spoil before.

## TD-05 How steep a step can a unit walk, and what happens when the ground under it is dug away?

**Your answer, as I read it.** A level is shorter than a cell is wide: its height is \(1/\varphi\approx0.618\) of a cell's width (the "golden scale"), so a slope of 1 level per cell, which a pile has, rises at about 31.7°, the angle at which dry sand comes to rest. A unit walks a step of 1 level; uphill and downhill speeds are set by factors based on the golden ratio. Piles settle by checking all 8 neighbouring cells. A unit can fall one whole level without damage. Underground digging and mining never collapse by slope, but each underground cube removed costs 1 timber.

**Change to the document.**

§3.2, current:

> A cube is the volume of one cell at one level (§6.2), and it is a true cube: a cell is as wide as a level is tall, about 1.4 m, the height of a 1-soldier figure being 1.28 levels (§18.2). Soil piles and ramps, at 1 level per cell, therefore slope at 45°.

Proposed:

> A cube is the volume of one cell at one level (§6.2). A level is not as tall as a cell is wide: a level's height is \(1/\varphi\approx0.618\) of a cell's width, where \(\varphi=(1+\sqrt5)/2\approx1.618\) is the golden ratio. A level is about 1.4 m tall, the height of a 1-soldier figure being 1.28 levels (§18.2), so a cell is about 2.27 m wide. A slope of 1 level per cell, which piles and ramps have, therefore rises at \(\arctan(1/\varphi)\approx31.7°\), close to the 32° at which dry sand comes to rest. The simulation counts whole cells and whole levels; the ratio is used only to draw the world (§19.4).

§6.3, current:

> **Piles.** Deposited soil piles up. It stands at most 1 level higher than any cell next to it (provisional); soil above that slides to the lowest neighbouring cell, and keeps sliding until every slope meets the limit. A pile therefore spreads as it grows: a pile 3 levels high covers a square 5 cells wide.

Proposed:

> **Piles.** Deposited soil piles up. Soil is checked against all 8 cells next to it. It stands at most 1 level higher than a neighbouring cell along the grid, and at most 2 levels higher than a diagonal neighbour (provisional). Soil above that slides one cube at a time to the lowest such neighbour, and keeps sliding until every slope meets the limit. Checking the diagonal neighbours too keeps piles round instead of diamond-shaped. A pile therefore spreads as it grows: a pile 3 levels high reaches 2 cells out from its top in every grid direction. Slides are processed in a fixed order and at most a fixed number per tick (§19.4), so a large collapse spreads over several ticks.

§6.2, proposed addition after "**One cube per trip.**":

> **Shoring.** Removing a cube that has ground above it, by digging or by mining, costs 1 timber (provisional). The timber shores the space, so dug space underground never slides or caves in by the pile rule (§6.3). Removing a cube with open sky above it costs no timber.

§6.1, current: "A tunnel's cost is the cubes dug to make it: length × width × height (§6.2)." Proposed: "A tunnel's cost is the cubes dug to make it, length × width × height, and 1 timber for each of those cubes (§6.2)."

§10.5, current:

> Every unit moves 2 cells per second on flat ground, whatever its size, 90% of that going uphill and 110% going downhill.

Proposed:

> Every unit moves 2 cells per second on flat ground, whatever its size. A step to a neighbouring cell 1 level higher or lower can be walked; a difference of 2 levels or more is a cliff. Going uphill a unit moves at \(1/\varphi\approx61.8\%\) of its flat speed, 1.236 cells per second, and going downhill at \(\varphi\approx161.8\%\), 3.236 cells per second (provisional). The two factors multiply to 1. Over equal distances up and down, the average speed is \(2/\sqrt5\approx89.4\%\) of flat speed, 1.789 cells per second.

§10.5, current:

> **Fall damage.** A unit that falls or jumps loses 5% of its maximum hit points for each level it falls. The same rate applies to every fall: from a broken ladder (§5.6), a glider hitting a wall (§13.5), or a jump from a wall top (§5.1). Climbing a wall by ladder counts as going uphill (§5.6).

Proposed:

> **Falling.** A unit whose ground is dug away or caves in falls to the ground below it. A fall of 1 level does no damage. A unit that falls or jumps 2 levels or more loses 5% of its maximum hit points for each level it falls (see the question below). The same rate applies to every fall: from a broken ladder (§5.6), a glider hitting a wall (§13.5), a jump from a wall top (§5.1), or ground that gives way. Climbing a ladder has its own speed (§5.6).

§10.2, current: "Going uphill a unit moves at 90% of that speed and going downhill at 110% (§10.5)." Proposed: "Going uphill a unit moves at 61.8% of that speed and going downhill at 161.8% (§10.5)."

§19.4, "Slow systems", proposed addition: "Soil sliding (§6.3) processes at most a fixed number of slides per tick, in a fixed order, so that a large collapse costs the same time per tick as a small one. The number is set by measurement (§21); the answer of 2026-12-09 names 500 to 1,000."

§23, current rows and proposed rows:

| Current | Proposed |
|---|---|
| Soil pile slope \| at most 1 level above each neighbouring cell \| provisional \| §6.3 | Soil pile slope \| at most 1 level above a neighbour along the grid, 2 above a diagonal neighbour; about 31.7° \| provisional \| §6.3 |
| Movement \| 2 cells/s; 90% uphill, 110% downhill \| settled \| §10.5 | Movement \| 2 cells/s; uphill \(1/\varphi\approx61.8\%\), downhill \(\varphi\approx161.8\%\) \| 2 cells/s settled; factors provisional \| §10.5 |
| Fall damage, every fall \| 5% of maximum hit points per level \| settled \| §10.5 | Fall damage \| none for 1 level; 5% of maximum hit points per level from 2 levels \| provisional \| §10.5 |

New rows: "Level height \| \(1/\varphi\approx0.618\) of a cell's width \| provisional \| §3.2"; "Shoring \| 1 timber per cube removed under ground \| provisional \| §6.2"; "Soil slides per tick \| — \| open \| §19.4".

**Follows from it.**

- §10.2, current: "The limit scales with approach speed: a unit approaching uphill (90% speed) keeps them only up to 0.39 cells, and through mud (50%) only up to 0.22, so at 0.4 these three fights can flip when the smaller unit attacks uphill or through mud." Proposed: "… a unit approaching uphill (61.8% speed) keeps them only up to about 0.27 cells, …". The value must be recomputed with the fight model, after UC-02.
- §5.6 and §5.7: ladder climbing was defined as hill speed. SW-01 gives the ladder its own provisional 90% and 110%, so the ladder times of §5.6 (4.0 s, 7.1 s) and the 55 units of §5.7 stay true. See SW-01.
- §6.4, "Units walk up it at hill speed (§10.5)": now 61.8% up. "a ramp to a wall of height \(H\) reaches \(H\) cells out from the wall" stays true.
- §5.1, "a jump from 10 levels costs half its hit points, and from 20 levels or more it dies" stays true if every level of a fall of 2 or more counts (question 4).
- §12.4, current: "A charge of \(v\) blast cubes destroys a cube of the world \(\sqrt[3]{v}\) cells on a side" and "clear a block 7 cells wide, 7 deep, and 7 high". Proposed: "destroys a block \(\sqrt[3]{v}\) cells wide, \(\sqrt[3]{v}\) cells deep and \(\sqrt[3]{v}\) levels high"; "a block 7 cells wide, 7 cells deep, and 7 levels high".
- §10.6 sight: the ratio changes nothing, because blocking is checked in cells and levels and a change of vertical scale keeps every line above or below the same points.
- §7.8: the value of \(g\) in game units depends on the length of a level (SW-06).
- §21, Playtesting values, current: "- Soil pile slope, 1 level per cell (§6.3)." Proposed: "- Soil pile slope, 1 level per cell along the grid and 2 per diagonal cell (§6.3); shoring timber per underground cube (§6.2)." Technical values, new item: "- Soil slides processed per tick (§19.4)."

**Still unclear.**

1. Your answer lists four pairs of uphill and downhill factors. Which pair applies? Your first line ties the slope to the golden scale and its \(1/\varphi\), which is the uphill factor of the "Golden Reciprocal" pair. Recommended: Golden Reciprocal, uphill 61.8%, downhill 161.8%, 89.4% on average over equal distances up and down.
2. Your first line chooses the golden scale (a level is 0.618 of a cell, 31.7°); the note also recommends a 2:3 scale (0.667 of a cell, 33.7°), and its code line uses 0.6667. Which scale? Recommended: the golden scale, as in your first line.
3. Which length stays about 1.4 m? If the level stays 1.4 m, figures stay 1.8 m tall and a cell becomes 2.27 m wide, so units walk 4.5 m/s. If the cell stays 1.4 m, a level becomes 0.87 m and a 1-soldier figure (1.28 levels) is 1.1 m tall. Recommended: the level stays 1.4 m.
4. Does a fall of 2 levels or more cost 5% for every level it falls, and can a unit choose to jump down a cliff of 2 levels or more, as it can from a wall top? Recommended: every level counts, so §5.1's examples stay true; units do not jump down cliffs, and paths use only steps of 1 level, as your note's path rule says; only a jump from a wall top (§5.1) is chosen.
5. Your answer implies that soil not shored by timber slides to the pile slope. Does that apply to the sides of an open pit or trench dug from the surface, so that such a side cannot stand steeper than 1 level per cell? Recommended: yes for soil faces; stone, ore and crystal faces never slide. Consequence: an open trench can be walked down and up in steps of 1 level, so a trench stops an army only when filled with water or lined by walls.

---

# Water

## WA-01 What does water on the surface do to units, buildings and farms?

**Your answer, as I read it.** Water depth counts in whole levels, and water fills only up to the water level of its source. Water disables a building only when it covers the building completely; it then takes 50% of the building's maximum hit points, in place of 20%. Berms matter and are part of the strategy.

**Change to the document.**

§7.1, after "Water must have finite volume. Diverting water into one channel reduces the amount available elsewhere.", proposed addition:

> **Whole levels.** Water is counted in whole cubes: each cube of open space is either full of water or dry, and the depth of water is a whole number of levels. Water never rises above the water level of its source: a spring, stream, pond or reservoir fills the cells connected to it only up to its own level.

§6.6, current:

> A flooded underground building loses 20% of its maximum hit points once per flooding and stops working. It works again only after the water is drained (§7.9) and the building repaired.

Proposed:

> A building, underground or on the surface, that water covers completely loses 50% of its maximum hit points once per flooding (provisional) and stops working. It works again only after the water is drained (§7.9) and the building repaired. Water that does not rise over the building's top does it no harm.

§6.6, current: "Consequence: underground buildings are hidden from the surface (§10.6) and safe from surface attack, but one breach of water into their tunnels disables all of them at once." Proposed: "… but one breach of water into their tunnels disables every one that the water covers completely."

§7.6, current: "**Underground buildings** that flood lose 20% of their maximum hit points and stop working until drained and repaired (§6.6)." Proposed: "**Buildings** that water covers completely lose 50% of their maximum hit points and stop working until drained and repaired (§6.6)."

§7.7, after "- Building a berm can protect a base from flooding.", proposed consequence below the list: "Consequence: water released above a low base disables every building it covers; a berm higher than the water level of the source keeps it out."

§3.2, current: "- Water volume (§7.1)." Proposed: "- Water: full or dry (§7.1)."

§23, current row: "Flooded underground building \| loses 20% of maximum hit points \| settled \| §6.6". Proposed: "Flooded building, surface or underground \| loses 50% of maximum hit points once, when covered completely \| provisional \| §6.6". New row: "Water depth \| whole levels; never above the source's level \| provisional \| §7.1".

**Follows from it.**

- Units on surface water float and move at 2× (WA-02, §7.3); drowning stays limited to underground cells (§7.6), as now.
- §7.8: an open sluice passes water by the orifice equation, which gives fractions of a cube per second. With whole cubes, the flow must be counted until a whole cube has passed (question 1). The same holds for the fixed inflow of springs and streams (§7.1).

**Still unclear.**

1. Is water stored only in whole cubes, with inflows and sluice flows counted in fractions until a whole cube has built up and then moved, or may a cell hold part of a cube while only whole cubes count for effects? Recommended: whole cubes only, with fractions counted until a cube is complete.
2. What does water do to a farm? A farm lies flat on the ground, so any water on it covers it. Recommended: a farm cell under water produces nothing while flooded and loses no fertility.

## WA-02 What turns a dug trench into a channel?

**Your answer, as I read it.** A channel is what it is in real life: a ditch full of water that boats and swimmers can use. Every cell full of water is navigable. A channel is any waterway, and usually a trench dug one cell wide and as long as needed for transport.

**Change to the document.**

§3.2, current: "Each surface cell also holds its fertility (§8.2), timber stock (§8.4), and surface condition: ordinary, farmland, mud (§7.5), or channel." Proposed: "Each surface cell also holds its fertility (§8.2), timber stock (§8.4), and surface condition: ordinary, farmland, or mud (§7.5). A surface cell full of water is a channel cell (§7.2); this follows from its water and is not stored separately."

§7.2, proposed addition at the start of the section:

> **What a channel is.** A channel is any waterway. Every surface cell full of water, natural or dug, is navigable: units and workers float in it and move at water speed (§7.3). A channel built for transport is usually a trench one cell wide and as long as the route, dug with the excavation tool (§18.9) and filled by letting water in. No separate channel building or tool exists.

§7.3, current: "A filled water channel doubles movement speed:" Proposed: "Every cell full of water, natural or dug, doubles movement speed:".

§7.5, after "After draining, the channel becomes temporarily muddy.", proposed addition: "Every surface cell that was full of water and drains becomes mud, whether it was a dug channel, a pond, or a stream bed."

§18.9, Excavation volumes, proposed addition: "A trench dug to water fills and becomes a channel (§7.2)."

**Follows from it.**

- §7.4: a moat or any natural stream is also a fast route for the enemy. Proposed consequence after "An opponent can use a functioning water channel.": "Consequence: a moat full of water carries an attacker at twice land speed along the wall."
- §7.6, "A flooded cell is passable only by swimming." disagrees with "every cell full of water is navigable" for flooded tunnels (question 1).

**Still unclear.**

1. In a flooded underground cell, does a unit move at water speed (2×, as on every water cell) or at the open swimming speed of §7.6? Recommended: 2× everywhere; the unit still drowns after 7 s without air, and "swimming speed" leaves §21 and §23.

---

# Walls and towers

## WT-01 Is a tower's housing also the number of units that fit inside it?

**Your answer, as I read it.** Yes. A tower holds inside as many soldiers and workers as its housing number; a combined unit counts its soldiers.

**Change to the document.**

§4.4, after "- Housing in the lower levels for workers and soldiers.", proposed addition:

> **Room inside.** A tower holds inside at most as many soldiers and workers as its housing, \(H+1\). A combined unit counts as its number of soldiers. A unit that would pass that number cannot enter.

§13.11, current: "**Retaking a tower.** The owner sends units into the tower." Proposed: "**Retaking a tower.** The owner sends units into the tower, up to its housing (§4.4)."

§23, current row "Tower housing \| height + 1 \| settled \| §4.4". Proposed "Tower housing \| height + 1; also the most soldiers and workers it holds inside \| settled \| §4.4".

**Follows from it.** §10.7: hiding a large army from the enemy's count now needs many towers or tall ones; the consequence of §10.7 stays true. §12.2: a spy inside an enemy tower takes room there like a worker.

**Still unclear.**

1. Does the unit in the top position count toward the room inside? §4.4 says the top holds "one unit of any size", which a short tower could not hold if it counted (a 6-soldier unit on a 2-level tower of housing 3). Recommended: the top unit does not count; the room inside counts only the units in the lower levels.

## WT-02 Does a breach or an open gate open a player's zone of control?

**Your answer, as I read it.** The zone is the space between the walls and the city center. A hole in the wall means the ring no longer encloses that space, so the space has no zone until the hole is closed.

**Change to the document.**

§5.8, Extent, after "A city center or time tower that no wall encloses gives a zone out to 5 cells around it.", proposed addition:

> An area counts as enclosed only while its ring of walls, towers and gates is closed. A breach (§5.7) opens the ring: until it is repaired, the area is not enclosed, and each city center and time tower in it gives a zone of 5 cells around it only. A ring that has not yet been closed encloses nothing.

**Follows from it.**

- §5.8, Victory, current: "The ruins lie in the enemy's zone, so this is possible only after the enemy has lost every city center and time tower." With a breached ring, the ruins of a time tower can lie outside every 5-cell zone while the enemy still has a city center (question 3). Proposed, if the recommended answer is taken: "Building there is possible once the ruins lie outside the enemy's zone: after the enemy has lost every city center and time tower, or while its ring is breached and the ruins lie more than 5 cells from its remaining city centers."
- Consequence to add after the Extent paragraph: "Consequence: an attacker who breaches a ring can build inside it, for example a tower, until the breach is repaired, so breach repair (§5.7) becomes urgent."
- §12.2: a spy's zone-dependent rules (spy duels, sluices, black market stock) follow the zone as it shrinks during a breach.

**Still unclear.**

1. Does an open gate open the ring as a breach does? Recommended: no; a gate, open or closed, is part of the ring, so a sortie does not shrink the zone.
2. Where the 5-cell zones of two players' unenclosed city centers overlap, who owns the overlap? Recommended: the player whose city center was completed first.
3. While a ring is breached, may an enemy build a time tower on the ruins of this player's time tower if those ruins lie outside the remaining 5-cell zones, and so eliminate a player who still has a city center? Recommended: yes; it follows from the zone rule and makes a breach near the time tower dangerous.

## WT-03 How does a wall lie on the grid, and how large is a tower?

**Your answer, as I read it.** A wall is 1 cell thick; a segment at an angle fills every cell its line touches, so it has no corner gaps; a segment has no greatest length; a tower stands on 2 × 2 cells; a gate is 1 cell deep.

**Change to the document.**

§5.1, after "The result is a system of connected fortifications that can form polygons and enclosed areas.", proposed addition:

> **On the grid.** A wall is 1 cell thick. A segment at an angle to the grid fills every cell its straight line touches, so a diagonal wall has no gaps at its corners. A segment has no greatest length. A tower stands on 2 × 2 cells. A gate is 1 cell deep.

§23, new rows: "Wall thickness \| 1 cell \| provisional \| §5.1"; "Tower footprint \| 2 × 2 cells \| provisional \| §5.1"; "Gate depth \| 1 cell \| provisional \| §5.1".

**Follows from it.** §5.5 defined \(w\) as the wall thickness; WT-04 removes \(w\). TD-01: a tower's support zone is 4 × 4 cells. §5.1 "A wall top is one unit wide" agrees with a wall 1 cell thick and one unit per cell (UC-04).

## WT-04 Are the gate times set directly, or computed from wall thickness and unit spacing?

**Your answer, as I read it.** The closing time of 3 s is the number to tune; opening takes a third of it. Wall thickness and unit spacing are not used.

**Change to the document.**

§5.5, current:

> **Opening and closing time.** A gate opens fast and closes slowly. Closing time is set from unit speed so that an enemy unit following directly behind the owner's last outgoing unit can pass through before the gate shuts:
>
> \[
> T_{\mathrm{close}}=\frac{w+d}{v_0}
> \]
>
> \[
> T_{\mathrm{open}}=\frac{T_{\mathrm{close}}}{3}
> \]
>
> where:
>
> - \(w\) is the depth of the gate opening, which is the wall thickness.
> - \(d\) is the spacing between consecutive units in a moving column.
> - \(v_0\) is the normal speed of a single soldier.
>
> The target values are \(T_{\mathrm{open}}=1\) s and \(T_{\mathrm{close}}=3\) s. Tune \(w\), \(d\), and \(v_0\) together to reach them.

Proposed:

> **Opening and closing time.** A gate opens fast and closes slowly. It closes in \(T_{\mathrm{close}}=3\) s (provisional) and opens in a third of that:
>
> \[
> T_{\mathrm{open}}=\frac{T_{\mathrm{close}}}{3}=1\ \mathrm{s}
> \]
>
> The closing time is the number that testing tunes; the opening time follows from it. The closing time is long enough that an enemy unit following directly behind the owner's last outgoing unit can pass through before the gate shuts.

§23, current row "Gate opening and closing time \| 1 s and 3 s \| provisional \| §5.5". Proposed: "Gate closing time \| 3 s \| provisional \| §5.5" and "Gate opening time \| a third of the closing time \| settled \| §5.5".

**Follows from it.** \(v_0\) stays in §5.5 for the ducking speed. The glossary symbols \(w\) and \(d\) are no longer used.

## WT-05 Do underground walls get the wall discount on their depth cost?

**Your answer, as I read it.** The cost rises with each level of depth, counted from the surface the wall is built on, in the same way as it rises with height.

**Change to the document.**

§5.3, current:

> An underground wall can extend down to the lowest terrain level, −7. Each level of depth costs more than the level above it, on the same curve as tower height (§4.2): a wall extended \(D\) levels deep costs \(C\left(e^{D/a}-1\right)\) on top of its surface cost.

Proposed (with the recommended answer to the question below):

> An underground wall can extend down to the lowest terrain level, −7. Its depth \(D\) is counted in levels down from the surface the wall is built on. Each level of depth costs more than the level above it, exactly as a level of the wall's height does (§5.2): a wall extended \(D\) levels deep costs \(\beta\,C\left(e^{D/a}-1\right)\) on top of its surface cost.

§23, current row "Underground wall depth cost \| \(C\left(e^{D/a}-1\right)\) on top of the surface cost \| settled form \| §5.3". Proposed: "Underground wall depth cost \| \(\beta\,C\left(e^{D/a}-1\right)\) on top of the surface cost, \(D\) counted from the wall's surface \| settled form \| §5.3".

**Follows from it.** §5.3's consequence "deep walls are possible but expensive" stays true, at a lower price than before.

**Still unclear.**

1. "Same as height": does a level of depth cost the same as a level of the wall's own height (with the wall discount \(\beta\)), or the same as a level of tower height (without it)? Recommended: the same as the wall's own height, with \(\beta\), as proposed above.

## WT-06 How many workers can build or repair one structure at once?

**Your answer, as I read it.** Any number; the time divides by the number of workers. Workers work from the cells next to the structure, diagonal cells included, so 3 workers can repair one cell of wall from one side, just as 3 units can attack one cell of wall. This matters most for wall repair.

**Change to the document.**

§9.1, after the list of functions, proposed addition:

> **Workers on one structure.** Any number of workers can build or repair one structure. Each works from a cell next to it, diagonal cells included, so up to 3 workers work on one cell of a straight wall from each side. The time divides by the number of workers.

§5.7, rule 3, current: "Repair takes provisionally twice as long as the breach took to make, and cannot proceed while an enemy unit stands in the breach." Proposed (with the recommended answer to question 2): "Repair by one worker takes provisionally twice as long as the breach took to make, divided by the number of workers repairing (§9.1), and cannot proceed while an enemy unit stands in the breach."

**Follows from it.** UC-06 relies on the same positions for attackers: "3 attackers on the same spot, 3 on each side". §10.2 gives every unit an attack range of at least 5 cells, so the 3-per-side limit holds for attackers only if attacks on structures are made from a touching cell (question 1).

**Still unclear.**

1. §10.2 gives every unit a range of 5 cells or more, so any number of units in range can strike one wall cell. Your answers to WT-06 and UC-06 limit attackers to 3 per side of a wall cell. Are attacks on a structure made only from a cell touching it, while attacks on units keep their range? Recommended: yes.
2. Is the breach repair time of §5.7 (twice the time the breach took) the time for one worker, divided by the number of workers? Recommended: yes.

---

# Units and combat

## UC-01 Do all three soldier types have 100 hit points and deal 10 damage per second?

**Your answer, as I read it.** Yes: every soldier of every type has 100 hit points and deals 10 damage per second, and the symmetry rule stays. These are starting values: damage per second must be low enough that fights do not end in about 10 seconds, which is short if producing a unit takes long, so testing will change them.

**Change to the document.**

§10.2, after the paragraph on resistance and before "**Range and movement.**", proposed addition:

> **Hit points and damage.** Every soldier of every type has 100 hit points and deals 10 damage per second (provisional). These are starting values. Testing is expected to lower the damage per second so that fights last long enough to be played: at 10 per second, two single soldiers settle a fight in about 10 s. Any change keeps the symmetry rule below.

§23, current row: "Soldier hit points and damage, reference values \| 100 hit points, 10 damage per second \| provisional \| §5.7". Proposed: "Soldier hit points; soldier damage \| 100 hit points; 10 damage per second, every type \| provisional \| §10.2".

**Follows from it.**

- §5.7 rule 1, §5.7's brute table, §7.6 and §10.10 compute with 100 and 10. They hold at the starting values. If damage per second is lowered, the wall hit points of §5.7 ("1,400 per level, provisional and set against soldiers of 100 hit points dealing 10 damage per second") must fall in the same proportion to keep a breach near one minute, or breaches take longer. Proposed addition to §5.7 rule 1: "When soldier damage changes (§10.2), wall hit points per level change in the same proportion."
- §7.6's figures ("a single soldier dies 17 s after the water reaches it") depend only on hit points and stay true.

## UC-02 How does a unit's damage reach its target?

**Your answer, as I read it.** Damage arrives in separate hits. How often hits come must be tuned so that fights last long enough to be enjoyable.

**Change to the document.**

§10.2, after the new paragraph of UC-01, proposed addition:

> **Hits.** A unit deals its damage in separate hits. Each attack of a unit deals one hit every \(t_{\mathrm{hit}}\) seconds, of damage per second times \(t_{\mathrm{hit}}\), before resistance. \(t_{\mathrm{hit}}\) is the same for every unit and is set in testing (open, §21); the first tests use 1 s, one hit of 10 damage per attack. A hit lands at the moment it is dealt and cannot miss; shots and whip strikes are drawn for show. Hits that two units deal each other in the same tick both land.

(The last two sentences depend on the question below.)

§15.2, current: "- Projectile positions." Proposed: delete, if hits land at once.

§21, Playtesting values, new item: "- Time between hits, \(t_{\mathrm{hit}}\) (§10.2)." §23, Units, new row: "Time between hits \(t_{\mathrm{hit}}\) \| — (1 s in the first tests) \| open \| §10.2".

**Follows from it.**

- §10.2, Range head start, and §10.3: the 195 fights in which a smaller unit wins, the margin of 0.217 s, the percentages of hit points kept in every table of §10.3, the recommendation example of §10.7, and the field-merge example of §10.8 were computed for damage that flows evenly. With hits, which unit hits first can decide a close fight. All of them must be recomputed with the chosen \(t_{\mathrm{hit}}\), and the text changed where a winner changes. §10.3's "attack round" becomes one hit of each attack.
- §5.7: the brute survival formula \(T_s\) and its table assume an even flow; with hits they are rounded to whole hits.
- §19.7, the test "all 195 fights in which a smaller unit beats a larger one on flat ground keep their winner" must be restated from the recomputed list.
- §7.6, flooding damage of 10 hit points per second, is not an attack and can stay an even flow.

**Still unclear.**

1. Does a hit land at the moment it is dealt (shots drawn for show only, never missing), or do projectiles fly for a time and land later? Recommended: they land at once and cannot miss; "projectile positions" leaves §15.2.

## UC-03 What does a soldier do on its own when an enemy comes near?

**Your answer, as I read it.** An idle soldier attacks enemies in its range. It picks the enemy it beats with the most hit points kept, the closest of those, then the next by the same rule, and so on. It chases an enemy any distance inside its zone of control, and outside the zone no farther than its starting line of sight.

**Change to the document.**

New §10.11, proposed:

> ## 10.11 Soldier behaviour without orders
>
> A soldier unit that has no order attacks enemy units in its range. Among them it picks the one it beats one-on-one (§10.3) with the most hit points kept; among equals, the closest. When that enemy dies, it picks the next by the same rule.
>
> **Chasing.** The unit follows an enemy that moves out of its range. Inside its player's zone of control (§5.8) it follows the enemy anywhere. Outside the zone it follows no farther than its sight radius (§10.6) from the cell where the chase began. It then returns to that cell.
>
> **Hold position.** A unit given the order hold position (§18.10) attacks enemies in range and never moves.

§4.5, proposed addition: "The unit in the top position picks its targets by the rule of §10.11; it cannot leave the tower to chase."

**Follows from it.** The choice "beats with the most hit points kept" uses the fight results of §10.3, which UC-02 changes to hits. UI-01 includes hold position and attack-move; an attack-move uses the same target choice.

**Still unclear.**

1. What does "no farther than starting LOS outside ZOC" mean? Recommended: outside its zone, the unit chases while the enemy stays within its sight radius of the cell where the chase began; an enemy that leaves its zone while being chased from inside is followed by the same limit, measured from that cell.
2. Which enemy does it attack when it beats none of those in range? Recommended: the one it loses to by the smallest margin, that is, the one that would keep the fewest hit points; among equals, the closest.

## UC-04 How much open ground does a unit take, and do units block each other there?

**Your answer, as I read it.** Each unit stands on one cell, whatever its size. A player's own and allied units pass each other; enemy units block each other, as on wall tops. You may move later to occupancy by size, with larger units taking more cells.

**Change to the document.**

§10.5, after the movement paragraph, proposed addition:

> **Room on open ground.** Each unit stands on one cell, whatever its size. A player's own units and its allies' units pass each other; enemy units block each other, as on wall tops (§5.1).

§5.1, current: "Units of the same team pass each other on it." Proposed: "A player's own units and its allies' units (§5.8, Teams) pass each other on it."

§6.1, current: "Its width is the number of units that can stand side by side in it." Proposed: "Its width in cells is the number of units that can stand side by side in it."

**Follows from it.** WT-06 and UC-06 count positions around a wall cell by this rule. Your note about occupancy by size is a possible later change and enters no rule now.

## UC-05 From which level is height counted for sight, and how far does a unit see in a tunnel?

**Your answer, as I read it.** Height counts from the ground the unit stands on, relative to the ground it looks at. A unit standing on level −5 in a cavern sees farther, with the height bonus, across floors at −6 and −7; a unit on +6 has no bonus toward or past a rise of +7 directly in front of it, which also blocks its view. This is how sight works in the real world, with higher ground hiding what lies behind it.

**Change to the document.**

§10.6, current:

> map cells, where \(R_0\) is the base sight radius of the observer's type and \(h\) is the observer's elevation in levels above the map's base ground level: terrain height plus the height of the tower level or wall top it stands on. Each level of elevation adds one cell of sight radius.

Proposed:

> map cells, where \(R_0\) is the base sight radius of the observer's type and \(h\) is the observer's height above the ground it looks at: the level of the ground the observer stands on, plus the height of the tower level or wall top it stands on, minus the level of the ground in the cell looked at. Where that ground is as high as the observer or higher, \(h=0\): the observer sees out to \(R_0\) toward it and no farther. Each level the observer stands above the ground it looks at adds one cell of sight radius toward that ground. Higher ground between the observer and a cell hides that cell (Blocking, below). Example: a unit standing on level −5 in a cavern sees farther across floors at −6 and −7; a unit on +6 gains nothing toward a rise of +7 in front of it and does not see past it.

§10.6, current: "Units underground are not visible from the surface. An underground observer sees along open tunnel only." Proposed: "Units underground are not visible from the surface. An underground observer sees through open space only, out to its sight radius by the rule above."

§4.3, current: "where \(R_0=6\) and \(h\) is the elevation of the tower's top in levels above the map's base ground level: terrain height plus tower height." Proposed: "where \(R_0=6\) and \(h\) is the height of the tower's top above the ground of the target, by the rule of §10.6: the level of the tower's foundation plus its height, minus the target's ground level, and never below 0."

§4.1, current: "- Sight: each level of elevation adds one cell of sight radius (§10.6)." Proposed: "- Sight: each level of height above the ground looked at adds one cell of sight radius (§10.6)."

§23, current row "Tower range and sight \| \(6+h\) \| settled \| §4.3". Proposed: "Tower range and sight \| \(6+h\), \(h\) = height of the tower's top above the target's ground, at least 0 \| settled \| §4.3".

**Follows from it.**

- The term "map's base ground level" leaves the document; it was never defined (glossary).
- A tower's range now depends on the target: a tower on a hill shoots farther at a target in a valley than at one on the hill. "A tower fires exactly as far as it sees" (§4.3) stays true.
- Against a glider (§14.1), proposed reading: \(h\) is counted from the ground below the glider, so a glider over a valley can be shot from farther away. Proposed addition to §14.2, condition 2: "within the tower's range, counted toward the ground below the glider (§4.3)."
- §4.3's consequence "a tower on flat ground at height 0 would see exactly as far as a lone soldier and outrange it by 1 cell" stays true on flat ground.

## UC-06 How does the player choose between a ladder and an attack on the wall?

**Your answer, as I read it.** Each brute has a selectable breach mode and ladder mode. When the player orders a selected group with several siege brutes to a wall, to attack it or to cross it, a panel lists the brutes of the group so that the player sets each one's mode: for example one becomes a ladder and three attack the wall. Other units can then cross by the ladder and attack the same wall from the far side, which doubles the breaching speed, since 3 attackers fit at one cell on each side.

**Change to the document.**

§5.6, current:

> **Conversion.** A brute converts into a ladder as soon as it reaches an enemy wall segment, with no delay.

Proposed:

> **Ladder mode and breach mode.** Each balanced brute is in ladder mode or breach mode, which the player sets. A brute in ladder mode converts into a ladder as soon as it reaches an enemy wall segment, with no delay. A brute in breach mode attacks the segment instead (§5.7). When the player orders a selected group that holds two or more brutes to an enemy wall, to attack it or to cross it, a panel lists the group's brutes and the player sets the mode of each, so that, for example, one brute becomes a ladder and three attack the wall.
>
> **Conversion.** A brute in ladder mode converts as stated above.

The rest of the "Conversion" paragraph stays as it is.

New §18.10 (see UI-01) lists "set brute mode" among the orders.

**Follows from it.**

- §5.7, consequence to add after "Ladders against breaches": "Consequence: brutes that cross by ladder can attack the same segment from the far side; with 3 attackers per side of a cell (§9.1, WT-06), attacking from both sides breaks the segment twice as fast."
- Brutes that are not balanced cannot become ladders and are always in breach mode.

**Still unclear.**

1. Which mode does a brute have when the player has not set one, for example a single brute? Recommended: ladder mode on an order to cross the wall, breach mode on an order to attack it.

## UC-07 How many hit points do workers and spies have, and do they fight?

**Your answer, as I read it.** A worker has 100 hit points and fights, with the highest damage at which it still loses one-on-one to every other unit. A spy has 100 hit points and resists 50% of all damage except damage from other spies. These numbers hold until testing gives better ones.

**Change to the document.**

§9.1, proposed addition:

> **Hit points and fighting.** A worker has 100 hit points (provisional) and can attack. Its damage is the highest at which a worker still loses a one-on-one fight to every soldier unit: just below a single soldier's 10 per second, 9 per second as a starting value (provisional). Its damage has no damage type, so no resistance reduces it.

§12.1, proposed addition:

> **Hit points.** A spy has 100 hit points and takes 50% of the damage of every attack except attacks by spies (provisional).

§23, Units, new rows: "Worker hit points \| 100 \| provisional \| §9.1"; "Worker damage \| highest that loses to every soldier unit; 9 per second \| provisional \| §9.1"; "Spy hit points \| 100 \| provisional \| §12.1"; "Spy resistance \| 50% of all damage except from spies \| provisional \| §12.1".

**Follows from it.**

- §12.2, spy against spy, gives "double damage ... and half damage" but no base damage; question 1.
- §7.6: a worker of 100 hit points caught by flooding dies 17 s after the water reaches it, like a single soldier.
- EC-04 (option A) makes a worker under attack run to a tower or city center, so workers fight only when ordered to.
- §12.1, "Spies are specialized infiltration units rather than ordinary frontline combat units." stays true if spies attack only spies.

**Still unclear.**

1. Do spies attack only spies (§12.2), or any unit, and with what base damage? If a spy cannot attack a worker, a worker cannot lose to it. Recommended: spies attack only spies, at 10 per second, doubled or halved by zone; "every other unit" in your answer then means every soldier unit.
2. At what range does a worker attack? Recommended: a single soldier's range, 5 cells, so that its damage is the 9 per second given above.

## UC-08 Which resources does a soldier or a worker cost?

**Your answer, as I read it.** A worker costs food only, and so does each single soldier of the three base types, Melee, Magic and Ranged. Merging them into stronger units at the combining center costs food, timber and metal.

**Change to the document.**

§11.1, proposed addition:

> **Cost.** A worker and a single soldier of each base type cost food only. The amounts and production times are open (§21).

§11.2, proposed addition after "**Forging time.**":

> **Cost of merging.** Merging soldiers into a combined unit costs food, timber and metal (amounts open, §21).

§5.6, current: "**Cost.** A siege brute costs timber on top of the food cost of its soldiers. The timber pays for its ladder." Proposed: "**Cost.** A siege brute pays the cost of merging (§11.2), like any combined unit." (and, with the recommended answer to the question, "and timber on top for its ladder").

§11.2, current: "Siege brutes, units holding at least one soldier of each type, are forged only here, and they cost timber on top of food (§5.6)." Proposed: "Siege brutes, units holding at least one soldier of each type, are forged only here (§5.6)."

§10.8, current: "Siege brutes are forged only at the combining center, with timber (§5.6, §11.2)." Proposed: "Siege brutes are forged only at the combining center (§5.6, §11.2)." Current: "because the larger brute's timber already pays for them" Proposed: "because the larger brute's merging cost already pays for them".

§21, Playtesting values, current: "- Brute timber cost (§5.6)." and "- Resource cost and production time of workers and of each soldier type (§11.1)." Proposed: "- Food cost and production time of workers and of each soldier type (§11.1)." and "- Food, timber and metal cost of merging (§11.2), and any extra timber of a brute's ladder (§5.6)." §23: "Worker and soldier cost and production time \| — \| open \| §11.1" becomes "Worker and soldier cost (food) and production time"; "Brute timber cost" becomes "Cost of merging (food, timber, metal)" with §11.2.

**Follows from it.** SP-02 gives a spy the cost of one soldier: food. §10.9's healing time, 90% of production time, is unchanged.

**Still unclear.**

1. Does merging in the field (§10.8) cost the same food, timber and metal as at the combining center, and does a siege brute still pay extra timber for its ladder? Recommended: yes to both.

---

# Economy

## EC-01 Which research items exist besides those already listed, and what must be researched first?

**Your answer, as I read it.** For now, option A: a short list of four items, each researched once, and an order of research. You will probably add more research later.

**Change to the document.**

§8.3, current: "Agricultural items beyond the three farming methods are open (§21)." Proposed: "Two further agricultural items exist, each researched once (provisional): **irrigated fields**, after which farms beside water (§7.2) yield 30% more; and **improved seed**, after which farms yield 20% more. More items may follow (§21)."

§8.6, current: "Mining items are open (§21)." Proposed: "Two mining items exist, for stone and metal, each researched once (provisional): **faster mining**, after which mining a cube takes 30% less time; and **prospecting**, after which every underground cell within 2 cells of an open cell in the player's sight shows its material and deposit. More items may follow (§21)."

§11.3, proposed addition after "**Production research.**":

> **Order of research.** Every building type except the combining center needs the combining center researched first. Each production item needs at least one building of its resource: a granary for food items, a quarry or a mine for mining items, a lumber mill for forestry items.

§18.5, current: "**Geology is discovered by digging.** An underground cell's material and any deposit in it become known when an open cell beside it is in sight of one of the player's units." Proposed addition: "With prospecting (§8.6), cells up to 2 cells away become known."

§21, current: "- Research items beyond building types, farming methods, forestry, and spy abilities, including agricultural and mining items (§8.3, §8.6, §11.3)." Proposed: "- Research items beyond those listed in §8, §11.3, §12 and §13 (§11.3)."

§23, Economy, new row: "Research effects \| irrigated fields +30%, improved seed +20% yield; faster mining −30% time; prospecting 2 cells \| provisional \| §8.3, §8.6".

**Follows from it.** "Farms beside channel water" (option A) becomes "farms beside water", because every water cell is a channel (WA-02).

## EC-02 How large is a farm, who works it, and how far from a granary can it be?

**Your answer, as I read it.** A farm is a fixed field of 3 × 3 cells with one worker, at any distance; its food goes to the nearest granary.

**Change to the document.**

§8.2, after "The player chooses one of three methods for each farm:" and its table, proposed addition:

> **Farm size.** A farm is a fixed field of 3 × 3 cells worked by one worker (provisional). It may lie at any distance from a granary; its worker carries the food to the nearest granary, one load per trip (§6.2). In the yield formula, \(F\) is the average fertility of the farm's 9 cells.

§8.3, current: "The granary is the food building: farms are worked from it, and it stores food up to its storage maximum (§8.1)." Proposed: "The granary is the food building: farm workers bring their food to the nearest granary, and it stores food up to its storage maximum (§8.1)."

§16, current: "\| Farm \| Field worked from a granary; standard, intensive, or permaculture (§8.2) \|" Proposed: "\| Farm \| Field of 3 × 3 cells worked by one worker, at any distance from a granary; standard, intensive, or permaculture (§8.2) \|". Current: "\| Granary \| Food building: works farms, stores food, adds an agricultural research slot; storage maximum \|" Proposed: "\| Granary \| Food building: receives food from farms, stores food, adds an agricultural research slot; storage maximum \|".

§21, Playtesting values, new item: "- Yield of a standard farm on fresh land, \(Y_{\max}\) (§8.2)." §23, Economy, new rows: "Farm \| 3 × 3 cells, 1 worker \| provisional \| §8.2"; "\(Y_{\max}\) \| — \| open \| §8.2".

**Follows from it.** Distant farms cost carrying time, and their workers are exposed to raids on the way.

## EC-03 Is a deposit one cube or many, and how much does a worker carry per trip?

**Your answer, as I read it.** A deposit is a group of cubes. Every mined cube yields the same fixed load; deeper deposits have more cubes. Food and timber also travel in loads of that size, one per trip.

**Change to the document.**

§8.5, current:

> **Deposit size.** Deposits are small at the surface and grow geometrically with depth. A deposit at level \(-d\) holds \(S_0\,2^{d}\), so one at −7 holds 128 times a surface deposit. \(S_0\) and the ratio of 2 per level are provisional.

Proposed:

> **Deposit size.** A deposit is a group of cubes, and every mined cube yields the same amount of its resource: one load (§6.2). Deposits are small at the surface and grow geometrically with depth: a deposit at level \(-d\) is \(S_0\,2^{d}\) cubes, so one at −7 has 128 times as many cubes as a surface deposit and lasts 128 times as long. \(S_0\) and the ratio of 2 per level are provisional.

§6.2, current: "**One cube per trip.** A cube is the volume of one cell at one level (§3.2). A worker carries one cube at a time: dug soil to a spoil site (§6.3), a mined cube to the nearest building that stores it (§8.1)." Proposed: "**One load per trip.** A cube is the volume of one cell at one level (§3.2). A worker carries one load at a time: one cube of dug soil to a pile site (§6.3), or one load of a resource to the nearest building that stores it (§8.1). A mined cube yields one load (§8.5), and food and timber are carried in loads of the same size. The size of a load in resource units is open (§21)."

§21, Playtesting values, new item: "- Size of a load in resource units (§6.2)." §23, current row "Cubes a worker carries \| 1 \| settled \| §6.2". Proposed: "Load a worker carries \| 1 cube of soil, or 1 load of a resource \| settled \| §6.2" and "Size of a load \| — \| open \| §6.2"; current row "Deposit size at level \(-d\) \| \(S_0\,2^d\); \(S_0\) open \| provisional \| §8.5" becomes "\(S_0\,2^d\) cubes" (value of \(S_0\): SW-04).

**Follows from it.** §6.2's human chain (SW-10) passes loads. A deep deposit lasts longer instead of paying more per trip, so hauling distance matters equally for every resource.

## EC-04 What do workers do on their own?

**Your answer, as I read it.** Option A, with more automation of routine orders along the lines of option C: an order that sends the least productive worker to the resource of current priority, to find it and start work. A worker that finishes a construction job and has no other construction job goes back to productive work from the priority list after a set idle time; the wait keeps workers from walking away while the player is still placing new construction nearby.

**Change to the document.**

New §9.4, proposed:

> ## 9.4 Workers without orders
>
> Workers act on their own between orders:
>
> - Jobs are done in the order they were queued (§18.9). An idle worker takes the nearest open job.
> - Gathering and farming repeat until the source is empty; the worker then moves to the nearest source of the same resource that it can see.
> - A blocked job is set aside and tried again every 10 s (provisional) while the worker does its next job.
> - A worker under attack runs to the nearest tower or city center.
>
> **Priorities.** The player sets an order of priority among kinds of work: building, digging, and each resource.
>
> **Switch order.** One order sends the least productive worker to the kind of work at the top of the priority list. The worker finds the nearest source of it and starts work.
>
> **After construction.** A worker that finishes a construction job and has no other construction job waits idle for a set time (open, §21), so that the player can give it a new construction job nearby, and then takes work from the priority list.

§21, Playtesting values, new item: "- Idle time of a worker after construction before it takes work from the priority list (§9.4)." §23, new rows: "Blocked job retry \| 10 s \| provisional \| §9.4"; "Idle time after construction \| — \| open \| §9.4".

**Follows from it.** §18.10 (UI-01) lists the switch order. UC-07: workers flee rather than fight when attacked without orders.

**Still unclear.**

1. Is the switch to the priority resource an order the player gives (one press moves one worker), or does it happen by itself, and which worker is "least productive"? Recommended: an order the player gives; the worker chosen is an idle one if any, otherwise the one that delivered the least in the last 60 s.

## EC-05 How do resources traded between two players get from one market to the other?

**Your answer, as I read it.** Each side sends a trade wagon or boat; the two meet in the middle, swap goods, and return to their own markets. A player who steals instead, by attacking the other side's wagon during an agreed trade, defects: the nonplayer market then lowers its prices of all goods by 50% for the player whose wagon was attacked, and raises them by 50% for the player who destroyed the wagons.

**Change to the document.**

§8.8, after "**Trade between players.** …", proposed addition:

> **Trade carriers.** The goods of a deal travel. When a deal is agreed, each market sends a trade carrier with its side's goods toward the other market: a wagon on land and a boat on water, moving at the speeds of §10.5 and §7.3. The two carriers set out together and meet on the way, about halfway; there they swap goods, and each returns to its own market. The deal is complete when both are back. A carrier can be attacked. A destroyed carrier drops its load where it stood, and any player's workers can pick it up.
>
> **Breaking a deal.** A player who destroys the other side's carrier during an agreed trade trades with the nonplayer market at prices 50% higher than the shared prices, and the player whose carrier was destroyed at prices 50% lower (provisional; how long, see the question below).

§8.8, current: "**Shared prices, no drift.** Every player who has a market sees and trades at one shared set of nonplayer prices." Proposed: "**Shared prices, no drift.** Every player who has a market sees and trades at one shared set of nonplayer prices, multiplied for a player who broke a deal or whose carrier was destroyed by the factor of Breaking a deal."

§7.3, current: "There are no boats or other vessels, so no unit is ever loaded into anything." Proposed: "The only wagons and boats are trade carriers (§8.8); no unit is ever loaded into anything."

§15.2, proposed new item: "- Trade carriers, their loads, and players' price factors."

§16, current: "\| Market \| Trades resources with other players' markets and with the nonplayer market (§8.8) \|" Proposed: "\| Market \| Trades resources with other players' markets, by trade carriers, and with the nonplayer market (§8.8) \|".

§17.1 and §17.2, proposed additions: "Trade carriers travel as wagons on land (§8.8)." and "Trade carriers travel as boats on water (§8.8)." §19.1, "- Market trading." becomes "- Market trading and trade carriers."

§21, Playtesting values, new item: "- Hit points, speed and capacity of a trade carrier (§8.8)." §23, Economy, new row: "Price factor after a destroyed trade carrier \| ×1.5 for the attacker, ×0.5 for the victim \| provisional \| §8.8".

**Follows from it.** §2.2 ("No mechanic turns a physical consequence into an abstract counter without a stated reason"): the price factor is such a counter and needs a stated reason. Proposed sentence in §8.8: "The stated reason (§2.2): the nonplayer market charges a player who broke a deal more and gives the other player better terms, so that breaking a deal has a cost."

**Still unclear.**

1. How long do the 50% price changes last, do they apply to selling as well as buying, and does any hit on a carrier trigger them or only its destruction? Recommended: they last 10 minutes of match clock (§15.8); they change buying prices only (the attacker pays 1.5 times, the victim half); only destroying a carrier triggers them.

---

# Spies

## SP-01 Are there more ways to discover a spy?

**Your answer, as I read it.** Yes: seeing a spy act unlike a worker reveals it. Any of a player's units that sees an enemy spy phase through a solid, set a charge or attack shows that spy to its player as a spy for 30 s.

**Change to the document.**

§12.2, current: "A worker that ignores orders is a sign of a spy with enemy control off; this is one way to detect spies. Whether there are further ways to detect spies is open (§21)." Proposed:

> A worker that ignores orders is a sign of a spy with enemy control off.
>
> **Seen acting.** Any of a player's units that sees an enemy spy phase through a solid, set a charge (§12.4) or attack shows that spy to its player as a spy for 30 s (provisional). A cloaked spy cannot be seen acting.

§12.2, current: "Spies are the only units that can recognise spies." Proposed: "Spies are the only units that can recognise a spy that does nothing a worker would not do (Seen acting, below)."

§21, current: "- Whether there are further ways to detect spies (§12.2)." Proposed: delete. §23, new row: "Spy seen acting \| shown as a spy for 30 s \| provisional \| §12.2".

**Follows from it.** §20 Phase 10, "Implement spy detection", now includes detection by seen acts.

## SP-02 Do spies count toward the population cap, and what do they cost?

**Your answer, as I read it.** Option A: each spy counts 1 toward the population cap and costs and trains like one soldier, food, plus its crystals. In addition, a spy that is disguised and in enemy ground does not show in the population count.

**Change to the document.**

§9.2, current: "**Population count.** Every soldier and worker counts as one toward the population cap." Proposed: "**Population count.** Every soldier, worker and spy counts as one toward its owner's population cap. A disguised spy in an enemy's zone of control does not show in that enemy's population count."

§12.1, after "Spies are trained at the university.", proposed addition: "A spy costs and trains like one soldier: food (§11.1), plus one time crystal for each researched ability (§12.2). The cap of three still applies."

**Follows from it.** UC-08: a soldier costs food only, so a spy costs food and crystals.

**Still unclear.**

1. Whose population count leaves out the disguised spy: the enemy's (the enemy's count of its own population does not include the spy it takes for one of its workers), or the spy owner's (the owner can recruit one more unit while the spy is away)? Recommended: the enemy's; the spy still counts toward its owner's cap. Consequence: a player who compares its visible workers with its population count can learn that a spy is present.

---

# Gliders

## GL-01 How fast does a glider fly?

**Your answer, as I read it.** 4 cells per second, twice walking speed.

**Change to the document.**

§13.3, after "where \(v_g\) is horizontal glider speed.", proposed addition: "A glider flies \(v_g=4\) cells per second (provisional), twice walking speed. A segment therefore lasts \(T=D_{\mathrm{map}}/4\): 50 s on a map whose longer side is 200 cells."

§23, new row: "Glider speed \(v_g\) \| 4 cells per second \| provisional \| §13.3".

**Follows from it.** The starting glider of MS-02 flies at this speed.

## GL-02 What does a tower's hit do to a glider?

**Your answer, as I read it.** Each hit spins the glider to a new heading, set by the compass direction the hit came from together with the glider's own heading. The player has to turn the glider back toward its target, which uses its turns and so brings it down sooner. A later research item might let towers drop a glider one level per hit.

**Change to the document.**

New §14.5, proposed:

> ## 14.5 Effect of a hit on a glider
>
> A glider has no hit points, and tower fire does not harm the unit it carries. Each hit turns the glider to a new heading (§13.9), set by the direction the shot came from and the glider's heading (rule to be confirmed; see the question). The player must turn the glider back toward its target, and each 90° turn costs one level of altitude (§13.9), so a glider that is hit lands sooner and may then hit a wall (§13.5).

§14.3, current: "As gliders descend through their flight profile, they become vulnerable to more towers." Proposed: "As gliders descend through their flight profile, more towers can turn them off course."

§22, current: "- Gliders provide aerial deployment, but require tower investment and are vulnerable to sufficiently tall enemy towers." Proposed: "- Gliders provide aerial deployment, but require tower investment, and sufficiently tall enemy towers turn them off course."

**Follows from it.** UC-02: every hit of a tower's top unit turns the glider, so a unit with two attacks turns it twice per interval. Your idea of towers dropping a glider one level per hit is a possible later research item and enters no rule now.

**Still unclear.**

1. Which heading does a hit give, and does the forced turn itself cost a level? Recommended: the glider turns to the one of its four headings that points most directly away from the tower; if that is its current heading, it turns 90° clockwise; the forced turn costs no level, only the player's turns back do.

---

# Time and rewind

## TR-01 Are there other sources of time crystals, and does any source grow back?

**Your answer, as I read it.** No further sources and no regrowth: the total of time crystals on a map is fixed. Every time crystal outcropping sits on an underground lode that grows larger at each deeper level.

**Change to the document.**

§15.5, current:

> Time crystal also occurs underground and is mined there (§6.2). These are the only sources. Whether any further source exists, such as a map objective or a crystal-producing structure, and whether any source regrows, is open (§21).

Proposed:

> Time crystal also occurs underground and is mined there (§6.2). Every time crystal outcropping sits on top of an underground lode that runs downward and grows larger at each deeper level, by the deposit rule of §8.5. These are the only sources, and no source regrows: the total of time crystals on a map is fixed when the map is made.

§21, current: "- Further time crystal sources beyond outcroppings and underground deposits, and whether any source regrows (§15.5)." Proposed: delete.

**Follows from it.** An outcropping shows where a lode lies, so it is a sign for digging, while other geology stays hidden (§18.5). §21's "How much each wild source holds, and whether any of it regrows (§8.1)" no longer covers crystal regrowth.

## TR-02 Does the rewind pause end early, and how often may a player ask for a rewind?

**Your answer, as I read it.** The counter is removed: no player can spend crystals to undo another player's rewind. Each player may rewind at most 10 minutes in total per match.

**Change to the document.**

§15.4, title, current "## 15.4 Opponent counterplay". Proposed "## 15.4 Rewind requests".

§15.4, current:

> **Request and response.** A player requests a rewind of \(X\) seconds and pays \(X\) crystals. The game pauses for up to 5 s, and every opponent sees the request. Each opponent may cancel any number of the requested seconds at 1 crystal per second. The world then rewinds \(X\) minus all cancelled seconds, counted back from the moment of the request.
>
> Example:
>
> - Player A requests 15 seconds and spends 15 crystals.
> - Player B spends 10 crystals to counter.
> - The game rewinds 5 seconds.
>
> **Crystals stay spent.** Every crystal spent on a request or a counter stays spent, even when the counter cancels the whole request.
>
> **No cap.** A rewind has no maximum length; crystals are the only limit (§2.1). Too much rewinding within 10 minutes opens time worms (§15.8).
>
> A player with no time tower can neither request a rewind nor counter one (§15.7).
>
> **Simultaneous requests.** Requests that arrive in the same server tick resolve as one: the longest request goes ahead, and the others are cancelled and their crystals refunded. Of equally long requests, one is picked at random. During the pause of up to 5 s, other players can only counter the pending request, not make a new one. Only one request is live at a time because, after a rewind, the world that a second request referred to no longer exists.
>
> Consequence: rewinding against a crystal-rich opponent is a gamble, because a full counter wastes every crystal of the request.

Proposed (includes SW-16):

> **Request.** A player requests a rewind of \(X\) seconds and pays \(X\) crystals. Every player sees the request. The world rewinds \(X\) seconds, counted back from the moment of the request. No other player can cancel or shorten a rewind.
>
> **Allowance.** Each player may rewind at most 10 minutes, 600 s, in total per match (provisional). The seconds of every request that goes ahead count against the requester's allowance; a request longer than the allowance left cannot be made. The count is kept in the ledger (§19.5), so a rewind does not restore it. Too much rewinding by all players together within 10 minutes still opens time worms (§15.8).
>
> **Crystals stay spent.** Every crystal spent on a request that goes ahead stays spent. Requests dropped as simultaneous (below) are refunded and do not count against the allowance.
>
> A player with no time tower cannot request a rewind (§15.7).
>
> **Simultaneous requests.** Requests that arrive in the same server tick resolve as one: the longest request goes ahead, and the others are cancelled and their crystals refunded. Of equally long requests, one is picked at random. Only one request is live at a time because, after a rewind, the world that a second request referred to no longer exists.

§1.1, current: "Time Crystals allow players to rewind the shared game timeline. An opponent can counter the rewind by spending their own crystals." Proposed: "Time Crystals allow players to rewind the shared game timeline, each player up to 10 minutes per match."

§1.2, current: "Players use Time Crystals to rewind the shared timeline. This can reverse construction, combat, excavation, flooding, sabotage, and other events. Opponents can contest the rewind by spending crystals." Proposed: delete the last sentence and add "Each player has a limited allowance of rewind per match (§15.4)."

§2.1, current: "Rewinds also have no maximum length (§15.4), but their cost is linear, 1 crystal per second; time worms (§15.8) are what punishes rewinding too much." Proposed: "Rewinds are the exception: each player may rewind at most 10 minutes per match (§15.4), at 1 crystal per second, and time worms (§15.8) punish much rewinding within a short time."

§2.3, current "- Temporal counterplay." Proposed "- Temporal warfare."

§15.7, current: "- A player with no time tower cannot rewind or counter a rewind (§15.4). Crystals in city centers serve only to build the time tower." Proposed: "- A player with no time tower cannot rewind (§15.4). Crystals in city centers serve only to build the time tower."

§19.5, current: "It saves a snapshot of the reversible state every 10 s for the last 10 minutes and every 60 s before that (provisional)." Proposed: "It saves a snapshot of the reversible state every 10 s (provisional) and keeps those of the last 10 minutes of game time."

§19.5, current: "Rewinds have no cap (§15.4), so snapshots cover the whole match. A rewind more than 10 minutes back replays up to 60 s of game time, at most 3 s at the required speed. The server begins this replay during the pause of up to 5 s while opponents decide their counters (§15.4), from the snapshot before the longest possible target." Proposed: "One rewind goes back at most 10 minutes from the moment of its request (§15.4), so no rewind ever needs a snapshot older than 10 minutes of game time before the present. A rewind replays at most 10 s of game time, at most 0.5 s at the required speed (§19.4)."

§19.5, current: "- **Ledger:** what a rewind must not undo — the crystal expenditure record (§15.3), the match clock that counts real time played (§15.8), and the time-worm window." Proposed: "… the crystal expenditure record (§15.3), each player's rewind seconds used (§15.4), the match clock that counts real time played (§15.8), and the time-worm window."

§19.7, "**Rewind (§15):** …" proposed addition: "a player cannot rewind more than 600 s in total in a match, and a rewind does not restore that count."

§20 Phase 11, current "- Implement opponent counter-rewind." Proposed "- Implement the rewind allowance."

§21, Technical values, current: "- Snapshot intervals, 10 s for the last 10 minutes and 60 s before that (§19.5)." Proposed: "- Snapshot interval, 10 s (§19.5)."

§22, current: "- Time Crystals allow players to reverse events, while opponents can contest those reversals." Proposed: "- Time Crystals allow players to reverse events, each player up to 10 minutes per match."

§23, current rows and proposed rows:

| Current | Proposed |
|---|---|
| Rewind cost \| 1 crystal per second; counter 1 crystal per second \| settled \| §15.4 | Rewind cost \| 1 crystal per second \| settled \| §15.4 |
| Rewind pause \| up to 5 s \| settled \| §15.4 | delete (see the question) |
| Snapshots \| every 10 s for the last 10 minutes, every 60 s before \| provisional \| §19.5 | Snapshots \| every 10 s, kept for the last 10 minutes of game time \| provisional \| §19.5 |

New row: "Rewind allowance \| 10 minutes per player per match \| provisional \| §15.4".

**Follows from it.**

- §15.8, time worms, stays as it is: the 5-minute trigger within 10 minutes counts every player's rewinds together and can still be reached, for example by one player using 6 of its 10 minutes at once.
- MS-01: "Only opponents may counter a rewind" no longer applies.
- §10.10, "One crystal also buys one second of rewind (§15.4)", stays true.
- The glossary entry "counter (rewind)" becomes obsolete.

**Still unclear.**

1. With no counter, is there still a pause when a rewind is requested? Recommended: no waiting pause; the world stops only for the short time the server needs to restore it (at most about 0.5 s, §19.5), and every player sees a notice of the rewind.

---

# Match setup and players

## MS-01 Do teams exist, and what do teammates share?

**Your answer, as I read it.** Teams are a setup option. Teammates share sight, cannot harm each other, pass each other on wall tops and in breaches, and win together; each keeps its own zone, economy and crystals. (The last part of option A, about countering rewinds, no longer applies under TR-02.)

**Change to the document.**

§5.8, after "**Players.** A match has 2 to 8 players.", proposed addition:

> **Teams.** Match setup can put players in teams. Teammates share sight (§10.6), cannot harm each other, pass each other on wall tops, in breaches and on open ground (§5.1, §5.7, §10.5), and win together. Each teammate keeps its own zone of control, economy and time crystals.

§5.8, current: "In a match of more than two, it eliminates only that enemy, and the last player not eliminated wins." Proposed: "In a match of more than two, it eliminates only that enemy, and the last player or team with a player not eliminated wins."

§10.6, after the first paragraph, proposed addition: "Teammates share sight: each sees what any of them sees (§5.8)."

| Section | Current | Proposed |
|---|---|---|
| §2.5 | "Both players experience the same terrain, water, building, unit, and temporal state." | "Every player experiences the same terrain, water, building, unit, and temporal state." |
| §6.4 | "extensive digging changes the surface for both players" | "… for every player" |
| §13.8 | "Both players see when a tower is building a glider (§18.7)." | "Every player who sees the tower sees when it is building a glider (§18.7)." |
| §15.2 | "Both players must see the same restored world." | "Every player must see the same restored world." |
| §5.1 | "Units of the same team pass each other on it." | see UC-04 |

**Follows from it.** UC-04 extends passing to open ground for allies. "Cannot harm each other" covers attacks; whether digging under a teammate's building can collapse it is a physical consequence (§2.2) and is not changed here.

## MS-02 What does each player start with?

**Your answer, as I read it.** A player starts with 3 workers on one glider. The glider flies into the match from outside the map at level +14; the player flies it around to find a site, lands it, and the workers build the city center there.

**Change to the document.**

§5.8, proposed addition:

> **Start.** Each player starts with 3 workers and nothing else: no buildings, no resources and no crystals. The 3 workers arrive together on one glider that enters from outside the map at altitude +14 (provisional) and flies by the rules of §13.2 to §13.9. The player steers it to choose a site and lands it, and the workers build the player's first city center there.

§10.6, current: "The map starts black for every player except the cells in sight of the player's starting units and structures." Proposed: "The map starts black for every player except the cells in sight of the player's starting glider and its workers."

§13.6, current: "A glider carries one unit of any size; its cost follows the unit's soldier count." Proposed addition: "The starting glider of §5.8 is the one exception: it carries 3 workers."

§23, new rows: "Starting units \| 3 workers on 1 glider \| provisional \| §5.8"; "Starting glider altitude \| +14 \| provisional \| §5.8".

**Follows from it.**

- §8.1, "Players start with no resource stock." and "carry what they gather to a city center": before the first city center stands, gathered resources have nowhere to go, and nothing pays for that city center (question 1).
- §9.3: the 3 workers exist before any housing; recruitment waits for the first city center.
- §11.3: the first research starts once the city center stands.
- §3.1 already allows altitudes above +7.
- MS-07: fair starts need fair entry points (question 2).

**Still unclear.**

1. What pays for the first city center, since players start with no resources and have nowhere to bring them? Recommended: each player's first city center costs nothing.
2. Where does each starting glider enter? Recommended: the map sets one entry point per player on its edge, equally far from the other players' entry points, with every glider heading into the map.
3. What becomes of the starting glider after it lands? Recommended: it stays as an ordinary glider built for a unit of 3 soldiers (§13.6).

## MS-03 How is a player who has no time tower eliminated, and does capture eliminate?

**Your answer, as I read it.** Option C: a player who has no time tower is eliminated when every one of its units and buildings is destroyed. In addition, when a player has lost all its city centers, a countdown of 5 minutes starts; if it has not built another city center by then, it is out of the match. So a player cannot make a lost match last without end by hiding a few workers underground.

**Change to the document.**

§5.8, after "**Victory.** …", proposed addition:

> **Players without a time tower.** A player who has no time tower is eliminated when every one of its units and buildings has been destroyed, as under Annihilation, or by the countdown below.
>
> **Countdown.** When a player has no city center and no time tower, a countdown of 5 minutes starts (provisional). If the player has not completed a new city center when it ends, the player is eliminated. Completing a city center or a time tower stops the countdown. Consequence: a player cannot avoid elimination by hiding a few units underground. A player who is captured (Capture, above) has neither, so it is eliminated after 5 minutes unless it rebuilds.

§23, new row: "Elimination countdown \| 5 minutes without a city center or time tower \| provisional \| §5.8".

**Follows from it.** The countdown runs on game time and is part of the reversible state (§15.2).

**Still unclear.**

1. Does the countdown start for any player who has lost its last city center, or only for a player who also has no time tower? Recommended: only when the player has neither, as proposed; a player who still has a time tower keeps a zone, and Standard victory already covers it.

## MS-04 May a player who already has a time tower build one on an enemy's ruins?

**Your answer, as I read it.** Yes. The builder may keep two time towers; the limit of one applies only to building on clear ground.

**Change to the document.**

§15.7, current: "Each player has at most one time tower. It stores the player's time crystals." Proposed: "A player may build a time tower on clear ground only while it has none. A player may also build a time tower on the ruins of an enemy's time tower (§5.8) whatever time towers it already has, so a player can hold more than one. A player's time towers store its time crystals."

**Follows from it.**

- §8.1, "Time crystals go to the time tower" becomes "Time crystals go to the nearest of the player's time towers".
- §10.10 path: "It then walks to the maker's time tower (§15.7), its prime target" becomes "It then walks to the nearest of the maker's time towers, its prime target, and then to the next"; step 4 "If the maker has no time tower at all" is unchanged.
- §12.2, crystal link: "draws the crystals … from its player's time tower" becomes "from its player's time towers".
- §15.7, "When the time tower is destroyed, its crystals stay in the ruins." applies to each tower.
- §5.8: each time tower anchors the zone; an enemy can build on the ruins of either only after the player has lost every city center and time tower.
- §16, "\| Time tower \| Stores time crystals; …" unchanged; the glossary entry "time tower" changes.

## MS-05 What happens to an eliminated player's buildings, stocks and gliders?

**Your answer, as I read it.** Option A: the buildings stay standing as neutral structures that nobody controls; any player can recycle them or take one over by spy conversion; stocks and gliders stay inside and pass to whoever takes the building. In addition, a player who takes over the eliminated player's city centers and time tower extends its zone of control to the area between the eliminated player's old walls and towers, if they still stand, and takes the other buildings in that area.

**Change to the document.**

§5.8, after "**Defeated players' units.** …", proposed addition:

> **Eliminated players' buildings.** An eliminated player's buildings stay standing as neutral structures that no player controls. Any player can recycle one (§8.7) or take it over by spy conversion (§12.5). Stored resources and gliders stay inside a building and pass to the player who takes it. A player who takes over a neutral city center or time tower gains, as zone of control, the area that the eliminated player's standing walls, towers and gates enclose around it (Extent, above), and takes every neutral building in that area.

**Follows from it.** §5.8 "Capture" gives the same result for a player not yet eliminated. §12.5's conversion is temporary and paid per second; a neutral building has no owner to convert it back (question 2).

**Still unclear.**

1. Does the eliminating time tower, built on the ruins (§5.8), count as taking over the time tower, so that the eliminator gains the walled area and its buildings at once? Recommended: yes; the walls, towers and gates that enclose the area pass to it too.
2. Is a spy's conversion of a neutral building permanent, and what does it cost? Recommended: permanent; it takes the time of a building conversion (§12.5) and costs no crystals, since no duration is bought.

## MS-06 Which match speeds are offered?

**Your answer, as I read it.** Four speeds: 1×, 1.5×, 2× and 2.5×.

**Change to the document.**

§5.8, current: "Faster speeds divide those timers by a fixed factor. Combat, movement, and crystal costs are the same at every speed. The speeds offered and their factors are open (§21)." Proposed: "Faster speeds divide those timers by a fixed factor. Match setup offers four speeds, with factors 1×, 1.5×, 2× and 2.5× (provisional). Combat, movement, and crystal costs are the same at every speed."

§21, current: "- Match speeds offered and the factor each divides economic and construction timers by (§5.8)." Proposed: delete. §23, new row: "Match speeds \| 1×, 1.5×, 2×, 2.5× \| provisional \| §5.8".

## MS-07 How are maps made, and how small can a map be?

**Your answer, as I read it.** Two kinds of map are offered: symmetric, and balanced but not symmetric. Either kind gives every player identical amounts of every resource on its side of the map, water included.

**Change to the document.**

§3.2, after "**Map size.** …", proposed addition:

> **Map generation.** The map generator offers two kinds of map: symmetric, where every player's share of the map has the same terrain, wild sources and water; and balanced, where the shares differ in shape but each holds identical amounts of every resource, water included: the inflow of its springs and streams and the volume of its ponds and reservoirs. A player's share is the cells closer to its entry point (§5.8, Start) than to any other player's.

§21, current: "- Map generation; the smallest and largest map width and height (§3.2); the map's total stone, which sets the largest population (§9.2)." Proposed: "- The smallest and largest map width and height (§3.2)." (Total stone: MS-08.)

**Follows from it.** §7.1, "Whether a map's water is scarce or abundant is a map trait chosen by the map's designer.", stays: the trait applies to the whole map, and each share still holds the same amount.

**Still unclear.**

1. What is the smallest map? Recommended: 128 cells on each side, as proposed in the form.

## MS-08 How large a population should a map's stone allow?

**Your answer, as I read it.** The answer depends on what a low-performance computer, such as a Raspberry Pi, can simulate; you lean toward 300 units.

This proposal does not guess what such a computer can do. A measurement task, recorded under `docs/measurements/`, will answer it. Until then, 300 units is recorded as the provisional target.

**Change to the document.**

§9.2, current: "The map's total stone sets the largest possible population, so map generation (§21) sets it too, and the server's performance must be designed for that number." Proposed: "The map's total stone sets the largest possible population, so map generation sets it too, and the server's performance must be designed for that number. Map generation places enough stone for about 300 population per player if spent on towers only (provisional). A measurement of how many units a low-performance computer can simulate will confirm or change this number (§21)."

§21, new item (replacing the total-stone part of the map item): "- Population the map's stone allows, 300 per player provisional, to be confirmed by measuring how many units a low-performance computer can simulate (§9.2)." §23, new row: "Population target \| about 300 per player \| provisional \| §9.2".

**Follows from it.** At 300 per player, a match of 8 players can reach 2,400 units, more than the 2,000 units of the planned speed test.

**Still unclear.**

1. Is 300 the population per player (up to 2,400 units with 8 players) or for the whole match? Recommended: per player, as the options were; the measurement then shows whether 2,400 units fit.

## MS-09 Can a player surrender, pause, or send messages?

**Your answer, as I read it.** Surrender is allowed and counts as elimination. In a match with more than one human, each player may pause 3 times, for up to 60 s each, and any player can resume. Players can send text messages to all players or to their teammates.

**Change to the document.**

§5.8, proposed addition:

> **Surrender, pauses, messages.** A player may surrender; surrender counts as elimination. In a match with more than one human player, each player may pause the match 3 times, for up to 60 s each (provisional), and any player can resume it. Players can send text messages to all players or to their teammates.

§15.8, after "The 10 minutes run on the match clock, which counts real time played and only moves forward, so rewinding cannot remove earlier rewinds from the window.", proposed addition: "The match clock does not run while the match is paused (§5.8)."

§23, new row: "Player pauses \| 3 per player, up to 60 s each \| provisional \| §5.8".

**Follows from it.** MS-05 applies to a player who surrenders.

---

# Interface

## UI-01 Which orders can a player give to units?

**Your answer, as I read it.** The full set of option A: move, attack (unit or structure), attack-move, patrol, hold position, stop, gather, build, dig, fill, repair, recycle, enter (tower or building), leave, launch glider, land, merge, split, rally point for new units, and the special orders already in the rules.

**Change to the document.**

New §18.10, proposed:

> ## 18.10 Orders
>
> A player can give units these orders: move; attack, a unit or a structure; attack-move; patrol; hold position (§10.11); stop; gather; build; dig; fill; repair; recycle (§8.7); enter, a tower or a building; leave; launch glider; land (§13.9); merge and split (§10.8); and a rally point for new units. Special orders stated in their own rules: open and close a gate (§5.5); set a brute's ladder or breach mode (§5.6); detection mode and enemy control of spies (§12.2); cloak, phase, set a charge and convert (§12); the workers' switch order and priority list (§9.4); and the drawing tools of §18.9.

**Follows from it.** §5.1 mentions patrolling; the order now exists.

## UI-02 Which keys select control groups?

**Your answer, as I read it.** Option A: F1 to F8 select control groups and Ctrl with F1 to F8 assigns them. In addition, holding several number keys together for 1 second shows all those levels at once; for example, holding 2, 3 and 4 shows those three levels with the others completely transparent.

**Change to the document.**

§18.5, current: "**Key layout.** Every key is rebindable. The number keys are taken by level views, so control groups need other default keys (§21)." Proposed: "**Key layout.** Every key is rebindable. The number keys are taken by level views, so F1 to F8 select control groups 1 to 8, and Ctrl with F1 to F8 assigns the selected units to them."

§18.5, after the list of number keys, proposed addition:

> **Several levels at once.** Holding two or more number keys together for 1 s (provisional) shows those levels together: holding 2, 3 and 4 shows levels −2, −3 and −4. Every other level is fully transparent. With U held, the same works for levels above ground. A single key pressed alone acts at once, as above.

§21, Technical decisions, current: "- Default keys for control groups, since the number keys select view levels (§18.5)." Proposed: delete. §23, new rows: "Control groups \| F1 to F8; Ctrl assigns \| provisional \| §18.5"; "Several-level view \| hold 2 or more number keys for 1 s \| provisional \| §18.5".

**Still unclear.**

1. Are the other levels hidden entirely or drawn faintly? Recommended: hidden entirely, as "completely" says; the levels shown keep their greyscale by elevation (§18.4), so they can be told apart.

---

# Small wording points

## SW-01 Ladder climbing speed: fixed as the hill speed?

**Your answer, as I read it.** Provisional: the ladder climbing speed can be tuned apart from the hill speed.

**Change to the document.**

§5.6, current:

> - A unit climbs a ladder at the same speed as it climbs a hill (§10.5): 90% of normal speed going up and 110% going down, with one level counted as one cell of distance. Every unit size climbs at the same speed. At 2 cells per second, a climb over a wall of height \(H\) takes \(H/1.8\) s up and \(H/2.2\) s down: 4.0 s over a 4-level wall and 7.1 s over a 7-level wall.

Proposed:

> - A unit climbs a ladder at 90% of normal speed going up and 110% going down (provisional), with one level counted as one cell of distance. These are the ladder's own speeds, tuned apart from hill speed (§10.5). Every unit size climbs at the same speed. At 2 cells per second, a climb over a wall of height \(H\) takes \(H/1.8\) s up and \(H/2.2\) s down: 4.0 s over a 4-level wall and 7.1 s over a 7-level wall.

§5.7, current: "through a breach at walking speed, over a ladder at hill-climbing speed (§5.6, §10.5)." Proposed: "through a breach at walking speed, over a ladder at ladder climbing speed (§5.6)."

§10.5, current: "Climbing a wall by ladder counts as going uphill (§5.6)." Proposed: delete (TD-05 gives the replacement sentence "Climbing a ladder has its own speed (§5.6).").

§20 Phase 2, current: "climbing at hill speed" Proposed: "climbing at ladder speed".

§23, current row "Ladder climbing speed \| hill speed: 90% up, 110% down \| settled \| §5.6". Proposed: "Ladder climbing speed \| 90% up, 110% down \| provisional \| §5.6".

**Follows from it.** With TD-05, hill speed becomes 61.8% and 161.8%; the ladder keeps 90% and 110%, so the ladder times of §5.6, the 55 units of §5.7 and the test of §19.7 stay true.

## SW-02 Sluice discharge coefficient: exactly 0.6?

**Your answer, as I read it.** Provisional, near 0.6.

**Change to the document.** §7.8, current: "and \(C_d\approx0.6\) is the discharge coefficient of a sharp-edged opening." Proposed: "and \(C_d\approx0.6\) (provisional) is the discharge coefficient of a sharp-edged opening." §23, current row "Sluice discharge coefficient \(C_d\) \| 0.6 \| settled \| §7.8". Proposed: "… \| 0.6 \| provisional \| §7.8".

## SW-03 Ducking speed: the formula or the rounded percentages?

**Your answer, as I read it.** The formula \(v_0e^{-k}\) is the rule; 37% and 14% are its results rounded.

**Change to the document.** §5.5, below the table of soldiers combined and gate heights, proposed addition: "The percentages in this table and in the breach table of §5.7 are the results of \(v_0e^{-k}\) rounded to whole percent: 36.79% and 13.53%." §23, current row "Ducking speed \| \(v_0e^{-k}\): 37% for 1 soldier over, 14% for 2 \| settled \| §5.5". Proposed: "Ducking speed \| \(v_0e^{-k}\); about 37% (36.79%) for 1 soldier over, about 14% (13.53%) for 2; the formula governs \| settled \| §5.5".

## SW-04 Surface deposit size S0: given a starting number now?

**Your answer, as I read it.** Yes: \(S_0\) gets a starting number now, which testing changes later. The answer gives no value.

**Change to the document.** §8.5 already says "\(S_0\) and the ratio of 2 per level are provisional." §23, current row "Deposit size at level \(-d\) \| \(S_0\,2^d\); \(S_0\) open \| provisional \| §8.5". Proposed: "Deposit size at level \(-d\) \| \(S_0\,2^d\) cubes; \(S_0\) = the value chosen below \| provisional \| §8.5". §21 keeps "Surface deposit size \(S_0\), and the ratio of 2 per level of depth (§8.5)" among the playtesting values, now with a starting value.

**Follows from it.** With EC-03, \(S_0\) counts cubes.

**Still unclear.**

1. Which starting value for \(S_0\)? Recommended: 10 cubes, so a deposit at −7 holds 1,280 cubes.

## SW-05 Which section states the hit points of a sluice?

**Your answer, as I read it.** §7.8 states them, and §23 cites both sections.

**Change to the document.** §5.7, current: "Hit points of towers, gates, sluices, and other buildings are open (§21)." Proposed: "Hit points of towers, gates, and other buildings are open (§21); those of sluices are stated in §7.8." §23, current row "Tower, gate, sluice, and building hit points \| — \| open \| §5.7". Proposed: "… \| — \| open \| §5.7, §7.8". (§7.8 keeps "Its hit points are open (§21).")

## SW-06 Gravity g in the sluice formula: a number of its own?

**Your answer, as I read it.** \(g\) gets its own starting value in game units and a row in §23.

**Change to the document.** §7.8, current: "\(g\) is gravitational acceleration," Proposed: "\(g\) is gravitational acceleration in game units, 7.0 levels per second squared (provisional: 9.81 m/s² with a level of 1.4 m)," §23, Digging, piles, water, new row: "Gravitational acceleration \(g\) \| 7.0 levels/s² \| provisional \| §7.8".

**Follows from it.** The value depends on the length of a level (TD-05, question 3). If a level becomes 0.87 m instead, \(g\) is 11.3 levels/s². §7.1 uses the same \(g\) in the hydraulic head.

## SW-07 Add the tree growth exponent 3 to the number table of §23?

**Your answer, as I read it.** Yes.

**Change to the document.** §23, Economy, new row: "Tree growth curve exponent \| 3 \| settled \| §8.4".

## SW-08 Add "2 to 8 players" to the number table of §23?

**Your answer, as I read it.** Yes.

**Change to the document.** §23, World, new row: "Players in a match \| 2 to 8 \| settled \| §5.8".

## SW-09 Permaculture timber: is "every 15 minutes" fixed?

**Your answer, as I read it.** The 15 minutes are settled; only the amount is open.

**Change to the document.** §23, current row "Permaculture timber \| every 15 minutes; amount open \| open \| §8.2". Proposed: two rows, "Permaculture timber interval \| every 15 minutes \| settled \| §8.2" and "Permaculture timber amount \| — \| open \| §8.2".

## SW-10 Human chain: is one worker per cell fixed?

**Your answer, as I read it.** Your note states a different rule from the one preselected, so the note governs. In a human chain, workers stand at equal distances along the route; each walks its own stretch and passes the cube to the next worker, with no time lost in passing. A chain is useful only where enough miners already fill the exposed dig face and carrying is what limits the work. The rule may need more work, or may cost more complexity than it adds to the game.

**Change to the document.**

§6.2, current:

> **Human chains.** Workers moving cubes along one route either each carry their own cube the whole way, or stand in a line one cell apart and pass each cube from hand to hand. The game uses whichever moves more cubes per second with the workers assigned. A chain needs one worker per cell of the route and passes one cube every 0.5 s (provisional), 2 cubes per second however long it is. Carrying, at 2 cells/s, moves \(N/L\) cubes per second for \(N\) workers on a route of \(L\) cells. Example: 20 workers on a 20-cell route carry 1 cube per second, or chain 2; on a 40-cell route they cannot form a chain and carry 0.5. Several chains can run side by side, because workers pass each other in tunnels (§6.1).
>
> Consequence: a long haul needs many workers before a chain pays, and a big dig with a short haul to its spoil site moves fastest as a chain.

Proposed, if the chain is kept:

> **Human chains.** Workers moving loads along one route can form a chain: they stand at equal distances along the route, each walks its own stretch with the load, and hands it to the next worker with no time lost in passing. A chain moves as many loads per second as the same workers each carrying the whole way, \(N/L\) for \(N\) workers on a route of \(L\) cells at 2 cells/s. Its gain is that the miners at the dig face hand their loads on and keep mining. Several chains can run side by side, because workers pass each other in tunnels (§6.1).
>
> Consequence: a chain pays only where the dig face is already full of miners and carrying limits the work.

Proposed, if the chain is dropped: delete both paragraphs.

§21, current: "- Human chain passing time, 0.5 s per cube (§6.2)." Proposed: delete. §23, current row "Human chain \| 1 worker per cell, one cube passed every 0.5 s \| provisional \| §6.2". Proposed: "Human chain \| workers at equal distances; no time lost in passing \| provisional \| §6.2", or delete. §20 Phase 3, "and human chains" stays or goes with the rule.

**Follows from it.** As computed above, with no time lost in passing a chain moves no more loads per second than carrying; the old rule's example (20 workers chaining 2 cubes per second instead of carrying 1) no longer holds.

**Still unclear.**

1. Keep the human chain as you describe it, or drop it? Recommended: drop it. It adds no speed over carrying, and the miners at a full dig face can be given the same gain by a simpler rule later if testing shows the need.

## SW-11 Glider cost: can testing change it?

**Your answer, as I read it.** Yes: the cost is provisional, and §13.6 says so.

**Change to the document.** §13.6, current: "**Cost.** A glider costs 25 timber, 25 food, and 25 metal for each soldier in the unit it is built for." Proposed: "**Cost.** A glider costs 25 timber, 25 food, and 25 metal for each soldier in the unit it is built for (provisional)." §23 already marks it provisional.

## SW-12 Splitting time: tied to forging or to field merging?

**Your answer, as I read it.** Your note states a different rule from the one preselected, so the note governs: splitting takes a quarter of the field merging time.

**Change to the document.**

§10.8, current: "A unit can be split into any smaller units made of its soldiers. Splitting takes half as long as merging the same unit in the field, which equals the time the combining center takes to forge it. A 6-soldier unit takes 120 s to merge in the field and 60 s to split." Proposed: "A unit can be split into any smaller units made of its soldiers. Splitting takes a quarter of the time of merging the same unit in the field, which is half the time the combining center takes to forge it (provisional). A 6-soldier unit takes 120 s to merge in the field and 30 s to split."

§11.2, current: "Field merging takes twice as long and splitting as long (§10.8)." Proposed: "Field merging takes twice as long and splitting half as long (§10.8)."

§19.7, current: "**Forging (§10.8):** a 6-soldier unit merges in 120 s and splits in 60 s." Proposed: "… merges in 120 s and splits in 30 s."

§23, current row "Forging time \| 10 s per soldier; field merge 2×, split 1× \| settled \| §10.8, §11.2". Proposed: "Forging time \| 10 s per soldier; field merge 2×, split 0.5× (a quarter of the field merge) \| forging and merge settled; split provisional \| §10.8, §11.2".

**Follows from it.** §10.8's consequence about merging in contact with the enemy stays true; splitting near the enemy becomes less dangerous.

## SW-13 Restoring land: permaculture is not the only way

**Your answer, as I read it.** Correct §8.2 to name permaculture and slash and burn.

**Change to the document.**

§8.2, current: "An unfarmed cell keeps the fertility it was left at until permaculture restores it." Proposed: "An unfarmed cell keeps the fertility it was left at until permaculture or slash and burn (§8.4) restores it."

§8.2, current: "**Restoring land.** Permaculture restores depleted land." Proposed: "**Restoring land.** Permaculture and slash and burn (§8.4) restore depleted land. Permaculture works as follows."

§8.2, current: "Permaculture costs early food for later abundance and is the only way to bring depleted land back." Proposed: "Permaculture costs early food for later abundance and is one of the two ways, with slash and burn (§8.4), to bring depleted land back."

## SW-14 Is spoil a material of its own or a kind of soil?

**Your answer, as I read it.** Spoil is a kind of soil, and §3.2 drops it from the list of materials. TD-04 goes further: the word "spoil" leaves the document.

**Change to the document.** §3.2: see TD-04, which drops "spoil" from the list of materials. Nothing further.

## SW-15 How many ways can a structure be damaged?

**Your answer, as I read it.** §5.7 lists all six.

**Change to the document.** §5.7, current: "Undermining (§6.5) and spy explosives (§12.4) are two ways to damage a structure. Direct attack by units is the third." Proposed: "A structure is damaged in six ways: direct attack by units, undermining (§6.5), spy explosives (§12.4), burial under soil (§6.3), flooding (§6.6), and mutant hits (§10.10)."

## SW-16 Rewind crystals that "stay spent" versus refunds

**Your answer, as I read it.** "Stays spent" applies to requests that go ahead; requests dropped as simultaneous are refunded.

**Change to the document.** §15.4: included in the proposed text of TR-02 ("Every crystal spent on a request that goes ahead stays spent. Requests dropped as simultaneous (below) are refunded and do not count against the allowance.").

## SW-17 Crystals held by spies and the time tower

**Your answer, as I read it.** §15.7 names spy-held crystals as an exception.

**Change to the document.** §15.7, current: "- Time crystals are stored only in the time tower, except while a player has none (below)." Proposed (with MS-04): "- Time crystals are stored only in the player's time towers, except while a player has none (below), and except the crystals each spy holds for its abilities (§12.2)."

## SW-18 Does "excavation" include mining?

**Your answer, as I read it.** Excavation means digging and mining both.

**Change to the document.** §6.2, proposed first sentence of the section: "**Excavation** means digging and mining together: removing any cube of ground, soil or not." TD-05's shoring cost applies to both.

## SW-19 Are "territory" and "zone of control" the same?

**Your answer, as I read it.** Yes; "territory" is replaced by "zone of control" where a rule depends on it.

**Change to the document.**

| Section | Current | Proposed |
|---|---|---|
| §5.5 | "An open gate is therefore a route into the owner's territory as well as out of it." | "An open gate is therefore a route into the owner's zone of control as well as out of it." |
| §12.2 | "A spy can therefore enter enemy territory and stay in the enemy base without being detected." | "A spy can therefore enter an enemy's zone of control and stay in the enemy base without being detected." |
| §12.2 | "A spy that works as a worker in enemy territory gathers twice as fast as a worker" | "A spy that works as a worker in an enemy's zone of control gathers twice as fast as a worker" |

**Follows from it.** §1.1, §1.2, §9.2, §10.10 and §22 use "territory" in descriptions that state no rule; they stay.

## SW-20 What does "garrison" mean?

**Your answer, as I read it.** The garrison is the unit in a tower's top position only; units inside are housed units.

**Change to the document.** §10.4, proposed addition: "The unit in the top position is the tower's garrison. Units in the lower levels are housed units." §12.2, current: "A spy housed in an enemy tower sees its garrison and its view." Proposed: "A spy housed in an enemy tower sees its garrison, its housed units, and its view."

## SW-21 Define "unit", "soldier" and "hit points"

**Your answer, as I read it.** Add the three definitions.

**Change to the document.** §10.1, proposed addition at the start:

> A **soldier** is one Melee, Ranged or Magic fighter. A **unit** is anything a player selects and orders as one body: a soldier unit of 1 to 6 soldiers, a worker, or a spy. **Hit points** are the damage a unit or structure can take before it dies or falls.

**Follows from it.** Under MS-02, the starting glider carries 3 units. Trade carriers (EC-05) are not ordered by a player and so are not units.

## SW-22 The 35 groups of words used for one concept

**Your answer, as I read it.** Accept the glossary's chosen word for every group.

**Change to the document.** Throughout `GDD.md`, every "other word" in the table "Different words" of `spec/glossary.md` is replaced by its chosen word, except in quoted sources and in names of buildings. Examples: "spoil heap" and "heap" become "pile"; "combining" as a verb for units becomes "merging" (the building keeps its name, combining center); "hybrid" becomes "mixed dual"; "alarm" and "alert" become "attack alert"; "opponent" becomes "enemy"; "troops" becomes "soldiers"; "health" becomes "hit points"; "defeated" becomes "eliminated"; "refilling" becomes "backfilling"; "weapon range" becomes "tower range"; "research tree" becomes "tech tree"; "building appropriation" and "take over" become "building conversion"; "glider launchpad top" and "launch platform" become "launchpad top"; "gdext" becomes "godot-rust"; "train" and "produce" for workers and soldiers become "recruit"; "population capacity" becomes "population cap"; "1 · 1 · 1" becomes "Melee-magic-ranged" and "2 · 2 · 2" becomes "2 Melee · 2 Magic · 2 Ranged".

**Follows from it.** The group "counter (rewind)" no longer applies under TR-02. "Take over" in MS-05's proposed text becomes "convert" when the replacement is made.

## SW-23 What is "depleted land"?

**Your answer, as I read it.** Depleted land is land with fertility below 1.

**Change to the document.** §8.2, after "Each farm cell has a fertility \(F\), which is 1 on fresh land.", proposed addition: "Land whose fertility is below 1 is depleted."

## SW-24 What is a "solid" for spy phasing?

**Your answer, as I read it.** Walls, gates, towers, buildings and unexcavated ground each count as a solid. Your note says you do not know how phasing would work through unexcavated ground.

**Change to the document.** §12.2, after "**Cloaking and phasing.** A spy can cloak, becoming invisible, and phase through walls and other solids.", proposed addition:

> **Solids.** Walls, gates, towers, buildings and unexcavated ground each count as a solid. A spy phasing through ground moves through it at walking speed, in any direction, and a body of connected ground counts as one solid, so its cost grows with every second spent inside: 10 s inside, about 20 cells, costs 55 crystals.

**Still unclear.**

1. Does phasing through ground work as proposed above (walking speed in any direction, one solid for connected ground, so a long passage is very costly), or should ground not count as a solid, so that spies phase only through structures? Recommended: as proposed; it lets a spy reach a sealed tunnel or chamber at a high crystal price, while the cost of \(t(t+1)/2\) keeps long passages rare.
