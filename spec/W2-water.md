# W2 Water

## 1. Header

- Systems: `W-WATER`
- GDD sections: §7.1, §7.7
- Needs: F1-numbers-time-jobs.md, F2-state-snapshots.md, F3-parameters-match-setup.md, W1-terrain.md
- Status: draft
- Version: 1

## 2. Function

Water fills open space in whole cubes: each open cube of the terrain is full of water or dry. Springs and streams add water at a fixed inflow per second, and ponds and reservoirs hold only the water that flows into them. In each update the water of every body of connected water moves from its highest cubes to the lowest dry cubes that touch it, so water falls, runs over edges, spreads toward lower ground, collects in depressions, fills tunnels and drains toward a lower outlet; it never rises above the level of its source by flowing, and the edge of the map holds it in. Soil that fills a full cube pushes its water into a dry cube of the same water at the same level or lower, and the water leaves the map where there is none. Channels, mud, flooding, sluices and pumps read and change this water by the rules of their own files.

## 3. Coverage of the GDD

| GDD section | Sentence | Stated by |
|---|---|---|
| §7.1 | Water follows ordinary gravitational principles. | W-WATER.011, W-WATER.014 |
| §7.1 | Map water sources are streams, springs, ponds, and reservoirs. | W-WATER.006 |
| §7.1 | Players can construct, deepen, redirect, connect, and block channels. | Other file: `W3-channels.md` states the channels that players build; the water in them follows W-WATER.009 to W-WATER.014 |
| §7.1 | Water can flow across the surface and through | W-WATER.004, W-WATER.010, W-WATER.011 |
| §7.1 | The relevant physical principle is hydraulic head: | Explanation: names the physical principle; W-WATER.011 to W-WATER.014 state the discrete form of it that the simulation computes |
| §7.1 | where: | Explanation: introduces the list of the symbols of the formula |
| §7.1 | \(z\) is elevation. | Explanation: a symbol of the formula; the level of a cube (W-TERRAIN.001) stands in its place in W-WATER.011 and W-WATER.014 |
| §7.1 | \(p\) is pressure. | Explanation: a symbol of the formula; the simulation stores no pressure, and W-WATER.010 to W-WATER.014 move water by the levels of its cubes alone |
| §7.1 | \(\rho\) is water density. | Explanation: a symbol of the formula; no rule reads a density |
| §7.1 | \(g\) is gravitational acceleration. | Explanation: a symbol of the formula; no rule reads an acceleration |
| §7.1 | Water flows from higher hydraulic head toward lower | W-WATER.013, W-WATER.014 |
| §7.1 | The simulation is discrete: water moves between neighbouring | W-WATER.004, W-WATER.009, W-WATER.010, W-WATER.011, W-WATER.012, W-WATER.013, W-WATER.014 |
| §7.1 | The exact cell-to-cell flow rule is open (§21) | Question: Q-W2-001 (the measurement `PP2-01` found that only rule C passes both limits; W-WATER.009 to W-WATER.014 are written for the recommended option, rule C with three changes) |
| §7.1 | Water must have finite volume. | W-WATER.005, W-WATER.008, W-WATER.014 |
| §7.1 | Diverting water into one channel reduces the amount | Explanation: a consequence of the finite volume: a move of W-WATER.014 makes one cube full and one cube dry, and only W-WATER.008 and W-WATER.014 add water from an inflow source |
| §7.1 | **Whole levels.** Water is counted in whole cubes: | W-WATER.001, W-WATER.002, W-WATER.003 |
| §7.1 | Water never rises above the water level of | W-WATER.008, W-WATER.013, W-WATER.014 |
| §7.1 | Only a pump lifts water higher (§7.9). | Other file: `W5-flooding-sluices-pumps.md` states the pump |
| §7.1 | An inflow or a sluice flow that is a | W-WATER.007, W-WATER.008, W-WATER.013, W-WATER.014 |
| §7.1 | **Renewal.** Springs and streams add water at a | W-WATER.006, W-WATER.007, W-WATER.008 |
| §7.1 | Ponds and reservoirs hold only the water that | W-WATER.006 |
| §7.1 | Whether a map's water is scarce or abundant | Other file: `W7-map-generation.md` states the map trait of scarce or abundant water and the inflow sources that the map generator places |
| §7.7 | Earthworks and water must share the same terrain | W-WATER.001, W-WATER.002, W-WATER.005 |
| §7.7 | Examples: | Explanation: introduces the list of examples that follows |
| §7.7 | Soil deposited into a channel can block it. | W-WATER.001, W-WATER.005, W-WATER.010 |
| §7.7 | Digging beneath a stream can connect it to | Explanation: an example of W-WATER.011: a removal of W-TERRAIN.012 makes an open cube, which becomes a receiver cube of the body of water that touches it |
| §7.7 | Raising ground can redirect surface drainage. | Explanation: an example of W-WATER.011: an addition of soil of W-TERRAIN.013 makes a ground cube, which is no receiver cube |
| §7.7 | Excavating a depression can create a reservoir. | Explanation: an example of W-WATER.011 and W-WATER.014: water moves to the receiver cubes with the lowest receiving levels and stays where no lower receiver cube exists |
| §7.7 | Building a berm can protect a base from | Explanation: an example of W-WATER.014: water rises no higher than the level of its source, so ground above that level keeps it out |
| §7.7 | Draining a channel can create a muddy movement | Other file: `W3-channels.md` states the mud that a drained channel leaves |
| §7.7 | Redirecting water can improve or damage transportation networks. | Explanation: a consequence of the transport by channels that `W3-channels.md` states and of the flow of W-WATER.009 to W-WATER.014 |
| §7.7 | Earthworks and channeling can therefore have major economic | Explanation: a consequence of the examples above |
| §7.7 | Consequence: water released above a low base disables | Other file: `W5-flooding-sluices-pumps.md` states the building that water covers completely; that a berm higher than the level of the source keeps the water out follows from W-WATER.014 |
| §7.7 | A farm cell under water produces nothing while | Other file: `E2-farming.md` states the farm cell under water |

