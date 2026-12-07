# UNDERMINE TIME
## Comprehensive Game Design Document
**Version:** Consolidated working specification  
**Genre:** Real-time strategy / base-building / tactical combat / terrain engineering  
**Primary mode:** Competitive multiplayer  
**Core premise:** A shared, physically modifiable battlefield in which players build upward, excavate downward, redirect water, manage finite resources, infiltrate enemy infrastructure, and manipulate time.

---

## How to read this document

**Rule language.** A sentence in the present tense or with "must" is a decided rule. "Open (§21)" marks something not yet decided; §21 lists every open item. "Provisional" marks a decided rule whose number may change in playtesting. A paragraph that starts "Consequence:" explains what a rule leads to and adds no rule of its own. "Real basis" paragraphs and numbered sources record where a number came from.

**Section numbers are permanent.** A new section takes the next free number in its chapter, and the number of a removed section is not reused. Code, tests, and other documents cite rules by section number, so a citation stays correct as the document grows.

**Numbers.** Every number a rule uses is listed in the parameter table (§23), with its status and the section that defines it. When a number changes, the defining section and §23 change together.

**Rules that span chapters.** Some topics are defined in several places:

| Topic | Sections |
|---|---|
| Sight and fog of war | §4.3 towers, §5.1 walls, §10.6 general rules, §12.2 spies, §18.5 underground and geology |
| Under-attack state and alert | §5.5, §5.6 ladders, §5.7 breaches, §18.8 |
| Movement speeds | §5.5 gates, §5.6 ladders, §5.7 breaches, §6.4 ramps, §7.3 water, §7.5 mud, §7.6 swimming, §10.5, §10.10 mutants |
| Crossing a wall | §5.5 gates, §5.6 ladders, §5.7 breaches, §6.4 ramps, §10.10 mutants, §12.2 spy phasing, §13.5 gliders, §13.11 landing on walls |
| Damage to structures | §5.7, §6.3 burial, §6.5 undermining, §6.6 flooding, §10.10 mutants, §12.4 explosives |
| Unit size and height | §5.5 unit height and passing rule, §6.1 tunnels, §10.3 merging, §18.2 figure sizes |
| Time crystals | §6.2 mining, §8.1, §10.10 mutants, §12.2 spy abilities, §12.4 stasis bombs, §12.5 building conversion, §15 |
| Population | §4.4, §5.8 city centers, §9, §12.1 spies |
| Reversible state | §15.2, §15.3 ledger, §19.5 |

---

# 1. GAME CONCEPT

## 1.1 Overview

Undermine Time is a real-time strategy game centered on the construction and destruction of interconnected fortifications and infrastructure.

Players establish an economy, construct towers and walls, produce workers and military units, research technologies, and expand their territory. They defend against conventional attacks while using excavation, water engineering, espionage, and temporal manipulation to overcome enemy defenses.

The battlefield is not static. Players can change its geometry, elevation, material composition, and water distribution.

They can build towers upward, extend walls underground, dig tunnels beneath enemy structures, move excavated material to reshape the surface, divert water into enemy tunnels, and establish water channels that improve transportation. Those channels can also be exploited by the opponent.

Military forces include three basic unit types that follow a transitive rock-paper-scissors combat relationship. Units can merge into stronger combined units. Towers can be garrisoned by soldiers, and their height determines both weapon range and other strategic capabilities.

Spies can infiltrate enemy territory, disguise themselves as friendly units, convert enemy troops, sabotage buildings, and take over enemy production buildings (§12.5).

Time Crystals allow players to rewind the shared game timeline. An opponent can counter the rewind by spending their own crystals.

Gliders provide aerial transportation. Any controllable unit can launch from the top of a tower that has a launchpad top, using a purchased glider. Tower height determines flight duration and the ability to clear enemy walls. Towers can also engage gliders flying at or below their own height.

The game is designed around the interaction of these systems rather than around isolated mechanics.

## 1.2 Four primary dimensions of warfare

**Fortification**

Players build towers, walls, gates, production buildings, a university, and infrastructure. Towers provide range, housing, garrison positions, and, with a launchpad top, glider launches. Walls connect towers and gates into geometric defensive networks.

**Undermining**

Players excavate tunnels to bypass walls, infiltrate enemy territory, reach underground deposits, and remove the terrain supporting enemy structures. Excavation produces displaced material that must be transported, stored, or deposited.

**Temporal warfare**

Players use Time Crystals to rewind the shared timeline. This can reverse construction, combat, excavation, flooding, sabotage, and other events. Opponents can contest the rewind by spending crystals.

**Espionage**

Spies infiltrate enemy territory, disguise themselves, convert enemy units, plant explosives, and take over enemy production buildings, alone or combined into a combo spy (§12.5).

## 1.3 The fifth strategic dimension: resource and land management

The economy is not merely a collection of resource counters.

Land fertility, finite mineral deposits, timber regeneration, recycling losses, spoil disposal, and water transportation all influence long-term economic capacity.

Players must consider the future consequences of their development decisions.

Intensive farming can produce more food immediately but degrade the soil. Permaculture starts lower and builds the soil up. Mining provides finite resources. Recycling recovers some materials but loses a portion each cycle. Water channels improve transport but can be used or sabotaged by opponents.

The environment is part of the strategy.

---

# 2. DESIGN PRINCIPLES

## 2.1 No arbitrary construction caps where resource scaling can do the job

Tower height has no fixed gameplay maximum.

Instead, the resource cost of additional height increases progressively. This permits theoretically unbounded construction while making extreme investment increasingly expensive.

The same principle applies to wall height (§5.2) and wall depth (§5.3). Rewinds also have no maximum length (§15.4), but their cost is linear, 1 crystal per second; time worms (§15.8) are what punishes rewinding too much.

## 2.2 Physical consequences

Every action has a physical consequence in the shared world that players can see and understand.

Excavation displaces material. Depositing material changes terrain elevation. Water flows downhill. Foundations lose support when underlying material is removed. Buildings require suitable ground. Channels alter transportation and can become liabilities.

No mechanic turns a physical consequence into an abstract counter without a stated reason.

## 2.3 Multiple viable strategies

No single strategy wins every match. Players can specialize in:

- Tall towers and long-range defense.
- Dense wall networks.
- Underground infiltration and undermining.
- Water engineering and logistics.
- Sustainable economic development.
- Military specialization.
- Combined-unit development.
- Espionage.
- Aerial deployment.
- Temporal counterplay.

Each strategy has counters among the others.

## 2.4 Readability

The game contains many interacting systems. Players must be able to understand the battlefield quickly.

Visual presentation, interface design, and simulation feedback show the state of structures, terrain, water, units, and resources at a glance (§18).

## 2.5 Shared authoritative simulation

In multiplayer, the world must have one authoritative state.

Both players experience the same terrain, water, building, unit, and temporal state. Clients must not independently determine important simulation outcomes.

---

# 3. WORLD GEOMETRY AND TERRAIN

## 3.1 Vertical world structure

The terrain system has 15 discrete elevation levels:

\[
Z\in\{-7,-6,-5,-4,-3,-2,-1,0,1,2,3,4,5,6,7\}
\]

Zero represents the nominal ground surface.

Positive levels represent terrain above the reference surface. Negative levels represent terrain below it, including excavated areas, tunnels, underground chambers, and deposits.

Terrain elevation and building height are separate properties.

For example, a tower can stand on terrain at elevation +2 and extend several additional levels above it. A tunnel can exist at elevation -3 beneath terrain whose surface is at +1.

Terrain elevation is bounded to −7 through +7. Structures, the units on them, and gliders occupy heights above +7 without limit, because tower and wall height has no maximum (§4.2, §5.2).

## 3.2 Terrain representation

The simulation divides the world into cells: square columns of the map, each split into the 15 levels of §3.1. A cube is the volume of one cell at one level (§6.2), and it is a true cube: a cell is as wide as a level is tall, about 1.4 m, the height of a 1-soldier figure being 1.28 levels (§18.2). Soil piles and ramps, at 1 level per cell, therefore slope at 45°.

**Map size.** The map's width and height in cells are set independently, in steps of one cell, at match setup or by the map generator. A unit crosses a map at 2 cells/s (§10.5), so a map 200 cells wide takes 100 s to cross. The smallest and largest sizes are open (§21): the largest is set by measured server speed and memory, since the server simulates every cube.

Each cell holds, for each level:

- Material: soil, stone, metal ore, time crystal, spoil, or open space (§6.2).
- Deposit size, for resource materials (§8.5).
- Water volume (§7.1).
- Structural support (§6.5).
- Occupancy by a building, wall, tunnel, or channel.
- Each player's map state: black, fog, or visible (§10.6).

Each surface cell also holds its fertility (§8.2), timber stock (§8.4), and surface condition: ordinary, farmland, mud (§7.5), or channel.

Movement speed follows from slope (§10.5), mud, and water (§7.3), so cells store no separate movement cost.

Godot draws the terrain smoothed. The simulation stays discrete and deterministic (§19.4).

## 3.3 Flat-terrain building requirements

Ordinary buildings can only be constructed on flat terrain.

A basic placement condition is:

\[
\max(Z_i)-\min(Z_i)=0
\]

where \(Z_i\) is the elevation of each terrain cell beneath the building footprint.

If the footprint is uneven, the player must prepare the site through excavation, fill deposition, or other earthworks.

This gives terrain preparation an economic and logistical role.

**Towers and walls are exempt.** Production buildings, the university, farms, granaries, mines, and other ordinary buildings require flat terrain. Towers and walls do not: a tower levels its own foundation, and a wall follows the ground between its two nodes. Consequence: hills, which add sight (§10.6), can be fortified without earthwork.

## 3.4 Terrain and building separation

Terrain elevation must not be confused with structure height.

A tower's height is measured from its foundation. A wall has its own geometry and height. A glider has an airborne altitude. These are related to the terrain coordinate system but are not the same variable.

This distinction is important for:

- Tower scaling.
- Wall clearance.
- Glider flight.
- Anti-air combat.
- Water flow.
- Structural support.
- Building placement.

---

# 4. TOWERS

## 4.1 Tower purpose

Towers are the primary nodes of the fortification network.

They provide:

- Elevated firing positions.
- Weapon range.
- One top position, held by one unit of any size, which fires the tower's weapon.
- Housing for workers and soldiers in its lower levels.
- Population capacity.
- Glider launches, with a launchpad top (§13.6).
- Aerial deployment capability.
- Sight: each level of elevation adds one cell of sight radius (§10.6).

Tower height is therefore a major strategic investment.

## 4.2 Tower height scaling

Tower height has no fixed gameplay maximum. Resource cost becomes the limiting factor. Towers, walls, and gates are built of stone, which is finite (§9.2), with some timber for every level and some metal for every level above 7. The cost curve applies to each resource; the amounts of each are open (§21).

Height bought with resources follows:

\[
H(R)=H_0+a\ln\left(1+\frac{R}{C}\right)
\]

where:

- \(H\) is tower height.
- \(H_0\) is initial height.
- \(R\) is the resource investment.
- \(a\) controls the rate of height increase.
- \(C\) controls the investment scale.

The inverse function gives the cost of reaching a desired height:

\[
R(H)=C\left(e^{(H-H_0)/a}-1\right)
\]

The result is unbounded but diminishing height growth. Each additional increment requires progressively greater resource investment.

The parameters must be tuned through simulation and playtesting.

## 4.3 Tower range

A tower fires exactly as far as it sees. Its range equals its sight radius (§10.6):

\[
D=R_0+h
\]

where \(R_0=6\) and \(h\) is the elevation of the tower's top in levels above the map's base ground level: terrain height plus tower height. The range is the same whatever the size of the unit in the top position. Each level of height adds one cell of range and one of sight.

The logarithmic height function (§4.2) makes each further level cost more, so range also has diminishing returns on the resources invested.

Consequence: a tower never needs another unit to spot for it, and never sees an enemy it cannot hit. Units see 1 cell beyond their range (§10.6), so a tower on flat ground at height 0 would see exactly as far as a lone soldier and outrange it by 1 cell; every level of height adds one more.

## 4.4 Tower population and housing

Each tower has:

- Exactly one top position, held by one unit of any size.
- Housing in the lower levels for workers and soldiers.

The unit in the top position fires the tower's weapon (§4.5). Without a unit there, the tower cannot fire.

Tower height therefore increases the player's housing and population cap.

Each tower level houses one unit of population, and every tower adds one more:

\[
P_{\mathrm{tower}}=H+1
\]

where \(H\) is the tower's height in levels. A tower 7 levels tall raises the population cap by 8. Population counts one per soldier and one per worker (§9.2).

A player's population cap is the sum of the housing of its towers and city centers (§5.8, §9.2).

If a tower is destroyed, its housing capacity is lost. Existing workers and soldiers stay alive, and the player cannot recruit while population exceeds the new cap (§9.3).

## 4.5 Tower weapons

A soldier in the top position controls the tower's weapon.

The tower fires the attacks of the unit in its top position, with that unit's damage types and damage (§10.2), at the tower's range (§4.3). Tower height decides only the range.

This separates the defensive value of tower construction from the tactical value of its garrison.

## 4.6 Tower specialization

There are no tower classes. Height affects weapon range, housing, glider flight, wall clearance, and anti-air engagement, so a player specializes a tower by its height, its top unit, and whether it carries a launchpad top (§13.6). Roles that result:

- Defensive firing tower.
- Housing tower.
- Glider launch tower.
- Anti-air tower.
- General-purpose fortification tower.

---

# 5. WALLS AND FORTIFICATION NETWORKS

## 5.1 Wall construction

Walls are straight segments connecting two existing nodes. A node is a tower or a gate (§5.5).

Players cannot construct arbitrary free-standing wall segments in open terrain.

Towers and gates act as nodes and walls as edges in a geometric network.

The result is a system of connected fortifications that can form polygons and enclosed areas.

**Walking on walls.** Units walk along the tops of walls. They reach a wall top from a tower it connects to: the units manning a tower, the unit at its top and troops in its lower levels, can step out onto its walls to fight and patrol, and go back in. A unit on a wall stands at the wall's height, so it sees farther (§10.6) and looks over the ground on both sides. A tower whose top unit has stepped out cannot fire until a soldier takes the top position again (§4.4).

**Wall-top traffic.** A wall top is one unit wide and fits a unit of any size. Units of the same team pass each other on it. Units of enemy teams cannot pass each other, so an enemy unit on a wall top blocks it until killed. Units also walk over gates, from the wall on one side to the wall on the other.

**Getting down.** A unit leaves a wall top through a tower the wall connects to, or the way it came up: a ladder (§5.6) or a ramp (§6.4). It can also jump down on either side and takes fall damage for the height of the wall top above the ground it lands on (§10.5). Consequence: a unit that lands by glider on an enemy wall can always get down into the enemy base, at a cost in hit points that grows with the wall's height: a jump from 10 levels costs half its hit points, and from 20 levels or more it dies. Besides towers, units reach a wall top by stepping off a ladder (§5.6), by landing a glider on it (§13.11), or by walking up a soil ramp (§6.4).

**Walls do not watch.** A wall has no sight of its own and does not report attacks on it. An attack on a wall counts as an attack, and sets off the alert, only if one of the defender's units or a structure with sight sees it (§5.5, §10.6). Units patrolling the wall top are how a defender watches a long wall between towers.

## 5.2 Wall height and cost

Walls use the same height-scaling approach as towers (§4.2) but cost less:

\[
C_{\mathrm{wall}}(H)=\beta\,C_{\mathrm{tower}}(H)
\]

where \(0<\beta<1\). The value of \(\beta\) is open (§21).

**Height is chosen per segment.** A player builds each wall segment at any height, independent of the towers or gates at its ends.

**Raising a wall.** A player can add levels to a standing wall later and pays only the difference, \(C_{\mathrm{wall}}(H+1)-C_{\mathrm{wall}}(H)\) for each level added. A wall built low and raised later costs the same in total as one built tall at once.

Consequence: a player can enclose a large perimeter cheaply early and raise the threatened segments later. A wall may stand taller than the towers it joins, so it can block those towers' sight (§10.6) and stop gliders (§13.5) that the towers alone could not.

## 5.3 Underground walls

Walls can also be extended underground.

Underground walls protect against tunneling and undermining. They can block underground movement and create deeper defensive barriers.

An underground wall can extend down to the lowest terrain level, −7. Each level of depth costs more than the level above it, on the same curve as tower height (§4.2): a wall extended \(D\) levels deep costs \(C\left(e^{D/a}-1\right)\) on top of its surface cost. Consequence: deep walls are possible but expensive, so players protect key structures deeply and leave the rest shallow.

Deep foundations and underground wall extensions raise a structure's resistance to undermining (§6.5) but never make it immune.

## 5.4 Structural connections

Walls and towers form a connected network.

A destroyed tower does not automatically destroy the walls connected to it. Each wall segment's state follows from its own support (§6.5). How much a failed tower weakens the segments joined to it is part of the open support model (§21).

## 5.5 Gates

A gate is an opening in a wall through which units move. Gate height \(G\) is the height of the opening, in levels.

**Placement.** A player can build a gate in two ways:

- Insert it into an existing wall segment.
- Build it first as a standalone node, then connect walls to it, in the same way walls connect to towers (§5.1).

A gate's height may exceed the height of the wall it sits in.

**Access.** The owner opens and closes a gate. An open gate lets any unit pass, including enemy units, under the passing rule below. A closed gate blocks every unit. An open gate is therefore a route into the owner's territory as well as out of it.

**Opening and closing time.** A gate opens fast and closes slowly. Closing time is set from unit speed so that an enemy unit following directly behind the owner's last outgoing unit can pass through before the gate shuts:

\[
T_{\mathrm{close}}=\frac{w+d}{v_0}
\]

\[
T_{\mathrm{open}}=\frac{T_{\mathrm{close}}}{3}
\]

where:

- \(w\) is the depth of the gate opening, which is the wall thickness.
- \(d\) is the spacing between consecutive units in a moving column.
- \(v_0\) is the normal speed of a single soldier.

The target values are \(T_{\mathrm{open}}=1\) s and \(T_{\mathrm{close}}=3\) s. Tune \(w\), \(d\), and \(v_0\) together to reach them.

A gate cannot close while any unit is inside the opening. Closing pauses and resumes once the opening is clear.

When the owner orders a gate to close, the owner's own units in the opening move out of it automatically. Each unit leaves toward one side:

- A unit with an order to go out continues out.
- Otherwise, if the owner is under attack, the unit moves inward, into the owner's walled zone.
- Otherwise, the unit continues in its current direction of travel.

A player is under attack while any enemy unit has attacked any of that player's units or structures, or the player has seen an enemy ladder raised against one of its walls (§5.6), within the last 10 seconds. An attack on a wall counts only if one of the player's units or a structure with sight sees it (§5.1). The same state triggers the attack alert (§18.8).

Enemy units do not move aside. An enemy unit in the opening stops the gate closing until the defender kills or removes it.

Consequence: a defender cannot shut the gate behind a sortie in time to stop an enemy that follows it closely. The owner's own units never hold a gate open against a close order, but a slowed interim-sized unit takes longer to clear the opening and so delays the close. Under attack, units default to retreating inside, so a player who wants a unit to stay outside must order it out.

**Cost.** A gate of height \(G\) costs the same as a tower of height \(G\), using the tower cost function from §4.2:

\[
R_{\mathrm{gate}}(G)=C\left(e^{(G-H_0)/a}-1\right)
\]

Each additional level of opening height therefore costs more than the previous level.

**Unit height.** A unit made of \(n\) combined soldiers (§10.3) has height:

\[
S(n)=1+\left\lfloor\frac{n}{3}\right\rfloor
\]

Height rises by 1 for every 3 soldiers combined. A size of 1, or a size that is a multiple of 3, is a full size. Every other size is an interim size.

**Passing rule.** A unit of size \(n\) at a gate of height \(G\):

- \(G<S(n)\): the unit cannot pass.
- \(G=S(n)\) and full size: the unit passes at normal speed.
- \(G=S(n)\) and interim size: the unit ducks and passes at reduced speed. Units queued behind it wait, so the flow of units through the gate drops.
- \(G>S(n)\): the unit passes at normal speed.

An interim unit therefore moves at normal speed only through a gate built for the next full size.

**Ducking speed.** The largest unit that passes a gate of height \(G\) at normal speed has \(n_G\) soldiers, where \(n_1=1\) and \(n_G=3(G-1)\) for \(G\geq2\). A unit with \(k\) soldiers more than \(n_G\) passes at:

\[
v=v_0\,e^{-k}
\]

where \(v_0\) is the unit's normal speed and \(e\approx2.718\). One soldier over gives about 37% speed. Two soldiers over gives about 14% speed. Three soldiers over raises the unit's height above \(G\), so the unit is blocked.

| Soldiers combined | Unit height \(S(n)\) | Size class | Gate 1 | Gate 2 | Gate 3 |
|---|---|---|---|---|---|
| 1 | 1 | Full | Normal | Normal | Normal |
| 2 | 1 | Interim | 37% speed | Normal | Normal |
| 3 | 2 | Full | Blocked | Normal | Normal |
| 4 | 2 | Interim | Blocked | 37% speed | Normal |
| 5 | 2 | Interim | Blocked | 14% speed | Normal |
| 6 | 3 | Full | Blocked | Blocked | Normal |

Consequence: merging trades mobility through the player's own fortifications for unit power. A unit made of one melee, one ranged, and one magic soldier has height 2 and cannot leave through a height-1 gate. A player who merges must build gates at least as tall as the largest combined unit, at tower cost per level, or that unit stays inside the walls. Interim-sized units clog narrow gates and slow every unit queued behind them.

