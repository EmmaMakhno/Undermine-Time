# W1 Terrain

## 1. Header

- Systems: `W-TERRAIN`
- GDD sections: §3.1, §3.2, §3.4, §6.2, §8.5
- Needs: F1-numbers-time-jobs.md, F2-state-snapshots.md, F3-parameters-match-setup.md
- Status: reviewed
- Version: 2

## 2. Function

The terrain is the ground of the match: a map of square cells, each a column of 15 levels from −7 to +7, and in each column one cube at each level. A cube is soil, stone, metal ore, time crystal or open space, and a cube of a destroyed structure's rubble records the stone and metal of that structure. The terrain elevation of a cell, the level of its highest cube of ground, is what a player sees as the height of the ground there; the height of a tower, a wall or a glider is not part of it. Each cell also holds its fertility, its timber stock and its surface condition. Digging, mining, filling, slides and collapses change the terrain only by removing a cube, adding a cube of soil or moving a cube, so the stone, metal ore and time crystal of the map never grow. A deposit is a group of cubes whose count grows with its depth below level 0.

## 3. Coverage of the GDD

| GDD section | Sentence | Stated by |
|---|---|---|
| §3.1 | The terrain system has 15 discrete levels: | W-TERRAIN.001, W-TERRAIN.002 |
| §3.1 | Zero represents the nominal ground surface. | W-TERRAIN.001, W-TERRAIN.003, W-TERRAIN.006 |
| §3.1 | Positive levels represent terrain above the nominal ground surface. | W-TERRAIN.001 |
| §3.1 | Negative levels represent terrain below it, including excavated areas, | W-TERRAIN.001 |
| §3.1 | Terrain elevation and building height are separate properties. | W-TERRAIN.009 |
| §3.1 | For example, a tower can stand on terrain at | Explanation: an example of W-TERRAIN.009; the height of a tower is stated by `S2-towers.md` |
| §3.1 | A tunnel can exist at elevation -3 beneath terrain | Explanation: an example of W-TERRAIN.009, by which a cell with an open cube at level −3 below its surface cube at +1 has the terrain elevation +1; case 10 computes it |
| §3.1 | Terrain elevation is bounded to −7 through +7. | Question: Q-W1-004 (§6.2 lets every cube of ground be removed, which leaves a cell without a ground cube and with a terrain elevation below −7; W-TERRAIN.009 is written for the recommended option, and W-TERRAIN.007 keeps every cube within the levels) |
| §3.1 | Structures, the units on them, and gliders occupy heights | Other file: `S2-towers.md` states the height of a tower, which has no maximum; the rule files of walls and of gliders state the height of a wall and the altitude of a glider |
| §3.2 | The simulation divides the world into cells: square columns of | W-TERRAIN.005, W-TERRAIN.007, W-TERRAIN.019 |
| §3.2 | A cube is the volume of one cell at one | W-TERRAIN.007, W-TERRAIN.019 |
| §3.2 | A level is not as tall as a cell is | Other file: `V2-terrain-water-drawing.md` states the height at which a level is drawn; no rule of the simulation reads it |
| §3.2 | A level is about 1.4 m tall, the height of | Explanation: gives sizes in metres as an example; no rule reads a metre |
| §3.2 | A slope of 1 level per cell, which piles and | Explanation: a consequence of the height of a level for the angle at which a slope is drawn |
| §3.2 | The simulation counts whole cells and whole levels; the ratio | W-TERRAIN.001, W-TERRAIN.005 |
| §3.2 | The map's width and height in cells are set independently, | W-TERRAIN.004 |
| §3.2 | A unit crosses a map at 2 cells/s (§10.5), so | Other file: `U2-movement.md` states the time that a unit needs to cross a map |
| §3.2 | The smallest map is 128 cells on each side (provisional). | Other file: `F3-parameters-match-setup.md` states the smallest side of a map, F-SETUP.005 |
| §3.2 | The largest map is 512 cells on each side | Other file: `F3-parameters-match-setup.md` states the largest side of a map, F-SETUP.005 |
| §3.2 | The map generator offers two kinds of map. | Other file: `F3-parameters-match-setup.md` states the kind of map as a setup value, F-SETUP.001 and F-SETUP.010 |
| §3.2 | On a symmetric map, every player's share of the map | Other file: `W7-map-generation.md` states the symmetric map |
| §3.2 | On a balanced map, the shares differ in shape, but | Other file: `W7-map-generation.md` states the balanced map |
| §3.2 | A player's share is the cells closer to its entry | Other file: `W7-map-generation.md` states the share of a player |
| §3.2 | The generator places the stone that sets the population target | Other file: `W7-map-generation.md` states where the generator places stone |
| §3.2 | Every generated map has a number. | Other file: `F3-parameters-match-setup.md` states the map number, F-SETUP.001 and F-SETUP.010 |
| §3.2 | The players see it and can enter it at | Other file: `F3-parameters-match-setup.md` states the map number as a setup value, F-SETUP.001 |
| §3.2 | The generator makes the same map again from that | Other file: `F3-parameters-match-setup.md` states the five setup values from which the map is made, F-SETUP.010; W-TERRAIN.004 and W-TERRAIN.005 read two of them and nothing else |
| §3.2 | Each cell holds, for each level: | W-TERRAIN.007 |
| §3.2 | Material: soil, stone, metal ore, time crystal, or open space | W-TERRAIN.008 |
| §3.2 | For a cube that is rubble: the stone and | W-TERRAIN.010, W-TERRAIN.011 |
| §3.2 | Water: full or dry (§7.1). | Other file: `W2-water.md` states the water of a cube |
| §3.2 | Occupancy by a building, wall, or tunnel. | Other file: `S1-buildings.md` states the occupancy of a cube |
| §3.2 | Each player's map state: black, fog, or visible (§10.6). | Other file: `U5-sight-fog.md` states the map state of each player |
| §3.2 | Each surface cell also holds its fertility (§8.2), timber stock | W-TERRAIN.006, W-TERRAIN.016 |
| §3.2 | A surface cell full of water is a channel cell | Other file: `W3-channels.md` states the channel cell |
| §3.2 | Structural support is not stored either: it follows from the | Other file: `W6-structural-support.md` states that support is computed from the cubes of each column and not stored |
| §3.2 | Movement speed follows from slope (§10.5), mud, and water (§7.3), | Other file: `U2-movement.md` states the movement speed on a cell |
| §3.2 | Godot draws the terrain smoothed. | Other file: `V2-terrain-water-drawing.md` states how the terrain is drawn |
| §3.2 | The simulation stays discrete and deterministic (§19.4). | Other file: `F1-numbers-time-jobs.md` states that the simulation holds whole numbers and fixed-point numbers only (F-FIX.001) and that two runs agree in every bit (F-TICK.031) |
| §3.4 | Terrain elevation must not be confused with structure height. | W-TERRAIN.009 |
| §3.4 | A tower's height is measured from its foundation. | Other file: `S2-towers.md` states the height of a tower |
| §3.4 | A wall has its own geometry and height. | Other file: `S3-walls.md` states the geometry and the height of a wall |
| §3.4 | A glider has an airborne altitude. | Other file: `G1-gliders-anti-air.md` states the altitude of a glider |
| §3.4 | These are related to the terrain coordinate system but | W-TERRAIN.009 |
| §3.4 | This distinction is important for: | Explanation: introduces the list that follows; each item names a system that reads the terrain elevation of W-TERRAIN.009 beside a height of its own |
| §3.4 | Tower scaling. | Other file: `S2-towers.md` states the height of a tower from its foundation |
| §3.4 | Wall clearance. | Other file: `G1-gliders-anti-air.md` states when a glider clears a wall |
| §3.4 | Glider flight. | Other file: `G1-gliders-anti-air.md` states the altitude of a glider above the ground |
| §3.4 | Anti-air combat. | Other file: `G1-gliders-anti-air.md` states the range of anti-air fire toward the ground below a glider |
| §3.4 | Water flow. | Other file: `W2-water.md` states how water flows over the cubes of the terrain |
| §3.4 | Structural support. | Other file: `W6-structural-support.md` states the support of a structure by the cubes below it |
| §3.4 | Building placement. | Other file: `S1-buildings.md` states the flat terrain that a building needs |
| §6.2 | Excavation means digging and mining together: removing any cube | W-TERRAIN.012 |
| §6.2 | Workers dig soil: ordinary ground, farmland, and rubble of | W-TERRAIN.008 |
| §6.2 | Dug soil stays soil wherever it is put. | W-TERRAIN.013, W-TERRAIN.014 |
| §6.2 | Stone, metal ore, and time crystals cannot be dug. | Other file: `X1-digging-tunnels.md` states which cubes a worker digs |
| §6.2 | A worker removes a cube of them only by | Other file: `X1-digging-tunnels.md` states mining and its time, which removes a cube by W-TERRAIN.012 |
| §6.2 | A mined cube becomes the resource, and its place | W-TERRAIN.012 |
| §6.2 | The time to dig a cube of soil and to | Other file: `X1-digging-tunnels.md` states the times of digging and of mining |
| §6.2 | A cube is the volume of one cell at one | W-TERRAIN.007 |
| §6.2 | A worker carries one load at a time: one cube | Other file: `U3-workers-unit-behaviour.md` states that a worker carries one load per trip |
| §6.2 | A mined cube yields one load (§8.5), and food and | Other file: `U3-workers-unit-behaviour.md` states the load of a worker |
| §6.2 | The size of a load in resource units is open | Other file: `U3-workers-unit-behaviour.md` states the size of a load |
| §6.2 | Carrying, at 2 cells/s, moves N/L loads per second | Explanation: a consequence of the movement speed and of one load per trip, which `U2-movement.md` and `U3-workers-unit-behaviour.md` state |
| §6.2 | Removing a cube that has ground above it, by | Other file: `X1-digging-tunnels.md` states the shoring timber of a removal |
| §6.2 | The timber shores the space, so the sides and | Other file: `W4-soil.md` states that nothing under shored space slides |
| §6.2 | Removing a cube with open sky above it costs | Other file: `X1-digging-tunnels.md` states the shoring timber of a removal |
| §6.2 | Consequence: tunnels run through soil. | Explanation: a consequence of the rules of digging and mining in `X1-digging-tunnels.md` |
| §6.2 | A route blocked by stone, ore, or crystal is | Explanation: a consequence of the rules of digging and mining in `X1-digging-tunnels.md` |
| §6.2 | Geology is hidden until a tunnel reaches it (§18.5), | Other file: `U5-sight-fog.md` states when the geology of a cube becomes known |
| §8.5 | Stone is obtained from finite deposits. | W-TERRAIN.012, W-TERRAIN.013, W-TERRAIN.014, W-TERRAIN.017 |
| §8.5 | The quarry extracts, cuts, dresses, and stores stone, up | Other file: `E4-mining-recycling.md` states the quarry |
| §8.5 | Mines extract metal ore (§8.6). | Other file: `E4-mining-recycling.md` states the mine |
| §8.5 | Deposits have finite quantities. | W-TERRAIN.012, W-TERRAIN.013, W-TERRAIN.014 |
| §8.5 | Every stone outcropping and every metal outcropping sits on | Other file: `W7-map-generation.md` states where lodes and pockets lie |
| §8.5 | A deposit is a group of cubes, and every | W-TERRAIN.017 |
| §8.5 | Deposits are small at the surface and grow geometrically | W-TERRAIN.003, W-TERRAIN.017 |
| §8.5 | S0=10 cubes, so a deposit at −7 is 1,280 | W-TERRAIN.017, W-TERRAIN.018 |
| §8.5 | Consequence: deep mining pays, at the cost of excavation, | Explanation: a consequence of W-TERRAIN.017 and of the costs of digging, shoring and flooding in other files |
| §8.5 | Stone can be recovered through recycling, but not without | Other file: `E4-mining-recycling.md` states recycling |