## 4. State

| Name | Type | Unit | Range | Start | Kind |
|---|---|---|---|---|---|
| `water.full` | list of param:terrain.level.count entries, each true or false; the entry at the position i, counted from 0, is the entry of the cube at the level param:terrain.level.min plus i (W-WATER.001); one for each cell | none | each entry true or false | set by W-WATER.002 | reversible |
| `water.sources` | ordered map (F-STATE.007) from a row of three whole numbers (F-FIX.001), the row number, the column number and the level, to a record of two fixed-point numbers (F-FIX.002), the inflow and the counted inflow (W-WATER.006); one for the match | inflow in cubes per second, counted inflow in cubes | keys any rows of three whole numbers; each number of a record any fixed-point number | the empty ordered map | reversible |

## 5. Rules

### W-WATER.001

A full cube is an open cube (W-TERRAIN.008) whose entry of `water.full` is true. The entry of a cube of a cell at the level z is the entry of `water.full` of that cell at the position z minus param:terrain.level.min, counted from 0; a rule that changes the water of a cube changes that entry and no other. Every cube that is not a full cube is dry: an open cube whose entry is false is a dry open cube, and a ground cube is dry whatever its entry. A cube holds no part of a cube of water: water is counted in whole cubes only.

Origin: GDD §3.2, §7.1

### W-WATER.002

Match setup evaluates this rule in act (h) of F-SETUP.002, as a follower of W-TERRAIN.005 (F-TICK.023). For each cell that W-TERRAIN.005 creates, the rule adds the state entry of `water.full` (F-SNAP.001) to the reversible state: a list of param:terrain.level.count entries, each of them false.

Origin: GDD §3.2, §7.1

### W-WATER.003

The build fails and produces no program if one of these holds. (a) The decimal text of param:water.depth.step holds a decimal point, so that the build does not read it as a whole number (F-FIX.021). (b) param:water.depth.step is not 1. The rules of this file count the depth of water in whole cubes, each of them one level deep.

Origin: GDD §7.1

### W-WATER.004

The face neighbours of the cube of the cell (x, y) at the level z, where x is the column number and y the row number, are the cube of the cell (x, y) at the level z plus 1, the cube of the cell (x, y) at the level z minus 1, and the cubes at the level z of the cells (x plus 1, y), (x minus 1, y), (x, y plus 1) and (x, y minus 1), each only if the terrain holds that cube (W-TERRAIN.007, W-TERRAIN.019). A cell outside the map, and a level below param:terrain.level.min or above param:terrain.level.max, hold no cube, so no water passes the edge of the map, the lowest level or the highest level, and no water leaves the map by a move of W-WATER.014.

Origin: GDD §7.1
Question: Q-W2-002

### W-WATER.005

In `step_water` of every tick, this rule acts on each ground cube whose entry of `water.full` is true, one after another, in ascending order of the row number, then of the column number, then of the level. Such a cube is a displaced cube of water: an addition of soil (W-TERRAIN.013) or a move (W-TERRAIN.014) to a full cube makes one. For a displaced cube D at the level z, the rule makes four changes in this order. (a) The entry of D becomes false. (b) The joined cubes of D are the full cubes that can be reached from D by steps from a cube to one of its face neighbours (W-WATER.004), where every cube after D is a full cube. (c) The candidates are the dry open cubes at the level z or below that are face neighbours of D or of a joined cube of D. (d) If there is a candidate, the entry of the candidate at the lowest level becomes true; of several candidates at that level, the candidate with the lowest row number, and of these the candidate with the lowest column number. If there is no candidate, no entry becomes true, and the water of D leaves the map. This rule is no rule of water flow in the sense of F-TICK.027: it is evaluated in every tick.

Origin: GDD §7.1, §7.7
Question: Q-W2-003

### W-WATER.006

An inflow source is an entry of `water.sources`. Its key is a row of three whole numbers: the row number y, the column number x and the level z. The cube of the cell (x, y) at the level z is its source cube, and z is its source level. Its value is a record of two fixed-point numbers (F-FIX.002): the inflow, in cubes per second, and the counted inflow, in cubes. The springs and the streams of the map are inflow sources; a pond and a reservoir are no inflow sources and hold only the water that flows into them. A key whose cell is a cell outside the map or whose level lies below param:terrain.level.min or above param:terrain.level.max names no cube: such an inflow source has no source cube, fills no cube (W-WATER.008) and gives no water (W-WATER.013). The rules of `W7-map-generation.md` add the inflow sources of a map to `water.sources` in act (h) of F-SETUP.002, with the inflow that the map sets.