## 5.6 Siege ladders

A siege ladder lets units cross an enemy wall without a gate. There are no built ladders: the only ladders are balanced siege brutes (§5.7) that convert themselves into ladders. All timing and damage values in this section are provisional and need playtesting.

**Which brutes convert.** Only the two balanced brutes convert:

- A 1 Melee · 1 Magic · 1 Ranged brute reaches 3 + 1 = 4 levels and lets units of up to 3 soldiers climb.
- A 2 Melee · 2 Magic · 2 Ranged brute reaches 6 + 1 = 7 levels and lets units of up to 6 soldiers climb.

Other siege brutes, such as 2 Melee · 1 Magic · 1 Ranged, keep their structure damage bonus but cannot become ladders.

**Cost.** A siege brute costs timber on top of the food cost of its soldiers. The timber pays for its ladder. Siege brutes are forged only at the combining center (§11.2); merging units in the field cannot make one (§10.8).

**Conversion.** A brute converts into a ladder as soon as it reaches an enemy wall segment, with no delay. The ladder stands across the segment and reaches both sides. It cannot be placed against a tower or a gate. A unit climbing it can step off onto the wall top instead of climbing down the far side, and fight and move along the wall (§5.1). Its reach \(L\) must be at least the wall's height: \(L\geq H_{\mathrm{wall}}\). The brute converts back just as quickly, once no unit is on the ladder, and walks away as an ordinary siege brute. It can then be split into smaller units by the field rules of §10.8.

**Detection.** A ladder raised where any of the defender's units or structures can see it (§10.6) counts as an attack: it puts the defender in the under-attack state and plays the attack alert (§18.8). A ladder raised out of every defender's sight sets off nothing until a defender sees it or a unit crossing it attacks.

**Stacking.** Brutes stack on each other to reach higher. A stack of \(a\) brutes of 1 · 1 · 1 and \(b\) brutes of 2 · 2 · 2 reaches

\[
L=3a+6b+1
\]

levels. A stack holds at most the equivalent of two 2 · 2 · 2 brutes, 12 brute soldiers in total (\(3a+6b\leq12\)), so the highest reach is 13 levels. The mix of brutes in the stack sets the size limit:

- Only 1 · 1 · 1 brutes: units of up to 3 soldiers climb.
- Both 1 · 1 · 1 and 2 · 2 · 2 brutes: units of up to 5 soldiers climb.
- Only 2 · 2 · 2 brutes: units of up to 6 soldiers climb.

A mixed stack reaches the heights between the pure stacks and passes the unit sizes between them.

| Stack | Reach | Units that can climb |
|---|---|---|
| 1 · 1 · 1 | 4 | up to 3 soldiers |
| 1 · 1 · 1 + 1 · 1 · 1 | 7 | up to 3 soldiers |
| 2 · 2 · 2 | 7 | up to 6 soldiers |
| 1 · 1 · 1 + 2 · 2 · 2 | 10 | up to 5 soldiers |
| 1 · 1 · 1 × 3 | 10 | up to 3 soldiers |
| 1 · 1 · 1 × 2 + 2 · 2 · 2 | 13 | up to 5 soldiers |
| 1 · 1 · 1 × 4 | 13 | up to 3 soldiers |
| 2 · 2 · 2 + 2 · 2 · 2 | 13 | up to 6 soldiers |

**Climbing.**

- One unit climbs a ladder at a time. Units queue at its foot.
- A unit climbs a ladder at the same speed as it climbs a hill (§10.5): 90% of normal speed going up and 110% going down, with one level counted as one cell of distance. Every unit size climbs at the same speed. At 2 cells per second, a climb over a wall of height \(H\) takes \(H/1.8\) s up and \(H/2.2\) s down: 4.0 s over a 4-level wall and 7.1 s over a 7-level wall.
- A climbing unit cannot attack.
- A climbing unit is a target for every tower that has it in range (§4.3).

**Breaking a ladder.** A brute ladder has its brute's hit points and cannot attack. Defenders break it by killing the brute; towers deal it only 10% damage (§5.7), so units are the main way to break it. A unit on a broken ladder falls and loses 5% of its maximum hit points for each level it falls (§10.5).


Consequence: a 2 · 2 · 2 brute reaches the same height as two 1 · 1 · 1 brutes but lets the largest units over, so the attacker's choice of brute decides both how tall a wall it can cross and how large the units are that follow. A defender raises walls past the attacker's reach, which forces the attacker to commit more brutes to one ladder and take them out of the fight. A wall taller than 13 levels cannot be climbed by ladder; it must be breached (§5.7), undermined, ramped (§6.4), or crossed by glider from a tall enough tower.

## 5.7 Destroying walls and towers

Towers, walls, and gates are structures. A structure has hit points and moves through the structural states of §6.5 as it takes damage. Undermining (§6.5) and spy explosives (§12.4) are two ways to damage a structure. Direct attack by units is the third. All values in this section are provisional and need playtesting.

**Structure hit points.** A structure's hit points rise with its height, so a taller tower or wall takes longer to destroy. Walls have a fixed number per level (rule 1 below). Hit points of towers, gates, sluices, and other buildings are open (§21).

**Ordinary units against structures.** Structures do not have damage-type resistances. Instead, every unit deals 25% of its normal damage to a structure. A wall of soldiers attacking a wall is slow.

**Siege brutes.** A unit containing at least one Melee, one Magic, and one Ranged soldier is a siege brute. Melee-magic-ranged is the smallest siege brute. 2 Melee · 2 Magic · 2 Ranged is the largest. A siege brute:

- Deals full damage to structures with the soldiers that form complete Melee-Magic-Ranged sets, 4 times what ordinary soldiers deal. Leftover soldiers outside a complete set deal the ordinary 25%. A 1 · 1 · 1 brute deals 30 per second to a structure, 2 Melee · 1 Magic · 1 Ranged deals 30 + 2.5 = 32.5, and 2 Melee · 2 Magic · 2 Ranged, with two complete sets, deals 60.
- Takes 10% of tower fire after its resistances apply. Tower fire is the tower garrison's damage type (§4.5). This protection applies whether the brute is attacking or standing as a ladder.

These bonuses apply only against structures. Against units, a siege brute fights by the rules of §10.

**Tower protection targets.** The 10% value is set to meet two targets:

1. **Breach:** three brutes attacking the same wall segment survive the fire of the two towers at its ends long enough to destroy the segment.
2. **Ladder:** a brute ladder survives long enough for many units to cross.

The survival time of a brute under fire from two towers is

\[
T_s=\frac{H_b}{2\,t\,D_g\,(1-r)^k}
\]

where \(H_b\) is the brute's hit points, \(t=0.1\) is the tower damage fraction, \(D_g\) is the damage per second of one tower's garrison, \(r=0.33\), and \(k\) is the number of brute soldiers resisting the garrison's damage type (1 for a 1 · 1 · 1 brute, 2 for a 2 · 2 · 2 brute). Three brutes breach a segment within that time if the segment's hit points are at most \(3\,D_b\,T_s\), where \(D_b\) is one brute's damage per second against structures.

Example with soldiers of 100 hit points dealing 10 damage per second:

| Brute | Each tower's garrison | Brute survives | Wall hit points 3 brutes can breach |
|---|---|---|---|
| 1 · 1 · 1 | 1 soldier | 224 s | 20,000 |
| 1 · 1 · 1 | 3 soldiers | 75 s | 6,700 |
| 1 · 1 · 1 | 6 soldiers | 37 s | 3,400 |
| 2 · 2 · 2 | 1 soldier | 668 s | 120,000 |
| 2 · 2 · 2 | 3 soldiers | 223 s | 40,000 |
| 2 · 2 · 2 | 6 soldiers | 111 s | 20,000 |

As a ladder, a 1 · 1 · 1 brute under fire from two single-soldier garrisons stands for 224 s. Units crossing a 4-level wall take 4.0 s each, so 55 of them cross before it falls. Wall hit points per level must be set against this table so that a segment the attacker can climb is also one three brutes can breach.

Consequence: a defender cannot hold a wall against brutes with towers alone. Heavy tower garrisons shorten a brute's survival, so they force the attacker to bring larger brutes or more of them, but the decisive defence is units that kill the brutes at the wall.

**Breaches.** A destroyed wall segment leaves a breach: an opening one unit wide, so units pass through it in single file. The breach's size \(m\) is the number of soldiers in the largest siege brute that damaged the segment. A unit of \(n\) soldiers passes the breach:

- \(n\leq m\): at normal speed.
- \(n=m+k\) with \(k=1\) or \(2\): at \(v_0\,e^{-k}\), the ducking speed of §5.5, about 37% for 1 soldier over and 14% for 2 over. Units queued behind it wait.
- \(n\geq m+3\): blocked.

| Unit soldiers | 1 · 1 · 1 breach (\(m=3\)) | 4-soldier brute breach | 5-soldier brute breach | 2 · 2 · 2 breach (\(m=6\)) |
|---|---|---|---|---|
| 1–3 | Normal | Normal | Normal | Normal |
| 4 | 37% speed | Normal | Normal | Normal |
| 5 | 14% speed | 37% speed | Normal | Normal |
| 6 | Blocked | 14% speed | 37% speed | Normal |

Consequence: a 1 · 1 · 1 breach lets 4- and 5-soldier units in slowly, which a 1 · 1 · 1 ladder never does, but a 6-soldier unit needs a breach made with a 6-soldier brute or a 2 · 2 · 2 ladder. One squeezed unit slows every unit queued behind it.

The rubble stays on the terrain as spoil (§6.3), and the stone and metal in it can be recovered by recycling (§8.7). A tower attached to the breached segment stays standing, and the walls on its other sides are unaffected unless the structural support rules of §5.4 say otherwise.

**Movement through breaches and over ladders.** Units cross both at their normal movement: through a breach at walking speed, over a ladder at hill-climbing speed (§5.6, §10.5). A unit too large for the breach follows the gate ducking rule above. A unit too large for the ladder cannot climb it (§5.6).

**Breach and ladder rules.**

1. **Wall hit points.** A wall segment has 1,400 hit points per level, provisional and set against soldiers of 100 hit points dealing 10 damage per second. Three matched brutes then break a wall as tall as their own ladder reaches in about one minute: three 1 · 1 · 1 brutes break a 4-level segment (5,600 hit points) in 62 s, and three 2 · 2 · 2 brutes break a 7-level segment (9,800 hit points) in 54 s.
2. **Blocking.** A unit cannot pass through an enemy unit standing in a breach. A breach is one unit wide, so one defending unit standing in it stops the attack through it until the attacker kills that unit.
3. **Repair.** Defender workers rebuild a breached segment from the rubble on site. The rubble returns the recycling fraction \(q\approx63\%\) of the segment's stone (§8.7); the remaining 37% comes from the player's stock. Repair takes provisionally twice as long as the breach took to make, and cannot proceed while an enemy unit stands in the breach.
4. **Breaching is heard only if seen.** The first brute strike that a defender's unit or a structure with sight sees puts the defender in the under-attack state and plays the attack alert (§18.8). A wall has no sight of its own (§5.1), so brutes at an unwatched segment break it without warning.

**Ladders against breaches.** The two follow the two ways real armies took walled places. Escalade, going over the wall by ladder, was fast and could surprise a garrison, but the attackers climbed one at a time, could not fight while climbing, and reached the top in small numbers that the defenders could kill before the rest arrived. A breach, made by battering or mining, took long work in plain view, so the defenders knew where the attack would come and gathered there; but once open, the attackers could pour through in strength, fighting as they went.

| | Ladder | Breach |
|---|---|---|
| Time to set up | None: ready when the brute reaches the wall | About a minute of brute work under fire |
| Warning to the defender | Alarm the moment a defender's unit or structure sees the ladder; none if it is raised out of every defender's sight | Alarm at the first hit that a defender sees, and the defender sees where; silent at an unwatched segment |
| Where | Anywhere along any segment; several ladders split the defence | One segment, which the defender can gather at |
| Crossing | One unit per ladder at a time, slowed by the climb | Units walk through without stopping |
| Fighting while crossing | No: climbers are helpless and under tower fire for the whole climb | Yes: units fight as they pass |
| First units across | Arrive one by one and fight alone until others join | Arrive as a column that keeps coming |
| Wall height | Up to 13 levels; taller walls cannot be climbed | Any height, at more hit points per level |
| Unit size | Set by the brutes in the ladder | Set by the largest brute that made the breach; oversized units duck or are blocked |
| Brutes afterwards | Stay in place as ladders, out of the fight; killing one drops its climber | Free to move on and break the next target |
| Defender's counter | Kill the brutes; units sent to many points | Stand one strong unit in the gap, then repair it |
| What is left | The wall is unharmed: the brutes turn back into units and walk away | A gap the defender must repair; until then it is a route both ways, for the attacker's reinforcement and retreat, and for the defender's counterattack |

Consequence: at a watched wall, ladders give no warning until raised in sight and a breach warns from the first hit, but at an unwatched stretch both are silent, so a breach there combines surprise with a lasting route. A defender who wants warning must keep units on the wall tops or towers in sight of every segment. Ladders are the tool for surprise, for raids, for stretching a defender across several points, and for walls the attacker wants to capture intact. A breach is the tool for a full assault against a defender who already knows an attack is coming, for walls too tall to climb, and for keeping a lasting route in and out. A defender facing ladders must be everywhere at once; a defender facing a breach knows where to stand but must hold it.

Consequence: a player who wants to break a fortification needs siege brutes, which need one soldier of each type, a combining center, and production of all three base types (§11.2). Fortification networks force the attacker to build a combined-arms army. Towers do only 10% damage to siege brutes, so a defender answers them mainly with units: Melee-magic-ranged loses to every unit of 4 or more soldiers, but 2 Melee · 2 Magic · 2 Ranged loses to no unit and must be worn down by numbers, undermining, or spies.

## 5.8 Zone of control and victory

A player's zone of control is the ground where that player can build and no enemy can build. City centers and the time tower (§15.7) anchor it.

**City centers.** Besides anchoring the zone, a city center:

- Trains workers.
- Carries out the player's early research, until the player builds a first university (§11.3).
- Accepts every gathered ordinary resource, and time crystals while the player has no time tower (§15.7), and stores a bare minimum of each, far less than the resource buildings (§8.1).
- Houses population and raises the population cap (§9.2), so a player with no towers yet can support a starting population.

**Extent.** The zone spreads outward from each of the player's city centers and its time tower and stops at the player's walls. Every area enclosed by the player's walls that contains a city center or a time tower lies in the zone. The zone is therefore everywhere between a player's walls and its city centers and time tower. A city center or time tower that no wall encloses gives a zone out to 5 cells around it. Ground outside every player's zone is neutral, and any player can build there.

**Open zone.** A player with no city center and no time tower has no zone of control. The ground the zone covered becomes open: enemies can build there, inside that player's walls. The player can also still build there, so the player can restore the zone by building a city center or a time tower before an enemy acts.

**Capture.** An enemy who builds both a city center and a time tower inside the walls of a player who has neither takes control of all that player's remaining buildings and infrastructure.

**Victory.** A player who builds a time tower on the ruins of an enemy's time tower eliminates that enemy. The ruins lie in the enemy's zone, so this is possible only after the enemy has lost every city center and time tower. In a match of two players, eliminating the enemy wins. In a match of more than two, it eliminates only that enemy, and the last player not eliminated wins.

**Players.** A match has 2 to 8 players.

**Match speed.** Match setup offers a match speed that scales every economic and construction timer together: farm fertility rates, tree growth, digging, mining, building, and production times. The default speed uses the timings in this document, which suit matches of 1.5 to 3 hours. Faster speeds divide those timers by a fixed factor. Combat, movement, and crystal costs are the same at every speed. The speeds offered and their factors are open (§21).

**Victory conditions.** Match setup offers two victory conditions. **Standard** is the rule above. **Annihilation** eliminates a player whose every unit and building has been destroyed.

**Defeated players' units.** When a player is eliminated, that player's units stay on the map as neutral units that defend themselves when attacked. Spies convert them faster than other units; the factor is open (§21).

Consequence: city centers and the time tower are the structures a player must protect to stay in the game. Destroying them all opens the enemy's land to building, and the attacker then races the defender: the attacker to build on the time tower's ruins, the defender to rebuild a city center or time tower first. Mutants (§10.10) never strike enemy city centers, and strike an enemy time tower only when their maker has no time tower.

---

# 6. EXCAVATION AND UNDERGROUND SYSTEMS

## 6.1 Tunnels

Workers can excavate tunnels to:

- Bypass surface walls.
- Approach enemy foundations.
- Move spies and military units.
- Connect underground facilities.
- Reach resource deposits.
- Redirect water.
- Undermine structures.

A tunnel's cost is the cubes dug to make it: length × width × height (§6.2). Its width is the number of units that can stand side by side in it.

**Workers in tunnels.** Workers pass each other in a tunnel of any width, so a narrow tunnel never blocks digging or hauling.

Tunnel height limits which units can use a tunnel. The gate passing rule and ducking speed (§5.5) apply with tunnel height in place of gate height. A large combined unit needs a taller tunnel, which costs more excavation and produces more spoil.

## 6.2 Digging and mining

**Only soil is dug.** Workers dig soil: ordinary ground, farmland, spoil, and fill. Stone, metal ore, and time crystals cannot be dug. A worker removes a cube of them only by mining it, under that resource's gathering rules (§8.1, §8.5), and mining one full cube takes much longer than digging a cube of soil. A mined cube becomes the resource, not spoil. The time to dig a cube of soil and to mine a cube of each resource are open (§21).

**One cube per trip.** A cube is the volume of one cell at one level (§3.2). A worker carries one cube at a time: dug soil to a spoil site (§6.3), a mined cube to the nearest building that stores it (§8.1).

**Human chains.** Workers moving cubes along one route either each carry their own cube the whole way, or stand in a line one cell apart and pass each cube from hand to hand. The game uses whichever moves more cubes per second with the workers assigned. A chain needs one worker per cell of the route and passes one cube every 0.5 s (provisional), 2 cubes per second however long it is. Carrying, at 2 cells/s, moves \(N/L\) cubes per second for \(N\) workers on a route of \(L\) cells. Example: 20 workers on a 20-cell route carry 1 cube per second, or chain 2; on a 40-cell route they cannot form a chain and carry 0.5. Several chains can run side by side, because workers pass each other in tunnels (§6.1).

Consequence: a long haul needs many workers before a chain pays, and a big dig with a short haul to its spoil site moves fastest as a chain.

Consequence: tunnels run through soil. A route blocked by stone, ore, or crystal is either mined through slowly, which pays out the resource on the way, or dug around. Geology is hidden until a tunnel reaches it (§18.5), so a player does not know in advance whether a planned route is soil.

## 6.3 Material conservation and spoil

Excavated terrain must be deposited somewhere.

It cannot simply disappear.

The material balance is:

\[
V_{\mathrm{excavated}}=
V_{\mathrm{deposited}}+
V_{\mathrm{stored}}+
V_{\mathrm{used}}
\]

Excavated material can be:

- Deposited as spoil heaps.
- Used to raise low ground.
- Built into earthworks.
- Used as fill beneath building platforms.
- Used for defensive berms.
- Stored for future construction.

Spoil, fill, and rubble are one material. Fill is spoil placed to raise ground, and rubble is what a collapse or a blast leaves; both are spoil and are dug and moved as spoil.

Excavated material keeps its volume. A block dug out occupies the same volume wherever it is put, so the game has no loose or compacted state and no compaction step.

**Moving spoil.** Workers carry spoil out of a tunnel through its mouth to a spoil site. A worker carrying spoil through a filled channel moves at the water speed (§7.3).

**Piles.** Deposited soil piles up. It stands at most 1 level higher than any cell next to it (provisional); soil above that slides to the lowest neighbouring cell, and keeps sliding until every slope meets the limit. A pile therefore spreads as it grows: a pile 3 levels high covers a square 5 cells wide.

**Covered buildings collapse.** Soil piled against a building does it no harm. A building collapses and is destroyed (§6.5) only when the soil covers it: when the pile rises above the building's roof and soil comes to rest on top of it. Towers and walls never collapse from soil, however deep.

**Spoil sites.** By default the workers choose the spoil site: the nearest place where the pile, at its full size for the job, can never cover one of the player's own buildings. The player can instead click a spoil site. If a pile there could cover one of the player's own buildings, a warning shows which ones; the player must confirm the warning to use that site.

Consequence: a player never buries its own buildings by accident. A player can bury enemy buildings deliberately, by piling soil next to them until it covers them, which takes a pile taller than the building and wide enough to reach it.

Consequence: heaps beside a tunnel mouth show anyone who sees them that a tunnel exists. To hide a tunnel, a player assigns a spoil site away from it and pays the extra carrying time.

**Refilling.** Any cell that can be excavated can be filled. Backfilling a tunnel or an undermined foundation restores the ground there (§6.5).

## 6.4 Spoil and terrain interaction

Spoil changes the surface environment.

It can:

- Raise terrain.
- Block or redirect watercourses.
- Obstruct movement.
- Create elevated positions.
- Cover channel entrances.
- Alter building placement options.
- Provide fill for construction platforms.

Consequence: extensive digging changes the surface for both players, as an opportunity and as an obstacle.

**Ramps onto walls.** Soil piled against a wall up to the wall's height is a ramp. Units walk up it at hill speed (§10.5) and step onto the wall top, as from a tower (§5.1). The ramp's slope follows the pile rule of §6.3, so a ramp to a wall of height \(H\) reaches \(H\) cells out from the wall.