## 4. State

| Name | Type | Unit | Range | Start | Kind |
|---|---|---|---|---|---|
| `terrain.map_width` | whole number (F-FIX.001), one for the match | cells | param:map.size.side_min to param:map.size.side_max | set by W-TERRAIN.004 | reversible |
| `terrain.map_height` | whole number (F-FIX.001), one for the match | cells | param:map.size.side_min to param:map.size.side_max | set by W-TERRAIN.004 | reversible |
| `terrain.material` | list of param:terrain.level.count materials, each one of: soil, stone, metal ore, time crystal, open space; the entry at the position i, counted from 0, is the material of the cube at the level param:terrain.level.min plus i (W-TERRAIN.007); one for each cell | none | each entry soil, stone, metal ore, time crystal or open space | set by W-TERRAIN.005 | reversible |
| `terrain.rubble` | ordered map (F-STATE.007) from a level, a whole number (F-FIX.001), to a record of two fixed-point numbers (F-FIX.002), the stone and the metal; one for each cell | stone and metal | keys param:terrain.level.min to param:terrain.level.max; each number 0 or more | set by W-TERRAIN.005 | reversible |
| `terrain.fertility` | fixed-point number (F-FIX.002), one for each cell | none | 0 or more | set by W-TERRAIN.005 | reversible |
| `terrain.timber` | fixed-point number (F-FIX.002), one for each cell: the timber stock of the cell | timber | 0 or more | set by W-TERRAIN.005 | reversible |
| `terrain.surface_condition` | one of: ordinary, farmland, mud; one for each cell | none | ordinary, farmland or mud | set by W-TERRAIN.005 | reversible |

## 5. Rules

### W-TERRAIN.001

The levels of the terrain are the whole numbers (F-FIX.001) from param:terrain.level.min to param:terrain.level.max. Their count, param:terrain.level.count, is param:terrain.level.max minus param:terrain.level.min, plus 1 (F-PARAM.003). Level z plus 1 lies directly above level z. Level 0 is the nominal ground surface: a level above 0 lies above it, and a level below 0 lies below it. The simulation counts levels as whole numbers only.

Origin: GDD §3.1

### W-TERRAIN.002

The build fails and produces no program if one of these holds. (a) The decimal text of param:terrain.level.min or of param:terrain.level.max holds a decimal point, so that the build does not read it as a whole number (F-FIX.021). (b) param:terrain.level.min is above 0. (c) param:terrain.level.max is below 0.

Origin: GDD §3.1

### W-TERRAIN.003

The depth of the level z is the whole number 0 minus z if z is below 0, and 0 if z is 0 or above 0. The depth is computed when a rule reads it and is no state value.

Origin: GDD §3.1, §8.5
Question: Q-W1-001

### W-TERRAIN.004

Match setup evaluates this rule in act (h) of F-SETUP.002. The rule sets `terrain.map_width` to the setup value `map_width` and `terrain.map_height` to the setup value `map_height`.

Origin: GDD §3.2

### W-TERRAIN.005