Origin: GDD §7.1

### W-WATER.007

In `step_water` of each update tick (F-TICK.027), this rule acts on the inflow sources in ascending order of their keys. The counted inflow of an inflow source becomes the smaller of its counted inflow and the fixed-point number 1, plus the amount per update of its inflow (F-TICK.028, which converts the inflow by part (b) of F-TICK.004); an inflow below 0 enters the conversion as 0. The sum is limited as F-FIX.003 states. The inflow is no scaled rate (F-SETUP.020).

Origin: GDD §7.1
Question: Q-W2-004

### W-WATER.008

In `step_water` of each update tick (F-TICK.027), this rule acts on the inflow sources in ascending order of their keys. An inflow source whose counted inflow is 1 or more and whose source cube is a dry open cube sets the entry of `water.full` of its source cube to true, and its counted inflow falls by 1 (F-FIX.003). Every other inflow source changes no state value.

Origin: GDD §7.1
Question: Q-W2-004

### W-WATER.009

In `step_water` of each update tick (F-TICK.027), this rule moves water by bodies of water. It forms one body of water after another (W-WATER.010), and directly after it forms a body it makes the moves of that body (W-WATER.014), before it forms the next body. The first cube of the next body is the first full cube, in ascending order of the row number, then of the column number, then of the level, that belongs to no body formed earlier in this update and that no move of this update filled. The rule ends when no such cube is left. Its work is not parallel and is not divided into jobs (F-JOBS.001).

Origin: GDD §7.1
Question: Q-W2-001

### W-WATER.010

A body of water holds its first cube (W-WATER.009) and every full cube that can be reached from the first cube by steps from a cube to one of its face neighbours (W-WATER.004), where every cube of the steps is a full cube that belongs to no body formed earlier in the same update and that no move of the same update filled. The body is formed once, when W-WATER.009 forms it, and its cubes do not change while its moves are made. This rule is evaluated as a part of W-WATER.009.

Origin: GDD §7.1
Question: Q-W2-001

### W-WATER.011

The receiver cubes of a body of water are the dry open cubes that are face neighbours (W-WATER.004) of a cube of the body. The receiving level of a receiver cube at the level z is z minus 1 if its cell holds a cube at the level z minus 1 and that cube is a dry open cube, and z otherwise. The receiver cubes are ordered by ascending receiving level, then by ascending level, then by ascending row number, then by ascending column number. The receiver cubes, their receiving levels and their order are determined once, when the body is formed and before its first move. This rule is evaluated as a part of W-WATER.009.

Origin: GDD §7.1
Question: Q-W2-001

### W-WATER.012

The distance of a cube of a body of water is a whole number, determined once, when the body is formed and before its first move. The cubes of the body that are face neighbours (W-WATER.004) of the first receiver cube in the order of W-WATER.011 have the distance 1. Then, for each whole number n in ascending order, starting at 1, every cube of the body that has no distance yet and is a face neighbour of a cube of the body with the distance n has the distance n plus 1; this ends when every cube of the body has a distance. A body without a receiver cube has no distances and makes no move. This rule is evaluated as a part of W-WATER.009.

Origin: GDD §7.1
Question: Q-W2-001

### W-WATER.013

The donors of a body of water and their order are determined once, when the body is formed and before its first move. The donor levels are the levels of the cubes of the body and, for each inflow source whose source cube belongs to the body, its source level plus 1. The donors are listed level by level, from the highest donor level to the lowest. At each donor level, the list holds first the cubes of the body at that level, each one donor cube, in descending order of their distances (W-WATER.012), then in ascending order of the row number, then of the column number. After them it holds, in ascending order of their keys, the inflow sources whose source cube belongs to the body and whose source level plus 1 is that donor level, each as a count of donor places equal to its counted inflow rounded down to a whole number (F-FIX.007); a counted inflow below 1 gives no donor place. This rule is evaluated as a part of W-WATER.009.

Origin: GDD §7.1
Question: Q-W2-001
Question: Q-W2-004

### W-WATER.014

The moves of a body of water are made from pairs: for each whole number k from 1 to the smaller of the count of donors (W-WATER.013) and the count of receiver cubes (W-WATER.011), the k-th donor and the k-th receiver cube form the k-th pair. The pairs are taken in ascending order of k. A pair makes a move if its donor is a donor cube whose level lies above the receiving level of its receiver cube, or a donor place whose source level is not below the level of its receiver cube. The first pair that makes no move ends the moves of the body, and the pairs after it make none. A move sets the entry of `water.full` of the receiver cube to true, and then sets the entry of the donor cube to false or, for a donor place, lowers the counted inflow of its inflow source by 1 (F-FIX.003). This rule is evaluated as a part of W-WATER.009.

Origin: GDD §7.1
Question: Q-W2-001
Question: Q-W2-004

## 6. Parameters

- param:terrain.level.min
- param:terrain.level.max
- param:terrain.level.count
- param:water.depth.step

## 7. Commands and events

This file has no command and no event.

## 8. Interactions

This file has no interaction.

## 9. Tests

