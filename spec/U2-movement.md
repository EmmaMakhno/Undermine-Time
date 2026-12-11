# U2 Movement of units

## 1. Header

- Systems: `U-MOVE`
- GDD sections: §5.5, §10.5, §17.1
- Needs: F1-numbers-time-jobs.md, F2-state-snapshots.md, F3-parameters-match-setup.md, W1-terrain.md, U1-units.md
- Status: draft
- Version: 1

## 2. Function

This file states how a unit walks. A unit stands on one cell at a time and walks in steps to neighbouring cells; it walks 2 cells per second on flat ground whatever its size, slower uphill and in mud, faster downhill, and never across a cliff. A player orders units to a cell, and each unit finds a route there that accounts for the terrain as it is, searches again when its route closes, and stops on a cell that no other unit stands on. Enemy units block each other; a player's own units and its teammates' units walk through each other. A unit passes an opening, such as a gate, only if it is not taller than the opening, and a unit that ducks in an opening slows down and makes the units behind it wait. A unit whose ground gives way falls and loses hit points for a fall of 2 levels or more.

## 3. Coverage of the GDD

| GDD section | Sentence | Stated by |
|---|---|---|
| §5.5 | A gate is an opening in a wall through which units move. | Other file: `S6-gates-attack-alert.md` states the gate; U-MOVE.007 states how a unit passes an opening |
| §5.5 | Gate height \(G\) is the height of the opening, in levels. | Other file: `S6-gates-attack-alert.md` states the gate height |
| §5.5 | A player can build a gate in two ways: | Other file: `S6-gates-attack-alert.md` states the placement of a gate |
| §5.5 | Insert it into an existing wall segment. | Other file: `S6-gates-attack-alert.md` states the placement of a gate |
| §5.5 | Build it first as a standalone node, then connect walls to it, | Other file: `S6-gates-attack-alert.md` states the placement of a gate |
| §5.5 | A gate's height may exceed the height of the wall it sits in. | Other file: `S6-gates-attack-alert.md` states the gate height |
| §5.5 | The owner opens and closes a gate. | Other file: `S6-gates-attack-alert.md` states who opens and closes a gate |
| §5.5 | An open gate lets any unit pass, including enemy units, under | U-MOVE.002, U-MOVE.007 |
| §5.5 | A closed gate blocks every unit. | U-MOVE.002, U-MOVE.006 |
| §5.5 | An open gate is therefore a route into the owner's zone | Explanation: consequence of U-MOVE.002 and U-MOVE.007 for an open gate |
| §5.5 | A gate opens fast and closes slowly. | Other file: `S6-gates-attack-alert.md` states the opening time and the closing time |
| §5.5 | It closes in \(T_{\mathrm{close}}=3\) s (provisional) and opens in a third | Other file: `S6-gates-attack-alert.md` states the opening time and the closing time |
| §5.5 | The closing time is the number that testing tunes; the opening | Other file: `S6-gates-attack-alert.md` states the opening time and the closing time |
| §5.5 | The closing time is long enough that an enemy unit following | Other file: `S6-gates-attack-alert.md` states the opening time and the closing time |
| §5.5 | A gate cannot close while any unit is inside the opening. | Other file: `S6-gates-attack-alert.md` states the closing of a gate |
| §5.5 | Closing pauses and resumes once the opening is clear. | Other file: `S6-gates-attack-alert.md` states the closing of a gate |
| §5.5 | When the owner orders a gate to close, the owner's own units | Other file: `S6-gates-attack-alert.md` states how units leave a closing gate |
| §5.5 | Each unit leaves toward one side: | Other file: `S6-gates-attack-alert.md` states how units leave a closing gate |
| §5.5 | A unit with an order to go out continues out. | Other file: `S6-gates-attack-alert.md` states how units leave a closing gate |
| §5.5 | Otherwise, if the owner is under attack, the unit moves inward, | Other file: `S6-gates-attack-alert.md` states how units leave a closing gate |
| §5.5 | Otherwise, the unit continues in its current direction of travel. | Other file: `S6-gates-attack-alert.md` states how units leave a closing gate |
| §5.5 | A player is under attack while any enemy unit has attacked | Other file: `S6-gates-attack-alert.md` states the under-attack state |
| §5.5 | An attack on a wall counts only if one of the player's | Other file: `S6-gates-attack-alert.md` states the under-attack state |
| §5.5 | The same state triggers the attack alert (§18.8). | Other file: `S6-gates-attack-alert.md` states the under-attack state and the attack alert |
| §5.5 | Enemy units do not move aside. | Other file: `S6-gates-attack-alert.md` states the closing of a gate |
| §5.5 | An enemy unit in the opening stops the gate closing until | Other file: `S6-gates-attack-alert.md` states the closing of a gate |
| §5.5 | Consequence: a defender cannot shut the gate behind a sortie in | Explanation: consequence of the closing of a gate, which `S6-gates-attack-alert.md` states |
| §5.5 | The owner's own units never hold a gate open against a | Explanation: consequence of the closing of a gate and of the ducking factor of U-MOVE.013 |
| §5.5 | Under attack, units default to retreating inside, so a player who | Explanation: consequence of how units leave a closing gate, which `S6-gates-attack-alert.md` states |
| §5.5 | A gate of height \(G\) costs the same as a tower of | Other file: `S6-gates-attack-alert.md` states the cost of a gate |
| §5.5 | Each additional level of opening height therefore costs more than the | Explanation: consequence of the cost of a gate, which `S6-gates-attack-alert.md` states |
| §5.5 | A unit made of \(n\) merged soldiers (§10.3) has height: | Other file: `U1-units.md` states the unit height (U-UNIT.015, U-UNIT.017) |
| §5.5 | Height rises by 1 for every 3 soldiers merged. | Other file: `U1-units.md` states the unit height (U-UNIT.015) |
| §5.5 | A size of 1, or a size that is a multiple of 3, is a full size. | Other file: `U1-units.md` states the size class (U-UNIT.016, U-UNIT.017) |
| §5.5 | Every other size is an interim size. | Other file: `U1-units.md` states the size class (U-UNIT.016) |
| §5.5 | A unit of size \(n\) at a gate of height \(G\): | U-MOVE.007 |
| §5.5 | \(G<S(n)\): the unit cannot pass. | U-MOVE.006, U-MOVE.007 |
| §5.5 | \(G=S(n)\) and full size: the unit passes at normal speed. | U-MOVE.007, U-MOVE.010, U-MOVE.013 |
| §5.5 | \(G=S(n)\) and interim size: the unit ducks and passes at reduced speed. | U-MOVE.007, U-MOVE.013 |
| §5.5 | Units queued behind it wait, so the flow of units through | U-MOVE.024 |
| §5.5 | \(G>S(n)\): the unit passes at normal speed. | U-MOVE.007, U-MOVE.013 |
| §5.5 | An interim unit therefore moves at normal speed only through a | Explanation: consequence of U-MOVE.007 and the unit height of U-UNIT.015 |
| §5.5 | The largest unit that passes a gate of height \(G\) at normal | U-MOVE.007 |
| §5.5 | A unit with \(k\) soldiers more than \(n_G\) passes at: | U-MOVE.007, U-MOVE.010, U-MOVE.013 |
| §5.5 | One soldier over gives about 37% speed. | Explanation: a result of U-MOVE.013, rounded to whole percent; case 10 |
| §5.5 | Two soldiers over gives about 14% speed. | Explanation: a result of U-MOVE.013, rounded to whole percent; case 10 |
| §5.5 | Three soldiers over raises the unit's height above \(G\), so the unit | Explanation: consequence of U-MOVE.007 and the unit height of U-UNIT.015; case 9 |
| §5.5 | 1 \| 1 | U-MOVE.007, U-MOVE.013 |
| §5.5 | 2 \| 1 | U-MOVE.007, U-MOVE.013 |
| §5.5 | 3 \| 2 | U-MOVE.007, U-MOVE.013 |
| §5.5 | 4 \| 2 | U-MOVE.007, U-MOVE.013 |
| §5.5 | 5 \| 2 | U-MOVE.007, U-MOVE.013 |
| §5.5 | 6 \| 3 | U-MOVE.007, U-MOVE.013 |
| §5.5 | The formula \(v_0e^{-k}\) is the rule. | U-MOVE.013 |
| §5.5 | The percentages in this table and in the breach table of | Explanation: the results of U-MOVE.013, rounded to whole percent; case 10 |
| §5.5 | Consequence: merging trades mobility through the player's own fortifications for | Explanation: consequence of U-MOVE.007 and the unit height of U-UNIT.015 |
| §5.5 | A unit made of one melee, one ranged, and one magic soldier | U-MOVE.007 |
| §5.5 | A player who merges must build gates at least as tall | Explanation: consequence of U-MOVE.007 and of the cost of a gate, which `S6-gates-attack-alert.md` states |
| §5.5 | Interim-sized units clog narrow gates and slow every unit queued behind | Explanation: consequence of U-MOVE.013 and U-MOVE.024 |
| §10.5 | Units can travel by land, through tunnels, through channels where | U-MOVE.016, U-MOVE.017, U-MOVE.018 |
| §10.5 | Every unit moves 2 cells per second on flat ground, whatever | U-MOVE.009, U-MOVE.010, U-MOVE.023, U-MOVE.030 |
| §10.5 | A step to a neighbouring cell 1 level higher or lower | U-MOVE.003, U-MOVE.004, U-MOVE.005, U-MOVE.006, U-MOVE.027 |
| §10.5 | Going uphill a unit moves at | U-MOVE.011 |
| §10.5 | The two factors multiply to 1. | Explanation: a result of the two parameters of U-MOVE.011; case 3 |
| §10.5 | Over equal distances up and down, the average speed is | Explanation: a result of the two parameters of U-MOVE.011; case 3 |
| §10.5 | Each unit stands on one cell, whatever its size, and a | U-MOVE.001, U-MOVE.015, U-MOVE.020, U-MOVE.029 |
| §10.5 | A player's own units and its teammates' units pass through each | U-MOVE.008, U-MOVE.015, U-MOVE.024, U-MOVE.027 |
| §10.5 | Whether units larger than a given size take more than one | Question: Q-U2-002 |
| §10.5 | A unit whose ground is dug away, slides or caves in | U-MOVE.021 |
| §10.5 | A fall of 1 level does no damage (provisional). | U-MOVE.014 |
| §10.5 | A unit that falls or jumps 2 levels or more loses | U-MOVE.014 |
| §10.5 | The same rate applies to every fall: from a broken ladder | U-MOVE.014 |
| §10.5 | A unit jumps only from a wall top (§5.1); it never | U-MOVE.005, U-MOVE.006 |
| §10.5 | Climbing a ladder has its own speed (§5.6). | Other file: `U7-siege-brutes.md` states the ladder and its climbing speed |
| §10.5 | Movement must account for terrain state. | U-MOVE.018, U-MOVE.019, U-MOVE.021, U-MOVE.022, U-MOVE.024, U-MOVE.025, U-MOVE.026, U-MOVE.027, U-MOVE.028 |
| §10.5 | Ordinary land, mud and water have different movement speeds (§7.3, | U-MOVE.009, U-MOVE.010, U-MOVE.011, U-MOVE.012 |
| §17.1 | Land transport is the baseline transportation system. | Explanation: an overview of §17; this file states movement on land |
| §17.1 | It is affected by terrain and surface conditions. | U-MOVE.011, U-MOVE.012 |
| §17.1 | Ordinary ground has the baseline movement and carrying characteristics. | U-MOVE.010 |
| §17.1 | Mud reduces movement speed to half the normal land value. | U-MOVE.012 |
| §17.1 | Trade carriers travel as wagons on land, at 125% of the | Other file: `E5-market.md` states the trade carrier and its speed |

## 4. State

| Name | Type | Unit | Range | Start | Kind |
|---|---|---|---|---|---|
| `unit.cell_x` | whole number (F-FIX.001), one for each unit: the column number of the cell of its place | cells | 0 to `terrain.map_width` minus 1 | set by the rule that creates the unit (U-MOVE.001, F-STATE.010) | reversible |
| `unit.cell_y` | whole number (F-FIX.001), one for each unit: the row number of the cell of its place | cells | 0 to `terrain.map_height` minus 1 | set by the rule that creates the unit (U-MOVE.001, F-STATE.010) | reversible |
| `unit.level` | whole number (F-FIX.001), one for each unit: the level of its place | levels | the terrain elevations of W-TERRAIN.009 | set by the rule that creates the unit (U-MOVE.001, F-STATE.010) | reversible |
| `unit.next_x` | whole number (F-FIX.001), one for each unit: the column number of the cell of its next place | cells | 0 to `terrain.map_width` minus 1 | `unit.cell_x` (U-MOVE.001) | reversible |
| `unit.next_y` | whole number (F-FIX.001), one for each unit: the row number of the cell of its next place | cells | 0 to `terrain.map_height` minus 1 | `unit.cell_y` (U-MOVE.001) | reversible |
| `unit.next_level` | whole number (F-FIX.001), one for each unit: the level of its next place | levels | the terrain elevations of W-TERRAIN.009 | `unit.level` (U-MOVE.001) | reversible |
| `unit.step_progress` | fixed-point number (F-FIX.002), one for each unit: the part of its step that it has walked | cells | 0 or more | 0 (U-MOVE.001) | reversible |
| `unit.route` | list (F-STATE.007) of places, each a column number, a row number and a level, three whole numbers (F-FIX.001); one for each unit: the places that it walks through after its next place, in the order of its steps | none | places of cells of the map | the empty list (U-MOVE.001) | reversible |
| `unit.route_cut` | one of: true, false; one for each unit: whether the search that gave its route was cut (U-MOVE.027) | none | true or false | false (U-MOVE.001) | reversible |
| `unit.move_order` | one of: none, move, room; one for each unit | none | none, move or room | none (U-MOVE.001) | reversible |
| `unit.goal_x` | whole number (F-FIX.001), one for each unit: the column number of the goal of its last command `move` | cells | 0 to `terrain.map_width` minus 1 | `unit.cell_x` (U-MOVE.001) | reversible |
| `unit.goal_y` | whole number (F-FIX.001), one for each unit: the row number of the goal of its last command `move` | cells | 0 to `terrain.map_height` minus 1 | `unit.cell_y` (U-MOVE.001) | reversible |

## 5. Rules

### U-MOVE.001

A place is a cell together with a level. Each unit has a place, the cell with the column number `unit.cell_x` and the row number `unit.cell_y` at the level `unit.level`, and a next place, the cell with the column number `unit.next_x` and the row number `unit.next_y` at the level `unit.next_level`. A unit whose next place differs from its place is in a step from its place to its next place. A unit whose next place equals its place stands on its place. Each unit is in one cell, whatever its size. A rule that creates a unit (F-STATE.010) states its place, and the unit receives its place as its next place, `unit.step_progress` 0, `unit.route` the empty list, `unit.route_cut` false, `unit.move_order` none, and as `unit.goal_x` and `unit.goal_y` the column number and the row number of the cell of its place.

Origin: GDD §10.5
Question: Q-U2-002

### U-MOVE.002

The ground place of a cell of the map is the place of that cell at its terrain elevation (W-TERRAIN.009). The ground place of a cell is open unless a rule of another rule file closes the cell to units: a building (`S1-buildings.md`), a tower (`S2-towers.md`), a wall segment (`S3-walls.md`) or a closed gate (§5.5). A cell outside the map (W-TERRAIN.019) has no place, so no step leads into it.

Origin: GDD §10.5, §5.5

### U-MOVE.003

The neighbouring cells of a cell are the cells of the map whose column number and whose row number each differ from those of the cell by at most 1, without the cell itself. A rule of this file that goes through the neighbouring cells of a cell takes them in ascending row number and, within one row, in ascending column number (F-STATE.009). A step whose two cells differ both in their column numbers and in their row numbers is a diagonal step.

Origin: GDD §10.5
Question: Q-U2-001

### U-MOVE.004

The length of a step is a fixed-point number of cells (F-FIX.002). It is the fixed-point number of the whole number 1 (F-FIX.020) for a step that is not a diagonal step, and for a diagonal step it is the square root (F-FIX.014) of the fixed-point number of the whole number 1 plus 1.

Origin: GDD §10.5
Question: Q-U2-001

### U-MOVE.005

A step from a place to another place is within the step limit if the difference of the levels of the two places, taken without its sign, is at most param:unit.move.step_levels_max. A larger difference is a cliff, and no step crosses it, upward or downward.

Origin: GDD §10.5

### U-MOVE.006

A step of a unit from a place A to a place B is possible if all of these hold: (a) the cell of B is a neighbouring cell of the cell of A (U-MOVE.003); (b) B is the ground place of its cell, and that ground place is open (U-MOVE.002); (c) the step from A to B is within the step limit (U-MOVE.005); (d) if the step is a diagonal step, each of the two cells that are neighbouring cells of both the cell of A and the cell of B has an open ground place, and the step from A to that ground place is within the step limit; (e) if the cell of B is an opening, the unit height of the unit is not above its opening height (U-MOVE.007). A unit starts no step that is not possible (U-MOVE.024), and a route search adds no such step to a route (U-MOVE.027).

Origin: GDD §10.5, §5.5
Question: Q-U2-001

### U-MOVE.007

An opening is a cell that a rule of another rule file makes an opening and gives an opening height G, a whole number of levels: the cell of a gate (§5.5), of a tunnel (`X1-digging-tunnels.md`) or of a breach (§5.7). Passing rule: a unit can step into an opening only if its unit height (U-UNIT.015, U-UNIT.017) is not above G (U-MOVE.006). The value n_G is the largest size n from 1 to param:unit.size.soldiers_max for which a soldier unit of size n has full size (U-UNIT.016) and a unit height that is not above G, and 0 if no size has both. The ducking count of a unit in that opening is its size (U-UNIT.004) minus n_G, and 0 if this difference is below 0. A unit ducks in an opening if its ducking count in that opening is above 0.

Origin: GDD §5.5, §6.1

### U-MOVE.008

A unit holds its place and its next place. An enemy unit of a unit is a unit whose owner (U-UNIT.002) is an enemy of the owner of that unit (F-SETUP.009). A unit of the same owner, or of a teammate of the owner, is no enemy unit.

Origin: GDD §10.5

### U-MOVE.009

A step from a place A to a place B has two halves: the cell of the first half is the cell of A, and the cell of the second half is the cell of B. A unit in a step is in the first half of its step while twice `unit.step_progress` is below the length of the step (U-MOVE.004), and in the second half otherwise.

Origin: GDD §10.5, §17.1

### U-MOVE.010

The amount per tick of a half of a step of a unit is a fixed-point number of cells. It is the rate in cells per second that is the product of param:unit.move.speed, the hill factor of the step (U-MOVE.011), the mud factor of the half (U-MOVE.012) and every movement factor that a rule of another rule file states for that half, converted to an amount per tick by part (a) of F-TICK.004. A movement factor of another rule file is a parameter: the water speed of `W3-channels.md` is one. If the cell of the half is an opening, the amount per tick is then multiplied by the ducking factor of the unit in that opening (U-MOVE.013) by F-FIX.005. The size of the unit changes the amount per tick only through the ducking factor. The flat amount is the amount per tick of a half for which every factor is 1.

Origin: GDD §10.5, §17.1

### U-MOVE.011

The hill factor of a step from a place A to a place B is param:unit.move.uphill_percent if the level of B is above the level of A, param:unit.move.downhill_percent if it is below the level of A, and 1 if the two levels are equal. In a half of a step for which a rule of another rule file states the water speed (`W3-channels.md`), the hill factor is 1.

Origin: GDD §10.5
Question: Q-U2-003
Question: Q-U2-006

### U-MOVE.012

The mud factor of a half of a step is param:unit.move.mud_factor if `terrain.surface_condition` of the cell of the half is mud, and 1 otherwise.

Origin: GDD §17.1, §10.5

### U-MOVE.013

The ducking factor of a unit in an opening is the exponential (F-FIX.012) of the fixed-point number (F-FIX.020) of 0 minus the ducking count of the unit in that opening (U-MOVE.007).

Origin: GDD §5.5, §6.1

### U-MOVE.014

When a rule states that a unit falls a count L of levels, and L is above param:unit.fall.free_levels, that rule deals the unit damage without a damage type (U-UNIT.013). The damage is the exact product of L, the exact value of the decimal text of param:unit.fall.damage_percent divided exactly by one hundred, and the maximum hit points of the unit (U-UNIT.007), rounded once to a fixed-point number by F-FIX.019. A fall of at most param:unit.fall.free_levels levels deals no damage. The rule holds for every fall: the fall of U-MOVE.021, and the falls that rules of other rule files state, a jump from a wall top (`S3-walls.md`), a fall from a broken ladder (`U7-siege-brutes.md`) and a glider hitting a wall (`G1-gliders-anti-air.md`). It is evaluated as a part of the rule that states the fall, in the step of that rule.

Origin: GDD §10.5, §5.1

### U-MOVE.015

When a rule of this file evaluates this rule for a unit, `unit.move_order` of the unit changes in this way. (a) If another unit stands on the place of the unit, `unit.move_order` becomes room. (b) Otherwise, if the rule that evaluates this rule is U-MOVE.023, `unit.move_order` is move and `unit.route_cut` is true, `unit.move_order` stays move. (c) Otherwise `unit.move_order` becomes none. The rule is evaluated as a part of the rule that evaluates it, in the step of that rule.

Origin: GDD §10.5
Question: Q-U2-008

### U-MOVE.016

In `step_commands`, a command `move` whose goal is a cell outside the map (W-TERRAIN.019) is rejected, and no state value changes.

Origin: GDD §10.5

### U-MOVE.017

In `step_commands`, when a command `move` that U-MOVE.016 does not reject is applied, the units of the command are the units that exist, whose identifier the argument `units` names and whose owner is the player who gave the command. Each such unit counts once, however often the argument names it, and an identifier that names no such unit is left out. For each unit of the command, `unit.move_order` becomes move, and `unit.goal_x` and `unit.goal_y` become the column number and the row number of the goal.

Origin: GDD §10.5

### U-MOVE.018

In `step_commands`, after U-MOVE.017, each unit of the command receives a route, one unit after another in ascending order of their identifiers (F-STATE.011). The start of the route of a unit is its next place. The first unit of the command is the lead unit, and its route is the result of a route search (U-MOVE.027) from its start toward the goal with the node limit param:unit.route.node_max. Every other unit makes a join search if the route search of the lead unit reached the goal, the route of the lead unit holds at least one place, and the unit height of the unit is not above the unit height of the lead unit. The join place is the place of the route of the lead unit at the position param:unit.route.join_step_count, counted from 1, or the last place of that route if it holds fewer places. The join search is a route search from the start of the unit toward the cell of the join place, with the join place as its only target and the node limit param:unit.route.join_node_max. If the join search reaches the join place, the route of the unit is the route of the join search followed by the places of the route of the lead unit after the join place, and the route counts as not cut. In every other case the route of the unit is the result of its own route search toward the goal with the node limit param:unit.route.node_max. `unit.route` becomes the route of the unit, and `unit.route_cut` becomes true if the search that gave the route was cut and false otherwise. If the route is empty and the unit stands, U-MOVE.015 is evaluated for the unit.

Origin: GDD §10.5
Question: Q-U2-004

### U-MOVE.019

In `step_behaviour`, each unit whose `unit.move_order` is move, which stands and whose `unit.route` is empty receives a new route, one unit after another in ascending order of their identifiers: the result of a route search (U-MOVE.027) from its place toward the cell with the column number `unit.goal_x` and the row number `unit.goal_y`, with the node limit param:unit.route.node_max. `unit.route` becomes that route, and `unit.route_cut` becomes true if the search was cut and false otherwise. If the route is empty, U-MOVE.015 is evaluated for the unit.

Origin: GDD §10.5
Question: Q-U2-005

### U-MOVE.020

In `step_behaviour`, after U-MOVE.019, each unit whose `unit.move_order` is room, which stands and whose `unit.route` is empty makes a room search, one unit after another in ascending order of their identifiers. A room search is the route search of U-MOVE.027 from the place of the unit with the node limit param:unit.route.node_max and with three differences: its targets are the places that no other unit holds (U-MOVE.008); the estimate of every place is 0; and a search that reaches no target gives no route. `unit.route_cut` becomes true if the search was cut and false otherwise. If the search reaches a target, `unit.route` becomes the route to it, and U-MOVE.015 is evaluated for the unit if the route is empty. If the search reaches no target, `unit.move_order` becomes none.

Origin: GDD §10.5
Question: Q-U2-008

### U-MOVE.021

In `step_movement`, for each unit, one unit after another in ascending order of their identifiers, with E the terrain elevation of the cell of its place (W-TERRAIN.009): (a) if `unit.level` is above E, the unit falls: `unit.level` becomes E, `unit.next_level` becomes E too if the unit stands, and U-MOVE.014 is evaluated for a fall of the count of levels by which `unit.level` was above E; (b) if `unit.level` is below E, `unit.level` becomes E, and `unit.next_level` becomes E too if the unit stands; the unit takes no damage. The rule does not hold for a unit that a rule of another rule file holds at a place that is no ground place: on a wall top, on a ladder, in a tunnel or in a tower.

Origin: GDD §10.5
Question: Q-U2-007

### U-MOVE.022

In `step_movement`, after U-MOVE.021, for each unit in a step, one unit after another in ascending order of their identifiers: `unit.next_level` becomes the terrain elevation of the cell of its next place (W-TERRAIN.009). Then, if the step from its place to its next place is not possible for the unit (U-MOVE.006), the step is broken off: the next place of the unit becomes its place, `unit.step_progress` becomes 0 and `unit.route` becomes the empty list.

Origin: GDD §10.5
Question: Q-U2-005

### U-MOVE.023

In `step_movement`, after U-MOVE.022, for each unit in a step, one unit after another in ascending order of their identifiers: `unit.step_progress` rises by the amount per tick (U-MOVE.010) of the half of the step in which the unit is before the rise (U-MOVE.009). If `unit.step_progress` is then not below the length of the step (U-MOVE.004), the unit completes the step: its place becomes its next place, and `unit.step_progress` becomes `unit.step_progress` minus the length of the step. If the unit has completed the step and `unit.route` is empty, U-MOVE.015 is evaluated for the unit.

Origin: GDD §10.5, §17.1

### U-MOVE.024

In `step_movement`, after U-MOVE.023, for each unit that stands, one unit after another in ascending order of their identifiers: if `unit.route` is empty, `unit.step_progress` becomes 0. Otherwise, with B the first place of `unit.route`: (a) if the step from the place of the unit to B is not possible for the unit (U-MOVE.006), or an enemy unit holds B (U-MOVE.008), `unit.route` becomes the empty list and `unit.step_progress` becomes 0; (b) otherwise, if the cell of B is an opening and another unit that ducks in that opening (U-MOVE.007) holds B, the unit waits: `unit.route` keeps its places and `unit.step_progress` becomes 0; (c) otherwise the unit starts a step: its next place becomes B, B leaves `unit.route`, and `unit.step_progress` keeps its value.

Origin: GDD §10.5, §5.5
Question: Q-U2-005
Question: Q-U2-009

### U-MOVE.025

The step time of a unit for a step from a place P to a place Q is a fixed-point number of ticks: the quotient (F-FIX.006) of half the length of the step and the amount per tick of the first half of the step, plus the quotient of half the length and the amount per tick of the second half (U-MOVE.009, U-MOVE.010), with the factors that hold when the route search reads the step time. Half the length is half the exact value of the length (U-MOVE.004), rounded to a fixed-point number by F-FIX.019.

Origin: GDD §10.5

### U-MOVE.026

The octile distance from one cell to another cell is a fixed-point number of cells. With a the larger and b the smaller of the difference of their column numbers and the difference of their row numbers, each taken without its sign, it is the fixed-point number (F-FIX.020) of a minus b, plus the product (F-FIX.005) of b and the length of a diagonal step (U-MOVE.004). The estimate of a place toward a cell is a fixed-point number of ticks: the exact product of the octile distance from the cell of the place to that cell and the exact value of the decimal text of param:unit.route.estimate_weight_percent divided exactly by one hundred, divided exactly by the flat amount (U-MOVE.010), and rounded once to a fixed-point number by F-FIX.019.

Origin: GDD §10.5
Question: Q-U2-004

### U-MOVE.027

A route search of a unit from a start place toward a goal cell, with a node limit N, finds a route: a list of places in the order of the steps that lead to them, the first place one step from the start place. The search keeps an open list and a closed list of places. Each place of the open list has a time g, a fixed-point number of ticks; its estimate h toward the goal cell (U-MOVE.026); and a parent place. At first the open list holds the start place with the time 0, and the closed list is empty. The search then repeats these parts. (a) If the open list is empty, the search ends. (b) The place P of the open list with the smallest sum of g and h leaves the open list and enters the closed list; among places with equal sums, the place with the smallest h is taken, then the one with the smallest row number, then the smallest column number, then the smallest level. (c) If P is a target, the search has reached it and ends; a target is the ground place of the goal cell, unless the rule that makes the search states other targets. (d) If the closed list then holds N places, the search is cut and ends. (e) For each neighbouring cell of the cell of P (U-MOVE.003) whose ground place Q is not in the closed list, for which the step from P to Q is possible for the unit (U-MOVE.006) and which no enemy unit of the unit holds (U-MOVE.008): the time of Q through P is g of P plus the step time of the unit from P to Q (U-MOVE.025). If Q is not in the open list, Q enters the open list with this time, its estimate and the parent P; if Q is in the open list with a time above this time, Q receives this time and the parent P. If the search reached a target, its route is the list of the places from the start place to the target through their parents, without the start place. U-MOVE.028 states the route of a search that reached no target. A route search is evaluated as a part of the rule that makes it, in the step of that rule, and changes no state value.

Origin: GDD §10.5
Question: Q-U2-004

### U-MOVE.028

The route of a route search toward a goal cell that reached no target, other than a room search (U-MOVE.020), leads to the place of the closed list with the smallest octile distance from its cell to the goal cell (U-MOVE.026); among places with equal distances, the place with the smallest time g is taken, then the one with the smallest row number, then the smallest column number, then the smallest level. The route is the list of the places from the start place to that place through their parents, without the start place; it is the empty list if that place is the start place.

Origin: GDD §10.5
Question: Q-U2-005

### U-MOVE.029

The centre of a unit, its position between the middles of two cells, is a point given by two fixed-point numbers of cells, x and y. Here c and r are the column number and the row number of the cell of its place, c' and r' those of the cell of its next place, q is the quotient (F-FIX.006) of `unit.step_progress` and the length of the step (U-MOVE.004) for a unit in a step and 0 for a unit that stands, and one half is the fixed-point number whose raw value is half the raw value of the fixed-point number 1. Then x is the fixed-point number of c (F-FIX.020), plus one half, plus the product (F-FIX.005) of the fixed-point number of c' minus c and q; and y is the fixed-point number of r, plus one half, plus the product of the fixed-point number of r' minus r and q. The centre is computed when a rule reads it and is no state value.

Origin: GDD §10.5

### U-MOVE.030

The build fails and produces no program if one of these holds: (a) the decimal text of param:unit.move.step_levels_max, param:unit.fall.free_levels, param:unit.route.node_max, param:unit.route.join_step_count or param:unit.route.join_node_max holds a decimal point, so that the build does not read it as a whole number (F-FIX.021); (b) the exact value of the decimal text of param:unit.move.speed, param:unit.move.uphill_percent, param:unit.move.downhill_percent or param:unit.move.mud_factor is 0 or below 0; (c) param:unit.move.step_levels_max or param:unit.fall.free_levels is below 0, or the exact value of the decimal text of param:unit.fall.damage_percent or of param:unit.route.estimate_weight_percent is below 0; (d) param:unit.route.node_max, param:unit.route.join_step_count or param:unit.route.join_node_max is below 1; (e) the flat amount (U-MOVE.010) is 0.

Origin: GDD §10.5

## 6. Parameters

- param:unit.move.speed
- param:unit.move.uphill_percent
- param:unit.move.downhill_percent
- param:unit.move.mud_factor
- param:unit.move.step_levels_max
- param:unit.size.soldiers_max
- param:unit.fall.damage_percent
- param:unit.fall.free_levels
- param:unit.route.estimate_weight_percent
- param:unit.route.node_max
- param:unit.route.join_step_count
- param:unit.route.join_node_max

## 7. Commands and events

### Command: `move`

- Given by: a player, for units that it owns (U-MOVE.017)
- Arguments: `units`, a list of unit identifiers, each a whole number (F-FIX.001), with any count of entries; `goal`, a cell given by a column number and a row number, two whole numbers (F-FIX.001)
- Rejected by: U-MOVE.016

## 8. Interactions

This file has no interaction.

## 9. Tests

A probe, a test parameter file and "raw" in a name are those that section 9 of `F1-numbers-time-jobs.md` defines. A test build and the start of a case are those that section 9 of `F2-state-snapshots.md` defines: the match has 2 players, with the player numbers 0 and 1, and no thing exists before the first probe of a case. A case that names no parameter file builds the program with the test parameter file in which the case names no entry; the entries that this file cites have the same values in it as in `params.toml`.

**The map and the units of a case.** The map has the width and the height that the case states (W-TERRAIN.004, W-TERRAIN.005). The text x_y names the cell with the column number x and the row number y. Where a case states nothing else, every cell has the terrain elevation 0 and the surface condition ordinary, no cell is closed to units and no cell is an opening, and the players 0 and 1 hold `war` toward each other (F-SETUP.009). "Teammates" in a case means that the players 0 and 1 hold `alliance` toward each other. A case writes a unit as its name, its soldiers and its cell: "A, 2 Melee, on 1_1". A unit of a case is a soldier unit of the player 0 with its maximum hit points (U-UNIT.007), unless the case states another owner or a worker.

**The probes of this file.** The rules of other files that create units, change the terrain, close cells, make openings, state the water speed and state falls do not exist yet or are not part of a test build (`P1-production-combining.md`, `X1-digging-tunnels.md`, `W4-soil.md`, `S1-buildings.md`, `S3-walls.md`, `S6-gates-attack-alert.md`, `W3-channels.md`). The cases use probes in their place. (a) The terrain probe is evaluated in `step_work` of the tick 1 for the terrain of the start, and in `step_terrain` of a tick that the case names for a change. It removes the ground cubes of a cell from the top down (W-TERRAIN.012) or adds soil from the bottom up (W-TERRAIN.013) until the terrain elevation of the cell is the level that the case states. (b) The mud probe is evaluated in `step_work` of the tick 1, after the terrain probe, and sets `terrain.surface_condition` of the cells that the case names to mud. (c) The creating probe is evaluated in `step_work` of the tick 1, after the mud probe. It creates the units that the case lists, one after another in the order of the case, each with the next letter of the alphabet as its name, from A, so that the identifiers of A, B, C rise in this order; each unit has the ground place of its cell as its place (U-MOVE.001). (d) The structure probe closes the cells that the case names to units and makes the cells that the case names openings with the opening height that the case states, from the tick 1 on (U-MOVE.002, U-MOVE.007). (e) The water probe states, for every half of a step whose cell the case names as a cell of water, a movement factor with the value of the entry `unit.move.water_factor` of the parameter file, as the water speed of `W3-channels.md` (U-MOVE.010, U-MOVE.011). (f) The fall probe is evaluated in `step_combat` of the tick 2 and states, one after another in the order of the case, that a unit falls the count of levels that the case states (U-MOVE.014). (g) A command of a case reaches the server with the stamp that the case states (F-TICK.033) and is applied in `step_commands` of the tick with that number.

**What a test reads.** A value named "after the tick n" is read after `step_snapshot` of the tick n. cell_x_of_a, cell_y_of_a, level_of_a, next_x_of_a, next_y_of_a, progress_raw_of_a, goal_x_of_a and goal_y_of_a are `unit.cell_x`, `unit.cell_y`, `unit.level`, `unit.next_x`, `unit.next_y`, the raw value of `unit.step_progress`, `unit.goal_x` and `unit.goal_y` of the unit A. route_places_of_a is the count of places of `unit.route`. planned_places_of_a is that count plus 1 if A is in a step; planned_cell_x_i_of_a and planned_cell_y_i_of_a are the column number and the row number of the i-th of the planned places, counted from 1, where the next place of A comes first if A is in a step and the places of `unit.route` follow. move_order_of_a is 0 for none, 1 for move and 2 for room. route_cut_of_a is 1 for true and 0 for false. hit_points_raw_of_a is the raw value of `unit.hit_points`, and lost_fraction_of_a is the maximum hit points of A minus its hit points, divided by its maximum hit points. A tick "in which" a unit reaches a cell or starts a step is the first tick after which the value shows it, and arrival_tick_of_a is the first tick after which A stands on the cell that the case names. step_possible_to_x_y is 1 if the step of A from its place to the ground place of the cell x_y is possible (U-MOVE.006) and 0 if not; passes_size_n_height_g is the same for the step of a unit of n Melee soldiers from 0_0 into the opening 1_0 of the opening height g. length_raw_to_x_y is the raw value of the length of the step from the place of A to the ground place of x_y (U-MOVE.004), and neighbouring_cells_of_x_y the count of neighbouring cells of x_y (U-MOVE.003). A name that holds amount_raw is the raw value of the amount per tick (U-MOVE.010) of the half of a step that the case names, and a name that holds step_time_raw or estimate_raw is the raw value of the step time (U-MOVE.025) or of the estimate (U-MOVE.026) that the case names. ducking_soldiers_size_n_height_g is the ducking count (U-MOVE.007), and ducking_factor_raw the raw value of the ducking factor (U-MOVE.013). centre_x_raw_of_a and centre_y_raw_of_a are the raw values of x and y of the centre of A (U-MOVE.029). In a case of the build, build_failures is 1 if the build fails and produces no program, and 0 if it produces a program. A speed is an amount per tick multiplied exactly by param:sim.tick.rate, in cells per second, and a percentage of the flat speed is the ratio of an amount to the flat amount times 100. A number that the GDD states is compared with the result of the rules after that result is rounded by the default rounding (F-FIX.004) to the count of decimal places that the GDD writes; a name that holds whole_percent or speed_percent is rounded to whole percent in the same way.

### Case 1: every unit walks at the same speed on flat ground

- Rules: U-MOVE.009, U-MOVE.010
- Start: a map of 4 by 1 cells; A, 1 Melee, on 0_0; B, 6 Melee, on 1_0; C, a worker, on 2_0
- Action: the test reads the amount per tick of the first half of a step of each unit to the cell east of it
- Expected: flat_amount_raw_of_a = 429496730; computed U2.py
- Expected: flat_amount_raw_of_b = 429496730; computed U2.py
- Expected: flat_amount_raw_of_c = 429496730; computed U2.py
- Expected: flat_speed_of_a = 2 cells per second; computed U2.py

### Case 2: a unit walks three cells on flat ground

- Rules: U-MOVE.001, U-MOVE.015, U-MOVE.017, U-MOVE.018, U-MOVE.023, U-MOVE.024
- Start: a map of 6 by 3 cells; A, 1 Melee, on 1_1
- Action: the player 0 gives the command `move` with the units A and the goal 4_1 and the stamp 2; the ticks up to 33 are computed
- Expected: route_places_of_a_after_tick_2 = 2; computed U2.py
- Expected: move_order_of_a_after_tick_2 = 1; computed U2.py
- Expected: cell_x_of_a_after_tick_11 = 1; computed U2.py
- Expected: cell_x_of_a_after_tick_12 = 2; computed U2.py
- Expected: progress_raw_of_a_after_tick_12 = 4; computed U2.py
- Expected: cell_x_of_a_after_tick_31 = 3; computed U2.py
- Expected: cell_x_of_a_after_tick_32 = 4; computed U2.py
- Expected: progress_raw_of_a_after_tick_32 = 0; computed U2.py
- Expected: move_order_of_a_after_tick_32 = 0; computed U2.py

### Case 3: the hill speeds

- Rules: U-MOVE.010, U-MOVE.011
- Start: a map of 3 by 1 cells; 0_0 at the level −1, 1_0 at the level 0, 2_0 at the level 1; A, 1 Melee, on 1_0
- Action: the test reads the amount per tick of the first half of the step of A to 2_0 (uphill) and to 0_0 (downhill), the speeds and the percentages of the flat speed. The product of the hill factors is the product of the two amounts divided by the square of the flat amount, rounded to whole. The average is the speed over equal distances up and down: twice the product of the two amounts divided by their sum. The last value is the count of cells on flat ground that A walks in the time of 10 cells uphill and 10 cells downhill, rounded to 2 decimal places
- Expected: uphill_amount_raw = 265428979; computed U2.py
- Expected: downhill_amount_raw = 694925708; computed U2.py
- Expected: uphill_speed = 1.236 cells per second; GDD §10.5
- Expected: downhill_speed = 3.236 cells per second; GDD §10.5
- Expected: uphill_percent_of_flat_speed = 61.8; GDD §10.5
- Expected: downhill_percent_of_flat_speed = 161.8; GDD §10.5
- Expected: product_of_the_hill_factors = 1; GDD §10.5
- Expected: average_percent_of_flat_speed = 89.4; GDD §10.5
- Expected: average_speed = 1.789 cells per second; GDD §10.5
- Expected: flat_cells_in_the_time_of_ten_cells_up_and_down = 22.36 cells; computed U2.py

### Case 4: two levels up and two levels down in steps of one level

- Rules: U-MOVE.005, U-MOVE.011, U-MOVE.023
- Start: a map of 4 by 2 cells; 1_0 and 1_1 at the level 1, 2_0, 2_1, 3_0 and 3_1 at the level 2; A, 1 Melee, on 0_0; B, 1 Melee, on 2_1
- Action: the player 0 gives, with the stamp 2, the command `move` with the units A and the goal 2_0, and the command `move` with the units B and the goal 0_1
- Expected: arrival_tick_of_a = 35; computed U2.py
- Expected: arrival_tick_of_b = 15; computed U2.py
- Expected: level_of_a = 2 levels; computed U2.py
- Expected: level_of_b = 0 levels; computed U2.py

### Case 5: the step limit

- Rules: U-MOVE.005, U-MOVE.006
- Start: a map of 5 by 5 cells; 3_2 at the level 1, 2_1 at the level 2, 2_3 at the level −2, 1_2 at the level 0; A, 1 Melee, on 2_2. The last value is read with a test parameter file in which `unit.move.step_levels_max` is 2
- Action: the test reads whether the step of A to each of the four cells is possible
- Expected: step_possible_to_3_2 = 1; computed U2.py
- Expected: step_possible_to_1_2 = 1; computed U2.py
- Expected: step_possible_to_2_1 = 0; computed U2.py
- Expected: step_possible_to_2_3 = 0; computed U2.py
- Expected: step_possible_to_2_1_with_two_levels = 1; computed U2.py

### Case 6: diagonal steps

- Rules: U-MOVE.002, U-MOVE.003, U-MOVE.004, U-MOVE.006
- Start: a map of 5 by 5 cells; 2_3 at the level 2; A, 1 Melee, on 2_2. The last two values are read after the structure probe closes 1_2
- Action: the test reads whether steps of A are possible and the lengths of two steps
- Expected: step_possible_to_3_3 = 0; computed U2.py
- Expected: step_possible_to_1_1 = 1; computed U2.py
- Expected: step_possible_to_3_2 = 1; computed U2.py
- Expected: length_raw_to_1_1 = 6074000999; computed U2.py
- Expected: length_raw_to_3_2 = 4294967296; computed U2.py
- Expected: step_possible_to_1_1_beside_a_structure = 0; computed U2.py
- Expected: step_possible_to_1_2_onto_a_structure = 0; computed U2.py

### Case 7: the edge of the map

- Rules: U-MOVE.002, U-MOVE.003
- Start: a map of 5 by 5 cells
- Action: the test reads the counts of neighbouring cells of four cells
- Expected: neighbouring_cells_of_0_0 = 3; computed U2.py
- Expected: neighbouring_cells_of_0_2 = 5; computed U2.py
- Expected: neighbouring_cells_of_2_2 = 8; computed U2.py
- Expected: neighbouring_cells_of_4_4 = 3; computed U2.py

### Case 8: mud

- Rules: U-MOVE.009, U-MOVE.010, U-MOVE.012, U-MOVE.023
- Start: a map of 4 by 1 cells; 1_0 is mud; A, 1 Melee, on 0_0
- Action: the test reads the amount per tick of the second half of the step of A into 1_0 and its ratio to the flat amount, rounded to 2 decimal places. Then the player 0 gives the command `move` with the units A and the goal 2_0 and the stamp 2
- Expected: mud_half_amount_raw = 214748365; computed U2.py
- Expected: mud_fraction_of_land_speed = 0.5; GDD §17.1
- Expected: arrival_tick_at_1_0 = 17; computed U2.py
- Expected: arrival_tick_at_2_0 = 32; computed U2.py

### Case 9: the passing rule at openings of the heights 1 to 3

- Rules: U-MOVE.006, U-MOVE.007, U-MOVE.013
- Start: for each size n from 1 to 6 and each opening height g from 1 to 3, a map of 3 by 1 cells in which 1_0 is an opening of the opening height g, and a unit of n Melee on 0_0
- Action: the test reads whether the step into 1_0 is possible; for a step that is possible, the amount per tick of its second half as a percentage of the flat amount, rounded to whole percent, and the ducking count
- Expected: passes_size_1_height_1 = 1; GDD §5.5
- Expected: speed_percent_size_1_height_1 = 100; computed U2.py
- Expected: ducking_soldiers_size_1_height_1 = 0; computed U2.py
- Expected: passes_size_1_height_2 = 1; GDD §5.5
- Expected: speed_percent_size_1_height_2 = 100; computed U2.py
- Expected: ducking_soldiers_size_1_height_2 = 0; computed U2.py
- Expected: passes_size_1_height_3 = 1; GDD §5.5
- Expected: speed_percent_size_1_height_3 = 100; computed U2.py
- Expected: ducking_soldiers_size_1_height_3 = 0; computed U2.py
- Expected: passes_size_2_height_1 = 1; GDD §5.5
- Expected: speed_percent_size_2_height_1 = 37; GDD §5.5
- Expected: ducking_soldiers_size_2_height_1 = 1; computed U2.py
- Expected: passes_size_2_height_2 = 1; GDD §5.5
- Expected: speed_percent_size_2_height_2 = 100; computed U2.py
- Expected: ducking_soldiers_size_2_height_2 = 0; computed U2.py
- Expected: passes_size_2_height_3 = 1; GDD §5.5
- Expected: speed_percent_size_2_height_3 = 100; computed U2.py
- Expected: ducking_soldiers_size_2_height_3 = 0; computed U2.py
- Expected: passes_size_3_height_1 = 0; GDD §5.5
- Expected: passes_size_3_height_2 = 1; GDD §5.5
- Expected: speed_percent_size_3_height_2 = 100; computed U2.py
- Expected: ducking_soldiers_size_3_height_2 = 0; computed U2.py
- Expected: passes_size_3_height_3 = 1; GDD §5.5
- Expected: speed_percent_size_3_height_3 = 100; computed U2.py
- Expected: ducking_soldiers_size_3_height_3 = 0; computed U2.py
- Expected: passes_size_4_height_1 = 0; GDD §5.5
- Expected: passes_size_4_height_2 = 1; GDD §5.5
- Expected: speed_percent_size_4_height_2 = 37; GDD §5.5
- Expected: ducking_soldiers_size_4_height_2 = 1; computed U2.py
- Expected: passes_size_4_height_3 = 1; GDD §5.5
- Expected: speed_percent_size_4_height_3 = 100; computed U2.py
- Expected: ducking_soldiers_size_4_height_3 = 0; computed U2.py
- Expected: passes_size_5_height_1 = 0; GDD §5.5
- Expected: passes_size_5_height_2 = 1; GDD §5.5
- Expected: speed_percent_size_5_height_2 = 14; GDD §5.5
- Expected: ducking_soldiers_size_5_height_2 = 2; computed U2.py
- Expected: passes_size_5_height_3 = 1; GDD §5.5
- Expected: speed_percent_size_5_height_3 = 100; computed U2.py
- Expected: ducking_soldiers_size_5_height_3 = 0; computed U2.py
- Expected: passes_size_6_height_1 = 0; GDD §5.5
- Expected: passes_size_6_height_2 = 0; GDD §5.5
- Expected: passes_size_6_height_3 = 1; GDD §5.5
- Expected: speed_percent_size_6_height_3 = 100; computed U2.py
- Expected: ducking_soldiers_size_6_height_3 = 0; computed U2.py

### Case 10: the ducking factor

- Rules: U-MOVE.010, U-MOVE.013
- Start: the ducking counts 1 and 2; a map of 3 by 1 cells in which 1_0 is an opening of the opening height 1, and a worker on 0_0
- Action: the test reads the ducking factor for the ducking counts 1 and 2, the flat amount multiplied by each factor (F-FIX.005), these amounts as percentages of the flat amount, rounded to 2 decimal places and to whole percent, and the amount per tick of the second half of the step of the worker into 1_0
- Expected: ducking_factor_raw_one_soldier_over = 1580030169; computed U2.py
- Expected: ducking_factor_raw_two_soldiers_over = 581260615; computed U2.py
- Expected: ducking_amount_raw_one_soldier_over = 158003017; computed U2.py
- Expected: ducking_amount_raw_two_soldiers_over = 58126062; computed U2.py
- Expected: ducking_percent_one_soldier_over = 36.79; GDD §5.5
- Expected: ducking_percent_two_soldiers_over = 13.53; GDD §5.5
- Expected: ducking_whole_percent_one_soldier_over = 37; GDD §5.5
- Expected: ducking_whole_percent_two_soldiers_over = 14; GDD §5.5
- Expected: amount_raw_of_a_worker_in_an_opening_of_height_1 = 429496730; computed U2.py

### Case 11: the units behind a unit that ducks wait

- Rules: U-MOVE.007, U-MOVE.018, U-MOVE.024
- Start: a map of 6 by 3 cells; 2_0 and 2_2 closed to units; 2_1 an opening of the opening height 1; A, 2 Melee, on 1_1; B, 1 Melee, on 0_1
- Action: the player 0 gives the command `move` with the units B, A and the goal 5_1 and the stamp 2
- Expected: route_places_of_b_after_tick_2 = 4; computed U2.py
- Expected: tick_in_which_a_reaches_3_1 = 40; computed U2.py
- Expected: tick_in_which_b_starts_its_step_into_2_1 = 40; computed U2.py
- Expected: route_places_of_b_after_tick_12 = 4; computed U2.py
- Expected: tick_in_which_b_reaches_2_1 = 50; computed U2.py
- Expected: tick_in_which_a_reaches_5_1 = 60; computed U2.py

### Case 12: two units ordered to the same cell

- Rules: U-MOVE.015, U-MOVE.020, U-MOVE.024
- Start: a map of 5 by 3 cells; A, 1 Melee, on 1_1; B, 1 Melee, on 0_1
- Action: the player 0 gives the command `move` with the units A, B and the goal 3_1 and the stamp 2
- Expected: route_places_of_b_after_tick_2 = 2; computed U2.py
- Expected: cell_x_of_b_after_tick_32 = 3; computed U2.py
- Expected: move_order_of_b_after_tick_32 = 2; computed U2.py
- Expected: move_order_of_a_after_tick_32 = 0; computed U2.py
- Expected: next_x_of_b_after_tick_33 = 3; computed U2.py
- Expected: next_y_of_b_after_tick_33 = 0; computed U2.py
- Expected: cell_x_of_b_after_tick_43 = 3; computed U2.py
- Expected: cell_y_of_b_after_tick_43 = 0; computed U2.py
- Expected: move_order_of_b_after_tick_43 = 0; computed U2.py
- Expected: cell_x_of_a_after_tick_43 = 3; computed U2.py
- Expected: cell_y_of_a_after_tick_43 = 1; computed U2.py

### Case 13: an enemy unit blocks a place, a unit of a teammate does not

- Rules: U-MOVE.003, U-MOVE.008, U-MOVE.024, U-MOVE.027
- Start: a map of 5 by 3 cells; A, 1 Melee, on 0_1; B, 1 Melee, of the player 1, on 2_1. The names that end with enemy are read in a match in which the players 0 and 1 hold `war`; the names that end with teammate in a match of teammates
- Action: the player 0 gives the command `move` with the units A and the goal 4_1 and the stamp 2; the planned places are read after the tick 2
- Expected: planned_places_of_a_enemy = 4; computed U2.py
- Expected: planned_cell_x_1_of_a_enemy = 1; computed U2.py
- Expected: planned_cell_y_1_of_a_enemy = 1; computed U2.py
- Expected: planned_cell_x_2_of_a_enemy = 2; computed U2.py
- Expected: planned_cell_y_2_of_a_enemy = 0; computed U2.py
- Expected: planned_cell_x_3_of_a_enemy = 3; computed U2.py
- Expected: planned_cell_y_3_of_a_enemy = 1; computed U2.py
- Expected: planned_cell_x_4_of_a_enemy = 4; computed U2.py
- Expected: planned_cell_y_4_of_a_enemy = 1; computed U2.py
- Expected: cell_x_of_a_after_tick_80_enemy = 4; computed U2.py
- Expected: planned_places_of_a_teammate = 4; computed U2.py
- Expected: planned_cell_x_1_of_a_teammate = 1; computed U2.py
- Expected: planned_cell_y_1_of_a_teammate = 1; computed U2.py
- Expected: planned_cell_x_2_of_a_teammate = 2; computed U2.py
- Expected: planned_cell_y_2_of_a_teammate = 1; computed U2.py
- Expected: planned_cell_x_3_of_a_teammate = 3; computed U2.py
- Expected: planned_cell_y_3_of_a_teammate = 1; computed U2.py
- Expected: planned_cell_x_4_of_a_teammate = 4; computed U2.py
- Expected: planned_cell_y_4_of_a_teammate = 1; computed U2.py
- Expected: cell_x_of_a_after_tick_80_teammate = 4; computed U2.py

### Case 14: a cliff closes the route

- Rules: U-MOVE.006, U-MOVE.019, U-MOVE.024, U-MOVE.028
- Start: a map of 5 by 1 cells; A, 1 Melee, on 0_0
- Action: the player 0 gives the command `move` with the units A and the goal 4_0 and the stamp 2; the terrain probe sets the terrain elevation of 2_0 to −2 in `step_terrain` of the tick 5
- Expected: cell_x_of_a_after_tick_12 = 1; computed U2.py
- Expected: route_places_of_a_after_tick_12 = 0; computed U2.py
- Expected: move_order_of_a_after_tick_12 = 1; computed U2.py
- Expected: move_order_of_a_after_tick_13 = 0; computed U2.py
- Expected: cell_x_of_a_after_tick_40 = 1; computed U2.py

### Case 15: the next place becomes a cliff during a step

- Rules: U-MOVE.006, U-MOVE.022
- Start: a map of 5 by 1 cells; A, 1 Melee, on 0_0
- Action: the player 0 gives the command `move` with the units A and the goal 4_0 and the stamp 2; the terrain probe sets the terrain elevation of 1_0 to −2 in `step_terrain` of the tick 4
- Expected: progress_raw_of_a_after_tick_4 = 858993460; computed U2.py
- Expected: progress_raw_of_a_after_tick_5 = 0; computed U2.py
- Expected: next_x_of_a_after_tick_5 = 0; computed U2.py
- Expected: move_order_of_a_after_tick_6 = 0; computed U2.py
- Expected: cell_x_of_a_after_tick_30 = 0; computed U2.py

### Case 16: units fall when the ground gives way

- Rules: U-MOVE.014, U-MOVE.021
- Start: a map of 7 by 1 cells; A, 1 Melee, on 0_0; B, 1 Melee, on 2_0; C, 1 Melee, on 4_0; D, 6 Melee, on 6_0. The last value is read for a unit E, 1 Melee, on 0_0 of a map of 3 by 1 cells, with a test parameter file in which `unit.fall.free_levels` is 0
- Action: in `step_terrain` of the tick 2 the terrain probe sets the terrain elevation of 0_0 to −1, of 2_0 to −2 and of 6_0 to −2; for the unit E, of 0_0 to −1
- Expected: level_of_a_after_tick_2 = 0; computed U2.py
- Expected: level_of_a_after_tick_3 = -1; computed U2.py
- Expected: hit_points_raw_of_a_after_tick_3 = 429496729600; computed U2.py
- Expected: level_of_b_after_tick_3 = -2; computed U2.py
- Expected: hit_points_raw_of_b_after_tick_3 = 386547056640; computed U2.py
- Expected: level_of_c_after_tick_3 = 0; computed U2.py
- Expected: hit_points_raw_of_c_after_tick_3 = 429496729600; computed U2.py
- Expected: level_of_d_after_tick_3 = -2; computed U2.py
- Expected: hit_points_raw_of_d_after_tick_3 = 2319282339840; computed U2.py
- Expected: hit_points_raw_of_e_with_no_free_level = 408021893120; computed U2.py

### Case 17: the damage of falls of 1, 2, 10, 20 and 21 levels

- Rules: U-MOVE.014
- Start: a map of 6 by 1 cells; A, 1 Melee, on 0_0; B, 1 Melee, on 1_0; C, 1 Melee, on 2_0; D, 4 Melee, on 3_0; E, 1 Melee, on 4_0; F, 1 Melee, on 5_0
- Action: the fall probe states falls of 10 levels for A, 20 for B, 21 for C, 10 for D, 1 for E and 2 for F; the values are read after the tick 2
- Expected: hit_points_raw_of_e = 429496729600; computed U2.py
- Expected: hit_points_raw_of_f = 386547056640; computed U2.py
- Expected: lost_fraction_of_f = 0.1; computed U2.py
- Expected: hit_points_raw_of_a = 214748364800; computed U2.py
- Expected: hit_points_raw_of_b = 0; computed U2.py
- Expected: hit_points_raw_of_c = 0; computed U2.py
- Expected: hit_points_raw_of_d = 858993459200; computed U2.py
- Expected: lost_fraction_of_a = 0.5; GDD §5.1
- Expected: lost_fraction_of_b = 1; GDD §5.1

### Case 18: the ground rises under a unit

- Rules: U-MOVE.021
- Start: a map of 3 by 1 cells; A, 1 Melee, on 1_0
- Action: in `step_terrain` of the tick 2 the terrain probe sets the terrain elevation of 1_0 to 2
- Expected: level_of_a_after_tick_3 = 2; computed U2.py
- Expected: hit_points_raw_of_a_after_tick_3 = 429496729600; computed U2.py

### Case 19: the node limit

- Rules: U-MOVE.015, U-MOVE.019, U-MOVE.023, U-MOVE.027, U-MOVE.028
- Start: a map of 6 by 1 cells; A, 1 Melee, on 0_0. The case is run four times, with test parameter files in which `unit.route.node_max` is 3, 5, 6 and 7
- Action: the player 0 gives the command `move` with the units A and the goal 5_0 and the stamp 2; route_cut and planned_places are read after the tick 2, and the order after the tick 200
- Expected: route_cut_of_a_with_limit_3 = 1; computed U2.py
- Expected: planned_places_of_a_with_limit_3 = 2; computed U2.py
- Expected: arrival_tick_of_a_with_limit_3 = 54; computed U2.py
- Expected: move_order_of_a_after_tick_200_with_limit_3 = 0; computed U2.py
- Expected: route_cut_of_a_with_limit_5 = 1; computed U2.py
- Expected: planned_places_of_a_with_limit_5 = 4; computed U2.py
- Expected: arrival_tick_of_a_with_limit_5 = 53; computed U2.py
- Expected: move_order_of_a_after_tick_200_with_limit_5 = 0; computed U2.py
- Expected: route_cut_of_a_with_limit_6 = 0; computed U2.py
- Expected: planned_places_of_a_with_limit_6 = 5; computed U2.py
- Expected: arrival_tick_of_a_with_limit_6 = 52; computed U2.py
- Expected: move_order_of_a_after_tick_200_with_limit_6 = 0; computed U2.py
- Expected: route_cut_of_a_with_limit_7 = 0; computed U2.py
- Expected: planned_places_of_a_with_limit_7 = 5; computed U2.py
- Expected: arrival_tick_of_a_with_limit_7 = 52; computed U2.py
- Expected: move_order_of_a_after_tick_200_with_limit_7 = 0; computed U2.py

### Case 20: the units of a command join the route of the lead unit

- Rules: U-MOVE.017, U-MOVE.018, U-MOVE.027
- Start: a map of 8 by 5 cells; A, 1 Melee, on 0_0; B, 1 Melee, on 0_4; C, 6 Melee, on 1_4; a test parameter file in which `unit.route.join_step_count` is 2
- Action: the player 0 gives the command `move` with the units C, B, A and the goal 7_2 and the stamp 2; the planned places are read after the tick 2
- Expected: planned_places_of_a = 7; computed U2.py
- Expected: planned_cell_x_1_of_a = 1; computed U2.py
- Expected: planned_cell_y_1_of_a = 1; computed U2.py
- Expected: planned_cell_x_2_of_a = 2; computed U2.py
- Expected: planned_cell_y_2_of_a = 2; computed U2.py
- Expected: planned_cell_x_3_of_a = 3; computed U2.py
- Expected: planned_cell_y_3_of_a = 2; computed U2.py
- Expected: planned_cell_x_4_of_a = 4; computed U2.py
- Expected: planned_cell_y_4_of_a = 2; computed U2.py
- Expected: planned_cell_x_5_of_a = 5; computed U2.py
- Expected: planned_cell_y_5_of_a = 2; computed U2.py
- Expected: planned_cell_x_6_of_a = 6; computed U2.py
- Expected: planned_cell_y_6_of_a = 2; computed U2.py
- Expected: planned_cell_x_7_of_a = 7; computed U2.py
- Expected: planned_cell_y_7_of_a = 2; computed U2.py
- Expected: planned_places_of_b = 7; computed U2.py
- Expected: planned_cell_x_1_of_b = 1; computed U2.py
- Expected: planned_cell_y_1_of_b = 3; computed U2.py
- Expected: planned_cell_x_2_of_b = 2; computed U2.py
- Expected: planned_cell_y_2_of_b = 2; computed U2.py
- Expected: planned_cell_x_3_of_b = 3; computed U2.py
- Expected: planned_cell_y_3_of_b = 2; computed U2.py
- Expected: planned_cell_x_4_of_b = 4; computed U2.py
- Expected: planned_cell_y_4_of_b = 2; computed U2.py
- Expected: planned_cell_x_5_of_b = 5; computed U2.py
- Expected: planned_cell_y_5_of_b = 2; computed U2.py
- Expected: planned_cell_x_6_of_b = 6; computed U2.py
- Expected: planned_cell_y_6_of_b = 2; computed U2.py
- Expected: planned_cell_x_7_of_b = 7; computed U2.py
- Expected: planned_cell_y_7_of_b = 2; computed U2.py
- Expected: planned_places_of_c = 6; computed U2.py
- Expected: planned_cell_x_1_of_c = 2; computed U2.py
- Expected: planned_cell_y_1_of_c = 3; computed U2.py
- Expected: planned_cell_x_2_of_c = 3; computed U2.py
- Expected: planned_cell_y_2_of_c = 2; computed U2.py
- Expected: planned_cell_x_3_of_c = 4; computed U2.py
- Expected: planned_cell_y_3_of_c = 2; computed U2.py
- Expected: planned_cell_x_4_of_c = 5; computed U2.py
- Expected: planned_cell_y_4_of_c = 2; computed U2.py
- Expected: planned_cell_x_5_of_c = 6; computed U2.py
- Expected: planned_cell_y_5_of_c = 2; computed U2.py
- Expected: planned_cell_x_6_of_c = 7; computed U2.py
- Expected: planned_cell_y_6_of_c = 2; computed U2.py

### Case 21: the units and the goal of a command

- Rules: U-MOVE.001, U-MOVE.002, U-MOVE.016, U-MOVE.017
- Start: a map of 4 by 2 cells; A, 1 Melee, on 0_0; B, 1 Melee, of the player 1, on 1_0; C, 1 Melee, on 0_1
- Action: the player 0 gives with the stamp 2, in this order, the command `move` with the units listed as the identifiers of B, A, 99 and A and the goal 3_0; the command `move` with the units C and the goal 4_0; the command `move` with the units C and the goal at the column number 0 and the row number −1. No unit has the identifier 99
- Expected: move_order_of_a = 1; computed U2.py
- Expected: goal_x_of_a = 3; computed U2.py
- Expected: move_order_of_b = 0; computed U2.py
- Expected: move_order_of_c = 0; computed U2.py
- Expected: goal_x_of_c = 0; computed U2.py
- Expected: goal_y_of_c = 1; computed U2.py

### Case 22: the centre of a unit

- Rules: U-MOVE.004, U-MOVE.023, U-MOVE.029
- Start: a map of 5 by 6 cells; A, 1 Melee, on 1_1; B, 1 Melee, on 1_3
- Action: the player 0 gives with the stamp 2 the command `move` with the units A and the goal 2_1, and the command `move` with the units B and the goal 2_4
- Expected: progress_raw_of_a_after_tick_6 = 1717986920; computed U2.py
- Expected: centre_x_raw_of_a_after_tick_6 = 8160437864; computed U2.py
- Expected: centre_y_raw_of_a_after_tick_6 = 6442450944; computed U2.py
- Expected: progress_raw_of_b_after_tick_6 = 1717986920; computed U2.py
- Expected: centre_x_raw_of_b_after_tick_6 = 7657251145; computed U2.py
- Expected: centre_y_raw_of_b_after_tick_6 = 16247185737; computed U2.py
- Expected: centre_x_raw_of_a_after_tick_12 = 10737418240; computed U2.py

### Case 23: the build checks the parameters of this file

- Rules: U-MOVE.030
- Start: the parameter file `params.toml`, and test parameter files that each change one entry of it: `unit.move.speed` 0 and 0.000000001; `unit.move.uphill_percent` 0; `unit.move.downhill_percent` 0; `unit.move.mud_factor` −0.5; `unit.move.step_levels_max` −1, 1.5 and 0; `unit.fall.free_levels` −1 and 0; `unit.fall.damage_percent` −5; `unit.route.estimate_weight_percent` −1 and 0; `unit.route.node_max` 0, 1 and 20000.5; `unit.route.join_step_count` 0 and 1; `unit.route.join_node_max` 0
- Action: the program is built with each parameter file
- Expected: build_failures = 0; computed U2.py
- Expected: build_failures_speed_0 = 1; computed U2.py
- Expected: build_failures_speed_tiny = 1; computed U2.py
- Expected: build_failures_uphill_0 = 1; computed U2.py
- Expected: build_failures_downhill_0 = 1; computed U2.py
- Expected: build_failures_mud_below_0 = 1; computed U2.py
- Expected: build_failures_step_max_below_0 = 1; computed U2.py
- Expected: build_failures_step_max_with_point = 1; computed U2.py
- Expected: build_failures_step_max_0 = 0; computed U2.py
- Expected: build_failures_free_levels_below_0 = 1; computed U2.py
- Expected: build_failures_free_levels_0 = 0; computed U2.py
- Expected: build_failures_fall_percent_below_0 = 1; computed U2.py
- Expected: build_failures_weight_below_0 = 1; computed U2.py
- Expected: build_failures_weight_0 = 0; computed U2.py
- Expected: build_failures_node_max_0 = 1; computed U2.py
- Expected: build_failures_node_max_1 = 0; computed U2.py
- Expected: build_failures_node_max_with_point = 1; computed U2.py
- Expected: build_failures_join_count_0 = 1; computed U2.py
- Expected: build_failures_join_count_1 = 0; computed U2.py
- Expected: build_failures_join_node_max_0 = 1; computed U2.py

### Case 24: an enemy unit steps into the route

- Rules: U-MOVE.008, U-MOVE.019, U-MOVE.024, U-MOVE.027
- Start: a map of 5 by 3 cells; A, 1 Melee, on 0_1; B, 1 Melee, of the player 1, on 2_0
- Action: with the stamp 2, the player 0 gives the command `move` with the units A and the goal 4_1, and the player 1 the command `move` with the units B and the goal 2_1; the commands of the player 0 are applied first in the tick 2 (F-TICK.008)
- Expected: planned_places_of_a_after_tick_2 = 4; computed U2.py
- Expected: cell_x_of_a_after_tick_12 = 1; computed U2.py
- Expected: cell_x_of_b_after_tick_12 = 2; computed U2.py
- Expected: cell_y_of_b_after_tick_12 = 1; computed U2.py
- Expected: route_places_of_a_after_tick_12 = 0; computed U2.py
- Expected: planned_places_of_a_after_tick_13 = 3; computed U2.py
- Expected: planned_cell_x_1_of_a_after_tick_13 = 2; computed U2.py
- Expected: planned_cell_y_1_of_a_after_tick_13 = 0; computed U2.py
- Expected: planned_cell_x_2_of_a_after_tick_13 = 3; computed U2.py
- Expected: planned_cell_y_2_of_a_after_tick_13 = 1; computed U2.py
- Expected: planned_cell_x_3_of_a_after_tick_13 = 4; computed U2.py
- Expected: planned_cell_y_3_of_a_after_tick_13 = 1; computed U2.py
- Expected: arrival_tick_of_a_at_4_1 = 52; computed U2.py

### Case 25: the movement factor of another file and the hill factor in water

- Rules: U-MOVE.010, U-MOVE.011
- Start: a map of 4 by 1 cells; 2_0 at the level −1; 1_0 and 2_0 cells of water for the water probe; A, 1 Melee, on 0_0
- Action: the test reads the amount per tick of the second half of the step from 0_0 into 1_0, of the first half of the same step, of the second half of the step from 1_0 down into 2_0, and of the second half of the step from 2_0 up into 3_0
- Expected: amount_raw_into_water = 858993459; computed U2.py
- Expected: amount_raw_out_of_dry_ground = 429496730; computed U2.py
- Expected: amount_raw_down_a_step_in_water = 858993459; computed U2.py
- Expected: amount_raw_up_a_step_out_of_water = 265428979; computed U2.py

### Case 26: no free place

- Rules: U-MOVE.015, U-MOVE.018, U-MOVE.020
- Start: a map of 1 by 1 cells; A, 1 Melee, on 0_0; B, 1 Melee, on 0_0
- Action: the player 0 gives the command `move` with the units B and the goal 0_0 and the stamp 2
- Expected: move_order_of_b_after_tick_2 = 0; computed U2.py
- Expected: move_order_of_b_after_tick_3 = 0; computed U2.py
- Expected: move_order_of_a_after_tick_3 = 0; computed U2.py

### Case 27: the estimate and the step time

- Rules: U-MOVE.009, U-MOVE.011, U-MOVE.012, U-MOVE.025, U-MOVE.026
- Start: a map of 8 by 8 cells; 2_1 at the level 1; 0_1 is mud; A, 1 Melee, on 1_1. The last value is read with a test parameter file in which `unit.route.estimate_weight_percent` is 100
- Action: the test reads the estimates of the place of A toward three cells, and the step times of A to four neighbouring cells
- Expected: estimate_raw_of_1_1_to_4_1 = 141733920636; computed U2.py
- Expected: estimate_raw_of_1_1_to_4_3 = 180872662066; computed U2.py
- Expected: estimate_raw_of_1_1_to_1_1 = 0; computed U2.py
- Expected: step_time_raw_to_1_2 = 42949672920; computed U2.py
- Expected: step_time_raw_to_2_2 = 60740009944; computed U2.py
- Expected: step_time_raw_to_2_1 = 69497852658; computed U2.py
- Expected: step_time_raw_to_0_1 = 64424509380; computed U2.py
- Expected: estimate_raw_of_1_1_to_4_3_with_weight_100 = 164429692787; computed U2.py

### Case 28: units at normal speed pass each other in an opening

- Rules: U-MOVE.024
- Start: the map of case 11; A, 1 Melee, on 1_1; B, 1 Melee, on 0_1
- Action: the player 0 gives the command `move` with the units A, B and the goal 5_1 and the stamp 2
- Expected: tick_in_which_a_starts_its_step_into_2_1 = 2; computed U2.py
- Expected: tick_in_which_a_reaches_3_1 = 22; computed U2.py
- Expected: tick_in_which_b_starts_its_step_into_2_1 = 12; computed U2.py

### Case 29: how long a unit that ducks holds an opening

- Rules: U-MOVE.007, U-MOVE.013, U-MOVE.024
- Start: the map of case 11 with the opening height 2; A, 5 Melee, on 1_1; B, 1 Melee, on 0_1. The last value is read in the start of case 11
- Action: the player 0 gives the command `move` with the units A, B and the goal 5_1 and the stamp 2. The time in which A holds 2_1 is the count of ticks from the tick in which A starts its step into 2_1 to the tick in which it reaches 3_1, divided by param:sim.tick.rate
- Expected: tick_in_which_a_starts_its_step_into_2_1 = 2; computed U2.py
- Expected: tick_in_which_a_reaches_3_1 = 86; computed U2.py
- Expected: tick_in_which_b_starts_its_step_into_2_1 = 86; computed U2.py
- Expected: seconds_in_which_a_holds_2_1 = 4.2 s; computed U2.py
- Expected: seconds_in_which_a_holds_2_1_with_one_soldier_over = 1.9 s; computed U2.py

## 10. Questions for the owner

- Q-U2-001 (written for the recommended option)
- Q-U2-002 (written for the recommended option)
- Q-U2-003 (written for the recommended option)
- Q-U2-004 (written for the recommended option)
- Q-U2-005 (written for the recommended option)
- Q-U2-006 (written for the recommended option)
- Q-U2-007 (written for the recommended option)
- Q-U2-008 (written for the recommended option)
- Q-U2-009 (written for the recommended option)

## 11. Choices of the specification

| Choice | Rule | Why a player cannot see or use the difference |
|---|---|---|
| A step has two halves, and each half has the speed of its own cell: the first half that of the cell the unit leaves, the second half that of the cell it enters | U-MOVE.009, U-MOVE.010 | The middle of a step is the border of the two cells, so a unit walks each cell at the speed of that cell, as §7.3, §7.5 and §17.1 give a speed to a cell. Any other split moves the place of a change of speed by less than half a cell |
| The hill factor of a step 1 level up or down holds for both halves of the step | U-MOVE.011 | The step is the slope; §10.5 gives one speed for going uphill and one for going downhill, and with both halves at that speed the numbers of §10.5 (1.236 and 3.236 cells per second) hold for every step (case 3) |
| A unit that completes a step keeps the part of its amount per tick that it did not need, for its next step in the same tick | U-MOVE.023, U-MOVE.024 | Without it a unit would lose a part of a tick at every step and walk slower than 2 cells per second (§10.5). With it, 3 cells take 30 ticks (case 2) |
| The ducking factor holds in the halves of steps whose cell is the opening: the second half of the step into the opening and the first half of the step out of it | U-MOVE.010, U-MOVE.013 | A unit then walks one cell, the depth of a gate (`gate.passage.depth`), at the ducking speed of §5.5. The ducking speed of §5.5 is a speed in the opening; the rule only fixes where the opening starts and ends, which is the border of its cell |
| The units of one evaluation are taken in ascending order of their identifiers, and the route search breaks ties by the estimate, the row number, the column number and the level | U-MOVE.018, U-MOVE.019, U-MOVE.020, U-MOVE.021, U-MOVE.022, U-MOVE.023, U-MOVE.024, U-MOVE.027, U-MOVE.028 | Ties arise only between places and routes of the same time; the units then reach their goals in the same time whichever of the tied routes they take |
| A route lists its places with their levels at the time of the search; when the terrain elevation of a cell of the route changes, the step into it is not possible, the route is cleared and the unit searches again in the next tick | U-MOVE.006, U-MOVE.019, U-MOVE.024 | The new search finds the same cells where the changed step is still within the step limit. The unit loses at most one tick, 0.05 s at the tick rate of §19.4, and the part of the tick it carried over |
| A cell outside the map has no place, so no unit steps beyond the edge of the map | U-MOVE.002, U-MOVE.003 | The map of §3.2 has no cells beyond its edge; a unit cannot stand where no cell is |
| A command `move` whose units are all left out changes no state value and is not rejected | U-MOVE.017 | Both ways change no state value; the player sees no unit move in either |
| A unit in a step falls or rises with the ground of the cell of its place, the cell that it leaves; the ground of the cell that it enters changes only the level of its next place, and a step that becomes a cliff is broken off | U-MOVE.021, U-MOVE.022 | A step lasts at most 0.71 s on flat ground. When the ground of the cell entered gives way by 1 level, the unit steps down into it and the step goes on; when it gives way by more, the step is broken off and the unit stays on the cell it left, as before the step |
| The units of a command that are taller than the lead unit search their own routes | U-MOVE.018 | The route of the lead unit can pass an opening too low for them; their own route search finds a route that they can walk, and for units that are not taller the join gives the same route as Q-U2-004 recommends |
| The centre of a unit moves on the straight line between the middles of the cells of its place and its next place, by the share of the step that it has walked | U-MOVE.029 | The centre is read by the rules of other files, such as the drawing of a unit; between two cells it lies on the line on which the unit walks, and its end points are the middles of the cells of §3.2 |
| The rounding of the length of a diagonal step, of half a length and of the estimate is the rounding of F-FIX.014 and F-FIX.019 | U-MOVE.004, U-MOVE.025, U-MOVE.026 | The rounded values differ from the exact values by less than one smallest unit of a cell or of a tick, less than one billionth |

## 12. Change history

- Version 1, 2026-12-11: first version, task `PP3-04a`.