Consequence: a ramp is another way across a wall, beside gates, ladders (§5.6), breaches (§5.7), gliders (§13.5), and spy phasing (§12.2). It is slow, because every cube must be carried to the wall, and anyone who sees the pile growing knows where the attack will come. No wall is too tall for it, it needs no siege brute, and it lasts until the defender digs it away.

## 6.5 Undermining

Excavation beneath or near a building removes structural support.

**Collapse by undermining.** Ground removed under a structure leaves a cavity: open space beneath its footprint, roofed by the ground still left between the cavity and the structure's foundation. A structure collapses under its own weight when the cavity under it is wide enough and its roof thin enough. The span that a roof can carry is larger for a thicker roof and smaller for a heavier structure. The exact limit, as a function of roof thickness in levels and structure weight, is open (§21).

**Collapse by explosives.** A spy charge set beneath a structure (§12.4) blows out a cube of ground, which counts as cavity under the same rule. A charge large enough to open a cavity past the limit brings the structure down at once.

Consequence: an attacker undermines either slowly, by digging a wide chamber close under the foundation, or at once, with a spy charge in a tunnel beneath it. A defender extends walls and foundations deep (§5.3), so that a tunnel must go deeper and further to get beneath them, and watches for tunnels.

Buildings move through structural states:

1. Stable.
2. Compromised.
3. Critical.
4. Collapsing.
5. Destroyed.

Undermining can cause towers, walls, and other buildings to collapse without direct attacks on their visible structure.

Countermeasures are deeper foundations, underground walls (§5.3), repairs, backfilling (§6.3), and counter-excavation to intercept the enemy's tunnel.

## 6.6 Underground buildings

After the subterranean building research (§11.3), a player can build ordinary buildings in excavated space. The space must be open and its floor flat (§3.3), and the building must fit under the ceiling.

A flooded underground building loses 20% of its maximum hit points once per flooding and stops working. It works again only after the water is drained (§7.9) and the building repaired.

Consequence: underground buildings are hidden from the surface (§10.6) and safe from surface attack, but one breach of water into their tunnels disables all of them at once.

---

# 7. WATERCOURSES, CHANNELS, AND FLOODING

## 7.1 Gravity-driven water

Water follows ordinary gravitational principles.

Map water sources are streams, springs, ponds, and reservoirs.

Players can construct, deepen, redirect, connect, and block water channels.

Water can flow across the surface and through connected underground spaces.

The relevant physical principle is hydraulic head:

\[
H=z+\frac{p}{\rho g}
\]

where:

- \(z\) is elevation.
- \(p\) is pressure.
- \(\rho\) is water density.
- \(g\) is gravitational acceleration.

Water flows from higher hydraulic head toward lower hydraulic head.

The simulation is discrete: water moves between neighbouring cells toward lower hydraulic head, collects in depressions, and fills connected underground spaces. The exact cell-to-cell flow rule is open (§21) and is chosen by measured speed in Phase 4 (§20).

Water must have finite volume. Diverting water into one channel reduces the amount available elsewhere.

**Renewal.** Springs and streams add water at a fixed inflow per second that the map sets. Ponds and reservoirs hold only the water that flows into them. Whether a map's water is scarce or abundant is a map trait chosen by the map's designer.

## 7.2 Channel construction and control

Players can create channels to transport water and improve logistics.

Channels can connect water sources to:

- Farms.
- Production facilities.
- Settlements.
- Reservoirs.
- Other channels.
- Underground spaces.

Players can redirect or block channels through earthworks and channel construction.

Every channel, reservoir, and sluice is part of the terrain and follows the same physical rules as the rest of it.

## 7.3 Water transport advantage

A filled water channel doubles movement speed:

\[
v_{\mathrm{water}}=2v_{\mathrm{land}}
\]

Carrying capacity is unchanged. Units and workers float in a filled channel and move along it at that speed. There are no boats or other vessels, so no unit is ever loaded into anything.

Consequence: a channel is a fast route for armies as well as goods, and the enemy can use it the same way (§7.4).

## 7.4 Enemy use of channels

Channels are not automatically exclusive to the player who constructed them.

An opponent can use a functioning water channel.

Consequence: a channel network a player builds for its own logistics also carries the enemy.

A player controls channels only by physical means: blocking them with spoil, redirecting them, draining them, or closing sluice gates (§7.8).

## 7.5 Draining channels and mud

An enemy can drain a water channel.

After draining, the channel becomes temporarily muddy.

Movement speed in the muddy channel is:

\[
v_{\mathrm{mud}}=0.5v_{\mathrm{land}}
\]

This makes a drained channel temporarily worse than ordinary land for movement.

**Drying.** Mud dries from the banks inward over 90 s. Each mud cell dries at a time proportional to its distance from the nearer bank, so the cells beside the banks dry first and the centre line dries last, 90 s after draining. A worker dries a mud cell at once by laying spoil on it.

Consequence: a drained channel becomes passable along its edges first. A defender who needs a crossing sooner lays spoil across it.

Channel states:

| State | Movement and transport |
|---|---|
| Filled with water | 2× movement speed; units float |
| Drained and muddy | ½ normal land movement speed |
| Dry and recovered | Normal land movement, subject to channel geometry |

## 7.6 Flooding tunnels

Water channels can connect to tunnel networks.

Players can divert water into enemy tunnels and flood:

- Tunnels.
- Underground production facilities.
- Underground resource deposits.
- Underground defensive structures.
- Underground infiltration routes.

A flooded cell is passable only by swimming.

**Underground buildings** that flood lose 20% of their maximum hit points and stop working until drained and repaired (§6.6).

**Units caught by flooding.** A unit in an underground cell that fills with water takes no damage for 7 s. After that it loses 10 hit points per second until it reaches a cell with air: an unflooded underground cell or the surface. A flooded unit stops its current order and swims by the shortest route to the nearest cell with air; the player cannot override this. Swimming speed is open (§21).

The loss is a fixed 10 hit points per second, not a share of the unit's hit points. With soldiers of 100 hit points, a single soldier dies 17 s after the water reaches it, and a 6-soldier unit lasts 67 s.

Consequence: flooding kills small units and workers far from an exit, while large units usually survive to reach air. A player who floods a tunnel wins most by trapping units deep inside a long tunnel with few exits.

Countermeasures are pumps (§7.9), sluice gates (§7.8), underground walls (§5.3), and drainage channels dug to lower ground.

## 7.7 Earthworks and water interaction

Earthworks and water must share the same terrain model.

Examples:

- Spoil deposited into a channel can block it.
- Digging beneath a stream can connect it to a tunnel.
- Raising ground can redirect surface drainage.
- Excavating a depression can create a reservoir.
- Building a berm can protect a base from flooding.
- Draining a channel can create a muddy movement obstacle.
- Redirecting water can improve or damage transportation networks.

Earthworks and water channeling can therefore have major economic and military effects.

## 7.8 Sluice gates

A sluice gate is a building on a channel cell that opens or closes water flow through that cell. The owner changes channel routing with one action instead of earthwork (§7.2).

- An open sluice passes water the way an opening under a head difference does in nature, by the orifice equation:

\[
Q=C_d\,A\sqrt{2g\,\Delta h}
\]

  where \(Q\) is the flow rate, \(A\) is the open area of the sluice, \(\Delta h\) is the difference between the upstream and downstream water levels, \(g\) is gravitational acceleration, and \(C_d\approx0.6\) is the discharge coefficient of a sharp-edged opening. Flow slows as the two levels approach each other and stops when they are equal.
- A closed sluice stops flow through its cell and holds water on its upstream side. Held water remains part of the finite volume (§7.1), so closing a gate moves water without creating or removing it.
- **Placement.** A sluice spans a channel between two bank cells, like a dam. The two bank cells must be at the same elevation. The channel bed between them may slope.
- **Operation.** The owner opens and closes a sluice. An enemy spy that stands at it inside the owner's zone of control (§5.8) and has not been detected can also open or close it (§12.2). Any other enemy can only destroy it. Spies do not convert sluice gates: a sluice produces nothing, and operating it undetected already gives a spy full control of it.
- A sluice is a structure with a structural state (§6.5) and can be destroyed. Its hit points are open (§21). Undermining can collapse it. Destroying a closed sluice releases the held water at once. The released water flows along hydraulic head toward the lowest connected cells (§7.6), which is often the tunnel that undermined it.
- Gate state (open or closed, held volume) is world state and is recorded for rewind with the other channel states (§15.2).

Consequence: the owner can send water to farms or production sites, or divert it away from enemy tunnels, in one action. A closed gate turns the upstream water into a flood threat that an enemy triggers by destroying the gate, or a spy triggers by opening it, so the gate's protection and spy detection near it become defensive priorities.

## 7.9 Pumps

A pump is a building that lifts water from its cell to any higher level. Its flow rate is open (§21). A pump is a structure and can be destroyed, which stops the lift.

Consequence: water can reach high ground and be lifted out of flooded tunnels, and every pump that does so is a target.

---

# 8. RESOURCE ECONOMY AND SUSTAINABILITY

## 8.1 Resource categories

Ordinary resources:

- Food.
- Timber.
- Stone.
- Metal.

Special resources:

- Time Crystals.
- Explosives, supplied as part of spy production rather than a general resource inventory.

**Wild sources.** Players start with no resource stock. Workers gather from wild sources on the map, with no building and no research, and carry what they gather to a city center (§5.8):

| Wild source | Resource |
|---|---|
| Foraging | Food |
| Wild forest | Timber |
| Stone outcroppings | Stone |
| Metal outcroppings | Metal |
| Time crystal outcroppings | Time crystals |

Wild sources pay for a player's first research at the city center (§11.3).

**Resource buildings and storage.** Each ordinary resource has one building that extracts it, processes it, and stores it. There are no separate processing or storage buildings. Every resource building has a storage maximum, and a player's storage for a resource is the sum of the maxima of the buildings that hold it.

| Resource | Building | Section |
|---|---|---|
| Food | Granary | §8.3 |
| Metal | Mine, which also smelts | §8.6 |
| Stone | Quarry, which also cuts and dresses | §8.5 |
| Timber | Lumber mill, which also cuts and stores | §8.4 |

City centers also store every resource, but only a bare minimum of each, enough to start a settlement before it has resource buildings.

**Drop-off.** A worker carries what it gathers to the nearest building that stores that resource: a city center or one of the resource's own buildings. Time crystals go to the time tower; only a player with no time tower drops crystals at a city center (§15.7). If that building is full, the worker goes on to the next nearest, and so on.

**Managed production is researched.** Farming, tree planting, and the other managed ways of producing resources are research items that unlock their capabilities and buildings (§11.3). Until a player researches them, the player depends on wild sources.

## 8.2 Agriculture

Farms produce food. Each farm cell has a fertility \(F\), which is 1 on fresh land. A farm's yield is

\[
Y=Y_{\max}\,m\,F
\]

where \(Y_{\max}\) is the yield of a standard farm on fresh land and \(m\) is the method's yield factor. The player chooses one of three methods for each farm:

| Method | Yield factor \(m\) | Fertility over \(t\) minutes |
|---|---|---|
| Standard | 1 | \(F_0e^{-0.01t}\): falls 1% per minute |
| Intensive | 2 | \(F_0e^{-0.02t}\): falls 2% per minute |
| Permaculture | 0.6, with yield capped at \(2Y_{\max}\) | \(F_0e^{+0.02t}\): rises 2% per minute |

\(F_0\) is the fertility when the method starts. All three methods change fertility by a fixed percentage per minute, so fertility follows an exponential curve.

**Fresh land, compared.** Yields as a multiple of a standard farm on fresh land:

| Minutes | Standard | Intensive | Permaculture |
|---|---|---|---|
| 0 | 1.00 | 2.00 | 0.60 |
| 17 | 0.84 | 1.42 | 0.84 |
| 30 | 0.74 | 1.10 | 1.09 |
| 60 | 0.55 | 0.60 | 2.00 (cap) |
| 69 | 0.50 | 0.50 | 2.00 |

- Permaculture overtakes a standard farm at 17 minutes, is well above it at 30 minutes, and at 60 minutes reaches the yield of an intensive farm on fresh land. It then stays at that cap.
- Intensive farming yields more than standard farming for the first 69 minutes.
- Land is barren when its fertility falls to 0.1. Intensive farming makes fresh land barren after 115 minutes, standard farming after 230 minutes.

**No natural recovery.** Land does not recover fertility on its own. An unfarmed cell keeps the fertility it was left at until permaculture restores it. Depleted land also slows trees planted on it by the same factor \(F\) that scales a farm's yield (§8.4).

**Restoring land.** Permaculture restores depleted land. Its fertility rises 2% per minute from whatever level it was depleted to, barren land from 0.1. Until fertility has risen enough, the yield stays at permaculture's lower factor of 0.6: land depleted to 0.2 yields 0.12 at first and reaches the cap after 141 minutes.

**Timber bonus.** A permaculture farm also yields a small amount of timber every 15 minutes. The amount is open (§21).

Consequence: intensive farming suits a short match or a rush, standard farming a middle course, and permaculture a long match. Permaculture costs early food for later abundance and is the only way to bring depleted land back.

## 8.3 Granaries

The granary is the food building: farms are worked from it, and it stores food up to its storage maximum (§8.1). Agricultural research happens at the university; each granary adds a parallel slot for it (§11.3). Agricultural items beyond the three farming methods are open (§21). The three farming methods remain distinct strategic choices; no research makes one replace another.

## 8.4 Timber and forestry

Timber is renewable through planting. The lumber mill cuts and stores timber, up to its storage maximum (§8.1).

**Planting.** Workers assigned to a lumber mill plant trees on the empty cells nearest the mill and work outward from it.

**Growth.** Tree growth is slow and follows real plantations, with one game minute standing for one year. The timber on a cell follows the Chapman–Richards curve, a standard forestry growth model:

\[
B(t)=B_{\max}\left(1-e^{-k\,t}\right)^3,\qquad k=\frac{G\,F}{30}\ \text{per minute}
\]

where \(t\) is the minutes since planting, \(B_{\max}\) is the most timber one cell can hold (open, §21), \(G\) is the player's growth multiplier from forestry research, 1 with none, and \(F\) is the cell's fertility (§8.2), 1 on fresh land and wild forest. A cell can be cut once \(k\,t\geq1\), so the harvest age is

\[
t_h=\frac{30}{G\,F}\ \text{minutes}
\]

With \(G=1\):

| Minutes since planting | Timber, share of \(B_{\max}\) |
|---|---|
| 30 | 25%: harvestable from here |
| 33 | 30%: growth is fastest |
| 57 | 62%: most timber per minute of growth |
| 60 | 65% |
| 100 | 90% |

Trees planted on depleted farmland grow more slowly. The cell's fertility \(F\) multiplies the growth rate exactly as it multiplies a farm's yield, so with \(G=1\) the harvest age is 30 minutes on fresh land, 60 minutes at \(F=0.5\), and 300 minutes on barren land (\(F=0.1\)). Growing trees do not change \(F\).

**Slash and burn.** Forest restores land only when it is burned instead of cut. Slash and burn is a forestry research item (§11.3). With it, a player can burn any forest cell that has reached its harvest age, including wild forest. Burning yields no timber. The ash raises the cell's fertility in proportion to the timber burned, scaled so that a forest burned exactly at harvest age gives fresh land:

\[
F_{\mathrm{burn}}=\frac{B}{B_h},\qquad B_h=B_{\max}(1-e^{-1})^3\approx0.25\,B_{\max}
\]

where \(B\) is the timber on the cell when it burns and \(B_h\) is the timber any cell holds at harvest age. The cell's fertility becomes \(F_{\mathrm{burn}}\), or stays at its old value if that is higher. Cutting the forest for timber leaves fertility unchanged.

| Forest age when burned | Timber, share of \(B_{\max}\) | Fertility after burning |
|---|---|---|
| Harvest age | 25% | 1.0, fresh land |
| 1.5 × harvest age | 47% | 1.9 |
| 2 × harvest age | 65% | 2.6 |
| 3 × harvest age | 86% | 3.4 |
| Wild old forest | about 100% | about 4.0 |

Age is counted in multiples of the harvest age because the curve is the same at every growth rate: a cell on barren land with no research reaches harvest age after 300 minutes and then gives fresh land like any other.

**Farming burned land.** Fertility above 1 falls under farming by the rates of §8.2, so a burned wild forest gives a boost that farming uses up:

| Method on burned wild forest (\(F=4.0\)) | Yield at first | Back to the yield of fresh land | Barren |
|---|---|---|---|
| Standard | 4.0× | after 139 min | after 369 min |
| Intensive | 8.0× | after 69 min (\(F=1\), 2×) | after 184 min |
| Permaculture | 2.0×, the cap, at once | never: fertility keeps rising | never |

Consequence: the starting wild forest is a choice between a large timber stock and a large food boost. Burning it early lets a player start farming at up to four times fresh fertility, and intensive farming then burns through that boost at the highest yield in the game. Replanted forest burned at harvest age only restores land to fresh; letting it grow two or three times longer before burning stores more fertility, at the cost of that time.

Wild forest follows the same curve with \(G=1\), so old wild forest holds close to \(B_{\max}\).

**Real basis.** The base harvest age of 30 years matches the usual rotation of radiata pine plantations in southern Australia [1]. Fully intensive eucalyptus plantations in Brazil are cut after about 8 to 10 years [2], which the research below approaches when all of it is combined.

**Forestry research.** Each item multiplies \(G\). A larger \(G\) shortens the harvest age and speeds growth along the whole curve; \(B_{\max}\) is unchanged.

| Research | Multiplies \(G\) by | Real basis |
|---|---|---|
| Fertilization | 1.39 | Unfertilized Brazilian eucalyptus stands grew about 28% less than stands under operational fertilization, 33 versus 46 m³/ha/yr [3] |
| Irrigation | 1.3 | Irrigation raised growth by about 30% across eight Brazilian sites [3] |
| Improved trees: orchard seed | 1.2 | Improved seed gives 10–30% more volume than unimproved stock [4] |
| Improved trees: clones (replaces orchard seed) | 1.4 | Clonal and full-sib deployment adds a further 10–40% [5] |

Irrigation acts only on cells beside channel water (§7.2), so it links forestry to water engineering.

| Research held | \(G\) | Harvest age |
|---|---|---|
| None | 1 | 30 min |
| Fertilization | 1.39 | 21.6 min |
| Fertilization, irrigation | 1.81 | 16.6 min |
| Fertilization, irrigation, orchard seed | 2.17 | 13.8 min |
| Fertilization, irrigation, clones | 2.53 | 11.9 min |

Consequence: cutting at the harvest age gives timber soonest, and cutting at about 1.9 times it gives the most timber per minute of growth. Research shortens both. Wild forest is a large stock that planting replaces only slowly until forestry research is in place.

Sources:
[1] FAO, Australian plantation rotations: https://www.fao.org/4/ac121e/ac121e03.htm
[2] FAO, eucalypt rotations by country: https://www.fao.org/4/x8423e/X8423E08.htm
[3] Stape et al. 2010, The Brazil Eucalyptus Potential Productivity Project: https://www.fs.usda.gov/rm/pubs_other/rmrs_2010_stape_j001.pdf
[4] Deployment of genetically improved loblolly pine, Journal of Forestry 2003: https://htmlscript.auburn.edu/ws-test-subdomain/nurserycoop/membersonly/meetings/ShortCourse/2015/13-Forest%20Genetics/Deployment%20of%20Genetically%20Improved%20-%20J.For.%202003.pdf
[5] Loblolly pine genetic gain studies, USDA Forest Service: https://research.fs.usda.gov/download/treesearch/62931.pdf
[6] McKeand, success of tree breeding in the southern US: https://bioresources.cnr.ncsu.edu/BioRes_10/BioRes_10_01_McKeand_Editorial_Success_Tree_Breeding_South_US_6490.pdf

The multipliers come from summaries of these papers, not full readings. A separate single-site Brazilian study found irrigation raised growth by 52%, so the 1.3 irrigation factor is the lower, multi-site figure. The source of the 10–40% clone gain was not confirmed. Recheck all four multipliers against the full papers before final balancing.

## 8.5 Stone and mining

Stone is obtained from finite deposits. The quarry extracts, cuts, dresses, and stores stone, up to its storage maximum (§8.1).

Mines extract metal ore (§8.6). Deposits have finite quantities.

**Deposit size.** Deposits are small at the surface and grow geometrically with depth. A deposit at level \(-d\) holds \(S_0\,2^{d}\), so one at −7 holds 128 times a surface deposit. \(S_0\) and the ratio of 2 per level are provisional. Consequence: deep mining pays, at the cost of excavation, spoil, and flooding risk (§6, §7.6).

Stone can be recovered through recycling, but not without loss.

## 8.6 Metal and smelting

Metal is obtained from ore through processing.

The mine extracts ore, smelts it into metal, and stores the metal, up to its storage maximum (§8.1). Mining and metal research happens at the university; each mine adds a parallel slot for it (§11.3). Mining items are open (§21).

Metal deposits are finite, but metal can be recovered from destroyed or dismantled buildings.

## 8.7 Recycling

Metal and stone can be recycled, but each cycle loses some material. Both recover the same fraction:

\[
M_{n+1}=qM_n,\qquad q=1-\frac1e\approx0.632
\]

Recycling 100 of a material returns 63. Recycling those 63 again returns 40. Each cycle loses the fraction \(1/e\), the same share that any exponential decay in the game loses in one time constant.

**How to recycle.** A worker ordered to a ruin, rubble, a dismantled building, or a scrapped glider mines it like a deposit (§6.2) and carries the recovered material to storage. It recovers the fraction \(q\) of the stone and metal in it.

Recycling never creates an infinite material loop.

## 8.8 Market