Match setup evaluates this rule in act (h) of F-SETUP.002. The rule creates the cells of the map: one cell for each pair of a column number from 0 to `terrain.map_width` minus 1 and a row number from 0 to `terrain.map_height` minus 1 (F-STATE.009). For each cell it adds the state entries of `terrain.material`, `terrain.rubble`, `terrain.fertility`, `terrain.timber` and `terrain.surface_condition` (F-SNAP.001) to the reversible state, with the values of W-TERRAIN.006.

Origin: GDD §3.2

### W-TERRAIN.006

A cell that W-TERRAIN.005 creates receives these values. (a) `terrain.material`: soil at every level from param:terrain.level.min to 0, and open space at every level above 0. (b) `terrain.rubble`: the empty ordered map. (c) `terrain.fertility`: 1. (d) `terrain.timber`: 0. (e) `terrain.surface_condition`: ordinary.

Origin: GDD §3.1, §3.2, §8.2

### W-TERRAIN.007

Each cell holds exactly one cube at each level, and no cube above param:terrain.level.max or below param:terrain.level.min. The material of the cube of a cell at the level z is the entry of `terrain.material` of that cell at the position z minus param:terrain.level.min, counted from 0. A rule that changes the material of a cube changes that entry and no other.

Origin: GDD §3.1, §3.2

### W-TERRAIN.008

The material of a cube is one of five: soil, stone, metal ore, time crystal and open space. A cube whose material is open space is an open cube; every other cube is a ground cube. Ordinary ground, farmland and rubble of soil are cubes of soil: neither the surface condition of a cell nor the record of a rubble cube changes the material of a cube.

Origin: GDD §3.2, §6.2

### W-TERRAIN.009

The surface cube of a cell is the ground cube of that cell with the highest level. The terrain elevation of a cell is the level of its surface cube, and the terrain elevation of a cell without a ground cube is param:terrain.level.min minus 1. The terrain elevation depends on `terrain.material` of the cell alone and on no value of a structure, a unit or a glider; it is computed when a rule reads it and is no state value.

Origin: GDD §3.1, §3.4
Question: Q-W1-004

### W-TERRAIN.010

A ground cube is a rubble cube if `terrain.rubble` of its cell holds an entry whose key is the level of the cube. The value of that entry is the record of the rubble cube: the stone and the metal that the cube records. An entry whose key is the level of an open cube makes no cube a rubble cube and is the record of no cube. The record of a cube does not change its material, and the cubes above a rubble cube do not change its record.

Origin: GDD §3.2, §6.3
Question: Q-W1-005

### W-TERRAIN.011

When a rule gives a ground cube a record of the stone s and the metal m, two fixed-point numbers (F-FIX.002), a value of s or of m below 0 is first replaced by 0. If the cube is a rubble cube, the stone of its record becomes the sum of that stone and s, and the metal of its record becomes the sum of that metal and m (F-FIX.003). If the cube is no rubble cube, `terrain.rubble` of its cell receives an entry with the level of the cube as its key and the record of the stone s and the metal m. A record that a rule gives to an open cube is not kept, and no state value changes; W-TERRAIN.019 states a record for a cell outside the map or a level outside the levels. A record is evaluated as a part of the rule that gives it, in the step of the tick of that rule.

Origin: GDD §3.2, §6.3

### W-TERRAIN.012

A removal of a ground cube removes the entry of the cube from `terrain.rubble` of its cell if the cube is a rubble cube, and then sets the material of the cube to open space. Every ground cube can be removed, whatever its level, its material and the cubes above it. A removal is evaluated as a part of the rule that applies it, in the step of the tick of that rule. A removal of an open cube changes no state value; W-TERRAIN.019 states a removal for a cell outside the map or a level outside the levels.

Origin: GDD §6.2, §6.3
Question: Q-W1-004

### W-TERRAIN.013

An addition of soil to an open cube removes from `terrain.rubble` of its cell the entry whose key is the level of the cube, if the cell holds one, and then sets the material of the cube to soil. An addition of soil is evaluated as a part of the rule that applies it, in the step of the tick of that rule. An addition of soil to a ground cube changes no state value; W-TERRAIN.019 states an addition of soil for a cell outside the map or a level outside the levels.

Origin: GDD §6.2
Question: Q-W1-005

### W-TERRAIN.014

A move of a ground cube A to an open cube B makes three changes in this order. (a) If `terrain.rubble` of the cell of B holds an entry whose key is the level of B, that entry is removed. (b) If A is a rubble cube, its entry is removed from `terrain.rubble` of its cell, and `terrain.rubble` of the cell of B receives an entry with the level of B as its key and the record of A. (c) The material of B is set to the material of A, and then the material of A to open space. A move is evaluated as a part of the rule that applies it, in the step of the tick of that rule. A move from an open cube, and a move to a ground cube, change no state value; W-TERRAIN.019 states a move for a cell outside the map or a level outside the levels.

Origin: GDD §6.3, §6.5
Question: Q-W1-003
Question: Q-W1-005

### W-TERRAIN.016

When a removal, an addition of soil or a move changes the terrain elevation of a cell, the same removal, addition or move then sets `terrain.timber` of that cell to 0 and `terrain.surface_condition` of that cell to ordinary; `terrain.fertility` of the cell keeps its value. The terrain elevation before and after is read by W-TERRAIN.009, before and after the change of `terrain.material`. A move that changes the terrain elevation of two cells does so for each of the two.

Origin: GDD §3.2, §7.5, §8.2
Question: Q-W1-002

### W-TERRAIN.017

The deposit size at the level z is the count of cubes of one deposit at the level z: param:deposit.size.surface_amount multiplied by param:deposit.size.depth_factor to the power of the depth of the level z (W-TERRAIN.003); a power with the exponent 0 is 1. The power and the product are exact: they are formed from the exact values of the decimal texts of the two parameters, without rounding and without limiting (F-FIX.018). The exact product is then rounded down to a whole number (F-FIX.007), and a whole number above the largest whole number is replaced by the largest whole number. The terrain holds a deposit as its cubes alone and stores no count and no amount of a deposit.

Origin: GDD §8.5
Question: Q-W1-001

### W-TERRAIN.018

The build fails and produces no program if param:deposit.size.surface_amount is below 0 or param:deposit.size.depth_factor is below 0.

Origin: GDD §8.5

### W-TERRAIN.019

A cell outside the map is a pair of a column number and a row number for which W-TERRAIN.005 creates no cell. Such a cell has no cube and no terrain elevation (W-TERRAIN.009), and no cell has a cube at a level below param:terrain.level.min or above param:terrain.level.max (W-TERRAIN.007). A removal (W-TERRAIN.012), an addition of soil (W-TERRAIN.013) or a record (W-TERRAIN.011) for a cell outside the map or for such a level changes no state value, and a move (W-TERRAIN.014) changes no state value if the cell or the level of one of its two cubes is such a cell or such a level. This rule is evaluated as a part of the rule that applies the removal, the addition of soil, the record or the move, in the step of the tick of that rule.

Origin: GDD §3.1, §3.2

## 6. Parameters

- param:terrain.level.min
- param:terrain.level.max
- param:terrain.level.count
- param:deposit.size.surface_amount
- param:deposit.size.depth_factor

## 7. Commands and events

This file has no command and no event.

## 8. Interactions

This file has no interaction.

## 9. Tests

A probe, a test parameter file, a test build and a raw value in a name are those that section 9 of `F1-numbers-time-jobs.md` and section 9 of `F2-state-snapshots.md` define. The setup test parameter file, the base setup and the computer setup are those that section 9 of `F3-parameters-match-setup.md` defines.