A probe, a test parameter file, a test build and a raw value in a name are those that section 9 of `F1-numbers-time-jobs.md` and section 9 of `F2-state-snapshots.md` define. The base setup is the one that section 9 of `F3-parameters-match-setup.md` defines. The terrain test parameter file, the column probe, the operation probe, the cell (x, y), a level written with its sign, and the names `x_y`, `at_z` and `minus_z` are those that section 9 of `W1-terrain.md` defines.

**The water build.** A water build is a test build that holds the rules of `F1-numbers-time-jobs.md`, of `F2-state-snapshots.md`, of `F3-parameters-match-setup.md`, of `W1-terrain.md` and of this file, the probes of its case, and no rule of another rule file. It is built with the terrain test parameter file, with the further values that the case states. That file, like every test parameter file, holds `sim.slow_update.interval` as 4 ticks, so the update ticks are the ticks whose numbers are multiples of 4.

**The water match.** A match of a water build from the base setup with the `map_width` and the `map_height` that the case states. Its server is started without clients (F-SETUP.036). Every cell holds the values of W-TERRAIN.006, soil from −7 to 0 and open space above 0, where the column probe does not change them, and every entry of `water.full` is false, where the water probe does not change it.

**The water probe.** A probe that match setup evaluates in act (h) of F-SETUP.002 as a follower of W-WATER.002 (F-TICK.023). It sets the entries of `water.full` of the cubes that the case names to true, and it adds to `water.sources` the inflow sources that the case names, each with its key, its inflow and its counted inflow; a counted inflow that the case does not state is 0. It changes nothing else. An inflow source "at the cell (x, y) and the level z" has the key of the row number y, the column number x and the level z.

**What a test counts.** `full_x_y_at_z` is 1 if the cube of the cell (x, y) at the level z is a full cube (W-WATER.001), and 0 otherwise. `entry_x_y_at_z` is 1 if the entry of `water.full` of that cube is true, and 0 if it is false. `full_cubes_x_y` is the count of full cubes of the cell (x, y), and `full_cubes` the count of full cubes of the map. `water_entries_x_y` is the count of entries of `water.full` of the cell (x, y). `counted_raw_x_y_at_z` is the raw value of the counted inflow of the inflow source at the cell (x, y) and the level z; the raw value of one cube is two to the power `sim.fixed.fraction_bit_count` (F-FIX.002). A name that ends with `after_tick_n` is read after the tick n; every other name of a case that computes ticks is read after the last tick that the case computes. A name that starts with `build_failures` is 1 if the build fails and produces no program, and 0 if it produces a program.

### Case 1: the water of a new cell

- Rules: W-WATER.001, W-WATER.002
- Start: the water match with `map_width` 3 and `map_height` 2
- Action: match setup is evaluated. The test reads the cell (2, 1) and counts the full cubes of the map
- Expected: water_entries_2_1 = 15; computed W2.py
- Expected: entry_2_1_at_minus_7 = 0; computed W2.py
- Expected: entry_2_1_at_7 = 0; computed W2.py
- Expected: full_cubes = 0 cubes; computed W2.py

### Case 2: full cubes and ground cubes

- Rules: W-WATER.001
- Start: the water match with `map_width` 3 and `map_height` 2. The water probe sets the entries of the cubes of the cell (0, 0) at +1 and at 0 and of the cube of the cell (1, 1) at +7 to true. The cube of the cell (0, 0) at 0 is soil
- Action: match setup is evaluated. The test reads the three cubes and counts the full cubes of the map
- Expected: full_0_0_at_1 = 1; computed W2.py
- Expected: full_0_0_at_0 = 0; computed W2.py
- Expected: entry_0_0_at_0 = 1; computed W2.py
- Expected: full_1_1_at_7 = 1; computed W2.py
- Expected: full_cubes = 2 cubes; computed W2.py

### Case 3: the depth step

- Rules: W-WATER.003
- Start: four water builds whose parameter files hold `water.depth.step` with the decimal texts 1, 0, 2 and 1.0
- Action: each build is made
- Expected: build_failures_with_step_1 = 0; computed W2.py
- Expected: build_failures_with_step_0 = 1; computed W2.py
- Expected: build_failures_with_step_2 = 1; computed W2.py
- Expected: build_failures_with_step_with_point = 1; computed W2.py

### Case 4: a cube of water falls one level in each update

- Rules: W-WATER.009, W-WATER.010, W-WATER.011, W-WATER.014
- Start: the water match with `map_width` 1 and `map_height` 1. The water probe sets the entry of the cube of the cell (0, 0) at +4 to true
- Action: 16 ticks are computed
- Expected: full_0_0_at_4_after_tick_3 = 1; computed W2.py
- Expected: full_0_0_at_4_after_tick_4 = 0; computed W2.py
- Expected: full_0_0_at_3_after_tick_4 = 1; computed W2.py
- Expected: full_0_0_at_2_after_tick_8 = 1; computed W2.py
- Expected: full_0_0_at_1_after_tick_12 = 1; computed W2.py
- Expected: full_0_0_at_1_after_tick_16 = 1; computed W2.py
- Expected: full_cubes_after_tick_16 = 1 cubes; computed W2.py

### Case 5: the edges of the map and of the levels

