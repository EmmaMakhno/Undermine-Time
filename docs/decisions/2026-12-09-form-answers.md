# Undermine Time: answers to the open questions

Exported 2026-12-09. 43 of 43 questions answered; 24 small wording points.

## Terrain and digging

### TD-01 When does digging under a structure make it collapse?
Sources: D1 (§21, first part); §6.5
Chosen: Other
Own answer: its should extend one square beyond the perimeter all the way around. and there should be no tiles supporting the surface soil below the buildings height number in depth. So for example a 2 story building would collapse once all the soil under it was excavated except the surface-most 2 layers .  like if you left a single column all the way to solid in the center of underneath building but had undermined all the rest you could use an explosive just on that column to collapse the whole thing and save explosives. it would be nice if the column left would hold it up but if even a single square of that was removed and left a gap it would collapse and the squares from the column that werent removed would fill in the space as the building collapsed like real world where matter doesnt just disappear.
Notes: and towers could be exception where unless they collapse all the way to the top being below grade, in which case they are destroyed, they could just fall down and be lower but still active. but take 14.285% damage per level they fall

### TD-02 How much does a destroyed tower weaken the walls joined to it?
Sources: D1 (§21, second part); §5.4, §5.7
Chosen: A Not at all: each segment keeps its hit points and state (recommended)

### TD-03 What do the five structural states mean?
Sources: GD-13; §6.5, §5.7, §12.4, §18.7
Chosen: Other
Own answer: B. but being undermined doesnt show up as structural damage, its not observable until collapse unless the other person is seeing it underground. but it doesnt show up as buuilding damage as that would make the undermine surprise element broken obviously

### TD-04 Does clearing rubble recover its stone and metal?
Sources: Glossary disagreement 3; §6.2, §6.3, §8.7, §5.7
Chosen: Other
Own answer: Rubble keeps a record of what it was made of. A recycle order mines it and returns 63% of its stone and metal. there is no such thing as spoil its just soil which is the same when dug and moved anywhere . rubble can be scavenged.  rubble from walls and towers makes graphic change to the soil square into rubble   and its then mineable but can also just be built on again, if its mined no volume is changed it just switches back to being soil square graphically and characteristically.

### TD-05 How steep a step can a unit walk, and what happens when the ground under it is dug away?
Sources: GD-24; §3.2, §6.3, §10.5, §10.10
Chosen: Other
Own answer: units can fall one whole space without damage. the underground can be mined without succumbing to angle of repose collapse but it costs 1 timber per square
Anisotropic Golden Scale	1 : 1 (\(h = \frac{1}{\phi}w\))	31.72°	Matches dry sand (32°) and ties directly into Golden Ratio movement formulas.
Notes: Slope movement mechanics and empirical soil angles of repose unify on a standard square grid by decoupling vertical elevation scale from horizontal cell width while governing traversal speeds with Golden Ratio harmonic multipliers.
This synthesis consolidates the kinematic math, geotechnical benchmarks, grid geometry, and runtime architecture into a single implementation specification.

1. Kinematic Speed & Golden Ratio Multipliers

Over equal uphill and downhill distances, net traversal speed follows the harmonic mean (\(\frac{2v_{\text{up}}v_{\text{down}}}{v_{\text{up}}+v_{\text{down}}}\)) rather than the arithmetic mean because units spend more time ascending than descending.
• Asymmetric Parity Formula: To match a flat-ground speed of \(2.0\text{ cells/s}\), the downhill multiplier must satisfy \(M_{\text{down}} = \frac{M_{\text{up}}}{2M_{\text{up}} - 1}\). At or below \(M_{\text{up}} = 0.50\), flat-speed parity becomes mathematically impossible.
• Golden Ratio Conjugate Penalty (\(1 - \frac{1}{\phi}\)): Applying a symmetric offset of \(\pm \frac{1}{\phi }\) (\(\pm 61.80\%\)) yields \(M_{\text{up}} = \frac{1}{\phi^2} \approx \mathbf{38.20\%}\) (\(0.764\text{ cells/s}\)) and \(M_{\text{down}} = \phi \approx \mathbf{161.80\%}\) (\(3.236\text{ cells/s}\)), producing a net speed ratio of exactly \(\frac{1}{\phi} \approx \mathbf{61.80\%}\) (\(1.236\text{ cells/s}\)).
• Golden Reciprocal Balance (\(M_{\text{up}} \cdot M_{\text{down}} = 1\)): Setting \(M_{\text{up}} = \frac{1}{\phi} \approx \mathbf{61.80\%}\) (\(1.236\text{ cells/s}\)) and \(M_{\text{down}} = \phi \approx \mathbf{161.80\%}\) (\(3.236\text{ cells/s}\)) produces a net speed ratio of \(\frac{2}{\sqrt{5}} \approx \mathbf{89.44\%}\) (\(1.789\text{ cells/s}\)), delivering a 10.56% net traversal penalty with clean reciprocal constants.

Slope Model	Uphill Multiplier	Downhill Multiplier	Net Speed Ratio	Net Speed (Base 2.0)	Gameplay Role
Baseline Symmetric (±10%)	90.00% (\(1.80\text{ c/s}\))	110.00% (\(2.20\text{ c/s}\))	99.00%	\(1.980\text{ cells/s}\)	Negligible hill penalty (-1.00%).
Golden Reciprocal	\(\frac{1}{\phi} \approx 61.80\%\) (\(1.24\text{ c/s}\))	\(\phi \approx 161.80\%\) (\(3.24\text{ c/s}\))	\(\frac{2}{\sqrt{5}} \approx 89.44\%\)	\(1.789\text{ cells/s}\)	Balanced tactical penalty (-10.56%).
Circle-to-Square	\(53.67\%\) (\(1.07\text{ c/s}\))	\(146.33\%\) (\(2.93\text{ c/s}\))	\(\frac{\pi}{4} \approx 78.54\%\)	\(1.571\text{ cells/s}\)	Heavy ridge chokepoint (-21.46%).
Golden Conjugate	\(\frac{1}{\phi^2} \approx 38.20\%\) (\(0.76\text{ c/s}\))	\(\phi \approx 161.80\%\) (\(3.24\text{ c/s}\))	\(\frac{1}{\phi} \approx 61.80\%\)	\(1.236\text{ cells/s}\)	Severe mountainous terrain (-38.20%).


2. Empirical Angle of Repose Benchmarks. 
Anisotropic Golden Scale	1 : 1 (\(h = \frac{1}{\phi}w\))	31.72°	Matches dry sand (32°) and ties directly into Golden Ratio movement formulas.

3. Coherent Square-Grid Geometry (Anisotropic Scaling)

Rather than building multi-tile ramps that complicate pathfinding, decouple the vertical elevation unit (\(h\)) from the horizontal cell width (\(w\)) so every 1-level-per-cell transition matches the target angle \(\theta = \arctan(\frac{h}{w})\):
• 2:3 Rational Scale (Recommended): Setting \(h = \frac{2}{3}w\) places every 1:1 grid slope at \(\arctan(2/3) = \mathbf{33.69^\circ}\)—within 0.31° of the 34° dry sand standard—while aligning every 3 vertical elevation levels to exactly 2 horizontal cell widths for clean architectural geometry.
• Golden Scale: Setting \(h = \frac{1}{\phi}w \approx 0.618w\) yields \(\mathbf{31.72}^{\mathbf{\circ }}\) (matching rounded desert sand) and shares the exact \(\frac{1}{\phi }\) constant used in the movement multipliers.

4. Dynamic Soil Piling & Runtime Performance

• Zero Static Overhead: Anisotropic scaling is a coordinate transform (worldZ = gridZ * 0.6667f). Pathfinding evaluates integer coordinates (x, y, z) and height deltas (abs(z1 - z2) <= 1), while movement speed queries precomputed lookup constants without runtime trigonometry.
• Isotropic Pile Relaxation: To prevent diamond-shaped pyramids during dynamic soil dumping, evaluate all 8 neighbors using integer thresholds: topple 1 soil unit to cardinal neighbors when \(\Delta z > 1\) and to diagonal neighbors when \(\Delta z > 2\) (approximating \(\sqrt{2}\)).
• Bounded Avalanche Processing: Push modified cells into a dirty queue and process a fixed cap (e.g., 500–1,000 topples per frame) so massive collapses cascade smoothly across frames with flat CPU usage.

## Water

### WA-01 What does water on the surface do to units, buildings and farms?
Sources: GD-14; §6.6, §7.3, §7.6, §7.7
Chosen: Other
Own answer: water only fills to water level of its source, i don't understand "half a level deep", i was imagining water depth quantized to the square level. its a weapon that only shuts down buildings if it covers them completely . and lets make it 50% damage instead of 20%. yes berms matter and are strategic .