**The terrain test parameter file.** It is the setup test parameter file in which `map.size.side_min` is 1 cell. The number 1 is a starting value of the cases; it lets a case start a match on a map of a few cells.

**The terrain build.** A terrain build is a test build that holds the rules of `F1-numbers-time-jobs.md`, of `F2-state-snapshots.md`, of `F3-parameters-match-setup.md` and of this file, the probes of its case, and no rule of another rule file. It is built with the terrain test parameter file, with the further values that the case states. No rule of `W7-map-generation.md` is part of it, so every cell holds the values of W-TERRAIN.006 until a probe changes them.

**The terrain match.** It is a match of a terrain build from the base setup with `map_width` 3 and `map_height` 2, unless the case states other values. Its server is started without clients (F-SETUP.036).

**The column probe.** A probe that match setup evaluates in act (h) of F-SETUP.002 as a follower of W-TERRAIN.005 (F-TICK.023). It sets the state values of the cells that the case names to the values that the case states, and changes nothing else. A level whose material the case does not state keeps the material of W-TERRAIN.006.

**The operation probe.** A probe evaluated in `step_terrain` of the tick 1. It applies, in the order in which the case lists them, the removals (W-TERRAIN.012), the additions of soil (W-TERRAIN.013), the moves (W-TERRAIN.014) and the records (W-TERRAIN.011) that the case names, and nothing else. A case with the operation probe computes 1 tick after match setup and reads the state values after that tick.

**Cells and levels in a case.** The cell (x, y) is the cell with the column number x and the row number y. A level is written with its sign, as in the GDD: −3 is the level 0 minus 3.

**What a test counts.** A material is written as a number: soil 0, stone 1, metal ore 2, time crystal 3, open space 4. A surface condition is written as a number: ordinary 0, farmland 1, mud 2. In a name, `x_y` names the cell (x, y), `at_z` the level z and `minus_z` the level 0 minus z. A name `material_x_y_at_z` is the material of the cube of the cell (x, y) at the level z. `elevation_x_y` is the terrain elevation of W-TERRAIN.009. `soil_cubes_x_y`, `ground_cubes_x_y` and `open_cubes_x_y` count cubes of the cell (x, y); `soil_cubes`, `stone_cubes`, `metal_ore_cubes`, `time_crystal_cubes` and `open_cubes` count cubes of the whole map. `rubble_entries_x_y` is the count of entries of `terrain.rubble` of the cell, and `rubble_stone_x_y_at_z` and `rubble_metal_x_y_at_z` are the two numbers of the record of the cube. `fertility_x_y`, `timber_x_y` and `condition_x_y` are `terrain.fertility`, `terrain.timber` and `terrain.surface_condition` of the cell. `cells` is the count of cells of the map, and `highest_column` and `highest_row` are the highest column number and the highest row number of a cell. `level_count` is the count of levels of W-TERRAIN.001; `material_entries` is the count of entries of `terrain.material` of the cell (2, 1); `lowest_cube_level` and `highest_cube_level` are the lowest and the highest level at which the cell (2, 1) has a cube. A name that starts with `depth_of_level` is the depth of W-TERRAIN.003, and a name that starts with `deposit_size` is the deposit size of W-TERRAIN.017. A name that starts with `build_failures` is 1 if the build fails and produces no program, and 0 if it produces a program. A name that starts with `started` is 1 if match setup starts a match, and 0 if it rejects the setup.

### Case 1: the levels of a cell

- Rules: W-TERRAIN.001, W-TERRAIN.007
- Start: the terrain match
- Action: match setup is evaluated. The test reads the count of levels, the count of entries of `terrain.material` of the cell (2, 1), and the lowest and the highest level at which the cell (2, 1) has a cube
- Expected: level_count = 15 levels; GDD §3.1
- Expected: material_entries = 15; computed W1.py
- Expected: lowest_cube_level = -7 levels; computed W1.py
- Expected: highest_cube_level = 7 levels; computed W1.py

### Case 2: other limits of the levels

- Rules: W-TERRAIN.001, W-TERRAIN.006, W-TERRAIN.007
- Start: the terrain match, in a terrain build whose parameter file holds `terrain.level.min` −3 and `terrain.level.max` 5
- Action: match setup is evaluated. The test reads the values of case 1 and counts the cubes of the cell (2, 1)
- Expected: level_count = 9 levels; computed W1.py
- Expected: material_entries = 9; computed W1.py
- Expected: lowest_cube_level = -3 levels; computed W1.py
- Expected: highest_cube_level = 5 levels; computed W1.py
- Expected: soil_cubes_2_1 = 4 cubes; computed W1.py
- Expected: open_cubes_2_1 = 5 cubes; computed W1.py

### Case 3: the lowest level at its limit

- Rules: W-TERRAIN.001, W-TERRAIN.002, W-TERRAIN.006
- Start: three terrain builds whose parameter files hold `terrain.level.min` 0, 1 and −1, each with `terrain.level.max` 7. In the build with 0, the terrain match
- Action: each build is made; in the build with 0, match setup is evaluated and the test reads the cell (2, 1)
- Expected: build_failures_with_lowest_0 = 0; computed W1.py
- Expected: build_failures_with_lowest_1 = 1; computed W1.py
- Expected: build_failures_with_lowest_minus_1 = 0; computed W1.py
- Expected: level_count_with_lowest_0 = 8 levels; computed W1.py
- Expected: soil_cubes_2_1_with_lowest_0 = 1 cubes; computed W1.py
- Expected: elevation_2_1_with_lowest_0 = 0 levels; computed W1.py

### Case 4: the highest level at its limit

- Rules: W-TERRAIN.002, W-TERRAIN.006
- Start: three terrain builds whose parameter files hold `terrain.level.max` 0, −1 and 1, each with `terrain.level.min` −7. In the build with 0, the terrain match
- Action: each build is made; in the build with 0, match setup is evaluated and the test reads the cell (2, 1)
- Expected: build_failures_with_highest_0 = 0; computed W1.py
- Expected: build_failures_with_highest_minus_1 = 1; computed W1.py
- Expected: build_failures_with_highest_1 = 0; computed W1.py
- Expected: open_cubes_2_1_with_highest_0 = 0 cubes; computed W1.py
- Expected: elevation_2_1_with_highest_0 = 0 levels; computed W1.py

### Case 5: a level parameter with a decimal point

- Rules: W-TERRAIN.002
- Start: two terrain builds: one whose parameter file holds `terrain.level.min` with the decimal text -7.0, and one whose parameter file holds `terrain.level.max` with the decimal text 7.5
- Action: each build is made
- Expected: build_failures_with_lowest_with_point = 1; computed W1.py
- Expected: build_failures_with_highest_with_point = 1; computed W1.py

### Case 6: the depth of a level

- Rules: W-TERRAIN.003
- Start: a terrain build
- Action: the test reads the depth of the levels −7, −1, 0, +1 and +7
- Expected: depth_of_level_minus_7 = 7 levels; computed W1.py
- Expected: depth_of_level_minus_1 = 1 levels; computed W1.py
- Expected: depth_of_level_0 = 0 levels; computed W1.py
- Expected: depth_of_level_1 = 0 levels; computed W1.py
- Expected: depth_of_level_7 = 0 levels; computed W1.py

### Case 7: the width and the height of the map