- Rules: W-WATER.004, W-WATER.011, W-WATER.014
- Start: the water match with `map_width` 3 and `map_height` 1. The column probe sets the cells (0, 0) and (2, 0) to open space at every level; the cell (1, 0) keeps soil from −7 to 0. The water probe sets the entries of the cubes of the cell (0, 0) at −7 and at +7 and of the cube of the cell (2, 0) at −6 to true
- Action: 8 ticks are computed
- Expected: full_0_0_at_minus_7 = 1; computed W2.py
- Expected: full_0_0_at_7 = 0; computed W2.py
- Expected: full_0_0_at_5 = 1; computed W2.py
- Expected: full_2_0_at_minus_7 = 1; computed W2.py
- Expected: full_2_0_at_minus_6 = 0; computed W2.py
- Expected: full_cubes = 3 cubes; computed W2.py

### Case 6: a layer of water on flat ground and a pit at a corner

- Rules: W-WATER.004, W-WATER.011, W-WATER.014
- Start: the water match with `map_width` 2 and `map_height` 2. The column probe sets the cell (1, 1) to soil from −7 to −5 and open space above −5. The water probe sets the entry of the cube of the cell (0, 0) at +1 to true
- Action: 8 ticks are computed
- Expected: full_0_0_at_1 = 1; computed W2.py
- Expected: full_cubes_1_1 = 0 cubes; computed W2.py
- Expected: full_cubes = 1 cubes; computed W2.py

### Case 7: water runs over an edge

- Rules: W-WATER.011, W-WATER.014
- Start: the water match with `map_width` 2 and `map_height` 1. The column probe sets the cell (1, 0) to soil from −7 to −3 and open space above −3. The water probe sets the entry of the cube of the cell (0, 0) at +1 to true
- Action: 16 ticks are computed
- Expected: full_0_0_at_1_after_tick_4 = 0; computed W2.py
- Expected: full_1_0_at_1_after_tick_4 = 1; computed W2.py
- Expected: full_1_0_at_minus_2_after_tick_16 = 1; computed W2.py
- Expected: full_cubes_after_tick_16 = 1 cubes; computed W2.py

### Case 8: two shafts joined at the bottom

- Rules: W-WATER.010, W-WATER.011, W-WATER.012, W-WATER.013, W-WATER.014
- Start: the water match with `map_width` 3 and `map_height` 1. The column probe sets the cells (0, 0) and (2, 0) to soil from −7 to −4 and open space above −4, and the cell (1, 0) to soil at every level except −3, where it holds open space. The water probe sets the entries of the cubes of the cell (0, 0) from −3 to +1 and of the cube of the cell (1, 0) at −3 to true
- Action: 16 ticks are computed
- Expected: full_0_0_at_1_after_tick_4 = 0; computed W2.py
- Expected: full_2_0_at_minus_3_after_tick_4 = 1; computed W2.py
- Expected: full_cubes_0_0_after_tick_16 = 3 cubes; computed W2.py
- Expected: full_cubes_2_0_after_tick_16 = 2 cubes; computed W2.py
- Expected: full_1_0_at_minus_3_after_tick_16 = 1; computed W2.py
- Expected: full_0_0_at_minus_1_after_tick_16 = 1; computed W2.py
- Expected: full_2_0_at_minus_2_after_tick_16 = 1; computed W2.py
- Expected: full_cubes_after_tick_16 = 6 cubes; computed W2.py

### Case 9: a flat channel drains toward its outlet

- Rules: W-WATER.012, W-WATER.013, W-WATER.014
- Start: the water match with `map_width` 4 and `map_height` 1. The column probe sets the cell (0, 0) to soil from −7 to −4 and open space above −4, and the cells (1, 0), (2, 0) and (3, 0) to soil from −7 to −1 and open space above −1. The water probe sets the entries of the cubes of the cells (1, 0), (2, 0) and (3, 0) at 0 to true
- Action: 24 ticks are computed
- Expected: full_0_0_at_0_after_tick_4 = 1; computed W2.py
- Expected: full_1_0_at_0_after_tick_4 = 1; computed W2.py
- Expected: full_3_0_at_0_after_tick_4 = 0; computed W2.py
- Expected: full_cubes_0_0_after_tick_24 = 3 cubes; computed W2.py
- Expected: full_0_0_at_minus_3_after_tick_24 = 1; computed W2.py
- Expected: full_0_0_at_0_after_tick_24 = 0; computed W2.py
- Expected: full_cubes_after_tick_24 = 3 cubes; computed W2.py

### Case 10: a flooded tunnel under a roof drains into a shaft

- Rules: W-WATER.010, W-WATER.013, W-WATER.014
- Start: the water match with `map_width` 4 and `map_height` 1. The column probe sets the cell (0, 0) to soil at −7 and open space above −7, and the cells (1, 0), (2, 0) and (3, 0) to soil at every level except −3, where they hold open space. The water probe sets the entries of the cubes of the cells (1, 0), (2, 0) and (3, 0) at −3 to true
- Action: 20 ticks are computed
- Expected: full_3_0_at_minus_3_after_tick_4 = 0; computed W2.py
- Expected: full_0_0_at_minus_3_after_tick_4 = 1; computed W2.py
- Expected: full_cubes_0_0_after_tick_20 = 3 cubes; computed W2.py
- Expected: full_0_0_at_minus_6_after_tick_20 = 1; computed W2.py
- Expected: full_0_0_at_minus_4_after_tick_20 = 1; computed W2.py
- Expected: full_0_0_at_minus_3_after_tick_20 = 0; computed W2.py
- Expected: full_1_0_at_minus_3_after_tick_20 = 0; computed W2.py
- Expected: full_cubes_after_tick_20 = 3 cubes; computed W2.py