### WA-02 What turns a dug trench into a channel?
Sources: GD-15; §3.2, §7.2, §7.3, §7.4, §18.9
Chosen: Other
Own answer: a channel is just what it is in real life. a ditch full of water thats navigable so any squares full of water have the navigable property, a channel is basically any waterway especially if its dug one square wide and however many squares long for strategic transport.

## Walls and towers

### WT-01 Is a tower's housing also the number of units that fit inside it?
Sources: GD-19, C6; §4.4, §5.1, §9.2, §10.6, §13.11
Chosen: A Both: a tower holds inside as many soldiers and workers as its housing number (a combined unit counts its soldiers) (recommended)

### WT-02 Does a breach or an open gate open a player's zone of control?
Sources: GD-16; §5.8
Chosen: Other
Own answer: teh ZOC is measured by the space between walls and city center a hole in the wall means there is no ZOC in the cells between there and the other therefore no ZOC so i dont know what is hard about that , seems empirical and compuationally simple

### WT-03 How does a wall lie on the grid, and how large is a tower?
Sources: GD-20; §5.1, §5.5
Chosen: A A wall is 1 cell thick; at an angle it fills every cell its line touches, so it has no corner gaps; no longest segment; a tower stands on 2 × 2 cells; a gate is 1 cell deep (recommended)

### WT-04 Are the gate times set directly, or computed from wall thickness and unit spacing?
Sources: Q-GEN-015, GD-02, C3, C4 (w and d); §5.5, §10.5
Chosen: A The closing time of 3 s is the number to tune, and opening is a third of it; w and d are not used (recommended)

### WT-05 Do underground walls get the wall discount on their depth cost?
Sources: Q-GEN-006; §5.2, §5.3
Chosen: Other
Own answer: Cost increases per unit of depth underground from starting surface its built on. same as height.

### WT-06 How many workers can build or repair one structure at once?
Sources: GD-06; §9.1, §16, §5.7
Chosen: Other
Own answer: the time divides by the number of workers. in addition to that worked on squares next to for example a damaged wall can also work on that wall so 3 people can repair one square of wall just like 3 units can attack a single wall square.  this is relevant to wall repair primarily but basically the diagonal squares are positions that workers and attack units can reach from.

## Units and combat

### UC-01 Do all three soldier types have 100 hit points and deal 10 damage per second?
Sources: Q-GEN-007; §5.7, §7.6, §10.2, §10.10, §23
Chosen: Other
Own answer: yes lets keep symmetry rule but we need to make sure the DPS is slow enough in game to make battles fun and not just end in 10 seconds which is quick if unit build time is long. so these number may need to be tweaked

### UC-02 How does a unit's damage reach its target?
Sources: GD-04 (hits, projectiles, misses); §5.7, §10.2, §15.2
Chosen: Other
Own answer: damage is in discrete hits. speed of hits needs to be tweaked to make battles last reasonable amount of time for fun maximization.

### UC-03 What does a soldier do on its own when an enemy comes near?
Sources: GD-29 (soldier part), GD-04 (target choice, pursuit); Part 0 decision 6
Chosen: Other
Own answer: An idle soldier attacks enemies in its range; it picks the one it beats with the most hit points kept thats closest, then to the next same and so on. it will chase any distance within ZOC but no farther than starting LOS outside ZOC

### UC-04 How much open ground does a unit take, and do units block each other there?
Sources: GD-03; §5.1, §5.7, §6.1, §18.2
Chosen: A Each unit stands on one cell, whatever its size; own and allied units pass each other, enemy units block each other, as on wall tops (recommended)
Notes: we may move to size based passing and blocking and cell occupancy later with larger units

### UC-05 From which level is height counted for sight, and how far does a unit see in a tunnel?
Sources: GD-12, C1, C4 (tunnel sight), PP0-07 finding 3; §3.1, §4.3, §10.6
Chosen: Other
Own answer: height counts from the ground the unit is standing on in relation to the ground below it. a unit in a cavern standing on -5 sees with the bonus further over -6 and -7 for example.  a +6 doesnt have any bonus past a +7 directly in front of it, do you understand. this is how real world vision works with occlusion and LOS fro higher.

### UC-06 How does the player choose between a ladder and an attack on the wall?
Sources: GD-21; §5.6, §5.7
Chosen: Other
Own answer: selectable breach mode and ladder mode. when selecting a group with multiple siege brutes and you click a wall to attack or go over  a screen comes up with list of brutes in the group so you can conveniently pick whether they attack or ladder so they can show up and each do their own thing like have one make ladder and 3 attack walll and then you can send some other ones over the wall and attack it from both sides to double breach speed since that would allow 3 attackers on the same spot 3 on each side,

### UC-07 How many hit points do workers and spies have, and do they fight?
Sources: GD-05; §9.1, §12.1, §12.2
Chosen: Other
Own answer: workers have 100 hp and whatever the highest attack amount is that makes them lose to every other unit 1v1, spies have 100 hp but 50% resistance to everything except other spies until we get better number for gameplay

### UC-08 Which resources does a soldier or a worker cost?
Sources: Q-GEN-016; §5.6, §11.1, §11.2, §21
Chosen: Other
Own answer: workers cost food only and so does the single unit primary troops melee magic and ranged. the combining unit uses food wood and metal to combine them into the more powerful troops

## Economy

### EC-01 Which research items exist besides those already listed, and what must be researched first?
Sources: D5 (§21), GD-07; §8.3, §8.6, §11.3
Chosen: Other
Own answer: tentatively A but we will probably add more tech tree research later

### EC-02 How large is a farm, who works it, and how far from a granary can it be?
Sources: GD-08, C4 (Y_max); §8.2, §8.3
Chosen: B A farm is a fixed 3 × 3 field with one worker, at any distance; food goes to the nearest granary

### EC-03 Is a deposit one cube or many, and how much does a worker carry per trip?
Sources: GD-09; §6.2, §8.1, §8.5
Chosen: A A deposit is a group of cubes; every mined cube yields the same fixed load; deeper deposits have more cubes. Food and timber also travel in loads of that size, one per trip (recommended)

### EC-04 What do workers do on their own?
Sources: GD-29 (worker part); Part 0 decision 6; §6.3, §8.1, §8.4, §18.9
Chosen: Other
Own answer: A but with system for more automating of micromanagement like C. perhaps a system to order the least productive worker to switch to current priority resource, go find it and commence doing it. units that finish construction with no other construction jobs go back to being productive in other things from priority list after x amount of idle time, the idle time being because it prevents workers from immediately walking off while you are micromanaging different construction to start them again in the area

### EC-05 How do resources traded between two players get from one market to the other?
Sources: GD-22, C5; §2.2, §8.8
Chosen: Other
Own answer: trade wagon/boats from each side meet in the middle and swap goods then return to their respective market. any defector strategy of stealing lowers the price of all goods on the open market by 50% for the side who's wagon was attacked during agreed trade and raises it for the one who killed the trade wagons 50%

## Spies

### SP-01 Are there more ways to discover a spy?
Sources: D6 (§21); §12.2
Chosen: A Seeing a spy act unlike a worker reveals it: any of your units that sees an enemy spy phase through a solid, set a charge or attack is shown that spy as a spy for 30 s (recommended)

### SP-02 Do spies count toward the population cap, and what do they cost?
Sources: GD-23; §9.2, §12.1, §12.2
Chosen: Other
Own answer: A , but when its disguised and in enemy territory its not showing up in their population cap

## Gliders

### GL-01 How fast does a glider fly?
Sources: GD-10, C4 (v_g or T); §13.2, §13.3
Chosen: A 4 cells per second, twice walking speed (recommended)

### GL-02 What does a tower's hit do to a glider?
Sources: GD-11; §13.5, §14.1, §14.2
Chosen: Other
Own answer: each time a glider is hit it spins its direction to one that is some interaction between the angle it was hit from on the compass and its own compass direction it was going , player has to right the glider back towards target which uses its direction changes thus making it lower faster.
Notes: maybe future tech upgrade is towers drop gliders one height per hit

## Time and rewind

### TR-01 Are there other sources of time crystals, and does any source grow back?
Sources: D2 (§21); §15.5, §8.1
Chosen: Other
Own answer: all outcroppings are attached to underground lode that gets bigger with each deeper level but the total level of time crystals is fixed

### TR-02 Does the rewind pause end early, and how often may a player ask for a rewind?
Sources: GD-25; §15.4
Chosen: Other
Own answer: we are getting rid of the ability to spend crystals to undo another parties rewind. we are capping each player at 10 minutes of rewind per game

## Match setup and players

### MS-01 Do teams exist, and what do teammates share?
Sources: GD-18, C2, glossary disagreement 9; §2.5, §5.1, §5.8, §15.2, §15.4
Chosen: A Teams are a setup option. Teammates share sight, cannot harm each other, pass each other on wall tops and in breaches, and win together; each keeps its own zone, economy and crystals. Only opponents may counter a rewind (recommended)