- Rules: W-TERRAIN.004, W-TERRAIN.005
- Start: three terrain matches, the first with `map_width` 130 and `map_height` 250, the second with `map_width` 250 and `map_height` 130, the third with `map_width` 1 and `map_height` 1
- Action: match setup is evaluated for each match, and in the first match 3 ticks are computed. The test reads `terrain.map_width`, `terrain.map_height`, the count of cells and the highest column number and row number of a cell: in the first match after the tick 3, in the other two after match setup
- Expected: terrain.map_width = 130 cells; computed W1.py
- Expected: terrain.map_height = 250 cells; computed W1.py
- Expected: cells = 32500 cells; computed W1.py
- Expected: highest_column = 129; computed W1.py
- Expected: highest_row = 249; computed W1.py
- Expected: map_width_of_second_match = 250 cells; computed W1.py
- Expected: map_height_of_second_match = 130 cells; computed W1.py
- Expected: cells_of_second_match = 32500 cells; computed W1.py
- Expected: highest_column_of_second_match = 249; computed W1.py
- Expected: highest_row_of_second_match = 129; computed W1.py
- Expected: map_width_of_third_match = 1 cells; computed W1.py
- Expected: map_height_of_third_match = 1 cells; computed W1.py
- Expected: cells_of_third_match = 1 cells; computed W1.py
- Expected: highest_column_of_third_match = 0; computed W1.py
- Expected: highest_row_of_third_match = 0; computed W1.py

### Case 8: the starting values of a cell

- Rules: W-TERRAIN.005, W-TERRAIN.006
- Start: the terrain match
- Action: match setup is evaluated. The test reads the cell (2, 1) and counts the cubes of the map
- Expected: cells = 6 cells; computed W1.py
- Expected: soil_cubes_2_1 = 8 cubes; computed W1.py
- Expected: open_cubes_2_1 = 7 cubes; computed W1.py
- Expected: material_2_1_at_minus_1 = 0; computed W1.py
- Expected: material_2_1_at_0 = 0; computed W1.py
- Expected: material_2_1_at_1 = 4; computed W1.py
- Expected: rubble_entries_2_1 = 0; computed W1.py
- Expected: fertility_2_1 = 1; computed W1.py
- Expected: timber_2_1 = 0 timber; computed W1.py
- Expected: condition_2_1 = 0; computed W1.py
- Expected: elevation_2_1 = 0 levels; computed W1.py
- Expected: soil_cubes = 48 cubes; computed W1.py
- Expected: stone_cubes = 0 cubes; computed W1.py

### Case 9: the materials of the cubes

- Rules: W-TERRAIN.007, W-TERRAIN.008
- Start: the terrain match with the column probe. The cell (0, 0) holds stone at −7, metal ore at −6, time crystal at −5, soil from −4 to 0 and open space above 0; its `terrain.surface_condition` is farmland, and its cube at 0 has the record of the stone 8 and the metal 2
- Action: match setup is evaluated. The test reads the cell (0, 0), and the entry of `terrain.material` of the cell (0, 0) at the position 0 and at the position 14
- Expected: first_material_entry_0_0 = 1; computed W1.py
- Expected: last_material_entry_0_0 = 4; computed W1.py
- Expected: material_0_0_at_minus_7 = 1; computed W1.py
- Expected: material_0_0_at_minus_6 = 2; computed W1.py
- Expected: material_0_0_at_minus_5 = 3; computed W1.py
- Expected: material_0_0_at_minus_4 = 0; computed W1.py
- Expected: material_0_0_at_0 = 0; computed W1.py
- Expected: material_0_0_at_1 = 4; computed W1.py
- Expected: ground_cubes_0_0 = 8 cubes; computed W1.py
- Expected: open_cubes_0_0 = 7 cubes; computed W1.py
- Expected: soil_cubes_0_0 = 5 cubes; computed W1.py

### Case 10: the terrain elevation of a cell

- Rules: W-TERRAIN.009
- Start: the terrain match with the column probe. The cell (0, 0) holds soil from −7 to +1, except open space at −3, and open space above +1; its cube at +1 has the record of the stone 4 and the metal 0, its `terrain.surface_condition` is mud and its `terrain.timber` is 3. The cell (1, 0) holds soil at −7 and open space at every other level. The cell (2, 0) holds open space at every level. The cell (0, 1) holds soil at every level. The cell (1, 1) holds soil from −7 to +6 and open space at +7. The cell (2, 1) holds soil at −7 and −6, open space from −5 to +3, stone at +4 and open space above +4
- Action: match setup is evaluated. The test reads the terrain elevation of each cell
- Expected: elevation_0_0 = 1 levels; computed W1.py
- Expected: elevation_1_0 = -7 levels; computed W1.py
- Expected: elevation_2_0 = -8 levels; computed W1.py
- Expected: elevation_0_1 = 7 levels; computed W1.py
- Expected: elevation_1_1 = 6 levels; computed W1.py
- Expected: elevation_2_1 = 4 levels; computed W1.py

### Case 11: the record of a rubble cube

- Rules: W-TERRAIN.010, W-TERRAIN.011
- Start: the terrain match with the operation probe. It gives, in this order: the cube of the cell (0, 0) at 0 the record of the stone 30 and the metal 4.5; the same cube the record of the stone 12.25 and the metal 0; the cube of the cell (1, 0) at 0 the record of the stone 7 and the metal 2; the cube of the cell (2, 0) at +3, an open cube, the record of the stone 5 and the metal 5; the cube of the cell (0, 1) at −2 the record of the stone −6 and the metal 3; the cube of the cell (1, 0) at 0 the record of the stone −3 and the metal 1; the cube of the cell (1, 1) at 0 the record of the stone 0 minus the smallest unit of F-FIX.002 and the metal of the smallest unit; the cube of the cell (2, 1) at 0 the record of the stone of the smallest unit and the metal 0 minus the smallest unit
- Action: 1 tick is computed
- Expected: rubble_entries_0_0 = 1; computed W1.py
- Expected: rubble_stone_0_0_at_0 = 42.25 stone; computed W1.py
- Expected: rubble_metal_0_0_at_0 = 4.5 metal; computed W1.py
- Expected: rubble_stone_1_0_at_0 = 7 stone; computed W1.py
- Expected: rubble_metal_1_0_at_0 = 3 metal; computed W1.py
- Expected: rubble_entries_2_0 = 0; computed W1.py
- Expected: rubble_stone_0_1_at_minus_2 = 0 stone; computed W1.py
- Expected: rubble_metal_0_1_at_minus_2 = 3 metal; computed W1.py
- Expected: rubble_stone_1_1_at_0 = 0 stone; computed W1.py
- Expected: rubble_metal_1_1_at_0 = 0.00000000023283064365386962890625 metal; computed W1.py
- Expected: rubble_stone_2_1_at_0 = 0.00000000023283064365386962890625 stone; computed W1.py
- Expected: rubble_metal_2_1_at_0 = 0 metal; computed W1.py
- Expected: material_0_0_at_0 = 0; computed W1.py
- Expected: elevation_0_0 = 0 levels; computed W1.py

### Case 12: a removal