### Case 11: two bodies of water in one update

- Rules: W-WATER.009, W-WATER.010, W-WATER.011
- Start: the water match with `map_width` 3 and `map_height` 1. The column probe sets the cells (0, 0) and (2, 0) to soil from −7 to −1 and open space above −1, and the cell (1, 0) to soil from −7 to −4 and open space above −4. The water probe sets the entries of the cubes of the cells (0, 0) and (2, 0) at 0 and at +1 to true
- Action: 20 ticks are computed
- Expected: full_0_0_at_1_after_tick_4 = 0; computed W2.py
- Expected: full_1_0_at_0_after_tick_4 = 1; computed W2.py
- Expected: full_1_0_at_1_after_tick_4 = 0; computed W2.py
- Expected: full_2_0_at_1_after_tick_4 = 1; computed W2.py
- Expected: full_cubes_after_tick_4 = 4 cubes; computed W2.py
- Expected: full_cubes_1_0_after_tick_20 = 4 cubes; computed W2.py
- Expected: full_1_0_at_minus_3_after_tick_20 = 1; computed W2.py
- Expected: full_0_0_at_0_after_tick_20 = 0; computed W2.py
- Expected: full_2_0_at_0_after_tick_20 = 0; computed W2.py
- Expected: full_cubes_after_tick_20 = 4 cubes; computed W2.py

### Case 12: the first cube of a spring

- Rules: W-WATER.006, W-WATER.007, W-WATER.008
- Start: the water match with `map_width` 1 and `map_height` 1. The water probe adds an inflow source at the cell (0, 0) and the level +1 with the inflow 1 cube per second
- Action: 60 ticks are computed
- Expected: full_0_0_at_1_after_tick_20 = 0; computed W2.py
- Expected: counted_raw_0_0_at_1_after_tick_20 = 4294967295; computed W2.py
- Expected: full_0_0_at_1_after_tick_24 = 1; computed W2.py
- Expected: counted_raw_0_0_at_1_after_tick_24 = 858993458; computed W2.py
- Expected: counted_raw_0_0_at_1_after_tick_60 = 5153960755; computed W2.py
- Expected: full_cubes_after_tick_60 = 1 cubes; computed W2.py

### Case 13: a spring fills a bowl up to its own level

- Rules: W-WATER.007, W-WATER.008, W-WATER.013, W-WATER.014
- Start: the water match with `map_width` 3 and `map_height` 1. The column probe sets the cell (0, 0) to soil from −7 to −1 and open space above −1, the cell (1, 0) to soil from −7 to −3 and open space above −3, and the cell (2, 0) to soil from −7 to +1 and open space above +1. The water probe adds an inflow source at the cell (0, 0) and the level 0 with the inflow 10 cubes per second
- Action: 16 ticks are computed
- Expected: full_0_0_at_0_after_tick_4 = 1; computed W2.py
- Expected: full_1_0_at_0_after_tick_4 = 1; computed W2.py
- Expected: counted_raw_0_0_at_0_after_tick_4 = 0; computed W2.py
- Expected: full_1_0_at_minus_2_after_tick_16 = 1; computed W2.py
- Expected: full_1_0_at_0_after_tick_16 = 1; computed W2.py
- Expected: full_0_0_at_1_after_tick_16 = 0; computed W2.py
- Expected: full_1_0_at_1_after_tick_16 = 0; computed W2.py
- Expected: full_cubes_after_tick_16 = 4 cubes; computed W2.py
- Expected: counted_raw_0_0_at_0_after_tick_16 = 12884901888; computed W2.py

### Case 14: inflows below 0, at 0 and above 0

- Rules: W-WATER.007
- Start: the water match with `map_width` 1 and `map_height` 1. The water probe adds three inflow sources at the cell (0, 0): at the level +1 with the inflow −1 cube per second, at the level +3 with the inflow 0, and at the level +5 with the inflow 1 cube per second
- Action: 8 ticks are computed
- Expected: counted_raw_0_0_at_1 = 0; computed W2.py
- Expected: counted_raw_0_0_at_3 = 0; computed W2.py
- Expected: counted_raw_0_0_at_5 = 1717986918; computed W2.py
- Expected: full_cubes = 0 cubes; computed W2.py

### Case 15: soil fills full cubes

- Rules: W-WATER.005
- Start: the water match with `map_width` 7 and `map_height` 1. The column probe sets the cells (0, 0) and (3, 0) to soil from −7 to 0, the cells (1, 0), (2, 0), (4, 0) and (6, 0) to soil from −7 to −3, and the cell (5, 0) to soil from −7 to −2, each with open space above. The water probe sets the entries of the cubes of the cell (1, 0) at −2 and at −1, of the cell (4, 0) at −2 and of the cell (6, 0) at −2 and at −1 to true. The operation probe adds soil to the cubes of the cell (1, 0) at −1, of the cell (4, 0) at −2 and of the cell (6, 0) at −1, in this order
- Action: 1 tick is computed
- Expected: entry_1_0_at_minus_1 = 0; computed W2.py
- Expected: full_1_0_at_minus_2 = 1; computed W2.py
- Expected: full_2_0_at_minus_2 = 1; computed W2.py
- Expected: full_2_0_at_minus_1 = 0; computed W2.py
- Expected: entry_4_0_at_minus_2 = 0; computed W2.py
- Expected: full_cubes_4_0 = 0 cubes; computed W2.py
- Expected: entry_6_0_at_minus_1 = 0; computed W2.py
- Expected: full_5_0_at_minus_1 = 1; computed W2.py
- Expected: full_6_0_at_minus_2 = 1; computed W2.py
- Expected: full_cubes = 4 cubes; computed W2.py