### MS-02 What does each player start with?
Sources: GD-01; §5.8, §8.1, §10.6, §11.3
Chosen: Other
Own answer: player starts with 3 worker units on a single glider that fly into game from off map at +14 elevation to fly around and find spot to land to build town center

### MS-03 How is a player who has no time tower eliminated, and does capture eliminate?
Sources: GD-17; §5.8
Chosen: Other
Own answer: C but if the player destroys all their city centers it starts a countdown and after 5 minutes they don't have another city center built they are out of the game .that way if they just go hide with a few people underground or something they can't stalemate teh game.

### MS-04 May a player who already has a time tower build one on an enemy's ruins?
Sources: Glossary disagreement 7; §5.8, §15.7
Chosen: B Yes; the builder may keep two time towers; the limit of one applies only to building on clear ground

### MS-05 What happens to an eliminated player's buildings, stocks and gliders?
Sources: GD-26; §5.8, §15.7
Chosen: Other
Own answer: A, but taking over the vanquished city centers and time tower then extends your ZOC between their old walls and towers if they still stand and takes the rest of the buildings within that ZOC

### MS-06 Which match speeds are offered?
Sources: D3 (§21); §5.8
Chosen: Other
Own answer: 1x 1.5x 2x 2.5x

### MS-07 How are maps made, and how small can a map be?
Sources: D4 (§21, map generation and smallest map); §3.2, §7.1, §9.2
Chosen: Other
Own answer: option for symmetric and balanced but not symmetric . it needs to have identical amounts of resources on each side per player. that includes water resources

### MS-08 How large a population should a map's stone allow?
Sources: D4 (§21, total stone); §9.2
Chosen: Other
Own answer: what is low performance computer like raspberry pi capable of? this should answer our question, i'm inclined towards 300 units

### MS-09 Can a player surrender, pause, or send messages?
Sources: GD-28
Chosen: A Surrender is allowed and counts as elimination; in a match with more than one human, each player may pause 3 times for up to 60 s and any player can resume; text messages to all players or to teammates (recommended)

## Interface

### UI-01 Which orders can a player give to units?
Sources: GD-27; §5.1, §5.5, §10.8, §12.2, §13.9, §18.9
Chosen: A Move, attack (unit or structure), attack-move, patrol, hold position, stop, gather, build, dig, fill, repair, recycle, enter (tower or building), leave, launch glider, land, merge, split, rally point for new units, plus the special orders already in the rules (recommended)

### UI-02 Which keys select control groups?
Sources: T2 (§21); §18.5
Chosen: Other
Own answer: A, but also i want it so that holding multiple number at the same time for 1 second moves to show all those layers simultaneously, for example if i hold 234 it would show those 3 layers with the others completely translucent

## Small wording points

### SW-01 Ladder climbing speed: fixed as the hill speed?
Sources: Q-GEN-001; §5.6, §10.5, §23
Chosen: B Provisional: can be tuned apart from hills

### SW-02 Sluice discharge coefficient: exactly 0.6?
Sources: Q-GEN-002; §7.8, §23
Chosen: B Provisional near 0.6

### SW-03 Ducking speed: the formula or the rounded percentages?
Sources: Q-GEN-003; §5.5, §23
Chosen: A The formula is the rule; 37% and 14% are rounded results (recommended)

### SW-04 Surface deposit size S0: given a starting number now?
Sources: Q-GEN-004, glossary disagreement 2; §8.5, §21, §23
Chosen: A Give S0 a starting number now, changed later by testing (recommended) [left at the preselected answer]

### SW-05 Which section states the hit points of a sluice?
Sources: Q-GEN-005; §5.7, §7.8, §21, §23
Chosen: A §7.8 states them; §23 cites both sections (recommended)

### SW-06 Gravity g in the sluice formula: a number of its own?
Sources: Q-GEN-008; §7.8
Chosen: A g gets its own starting value in game units, and a row in §23 (recommended) [left at the preselected answer]

### SW-07 Add the tree growth exponent 3 to the number table of §23?
Sources: Q-GEN-009; §8.4, §23
Chosen: A Add the row "Tree growth curve exponent, 3, settled, §8.4" (recommended) [left at the preselected answer]

### SW-08 Add "2 to 8 players" to the number table of §23?
Sources: Q-GEN-010; §5.8, §23
Chosen: A Add the row "Players in a match, 2 to 8, settled, §5.8" (recommended) [left at the preselected answer]

### SW-09 Permaculture timber: is "every 15 minutes" fixed?
Sources: Q-GEN-012; §8.2, §23
Chosen: A The 15 minutes are settled; only the amount is open (recommended) [left at the preselected answer]

### SW-10 Human chain: is one worker per cell fixed?
Sources: Q-GEN-013; §6.2, §23
Chosen: A One worker per cell is settled; only 0.5 s is provisional (recommended) [left at the preselected answer]
Notes: human chain was supposed to be they walk and pass to each other equidistant with no time penalty for passing , its only useful if there are enough miners saturating the mining surface exposed and transport is the limiting factor. may need more work or be overcomplicated for benefit it brings to game

### SW-11 Glider cost: can testing change it?
Sources: Q-GEN-014; §13.6, §23
Chosen: A Provisional: testing can change it, and §13.6 says so (recommended) [left at the preselected answer]

### SW-12 Splitting time: tied to forging or to field merging?
Sources: Q-GEN-017; §10.8, §11.2, §23
Chosen: A Splitting always takes the forging time (a 6-soldier unit 60 s) (recommended) [left at the preselected answer]
Notes: splitting takes 1/4th the merge time.

### SW-13 Restoring land: permaculture is not the only way
Sources: Glossary disagreement 1; §8.2, §8.4
Chosen: A Correct §8.2 to name permaculture and slash and burn (recommended) [left at the preselected answer]

### SW-14 Is spoil a material of its own or a kind of soil?
Sources: Glossary disagreement 4; §3.2, §6.2
Chosen: B Spoil is a kind of soil; §3.2 drops it from the list

### SW-15 How many ways can a structure be damaged?
Sources: Glossary disagreement 5; §5.7, reading guide
Chosen: A §5.7 lists all six (recommended) [left at the preselected answer]

### SW-16 Rewind crystals that "stay spent" versus refunds
Sources: Glossary disagreement 6; §15.4
Chosen: A "Stays spent" applies to requests that go ahead; requests dropped as simultaneous are refunded (recommended) [left at the preselected answer]

### SW-17 Crystals held by spies and the time tower
Sources: Glossary disagreement 8; §12.2, §15.7
Chosen: A §15.7 names spy-held crystals as an exception (recommended) [left at the preselected answer]

### SW-18 Does "excavation" include mining?
Sources: PP0-07 finding 2; §6.2
Chosen: A Excavation means digging and mining both (recommended)

### SW-19 Are "territory" and "zone of control" the same?
Sources: PP0-07 finding 4; §1.1, §5.5, §5.8, §12.2
Chosen: A Yes; "territory" is replaced by "zone of control" where a rule depends on it (recommended) [left at the preselected answer]

### SW-20 What does "garrison" mean?
Sources: PP0-07 finding 5; §4.5, §10.4, §12.2
Chosen: A Garrison = the top unit only; units inside are "housed units" (recommended) [left at the preselected answer]

### SW-21 Define "unit", "soldier" and "hit points"
Sources: PP0-07 finding 1
Chosen: A Add definitions: a soldier is one Melee, Ranged or Magic fighter; a unit is anything a player selects and orders as one body (soldier unit, worker, spy); hit points are the damage a unit or structure can take before it dies or falls (recommended) [left at the preselected answer]

### SW-22 The 35 groups of words used for one concept
Sources: Glossary section "Different words"
Chosen: A Accept the glossary's chosen word for every group (recommended) [left at the preselected answer]

### SW-23 What is "depleted land"?
Sources: Glossary, terms used without definition; §8.2, §8.4
Chosen: A Depleted land is land with fertility below 1 (recommended) [left at the preselected answer]

### SW-24 What is a "solid" for spy phasing?
Sources: Glossary, terms used without definition; §12.2
Chosen: A Walls, gates, towers, buildings and unexcavated ground each count as a solid (recommended) [left at the preselected answer]
Notes: i dont know how it would work on unexcavated ground