A market lets a player trade resources.

**Trade between players.** Two players who each have a market can make trade deals with each other: any exchange of resources both agree to. A deal between players has no slippage; its terms are whatever the two players accept.

**Trade with the nonplayer market.** A market can also trade with a nonplayer market at prices that move with every trade. Each resource \(i\) has a price \(p_i\). Selling a resource lowers its price and buying one raises it, exponentially in the amount traded:

- Selling \(x\) units of resource \(A\) returns a value of \(\dfrac{p_A\left(1-e^{-\lambda x}\right)}{\lambda}\), and its price falls to \(p_A e^{-\lambda x}\).
- Spending that value \(V\) on resource \(B\) buys \(y=\dfrac{1}{\lambda}\ln\!\left(1+\dfrac{\lambda V}{p_B}\right)\) units, and its price rises to \(p_B e^{\lambda y}\).

\(\lambda\) sets how fast prices move; its value is open (§21). Each unit in a trade is priced after the units before it, so a large trade gets a worse average rate than a small one: this is the slippage. Trading timber for metal lowers the price of timber and raises the price of metal for the next trade.

**Shared prices, no drift.** Every player who has a market sees and trades at one shared set of nonplayer prices. Prices change only through trades. They never drift back toward a starting value.

Consequence: the nonplayer market converts a surplus into a shortage at a falling rate, so repeated one-way trades get steadily worse. A resource one player dumps stays cheap for every player until someone buys it back up. Trade between players has no such loss, which rewards making deals.

---

# 9. POPULATION AND WORKERS

## 9.1 Worker population

Workers perform the economic and construction tasks.

Their functions include:

- Gathering resources.
- Transporting resources.
- Constructing buildings.
- Repairing structures.
- Excavating tunnels.
- Moving spoil.
- Depositing fill.
- Maintaining infrastructure.
- Supporting agricultural and mining operations.

## 9.2 Housing

City centers house population (§5.8), so a new settlement can grow before it has towers. Lower tower levels house workers and soldiers.

Each tower contributes to the player's population cap according to its height and housing rule.

The top tower position holds one unit, which is housed there (§4.4).

**Population count.** Every soldier and worker counts as one toward the population cap. A combined unit counts as the number of soldiers it is made of, so a 2 Melee · 2 Magic · 2 Ranged unit counts as 6. Merging and splitting never change a player's population. A mutant still counts its soldiers against its maker's cap until it reverts or dies.

**No fixed population cap.** Population is limited only by housing, and housing comes from towers and city centers. Towers, walls, and gates are built of stone (§4.2), and stone is finite: deposits run out (§8.5) and recycling loses 37% each time (§8.7). The stone on the map therefore limits every player's population and the length and height of walls together. A player chooses how to split its stone between towers, which house population, and walls, which enclose territory.

Consequence: a base cannot grow without end. As walls are broken and rebuilt from their rubble, stone is lost, so late in a long match a player can afford less wall than before and its borders draw in. The map's total stone sets the largest possible population, so map generation (§21) sets it too, and the server's performance must be designed for that number.

## 9.3 Population loss and capacity

Destroying a tower reduces population capacity.

Existing workers and soldiers do not die when capacity falls. Recruitment of workers and soldiers stops until population is back under the cap.

---

# 10. MILITARY UNITS AND COMBAT

## 10.1 Three base unit types

The military has three base unit types: Melee, Ranged, and Magic.

Each type defeats one other type and loses to the third, in a cycle:

- Ranged defeats Melee.
- Melee defeats Magic.
- Magic defeats Ranged.

## 10.2 Damage types and resistance

Each base type deals one damage type and resists the damage type of the type it defeats:

| Type | Deals | Resists |
|---|---|---|
| Ranged | Ranged damage | Melee damage |
| Melee | Melee damage | Magic damage |
| Magic | Magic damage | Ranged damage |

Resistance \(r=0.33\) is the fraction of incoming damage of a resisted type that each resisting soldier blocks. Resistance stacks: a unit with \(k\) soldiers that resist a damage type takes

\[
d(1-r)^k
\]

from an attack of damage \(d\) of that type, and full damage \(d\) from a type it does not resist. One Melee soldier takes 67% of magic damage, two take 45%, three take 30%.

The winner of a base matchup wins because it resists the loser's damage. In a one-on-one fight between two single soldiers with equal hit points and damage, the winner keeps fraction \(r\), 33%, of its hit points.

**Range and movement.** A one-soldier unit has an attack range of 5 cells and moves 2 cells per second. Melee soldiers fight with whips that reach as far as the other types' weapons, so all three types share one range. Range grows by 0.4 cells for each soldier beyond the first:

\[
R_{\mathrm{attack}}(n)=4.6+0.4\,n
\]

5 cells for 1 soldier, 5.8 for 3, 7 for 6. Range is a straight-line distance between unit centres, so half cells need no rounding: a target is in range when its centre lies within that distance. Every unit moves at the same speed whatever its size. Going uphill a unit moves at 90% of that speed and going downhill at 110% (§10.5).

**Range head start.** When a smaller unit walks up to a larger one, the larger unit fires first, for the range difference divided by the speed at which the smaller one approaches: 0.2 s per soldier of difference on flat ground. Fights between equal sizes run as the one-on-one exchange described here, and the hit points the winner keeps are the hit points it has after the fight. The step of 0.4 cells is set so that the head start changes none of the 195 fights in which a smaller unit beats a larger one (§10.3). The closest of them are three 5-soldier against 6-soldier fights, such as 3 Magic · 2 Ranged against 2 Magic · 4 Ranged, which the smaller unit wins by 0.217 s. On flat ground any step up to 0.43 cells keeps all 195; at 0.5 cells these three flip, and at 1 cell nine flip. The limit scales with approach speed: a unit approaching uphill (90% speed) keeps them only up to 0.39 cells, and through mud (50%) only up to 0.22, so at 0.4 these three fights can flip when the smaller unit attacks uphill or through mud. This is accepted: an attacker can choose its approach.

**Symmetry.** Every rule treats the three types the same way. Rotating the type names through the cycle (Ranged to Melee, Melee to Magic, Magic to Ranged) maps every fight to another fight with the same winner and the same remaining hit points. Any new rule must keep this property.

**Why \(r=0.33\).** Resistance must stay below \(\frac13\) for every unit of 2 or 3 soldiers to beat every smaller unit. At \(r=\frac13\) each same-type triple ties with the same-type dual of the type that beats it, and above \(\frac13\) the dual wins: two stacked resistances outlast the triple's extra hit points.

## 10.3 Unit merging and hybrids

Friendly units can merge into one stronger combined unit. Merging exchanges unit count for individual power.

**Mixed duals.** Two soldiers of different types merge into one of three hybrids:

| Hybrid | Deals | Resists | Weak to |
|---|---|---|---|
| Melee-ranged | Melee and ranged damage | Magic and melee damage | Ranged damage |
| Melee-magic | Melee and magic damage | Magic and ranged damage | Melee damage |
| Magic-ranged | Magic and ranged damage | Ranged and melee damage | Magic damage |

A mixed dual:

- Has double the hit points of a single soldier.
- Keeps both resistances of the two soldiers it is made from.
- Keeps the attacks of both soldiers, so it deals both damage types.

**Same-type duals.** Two soldiers of the same type merge into Ranged-ranged, Melee-melee, or Magic-magic. A same-type dual has double hit points, two attacks of its type, and its type's resistance twice, stacked. It fights exactly as two single soldiers of that type fighting together, held in one body.

**Matchups.** The cycles that follow from resistance are shown in the diagram below.

![Unit matchup cycles](docs/unit-matchups.svg)

- **Base cycle:** Ranged defeats Melee, Melee defeats Magic, Magic defeats Ranged.
- **Hybrid cycle:** Melee-ranged defeats Melee-magic, Melee-magic defeats Magic-ranged, Magic-ranged defeats Melee-ranged. In each of these fights the winner resists both of the loser's damage types and the loser resists only one of the winner's.
- **Same-type dual cycle:** Ranged-ranged defeats Melee-melee, Melee-melee defeats Magic-magic, Magic-magic defeats Ranged-ranged, following the base cycle.
- **Dual against single:** every dual, mixed or same-type, defeats every single soldier one-on-one. A same-type dual against a single soldier of its counter type is the closest fight. Example: Melee-melee deals \(2d(1-r)\) to a Ranged soldier and takes \(d\), and keeps 63% of its hit points.
- **Counter:** each mixed dual lacks resistance to exactly one damage type. Two soldiers of that type defeat it, either as two singles or as one same-type dual. Ranged counters Melee-ranged, Melee counters Melee-magic, and Magic counters Magic-ranged. Against two soldiers of either other type, the mixed dual still wins.
- **Same-type dual against mixed dual:** a same-type dual defeats only the mixed dual it counters and loses to the other two. Ranged-ranged defeats Melee-ranged and loses to Melee-magic and Magic-ranged.

**Rule for any two units of equal size.** Add up the damage each unit deals per attack round after the opponent's stacked resistance. The unit with the higher total wins, because both have equal hit points. Example: Magic-magic against Melee-ranged. Magic-magic deals two magic attacks, each reduced once by the Melee soldier's resistance: \(2(1-r)=1.34d\). Melee-ranged deals one melee attack in full and one ranged attack reduced twice by Magic-magic's two resistances: \(d+(1-r)^2d=1.45d\). Melee-ranged wins and keeps 8% of its hit points.

**Full matchup list** at \(r=0.33\). Each row lists every unit that the row's unit beats, with the percentage of hit points it keeps after the fight, and every unit it loses to.

| Unit | Beats (hit points the unit keeps) | Loses to |
|---|---|---|
| **Ranged** | Melee (33%) | Magic, every dual, and every triple |
| **Melee** | Magic (33%) | Ranged, every dual, and every triple |
| **Magic** | Ranged (33%) | Melee, every dual, and every triple |
| **Ranged-ranged** | Ranged (75%), Melee (89%), Magic (63%), Melee-melee (55%), Melee-ranged (28%) | Magic-magic, Melee-magic, Magic-ranged, and every triple |
| **Melee-melee** | Ranged (63%), Melee (75%), Magic (89%), Magic-magic (55%), Melee-magic (28%) | Ranged-ranged, Melee-ranged, Magic-ranged, and every triple |
| **Magic-magic** | Ranged (89%), Melee (63%), Magic (75%), Ranged-ranged (55%), Magic-ranged (28%) | Melee-melee, Melee-ranged, Melee-magic, and every triple |
| **Melee-ranged** | Ranged (70%), Melee (83%), Magic (80%), Melee-melee (33%), Magic-magic (8%), Melee-magic (20%) | Ranged-ranged, Magic-ranged, and every triple |
| **Melee-magic** | Ranged (80%), Melee (70%), Magic (83%), Ranged-ranged (8%), Magic-magic (33%), Magic-ranged (20%) | Melee-melee, Melee-ranged, and every triple |
| **Magic-ranged** | Ranged (83%), Melee (80%), Magic (70%), Ranged-ranged (33%), Melee-melee (8%), Melee-ranged (20%) | Magic-magic, Melee-magic, and every triple |

Among the six duals, each mixed dual wins 3 and loses 2, and each same-type dual wins 2 and loses 3. No two different units tie.

A mixed dual defeats the two same-type duals whose damage it resists, and loses to the one whose damage it does not resist. A same-type dual defeats the mixed dual that does not resist its damage type, and the same-type dual it beats in the base cycle.

Consequence: a mixed dual beats more matchups than a same-type dual, and a same-type dual is the merged answer to one specific mixed dual. A player answers an enemy mixed dual with two soldiers of the one damage type it does not resist, as singles or as a same-type dual, or with the mixed dual that defeats it in the hybrid cycle.

**Triples.** Three soldiers merge into one of ten triples:

- Three of one type: Melee-melee-melee, Magic-magic-magic, Ranged-ranged-ranged.
- Two of one type and one of another: Melee-melee-magic, Melee-melee-ranged, Melee-magic-magic, Magic-magic-ranged, Melee-ranged-ranged, Magic-ranged-ranged.
- One of each type: Melee-magic-ranged.

A triple has triple the hit points of a single soldier, keeps the attacks of all three soldiers, and has every resistance its soldiers have, stacked per soldier: Magic-magic-ranged resists ranged damage twice and melee damage once. A triple has height 2 (§5.5), so it cannot pass a height-1 gate.

Every triple beats every single soldier and every dual. Among triples, each triple beats every triple not listed in its Loses to column:

| Triple | Resists | Loses to |
|---|---|---|
| **Magic-magic-magic** | ranged ×3 | Melee-melee-melee, Melee-magic-magic, Melee-melee-magic, Melee-melee-ranged, Melee-magic-ranged |
| **Melee-melee-melee** | magic ×3 | Ranged-ranged-ranged, Magic-ranged-ranged, Melee-melee-ranged, Melee-ranged-ranged, Melee-magic-ranged |
| **Ranged-ranged-ranged** | melee ×3 | Magic-magic-magic, Magic-magic-ranged, Magic-ranged-ranged, Melee-magic-magic, Melee-magic-ranged |
| **Magic-magic-ranged** | melee, ranged ×2 | Magic-magic-magic, Melee-melee-melee, Melee-magic-magic, Melee-melee-magic, Melee-magic-ranged |
| **Magic-ranged-ranged** | melee ×2, ranged | Magic-magic-magic, Magic-magic-ranged, Melee-magic-magic, Melee-melee-magic, Melee-magic-ranged |
| **Melee-magic-magic** | magic, ranged ×2 | Melee-melee-melee, Melee-melee-magic, Melee-melee-ranged, Melee-ranged-ranged, Melee-magic-ranged |
| **Melee-melee-magic** | magic ×2, ranged | Melee-melee-melee, Ranged-ranged-ranged, Melee-melee-ranged, Melee-ranged-ranged, Melee-magic-ranged |
| **Melee-melee-ranged** | magic ×2, melee | Ranged-ranged-ranged, Magic-magic-ranged, Magic-ranged-ranged, Melee-ranged-ranged, Melee-magic-ranged |
| **Melee-ranged-ranged** | magic, melee ×2 | Magic-magic-magic, Ranged-ranged-ranged, Magic-magic-ranged, Magic-ranged-ranged, Melee-magic-ranged |
| **Melee-magic-ranged** | magic, melee, ranged | nothing |

Properties of the triples, at \(r=0.33\):

- **Melee-magic-ranged loses to nothing** of three soldiers or fewer. It resists all three damage types, so every attack against it is reduced, and it deals all three damage types.
- **Every other triple** beats 4 of the other 9 triples and loses to 5, one of which is Melee-magic-ranged. Stacked resistance makes the second and third soldier of a type add a resistance as well as an attack, so no shape of triple is stronger than another.

Consequence: apart from Melee-magic-ranged, the choice of triple is a choice of counter, not of strength. Melee-magic-ranged is the strongest unit of three soldiers or fewer and has no counter at that size by design: it is meant to be powerful. Its limits are its cost of three soldiers in one body, and its height of 2, which needs height-2 gates and tunnels.

**Units of 4 to 6 soldiers.** A controllable unit holds at most 6 soldiers. A merge of more than 6 soldiers makes a mutant (§10.10). Every mix of the three types is allowed: 15 mixes of 4 soldiers, 21 of 5, and 28 of 6, for 83 units in total across all sizes. The same rules apply at every size: hit points and attacks add up, and resistance stacks per soldier. A unit of 4 or 5 soldiers has height 2, and a unit of 6 soldiers has height 3 (§5.5). Large units are written by soldier count, for example 2 Melee · 2 Magic · 2 Ranged.

**Counters can beat larger units.** Up to 3 soldiers, every larger unit beats every smaller unit. From 4 soldiers up, a smaller unit of the right counter type can beat a larger one, because stacked resistance cuts damage faster than extra soldiers add it. Each extra resisting soldier multiplies the damage let through by 0.67, while one extra attacking soldier adds only \(\frac1n\) more damage. Example: 6 Magic against Melee units of each size:

| 6 Magic vs | Magic damage let through | Winner | Winner keeps |
|---|---|---|---|
| 3 Melee | 30% | 6 Magic | 17% |
| 4 Melee | 20% | 4 Melee | 55% |
| 5 Melee | 13.5% | 5 Melee | 81% |

Across all sizes, standing still from the start of the fight, a smaller unit beats a larger one in 195 of the fights between different sizes (all 195 also when it must first walk into range on flat ground, §10.2): 9 at 4 vs 3, 3 at 5 vs 3, 45 at 5 vs 4, 12 at 6 vs 4, and 126 at 6 vs 5. No smaller unit beats a larger unit that is twice its size or more.

Consequence: size alone does not decide a fight between large units. A player facing a large unit of one type answers it with a smaller unit stacked with resistance to that type. A large unit of one type is close to immune to the damage type it resists: 6 Melee take 9% of incoming magic damage.

**Records within each size.** Wins against the other units of the same size:

In this table, "A beats B" refers to the base cycle: Ranged beats Melee, Melee beats Magic, Magic beats Ranged.

| Size | Wins against the other units of the same size |
|---|---|
| 4 (14 opponents) | 8: one soldier of each type plus one extra, or 3 of a type plus 1 of the type that beats it. 7: 2 + 2 of two types. 6: 4 of one type, or 3 of a type plus 1 of the type it beats. |
| 5 (20 opponents) | 13: 2 · 2 · 1 of all three types. 11: 3 of a type plus 2 of the type that beats it. 10: the other mixes. 8: 5 of one type, or 4 of a type plus 1 of the type it beats. |
| 6 (27 opponents) | 27: 2 Melee · 2 Magic · 2 Ranged. 15 to 17: 3 · 2 · 1 of all three types. 11 to 14: the other mixes. 10: 6 of one type. |

- **2 Melee · 2 Magic · 2 Ranged beats every other unit of every size, by design.** It is meant to be the most powerful unit in the game. It plays the role at size 6 that Melee-magic-ranged plays at size 3, which beats every unit of 3 soldiers or fewer but no larger unit.
- **A unit of one type is the weakest of its size**, because it resists only one damage type.

**Fight reference.** `docs/matchups.html` lists every fight between all 83 units of 1 to 6 soldiers, with the hit points the winner keeps. Open it in a browser; GitHub shows only its source. The cards below cover units of 1 to 3 soldiers:

- [Singles](docs/cards-singles.svg)
- [Duals](docs/cards-duals.svg)
- [Triples](docs/cards-triples.svg)

**Costs of merging:**

- Fewer individual units.
- Less territorial coverage.
- Fewer towers can be garrisoned.
- Reduced ability to flank or occupy multiple positions.
- Unit height rises by 1 for every 3 soldiers combined. Taller units need taller gates and tunnels (§5.5).

## 10.4 Tower garrisons

One unit of any size holds the top position of each tower and fires its weapon (§4.5). Workers and soldiers are housed in the lower levels (§4.4).

## 10.5 Military movement

Units can travel by land, through tunnels, through water channels where appropriate, and by glider.

Every unit moves 2 cells per second on flat ground, whatever its size, 90% of that going uphill and 110% going downhill.

**Fall damage.** A unit that falls or jumps loses 5% of its maximum hit points for each level it falls. The same rate applies to every fall: from a broken ladder (§5.6), a glider hitting a wall (§13.5), or a jump from a wall top (§5.1). Climbing a wall by ladder counts as going uphill (§5.6).

Movement must account for terrain state.

Ordinary land, muddy channels, flooded tunnels, and water transport have different movement characteristics.

## 10.6 Line of sight and fog of war

Line of sight decides what a player can see of the enemy. An enemy unit or structure appears on a player's map only while it lies within the sight radius of one of the player's units or structures and the straight line between them is not blocked.

**Sight radius.** An observer sees out to

\[
R_{\mathrm{sight}}=R_0+h
\]

map cells, where \(R_0\) is the base sight radius of the observer's type and \(h\) is the observer's elevation in levels above the map's base ground level: terrain height plus the height of the tower level or wall top it stands on. Each level of elevation adds one cell of sight radius.

**Base sight radii.** Workers have \(R_0=5\) and spies 10, twice a worker's. A soldier unit sees 1 cell beyond its attack range (§10.2): \(R_0=5.6+0.4\,n\), 6 for 1 soldier, 6.8 for 3, 8 for 6. Towers see \(6+h\) (§4.3). Buildings that do not fire see 5 cells, as far as the workers who staff them. Building sight follows three rules:

- **Occupied building.** A building with workers or units inside sees as far as its occupant with the longest sight: 5 for a worker, 10 for a spy, range + 1 for a soldier unit. This holds anywhere, inside an enemy base included.
- **Empty building in the zone.** An empty building inside its owner's zone of control (§5.8) sees 5 cells, but only cells inside that zone: it never sees past the player's walls.
- **Empty building outside every zone.** Sees nothing.

Towers follow only their own rule, not the three above: a tower with a unit in its top position sees its full \(6+h\), beyond the walls too (§4.3), and a tower with no unit there sees nothing, in the zone or not, whoever is housed inside. Walls never have sight (§5.1).

**Blocking.** Terrain and structures that rise above the straight line between observer and target block sight. A higher observer looks over walls that block a lower one.

**Hidden positions.**

- Units inside a structure, such as workers and troops in a tower's lower levels, are not visible. The enemy sees only the structure. A tower's top unit is visible. A spy inside an enemy structure is the exception (§12.2).
- Units underground are not visible from the surface. An underground observer sees along open tunnel only. An underground cell's material and deposit become known when an open cell beside it is in sight (§18.5).

**Map states.** For each player, every surface cell and every underground cube is in one of three states:

| State | Meaning | What the player sees |
|---|---|---|
| Black | Never seen | Nothing, not even terrain |
| Fog | Seen before, not in sight now | Terrain and structures as they were when last seen; no units |
| Visible | In sight now | Everything |

The map starts black for every player except the cells in sight of the player's starting units and structures.

**Towers fire exactly as far as they see.** A tower's range equals its sight, \(6+h\) (§4.3).

Consequence: height buys sight as well as range, so towers and hills serve as observation posts. Troops inside towers and underground are invisible to the enemy, so a player can hide the size and make-up of an army. Intelligence (§10.7) counts only what a player has seen.

## 10.7 Intelligence

Intelligence technology, researched at the university (§11.3), counts the enemy units a player has seen and recommends a counter army in the combining center interface (§11.2). It has no upgrades: the count stays exact and covers only what the player has seen.

**Counting.**

- Each enemy unit is counted once, the first time it enters the player's sight, under its composition, such as 2 Melee · 1 Ranged. Seeing the same unit again does not add to the count.
- A counted unit leaves the count when the player sees it die, or sees it merge into a larger unit. The larger unit is then counted as a new unit.
- A unit that dies, merges, or is converted out of the player's sight stays in the count.
- Only enemy soldiers are counted. Workers, and spies disguised as workers (§12.2), are not.
- Before the player researches intelligence, only the player's spies record what they see. When the research finishes, everything the spies recorded enters the count. From then on, every unit, building, and tower of the player reports what it sees to the count, spies included (§12.2).
- Each count entry shows how long ago a unit of that composition was last seen.

**Recommendation.** For each counted enemy unit, the recommendation picks the unit with the fewest soldiers that beats it in the fight model of §10.2, with ties broken by the most hit points kept. No unit beats 2 Melee · 2 Magic · 2 Ranged, and one of its own kind only ties it, so the recommendation answers it with two of its own kind. The interface lists the recommended units and their numbers, the total Melee, Magic, and Ranged soldiers they need, and which counted enemy units each one answers.

Example. The count holds 4 × 3 Ranged, 2 × 1 Melee · 1 Magic · 1 Ranged, and 1 × 2 Melee · 2 Magic · 2 Ranged. The recommendation is:

| Counted enemy unit | Recommended answer | Hit points kept |
|---|---|---|
| 3 Ranged × 4 | 3 Magic × 4 | 70% |
| 1 Melee · 1 Magic · 1 Ranged × 2 | 2 Melee · 1 Magic · 1 Ranged × 2 | 50% |
| 2 Melee · 2 Magic · 2 Ranged × 1 | 2 Melee · 2 Magic · 2 Ranged × 2 | — |

Soldiers needed: 8 Melee, 18 Magic, and 6 Ranged.

The recommendation uses one-on-one fight results. It does not account for terrain, towers, or units fighting together.

Consequence: the recommendation is only as correct as the player's sight. A defender who keeps troops in towers or underground shows a smaller or different army and leads the attacker's intelligence to recommend the wrong counter. A player improves the count with scouting, high observers, and spies.

## 10.8 Field merging and splitting

A player can select a group of units anywhere on the map and regroup its soldiers into new units, by merging units, splitting them, or both.

**Rules.**

- The combining center forges a unit in 10 s per soldier in it: a dual in 20 s, a triple in 30 s, a 6-soldier unit in 60 s (§11.2).
- Merging takes twice as long as the combining center takes to forge the same new unit from fresh soldiers.
- A unit can be split into any smaller units made of its soldiers. Splitting takes half as long as merging the same unit in the field, which equals the time the combining center takes to forge it. A 6-soldier unit takes 120 s to merge in the field and 60 s to split.
- Units that are merging or splitting cannot move or attack. Enemies can attack them.
- Field regrouping cannot make a siege brute, a unit that holds at least one Melee, one Magic, and one Ranged soldier. Siege brutes are forged only at the combining center, with timber (§5.6, §11.2). Splitting a brute can keep each complete Melee-Magic-Ranged set in it as a brute, because the larger brute's timber already pays for them: a 2 Melee · 2 Magic · 2 Ranged brute can split into two 1 Melee · 1 Magic · 1 Ranged brutes, and a 2 Melee · 1 Magic · 1 Ranged brute into one 1 · 1 · 1 brute and a Melee soldier.

**Merge interface.** When a group is selected, the interface lists every way to regroup its soldiers into new units of at most 6 soldiers that are not siege brutes, plus, for a selected brute, its splits that keep brutes. Intelligence (§10.7) ranks the list. The best grouping is the one whose new units, each paired with a different counted enemy unit, beat the most counted enemy units. Ties go to the grouping that keeps the most hit points in those fights. The player either auto-merges, which applies the best grouping, or picks any grouping from the list. With an empty intelligence count, the list is not ranked.

Example. The selected group is 2 Melee and 8 Magic single soldiers. The count holds 2 × 3 Ranged and 1 × 1 Melee · 1 Magic · 1 Ranged. The 161 allowed groupings include:

| Rank | Grouping | Counted enemy units beaten |
|---|---|---|
| 1 | 3 Magic, 3 Magic, 2 Melee · 2 Magic | 3 of 3 |
| 2 | 3 Magic, 1 Melee · 3 Magic, 1 Melee · 2 Magic | 3 of 3, fewer hit points kept |
| — | 1 Melee · 4 Magic, 1 Melee · 4 Magic | 2 of 3 |

Without siege brutes, the best field answer to 1 Melee · 1 Magic · 1 Ranged is 2 Melee · 2 Magic, which keeps 47% of its hit points. No field-merged unit beats 2 Melee · 2 Magic · 2 Ranged.

Consequence: field merging lets an army reshape itself against what intelligence has seen, but the army stands unable to fight for twice the forging time, so merging in contact with the enemy is dangerous. Answers that need a siege brute must come from the combining center.

## 10.9 Healing

Damage to units stays until healed. Two things heal units:

- **Hospital.** A building that heals units inside it.
- **Spy as field medic.** A spy can heal units in the field (§12.6).

**Healing time.** A unit heals from any damage to full hit points in 90% of the time it takes to produce a new unit of the same composition, so healing is 10% faster than replacing. A hospital heals every unit inside it at once, up to its capacity, which is open (§21). A field medic heals one unit at a time.

## 10.10 Mutants

A merge of more than 6 soldiers, in the field or at the combining center, makes a mutant instead of a unit. The maker loses all control of it, and it turns against its maker.

**Path.**

1. The mutant walks in a straight line to the maker's nearest city center, destroys it, and eats the crystals stored there, up to the number it needs (below). It then walks to the next nearest city center, until the maker has none left.
2. It then walks to the maker's time tower (§15.7), its prime target, destroys it, and eats the time crystals stored there, up to the number it needs.
3. If the time tower held fewer crystals than it needs, the mutant eats them all and goes on destroying the maker's remaining structures, nearest first, until it has eaten the rest or is killed. If the maker later stores crystals in a rebuilt time tower, the mutant goes there, destroys the tower, and eats them.
4. If the maker has no time tower at all, the mutant instead walks to the nearest enemy time tower, destroys it, and eats the crystals stored there.
5. Once it has eaten the number it needs, it reverts into the units it was merged from, at full hit points, and they rejoin the maker.

**Crystals needed.** A mutant needs one crystal for each second between its making and its arrival at the time tower it targets. Crystals it eats at city centers on the way count toward that number. At a city center, the number is the seconds since its making plus the seconds it would still take to walk on to the time tower along its path, at its speed; if it has eaten that many, it reverts there. One crystal also buys one second of rewind (§15.4). A mutant made far from its target, or slowed on the way, needs more crystals, so it is more likely to empty the tower and go on destroying.

**Movement.** No terrain stops a mutant. It walks over ground, swims through water, and climbs cliffs and walls, at 50% of normal walking speed on every terrain.

**Strength.**

- Its attacks are the attacks of all its soldiers under the fight model of §10.2, as for any unit: a 3 Melee · 3 Magic · 3 Ranged mutant deals 3 attacks of each damage type.
- Its look is described in §18.2. Its resistances are the stacked resistances of all its soldiers (§10.2). On top of them it takes only 25% of all damage, from units and towers alike. This replaces the 10% tower protection of siege brutes.
- Killing a mutant kills all its soldiers; nothing reverts.

With soldiers of 100 hit points dealing 10 damage per second:

| Mutant | One-on-one | 2 Melee · 2 Magic · 2 Ranged units needed to kill it together |
|---|---|---|
| 7 Melee | Loses to 6 Ranged | 3 |
| 3 Melee · 2 Magic · 2 Ranged | Beats every unit | 4 |
| 3 Melee · 3 Magic · 3 Ranged | Beats every unit | 5 |

A mutant of mixed types beats every unit one-on-one and takes several of the strongest units to kill. A mutant of one type still loses to a 6-soldier unit of its counter type.

**Destruction.** The mutant kills every unit and smashes every structure in its path, of any player, except enemy city centers and enemy time towers, which it walks around unless an enemy time tower is its target. It hits every structure that stands in its path. Each mutant hit removes 1/3 of a structure's maximum hit points, and hits add up, so three hits destroy any building, wall, or tower. A wall segment a mutant destroys leaves a breach that every unit passes at normal speed (§5.7). Against units, a mutant fights by the rules of §10.2 with the hit points and attacks of all its soldiers.

Consequence: a mutant destroys its maker's city centers and time tower and eats the maker's crystals. That leaves the maker with no zone of control (§5.8) and open to defeat unless the maker kills the mutant first or rebuilds. A mutant made where its straight path home crosses enemy territory smashes enemy walls, towers, and buildings on the way, at that cost to its maker. A maker with an empty time tower loses every structure the mutant reaches until the maker kills it or stores new crystals for it to eat.

**Rewind.** Crystals a mutant eats return only if the game is rewound to a time before the mutant was made (§15.3).

---

# 11. PRODUCTION BUILDINGS AND THE COMBINING CENTER

## 11.1 Production buildings

Each base unit type has its own production building.

The production architecture includes:

1. Melee production building.
2. Ranged production building.
3. Magic production building.
4. Combining center.
5. University.

Each base production building produces its associated unit type. A base production building is a barracks. A barracks is shaped as its type's symbol in its type's colour (§18.2): the Melee barracks a yellow diamond building, the Magic barracks a magenta circular building, the Ranged barracks a cyan triangular building. A barracks can connect to a face of the combining center through a tube, a physical passage that carries its units into the center (§11.2).

## 11.2 Combining center

The combining center produces combined units.

The combining center is a black hexagon, matching the symbol of 2 Melee · 2 Magic · 2 Ranged (§18.2). Each of its six faces connects by a tube to one barracks (§11.1). The center has slots for two barracks of each type: two Melee, two Ranged, and two Magic. Any face takes any type. A full center therefore connects six barracks in the proportions of 2 · 2 · 2.

**Feeding.** Connected barracks produce their units and feed them through their tubes into the combining center. The center also makes combined units from units that walk in from the field or arrive from any other source. Unconnected barracks still produce their base units into the field. Every barracks produces at the same default rate, so two barracks of one type produce twice as many units per unit of time.

**Forging time.** The center forges a combined unit in 10 s per soldier in it: 20 s for a dual, 60 s for a 6-soldier unit. Field merging takes twice as long and splitting as long (§10.8).

**Types it can combine.** The center combines only the soldiers it has received, from its barracks or from any other source. A center with Melee and Ranged barracks but no Magic barracks can still make units that hold Magic soldiers once Magic units walk in, but not before. A siege brute needs the center to have received at least one soldier of each type.

**Stacking.** The university stacks on top of the combining center (§11.3). Undermining the combining center (§6.5) destroys the whole stack: center and university.

This creates a spatial investment and defensive trade-off.

Siege brutes, units holding at least one soldier of each type, are forged only here, and they cost timber on top of food (§5.6). The combining center interface shows the intelligence recommendation (§10.7). A merge of more than 6 soldiers here also makes a mutant (§10.10).

## 11.3 University

The university is the only research building. It is not a separate building: it stacks on top of the combining center (§11.2). There are no research wings.

**Building research.** Every building type except the city center must be researched at the university before a player can build it. The tech tree therefore holds one research item for each building type: tower, wall, gate, each barracks, combining center, granary, mine, quarry, lumber mill, sluice gate, pump, hospital, market, time tower, and any later building. A separate item, subterranean building, allows ordinary buildings in excavated space (§6.6).

**Production research.** Besides building types, the tree holds the managed-production items of §8: the three farming methods (§8.2), and the forestry items fertilization, irrigation, orchard seed, clones, and slash and burn (§8.4). Each lumber mill a player owns adds one parallel slot for forestry research, by the parallel research rule below.

**City centers research first.** Until a player builds a first university, the player's city centers carry out the early research. A new player researches the combining center at a city center, builds it, and puts the university on top. From then on all research happens in a university. A player whose university is destroyed cannot research at all until it builds another one, on a combining center.

**One tech tree.** Every research item, of every kind, is in the university's tech tree window.

**Parallel research.** Each resource building a player owns lets the university research one item related to that building's resource at the same time. A player with 3 mines can research 3 metal items at once, and with 2 granaries 2 food items. Research not related to a resource building runs one item at a time.

Consequence: undermining the combining center, which destroys the university stacked on it (§11.2), stops the player's research until it rebuilds both. Economic expansion also speeds up research in the matching branch.

Research items beyond those listed in this section and in §8, §12, and §13 are open (§21).

---

# 12. SPIES AND ESPIONAGE

## 12.1 Spy population cap

The maximum spy population is three. Spies are trained at the university.

Spies are specialized infiltration units rather than ordinary frontline combat units.

**Combo spies.** Two or three spies can combine into one combo spy. To every other player, a combo spy looks like one ordinary worker. A combo of \(n\) spies converts units and buildings \(e^{\,n-1}\) times as fast as one spy (§12.3, §12.5) and works \(n+1\) times as fast as a worker (§12.2):

| Spies | Conversion speed | Work rate under disguise |
|---|---|---|
| 1 | 1× | 2× a worker |
| 2 | \(e\approx2.7\)× | 3× |
| 3 | \(e^2\approx7.4\)× | 4× |

A combo spy counts as its number of spies toward the cap of three.

## 12.2 Disguise

The enemy sees a spy as one of the enemy's own workers. A spy can therefore enter enemy territory and stay in the enemy base without being detected.

**Detection mode.** A spy set to detection mode inspects people one by one and recognises any spy it inspects. It walks up to each person in turn, either along the shortest route that visits them all or under the player's manual control. Spies are the only units that can recognise spies.

**Automatic detection.** A spy also recognises, without inspecting, any spy that comes within one cell of it.

**Active spies are visible to spies.** A spy sees every enemy spy within its sight that is converting a unit or a building. A spy that is not converting is recognised only by inspection or within one cell.

**Spy against spy.** A spy that attacks another spy has a strong advantage inside its own player's zone of control (§5.8), an even match outside every zone, and a disadvantage inside the other spy's zone. Provisionally, a spy deals double damage to spies in its own zone and half damage to spies in the enemy's zone.

**Cloaking and phasing.** A spy can cloak, becoming invisible, and phase through walls and other solids. Both spend time crystals while in use:

- **Cloaking** costs 1 crystal per second.
- **Phasing** costs 1 crystal for the first second inside a solid, 2 for the second, 3 for the third, and so on: \(t(t+1)/2\) crystals for \(t\) seconds. The cost is counted separately for each solid the spy passes through and for each spy.

**Crystal link.** Cloaking, phasing, and stasis bombs (§12.4) are each researched. A spy draws the crystals for them from its player's time tower (§15.7), through crystal it carries:

- Once an ability is researched, each new spy costs one time crystal on top of its other resources for each researched ability, and holds those crystals.
- The abilities are researched in order: cloaking, then phasing, then stasis bombs. A spy holding 1 crystal can cloak, 2 can also phase, and 3 can also set stasis bombs.
- When a spy dies, the crystals it held drop where it died, and any player's workers can scavenge them.
- The held crystals link the spy to the time tower's supply, and every crystal its abilities spend comes from that supply.

A player with no time tower has no supply, so its spies cannot use these abilities.

A cloaked spy is fully invisible to every enemy, including enemy spies: neither automatic detection within one cell nor detection mode finds it. Cloaking is therefore the counter to spy detection, at 1 crystal per second.

**Sight.** A spy has base sight radius 10, twice a worker's 5 (§10.6). The spy's owner sees through the spy at the spy's full sight radius. The enemy, who takes the spy for a worker, sees through it only at a worker's sight radius. Enemy units the spy sees are counted in its owner's intelligence (§10.7).

**Enemy control.** The spy's owner switches enemy control on or off for each spy:

- On: the enemy can select the spy and give it worker orders, and the spy carries them out as a worker would. The spy's owner cannot give it orders.
- Off: the spy's owner controls the spy, and the spy ignores the enemy's orders.

With enemy control on, the spy can stay in the enemy base indefinitely, behaving as an ordinary worker under the enemy's own commands, while its owner watches through it. A worker that ignores orders is a sign of a spy with enemy control off; this is one way to detect spies. Whether there are further ways to detect spies is open (§21).

**Inside structures.** A spy inside any building sees the enemy units inside that building. A spy inside a tower also gives its owner that tower's sight.

**Work under disguise.** A spy that works as a worker in enemy territory gathers twice as fast as a worker, and what it gathers goes to the enemy, as a worker's would. A combo spy works faster still (§12.1). Two researches change this:

- **Sabotage.** The spy works but destroys what it gathers, so nothing reaches the enemy's economy.
- **Black market.** Once researched, what a sabotaging spy gathers builds up as stock that the spy's owner can buy at the nonplayer market price (§8.8) with no slippage. The stock stays available while that spy lives and keeps working in the enemy's zone.

**Sluices.** A spy inside an enemy's zone of control that has not been detected can open and close the enemy's sluice gates (§7.8).

Consequence: a spy's larger sight makes it the best source of intelligence inside an enemy base, where troops hidden from outside observers can be seen and counted. A spy housed in an enemy tower sees its garrison and its view. Until sabotage is researched, a hidden spy pays for its cover by boosting the enemy's economy.

## 12.3 Unit conversion

Spies can convert enemy units.

Conversion requires the spy to stay next to the target and takes time.

A converted unit changes allegiance while retaining its original unit type and combat characteristics.

A combo spy converts faster, by the factor \(e^{\,n-1}\) (§12.1). The base time for one spy is open (§21).

A converted unit stays converted until an enemy spy converts it back.

## 12.4 Explosive sabotage

Each newly produced spy starts with a fixed volume of explosive, \(V_0=7^3=343\) blast cubes. One blast cube is one cube of the world (§3.2). The spy divides it into charges of any size it chooses. The total of all charges a spy ever sets cannot exceed \(V_0\), and the explosive cannot be replenished: a new spy is the only way to get more.

A charge is set in one of three ways:

- **Timed mine:** explodes after a delay the player sets.
- **Proximity mine:** explodes when a unit comes within range.
- **Instant detonation:** explodes at once.

**Stasis bombs.** A spy can also make stasis bombs. A stasis bomb stops time for every unit within its radius for a duration: troops, workers, spies, and mutants alike are held in place. Units held in stasis can still be damaged, so a stasis bomb holds enemies still while other units attack them. It costs 1 time crystal per second per cell of area, drawn from the time tower through the spy's crystal link (§12.2): a stasis covering \(A\) cells for \(T\) seconds costs \(A\,T\) crystals.

**Blast size.** A charge of \(v\) blast cubes destroys a cube of the world \(\sqrt[3]{v}\) cells on a side, centred on the charge. Terrain inside it caves in and becomes spoil (§6.3). Each structure loses the part of it inside the blast, and the structural support rules (§6.5) then decide whether the rest stands. A spy's full 343 cubes clear a block 7 cells wide, 7 deep, and 7 high: enough to bring down the largest structure and cave in a whole area. A charge of 1 cube clears one cell.

A spy can spend its explosive as one large charge or many small ones.

This is especially effective when combined with undermining.

For example, a spy can reduce a tower to critical condition while an underground force removes its supporting terrain. The combined effects can cause collapse.

## 12.5 Building conversion

Spies can temporarily convert an enemy building. The converted building changes allegiance and produces for the converting player.

**Who converts.** One spy can convert a building, or a combo spy of two or three. A combo converts \(e^{\,n-1}\) times as fast as one spy (§12.1): 1×, 2.7×, or 7.4×. The time one spy takes is open (§21).

**Cost and duration.** The converting player chooses at the start how long the building stays converted and pays 1 time crystal per second of it, up front, through the spy's crystal link (§12.2).

**Interrupting.** Killing the converting spy stops the conversion only while it is still in progress. Once the conversion has taken hold, killing spies no longer ends it. The owner can then end it in two ways:

- Convert the building back with the owner's own spies and crystals.
- Destroy the building.

**Production.** The building keeps its production type, rate, and capacity. The converting player pays for what it produces. The building produces with the better of the two players' research for that building type.

**Research capture.** When a building changes hands by conversion, the player who takes it keeps that building type's research level permanently, whenever it is higher than the player's own. If the owner converts the building back while the converter's level is higher, the owner gains the converter's level in the same way.

**After the conversion.** The converting player chooses what the spies do:

- **Stay inside.** The spies stay inside the building and block it from being converted back, unless a conversion by more spies than those inside succeeds. Those spies then die inside. Destroying the building also kills them.
- **Leave.** The spies leave, still disguised and free.

Consequence: conversion is a crystal-for-time trade decided up front. The defender must catch the spy before the conversion takes hold; after that, only counter-conversion or demolition works. Conversion can also steal technology in both directions.

## 12.6 Field medic

A spy can act as a field medic and heal units in the field (§10.9).

---