### Case 16: an inflow source under soil

- Rules: W-WATER.007, W-WATER.008
- Start: the water match with `map_width` 1 and `map_height` 1. The water probe adds an inflow source at the cell (0, 0) and the level 0, a cube of soil, with the inflow 10 cubes per second
- Action: 8 ticks are computed
- Expected: full_cubes = 0 cubes; computed W2.py
- Expected: counted_raw_0_0_at_0 = 12884901888; computed W2.py

### Case 17: two displaced cubes of water in one tick

- Rules: W-WATER.005
- Start: the water match with `map_width` 4 and `map_height` 1. The column probe sets the cell (0, 0) to soil from −7 to −2, and the cells (1, 0), (2, 0) and (3, 0) to soil from −7 to −3, each with open space above. The water probe sets the entries of the cubes of the cell (1, 0) at −2 and at −1 and of the cube of the cell (3, 0) at −2 to true. The operation probe adds soil to the cube of the cell (1, 0) at −1 and then to the cube of the cell (3, 0) at −2
- Action: 1 tick is computed
- Expected: entry_1_0_at_minus_1 = 0; computed W2.py
- Expected: entry_3_0_at_minus_2 = 0; computed W2.py
- Expected: full_1_0_at_minus_2 = 1; computed W2.py
- Expected: full_2_0_at_minus_2 = 1; computed W2.py
- Expected: full_0_0_at_minus_1 = 0; computed W2.py
- Expected: full_2_0_at_minus_1 = 0; computed W2.py
- Expected: full_3_0_at_minus_1 = 0; computed W2.py
- Expected: full_cubes = 2 cubes; computed W2.py

### Case 18: two receiver cubes at one receiving level

- Rules: W-WATER.011, W-WATER.014
- Start: the water match with `map_width` 3 and `map_height` 3. The column probe sets the cells (1, 0) and (0, 1) to soil from −7 to −1 and open space above −1. The water probe sets the entry of the cube of the cell (1, 1) at +1 to true
- Action: 4 ticks are computed
- Expected: full_1_1_at_1 = 0; computed W2.py
- Expected: full_1_0_at_1 = 1; computed W2.py
- Expected: full_0_1_at_1 = 0; computed W2.py
- Expected: full_cubes = 1 cubes; computed W2.py

### Case 19: two donor cubes at one distance

- Rules: W-WATER.012, W-WATER.013, W-WATER.014
- Start: the water match with `map_width` 3 and `map_height` 1. The column probe sets the cell (1, 0) to soil from −7 to −2 and open space above −2. The water probe sets the entries of the cubes of the cells (0, 0), (1, 0) and (2, 0) at +1 to true
- Action: 4 ticks are computed
- Expected: full_0_0_at_1 = 0; computed W2.py
- Expected: full_1_0_at_1 = 1; computed W2.py
- Expected: full_2_0_at_1 = 1; computed W2.py
- Expected: full_1_0_at_0 = 1; computed W2.py
- Expected: full_cubes = 3 cubes; computed W2.py

### Case 20: two inflow sources in one body of water

- Rules: W-WATER.013, W-WATER.014
- Start: the water match with `map_width` 3 and `map_height` 1. The column probe sets the cell (2, 0) to soil from −7 to −1 and open space above −1. The water probe sets the entries of the cubes of the cells (0, 0) and (1, 0) at +1 to true, and adds two inflow sources, at the cell (0, 0) and the level +1 and at the cell (1, 0) and the level +1, each with the inflow 0 and the counted inflow 1 cube
- Action: 4 ticks are computed
- Expected: counted_raw_0_0_at_1 = 0; computed W2.py
- Expected: counted_raw_1_0_at_1 = 4294967296; computed W2.py
- Expected: full_2_0_at_1 = 1; computed W2.py
- Expected: full_0_0_at_2 = 0; computed W2.py
- Expected: full_cubes = 3 cubes; computed W2.py

### Case 21: an inflow of one cube in each update

- Rules: W-WATER.007, W-WATER.008
- Start: the water match with `map_width` 1 and `map_height` 1. The water probe adds an inflow source at the cell (0, 0) and the level +1 with the inflow 5 cubes per second
- Action: 16 ticks are computed
- Expected: full_0_0_at_1_after_tick_4 = 1; computed W2.py
- Expected: counted_raw_0_0_at_1_after_tick_4 = 0; computed W2.py
- Expected: counted_raw_0_0_at_1_after_tick_8 = 4294967296; computed W2.py
- Expected: counted_raw_0_0_at_1_after_tick_12 = 8589934592; computed W2.py
- Expected: counted_raw_0_0_at_1_after_tick_16 = 8589934592; computed W2.py
- Expected: full_cubes_after_tick_16 = 1 cubes; computed W2.py