- Rules: W-TERRAIN.012, W-TERRAIN.016
- Start: the terrain match with the column probe and the operation probe. The column probe gives the cube of the cell (0, 0) at 0 the record of the stone 9 and the metal 1, and sets the cell (0, 0) to the surface condition farmland, the timber 2.5 and the fertility 0.5, and the cell (1, 0) to the surface condition mud, the timber 1 and the fertility 0.75. The operation probe removes, in this order: the cube of the cell (0, 0) at 0; the cube of the cell (1, 0) at −3; the cube of the cell (2, 0) at +2, an open cube
- Action: 1 tick is computed
- Expected: material_0_0_at_0 = 4; computed W1.py
- Expected: rubble_entries_0_0 = 0; computed W1.py
- Expected: elevation_0_0 = -1 levels; computed W1.py
- Expected: timber_0_0 = 0 timber; computed W1.py
- Expected: condition_0_0 = 0; computed W1.py
- Expected: fertility_0_0 = 0.5; computed W1.py
- Expected: material_1_0_at_minus_3 = 4; computed W1.py
- Expected: elevation_1_0 = 0 levels; computed W1.py
- Expected: condition_1_0 = 2; computed W1.py
- Expected: timber_1_0 = 1 timber; computed W1.py
- Expected: fertility_1_0 = 0.75; computed W1.py
- Expected: open_cubes_2_0 = 7 cubes; computed W1.py
- Expected: elevation_2_0 = 0 levels; computed W1.py

### Case 13: the removal of the last ground cube

- Rules: W-TERRAIN.009, W-TERRAIN.012
- Start: the terrain match with the column probe and the operation probe. The column probe sets the cell (0, 0) to soil at −7 and open space at every other level, and the cell (1, 0) to stone at −7 and open space at every other level. The operation probe removes, in this order: the cube of the cell (0, 0) at −7; the cube of the cell (1, 0) at −7; the cube of the cell (2, 0) at −7, below seven cubes of soil
- Action: 1 tick is computed
- Expected: ground_cubes_0_0 = 0 cubes; computed W1.py
- Expected: elevation_0_0 = -8 levels; computed W1.py
- Expected: material_1_0_at_minus_7 = 4; computed W1.py
- Expected: elevation_1_0 = -8 levels; computed W1.py
- Expected: material_2_0_at_minus_7 = 4; computed W1.py
- Expected: ground_cubes_2_0 = 7 cubes; computed W1.py
- Expected: elevation_2_0 = 0 levels; computed W1.py

### Case 14: an addition of soil

- Rules: W-TERRAIN.013, W-TERRAIN.016
- Start: the terrain match with the column probe and the operation probe. The column probe sets the cell (0, 0) to the surface condition mud, the timber 4 and the fertility 2.5, and the cell (1, 0) to open space at −2, the surface condition farmland and the timber 0.5. The operation probe adds soil, in this order: to the cube of the cell (0, 0) at +1; to the cube of the cell (1, 0) at −2; to the cube of the cell (2, 0) at 0, a ground cube
- Action: 1 tick is computed
- Expected: material_0_0_at_1 = 0; computed W1.py
- Expected: elevation_0_0 = 1 levels; computed W1.py
- Expected: condition_0_0 = 0; computed W1.py
- Expected: timber_0_0 = 0 timber; computed W1.py
- Expected: fertility_0_0 = 2.5; computed W1.py
- Expected: rubble_entries_0_0 = 0; computed W1.py
- Expected: material_1_0_at_minus_2 = 0; computed W1.py
- Expected: elevation_1_0 = 0 levels; computed W1.py
- Expected: condition_1_0 = 1; computed W1.py
- Expected: timber_1_0 = 0.5 timber; computed W1.py
- Expected: soil_cubes_2_0 = 8 cubes; computed W1.py
- Expected: elevation_2_0 = 0 levels; computed W1.py

### Case 15: a move of a cube

- Rules: W-TERRAIN.014, W-TERRAIN.016
- Start: the terrain match with the column probe and the operation probe. The column probe sets the cell (0, 0) to soil from −7 to +2 and open space above +2, with the record of the stone 6 and the metal 3 at +2, the surface condition farmland and the timber 1.5; the cell (1, 0) to the surface condition mud; and the cell (2, 0) to soil from −7 to −2, open space at −1, stone at 0 and open space above 0. The operation probe moves, in this order: the cube of the cell (0, 0) at +2 to the cube of the cell (1, 0) at +1; the cube of the cell (2, 0) at 0 to the cube of the cell (2, 0) at −1; the cube of the cell (2, 1) at +3, an open cube, to the cube of the cell (1, 1) at +1; the cube of the cell (0, 1) at 0 to the cube of the cell (1, 1) at 0, a ground cube
- Action: 1 tick is computed
- Expected: material_0_0_at_2 = 4; computed W1.py
- Expected: material_1_0_at_1 = 0; computed W1.py
- Expected: rubble_entries_0_0 = 0; computed W1.py
- Expected: rubble_stone_1_0_at_1 = 6 stone; computed W1.py
- Expected: rubble_metal_1_0_at_1 = 3 metal; computed W1.py
- Expected: elevation_0_0 = 1 levels; computed W1.py
- Expected: elevation_1_0 = 1 levels; computed W1.py
- Expected: condition_0_0 = 0; computed W1.py
- Expected: timber_0_0 = 0 timber; computed W1.py
- Expected: condition_1_0 = 0; computed W1.py
- Expected: material_2_0_at_minus_1 = 1; computed W1.py
- Expected: material_2_0_at_0 = 4; computed W1.py
- Expected: elevation_2_0 = -1 levels; computed W1.py
- Expected: stone_cubes = 1 cubes; computed W1.py
- Expected: material_1_1_at_1 = 4; computed W1.py
- Expected: material_0_1_at_0 = 0; computed W1.py
- Expected: elevation_0_1 = 0 levels; computed W1.py
- Expected: elevation_1_1 = 0 levels; computed W1.py

### Case 16: the counts of the cubes of a resource

- Rules: W-TERRAIN.012, W-TERRAIN.013, W-TERRAIN.014
- Start: the terrain match with the column probe and the operation probe. The column probe sets the cell (0, 0) to stone from −7 to −5, metal ore at −4, time crystal at −3, soil from −2 to 0 and open space above 0. The operation probe, in this order: removes the cube of the cell (0, 0) at −5; adds soil to the cube of the cell (0, 0) at −5; moves the cube of the cell (0, 0) at 0 to the cube of the cell (1, 0) at +1; moves the cube of the cell (0, 0) at −3 to the cube of the cell (2, 0) at +1
- Action: 1 tick is computed. The test counts the cubes of each material on the map
- Expected: stone_cubes = 2 cubes; computed W1.py
- Expected: metal_ore_cubes = 1 cubes; computed W1.py
- Expected: time_crystal_cubes = 1 cubes; computed W1.py
- Expected: soil_cubes = 44 cubes; computed W1.py
- Expected: open_cubes = 42 cubes; computed W1.py
- Expected: material_0_0_at_minus_5 = 0; computed W1.py
- Expected: material_2_0_at_1 = 3; computed W1.py

### Case 17: the deposit sizes of §8.5

- Rules: W-TERRAIN.003, W-TERRAIN.017
- Start: a terrain build
- Action: the test reads the deposit size at the levels −7, −6, −1, 0, +1 and +7, and divides the deposit size at −7 by the deposit size at 0
- Expected: deposit_size_at_level_minus_7 = 1280 cubes; GDD §8.5
- Expected: deposit_size_at_level_0 = 10 cubes; GDD §8.5
- Expected: deposit_size_ratio = 128; GDD §8.5
- Expected: deposit_size_minus_7 = 1280 cubes; computed W1.py
- Expected: deposit_size_minus_6 = 640 cubes; computed W1.py
- Expected: deposit_size_minus_1 = 20 cubes; computed W1.py
- Expected: deposit_size_0 = 10 cubes; computed W1.py
- Expected: deposit_size_1 = 10 cubes; computed W1.py
- Expected: deposit_size_7 = 10 cubes; computed W1.py
- Expected: size_ratio_minus_7_to_0 = 128; computed W1.py