# 13. GLIDERS AND AERIAL DEPLOYMENT

## 13.1 Core concept

Flying units use hang-glider-style equipment.

A glider must be launched from the top of a tower. Units cannot launch gliders from arbitrary ground locations.

Any controllable unit can be transported by glider: workers, spies, soldiers, combined units, and siege brutes. Mutants cannot, because no player controls them.

Each launched unit requires a glider, which has a resource cost.

Gliders allow players to cross walls, bypass ground defenses, reach distant locations, and deploy units behind enemy fortifications.

## 13.2 Tower height determines flight duration

Glider altitude is an elevation, counted in levels on the same scale as terrain: a tower's top stands at its foundation's terrain elevation plus its height, and so does a wall's top. A glider launches from the top of a tower and first flies one level above that tower's top.

It remains at that altitude for a defined period \(T\).

The duration \(T\) is exactly the time required for a glider to travel from one edge of the map to the opposite edge along the shortest possible path.

After this period, the glider drops one level and continues gliding for another period \(T\).

This sequence repeats until the glider lands or exhausts its available altitude.

Thus, tower height determines the number of altitude segments and total flight time.

A simplified model is:

\[
T_{\mathrm{total}}=N_H T
\]

where:

- \(N_H\) is the number of altitude segments: one for each level from one above the launch tower's top down to one above the ground beneath the glider.
- \(T\) is the edge-to-edge flight duration.

The glider lands when its altitude reaches the ground beneath it. Over flat ground at the tower's foundation elevation, a tower of height \(H\) gives \(H+1\) segments.

## 13.3 Horizontal movement

The horizontal distance covered in each segment is:

\[
D_{\mathrm{segment}}=v_gT
\]

where \(v_g\) is horizontal glider speed.

The initial segment is calibrated so that:

\[
v_gT=D_{\mathrm{map}}
\]

where \(D_{\mathrm{map}}\) is the shortest edge-to-edge map distance: the smaller of the map's width and height (§3.2).

The initial flight segment can therefore cross the map in the absence of obstacles.

Each additional altitude segment provides another interval of horizontal gliding.

## 13.4 Flight trajectory

A simplified altitude function is:

\[
Z(t)=Z_{\mathrm{launch}}+1-
\left\lfloor\frac{t}{T}\right\rfloor
\]

where:

- \(Z(t)\) is glider altitude.
- \(Z_{\mathrm{launch}}\) is the elevation of the launch tower's top.
- \(T\) is the duration of each altitude segment.

The glider descends one level at each segment boundary.

The flight ends when it reaches a valid landing surface or its available altitude is exhausted.

A glider lands on terrain, or on top of a tower, wall, or gate (§13.11). A land command brings it down where it is (§13.9).

## 13.5 Wall clearance

A glider reaching a wall compares its current altitude \(Z\) with the elevation of the wall's top \(E_{\mathrm{wall}}\) (§13.2):

- \(Z>E_{\mathrm{wall}}\): it passes over, or lands on the wall top if ordered (§13.11).
- \(Z=E_{\mathrm{wall}}\): it lands on the wall top.
- \(Z<E_{\mathrm{wall}}\): it hits the wall.

A gate counts as wall at its own height: where a gate is taller than its wall, the gate's top is the elevation the glider must clear at that point. On its first segment a glider flies one level above its launch tower's top, so it clears any wall whose top is no higher than that tower's top on level ground, and every descent lowers the walls it can clear.

This makes tower height strategically important for aerial deployment.

Consequence: a player facing tall walls invests in at least one exceptionally tall launch tower.

**Hitting a wall.** A glider that flies into a wall falls to the ground at the wall's foot. Its unit takes fall damage for each level it falls (§10.5), and the glider is ruined, good only as scrap (§13.6). The player controls the glider, so before reaching the wall the player can instead search along it for a lower crossing, turn back, fly elsewhere, or land.

## 13.6 Glider cost

Every launched unit requires a glider.

**Cost.** A glider costs 25 timber, 25 food, and 25 metal for each soldier in the unit it is built for. A glider for a worker or a spy costs the same as one for a single soldier.

**Building gliders.** Only a tower with a glider launchpad top builds and launches gliders. The launchpad top is built onto the top of a tower. The tower stores at most one glider per level of its height, and holds a launch queue of as many units as it has stored gliders: a tower of height \(H\) stores up to \(H\) gliders and queues up to \(H\) units. A tower cannot fire while it builds a glider (§13.8).

**Reuse and salvage.** A glider that lands safely can fly again, carrying a unit of the size it was built for or smaller, from any launchpad tower. A glider carries one unit of any size; its cost follows the unit's soldier count. A ruined or unwanted glider can be scavenged by any player's worker for the recycling fraction of its resources, \(1-1/e\approx63\%\) (§8.7).

## 13.7 Launch rate and launchpads

Launching itself is quick, about 1 s (provisional), so queued units launch back to back. The limit on launches is the time the tower takes to build each glider, which is open (§21), and the number it can store, one per level of height (§13.6).

This creates an incentive to construct multiple launch towers.

One very tall tower provides greater flight duration and wall clearance, but it does not necessarily provide sufficient launch throughput for a large force.

Multiple launch towers build gliders in parallel, so their launch capacity adds up.

## 13.8 Tower weapon lockout during glider building

A tower cannot fire while it builds a glider. Launching a stored glider does not stop the tower firing.

This creates a direct tactical trade-off:

- Keep the tower firing.
- Stop firing to build gliders for a later launch.

Both players see when a tower is building a glider (§18.7).

## 13.9 Aerial steering

A glider flies in one of four headings, at right angles to each other. Each 90° turn costs one level of altitude. A land command brings the glider down where it is, in a short smooth arc.

Consequence: a glider that turns often lands sooner, so long flights must be planned in straight lines.

## 13.10 Glider interaction with other systems

Gliders use the same world coordinates as towers, walls, terrain, and units.

They interact with:

- Tower height.
- Wall height.
- Terrain elevation.
- Structure collision.
- Unit transport.
- Spy disguise and infiltration.
- Anti-air fire.
- Temporal rewind.

Glider position, altitude, glider building, and flight state are reversible world state (§15.2).

## 13.11 Landing on towers and walls

**Walls.** A glider can land on the top of any wall or gate, friendly or enemy, if it reaches the wall no lower than the wall's top (§13.5). The unit then stands on the wall top and moves and fights by the rules of §5.1. Its glider stays where it landed.

**Towers.** A glider can land on top of any tower, an enemy's included. A unit that lands on an enemy tower chooses one of two actions:

- **Relaunch.** If the tower has a launchpad top (§13.6), the unit launches again from it, and its flight starts over as if launched from that tower (§13.2).
- **Take the tower.** It fights the tower's top unit by the rules of §10. If it wins, it goes inside and controls the tower, its weapon included, until the enemy retakes it.

**Retaking a tower.** The owner sends units into the tower. The fight inside starts 10 s after the first of them enters, so the owner can bring in several. It is fought by the rules of §10, with the hit points and attacks of all the defenders added together.

**The glider on top.** The raiding unit leaves its glider on the tower's top. It can go back out to the glider and fly away. If the enemy retakes the tower first, the enemy can use the glider.

Consequence: tall enemy towers become stepping stones for deep raids, and a lightly held tower can be captured from the air. A glider that reaches an enemy wall high enough can land on it instead of crossing, and its unit can fight along the wall top toward the towers.

---

# 14. ANTI-AIR COMBAT

## 14.1 Tower engagement rule

Towers can shoot at gliders flying at an altitude equal to or lower than the elevation of the tower's top (§13.2).

Towers cannot shoot at gliders flying higher than themselves.

The altitude condition is:

\[
Z_{\mathrm{glider}}\leq H_{\mathrm{tower}}
\]

where:

- \(Z_{\mathrm{glider}}\) is the glider's current altitude.
- \(H_{\mathrm{tower}}\) is the elevation of the tower's top: terrain elevation at its foundation plus its height.

A glider above the tower's height cannot be engaged by that tower.

A glider at the same height or lower can be engaged, subject to ordinary firing conditions.

## 14.2 Complete engagement conditions

A tower can engage a glider only if:

1. The glider's altitude is at or below the elevation of the tower's top (§13.2).
2. The glider is within effective weapon range.
3. The tower has a unit in its top position.
4. The tower is not building a glider.
5. The tower has a valid line of sight.

## 14.3 Strategic implications

Tall towers provide both aerial launch capability and anti-air coverage.

Shorter towers cannot engage gliders flying above them.

As gliders descend through their flight profile, they become vulnerable to more towers.

High-altitude flight therefore provides temporary protection, not complete immunity.

Consequence: an attacker flies high over the outer towers and descends only after clearing the defensive network.

A defender can invest in tall towers to protect the airspace above important facilities.

## 14.4 Height as a central strategic investment

Tower height now influences:

- Weapon range and sight.
- Housing and population cap.
- Glider launch altitude.
- Glider flight duration.
- Ability to clear enemy walls.
- Ability to engage enemy gliders.

This makes tower height one of the game's most important investment decisions.

---

# 15. TIME CRYSTALS AND TEMPORAL WARFARE

## 15.1 Time Crystals

Time Crystals are a special resource.

The fundamental rule is:

**One Time Crystal provides one second of rewind.**

Players can spend stored crystals to rewind the shared game timeline.

They can use this to reverse the consequences of a siege, failed attack, building collapse, excavation, flooding, or other events.

## 15.2 Shared timeline

Rewind affects the shared world, not only the player initiating it.

Reversible world state includes:

- Tower construction and destruction.
- Wall construction and destruction.
- Excavation.
- Spoil deposition.
- Building damage.
- Structural collapse.
- Unit positions.
- Unit health.
- Worker assignments.
- Ordinary resource inventories.
- Spy identities and conversions.
- Projectile positions.
- Water movement and flooding.
- Channel states.
- Sluice gate states and held water.
- Gate open or closed states.
- Brute ladder positions and stacks, climbing units, and structure hit points.
- Units in the middle of merging, and mutants with their path state.
- City centers, time towers, and zones of control.
- Building conversion.
- Glider positions and flight states.
- Glider building.
- Other reversible simulation changes.

Each player's map knowledge (the black, fog, and visible states of §10.6) and intelligence count (§10.7) are part of the rewound state: they return to what they were at the rewind point. Players keep only what they remember themselves.

Both players must see the same restored world.

## 15.3 Persistent crystal expenditure

Time Crystal expenditure is recorded outside the reversible world state, in the ledger (§19.5).

Otherwise, rewinding could restore the crystals used to initiate the rewind, allowing repeated use without a real temporal cost.

The crystal expenditure ledger must persist across rewinds within the match.

Crystals a mutant eats (§10.10) count as spent, except that a rewind to a time before the mutant was made restores them.

## 15.4 Opponent counterplay

**Request and response.** A player requests a rewind of \(X\) seconds and pays \(X\) crystals. The game pauses for up to 5 s, and every opponent sees the request. Each opponent may cancel any number of the requested seconds at 1 crystal per second. The world then rewinds \(X\) minus all cancelled seconds, counted back from the moment of the request.

Example:

- Player A requests 15 seconds and spends 15 crystals.
- Player B spends 10 crystals to counter.
- The game rewinds 5 seconds.

**Crystals stay spent.** Every crystal spent on a request or a counter stays spent, even when the counter cancels the whole request.

**No cap.** A rewind has no maximum length; crystals are the only limit (§2.1). Too much rewinding within 10 minutes opens time worms (§15.8).

A player with no time tower can neither request a rewind nor counter one (§15.7).

**Simultaneous requests.** Requests that arrive in the same server tick resolve as one: the longest request goes ahead, and the others are cancelled and their crystals refunded. Of equally long requests, one is picked at random. During the pause of up to 5 s, other players can only counter the pending request, not make a new one. Only one request is live at a time because, after a rewind, the world that a second request referred to no longer exists.

Consequence: rewinding against a crystal-rich opponent is a gamble, because a full counter wastes every crystal of the request.

## 15.5 Crystal acquisition

Time Crystals are scarce and separate from ordinary construction materials.

Time crystal outcroppings are the first source: workers gather them with no building and no research (§8.1).

Time crystal also occurs underground and is mined there (§6.2). These are the only sources. Whether any further source exists, such as a map objective or a crystal-producing structure, and whether any source regrows, is open (§21).

## 15.6 Temporal architecture

The server resolves every rewind by restoring a snapshot and replaying the recorded commands (§19.5). Clients never restore their own world state. Every system's state must be part of the reversible state from the start, because a system added without it cannot be rewound.

## 15.7 Time tower

Each player has at most one time tower. It stores the player's time crystals.

**Crystal storage.**

- Time crystals are stored only in the time tower, except while a player has none (below). When the time tower is destroyed, its crystals stay in the ruins. The owner can recover them only to build a new time tower; until then they cannot pay for rewinds or spy abilities.
- An enemy who builds a time tower on the ruins of a player's time tower wins those crystals along with the elimination (§5.8).
- A player with no time tower stores crystals in city centers until there are enough to build one. City centers together hold at most the crystal cost of a time tower.
- A player with no time tower cannot rewind or counter a rewind (§15.4). Crystals in city centers serve only to build the time tower.
- A mutant that destroys a city center eats the crystals stored there, up to the number it needs (§10.10). A mutant that reaches the time tower destroys it and eats the crystals stored there, up to the number it needs (§10.10).
- The time tower anchors the player's zone of control together with city centers (§5.8). A player who builds a time tower on the ruins of an enemy's time tower eliminates that enemy (§5.8).

## 15.8 Time worms

Time worms open when the rewinds made within the last 10 minutes of the match add up to more than 5 minutes. Rewinds spread out over a match are safe; a burst of rewinding tears the timeline. The sum counts every player's rewinds together, because the timeline is shared (§15.2). The 10 minutes run on the match clock, which counts real time played and only moves forward, so rewinding cannot remove earlier rewinds from the window.

When the timeline tears, time worms come out of a wormhole and move at random across the map, and every cell a worm touches gets a portal. A unit that touches a portal teleports to a random other portal.

The portals last 100 s. The first 60 s are a grace period: crossing is harmless. After that, a unit that crosses loses 1% of its maximum hit points for each second since the grace period ended, so a crossing 30 s after the grace period costs 30% and the last crossings cost close to 40%.

The number and speed of the worms are open (§21).

Consequence: a very long rewind throws both armies around the map for almost two minutes, which a player can exploit or must survive.
---

# 16. BUILDING AND INFRASTRUCTURE CATALOG

The building types are listed below. Every type except the city center must be researched before it can be built (§11.3).

| Building | Primary function |
|---|---|
| Tower | Defense, range, sight, garrison; with a launchpad top, builds, stores, and launches gliders (§13.6); houses population of its height plus one (§4.4) |
| Wall | Surface and underground fortification |
| Gate | Opening in a wall; its height limits which unit sizes pass and at what speed; costs as much as a tower of equal height |
| Melee barracks | Yellow diamond building; produces Melee units |
| Ranged barracks | Cyan triangular building; produces Ranged units |
| Magic barracks | Magenta circular building; produces Magic units |
| Tube | Passage connecting a barracks to a combining center face; carries units into the center |
| City center | Anchors the zone of control; trains workers; drop-off point for all resources; houses population; stores crystals before a time tower exists; researches until a university exists; the only building that needs no research (§5.8, §11.3) |
| Time tower | Stores time crystals; anchors the zone of control; its ruins are the victory site (§5.8, §15.7) |
| Combining center | Black hexagon; each face connects by a tube to one barracks, two of each type; university stacks on top; produces combined units; only place to forge siege brutes |
| University | The only research building; trains spies; stacks on top of the combining center (§11.3, §12.1) |
| Glider launchpad top | Built on top of a tower; lets the tower build, store, and launch gliders, one stored per level of height (§13.6) |
| Farm | Field worked from a granary; standard, intensive, or permaculture (§8.2) |
| Granary | Food building: works farms, stores food, adds an agricultural research slot; storage maximum |
| Mine | Extracts metal ore, smelts it, stores metal, adds a mining research slot; storage maximum |
| Quarry | Extracts, cuts, and stores stone; storage maximum |
| Lumber mill | Cuts and stores timber; its workers plant trees around it (§8.4); storage maximum |
| Hospital | Heals units (§10.9) |
| Market | Trades resources with other players' markets and with the nonplayer market (§8.8) |
| Pump | Lifts water to any higher level (§7.9) |
| Sluice gate | Controls flow through a channel; holds water upstream when closed; spans two level bank cells |

Other built features, which are terrain rather than buildings:

- Water channels (§7.2) and drainage channels (§7.6).
- Reservoirs (§7.7).
- Tunnels and underground chambers (§6.1).
- Spoil sites (§6.3).
- Earthworks: berms and ramps (§6.4).

Every ordinary building needs flat terrain (§3.3). Towers and walls are exempt.

---

# 17. LOGISTICS AND TRANSPORTATION

## 17.1 Land transport

Land transport is the baseline transportation system.

It is affected by terrain and surface conditions.

Ordinary ground has the baseline movement and carrying characteristics.

Mud reduces movement speed to half the normal land value.

## 17.2 Water transport

Water channels double movement speed. Units and workers float in them without vessels.

They also create a vulnerability because opponents can use or drain them.

## 17.3 Underground transport

Tunnels provide concealed movement and access routes.

Their capacity depends on tunnel dimensions.

Flooding can obstruct or disable underground transport.

## 17.4 Aerial transport

Gliders transport individual units from tower launch platforms.

Each unit requires a glider, and each launch tower builds gliders one at a time.

Flight duration and altitude depend on tower height.

Gliders cross walls whose top is below their current altitude (§13.5).

They become vulnerable to towers when at or below tower height.

## 17.5 Logistics as a strategic system

The player must choose between:

- Land transport.
- Water transport.
- Underground routes.
- Aerial deployment.

Each has different costs, capacity, vulnerabilities, and tactical applications.

---

# 18. GRAPHICS AND VISUAL DIRECTION

## 18.1 Style

The art direction is stylized 3D with restrained cel shading and simplified, highly readable units.

The game contains many interacting systems. A highly realistic visual style would increase production costs and make it harder to communicate the state of the battlefield at typical RTS camera distances.

A stylized visual language can communicate information efficiently.

## 18.2 Units

Units are simple but identifiable.

Avoid featureless blobs. Use distinctive silhouettes, colors, equipment, and animation.

Examples:

- Melee: broad, heavy silhouette carrying a long whip.
- Ranged: narrow silhouette with a visible ranged weapon.
- Magic: distinctive headpiece, staff, or energy effect.
- Combined units: recognizable combinations of their component types.
- Workers: visibly distinct from soldiers.
- Spies: seen by the enemy as the enemy's own workers (§12.2).

At normal RTS zoom levels, silhouette and color are more important than detailed faces or clothing.

**Type symbol.** Every soldier unit is a human figure that carries a symbol on the front and the back of its torso, drawn as large as the torso allows. The symbol's colour and shape state the unit's make-up, so a player reads any of the 83 units at a glance. Every symbol has a dark outline. Workers carry no symbol, so a spy passing as a worker carries none either.

**Player colour.** A unit's arm and leg sleeves are its player's colour. The torso symbol states the unit's type and the sleeves state its owner, so the two never compete for one colour.

**Figure size.** Each soldier added to a unit makes its figure clearly larger than a unit with one soldier fewer, so units of the same type and neighbouring sizes are easy to tell apart side by side. The whole figure scales with its height, so the head and the torso symbol grow too. A head is 0.24 of the figure's height. The height \(h(n)\) of a unit of \(n\) soldiers, in wall levels, follows three rules, chosen by comparing drawn figures at normal camera distance:

- A 1-soldier figure is 1.28 levels tall. Smaller figures were too small to read.
- The 2-soldier figure is taller than the 1-soldier figure by exactly one of its own heads: \(h(2)=h(1)/0.76\). A larger first jump made the smallest unit look too small beside the next one.
- The 6-soldier figure is exactly 3 levels tall, the height of a height-3 gate. Every jump is at least 11%, because a smaller jump makes neighbouring sizes look the same.

From 2 soldiers on, the percentage jump falls by the same 3.05 points at each step and ends at exactly 11% for 5 to 6 soldiers:

| Soldiers | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---|---|---|---|---|---|
| Height \(h(n)\), levels | 1.28 | 1.68 | 2.02 | 2.37 | 2.70 | 3.00 |
| Jump from \(n-1\) | | +31.6% | +20.2% | +17.1% | +14.1% | +11.0% |

**Gate and tunnel openings.** An opening of rated height \(G\) is drawn

\[
D(G)=0.6+0.8\,G
\]

levels tall: 1.4, 2.2 and 3.0 levels for gates of height 1, 2 and 3. Walls, towers and terrain are drawn at their rated heights, so gates of height 1 and 2 stand taller than a wall of the same height, as §5.5 allows. The rule applies to tunnels too, with tunnel height in place of \(G\).

Drawing every opening at exactly its rated height fails: a 1-soldier figure (1.28 levels) would stand taller than the height-1 gate it passes at normal speed, and a 3-soldier figure (2.02 levels) taller than the height-2 gate it passes at normal speed. No uniform enlargement of the level fixes both, because gate 1 needs openings at least 1.28 times rated height and gate 2 needs less than 1.185 times. With \(D(G)\), every unit that passes at normal speed fits under the opening, and every unit that ducks or is blocked reaches above it:

| Gate | Opening | Fits (normal speed) | Too tall (ducks or blocked) |
|---|---|---|---|
| 1 | 1.4 | 1 soldier, 1.28 | 2 soldiers, 1.68 |
| 2 | 2.2 | 3 soldiers, 2.02 | 4 soldiers, 2.37 |
| 3 | 3.0 | 6 soldiers, 3.00 | none |