### Case 22: inflow sources outside the map and outside the levels

- Rules: W-WATER.006, W-WATER.007, W-WATER.008
- Start: the water match with `map_width` 1 and `map_height` 1. The water probe adds two inflow sources, each with the inflow 10 cubes per second: one at the cell (1, 0), a cell outside the map, and the level 0, and one at the cell (0, 0) and the level +8, above the highest level
- Action: 8 ticks are computed
- Expected: counted_raw_1_0_at_0 = 12884901888; computed W2.py
- Expected: counted_raw_0_0_at_8 = 12884901888; computed W2.py
- Expected: full_cubes = 0 cubes; computed W2.py

### Case 23: receiving levels stay as they were when the body was formed

- Rules: W-WATER.011, W-WATER.014
- Start: the water match with `map_width` 2 and `map_height` 1. The column probe sets the cell (0, 0) to soil from −7 to −3 and the cell (1, 0) to soil from −7 to −4, each with open space above. The water probe sets the entries of the cubes of the cell (0, 0) at −2, −1 and 0 to true
- Action: 4 ticks are computed
- Expected: full_0_0_at_0 = 0; computed W2.py
- Expected: full_0_0_at_minus_1 = 0; computed W2.py
- Expected: full_0_0_at_minus_2 = 1; computed W2.py
- Expected: full_1_0_at_minus_2 = 1; computed W2.py
- Expected: full_1_0_at_minus_1 = 1; computed W2.py
- Expected: full_cubes = 3 cubes; computed W2.py

### Case 24: a donor cube and a donor place at one donor level

- Rules: W-WATER.013, W-WATER.014
- Start: the water match with `map_width` 2 and `map_height` 1. The column probe sets the cell (0, 0) to soil from −7 to −3 and the cell (1, 0) to soil from −7 to −4, each with open space above. The water probe sets the entries of the cubes of the cell (0, 0) at −2 and −1 to true, and adds an inflow source at the cell (0, 0) and the level −2 with the inflow 0 and the counted inflow 1 cube
- Action: 4 ticks are computed
- Expected: counted_raw_0_0_at_minus_2 = 4294967296; computed W2.py
- Expected: full_0_0_at_minus_1 = 0; computed W2.py
- Expected: full_1_0_at_minus_2 = 1; computed W2.py
- Expected: full_1_0_at_minus_1 = 0; computed W2.py
- Expected: full_cubes = 2 cubes; computed W2.py

## 10. Questions for the owner

- Q-W2-001 (written for the recommended option)
- Q-W2-002 (written for the recommended option)
- Q-W2-003 (written for the recommended option)
- Q-W2-004 (written for the recommended option)

## 11. Choices of the specification

| Choice | Rule | Why a player cannot see or use the difference |
|---|---|---|
| Of several candidates at the lowest level for the water of a displaced cube, the candidate with the lowest row number, and then with the lowest column number, receives it | W-WATER.005 | All candidates lie at the same level and touch the same water; the water stands at the same level whichever cube receives it, and the next update moves it on by the same rules |
| The water of a displaced cube is placed in the tick in which its cube becomes a ground cube, in every tick, and not only in update ticks | W-WATER.005 | The water would wait less than one update otherwise, and it is shown in no cube in between; the cubes that the flow of the next update moves are the same in both cases |
| Displaced cubes of one tick are treated one after another in ascending order of the row number, the column number and the level | W-WATER.005 | Two displaced cubes of one tick come from earthworks of the same tick, and no player controls which of them the simulation treats first; the order decides at most where one cube of water goes, as the same earthworks one tick apart would decide it |
| The bodies of water of one update are formed in ascending order of the row number, the column number and the level of their first cube, and a cube that a move filled joins no later body in the same update | W-WATER.009, W-WATER.010 | The order decides only which of two bodies that touch the same dry cube fills it in one update; the other body moves its water in the next update, and the water of both comes to rest at the same levels |
| Of several receiver cubes with the same receiving level and the same level, the cube with the lowest row number, and then with the lowest column number, comes first | W-WATER.011 | The receiver cubes lie at the same level and touch the same body, and each receives at most one cube in one update; the body reaches the same levels in both orders |
| Of several donor cubes at the same level and the same distance, the cube with the lowest row number, and then with the lowest column number, gives first | W-WATER.013 | The donor cubes lie at the same level of the same body; which of them becomes dry first changes the surface of the water by no level |
| The inflow sources of one body give their donor places in ascending order of their keys, and the inflow sources are counted and fill their source cubes in the same order | W-WATER.007, W-WATER.008, W-WATER.013 | The order changes only which counted inflow is lowered first; the same count of cubes enters the same body, and no player sees a counted inflow |
| An inflow below 0 enters the count as 0 and removes no water | W-WATER.007 | §7.1 names springs and streams only as sources that add water, so no map sets an inflow below 0; the rule states only what the simulation does with such a value |
| The work of the flow is not divided into jobs | W-WATER.009 | Jobs change how fast a tick is computed, not what it computes; the measurement of Phase 4 (§20) checks the time |

## 12. Change history

- Version 1, 2026-12-11: first version, task `PP3-03a`.