### Case 18: a deposit size with a factor that is no whole number

- Rules: W-TERRAIN.017
- Start: a terrain build whose parameter file holds `deposit.size.surface_amount` 3 and `deposit.size.depth_factor` 1.5
- Action: the test reads the deposit size at the levels −1, −2, −7, 0 and +1. The exact products are 4.5, 6.75, 51.2578125, 3 and 3
- Expected: deposit_size_minus_1 = 4 cubes; computed W1.py
- Expected: deposit_size_minus_2 = 6 cubes; computed W1.py
- Expected: deposit_size_minus_7 = 51 cubes; computed W1.py
- Expected: deposit_size_0 = 3 cubes; computed W1.py
- Expected: deposit_size_1 = 3 cubes; computed W1.py

### Case 19: exact decimal texts and the exponent 0

- Rules: W-TERRAIN.017
- Start: three terrain builds: two whose parameter files hold `deposit.size.surface_amount` 10, the first with `deposit.size.depth_factor` 1.7 and the second with `deposit.size.depth_factor` 0; and a third whose parameter file holds `deposit.size.surface_amount` 1.7 and `deposit.size.depth_factor` 10. The fixed-point number of 1.7 (F-FIX.009) lies below 1.7, so a product formed from it lies below 17 at the level −1, in the first and in the third build
- Action: the test reads the deposit size at the levels −1 and −2 in the first build, at the levels 0 and −1 in the second, and at the level −1 in the third
- Expected: deposit_size_minus_1 = 17 cubes; computed W1.py
- Expected: deposit_size_minus_2 = 28 cubes; computed W1.py
- Expected: deposit_size_0_with_factor_0 = 10 cubes; computed W1.py
- Expected: deposit_size_minus_1_with_factor_0 = 0 cubes; computed W1.py
- Expected: deposit_size_minus_1_with_amount_with_point = 17 cubes; computed W1.py

### Case 20: the largest deposit size

- Rules: W-TERRAIN.017
- Start: four terrain builds: the first with `deposit.size.surface_amount` 9223372036854775807 and `deposit.size.depth_factor` 1; the second with 4611686018427387904 and 2; the third with 4611686018427387903 and 2; the fourth with 0.25 and 4294967296
- Action: the test reads the deposit size at the level −1 in the first three builds and at the level −2 in the fourth. The exact products of the first three are the largest whole number, the largest whole number plus 1, and the largest whole number minus 1. In the fourth, the exact power is 18446744073709551616, above the largest whole number, and the exact product is 4611686018427387904
- Expected: deposit_size_at_largest = 9223372036854775807 cubes; computed W1.py
- Expected: deposit_size_above_largest = 9223372036854775807 cubes; computed W1.py
- Expected: deposit_size_below_largest = 9223372036854775806 cubes; computed W1.py
- Expected: deposit_size_with_power_above_largest = 4611686018427387904 cubes; computed W1.py

### Case 21: deposit parameters below 0

- Rules: W-TERRAIN.018
- Start: six terrain builds: three whose parameter files hold `deposit.size.surface_amount` 0, −1 and 1, and three whose parameter files hold `deposit.size.depth_factor` 0, −1 and 1. Two more setups in a terrain build: the computer setup with the `parameter_changes` (`deposit.size.surface_amount`, -1), and the computer setup with the `parameter_changes` (`deposit.size.depth_factor`, 0)
- Action: each build is made; match setup is evaluated for each of the two setups
- Expected: build_failures_with_surface_amount_0 = 0; computed W1.py
- Expected: build_failures_with_surface_amount_minus_1 = 1; computed W1.py
- Expected: build_failures_with_surface_amount_1 = 0; computed W1.py
- Expected: build_failures_with_depth_factor_0 = 0; computed W1.py
- Expected: build_failures_with_depth_factor_minus_1 = 1; computed W1.py
- Expected: build_failures_with_depth_factor_1 = 0; computed W1.py
- Expected: started_with_surface_amount_minus_1 = 0; computed W1.py
- Expected: started_with_depth_factor_0 = 1; computed W1.py

### Case 22: the terrain elevation of a cell without a ground cube, with other limits of the levels

- Rules: W-TERRAIN.009
- Start: the terrain match with the column probe, in a terrain build whose parameter file holds `terrain.level.min` −3 and `terrain.level.max` 5. The column probe sets the cell (0, 0) to open space at every level
- Action: match setup is evaluated. The test reads the terrain elevation of the cells (0, 0) and (1, 0)
- Expected: elevation_0_0 = -4 levels; computed W1.py
- Expected: elevation_1_0 = 0 levels; computed W1.py

### Case 23: cubes that the terrain does not hold

- Rules: W-TERRAIN.019
- Start: the terrain match with the operation probe. The operation probe, in this order: removes the cube of the cell (3, 0) at 0; removes the cube of the cell (0, 0) at −8; adds soil to the cube of the cell (0, 0) at +8; adds soil to the cube of the cell (0, 2) at +1; gives the cube of the cell (0, 2) at 0 the record of the stone 5 and the metal 5; gives the cube of the cell (1, 0) at −8 the record of the stone 5 and the metal 5; moves the cube of the cell (1, 0) at 0 to the cube of the cell (−1, 0) at +1; moves the cube of the cell (2, 0) at −8 to the cube of the cell (2, 0) at +1
- Action: 1 tick is computed. The test reads the cells (0, 0), (0, 1), (1, 0) and (2, 0), and counts the cubes of the map
- Expected: soil_cubes = 48 cubes; computed W1.py
- Expected: open_cubes = 42 cubes; computed W1.py
- Expected: material_0_0_at_0 = 0; computed W1.py
- Expected: material_0_0_at_1 = 4; computed W1.py
- Expected: material_0_0_at_minus_7 = 0; computed W1.py
- Expected: material_0_0_at_7 = 4; computed W1.py
- Expected: material_0_1_at_1 = 4; computed W1.py
- Expected: material_1_0_at_0 = 0; computed W1.py
- Expected: material_2_0_at_0 = 0; computed W1.py
- Expected: material_2_0_at_1 = 4; computed W1.py
- Expected: material_2_0_at_minus_7 = 0; computed W1.py
- Expected: rubble_entries_0_0 = 0; computed W1.py
- Expected: rubble_entries_0_1 = 0; computed W1.py
- Expected: rubble_entries_1_0 = 0; computed W1.py

### Case 24: entries of `terrain.rubble` at the level of an open cube, and covered rubble cubes