## Machine-readable copy
The line below holds every answer exactly. Paste this whole text into "Paste answers back" on the form to restore them.
STATE: eyJ2IjoyLCJ0IjoxNzk2NzkyNjQ3Mzg0LCJhIjp7IkVDLTAxIjpbNCwidGVudGF0aXZlbHkgQSBidXQgd2Ugd2lsbCBwcm9iYWJseSBhZGQgbW9yZSB0ZWNoIHRyZWUgcmVzZWFyY2ggbGF0ZXIiXSwiRUMtMDIiOlsxXSwiRUMtMDMiOlswXSwiRUMtMDQiOls0LCJBIGJ1dCB3aXRoIHN5c3RlbSBmb3IgbW9yZSBhdXRvbWF0aW5nIG9mIG1pY3JvbWFuYWdlbWVudCBsaWtlIEMuIHBlcmhhcHMgYSBzeXN0ZW0gdG8gb3JkZXIgdGhlIGxlYXN0IHByb2R1Y3RpdmUgd29ya2VyIHRvIHN3aXRjaCB0byBjdXJyZW50IHByaW9yaXR5IHJlc291cmNlLCBnbyBmaW5kIGl0IGFuZCBjb21tZW5jZSBkb2luZyBpdC4gdW5pdHMgdGhhdCBmaW5pc2ggY29uc3RydWN0aW9uIHdpdGggbm8gb3RoZXIgY29uc3RydWN0aW9uIGpvYnMgZ28gYmFjayB0byBiZWluZyBwcm9kdWN0aXZlIGluIG90aGVyIHRoaW5ncyBmcm9tIHByaW9yaXR5IGxpc3QgYWZ0ZXIgeCBhbW91bnQgb2YgaWRsZSB0aW1lLCB0aGUgaWRsZSB0aW1lIGJlaW5nIGJlY2F1c2UgaXQgcHJldmVudHMgd29ya2VycyBmcm9tIGltbWVkaWF0ZWx5IHdhbGtpbmcgb2ZmIHdoaWxlIHlvdSBhcmUgbWljcm9tYW5hZ2luZyBkaWZmZXJlbnQgY29uc3RydWN0aW9uIHRvIHN0YXJ0IHRoZW0gYWdhaW4gaW4gdGhlIGFyZWEiXSwiRUMtMDUiOls0LCJ0cmFkZSB3YWdvbi9ib2F0cyBmcm9tIGVhY2ggc2lkZSBtZWV0IGluIHRoZSBtaWRkbGUgYW5kIHN3YXAgZ29vZHMgdGhlbiByZXR1cm4gdG8gdGhlaXIgcmVzcGVjdGl2ZSBtYXJrZXQuIGFueSBkZWZlY3RvciBzdHJhdGVneSBvZiBzdGVhbGluZyBsb3dlcnMgdGhlIHByaWNlIG9mIGFsbCBnb29kcyBvbiB0aGUgb3BlbiBtYXJrZXQgYnkgNTAlIGZvciB0aGUgc2lkZSB3aG8ncyB3YWdvbiB3YXMgYXR0YWNrZWQgZHVyaW5nIGFncmVlZCB0cmFkZSBhbmQgcmFpc2VzIGl0IGZvciB0aGUgb25lIHdobyBraWxsZWQgdGhlIHRyYWRlIHdhZ29ucyA1MCUiXSwiR0wtMDEiOlswXSwiR0wtMDIiOls0LCJlYWNoIHRpbWUgYSBnbGlkZXIgaXMgaGl0IGl0IHNwaW5zIGl0cyBkaXJlY3Rpb24gdG8gb25lIHRoYXQgaXMgc29tZSBpbnRlcmFjdGlvbiBiZXR3ZWVuIHRoZSBhbmdsZSBpdCB3YXMgaGl0IGZyb20gb24gdGhlIGNvbXBhc3MgYW5kIGl0cyBvd24gY29tcGFzcyBkaXJlY3Rpb24gaXQgd2FzIGdvaW5nICwgcGxheWVyIGhhcyB0byByaWdodCB0aGUgZ2xpZGVyIGJhY2sgdG93YXJkcyB0YXJnZXQgd2hpY2ggdXNlcyBpdHMgZGlyZWN0aW9uIGNoYW5nZXMgdGh1cyBtYWtpbmcgaXQgbG93ZXIgZmFzdGVyLiIsIm1heWJlIGZ1dHVyZSB0ZWNoIHVwZ3JhZGUgaXMgdG93ZXJzIGRyb3AgZ2xpZGVycyBvbmUgaGVpZ2h0IHBlciBoaXQiXSwiTVMtMDEiOlswXSwiTVMtMDIiOls0LCJwbGF5ZXIgc3RhcnRzIHdpdGggMyB3b3JrZXIgdW5pdHMgb24gYSBzaW5nbGUgZ2xpZGVyIHRoYXQgZmx5IGludG8gZ2FtZSBmcm9tIG9mZiBtYXAgYXQgKzE0IGVsZXZhdGlvbiB0byBmbHkgYXJvdW5kIGFuZCBmaW5kIHNwb3QgdG8gbGFuZCB0byBidWlsZCB0b3duIGNlbnRlciJdLCJNUy0wMyI6WzQsIkMgYnV0IGlmIHRoZSBwbGF5ZXIgZGVzdHJveXMgYWxsIHRoZWlyIGNpdHkgY2VudGVycyBpdCBzdGFydHMgYSBjb3VudGRvd24gYW5kIGFmdGVyIDUgbWludXRlcyB0aGV5IGRvbid0IGhhdmUgYW5vdGhlciBjaXR5IGNlbnRlciBidWlsdCB0aGV5IGFyZSBvdXQgb2YgdGhlIGdhbWUgLnRoYXQgd2F5IGlmIHRoZXkganVzdCBnbyBoaWRlIHdpdGggYSBmZXcgcGVvcGxlIHVuZGVyZ3JvdW5kIG9yIHNvbWV0aGluZyB0aGV5IGNhbid0IHN0YWxlbWF0ZSB0ZWggZ2FtZS4iXSwiTVMtMDQiOlsxXSwiTVMtMDUiOls0LCJBLCBidXQgdGFraW5nIG92ZXIgdGhlIHZhbnF1aXNoZWQgY2l0eSBjZW50ZXJzIGFuZCB0aW1lIHRvd2VyIHRoZW4gZXh0ZW5kcyB5b3VyIFpPQyBiZXR3ZWVuIHRoZWlyIG9sZCB3YWxscyBhbmQgdG93ZXJzIGlmIHRoZXkgc3RpbGwgc3RhbmQgYW5kIHRha2VzIHRoZSByZXN0IG9mIHRoZSBidWlsZGluZ3Mgd2l0aGluIHRoYXQgWk9DIl0sIk1TLTA2IjpbNCwiMXggMS41eCAyeCAyLjV4ICJdLCJNUy0wNyI6WzQsIm9wdGlvbiBmb3Igc3ltbWV0cmljIGFuZCBiYWxhbmNlZCBidXQgbm90IHN5bW1ldHJpYyAuIGl0IG5lZWRzIHRvIGhhdmUgaWRlbnRpY2FsIGFtb3VudHMgb2YgcmVzb3VyY2VzIG9uIGVhY2ggc2lkZSBwZXIgcGxheWVyLiB0aGF0IGluY2x1ZGVzIHdhdGVyIHJlc291cmNlcyJdLCJNUy0wOCI6WzQsIndoYXQgaXMgbG93IHBlcmZvcm1hbmNlIGNvbXB1dGVyIGxpa2UgcmFzcGJlcnJ5IHBpIGNhcGFibGUgb2Y_IHRoaXMgc2hvdWxkIGFuc3dlciBvdXIgcXVlc3Rpb24sIGknbSBpbmNsaW5lZCB0b3dhcmRzIDMwMCB1bml0cyAiXSwiTVMtMDkiOlswXSwiU1AtMDEiOlswXSwiU1AtMDIiOls0LCJBICwgYnV0IHdoZW4gaXRzIGRpc2d1aXNlZCBhbmQgaW4gZW5lbXkgdGVycml0b3J5IGl0cyBub3Qgc2hvd2luZyB1cCBpbiB0aGVpciBwb3B1bGF0aW9uIGNhcCJdLCJTVy0wMSI6WzFdLCJTVy0wMiI6WzFdLCJTVy0wMyI6WzBdLCJTVy0wNSI6WzBdLCJTVy0xMCI6Wy0xLCIiLCJodW1hbiBjaGFpbiB3YXMgc3VwcG9zZWQgdG8gYmUgdGhleSB3YWxrIGFuZCBwYXNzIHRvIGVhY2ggb3RoZXIgZXF1aWRpc3RhbnQgd2l0aCBubyB0aW1lIHBlbmFsdHkgZm9yIHBhc3NpbmcgLCBpdHMgb25seSB1c2VmdWwgaWYgdGhlcmUgYXJlIGVub3VnaCBtaW5lcnMgc2F0dXJhdGluZyB0aGUgbWluaW5nIHN1cmZhY2UgZXhwb3NlZCBhbmQgdHJhbnNwb3J0IGlzIHRoZSBsaW1pdGluZyBmYWN0b3IuIG1heSBuZWVkIG1vcmUgd29yayBvciBiZSBvdmVyY29tcGxpY2F0ZWQgZm9yIGJlbmVmaXQgaXQgYnJpbmdzIHRvIGdhbWUgIl0sIlNXLTEyIjpbLTEsIiIsInNwbGl0dGluZyB0YWtlcyAxLzR0aCB0aGUgbWVyZ2UgdGltZS4gIl0sIlNXLTE0IjpbMV0sIlNXLTE4IjpbMF0sIlNXLTI0IjpbLTEsIiIsImkgZG9udCBrbm93IGhvdyBpdCB3b3VsZCB3b3JrIG9uIHVuZXhjYXZhdGVkIGdyb3VuZCJdLCJURC0wMSI6WzQsIml0cyBzaG91bGQgZXh0ZW5kIG9uZSBzcXVhcmUgYmV5b25kIHRoZSBwZXJpbWV0ZXIgYWxsIHRoZSB3YXkgYXJvdW5kLiBhbmQgdGhlcmUgc2hvdWxkIGJlIG5vIHRpbGVzIHN1cHBvcnRpbmcgdGhlIHN1cmZhY2Ugc29pbCBiZWxvdyB0aGUgYnVpbGRpbmdzIGhlaWdodCBudW1iZXIgaW4gZGVwdGguIFNvIGZvciBleGFtcGxlIGEgMiBzdG9yeSBidWlsZGluZyB3b3VsZCBjb2xsYXBzZSBvbmNlIGFsbCB0aGUgc29pbCB1bmRlciBpdCB3YXMgZXhjYXZhdGVkIGV4Y2VwdCB0aGUgc3VyZmFjZS1tb3N0IDIgbGF5ZXJzIC4gIGxpa2UgaWYgeW91IGxlZnQgYSBzaW5nbGUgY29sdW1uIGFsbCB0aGUgd2F5IHRvIHNvbGlkIGluIHRoZSBjZW50ZXIgb2YgdW5kZXJuZWF0aCBidWlsZGluZyBidXQgaGFkIHVuZGVybWluZWQgYWxsIHRoZSByZXN0IHlvdSBjb3VsZCB1c2UgYW4gZXhwbG9zaXZlIGp1c3Qgb24gdGhhdCBjb2x1bW4gdG8gY29sbGFwc2UgdGhlIHdob2xlIHRoaW5nIGFuZCBzYXZlIGV4cGxvc2l2ZXMuIGl0IHdvdWxkIGJlIG5pY2UgaWYgdGhlIGNvbHVtbiBsZWZ0IHdvdWxkIGhvbGQgaXQgdXAgYnV0IGlmIGV2ZW4gYSBzaW5nbGUgc3F1YXJlIG9mIHRoYXQgd2FzIHJlbW92ZWQgYW5kIGxlZnQgYSBnYXAgaXQgd291bGQgY29sbGFwc2UgYW5kIHRoZSBzcXVhcmVzIGZyb20gdGhlIGNvbHVtbiB0aGF0IHdlcmVudCByZW1vdmVkIHdvdWxkIGZpbGwgaW4gdGhlIHNwYWNlIGFzIHRoZSBidWlsZGluZyBjb2xsYXBzZWQgbGlrZSByZWFsIHdvcmxkIHdoZXJlIG1hdHRlciBkb2VzbnQganVzdCBkaXNhcHBlYXIuIiwiIGFuZCB0b3dlcnMgY291bGQgYmUgZXhjZXB0aW9uIHdoZXJlIHVubGVzcyB0aGV5IGNvbGxhcHNlIGFsbCB0aGUgd2F5IHRvIHRoZSB0b3AgYmVpbmcgYmVsb3cgZ3JhZGUsIGluIHdoaWNoIGNhc2UgdGhleSBhcmUgZGVzdHJveWVkLCB0aGV5IGNvdWxkIGp1c3QgZmFsbCBkb3duIGFuZCBiZSBsb3dlciBidXQgc3RpbGwgYWN0aXZlLiBidXQgdGFrZSAxNC4yODUlIGRhbWFnZSBwZXIgbGV2ZWwgdGhleSBmYWxsIl0sIlRELTAyIjpbMF0sIlRELTAzIjpbNCwiQi4gYnV0IGJlaW5nIHVuZGVybWluZWQgZG9lc250IHNob3cgdXAgYXMgc3RydWN0dXJhbCBkYW1hZ2UsIGl0cyBub3Qgb2JzZXJ2YWJsZSB1bnRpbCBjb2xsYXBzZSB1bmxlc3MgdGhlIG90aGVyIHBlcnNvbiBpcyBzZWVpbmcgaXQgdW5kZXJncm91bmQuIGJ1dCBpdCBkb2VzbnQgc2hvdyB1cCBhcyBidXVpbGRpbmcgZGFtYWdlIGFzIHRoYXQgd291bGQgbWFrZSB0aGUgdW5kZXJtaW5lIHN1cnByaXNlIGVsZW1lbnQgYnJva2VuIG9idmlvdXNseSJdLCJURC0wNCI6WzQsIlJ1YmJsZSBrZWVwcyBhIHJlY29yZCBvZiB3aGF0IGl0IHdhcyBtYWRlIG9mLiBBIHJlY3ljbGUgb3JkZXIgbWluZXMgaXQgYW5kIHJldHVybnMgNjMlIG9mIGl0cyBzdG9uZSBhbmQgbWV0YWwuIHRoZXJlIGlzIG5vIHN1Y2ggdGhpbmcgYXMgc3BvaWwgaXRzIGp1c3Qgc29pbCB3aGljaCBpcyB0aGUgc2FtZSB3aGVuIGR1ZyBhbmQgbW92ZWQgYW55d2hlcmUgLiBydWJibGUgY2FuIGJlIHNjYXZlbmdlZC4gIHJ1YmJsZSBmcm9tIHdhbGxzIGFuZCB0b3dlcnMgbWFrZXMgZ3JhcGhpYyBjaGFuZ2UgdG8gdGhlIHNvaWwgc3F1YXJlIGludG8gcnViYmxlICAgYW5kIGl0cyB0aGVuIG1pbmVhYmxlIGJ1dCBjYW4gYWxzbyBqdXN0IGJlIGJ1aWx0IG9uIGFnYWluLCBpZiBpdHMgbWluZWQgbm8gdm9sdW1lIGlzIGNoYW5nZWQgaXQganVzdCBzd2l0Y2hlcyBiYWNrIHRvIGJlaW5nIHNvaWwgc3F1YXJlIGdyYXBoaWNhbGx5IGFuZCBjaGFyYWN0ZXJpc3RpY2FsbHkuIl0sIlRELTA1IjpbNCwiIHVuaXRzIGNhbiBmYWxsIG9uZSB3aG9sZSBzcGFjZSB3aXRob3V0IGRhbWFnZS4gdGhlIHVuZGVyZ3JvdW5kIGNhbiBiZSBtaW5lZCB3aXRob3V0IHN1Y2N1bWJpbmcgdG8gYW5nbGUgb2YgcmVwb3NlIGNvbGxhcHNlIGJ1dCBpdCBjb3N0cyAxIHRpbWJlciBwZXIgc3F1YXJlXG5Bbmlzb3Ryb3BpYyBHb2xkZW4gU2NhbGVcdDEgOiAxIChcXChoID0gXFxmcmFjezF9e1xccGhpfXdcXCkpXHQzMS43MsKwXHRNYXRjaGVzIGRyeSBzYW5kICgzMsKwKSBhbmQgdGllcyBkaXJlY3RseSBpbnRvIEdvbGRlbiBSYXRpbyBtb3ZlbWVudCBmb3JtdWxhcy5cbiIsIlNsb3BlIG1vdmVtZW50IG1lY2hhbmljcyBhbmQgZW1waXJpY2FsIHNvaWwgYW5nbGVzIG9mIHJlcG9zZSB1bmlmeSBvbiBhIHN0YW5kYXJkIHNxdWFyZSBncmlkIGJ5IGRlY291cGxpbmcgdmVydGljYWwgZWxldmF0aW9uIHNjYWxlIGZyb20gaG9yaXpvbnRhbCBjZWxsIHdpZHRoIHdoaWxlIGdvdmVybmluZyB0cmF2ZXJzYWwgc3BlZWRzIHdpdGggR29sZGVuIFJhdGlvIGhhcm1vbmljIG11bHRpcGxpZXJzLlxuVGhpcyBzeW50aGVzaXMgY29uc29saWRhdGVzIHRoZSBraW5lbWF0aWMgbWF0aCwgZ2VvdGVjaG5pY2FsIGJlbmNobWFya3MsIGdyaWQgZ2VvbWV0cnksIGFuZCBydW50aW1lIGFyY2hpdGVjdHVyZSBpbnRvIGEgc2luZ2xlIGltcGxlbWVudGF0aW9uIHNwZWNpZmljYXRpb24uXG5cbjEuIEtpbmVtYXRpYyBTcGVlZCAmIEdvbGRlbiBSYXRpbyBNdWx0aXBsaWVyc1xuXG5PdmVyIGVxdWFsIHVwaGlsbCBhbmQgZG93bmhpbGwgZGlzdGFuY2VzLCBuZXQgdHJhdmVyc2FsIHNwZWVkIGZvbGxvd3MgdGhlIGhhcm1vbmljIG1lYW4gKFxcKFxcZnJhY3sydl97XFx0ZXh0e3VwfX12X3tcXHRleHR7ZG93bn19fXt2X3tcXHRleHR7dXB9fSt2X3tcXHRleHR7ZG93bn19fVxcKSkgcmF0aGVyIHRoYW4gdGhlIGFyaXRobWV0aWMgbWVhbiBiZWNhdXNlIHVuaXRzIHNwZW5kIG1vcmUgdGltZSBhc2NlbmRpbmcgdGhhbiBkZXNjZW5kaW5nLlxu4oCiIEFzeW1tZXRyaWMgUGFyaXR5IEZvcm11bGE6IFRvIG1hdGNoIGEgZmxhdC1ncm91bmQgc3BlZWQgb2YgXFwoMi4wXFx0ZXh0eyBjZWxscy9zfVxcKSwgdGhlIGRvd25oaWxsIG11bHRpcGxpZXIgbXVzdCBzYXRpc2Z5IFxcKE1fe1xcdGV4dHtkb3dufX0gPSBcXGZyYWN7TV97XFx0ZXh0e3VwfX19ezJNX3tcXHRleHR7dXB9fSAtIDF9XFwpLiBBdCBvciBiZWxvdyBcXChNX3tcXHRleHR7dXB9fSA9IDAuNTBcXCksIGZsYXQtc3BlZWQgcGFyaXR5IGJlY29tZXMgbWF0aGVtYXRpY2FsbHkgaW1wb3NzaWJsZS5cbuKAoiBHb2xkZW4gUmF0aW8gQ29uanVnYXRlIFBlbmFsdHkgKFxcKDEgLSBcXGZyYWN7MX17XFxwaGl9XFwpKTogQXBwbHlpbmcgYSBzeW1tZXRyaWMgb2Zmc2V0IG9mIFxcKFxccG0gXFxmcmFjezF9e1xccGhpIH1cXCkgKFxcKFxccG0gNjEuODBcXCVcXCkpIHlpZWxkcyBcXChNX3tcXHRleHR7dXB9fSA9IFxcZnJhY3sxfXtcXHBoaV4yfSBcXGFwcHJveCBcXG1hdGhiZnszOC4yMFxcJX1cXCkgKFxcKDAuNzY0XFx0ZXh0eyBjZWxscy9zfVxcKSkgYW5kIFxcKE1fe1xcdGV4dHtkb3dufX0gPSBcXHBoaSBcXGFwcHJveCBcXG1hdGhiZnsxNjEuODBcXCV9XFwpIChcXCgzLjIzNlxcdGV4dHsgY2VsbHMvc31cXCkpLCBwcm9kdWNpbmcgYSBuZXQgc3BlZWQgcmF0aW8gb2YgZXhhY3RseSBcXChcXGZyYWN7MX17XFxwaGl9IFxcYXBwcm94IFxcbWF0aGJmezYxLjgwXFwlfVxcKSAoXFwoMS4yMzZcXHRleHR7IGNlbGxzL3N9XFwpKS5cbuKAoiBHb2xkZW4gUmVjaXByb2NhbCBCYWxhbmNlIChcXChNX3tcXHRleHR7dXB9fSBcXGNkb3QgTV97XFx0ZXh0e2Rvd259fSA9IDFcXCkpOiBTZXR0aW5nIFxcKE1fe1xcdGV4dHt1cH19ID0gXFxmcmFjezF9e1xccGhpfSBcXGFwcHJveCBcXG1hdGhiZns2MS44MFxcJX1cXCkgKFxcKDEuMjM2XFx0ZXh0eyBjZWxscy9zfVxcKSkgYW5kIFxcKE1fe1xcdGV4dHtkb3dufX0gPSBcXHBoaSBcXGFwcHJveCBcXG1hdGhiZnsxNjEuODBcXCV9XFwpIChcXCgzLjIzNlxcdGV4dHsgY2VsbHMvc31cXCkpIHByb2R1Y2VzIGEgbmV0IHNwZWVkIHJhdGlvIG9mIFxcKFxcZnJhY3syfXtcXHNxcnR7NX19IFxcYXBwcm94IFxcbWF0aGJmezg5LjQ0XFwlfVxcKSAoXFwoMS43ODlcXHRleHR7IGNlbGxzL3N9XFwpKSwgZGVsaXZlcmluZyBhIDEwLjU2JSBuZXQgdHJhdmVyc2FsIHBlbmFsdHkgd2l0aCBjbGVhbiByZWNpcHJvY2FsIGNvbnN0YW50cy5cblxuU2xvcGUgTW9kZWxcdFVwaGlsbCBNdWx0aXBsaWVyXHREb3duaGlsbCBNdWx0aXBsaWVyXHROZXQgU3BlZWQgUmF0aW9cdE5ldCBTcGVlZCAoQmFzZSAyLjApXHRHYW1lcGxheSBSb2xlXG5CYXNlbGluZSBTeW1tZXRyaWMgKMKxMTAlKVx0OTAuMDAlIChcXCgxLjgwXFx0ZXh0eyBjL3N9XFwpKVx0MTEwLjAwJSAoXFwoMi4yMFxcdGV4dHsgYy9zfVxcKSlcdDk5LjAwJVx0XFwoMS45ODBcXHRleHR7IGNlbGxzL3N9XFwpXHROZWdsaWdpYmxlIGhpbGwgcGVuYWx0eSAoLTEuMDAlKS5cbkdvbGRlbiBSZWNpcHJvY2FsXHRcXChcXGZyYWN7MX17XFxwaGl9IFxcYXBwcm94IDYxLjgwXFwlXFwpIChcXCgxLjI0XFx0ZXh0eyBjL3N9XFwpKVx0XFwoXFxwaGkgXFxhcHByb3ggMTYxLjgwXFwlXFwpIChcXCgzLjI0XFx0ZXh0eyBjL3N9XFwpKVx0XFwoXFxmcmFjezJ9e1xcc3FydHs1fX0gXFxhcHByb3ggODkuNDRcXCVcXClcdFxcKDEuNzg5XFx0ZXh0eyBjZWxscy9zfVxcKVx0QmFsYW5jZWQgdGFjdGljYWwgcGVuYWx0eSAoLTEwLjU2JSkuXG5DaXJjbGUtdG8tU3F1YXJlXHRcXCg1My42N1xcJVxcKSAoXFwoMS4wN1xcdGV4dHsgYy9zfVxcKSlcdFxcKDE0Ni4zM1xcJVxcKSAoXFwoMi45M1xcdGV4dHsgYy9zfVxcKSlcdFxcKFxcZnJhY3tcXHBpfXs0fSBcXGFwcHJveCA3OC41NFxcJVxcKVx0XFwoMS41NzFcXHRleHR7IGNlbGxzL3N9XFwpXHRIZWF2eSByaWRnZSBjaG9rZXBvaW50ICgtMjEuNDYlKS5cbkdvbGRlbiBDb25qdWdhdGVcdFxcKFxcZnJhY3sxfXtcXHBoaV4yfSBcXGFwcHJveCAzOC4yMFxcJVxcKSAoXFwoMC43NlxcdGV4dHsgYy9zfVxcKSlcdFxcKFxccGhpIFxcYXBwcm94IDE2MS44MFxcJVxcKSAoXFwoMy4yNFxcdGV4dHsgYy9zfVxcKSlcdFxcKFxcZnJhY3sxfXtcXHBoaX0gXFxhcHByb3ggNjEuODBcXCVcXClcdFxcKDEuMjM2XFx0ZXh0eyBjZWxscy9zfVxcKVx0U2V2ZXJlIG1vdW50YWlub3VzIHRlcnJhaW4gKC0zOC4yMCUpLlxuXG5cbjIuIEVtcGlyaWNhbCBBbmdsZSBvZiBSZXBvc2UgQmVuY2htYXJrcy4gXG5Bbmlzb3Ryb3BpYyBHb2xkZW4gU2NhbGVcdDEgOiAxIChcXChoID0gXFxmcmFjezF9e1xccGhpfXdcXCkpXHQzMS43MsKwXHRNYXRjaGVzIGRyeSBzYW5kICgzMsKwKSBhbmQgdGllcyBkaXJlY3RseSBpbnRvIEdvbGRlbiBSYXRpbyBtb3ZlbWVudCBmb3JtdWxhcy5cblxuMy4gQ29oZXJlbnQgU3F1YXJlLUdyaWQgR2VvbWV0cnkgKEFuaXNvdHJvcGljIFNjYWxpbmcpXG5cblJhdGhlciB0aGFuIGJ1aWxkaW5nIG11bHRpLXRpbGUgcmFtcHMgdGhhdCBjb21wbGljYXRlIHBhdGhmaW5kaW5nLCBkZWNvdXBsZSB0aGUgdmVydGljYWwgZWxldmF0aW9uIHVuaXQgKFxcKGhcXCkpIGZyb20gdGhlIGhvcml6b250YWwgY2VsbCB3aWR0aCAoXFwod1xcKSkgc28gZXZlcnkgMS1sZXZlbC1wZXItY2VsbCB0cmFuc2l0aW9uIG1hdGNoZXMgdGhlIHRhcmdldCBhbmdsZSBcXChcXHRoZXRhID0gXFxhcmN0YW4oXFxmcmFje2h9e3d9KVxcKTpcbuKAoiAyOjMgUmF0aW9uYWwgU2NhbGUgKFJlY29tbWVuZGVkKTogU2V0dGluZyBcXChoID0gXFxmcmFjezJ9ezN9d1xcKSBwbGFjZXMgZXZlcnkgMToxIGdyaWQgc2xvcGUgYXQgXFwoXFxhcmN0YW4oMi8zKSA9IFxcbWF0aGJmezMzLjY5XlxcY2lyY31cXCnigJR3aXRoaW4gMC4zMcKwIG9mIHRoZSAzNMKwIGRyeSBzYW5kIHN0YW5kYXJk4oCUd2hpbGUgYWxpZ25pbmcgZXZlcnkgMyB2ZXJ0aWNhbCBlbGV2YXRpb24gbGV2ZWxzIHRvIGV4YWN0bHkgMiBob3Jpem9udGFsIGNlbGwgd2lkdGhzIGZvciBjbGVhbiBhcmNoaXRlY3R1cmFsIGdlb21ldHJ5Llxu4oCiIEdvbGRlbiBTY2FsZTogU2V0dGluZyBcXChoID0gXFxmcmFjezF9e1xccGhpfXcgXFxhcHByb3ggMC42MTh3XFwpIHlpZWxkcyBcXChcXG1hdGhiZnszMS43Mn1ee1xcbWF0aGJme1xcY2lyYyB9fVxcKSAobWF0Y2hpbmcgcm91bmRlZCBkZXNlcnQgc2FuZCkgYW5kIHNoYXJlcyB0aGUgZXhhY3QgXFwoXFxmcmFjezF9e1xccGhpIH1cXCkgY29uc3RhbnQgdXNlZCBpbiB0aGUgbW92ZW1lbnQgbXVsdGlwbGllcnMuXG5cbjQuIER5bmFtaWMgU29pbCBQaWxpbmcgJiBSdW50aW1lIFBlcmZvcm1hbmNlXG5cbuKAoiBaZXJvIFN0YXRpYyBPdmVyaGVhZDogQW5pc290cm9waWMgc2NhbGluZyBpcyBhIGNvb3JkaW5hdGUgdHJhbnNmb3JtICh3b3JsZFogPSBncmlkWiAqIDAuNjY2N2YpLiBQYXRoZmluZGluZyBldmFsdWF0ZXMgaW50ZWdlciBjb29yZGluYXRlcyAoeCwgeSwgeikgYW5kIGhlaWdodCBkZWx0YXMgKGFicyh6MSAtIHoyKSA8PSAxKSwgd2hpbGUgbW92ZW1lbnQgc3BlZWQgcXVlcmllcyBwcmVjb21wdXRlZCBsb29rdXAgY29uc3RhbnRzIHdpdGhvdXQgcnVudGltZSB0cmlnb25vbWV0cnkuXG7igKIgSXNvdHJvcGljIFBpbGUgUmVsYXhhdGlvbjogVG8gcHJldmVudCBkaWFtb25kLXNoYXBlZCBweXJhbWlkcyBkdXJpbmcgZHluYW1pYyBzb2lsIGR1bXBpbmcsIGV2YWx1YXRlIGFsbCA4IG5laWdoYm9ycyB1c2luZyBpbnRlZ2VyIHRocmVzaG9sZHM6IHRvcHBsZSAxIHNvaWwgdW5pdCB0byBjYXJkaW5hbCBuZWlnaGJvcnMgd2hlbiBcXChcXERlbHRhIHogPiAxXFwpIGFuZCB0byBkaWFnb25hbCBuZWlnaGJvcnMgd2hlbiBcXChcXERlbHRhIHogPiAyXFwpIChhcHByb3hpbWF0aW5nIFxcKFxcc3FydHsyfVxcKSkuXG7igKIgQm91bmRlZCBBdmFsYW5jaGUgUHJvY2Vzc2luZzogUHVzaCBtb2RpZmllZCBjZWxscyBpbnRvIGEgZGlydHkgcXVldWUgYW5kIHByb2Nlc3MgYSBmaXhlZCBjYXAgKGUuZy4sIDUwMOKAkzEsMDAwIHRvcHBsZXMgcGVyIGZyYW1lKSBzbyBtYXNzaXZlIGNvbGxhcHNlcyBjYXNjYWRlIHNtb290aGx5IGFjcm9zcyBmcmFtZXMgd2l0aCBmbGF0IENQVSB1c2FnZS4iXSwiVFItMDEiOls0LCJhbGwgb3V0Y3JvcHBpbmdzIGFyZSBhdHRhY2hlZCB0byB1bmRlcmdyb3VuZCBsb2RlIHRoYXQgZ2V0cyBiaWdnZXIgd2l0aCBlYWNoIGRlZXBlciBsZXZlbCBidXQgdGhlIHRvdGFsIGxldmVsIG9mIHRpbWUgY3J5c3RhbHMgaXMgZml4ZWQgIl0sIlRSLTAyIjpbNCwid2UgYXJlIGdldHRpbmcgcmlkIG9mIHRoZSBhYmlsaXR5IHRvIHNwZW5kIGNyeXN0YWxzIHRvIHVuZG8gYW5vdGhlciBwYXJ0aWVzIHJld2luZC4gd2UgYXJlIGNhcHBpbmcgZWFjaCBwbGF5ZXIgYXQgMTAgbWludXRlcyBvZiByZXdpbmQgcGVyIGdhbWUiXSwiVUMtMDEiOls0LCJ5ZXMgbGV0cyBrZWVwIHN5bW1ldHJ5IHJ1bGUgYnV0IHdlIG5lZWQgdG8gbWFrZSBzdXJlIHRoZSBEUFMgaXMgc2xvdyBlbm91Z2ggaW4gZ2FtZSB0byBtYWtlIGJhdHRsZXMgZnVuIGFuZCBub3QganVzdCBlbmQgaW4gMTAgc2Vjb25kcyB3aGljaCBpcyBxdWljayBpZiB1bml0IGJ1aWxkIHRpbWUgaXMgbG9uZy4gc28gdGhlc2UgbnVtYmVyIG1heSBuZWVkIHRvIGJlIHR3ZWFrZWQgIl0sIlVDLTAyIjpbNCwiZGFtYWdlIGlzIGluIGRpc2NyZXRlIGhpdHMuIHNwZWVkIG9mIGhpdHMgbmVlZHMgdG8gYmUgdHdlYWtlZCB0byBtYWtlIGJhdHRsZXMgbGFzdCByZWFzb25hYmxlIGFtb3VudCBvZiB0aW1lIGZvciBmdW4gbWF4aW1pemF0aW9uLiJdLCJVQy0wMyI6WzQsIkFuIGlkbGUgc29sZGllciBhdHRhY2tzIGVuZW1pZXMgaW4gaXRzIHJhbmdlOyBpdCBwaWNrcyB0aGUgb25lIGl0IGJlYXRzIHdpdGggdGhlIG1vc3QgaGl0IHBvaW50cyBrZXB0IHRoYXRzIGNsb3Nlc3QsIHRoZW4gdG8gdGhlIG5leHQgc2FtZSBhbmQgc28gb24uIGl0IHdpbGwgY2hhc2UgYW55IGRpc3RhbmNlIHdpdGhpbiBaT0MgYnV0IG5vIGZhcnRoZXIgdGhhbiBzdGFydGluZyBMT1Mgb3V0c2lkZSBaT0MgICJdLCJVQy0wNCI6WzAsIiIsIndlIG1heSBtb3ZlIHRvIHNpemUgYmFzZWQgcGFzc2luZyBhbmQgYmxvY2tpbmcgYW5kIGNlbGwgb2NjdXBhbmN5IGxhdGVyIHdpdGggbGFyZ2VyIHVuaXRzIl0sIlVDLTA1IjpbNCwiaGVpZ2h0IGNvdW50cyBmcm9tIHRoZSBncm91bmQgdGhlIHVuaXQgaXMgc3RhbmRpbmcgb24gaW4gcmVsYXRpb24gdG8gdGhlIGdyb3VuZCBiZWxvdyBpdC4gYSB1bml0IGluIGEgY2F2ZXJuIHN0YW5kaW5nIG9uIC01IHNlZXMgd2l0aCB0aGUgYm9udXMgZnVydGhlciBvdmVyIC02IGFuZCAtNyBmb3IgZXhhbXBsZS4gIGEgKzYgZG9lc250IGhhdmUgYW55IGJvbnVzIHBhc3QgYSArNyBkaXJlY3RseSBpbiBmcm9udCBvZiBpdCwgZG8geW91IHVuZGVyc3RhbmQuIHRoaXMgaXMgaG93IHJlYWwgd29ybGQgdmlzaW9uIHdvcmtzIHdpdGggb2NjbHVzaW9uIGFuZCBMT1MgZnJvIGhpZ2hlci4iXSwiVUMtMDYiOls0LCJzZWxlY3RhYmxlIGJyZWFjaCBtb2RlIGFuZCBsYWRkZXIgbW9kZS4gd2hlbiBzZWxlY3RpbmcgYSBncm91cCB3aXRoIG11bHRpcGxlIHNpZWdlIGJydXRlcyBhbmQgeW91IGNsaWNrIGEgd2FsbCB0byBhdHRhY2sgb3IgZ28gb3ZlciAgYSBzY3JlZW4gY29tZXMgdXAgd2l0aCBsaXN0IG9mIGJydXRlcyBpbiB0aGUgZ3JvdXAgc28geW91IGNhbiBjb252ZW5pZW50bHkgcGljayB3aGV0aGVyIHRoZXkgYXR0YWNrIG9yIGxhZGRlciBzbyB0aGV5IGNhbiBzaG93IHVwIGFuZCBlYWNoIGRvIHRoZWlyIG93biB0aGluZyBsaWtlIGhhdmUgb25lIG1ha2UgbGFkZGVyIGFuZCAzIGF0dGFjayB3YWxsbCBhbmQgdGhlbiB5b3UgY2FuIHNlbmQgc29tZSBvdGhlciBvbmVzIG92ZXIgdGhlIHdhbGwgYW5kIGF0dGFjayBpdCBmcm9tIGJvdGggc2lkZXMgdG8gZG91YmxlIGJyZWFjaCBzcGVlZCBzaW5jZSB0aGF0IHdvdWxkIGFsbG93IDMgYXR0YWNrZXJzIG9uIHRoZSBzYW1lIHNwb3QgMyBvbiBlYWNoIHNpZGUsIl0sIlVDLTA3IjpbNCwid29ya2VycyBoYXZlIDEwMCBocCBhbmQgd2hhdGV2ZXIgdGhlIGhpZ2hlc3QgYXR0YWNrIGFtb3VudCBpcyB0aGF0IG1ha2VzIHRoZW0gbG9zZSB0byBldmVyeSBvdGhlciB1bml0IDF2MSwgc3BpZXMgaGF2ZSAxMDAgaHAgYnV0IDUwJSByZXNpc3RhbmNlIHRvIGV2ZXJ5dGhpbmcgZXhjZXB0IG90aGVyIHNwaWVzIHVudGlsIHdlIGdldCBiZXR0ZXIgbnVtYmVyIGZvciBnYW1lcGxheSJdLCJVQy0wOCI6WzQsIndvcmtlcnMgY29zdCBmb29kIG9ubHkgYW5kIHNvIGRvZXMgdGhlIHNpbmdsZSB1bml0IHByaW1hcnkgdHJvb3BzIG1lbGVlIG1hZ2ljIGFuZCByYW5nZWQuIHRoZSBjb21iaW5pbmcgdW5pdCB1c2VzIGZvb2Qgd29vZCBhbmQgbWV0YWwgdG8gY29tYmluZSB0aGVtIGludG8gdGhlIG1vcmUgcG93ZXJmdWwgdHJvb3BzIl0sIlVJLTAxIjpbMF0sIlVJLTAyIjpbNCwiQSwgYnV0IGFsc28gaSB3YW50IGl0IHNvIHRoYXQgaG9sZGluZyBtdWx0aXBsZSBudW1iZXIgYXQgdGhlIHNhbWUgdGltZSBmb3IgMSBzZWNvbmQgbW92ZXMgdG8gc2hvdyBhbGwgdGhvc2UgbGF5ZXJzIHNpbXVsdGFuZW91c2x5LCBmb3IgZXhhbXBsZSBpZiBpIGhvbGQgMjM0IGl0IHdvdWxkIHNob3cgdGhvc2UgMyBsYXllcnMgd2l0aCB0aGUgb3RoZXJzIGNvbXBsZXRlbHkgdHJhbnNsdWNlbnQgIl0sIldBLTAxIjpbNCwid2F0ZXIgb25seSBmaWxscyB0byB3YXRlciBsZXZlbCBvZiBpdHMgc291cmNlLCBpIGRvbid0IHVuZGVyc3RhbmQgXCJoYWxmIGEgbGV2ZWwgZGVlcFwiLCBpIHdhcyBpbWFnaW5pbmcgd2F0ZXIgZGVwdGggcXVhbnRpemVkIHRvIHRoZSBzcXVhcmUgbGV2ZWwuIGl0cyBhIHdlYXBvbiB0aGF0IG9ubHkgc2h1dHMgZG93biBidWlsZGluZ3MgaWYgaXQgY292ZXJzIHRoZW0gY29tcGxldGVseSAuIGFuZCBsZXRzIG1ha2UgaXQgNTAlIGRhbWFnZSBpbnN0ZWFkIG9mIDIwJS4geWVzIGJlcm1zIG1hdHRlciBhbmQgYXJlIHN0cmF0ZWdpYyAuIl0sIldBLTAyIjpbNCwiYSBjaGFubmVsIGlzIGp1c3Qgd2hhdCBpdCBpcyBpbiByZWFsIGxpZmUuIGEgZGl0Y2ggZnVsbCBvZiB3YXRlciB0aGF0cyBuYXZpZ2FibGUgc28gYW55IHNxdWFyZXMgZnVsbCBvZiB3YXRlciBoYXZlIHRoZSBuYXZpZ2FibGUgcHJvcGVydHksIGEgY2hhbm5lbCBpcyBiYXNpY2FsbHkgYW55IHdhdGVyd2F5IGVzcGVjaWFsbHkgaWYgaXRzIGR1ZyBvbmUgc3F1YXJlIHdpZGUgYW5kIGhvd2V2ZXIgbWFueSBzcXVhcmVzIGxvbmcgZm9yIHN0cmF0ZWdpYyB0cmFuc3BvcnQuIl0sIldULTAxIjpbMF0sIldULTAyIjpbNCwidGVoIFpPQyBpcyBtZWFzdXJlZCBieSB0aGUgc3BhY2UgYmV0d2VlbiB3YWxscyBhbmQgY2l0eSBjZW50ZXIgYSBob2xlIGluIHRoZSB3YWxsIG1lYW5zIHRoZXJlIGlzIG5vIFpPQyBpbiB0aGUgY2VsbHMgYmV0d2VlbiB0aGVyZSBhbmQgdGhlIG90aGVyIHRoZXJlZm9yZSBubyBaT0Mgc28gaSBkb250IGtub3cgd2hhdCBpcyBoYXJkIGFib3V0IHRoYXQgLCBzZWVtcyBlbXBpcmljYWwgYW5kIGNvbXB1YXRpb25hbGx5IHNpbXBsZSJdLCJXVC0wMyI6WzBdLCJXVC0wNCI6WzBdLCJXVC0wNSI6WzQsIkNvc3QgaW5jcmVhc2VzIHBlciB1bml0IG9mIGRlcHRoIHVuZGVyZ3JvdW5kIGZyb20gc3RhcnRpbmcgc3VyZmFjZSBpdHMgYnVpbHQgb24uIHNhbWUgYXMgaGVpZ2h0LiJdLCJXVC0wNiI6WzQsInRoZSB0aW1lIGRpdmlkZXMgYnkgdGhlIG51bWJlciBvZiB3b3JrZXJzLiBpbiBhZGRpdGlvbiB0byB0aGF0IHdvcmtlZCBvbiBzcXVhcmVzIG5leHQgdG8gZm9yIGV4YW1wbGUgYSBkYW1hZ2VkIHdhbGwgY2FuIGFsc28gd29yayBvbiB0aGF0IHdhbGwgc28gMyBwZW9wbGUgY2FuIHJlcGFpciBvbmUgc3F1YXJlIG9mIHdhbGwganVzdCBsaWtlIDMgdW5pdHMgY2FuIGF0dGFjayBhIHNpbmdsZSB3YWxsIHNxdWFyZS4gIHRoaXMgaXMgcmVsZXZhbnQgdG8gd2FsbCByZXBhaXIgcHJpbWFyaWx5IGJ1dCBiYXNpY2FsbHkgdGhlIGRpYWdvbmFsIHNxdWFyZXMgYXJlIHBvc2l0aW9ucyB0aGF0IHdvcmtlcnMgYW5kIGF0dGFjayB1bml0cyBjYW4gcmVhY2ggZnJvbS4iXX19