Passage itself still follows the soldier-count rule of §5.5; the drawing only makes it visible.

**Mutants.** A mutant (§10.10) is a naked, flesh-coloured, deformed figure, bristling with veins and lumps. It has no torso symbol and no player-coloured sleeves, because no player controls it. A mutant is drawn at twice the height of a 6-soldier figure, 6 levels, whatever number of soldiers it holds, so it stands twice as tall as any controllable unit.

**Symbol colour.** The three base types are the paint primaries:

| Type | Colour | Shape |
|---|---|---|
| Melee | Yellow | Diamond: a square standing on a corner, with points up, down, left, and right |
| Magic | Magenta | Circle |
| Ranged | Cyan | Triangle pointing down |

A combined unit mixes the colours as paint mixes: each type removes one colour of light. With \(m\), \(g\), and \(r\) the numbers of Melee, Magic, and Ranged soldiers and \(M\) the largest of the three, the symbol's red, green, and blue light levels, from 0 to 1, are

\[
\text{red}=1-\frac{r}{M},\qquad \text{green}=1-\frac{g}{M},\qquad \text{blue}=1-\frac{m}{M}
\]

Two types give the colour between them: Melee-ranged green, Melee-magic red, Magic-ranged blue. All three give black, so 1 · 1 · 1 and 2 · 2 · 2 are black and every siege brute is dark.

The colour wheel then shows who beats whom: each colour beats the colour one third of the wheel behind it, on the wheel red, yellow, green, cyan, blue, magenta. Cyan Ranged beats yellow Melee, yellow Melee beats magenta Magic, and magenta Magic beats cyan Ranged. Among duals, green beats red, red beats blue, and blue beats green.

Melee and Ranged, which counter each other, differ along the blue-yellow direction, which red-green colour blindness preserves.