- Rules: W-TERRAIN.010, W-TERRAIN.013, W-TERRAIN.014
- Start: the terrain match with the column probe and the operation probe. The column probe gives the cube of the cell (0, 0) at 0 the record of the stone 2 and the metal 7, the cube of the cell (1, 0) at 0 the record of the stone 8 and the metal 2, and the cube of the cell (1, 1) at 0 the record of the stone 4 and the metal 4. It also gives `terrain.rubble` of three cells an entry at +1, the level of an open cube: the cell (0, 0) the stone 5 and the metal 1, the cell (2, 0) the stone 6 and the metal 0, and the cell (2, 1) the stone 3 and the metal 3. The operation probe, in this order: adds soil to the cube of the cell (0, 0) at +1; moves the cube of the cell (1, 0) at 0 to the cube of the cell (2, 0) at +1; moves the cube of the cell (0, 1) at 0 to the cube of the cell (2, 1) at +1; moves the cube of the cell (0, 1) at −1 to the cube of the cell (1, 1) at +1
- Action: 1 tick is computed
- Expected: rubble_entries_0_0 = 1; computed W1.py
- Expected: rubble_stone_0_0_at_0 = 2 stone; computed W1.py
- Expected: rubble_metal_0_0_at_0 = 7 metal; computed W1.py
- Expected: material_0_0_at_1 = 0; computed W1.py
- Expected: rubble_entries_1_0 = 0; computed W1.py
- Expected: rubble_entries_2_0 = 1; computed W1.py
- Expected: rubble_stone_2_0_at_1 = 8 stone; computed W1.py
- Expected: rubble_metal_2_0_at_1 = 2 metal; computed W1.py
- Expected: rubble_entries_2_1 = 0; computed W1.py
- Expected: material_2_1_at_1 = 0; computed W1.py
- Expected: rubble_entries_1_1 = 1; computed W1.py
- Expected: rubble_stone_1_1_at_0 = 4 stone; computed W1.py
- Expected: rubble_metal_1_1_at_0 = 4 metal; computed W1.py
- Expected: material_1_1_at_1 = 0; computed W1.py

### Case 25: a move that changes the terrain elevation of one of its two cells

- Rules: W-TERRAIN.014, W-TERRAIN.016
- Start: the terrain match with the column probe and the operation probe. The column probe sets the cell (0, 0) to the surface condition mud and the timber 2; the cell (1, 0) to open space at −3, the surface condition farmland and the timber 1.5; the cell (2, 0) to the surface condition farmland and the timber 3; and the cell (2, 1) to the surface condition mud and the timber 4. The operation probe, in this order: moves the cube of the cell (0, 0) at 0 to the cube of the cell (1, 0) at −3, below the surface cube of that cell; moves the cube of the cell (2, 0) at −5, below the surface cube of that cell, to the cube of the cell (2, 1) at +1
- Action: 1 tick is computed
- Expected: elevation_0_0 = -1 levels; computed W1.py
- Expected: condition_0_0 = 0; computed W1.py
- Expected: timber_0_0 = 0 timber; computed W1.py
- Expected: elevation_1_0 = 0 levels; computed W1.py
- Expected: condition_1_0 = 1; computed W1.py
- Expected: timber_1_0 = 1.5 timber; computed W1.py
- Expected: material_1_0_at_minus_3 = 0; computed W1.py
- Expected: elevation_2_0 = 0 levels; computed W1.py
- Expected: condition_2_0 = 1; computed W1.py
- Expected: timber_2_0 = 3 timber; computed W1.py
- Expected: material_2_0_at_minus_5 = 4; computed W1.py
- Expected: elevation_2_1 = 1 levels; computed W1.py
- Expected: condition_2_1 = 0; computed W1.py
- Expected: timber_2_1 = 0 timber; computed W1.py

## 10. Questions for the owner

- Q-W1-001 (written for the recommended option)
- Q-W1-002 (written for the recommended option)
- Q-W1-003 (written for the recommended option)
- Q-W1-004 (written for the recommended option)
- Q-W1-005 (written for the recommended option)

## 11. Choices of the specification

| Choice | Rule | Why a player cannot see or use the difference |
|---|---|---|
| A cell that match setup creates is a column of soil from the lowest level to level 0 with open space above, fertility 1, no timber, the surface condition ordinary and no rubble cube | W-TERRAIN.006 | In every match the rules of `W7-map-generation.md` follow W-TERRAIN.005 in act (h) of F-SETUP.002 and set the cells to the generated map; a player sees only the generated map. The start is the flat ground of the nominal ground surface on fresh land (§3.1, §8.2), which the tests of other rule files can use in a build without map generation |
| The terrain elevation, the surface cube and the depth of a level are computed each time a rule reads them and are not stored | W-TERRAIN.003, W-TERRAIN.009 | A stored value would hold the same number as the computed one, since both follow from `terrain.material` or from the level alone |
| The materials of a cell are one list with one entry for each level, and the records of its rubble cubes are one ordered map keyed by the level | W-TERRAIN.007, W-TERRAIN.010 | The form in which a value is held changes no number that a rule reads |
| A removal of an open cube, an addition of soil to a ground cube, a move from an open cube or to a ground cube, and a record given to an open cube change no state value | W-TERRAIN.011, W-TERRAIN.012, W-TERRAIN.013, W-TERRAIN.014 | The rules of other rule files apply an operation to a cube that the state of the cell names: digging and mining remove a ground cube, a pile site adds soil to an open cube, a slide and a collapse move a ground cube into an open one, and §6.3 gives a record to the cube at the surface of a cell. The rule only keeps a program equal to another when a rule names another cube |
| A removal, an addition of soil, a move or a record for a cell outside the map or for a level outside the levels changes no state value | W-TERRAIN.019 | The rules of other rule files apply an operation to a cube of a cell of the map, which the state of that cell names. The rule only keeps a program equal to another when a rule names a cell or a level that the terrain does not hold. What lies beyond the edge of the map for a rule that reads the neighbour of a cell is stated by the file of that rule |
| An entry of `terrain.rubble` whose key is the level of an open cube makes no cube a rubble cube, and an addition of soil to that cube or a move into it removes the entry before the cube becomes a ground cube | W-TERRAIN.010, W-TERRAIN.013, W-TERRAIN.014 | No rule of a match makes such an entry: a record given to an open cube is not kept (W-TERRAIN.011), and a removal and a move take the entry away with the material of the cube (W-TERRAIN.012, W-TERRAIN.014). Such an entry exists only in a state that a probe of a test or a restored byte sequence (N-FFI.009) sets, and the rule keeps two programs equal there |
| A number of a record below 0 is replaced by 0 | W-TERRAIN.011 | A record holds the stone and the metal of a structure, which are never below 0 |
| The deposit size is formed exactly from the decimal texts of its two parameters and then rounded down | W-TERRAIN.017 | With the values of `params.toml`, 10 cubes and the ratio 2, the exact product is a whole number at every level, so neither the rounding nor the form of the factor changes a deposit. Another value comes only from a changed set, which only a match without a human player holds (F-PARAM.008) |
| The terrain stores a deposit as its cubes, and no count of a deposit | W-TERRAIN.017 | A player sees and mines the cubes; the count of cubes of a deposit is the count that `W7-map-generation.md` places |
| The build stops for level parameters that are no whole numbers or that leave out level 0, and for deposit parameters below 0 | W-TERRAIN.002, W-TERRAIN.018 | A failed build never reaches a player. The level parameters have the status `decided` and cannot be changed for a match (F-PARAM.005) |
| A removal, an addition of soil and a move set the timber stock and the surface condition after they have changed the material | W-TERRAIN.016 | The removal, the addition or the move is one part of one rule; no other rule is evaluated between the two changes |

## 12. Change history

- Version 1, 2026-12-10: first version, task `PP3-01a`.
- Version 2, 2026-12-10: corrected after the review `docs/tasks/PP3-01b-review.md`, task `PP3-01d`: two rows of the coverage table; the limits for other rule files removed from W-TERRAIN.004 and W-TERRAIN.005, and the rule with the number 015, which stated such a limit for `terrain.material`, deleted; W-TERRAIN.019 for cells outside the map and levels outside the levels; W-TERRAIN.010, W-TERRAIN.012, W-TERRAIN.013 and W-TERRAIN.014 for entries of `terrain.rubble` at the level of an open cube and for covered rubble cubes (`Q-W1-005`); the step of W-TERRAIN.011; cases 11, 16, 19 and 20 changed and cases 22 to 25 added; status "reviewed".