**Symbol shape.** The shape is built in three steps. First remove the complete Melee-Magic-Ranged sets: \(k\) is the smallest of \(m\), \(g\), and \(r\), and \(m'=m-k\), \(g'=g-k\), \(r'=r-k\) are the soldiers left over.

1. **Kite.** The leftover Melee and Ranged soldiers set a four-pointed outline with points at \((0,1)\), \((1,y)\), \((0,-1)\), and \((-1,y)\), where \(y=r'/(m'+r')\). All Melee gives the diamond (\(y=0\)); all Ranged gives the downward triangle (\(y=1\)); a mix gives a kite whose side points rise as Ranged grows.
2. **Rounding.** The leftover Magic share \(t=g'/(m'+g'+r')\) moves the outline toward a circle: in every direction from the centre, the outline's distance is \((1-t)\) times the kite's distance plus \(t\) times the circle's.
3. **Hexagon.** The share of soldiers in complete sets, \(h=3k/(m+g+r)\), moves the outline the same way toward a regular hexagon with points up and down. 1 · 1 · 1 and 2 · 2 · 2 have \(h=1\) and are perfect hexagons.

So Melee-ranged units are kites, Melee-magic units rounded diamonds, Magic-ranged units rounded triangles, and siege brutes lean toward the hexagon. Colour and shape both come from three soldier counts through two formulas, so all 83 symbols need no hand-drawn art. `docs/unit-symbols.html` draws every symbol by size; open it in a browser, where its first colour system is this one.

## 18.3 Buildings

Buildings use a consistent modular architectural language, and their shapes show their function.

Towers show their height and garrison state. Walls visibly connect their nodes.

Production buildings take the shape and colour of their type's symbol (§18.2): barracks are yellow diamond, magenta circular, and cyan triangular buildings, connected by tubes to the faces of the combining center, a black hexagon. The university stacks on top of the combining center.

The combining center reads as the center of a production complex.


Resource buildings show their purpose by their shape and the activity around them.

Sluice gates show their open or closed state and the water level on each side.

## 18.4 Terrain

**Ground is greyscale by elevation.** The ground's lightness states its elevation: darkest grey at the lowest level, \(Z=-7\), and lightest grey at the highest, \(Z=+7\), in 15 even steps (§3.1). Neither end is pure black or white. Hue is left to the unit symbols, so coloured symbols stand out on any ground, and their dark outlines keep them readable on light ground.

Water is crystal clear, like spring water over limestone or sea over a white sand beach: the grey ground beneath shows through, and the water itself shows by surface shine, ripples, and flow (§18.6).

Within that grey, terrain uses a stylized material system with clearly distinguishable states, shown by surface pattern rather than hue:

- Soil.
- Stone.
- Metal ore.
- Time crystal.
- Excavated ground.
- Spoil: heaps and fill, one material (§6.3).
- Fertile farmland.
- Depleted farmland.
- Water.
- Mud.

A player recognizes terrain changes without interface labels.

## 18.5 Underground and level views

The views let a player watch and command the underground and the inside of structures without losing track of the surface. Every view obeys sight (§10.6): it never shows a cell, unit or material that the player's map state hides.

**Surface view.** The default view shows the world from above, with ground opaque except where the see-through setting below makes it transparent.

**See-through ground.** Ground above underground cells that the player has seen is drawn partly transparent, so tunnels, chambers and the units in them show through the surface. The player switches between three settings:

| Setting | Where the ground is see-through |
|---|---|
| Graded (default) | Above every underground cell the player has seen, own or enemy. Most transparent above visible cells, where units show; less transparent above fogged cells, where units do not show. |
| In sight only | Only above underground cells that are visible now. |
| Off | Nowhere. |

Black cells never show through in any setting.

Consequence: a player can follow a tunnel raid and a surface fight on one screen. An enemy tunnel shows through only once the player has seen it.

**Level views.** A level view cuts the world horizontally at one elevation and removes everything above the cut. The cut level is drawn sharp, with the cell grid shown. The player picks the cut with the number keys:

- **1 to 7** cut at level −1 to −7.
- **Holding U with 1 to 7** cuts at level +1 to +7.
- **0** returns to the surface view.

The player switches between three styles of level view:

| Style | What shows |
|---|---|
| Cut with faded depth (default) | The cut level sharp; levels below it faded, deeper ones darker. Surface units and buildings show as outlines. |
| Cut level only | The cut level and nothing else. |
| All levels | Every open underground cell at once, with no cut. Ground colour (§18.4) tells the depths apart. Overlapping tunnels at different depths cover each other. |

A level view above ground cuts through towers and other structures. Inside its own structures the player sees the units on each level. An enemy structure shows only its outside, because units inside structures are hidden (§10.6), except where a spy inside sees them (§12.2).

**Commands in level views.** Selection and orders work in every view. Digging orders and underground wall placement apply to cells of the cut level. A unit ordered to a cell on another level finds its own path through tunnel mouths and ramps.

**Selected units.** The view never changes by itself when the player selects a unit. One key switches to a level view cut at the level of the selected unit, and switches back.

**What the cut level shows.** Each underground cell is drawn by its map state:

- **Visible:** its material, any deposit, open space, water, walls, foundations and units.
- **Fog:** its material, deposit, open space and structures as last seen; no units.
- **Black:** a plain dark fill, the same for every material.

**Geology is discovered by digging.** An underground cell's material and any deposit in it become known when an open cell beside it is in sight of one of the player's units. Before that, the cell is black, even directly under the player's own base. Consequence: where to dig is a guess until scouting tunnels reach the area. A player cannot see in advance whether stone or ore that must be mined (§6.2) or a large deep deposit (§8.5) lies ahead.

**Spatial alignment.** All views share one camera position and one cell grid, so a cell stays at the same place on screen when the player changes view.

The level view shows:

- Tunnel connections.
- Underground walls.
- Water levels.
- Flooded passages.
- Foundations.
- Excavated support areas.

**Key layout.** Every key is rebindable. The number keys are taken by level views, so control groups need other default keys (§21).

## 18.6 Water and surface-state feedback

Water flow direction is visible. Each channel state has its own look:

- Filled with water.
- Drained.
- Muddy.
- Recovered.

Flooding is clearly visible, in tunnels and underground buildings as well as on the surface.

## 18.7 Combat and structural effects

Visual effects show game state:

- Cracks and deformation indicate structural damage.
- Dust and falling debris indicate support failure.
- Rising water indicates flooding.
- Mud coloration indicates reduced movement.
- Temporal distortion indicates rewind.
- Glider-building effects indicate that a tower cannot fire.
- Glider altitude and trajectory are readable.

No effect hides simulation state.

## 18.8 Attack alert

An alert sound plays when a player enters the under-attack state (§5.5): an enemy attacks one of the player's units or structures, or the player sees an enemy ladder raised against one of its walls, after 10 seconds with neither. An attack on a wall counts only if the player sees it (§5.1). The sound does not repeat while attacks continue, so it marks the start of each engagement rather than every hit. The sound plays only for the attacked player.

## 18.9 Drawing walls, tunnels, and excavations

Long walls, tunnels, and dug volumes are drawn as shapes, not ordered cell by cell. Every drawing tool shows a ghost of the result before the player confirms it, labelled with its dimensions, its number of cubes or wall levels, its resource cost, and its spoil site with the pile it will make. Cells the order cannot use show red. Cells whose geology is still unknown (§18.5) show as unknown, and the cost covers only the cells that are known. Holding Shift adds the shape to the end of the worker queue instead of replacing it. Escape cancels; Backspace removes the last point placed.

**Walls.** The player clicks points along the line the wall should follow. Each click places a node (§5.1): a tower, or a gate if the player holds G while clicking. Clicking an existing node connects to it instead of placing one. Walls join the nodes in order. Clicking the first node closes the loop; Enter or a double click ends an open line. While drawing, the mouse wheel sets the height of the segment being drawn, and the wheel with Ctrl sets its depth underground (§5.3). Each segment keeps its own height (§5.2), which the player can change afterwards by selecting segments and using the wheel again.

**Tunnels.** The player first sets the tunnel's width and height with the bracket keys; the preview shows which unit sizes fit through it (§6.1). The player then clicks the start, on the surface for a new mouth or on an existing tunnel, and clicks points along the route. The number keys (§18.5) set the level of the next point; between two points at different levels the tunnel slopes evenly. Enter ends the tunnel.

**Excavation volumes.** In a level view, the player drags a rectangle on the cut level to set the \(x\) and \(y\) size, then moves the mouse up or down, or uses the wheel, to set the depth \(z\) in levels downward from the cut. The ghost is labelled with its size and volume, for example 8 × 5 × 3 = 120 cubes. Workers dig every soil cell in the volume. Stone, ore, and crystal cells are left in place unless the player turns on mining for the order (§6.2), in which case the workers mine them and the cubes go to storage. The same tool, with F held, fills a volume with spoil instead (§6.3).

Consequence: a player can lay out a ring of walls, a tunnel to an enemy foundation, or a basement for an underground building (§6.6) in one action, and sees its full cost and spoil before committing a worker.

---

# 19. TECHNICAL ARCHITECTURE

## 19.1 Core simulation systems

The simulation consists of these systems:

- Terrain representation.
- Elevation and excavation.
- Material conservation and spoil.
- Water flow and flooding.
- Sluice gate state and held volume.
- Structural support and collapse.
- Building placement.
- Unit movement.
- Land, water, underground, and aerial transport.
- Resource production and processing.
- Military combat.
- Line of sight, fog of war, and the black map.
- Intelligence count and counter recommendation.
- Unit merging, field merging, and mutants.
- Zone of control and victory.
- Production and research.
- Espionage and sabotage.
- Temporary building conversion.
- Temporal history and rewind.
- Market trading.
- Population and housing.
- Healing and hospitals.
- Gliders and anti-air.
- Time worms.
- Multiplayer authority.

The server resolves:

- Terrain modification.
- Excavation.
- Spoil deposition.
- Water movement.
- Sluice gate operation.
- Gate opening and closing, and unit passage through gates and tunnels.
- Building placement.
- Structural collapse.
- Unit movement.
- Combat.
- Merging, splitting, and mutants.
- Research.
- Trades.
- Healing.
- Spy conversion.
- Building appropriation.
- Zone of control, capture, and victory.
- Glider launch and flight.
- Time Crystal expenditure.
- Rewind resolution.
- What each player sees.

## 19.2 Engine and language

The game uses Godot for everything the player sees and hears, and Rust for every rule that decides an outcome. The Rust rules live in a library that has no dependency on Godot. Godot calls that library through godot-rust (also called gdext), a maintained project that lets Rust code register classes and functions that Godot calls directly.

The split has three consequences:

- The rules run without Godot, so the same code serves as the game's simulation, the headless multiplayer server, and the automated tests. Claude can build and test the rules in a cloud session that has no graphics.
- Godot never decides an outcome. It only draws the state it receives and turns player input into commands. A modified client therefore cannot change the result of a fight or reveal hidden units (§19.6).
- If godot-rust ever stops working on a platform, only the thin layer between Godot and Rust changes. The rules and their tests stay (§19.8).

**Versions.** The project pins one Godot version, one godot-rust version, and one Rust compiler version together. At the start these are Godot 4.6, godot-rust 0.5 and the Rust stable release current at that time. godot-rust publishes a minor release about every 6 months and supports each Godot version for 1–2 years. Upgrades happen together, at most once per godot-rust minor release, and only after the full test suite passes on the new versions. godot-rust occasionally changes its interface between minor releases and publishes a migration guide for each change, so an upgrade is a planned task, not a routine update.

## 19.3 Code layout

The repository holds one Rust workspace and one Godot project:

| Part | Kind | Contents | Depends on |
|---|---|---|---|
| `crates/sim` | Rust library, no standard library | Every game rule: terrain, excavation, water, structures, units, combat, sight, economy, research, espionage, gliders, zones, victory, rewind. | Nothing outside the Rust core language, memory allocation, and other libraries that also need no standard library. |
| `crates/protocol` | Rust library, no standard library | The command and view message types that pass between server and client, and their encoding. | `sim` |
| `crates/server` | Rust program | The headless match server: runs `sim`, receives commands, sends each player its view, keeps the snapshots of §19.5. | `sim`, `protocol`, a network library |
| `crates/godot-bridge` | Rust library loaded by Godot | Godot classes that connect to a server, send commands, and hand each received view to Godot scripts. Runs an in-process server for single-player and local matches. | `protocol`, `server`, godot-rust |
| `crates/sim-ffi` | Rust library with a C interface | About ten C functions over `sim`: create a match, apply a command, step a tick, save a snapshot, restore a snapshot, read a player's view. Unused on PC; kept compiling for the console path of §19.8. | `sim` |
| `godot/` | Godot project | Scenes, meshes, materials, shaders, animation, audio, user interface, camera, input. Scripts in GDScript. | `godot-bridge` |

**The simulation needs no standard library.** Rust's standard library is the part of Rust that calls the operating system for files, threads, clocks and networking. `crates/sim` is written without it. Rust calls such code `no_std`: it uses only the core language and memory allocation. This costs little, because a deterministic simulation must not read the clock, the operating system's random source, or the file system anyway. The library gets each of the four things it would otherwise take from the operating system as follows:

- **Memory:** the program that embeds the library supplies the allocator.
- **Time:** the simulation counts ticks (§19.4) and never reads a clock.
- **Randomness:** a seeded random generator whose state is part of the world state, so a replay from a snapshot draws the same numbers.
- **Parallel work:** the simulation splits a tick's work into independent jobs and asks the embedding program to run them (§19.4).

Consequence: `crates/sim` compiles for any processor that Rust's compiler supports, with or without an operating system, which keeps consoles open (§19.8).

**Godot scripts hold no rules.** GDScript, Godot's own scripting language, is used for scene logic: which mesh to show, which animation to play, which panel to open. Any number that decides an outcome — a range, a cost, a damage value, a timer — lives in `crates/sim` and reaches Godot only as part of a view. Consequence: a balance change is a change to Rust code and its tests, never to a scene file.

## 19.4 Simulation tick and determinism

**Tick.** The simulation advances in fixed steps called ticks, 20 per second of game time (provisional). Every timer, speed and rate in this document converts to whole ticks or to amounts per tick: a unit at 2 cells/s moves 0.1 cell per tick, and the 10 s forging time is 200 ticks. Godot draws at the display's frame rate and places each object between its positions at the last two ticks, so motion looks smooth at any frame rate.

**Determinism.** The same starting state and the same commands always produce the same state, bit for bit, on every machine. Determinism is required for three things: a rewind restores a snapshot and replays the recorded commands (§19.5), a match recording replays exactly, and a test that passes once passes always. The simulation achieves determinism with four rules:

- **No floating-point numbers in the rules.** Floating-point results can differ between processors and compiler settings. The simulation uses fixed-point numbers: integers that count fixed fractions of a unit, for example 1/65,536 of a cell. Functions such as the exponentials in tower cost (§4.2), market prices and spy conversion speed are computed by fixed-point routines in `crates/sim` or read from precomputed tables. Godot converts positions to floating point only for drawing.
- **Ordered collections only.** The rules iterate over lists and ordered maps, never over hash maps, whose order of iteration can differ between runs.
- **Commands are stamped with a tick.** The server applies each command at the start of its tick, in a fixed order by player and arrival, so simultaneous commands resolve the same way on replay. Simultaneous rewind requests (§15.4) follow from this rule.
- **Parallel jobs write separate data.** A job — for example the water flow of one map region — reads the state of the previous tick and writes only its own region. The results merge in a fixed order. The outcome is therefore the same with 1 thread or 16, and the embedding program chooses the thread count.

**Speed requirement.** The server must step the simulation at least 20 times faster than real time with no rendering. A rewind replays up to 10 s of recorded game time from the nearest snapshot (§19.5), which then takes at most 0.5 s.

**Slow systems.** Water flow and terrain settling may update every few ticks instead of every tick, on a fixed schedule, so they stay deterministic. The interval is set by measurement in Phase 4 (§20).

## 19.5 Rewind: snapshots and replay

The world state is split into two parts:

- **Reversible state:** everything §15.2 lists, including each player's map knowledge and intelligence count, and the random generator's state.
- **Ledger:** what a rewind must not undo — the crystal expenditure record (§15.3), the match clock that counts real time played (§15.8), and the time-worm window. The ledger is stored apart from the reversible state and only moves forward.

The server keeps every command the players gave, stamped with its tick, for the whole match. It saves a snapshot of the reversible state every 10 s for the last 10 minutes and every 60 s before that (provisional). Each snapshot stores only what changed since the previous one. To rewind to tick \(t\), the server restores the last snapshot at or before \(t\) and replays the recorded commands up to \(t\). Commands after \(t\) are discarded, because the players act again from the restored world.

Rewinds have no cap (§15.4), so snapshots cover the whole match. A rewind more than 10 minutes back replays up to 60 s of game time, at most 3 s at the required speed. The server begins this replay during the pause of up to 5 s while opponents decide their counters (§15.4), from the snapshot before the longest possible target.

Consequence: rewind needs no separate undo code in each system. Every system is rewindable as long as its state is part of the reversible state and its rules are deterministic, which the tests of §19.7 check.

## 19.6 Multiplayer

The server is the only authority (§19.1). Each client sends commands and receives a view: the part of the world that its player sees, with fogged cells as last seen and black cells empty (§10.6). A client never receives the full world. Consequence: a modified client cannot reveal hidden units, troops inside towers, or tunnels, because their data never reaches it. A design where each client runs the full simulation from shared commands, common in other strategy games, would send every player the whole world and is therefore not used.

The client does not predict outcomes ahead of the server. It draws the last two views it received and moves smoothly between them, and a command takes effect one round trip after the player gives it. In a real-time strategy game, a delay of about 0.1 s between order and visible response is common and accepted.

Single-player and local matches run the same server inside the game process, through `godot-bridge`, so there is one code path for every kind of match.

The network library and the online platform services (matchmaking, accounts) are chosen in Phase 12 (§20, §21).

## 19.7 Tests

`crates/sim` carries the tests. Every number this document states as a result of its rules becomes a test, so a rule change that alters a stated result fails a test that cites the section. Examples:

- **Range head start (§10.2):** all 195 fights in which a smaller unit beats a larger one on flat ground keep their winner.
- **Siege brute damage (§5.7):** 1 · 1 · 1 deals 30/s, 2 Melee · 1 Magic · 1 Ranged 32.5/s, 2 · 2 · 2 60/s.
- **Ladders (§5.6, §5.7):** a unit crosses a 4-level ladder in 4.0 s and a 7-level ladder in 7.1 s; 55 units cross a 4-level ladder before its brute falls.
- **Forging (§10.8):** a 6-soldier unit merges in 120 s and splits in 60 s.
- **Burning (§8.4):** burning at harvest age gives fertility 1.0, at twice harvest age 2.6, wild forest about 4.0.
- **Rewind (§15):** stepping a match, rewinding to tick \(t\) and comparing with a saved copy of tick \(t\) gives identical reversible state, and the ledger is unchanged; simultaneous requests resolve to the longest; time worms open after more than 5 minutes of rewinds within 10 minutes.

Two further tests run on every change:

- **Determinism:** the same recorded match runs on Windows, macOS and Linux, and the state at every tick compares equal across all three.
- **No standard library:** `crates/sim` and `crates/protocol` compile for `aarch64-unknown-none`, a 64-bit ARM processor with no operating system. Any code that needs the standard library fails this build on the day it is added (§19.8).

The automated build also starts the Godot project with no window and runs a short scripted match, which checks that the bridge loads and that views reach Godot.

## 19.8 Platforms

| Platform | Path | Status |
|---|---|---|
| Windows, macOS, Linux | Godot export with `godot-bridge` | Supported by Godot and godot-rust. |
| PlayStation, Xbox, Switch | Port by a Godot console porting company | Needs checking under a console licence. |
| Web, Android, iOS | — | Not targets. godot-rust support there is experimental. |

**Consoles.** Console development tools are confidential, so whether godot-rust runs on them cannot be confirmed publicly; godot-rust's documentation says it cannot support consoles without access to those tools. The two possible obstacles and their answers:

- **Rust's standard library may not exist for a console.** `crates/sim` does not use it (§19.3). It needs only Rust's compiler to produce code for the console's processor: PlayStation 5 and Xbox Series use 64-bit x86, the same family as PC, and Switch uses 64-bit ARM. The networking in `crates/server` does use the standard library and would be rewritten over the console's own network interface.
- **A console may not load libraries at runtime**, and godot-rust is loaded at runtime. The answer is `crates/sim-ffi`: it is compiled into a static library, and a small C++ Godot module calls its C functions. A module is compiled into the engine itself, and console porting companies build Godot from source, so the module needs no runtime loading.

Two checks remain that only a licensed porting company can make, and they are the first task of a console port: whether Rust compiler output links with each console's toolkit, and whether the company compiles custom modules into its Godot build. If Rust proved impossible on one console, only `crates/sim` would need translating to C++; the tests, the protocol and the Godot project stay.

**Web, Android and iOS** remain possible later by the same module path, because Rust's own support for those platforms is established; only godot-rust's is experimental.

---

# 20. DEVELOPMENT ROADMAP

## Phase 0 — Engine foundation

- Create the Rust workspace and Godot project of §19.3, with Godot, godot-rust and Rust versions pinned.
- Implement the tick loop, fixed-point numbers, the seeded random generator, and tick-stamped commands.
- Implement snapshot save and restore, command replay, and the ledger, on a minimal world of one unit on flat ground.
- Implement the in-process server and the view sent to Godot; draw the one unit moving.
- Set up the automated build: tests, the three-platform determinism check, the no-standard-library build, and the headless Godot match.

## Phase 1 — World geometry

- Implement terrain cells.
- Implement the 15 elevation levels.
- Implement terrain materials.
- Implement building flatness checks.
- Implement the surface view, see-through ground, and level views with their key controls (§18.5).

## Phase 2 — Construction and fortification

- Implement towers.
- Implement logarithmic height scaling.
- Implement height-derived weapon range.
- Implement tower housing and garrison.
- Implement walls between towers and gates.
- Implement underground wall construction.
- Implement gates: opening height, tower-equal cost, passing rule by unit height.
- Implement brute ladders: conversion at the wall, stacking up to 13 levels, size limits, climbing at hill speed, stepping off onto wall tops, conversion back to a siege brute, fall damage.
- Implement structure hit points, siege brutes, and wall breaches.
- Implement city centers, the time tower, zones of control, open zones, capture, and victory.

## Phase 3 — Excavation and material conservation

- Implement tunnels.
- Implement digging of soil, slow mining of stone, ore and crystals, and one-cube worker trips.
- Implement soil piles that slide to their slope limit and collapse buildings they cover.
- Implement automatic safe spoil sites, manual sites with the burial warning, and human chains.
- Implement the drawing tools for walls, tunnels, and excavation volumes (§18.9).
- Implement underground buildings, flooding damage to them, and unit escape from flooding.
- Implement displaced material.
- Implement spoil transport and deposition.
- Implement fill.
- Implement soil ramps onto walls (§6.4).
- Implement spoil effects on building placement and water flow.

## Phase 4 — Water and transportation

- Implement water sources.
- Implement gravity-driven surface flow.
- Implement channels.
- Implement water redirection.
- Implement sluice gates: open and closed state, flow by head difference, release of held volume on destruction.
- Implement underground flooding.
- Implement water transport.
- Implement channel draining and mud.
- Implement channel access and enemy exploitation.
- Implement pumps.
- Measure water and terrain update cost on a full-size map; choose the flow rule and update interval (§19.4).

## Phase 5 — Structural integrity

- Implement foundations.
- Implement support calculations.
- Implement structural damage states.
- Implement undermining.
- Implement collapse.
- Implement repairs and countermeasures.

## Phase 6 — Economy

- Implement food, timber, stone, and metal.
- Implement farms and soil fertility.
- Implement standard, intensive, and permaculture farming.
- Implement tree planting and forest growth.
- Implement finite mining deposits.
- Implement smelting.
- Implement recycling losses.
- Implement wild-source gathering, the quarry and lumber mill, and research slots from resource buildings.
- Implement forestry research and slash and burn.
- Implement recycling.

## Phase 7 — Production and research

- Implement three base production buildings.
- Implement the hexagonal combining center with six faces connected by tubes to barracks, two of each type, unit feeding, type limits, and the stacked university.
- Implement the university's research tree and parallel slots.
- Implement production queues and costs.

## Phase 8 — Military

- Implement three base unit types.
- Implement damage types and resistance.
- Implement tower garrisons and firing.
- Implement merging up to 6 soldiers per unit.
- Implement field merging and splitting with the intelligence-ranked grouping list.
- Implement mutants.
- Implement combined-unit types.
- Implement battlefield movement and combat.
- Implement line of sight, fog of war, and the black map.
- Implement the intelligence count and counter recommendation.

## Phase 9 — Gliders and aerial combat

- Implement tower launch platforms.
- Implement glider cost.
- Implement glider building time, storage, and the launch queue.
- Implement tower weapon lockout during glider building.
- Implement altitude segments.
- Implement edge-to-edge flight calibration.
- Implement wall clearance.
- Implement landing on terrain, towers, walls, and gates; tower capture and retaking.
- Implement glider steering.
- Implement altitude-based anti-air engagement.

## Phase 10 — Espionage

- Implement spy disguise as an enemy worker.
- Implement spy sight and the enemy control switch.
- Implement spy detection.
- Implement unit conversion.
- Implement the spy explosive volume, charge sizes, and timed, proximity, and instant charges.
- Implement spy detection mode, automatic detection within one cell, spy duels by zone, cloaking, phasing, stasis bombs, and field medic healing.
- Implement hospitals.
- Implement markets, player trade deals, and nonplayer trade with exponential prices.
- Implement sabotage.
- Implement building conversion by single and combo spies.
- Implement temporary enemy-building production.

## Phase 11 — Temporal warfare

- Implement state history and snapshots.
- Implement one-second-per-crystal rewind.
- Implement persistent crystal expenditure.
- Implement shared timeline restoration.
- Implement opponent counter-rewind.
- Implement time worms and portals.
- Test interactions with terrain, water, structures, units, gliders, and espionage.

## Phase 12 — Multiplayer and balancing

- Choose the network library and online platform services.
- Implement the networked server and per-player views over the network.
- Optimize terrain and water updates.
- Test large fortification networks.
- Test extensive excavation.
- Test flooding and water transport.
- Test aerial deployment and anti-air.
- Test temporal exploits.
- Balance costs, production rates, combat, and logistics.

---

# 21. OPEN DESIGN DECISIONS

The following details need to be settled before the specification becomes a final implementation contract. Design decisions change how a system works. Playtesting values are numbers a prototype can start with as placeholders and tune in play; several already have provisional values in the sections cited.

## Design decisions

- Largest cavity span a roof can carry, as a function of roof thickness and structure weight (§6.5); and how much a destroyed tower weakens the wall segments joined to it (§5.4).
- Further time crystal sources beyond outcroppings and underground deposits, and whether any source regrows (§15.5).
- Match speeds offered and the factor each divides economic and construction timers by (§5.8).
- Map generation; the smallest and largest map width and height (§3.2); the map's total stone, which sets the largest population (§9.2).
- Research items beyond building types, farming methods, forestry, and spy abilities, including agricultural and mining items (§8.3, §8.6, §11.3).
- Whether there are further ways to detect spies (§12.2).

## Playtesting values

- Brute timber cost (§5.6).
- Hit points of towers, gates, sluices, and buildings (§5.7, §7.8); ordinary damage to structures (25%), siege brute damage (4×), and brute protection from towers (10%) (§5.7).
- Wall hit points per level (1,400) and repair time (2× the breach time) (§5.7).
- Pump flow rate, and whether it depends on the lift height (§7.9).
- Timber a permaculture farm yields every 15 minutes (§8.2).
- Most timber one cell can hold, \(B_{\max}\) (§8.4).
- Surface deposit size \(S_0\), and the ratio of 2 per level of depth (§8.5).
- Mutant damage taken (25%), derived from a target such as the share of mutants that reach the maker's time tower against a given defence (§10.10).
- Crystal cost of a time tower, which also caps crystal storage in city centers (§15.7).
- Hospital capacity (§10.9).
- Wall cost fraction \(\beta\) of tower cost (§5.2).
- How much each wild source holds, and whether any of it regrows (§8.1).
- Storage maximum of each resource building, and the city center's bare minimum (§8.1).
- Nonplayer market price-movement rate \(\lambda\) (§8.8).
- Time one spy takes to convert a unit, and a building (§12.3, §12.5).
- How much faster spies convert a defeated player's neutral units (§5.8).
- Tower cost constants \(C\), \(a\), \(H_0\), and the share of stone, timber, and metal (above level 7) in each level's cost (§4.2).
- Resource cost and production time of workers and of each soldier type (§11.1).
- Time a launch tower takes to build one glider (§13.7).
- Rate of a mutant's hits on structures (§10.10).
- Trigger range of a proximity mine (§12.4).
- Number and speed of time worms (§15.8).
- Time to dig a cube of soil and to mine a cube of stone, ore, and crystal (§6.2).
- Soil pile slope, 1 level per cell (§6.3).
- Human chain passing time, 0.5 s per cube (§6.2).
- Swimming speed of units escaping a flooded tunnel (§7.6).
- Cost of city centers and the time tower, and the population a city center houses (§5.8, §15.7).

## Technical decisions

- Cell-to-cell water flow rule, chosen by measured speed in Phase 4 (§7.1).

- Default keys for control groups, since the number keys select view levels (§18.5).

- Network library and online platform services: matchmaking, accounts, store integration (§19.6, Phase 12).

## Technical values

- Tick rate, 20 per second (§19.4).
- Snapshot intervals, 10 s for the last 10 minutes and 60 s before that (§19.5).
- Water and terrain update interval (§19.4).

---

# 22. GAME IDENTITY AND DESIGN SUMMARY

Undermine Time is a strategy game about the consequences of modifying a shared physical world.

Its defining systems are interconnected:

- Towers create vertical fortifications, housing capacity, firing range, and aerial launch platforms.
- Walls connect towers and gates into defensive networks above and below ground.
- Gates limit which combined units can leave a fortification, and cost as much as towers of equal height.
- Balanced siege brutes convert into ladders and stack up to 13 levels; units climb over one at a time under tower fire.
- Siege brutes, units with one soldier of each type, break walls and towers and shrug off tower fire. Ladders suit raids; breaches, sized by the brute that made them, suit full assaults.
- Sight grows by one cell per level of elevation. The map starts black, and fog shows only what was last seen.
- Intelligence counts each enemy unit a player has seen and recommends a counter army, so hidden troops lead it to wrong answers.
- Excavation creates tunnels but also produces displaced material.
- Spoil changes the surface and must be managed.
- Water follows gravity through channels and tunnels.
- Sluice gates let the owner route water in one action and hold water upstream when closed.
- Water channels improve logistics but can be exploited by opponents.
- Drained channels create temporary muddy terrain.
- Undermining removes structural support and can collapse buildings.
- Farms can be intensified at the cost of long-term soil fertility.
- Forestry can provide renewable timber.
- Mining consumes finite deposits.
- Recycling recovers materials with losses.
- Barracks, the combining center, and the university stacked on it determine military capabilities.
- Combining centers create combined units and are the only place to forge siege brutes.
- Each soldier unit wears a torso symbol whose paint-mixed colour and blended shape state its make-up, on greyscale ground that grows lighter with elevation.
- Units merge in the field at twice the forging time of 10 s per soldier, guided by intelligence. Units also split. A merge of more than 6 soldiers makes a hard-to-kill mutant that crosses any terrain and smashes its way home to destroy its maker's city centers and time tower.
- City centers and the time tower anchor a zone of control. A player who loses them all opens their land to enemy building, and an enemy who builds a time tower on the ruins of theirs eliminates them.
- Three base types form a cycle: Ranged beats Melee, Melee beats Magic, Magic beats Ranged. Each type resists the damage of the type it beats.
- Merged units of up to 6 soldiers add up hit points, attacks, and stacked resistances. Up to 3 soldiers the larger unit always wins; from 4 soldiers up a smaller counter unit can beat a larger one.
- Spies pass as enemy workers, can even take the enemy's orders, see twice as far as workers, and infiltrate, convert, sabotage, and temporarily appropriate enemy production.
- Gliders provide aerial deployment, but require tower investment and are vulnerable to sufficiently tall enemy towers.
- Time Crystals allow players to reverse events, while opponents can contest those reversals.

The battlefield is not a static board. It is an evolving system of terrain, structures, materials, water, logistics, units, and time.

**The central premise of Undermine Time is that players do not merely fight over territory. They engineer the conditions under which territory can be occupied, defended, supplied, attacked, and ultimately transformed.**

---

# 23. PARAMETER TABLE

Every number the rules use, in one place. Status: **settled** means decided by design; **provisional** means decided but expected to change in playtesting; **open** means no value yet (§21). The defining section governs; this table must match it.

## World

| Parameter | Value | Status | Section |
|---|---|---|---|
| Terrain levels | 15, from −7 to +7 | settled | §3.1 |
| Cube | volume of one cell at one level | settled | §3.2 |
| Soil pile slope | at most 1 level above each neighbouring cell | provisional | §6.3 |
| Simulation ticks | 20 per second | provisional | §19.4 |

## Towers, walls, gates

| Parameter | Value | Status | Section |
|---|---|---|---|
| Tower cost to reach height \(H\) | \(C\left(e^{(H-H_0)/a}-1\right)\) | settled form; \(C\), \(a\), \(H_0\) open | §4.2 |
| Tower range and sight | \(6+h\) | settled | §4.3 |
| Tower housing | height + 1 | settled | §4.4 |
| Wall cost | \(\beta\) × tower cost at the same height | \(\beta\) open | §5.2 |
| Underground wall depth cost | \(C\left(e^{D/a}-1\right)\) on top of the surface cost | settled form | §5.3 |
| Gate cost | tower cost at the same height | settled | §5.5 |
| Gate opening and closing time | 1 s and 3 s | provisional | §5.5 |
| Under-attack window | 10 s since the last attack or seen ladder | settled | §5.5 |
| Unit height | \(1+\lfloor n/3\rfloor\) for \(n\) soldiers | settled | §5.5 |
| Ducking speed | \(v_0e^{-k}\): 37% for 1 soldier over, 14% for 2 | settled | §5.5 |
| Ladder reach | brute soldiers + 1 levels; stack of at most 12 brute soldiers, 13 levels | settled | §5.6 |
| Ladder climbing speed | hill speed: 90% up, 110% down | settled | §5.6 |
| Damage by ordinary units to structures | 25% | provisional | §5.7 |
| Siege brute damage to structures | full damage per complete Melee-Magic-Ranged set, 4× ordinary | provisional | §5.7 |
| Tower damage to siege brutes | 10% | provisional | §5.7 |
| Wall hit points | 1,400 per level | provisional | §5.7 |
| Wall repair time | 2× the time to breach it | provisional | §5.7 |
| Unwalled zone radius | 5 cells | settled | §5.8 |

## Digging, spoil, water

| Parameter | Value | Status | Section |
|---|---|---|---|
| Time to dig a cube of soil; to mine a cube of stone, ore, crystal | — | open | §6.2 |
| Cubes a worker carries | 1 | settled | §6.2 |
| Human chain | 1 worker per cell, one cube passed every 0.5 s | provisional | §6.2 |
| Flooded underground building | loses 20% of maximum hit points | settled | §6.6 |
| Movement in a filled channel | 2× land speed | settled | §7.3 |
| Movement in mud | 0.5× land speed | settled | §7.5 |
| Mud drying time | 90 s, banks first | settled | §7.5 |
| Flooded unit | 7 s without damage, then 10 hit points per second | settled | §7.6 |
| Swimming speed | — | open | §7.6 |
| Sluice discharge coefficient \(C_d\) | 0.6 | settled | §7.8 |
| Pump flow rate | — | open | §7.9 |

## Economy

| Parameter | Value | Status | Section |
|---|---|---|---|
| Farm yield factor | standard 1, intensive 2, permaculture 0.6 capped at 2 | settled | §8.2 |
| Fertility change | standard −1%, intensive −2%, permaculture +2% per minute | settled | §8.2 |
| Barren fertility | 0.1 | settled | §8.2 |
| Permaculture timber | every 15 minutes; amount open | open | §8.2 |
| Tree growth rate \(k\) | \(G F/30\) per minute; harvest age \(30/(GF)\) minutes | settled | §8.4 |
| Most timber per cell \(B_{\max}\) | — | open | §8.4 |
| Burned fertility | \(B/B_h\), \(B_h\approx0.25\,B_{\max}\) | settled | §8.4 |
| Forestry research multipliers | fertilization 1.39, irrigation 1.3, orchard seed 1.2, clones 1.4 | provisional | §8.4 |
| Deposit size at level \(-d\) | \(S_0\,2^d\); \(S_0\) open | provisional | §8.5 |
| Market price movement \(\lambda\) | — | open | §8.8 |

## Units

| Parameter | Value | Status | Section |
|---|---|---|---|
| Soldier hit points and damage, reference values | 100 hit points, 10 damage per second | provisional | §5.7 |
| Resistance \(r\) | 0.33 per soldier of the resisting type | settled | §10.2 |
| Range | \(4.6+0.4n\) cells for \(n\) soldiers | settled | §10.2 |
| Movement | 2 cells/s; 90% uphill, 110% downhill | settled | §10.5 |
| Sight | workers 5, spies 10, soldier units range + 1, empty buildings in the zone 5 | settled | §10.6 |
| Largest controllable unit | 6 soldiers | settled | §10.3 |
| Forging time | 10 s per soldier; field merge 2×, split 1× | settled | §10.8, §11.2 |
| Healing time | 90% of the unit's production time | settled | §10.9 |
| Hospital capacity | — | open | §10.9 |
| Mutant speed | 50% of walking speed on every terrain | settled | §10.10 |
| Mutant damage taken | 25% | provisional | §10.10 |
| Mutant hit on a structure | 1/3 of its maximum hit points | settled | §10.10 |

## Spies, gliders, time

| Parameter | Value | Status | Section |
|---|---|---|---|
| Spy cap | 3 | settled | §12.1 |
| Combo spy conversion speed | \(e^{n-1}\): 1×, 2.7×, 7.4× | settled | §12.1 |
| Spy against spy | 2× damage in own zone, 0.5× in the enemy's zone | provisional | §12.2 |
| Cloaking | 1 crystal per second | settled | §12.2 |
| Phasing | \(t(t+1)/2\) crystals for \(t\) seconds inside one solid | settled | §12.2 |
| Spy conversion time, units and buildings | — | open | §12.3, §12.5 |
| Spy explosive | 343 blast cubes per spy | settled | §12.4 |
| Glider cost | 25 timber, 25 food, 25 metal per soldier | provisional | §13.6 |
| Glider altitude step | 1 level per map-crossing time \(T\) | settled | §13.2 |
| Glider turn | 1 level per 90° turn | settled | §13.9 |
| Fall damage, every fall | 5% of maximum hit points per level | settled | §10.5 |
| Launch time | about 1 s | provisional | §13.7 |
| Retaking a tower | fight starts 10 s after the first unit enters | settled | §13.11 |
| Rewind cost | 1 crystal per second; counter 1 crystal per second | settled | §15.4 |
| Rewind pause | up to 5 s | settled | §15.4 |
| Time worm trigger | more than 5 minutes of rewinds within 10 minutes of match clock | settled | §15.8 |
| Time worm portals | last 100 s; 60 s grace; then 1% of maximum hit points per second since grace ended | settled | §15.8 |
| Number and speed of time worms | — | open | §15.8 |
| Snapshots | every 10 s for the last 10 minutes, every 60 s before | provisional | §19.5 |
| Water and terrain update interval | — | open | §19.4 |

## Values defined elsewhere

| Parameter | Value | Status | Section |
|---|---|---|---|
| Recycling recovery | \(1-1/e\approx63\%\) per cycle | settled | §8.7 |
| Combo spy work rate under disguise | \(n+1\) times a worker for \(n\) spies | settled | §12.1 |
| Spy ability crystals | 1 crystal per researched ability, carried by each new spy | settled | §12.2 |
| Stasis bomb | 1 crystal per second per cell of area | settled | §12.4 |
| Building conversion | 1 crystal per second of conversion, paid up front | settled | §12.5 |
| Mutant crystal need | 1 crystal per second from its making to its arrival | settled | §10.10 |
| Glider storage and launch queue | 1 glider per level of tower height | settled | §13.6 |
| Glider build time | — | open | §13.7 |
| Tower cost constants \(C\), \(a\), \(H_0\) | — | open | §4.2 |
| Worker and soldier cost and production time | — | open | §11.1 |
| Brute timber cost | — | open | §5.6 |
| Time tower crystal cost | — | open | §15.7 |
| City center cost and population | — | open | §5.8 |
| Storage maximum of each resource building; city center minimum | — | open | §8.1 |
| Amount in each wild source | — | open | §8.1 |
| Spy conversion speed against neutral units | — | open | §5.8 |
| Mutant hit rate on structures | — | open | §10.10 |
| Proximity mine trigger range | — | open | §12.4 |
| Tower, gate, sluice, and building hit points | — | open | §5.7 |
