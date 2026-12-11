# V2 Terrain and water drawing

## 1. Header

- Systems: `V-TERRAIN`
- GDD sections: §3.2, §18.4, §18.6
- Needs: F1-numbers-time-jobs.md, F2-state-snapshots.md, F3-parameters-match-setup.md, N1-protocol-server-bridge.md, W1-terrain.md
- Status: draft
- Version: 1

## 2. Function

Godot draws the ground of the map as a smoothed surface built from the cubes that the player knows, so that slopes, pits, piles and tunnels read as shapes and not as blocks. The grey of the ground tells its level, dark at the lowest level and light at the highest, and a pattern on it tells its material and its state: soil, stone, metal ore, time crystal, rubble, farmland, depleted farmland, mud, and ground dug out under the surface. Water is drawn clear, so that the ground shows through it; its shine and a pattern that moves in the direction of its flow show where water stands and where it runs, and ground under water shows the water pattern, so that a flooded tunnel is plain to see. Ground that the player has never seen is a plain dark fill that shows no shape. Tunnels are drawn taller than their cubes, so that the figures that pass through them fit.

## 3. Coverage of the GDD

| GDD section | Sentence | Stated by |
|---|---|---|
| §3.2 | The simulation divides the world into cells: square columns of | Other file: `W1-terrain.md` states the cells and their levels, W-TERRAIN.005 and W-TERRAIN.007; V-TERRAIN.001 draws each cell as a square one cell width wide |
| §3.2 | A cube is the volume of one cell at one | Other file: `W1-terrain.md` states the cube, W-TERRAIN.007 |
| §3.2 | A level is not as tall as a cell is | V-TERRAIN.001, V-TERRAIN.002 |
| §3.2 | A level is about 1.4 m tall, the height of | Explanation: gives sizes in metres as an example; no rule reads a metre |
| §3.2 | A slope of 1 level per cell, which piles and | Explanation: a consequence of V-TERRAIN.002, V-TERRAIN.006 and V-TERRAIN.008 for the angle of a drawn slope; case 6 checks the angle |
| §3.2 | The simulation counts whole cells and whole levels; the ratio | V-TERRAIN.002, V-TERRAIN.003 |
| §3.2 | The map's width and height in cells are set independently, | Other file: `W1-terrain.md` states the width and the height of the map, W-TERRAIN.004 |
| §3.2 | A unit crosses a map at 2 cells/s (§10.5), so | Other file: `U2-movement.md` states the time that a unit needs to cross a map |
| §3.2 | The smallest map is 128 cells on each side (provisional). | Other file: `F3-parameters-match-setup.md` states the smallest side of a map, F-SETUP.005 |
| §3.2 | The largest map is 512 cells on each side | Other file: `F3-parameters-match-setup.md` states the largest side of a map, F-SETUP.005 |
| §3.2 | The map generator offers two kinds of map. | Other file: `F3-parameters-match-setup.md` states the kind of map as a setup value, F-SETUP.001 |
| §3.2 | On a symmetric map, every player's share of the map | Other file: `W7-map-generation.md` states the symmetric map |
| §3.2 | On a balanced map, the shares differ in shape, but | Other file: `W7-map-generation.md` states the balanced map |
| §3.2 | A player's share is the cells closer to its entry | Other file: `W7-map-generation.md` states the share of a player |
| §3.2 | The generator places the stone that sets the population target | Other file: `W7-map-generation.md` states where the generator places stone |
| §3.2 | Every generated map has a number. | Other file: `F3-parameters-match-setup.md` states the map number, F-SETUP.001 |
| §3.2 | The players see it and can enter it at | Other file: `F3-parameters-match-setup.md` states the map number as a setup value, F-SETUP.001 |
| §3.2 | The generator makes the same map again from that | Other file: `F3-parameters-match-setup.md` states the setup values from which the map is made, F-SETUP.010 |
| §3.2 | Each cell holds, for each level: | Other file: `W1-terrain.md` states the cubes of a cell, W-TERRAIN.007 |
| §3.2 | Material: soil, stone, metal ore, time crystal, or open space | Other file: `W1-terrain.md` states the five materials, W-TERRAIN.008 |
| §3.2 | For a cube that is rubble: the stone and | Other file: `W1-terrain.md` states the record of a rubble cube, W-TERRAIN.010 |
| §3.2 | Water: full or dry (§7.1). | Other file: `W2-water.md` states the water of a cube |
| §3.2 | Occupancy by a building, wall, or tunnel. | Other file: `S1-buildings.md` states the occupancy of a cube |
| §3.2 | Each player's map state: black, fog, or visible (§10.6). | Other file: `U5-sight-fog.md` states the map state of each player |
| §3.2 | Each surface cell also holds its fertility (§8.2), timber stock | Other file: `W1-terrain.md` states the fertility, the timber stock and the surface condition of a cell, W-TERRAIN.006 and W-TERRAIN.016 |
| §3.2 | A surface cell full of water is a channel cell | Other file: `W3-channels.md` states the channel cell |
| §3.2 | Structural support is not stored either: it follows from the | Other file: `W6-structural-support.md` states that support is computed from the cubes of each column |
| §3.2 | Movement speed follows from slope (§10.5), mud, and water (§7.3), | Other file: `U2-movement.md` states the movement speed on a cell |
| §3.2 | Godot draws the terrain smoothed. | V-TERRAIN.004, V-TERRAIN.005, V-TERRAIN.006, V-TERRAIN.007, V-TERRAIN.008, V-TERRAIN.009, V-TERRAIN.018, V-TERRAIN.025, V-TERRAIN.026 |
| §3.2 | The simulation stays discrete and deterministic (§19.4). | Other file: `F1-numbers-time-jobs.md` states that the simulation holds whole numbers and fixed-point numbers only, F-FIX.001, and that two runs agree in every bit, F-TICK.031 |
| §18.4 | Ground is greyscale by elevation. | V-TERRAIN.010 |
| §18.4 | The ground's lightness states its elevation: darkest grey at | V-TERRAIN.010, V-TERRAIN.016, V-TERRAIN.017 |
| §18.4 | Neither end is pure black or white. | V-TERRAIN.011 |
| §18.4 | Hue is left to the unit symbols, so coloured | V-TERRAIN.023 |
| §18.4 | Water is crystal clear, like spring water over limestone | V-TERRAIN.012, V-TERRAIN.019, V-TERRAIN.020, V-TERRAIN.021 |
| §18.4 | Within that grey, terrain uses a stylized material system | V-TERRAIN.012, V-TERRAIN.013, V-TERRAIN.014, V-TERRAIN.016 |
| §18.4 | Soil. | V-TERRAIN.014 |
| §18.4 | Stone. | V-TERRAIN.014 |
| §18.4 | Metal ore. | V-TERRAIN.014 |
| §18.4 | Time crystal. | V-TERRAIN.014 |
| §18.4 | Excavated ground. | V-TERRAIN.015, V-TERRAIN.016 |
| §18.4 | Rubble: a surface cube of any material that records | V-TERRAIN.014 |
| §18.4 | Fertile farmland. | V-TERRAIN.014 |
| §18.4 | Depleted farmland. | V-TERRAIN.014 |
| §18.4 | Water. | V-TERRAIN.019, V-TERRAIN.020, V-TERRAIN.022 |
| §18.4 | Mud. | V-TERRAIN.014 |
| §18.4 | A player recognizes terrain changes without interface labels. | V-TERRAIN.009, V-TERRAIN.024 |
| §18.6 | Water flow direction is visible. | V-TERRAIN.021 |
| §18.6 | Each channel state has its own look: | V-TERRAIN.014, V-TERRAIN.019 |
| §18.6 | Filled with water. | V-TERRAIN.019, V-TERRAIN.020, V-TERRAIN.022 |
| §18.6 | Drained. | Question: Q-V2-004 |
| §18.6 | Muddy. | V-TERRAIN.014 |
| §18.6 | Recovered. | V-TERRAIN.014 |
| §18.6 | Flooding is clearly visible, in tunnels and underground buildings | V-TERRAIN.019, V-TERRAIN.022 |

## 4. State

This file stores no value.

## 5. Rules

### V-TERRAIN.001

Drawing coordinates are the coordinates of the three-dimensional scene in which Godot draws a match: the Godot axis Y points up, and one unit of length of Godot is one cell width. The cube of the cell with the column number c and the row number r (W-TERRAIN.005) at the level z occupies the box whose coordinate X runs from c to c plus 1, whose coordinate Z runs from r to r plus 1, and whose coordinate Y runs from the product of z minus 1 and the drawn level height (V-TERRAIN.002) to the product of z and the drawn level height. The same holds for the cubes of the shape grid that are no cubes of the map (V-TERRAIN.005). The centre of a cube is the centre of its box. The top of a ground cube at the level 0, the nominal ground surface, thus lies at the coordinate Y equal to 0.

Origin: GDD §3.2

### V-TERRAIN.002

The drawn level height is the Godot floating-point number with the smallest distance from the base value of param:terrain.level.height_fraction (F-PARAM.001), in cell widths. The scripts of the Godot project convert the column number, the row number and the level of a cube to Godot floating-point numbers only to form drawing coordinates (V-TERRAIN.001), and they apply the drawn level height only there. No rule of the simulation reads the drawn level height or a drawing coordinate.

Origin: GDD §3.2

### V-TERRAIN.003

The build of the library `crates/godot-bridge` (N-BRIDGE.001) reads the parameter file of the build (F-PARAM.001) and writes the file `godot/generated/terrain_parameters.gd` before Godot loads the project. The file holds one constant for each parameter that the section "Parameters" of this file lists, and no constant of another parameter: the name of the constant is the identifier of the parameter in capital letters, with each dot replaced by an underscore, and its value is the decimal text of the key `value` of the entry, which Godot reads as the floating-point number with the smallest distance from it. The scripts and shaders of this file read each of these parameters from this file and from no other place. A changed set of a setup (F-PARAM.005) changes no constant of the file, and the bridge hands no constant of it to the simulation.

Origin: GDD §3.2

### V-TERRAIN.004

While the match scene is shown, the game process keeps the drawn terrain, and the scripts of this file read the terrain of the match from the drawn terrain and from nothing else. The drawn terrain holds: (a) the map width and the map height; (b) for each cell of the map, the map state of its surface cell, one of black, fog and visible, and, for a surface cell that is not black, the terrain elevation of the cell, its surface condition, one of ordinary, farmland and mud, and its fertility; (c) for each cube of each cell of the map, its map state, one of black, fog and visible, and, for a cube that is not black, its material (W-TERRAIN.008), whether it is a rubble cube (W-TERRAIN.010), whether it is full of water and, for a cube full of water, its flow direction, one of: none, toward the higher column number, toward the lower column number, toward the higher row number, toward the lower row number, upward and downward. `N2-player-views.md` states the view entries from which the game process sets these values, in the frame (N-BRIDGE.005) in which a view arrives; a cell or a cube in fog holds the values that the player saw last.

Origin: GDD §3.2

### V-TERRAIN.005

The shape grid is the set of cubes whose column number is from 0 minus 1 to the map width, whose row number is from 0 minus 1 to the map height, and whose level is from param:terrain.level.min minus 1 to param:terrain.level.max plus 1. Each cube of the shape grid is solid or open, by the first of these that holds. (a) A cube of a cell outside the map (W-TERRAIN.019) is open. (b) A cube at the level param:terrain.level.max plus 1 is open. (c) A cube at the level param:terrain.level.min minus 1 is solid. (d) A cube whose map state is fog or visible is solid if its material is soil, stone, metal ore or time crystal, and open if its material is open space. (e) A black cube of a cell whose surface cell is black is solid if its level is at most 0, and open otherwise. (f) A black cube of a cell whose surface cell is not black is solid if its level is at most the terrain elevation that the drawn terrain holds for the cell, and open otherwise.

Origin: GDD §3.2
Question: Q-V2-001
Question: Q-V2-006

### V-TERRAIN.006

A group is a set of eight cubes of the shape grid: the cubes whose column number is c or c plus 1, whose row number is r or r plus 1 and whose level is z or z plus 1, for whole numbers c, r and z, which name the group. An edge of a group joins the centres (V-TERRAIN.001) of two of its cubes that differ in exactly one of column number, row number and level, so a group has twelve edges. A crossing edge joins the centre of a solid cube to the centre of an open cube (V-TERRAIN.005). A group with at least one crossing edge has one vertex. Its coordinate X is the sum of the coordinates X of the midpoints of the crossing edges of the group, divided by their count, and its coordinates Y and Z are formed in the same way; V-TERRAIN.007 then moves some vertices. The scripts compute the vertex in Godot floating-point numbers. A group without a crossing edge has no vertex.

Origin: GDD §3.2
Question: Q-V2-001

### V-TERRAIN.007

An underground run is a set of open cubes of one cell of the map at consecutive levels, each of them underground (V-TERRAIN.014), whose lowest cube has a solid cube directly below it and whose highest cube has a solid cube directly above it; its height is the count G of its cubes, and its ceiling pair is its highest cube together with the solid cube directly above it. The drawn height of the run is param:opening.draw.height_base plus param:opening.draw.height_per_level multiplied by G, in levels. If the drawn height is above G, the vertex of every group that holds both cubes of the ceiling pair is moved up along the axis Y by the drawn height minus G, multiplied by the drawn level height (V-TERRAIN.002). A vertex whose group holds the ceiling pairs of several runs is moved by the largest of these distances, and a vertex whose group holds no such ceiling pair is not moved.

Origin: GDD §18.2
Question: Q-V2-007

### V-TERRAIN.008

The drawn ground has one quad for each two cubes of the shape grid that differ by 1 in exactly one of column number, row number and level and agree in the other two, of which one is solid and the other open, and for which each of the four groups that hold both cubes lies wholly in the shape grid. The solid cube is the ground cube of the quad, the open cube is the open cube of the quad, and the one of column number, row number and level in which the two differ is the axis of the quad. The quad joins the vertices (V-TERRAIN.006, V-TERRAIN.007) of these four groups in the order in which the groups follow each other around the edge that joins the two centres. It is drawn as the two triangles that its shorter diagonal makes; of two diagonals of equal length, the diagonal that ends at the vertex of the group with the smallest c, then the smallest r, then the smallest z. The front face of each triangle is its side toward the open cube, and Godot draws the front face only. The drawn ground has no other face.

Origin: GDD §3.2
Question: Q-V2-001

### V-TERRAIN.009

The drawn ground and the water faces (V-TERRAIN.019) are divided into chunks. The cells of the chunk (i, j) are the cells of the map whose column number divided by param:terrain.chunk.side and rounded down is i and whose row number divided by param:terrain.chunk.side and rounded down is j. The chunk holds each quad whose ground cube has the column number and the row number of one of its cells, and each water face of a cube of one of its cells. When a value of the drawn terrain (V-TERRAIN.004) of a cell or of one of its cubes changes in a frame, the game process builds again every chunk that has a cell whose column number differs from that of the changed cell by at most 1 and whose row number differs from that of the changed cell by at most 1.

Origin: GDD §3.2
Question: Q-V2-001

### V-TERRAIN.010

A grey is a ratio from 0, black, to 1, white. The colour of the grey g has the red, the green and the blue g in the colour space sRGB, and a pixel of the picture that shows it holds in each of its three colour channels g multiplied by the largest value of the channel, rounded to the nearest whole number. The level grey of the level z is param:terrain.grey.lowest_fraction plus the product of param:terrain.grey.step_fraction and the difference z minus param:terrain.level.min. The level of a quad is the level of its ground cube.

Origin: GDD §18.4
Question: Q-V2-002

### V-TERRAIN.011

The build of the library `crates/godot-bridge` (V-TERRAIN.003) fails and produces no program if one of these holds. (a) The sum of the level grey (V-TERRAIN.010) of the level param:terrain.level.max and param:terrain.pattern.amplitude_fraction is at least 1. (b) param:terrain.black.grey_fraction is below 0. (c) param:terrain.black.grey_fraction is at least the product of param:terrain.light.shade_factor and the difference param:terrain.grey.lowest_fraction minus param:terrain.pattern.amplitude_fraction. (d) The value of the decimal text of param:terrain.chunk.side is no whole number, or is below 1. (e) param:terrain.level.height_fraction is at most 0. (f) param:terrain.light.shade_factor is above 1. (g) param:terrain.water.opacity_fraction or param:terrain.water.overlay_fraction is below 0 or above 1.

Origin: GDD §3.2, §18.4
Question: Q-V2-002
Question: Q-V2-005
Question: Q-V2-006

### V-TERRAIN.012

Each of ten states of the ground and the water has one pattern: an image file in the folder `godot/terrain/patterns/` of the Godot project. The files are `soil.png` for soil, `stone.png` for stone, `metal_ore.png` for metal ore, `time_crystal.png` for time crystal, `excavated_ground.png` for excavated ground, `rubble.png` for rubble, `fertile_farmland.png` for fertile farmland, `depleted_farmland.png` for depleted farmland, `water.png` for water and `mud.png` for mud. In each pixel of a pattern the red, the green and the blue are equal. The pattern value of a pixel is its red divided by the largest value of its colour channel, a ratio from 0 to 1. Every pixel of `excavated_ground.png` has the pattern value 0 or 1.

Origin: GDD §18.4

### V-TERRAIN.013

The pattern coordinates of a point of a quad or of a water face are two ratios u and v, each from 0 to 1, formed from the drawing coordinates X, Y and Z of the point by the axis of the face: for the axis of the level, u from X and v from Z; for the axis of the column number, u from Z and v from Y; for the axis of the row number, u from X and v from Y. Each is the coordinate minus the largest whole number that is not above it. The axis of a water face is the one of column number, row number and level in which its cube and the neighbour toward which it faces (V-TERRAIN.019) differ. The pattern value of a pattern at a point is read at the pattern coordinates of the point, where u counts along the width of the image from its left edge and v along its height from its top edge, with linear filtering between pixels and with repetition across the edges of the image, so that a pattern covers one cell width in each direction and repeats.

Origin: GDD §18.4

### V-TERRAIN.014

The drawn elevation of a cell of the map is the terrain elevation that the drawn terrain holds for it if its surface cell is not black, and 0 if its surface cell is black; the drawn elevation of a cell outside the map is param:terrain.level.min minus 1. An open cube of the shape grid is in the open air if its level is above the drawn elevation of its cell, and underground otherwise. Each quad has one pattern, by the first of these that holds. (a) The quad has the dark fill (V-TERRAIN.018): it has no pattern. (b) The surface cell of the cell of the ground cube is not black, the level of the ground cube is the drawn elevation of that cell, the open cube of the quad is in the open air, and the surface condition of that cell is farmland: the pattern of fertile farmland if the fertility of the cell is at least 1, and the pattern of depleted farmland if it is below 1. (c) The same holds as in (b), with the surface condition mud in place of farmland: the pattern of mud. (d) The ground cube is a rubble cube: the pattern of rubble. (e) Otherwise the pattern of the material of the ground cube: soil, stone, metal ore or time crystal.

Origin: GDD §18.4
Question: Q-V2-003
Question: Q-V2-004

### V-TERRAIN.015

A quad whose open cube is underground (V-TERRAIN.014) carries the excavated mark, and no other quad carries it.

Origin: GDD §18.4
Question: Q-V2-003

### V-TERRAIN.016

The ground grey of a point of a quad that has no dark fill (V-TERRAIN.018) is formed in this order. (a) p is the pattern value of the pattern of the quad (V-TERRAIN.014) at the point (V-TERRAIN.013); if the quad carries the excavated mark (V-TERRAIN.015) and the pattern value of the pattern of excavated ground at the point is 1, p is 0 instead. (b) The base grey is the level grey of the level of the quad (V-TERRAIN.010), plus param:terrain.pattern.amplitude_fraction multiplied by p, minus param:terrain.pattern.amplitude_fraction multiplied by the difference 1 minus p. (c) The ground grey is the base grey multiplied by the light factor (V-TERRAIN.017) of the triangle that holds the point. The scripts and shaders compute it in Godot floating-point numbers. The point is drawn with the colour of its ground grey (V-TERRAIN.010) if its open cube is not full of water; V-TERRAIN.022 holds otherwise.

Origin: GDD §18.4
Question: Q-V2-002
Question: Q-V2-003

### V-TERRAIN.017

The direction toward the sun is the vector of length 1 whose angle above the plane of the axes X and Z is param:terrain.sun.elevation_angle, and whose part in that plane makes the angle param:terrain.sun.azimuth_angle with the axis X, measured from the axis X toward the axis Z. The normal of a triangle of the drawn ground or of a water face is the vector of length 1 perpendicular to it that points from its back face to its front face. The light factor of a triangle or of a water face is 1 if the angle between its normal and the direction toward the sun, in degrees, rounded to the nearest whole number and of two nearest to the higher, is at most param:terrain.light.band_angle, and param:terrain.light.shade_factor otherwise.

Origin: GDD §18.4
Question: Q-V2-002

### V-TERRAIN.018

A quad has the dark fill if its ground cube is black, or if its ground cube lies at the level param:terrain.level.min minus 1. Each point of a quad with the dark fill is drawn with the colour of the grey param:terrain.black.grey_fraction (V-TERRAIN.010); no pattern, no light factor and no water changes it.

Origin: GDD §18.5
Question: Q-V2-006

### V-TERRAIN.019

A cube of the map that the drawn terrain holds as full of water has one water face toward each of its six neighbours in the shape grid that is open (V-TERRAIN.005) and is not full of water: the square side of its box (V-TERRAIN.001) that it shares with that neighbour, with its front face toward the neighbour; Godot draws the front face of a water face only. A cube full of water has no water face toward a solid cube and none toward a cube full of water, a cube of a cell outside the map counts as open and not full of water, and no other cube has a water face.

Origin: GDD §18.4
Question: Q-V2-005

### V-TERRAIN.020

The water grey at a point of a water face, or of a quad whose open cube is full of water, is the pattern value of the pattern of water at the flowing pattern coordinates of the point (V-TERRAIN.021), multiplied by the light factor (V-TERRAIN.017) of the water face or of the triangle that holds the point. A point of a water face is drawn with the colour of the grey: its water grey multiplied by param:terrain.water.opacity_fraction, plus the grey behind it multiplied by the difference 1 minus param:terrain.water.opacity_fraction, where the grey behind it is the grey with which the picture shows the nearest point behind the water face along the line of sight.

Origin: GDD §18.4
Question: Q-V2-005

### V-TERRAIN.021

The flowing pattern coordinates of a point of a water face, or of a quad whose open cube is full of water, are the pattern coordinates (V-TERRAIN.013) of the point P minus D, for the axis of its face. D is the vector of the flow direction of the cube full of water, the cube of the water face or the open cube of the quad, multiplied by the flow distance; the vector of a flow direction is, in the coordinates X, Y and Z, (1, 0, 0) toward the higher column number, (0 minus 1, 0, 0) toward the lower column number, (0, 0, 1) toward the higher row number, (0, 0, 0 minus 1) toward the lower row number, (0, 1, 0) upward, (0, 0 minus 1, 0) downward, and (0, 0, 0) for none. The flow distance is param:terrain.water.flow_speed multiplied by the time in seconds since the match scene was first shown: the reading of the clock of N-BRIDGE.006 in the present frame minus its reading in the frame in which the match scene was first shown, a count of nanoseconds, divided by one thousand million.

Origin: GDD §18.6
Question: Q-V2-005

### V-TERRAIN.022

A point of a quad that has no dark fill (V-TERRAIN.018) and whose open cube is full of water is drawn with the colour of the grey: its ground grey (V-TERRAIN.016) multiplied by the difference 1 minus param:terrain.water.overlay_fraction, plus its water grey (V-TERRAIN.020) multiplied by param:terrain.water.overlay_fraction. This holds for an open cube in the open air and for an underground open cube alike, in a tunnel, a chamber or the space of an underground building.

Origin: GDD §18.6
Question: Q-V2-005

### V-TERRAIN.023

Every colour that the scripts and shaders of this file draw has equal red, green and blue: the drawn ground, the dark fill and the water carry no hue.

Origin: GDD §18.4

### V-TERRAIN.024

The scripts and shaders of this file draw no text and no symbol: the drawn ground and the water faces show each state of the terrain by their shape, their grey and their pattern alone.

Origin: GDD §18.4

### V-TERRAIN.025

The game process keeps these values outside the library `crates/sim`, and no other value of this file: the drawn terrain (V-TERRAIN.004), the chunks as they were built (V-TERRAIN.009), and the reading of the clock in the frame in which the match scene was first shown (V-TERRAIN.021). None of these values is a state value: no section "State" lists it, the state registry (F-STATE.002) has no entry for it, no snapshot holds it, no rule of the simulation reads it, and a rewind changes the drawn terrain only through the views that follow the rewind.

Origin: GDD §3.2

### V-TERRAIN.026

The game process builds a chunk (V-TERRAIN.009) on a thread other than the thread on which Godot draws. While a build of a chunk runs, Godot draws the chunk as it was built before, and the new build replaces it in the first frame (N-BRIDGE.005) after the build is complete.

Origin: GDD §3.2
Question: Q-V2-001

## 6. Parameters

- param:terrain.level.height_fraction
- param:terrain.level.min
- param:terrain.level.max
- param:terrain.chunk.side
- param:terrain.grey.lowest_fraction
- param:terrain.grey.step_fraction
- param:terrain.pattern.amplitude_fraction
- param:terrain.black.grey_fraction
- param:terrain.sun.elevation_angle
- param:terrain.sun.azimuth_angle
- param:terrain.light.band_angle
- param:terrain.light.shade_factor
- param:terrain.water.opacity_fraction
- param:terrain.water.overlay_fraction
- param:terrain.water.flow_speed
- param:opening.draw.height_base
- param:opening.draw.height_per_level

## 7. Commands and events

This file has no command and no event.

## 8. Interactions

This file has no interaction.

## 9. Tests

A probe and a test parameter file are those that section 9 of `F1-numbers-time-jobs.md` defines. A test build of this file is a build of the Godot project and of the bridge with the parameter file `spec/params.toml`, unless the case names a test parameter file; the build writes the file of V-TERRAIN.003 from it.

**Terrain cases.** Every case except case 4 runs in Godot, in a scene of the test that holds the scripts and shaders of this file and no node `MatchBridge`. A case that reads no pixel runs Godot without a window. A case that reads a pixel draws its picture as the tool `tools/picture/render.sh` draws a scene (`docs/measurements/PP0-06.md`): under a virtual screen, with the renderer `gl_compatibility`, because Godot without a window draws no picture. The probe terrain stands in for the drawn terrain (V-TERRAIN.004): the test sets its values directly, and no view sets them. The tests in code are written when the Godot project exists. Case 4 starts the local match of the bridge cases of `N1-protocol-server-bridge.md` and needs the view entries of `N2-player-views.md`; its test in code is written when that file exists. Whether the ten patterns are clearly distinguishable, and whether the owner accepts the look of the ground and of the water, is no case of this file: the owner judges it in the art test of gap `GP-01` (`PLAN.md` Part 1.2).

**The base probe terrain** of a map of w by h cells has the map width w and the map height h; every surface cell and every cube is visible; each cell holds the values that W-TERRAIN.006 gives a new cell: soil at every level from param:terrain.level.min to 0 and open space above 0, no rubble cube, the terrain elevation 0, the surface condition ordinary and the fertility 1; no cube is full of water. A case states its probe terrain as the base probe terrain and the cubes and cells that differ from it. "The cube (c, r, z) dug" means that the material of the cube is open space and that the terrain elevation of the cell is the level of its highest ground cube (W-TERRAIN.009). A black cube or a black surface cell holds no other value.

**Probe patterns.** In a test build each pattern of V-TERRAIN.012 is replaced by a probe pattern: an image of one pixel in a format of one floating-point channel, whose pattern value is the value that the case states for that pattern; where the case states none, the value is 0.5, and 0 for the pattern of excavated ground.

**The test clock.** In a test build the clock of N-BRIDGE.006 is a probe clock that the test sets. The match scene is first shown at the reading 0.

**What a test reads.** The test reads the drawn ground after every chunk is built: each quad with its ground cube, its open cube, its four vertices, its pattern, its excavated mark and whether it has the dark fill, and each water face. A group is named by its c, r and z (V-TERRAIN.006): vertex_x_of_group_1_1_0 is the coordinate X of the vertex of the group (1, 1, 0), and minus_1 in a name stands for 0 minus 1. A pattern is named by a number: 0 no pattern (the dark fill), 1 soil, 2 stone, 3 metal ore, 4 time crystal, 5 rubble, 6 fertile farmland, 7 depleted farmland, 8 mud. A material is named by the number of section 9 of `W1-terrain.md`: soil 0, stone 1, metal ore 2, time crystal 3, open space 4. A mark is 1 if the quad carries it and 0 otherwise. The top quad of the cell (c, r) is the quad whose ground cube is the cube of that cell at its drawn elevation (V-TERRAIN.014) and whose open cube is the cube directly above it; the ceiling quad and the floor quad of an open cube are the quads whose open cube it is and whose ground cube lies directly above it or directly below it. A count of quads counts each quad once.

**Tolerances.** The scripts and shaders compute in floating-point numbers, and the expected numbers are exact. A coordinate, a ratio or a grey that a test reads from the program passes if it differs from the expected number by at most 1/1000. A grey that a test reads from a pixel of the picture is the value of the red channel divided by its largest value, and passes if it differs from the expected number by at most one step of the channel. A count, a pattern number, a mark, a material number and the result of a build pass only if they equal the expected number.

**Pictures.** A case that reads a pixel draws the probe terrain with a camera of the test that looks straight down along the axis Y with an orthographic projection, onto a picture of 300 by 300 pixels that shows the square of the cells (0, 0) to (2, 2), with nothing else in the scene.

### Case 1: the drawn level height

- Rules: V-TERRAIN.002
- Start: a test build
- Action: a script of the test reads the drawn level height
- Expected: drawn_level_height = 0.618 cell widths; computed V2.py
- Expected: level_height_of_the_gdd = 0.618 cell widths; GDD §3.2

### Case 2: the box of a cube

- Rules: V-TERRAIN.001, V-TERRAIN.002
- Start: the base probe terrain of 4 by 4 cells
- Action: a script of the test forms the box of the cube (2, 1, -3) and the coordinate Y of the top of the cube (0, 0, 3)
- Expected: box_x_low = 2; computed V2.py
- Expected: box_x_high = 3; computed V2.py
- Expected: box_y_low = -2.472; computed V2.py
- Expected: box_y_high = -1.854; computed V2.py
- Expected: box_z_low = 1; computed V2.py
- Expected: box_z_high = 2; computed V2.py
- Expected: top_of_surface_cube_at_elevation_3 = 1.854; computed V2.py

### Case 3: the parameter file of the Godot project

- Rules: V-TERRAIN.003
- Start: a test build
- Action: the test reads `godot/generated/terrain_parameters.gd` and lists the files of `godot/`. generated_constants is the count of constants of the file; constants_of_entries_not_in_section_6 the count of its constants whose name is not formed from a parameter of section 6 of this file
- Expected: generated_constants = 17; computed V2.py
- Expected: constant_terrain_level_height_fraction = 0.618; computed V2.py
- Expected: parameter_files_named_params_toml_in_godot = 0; computed V2.py
- Expected: constants_of_entries_not_in_section_6 = 0; computed V2.py

### Case 4: the drawn terrain follows the views and is no state value

- Rules: V-TERRAIN.004, V-TERRAIN.025
- Start: the local match of the bridge cases of `N1-protocol-server-bridge.md` (section 9 of that file, N-BRIDGE.002), in which the cube (5, 5, 0) is visible to the player and holds soil; a probe of the simulation sets its material to open space in the tick 2
- Action: the server computes the ticks 1 to 3, and the bridge hands their views to the scripts in three frames. state_values_changed_by_drawing is the count of state values that differ after the tick 3 between this run and a run of the same match without the scripts of this file; snapshot_entries_of_drawn_terrain is the count of state entries (F-STATE.002) that hold a value of the drawn terrain
- Expected: drawn_material_of_cube_5_5_0 = 4; computed V2.py
- Expected: state_values_changed_by_drawing = 0; computed V2.py
- Expected: snapshot_entries_of_drawn_terrain = 0; computed V2.py

### Case 5: flat ground

- Rules: V-TERRAIN.005, V-TERRAIN.006, V-TERRAIN.008
- Start: the base probe terrain of 3 by 3 cells
- Action: the chunks are built. quads is the count of quads; quads_between_levels_0_and_1 the count of quads whose ground cube is at the level 0 and whose open cube is at the level 1
- Expected: vertex_x_of_group_1_1_0 = 2; computed V2.py
- Expected: vertex_y_of_group_1_1_0 = 0; computed V2.py
- Expected: vertex_z_of_group_1_1_0 = 2; computed V2.py
- Expected: vertex_x_of_group_minus_1_0_0 = 0.25; computed V2.py
- Expected: vertex_y_of_group_minus_1_0_0 = -0.1545; computed V2.py
- Expected: vertex_z_of_group_minus_1_0_0 = 1; computed V2.py
- Expected: quads = 105; computed V2.py
- Expected: quads_between_levels_0_and_1 = 9; computed V2.py

### Case 6: the slope of a ramp of one level per cell

- Rules: V-TERRAIN.006, V-TERRAIN.008
- Start: the base probe terrain of 6 by 3 cells, in which each cell of the column number c holds soil at every level from param:terrain.level.min to c minus 2 and open space above it, and has the terrain elevation c minus 2
- Action: the chunks are built. rise_per_cell is the coordinate Y of the vertex of the group (3, 1, 1) minus that of the group (2, 1, 0), divided by the coordinate X of the first minus that of the second; the slope angle is the arc tangent of rise_per_cell in degrees, rounded to the nearest multiple of 0.1 or of 0.01, of two nearest to the higher
- Expected: vertex_x_of_group_2_1_0 = 2.75; computed V2.py
- Expected: vertex_y_of_group_2_1_0 = 0.1545; computed V2.py
- Expected: vertex_x_of_group_3_1_1 = 3.75; computed V2.py
- Expected: vertex_y_of_group_3_1_1 = 0.7725; computed V2.py
- Expected: rise_per_cell = 0.618; computed V2.py
- Expected: slope_angle_rounded_to_tenths = 31.7 degrees; GDD §3.2
- Expected: slope_angle_rounded_to_hundredths = 31.72 degrees; computed V2.py

### Case 7: the front faces point to the open cube

- Rules: V-TERRAIN.008
- Start: the base probe terrain of 3 by 3 cells with the cube (1, 1, -1) dug
- Action: the chunks are built. quads_with_front_toward_open_cube is the count of quads whose two triangles each have a normal (V-TERRAIN.017) whose angle with the line from the centre of the ground cube to the centre of the open cube is below 90 degrees
- Expected: quads = 111; computed V2.py
- Expected: quads_with_front_toward_open_cube = 111; computed V2.py

### Case 8: the edge of the map and the level below the lowest level

- Rules: V-TERRAIN.005, V-TERRAIN.008, V-TERRAIN.018
- Start: the base probe terrain of 1 by 1 cell with the cube of the cell (0, 0) at the level param:terrain.level.min dug
- Action: the chunks are built. quads_with_ground_cube_below_lowest_level is the count of quads whose ground cube lies at the level param:terrain.level.min minus 1; quads_with_open_cube_outside_map the count of quads whose open cube is a cube of a cell outside the map
- Expected: quads = 31; computed V2.py
- Expected: quads_with_ground_cube_below_lowest_level = 1; computed V2.py
- Expected: quads_with_open_cube_outside_map = 28; computed V2.py
- Expected: pattern_of_quad_below_lowest_level = 0; computed V2.py

### Case 9: a cell that the player has never seen

- Rules: V-TERRAIN.005, V-TERRAIN.014, V-TERRAIN.018
- Start: the base probe terrain of 3 by 3 cells, in which the surface cell of the cell (1, 1) and each cube of that cell are black
- Action: the chunks are built. grey_of_top_quad_of_cell_1_1 is the grey of the centre of that quad; quads_with_ground_cube_in_cell_1_1 is the count of quads whose ground cube is a cube of the cell (1, 1)
- Expected: vertex_y_of_group_1_1_0 = 0; computed V2.py
- Expected: pattern_of_top_quad_of_cell_1_1 = 0; computed V2.py
- Expected: grey_of_top_quad_of_cell_1_1 = 0.04; computed V2.py
- Expected: quads_with_ground_cube_in_cell_1_1 = 1; computed V2.py

### Case 10: black cubes under a surface that the player has seen

- Rules: V-TERRAIN.005, V-TERRAIN.018
- Start: the base probe terrain of 3 by 3 cells, in which the cell (1, 1) holds soil also at the levels 1 and 2 and the cube (1, 1, -2) is dug, so that the cell has the terrain elevation 2; the cubes (1, 1, -1) and (1, 1, 1) are black, and the surface cell of the cell (1, 1) is visible; the probe pattern of soil has the value 1
- Action: the chunks are built. dark_quads is the count of quads that have the dark fill; grey_of_dark_quad the grey of the centre of such a quad; quads_of_open_cube_1_1_minus_2 the count of quads whose open cube is the cube (1, 1, -2)
- Expected: dark_quads = 5; computed V2.py
- Expected: grey_of_dark_quad = 0.04; computed V2.py
- Expected: quads_with_ground_cube_in_cell_1_1 = 11; computed V2.py
- Expected: quads_of_open_cube_1_1_minus_2 = 6; computed V2.py

### Case 11: the greys of the levels

- Rules: V-TERRAIN.010, V-TERRAIN.016
- Start: the base probe terrain of 3 by 3 cells; the probe pattern of soil has the value 0.5
- Action: a script of the test reads the level greys of the levels -7, 0 and 7; count_of_level_greys is the count of different level greys of the levels param:terrain.level.min to param:terrain.level.max. The test draws the picture and reads the pixel at the centre of the cell (1, 1)
- Expected: grey_of_level_minus_7 = 0.15; computed V2.py
- Expected: grey_of_level_0 = 0.5; computed V2.py
- Expected: grey_of_level_7 = 0.85; computed V2.py
- Expected: count_of_level_greys = 15; computed V2.py
- Expected: pixel_grey_of_top_quad_of_cell_1_1 = 0.5; computed V2.py

### Case 12: the build check of the lightest ground

- Rules: V-TERRAIN.011
- Start: three test parameter files with terrain.grey.lowest_fraction 0.2 and terrain.pattern.amplitude_fraction 0.1, 0.09 and 0.11
- Action: the library `crates/godot-bridge` is built with each; build_fails_with_amplitude_x is 1 if the build with the amplitude x fails and 0 otherwise
- Expected: build_fails_with_amplitude_0_1 = 1; computed V2.py
- Expected: build_fails_with_amplitude_0_09 = 0; computed V2.py
- Expected: build_fails_with_amplitude_0_11 = 1; computed V2.py

### Case 13: the build check of the dark fill against the darkest ground

- Rules: V-TERRAIN.011
- Start: three test parameter files with terrain.grey.lowest_fraction 0.15, terrain.pattern.amplitude_fraction 0.05, terrain.light.shade_factor 0.8, and terrain.black.grey_fraction 0.08, 0.079 and 0.081
- Action: the library `crates/godot-bridge` is built with each; build_fails_with_dark_fill_x is 1 if the build with the dark fill x fails and 0 otherwise
- Expected: build_fails_with_dark_fill_0_08 = 1; computed V2.py
- Expected: build_fails_with_dark_fill_0_079 = 0; computed V2.py
- Expected: build_fails_with_dark_fill_0_081 = 1; computed V2.py

### Case 14: the build check of a dark fill below 0

- Rules: V-TERRAIN.011
- Start: three test parameter files with terrain.black.grey_fraction 0, -0.01 and 0.01
- Action: as case 13
- Expected: build_fails_with_dark_fill_0 = 0; computed V2.py
- Expected: build_fails_with_dark_fill_minus_0_01 = 1; computed V2.py
- Expected: build_fails_with_dark_fill_0_01 = 0; computed V2.py

### Case 15: the pattern images

- Rules: V-TERRAIN.012, V-TERRAIN.023
- Start: a test build with the pattern images of the Godot project in place of the probe patterns
- Action: the test counts the files of `godot/terrain/patterns/` with the names of V-TERRAIN.012, the pixels of these files whose red, green and blue are not equal, and the pixels of `excavated_ground.png` whose pattern value is neither 0 nor 1
- Expected: pattern_files = 10; computed V2.py
- Expected: pixels_with_unequal_channels = 0; computed V2.py
- Expected: excavated_pixels_other_than_0_and_1 = 0; computed V2.py

### Case 16: the pattern coordinates

- Rules: V-TERRAIN.013
- Start: a test build
- Action: a script of the test forms the pattern coordinates of the point with X 2.25, Y -0.309 and Z 1.75, once for each of the three axes
- Expected: u_for_cubes_differing_in_level = 0.25; computed V2.py
- Expected: v_for_cubes_differing_in_level = 0.75; computed V2.py
- Expected: u_for_cubes_differing_in_column = 0.75; computed V2.py
- Expected: v_for_cubes_differing_in_column = 0.691; computed V2.py
- Expected: u_for_cubes_differing_in_row = 0.25; computed V2.py
- Expected: v_for_cubes_differing_in_row = 0.691; computed V2.py

### Case 17: the patterns of the materials

- Rules: V-TERRAIN.014
- Start: the base probe terrain of 4 by 1 cells, in which the cubes (0, 0, 0), (1, 0, 0), (2, 0, 0) and (3, 0, 0) hold soil, stone, metal ore and time crystal
- Action: the chunks are built
- Expected: pattern_of_top_quad_of_cell_0_0 = 1; computed V2.py
- Expected: pattern_of_top_quad_of_cell_1_0 = 2; computed V2.py
- Expected: pattern_of_top_quad_of_cell_2_0 = 3; computed V2.py
- Expected: pattern_of_top_quad_of_cell_3_0 = 4; computed V2.py

### Case 18: rubble, farmland and mud

- Rules: V-TERRAIN.014
- Start: the base probe terrain of 5 by 1 cells; the cube (0, 0, 0) is a rubble cube; the cells (1, 0), (2, 0) and (3, 0) have the surface condition farmland and the fertility 1, 0.99 and 1.01; the cell (4, 0) has the surface condition mud, and its cube (4, 0, 0) is a rubble cube
- Action: the chunks are built
- Expected: pattern_of_top_quad_of_cell_0_0 = 5; computed V2.py
- Expected: pattern_of_top_quad_of_cell_1_0 = 6; computed V2.py
- Expected: pattern_of_top_quad_of_cell_2_0 = 7; computed V2.py
- Expected: pattern_of_top_quad_of_cell_3_0 = 6; computed V2.py
- Expected: pattern_of_top_quad_of_cell_4_0 = 8; computed V2.py

### Case 19: a tunnel under farmland

- Rules: V-TERRAIN.014, V-TERRAIN.015
- Start: the base probe terrain of 3 by 3 cells with the cube (1, 1, -1) dug; the cell (1, 1) has the surface condition farmland
- Action: the chunks are built. The top quad is that of the cell (1, 1); the ceiling quad and the floor quad are those of the cube (1, 1, -1)
- Expected: pattern_of_top_quad = 6; computed V2.py
- Expected: excavated_mark_of_top_quad = 0; computed V2.py
- Expected: pattern_of_ceiling_quad = 1; computed V2.py
- Expected: excavated_mark_of_ceiling_quad = 1; computed V2.py
- Expected: pattern_of_floor_quad = 1; computed V2.py
- Expected: excavated_mark_of_floor_quad = 1; computed V2.py

### Case 20: a pit open to the sky

- Rules: V-TERRAIN.014, V-TERRAIN.015
- Start: the base probe terrain of 3 by 3 cells with the cube (1, 1, 0) dug, so that the cell (1, 1) has the terrain elevation -1
- Action: the chunks are built. quads_of_open_cube_1_1_0 is the count of quads whose open cube is the cube (1, 1, 0), and excavated_marks_of_quads_of_open_cube_1_1_0 the count of those that carry the excavated mark; the floor quad is that of the cube (1, 1, 0)
- Expected: quads_of_open_cube_1_1_0 = 5; computed V2.py
- Expected: excavated_marks_of_quads_of_open_cube_1_1_0 = 0; computed V2.py
- Expected: pattern_of_floor_quad = 1; computed V2.py

### Case 21: the ground grey of a point

- Rules: V-TERRAIN.016
- Start: the base probe terrain of 3 by 3 cells with the cube (1, 1, -1) dug. First the probe pattern of soil has the value 1, then 0. For the ceiling quad of the cube (1, 1, -1) the probe patterns of soil and of excavated ground have the value 1
- Action: a script of the test reads the ground grey of the centre of the top quad of the cell (1, 1) with each value, and of the centre of the ceiling quad
- Expected: ground_grey_of_top_quad_with_pattern_value_1 = 0.56; computed V2.py
- Expected: ground_grey_of_top_quad_with_pattern_value_0 = 0.44; computed V2.py
- Expected: ground_grey_of_ceiling_quad = 0.352; computed V2.py

### Case 22: the light factor

- Rules: V-TERRAIN.017
- Start: the probe terrain of case 21; three probe triangles whose normals make the angles 44, 45 and 46 degrees with the direction toward the sun, each formed by turning the direction toward the sun by that angle; a probe triangle whose normal is the vector (1, 0, 0)
- Action: a script of the test reads the light factor of each probe triangle and of the triangles of the top quad of the cell (1, 1) and of the ceiling quad of the cube (1, 1, -1)
- Expected: light_factor_at_44_degrees = 1; computed V2.py
- Expected: light_factor_at_45_degrees = 1; computed V2.py
- Expected: light_factor_at_46_degrees = 0.8; computed V2.py
- Expected: light_factor_of_top_quad = 1; computed V2.py
- Expected: light_factor_of_ceiling_quad = 0.8; computed V2.py
- Expected: light_factor_of_face_toward_higher_column = 0.8; computed V2.py

### Case 23: a pond

- Rules: V-TERRAIN.019
- Start: the base probe terrain of 3 by 3 cells with the cube (1, 1, 0) dug and full of water, with no flow direction
- Action: the chunks are built. water_face_y is the coordinate Y of the water face of the cube (1, 1, 0) toward the cube (1, 1, 1)
- Expected: water_faces = 1; computed V2.py
- Expected: water_face_y = 0; computed V2.py

### Case 24: water beside a dry open cube

- Rules: V-TERRAIN.019
- Start: the base probe terrain of 4 by 3 cells with the cubes (1, 1, 0) and (2, 1, 0) dug; the cube (1, 1, 0) is full of water, with no flow direction
- Action: the chunks are built
- Expected: water_faces = 2; computed V2.py

### Case 25: the grey of a pond

- Rules: V-TERRAIN.020, V-TERRAIN.022
- Start: the probe terrain of case 23; the probe pattern of water has the value 1, and that of soil the value 0.5
- Action: a script of the test reads the grey of the centre of the floor quad of the cube (1, 1, 0) (V-TERRAIN.022); the test draws the picture and reads the pixel at the centre of the cell (1, 1)
- Expected: floor_grey_under_water = 0.615; computed V2.py
- Expected: pixel_grey_of_pond_centre = 0.71125; computed V2.py

### Case 26: the water pattern moves in the flow direction

- Rules: V-TERRAIN.021, V-TERRAIN.013
- Start: the probe terrain of case 24; the flow direction of the cube (1, 1, 0) is set to the value that each line names
- Action: a script of the test forms the flowing pattern coordinates of the centre of the water face of the cube (1, 1, 0) toward the cube (1, 1, 1), with X 1.5, Y 0 and Z 1.5: with no flow direction at the clock reading 1 s; toward the higher column number at 1 s and at 0.5 s; downward at 1 s. It forms those of the centre of the water face toward the cube (2, 1, 0), with X 2, Y -0.309 and Z 1.5: with no flow direction and downward, each at 1 s; downward and upward, each at 0.5 s
- Expected: u_no_flow = 0.5; computed V2.py
- Expected: v_no_flow = 0.5; computed V2.py
- Expected: u_higher_column_after_1_s = 0; computed V2.py
- Expected: v_higher_column_after_1_s = 0.5; computed V2.py
- Expected: u_higher_column_after_half_s = 0.25; computed V2.py
- Expected: v_higher_column_after_half_s = 0.5; computed V2.py
- Expected: u_downward_top_face = 0.5; computed V2.py
- Expected: v_downward_top_face = 0.5; computed V2.py
- Expected: v_side_face_no_flow = 0.691; computed V2.py
- Expected: u_side_face_downward = 0.5; computed V2.py
- Expected: v_side_face_downward = 0.191; computed V2.py
- Expected: v_side_face_downward_after_half_s = 0.941; computed V2.py
- Expected: v_side_face_upward_after_half_s = 0.441; computed V2.py

### Case 27: a flooded tunnel

- Rules: V-TERRAIN.019, V-TERRAIN.022
- Start: the base probe terrain of 4 by 3 cells with the cubes (1, 1, -2) and (2, 1, -2) dug and full of water, with no flow direction
- Action: the chunks are built. quads_of_tunnel is the count of quads whose open cube is one of the two cubes; quads_with_water_overlay the count of quads to whose points V-TERRAIN.022 applies
- Expected: water_faces = 0; computed V2.py
- Expected: quads_of_tunnel = 10; computed V2.py
- Expected: quads_with_water_overlay = 10; computed V2.py

### Case 28: the chunks built after a change

- Rules: V-TERRAIN.009, V-TERRAIN.026
- Start: the base probe terrain of 70 by 3 cells with every chunk built; four runs, in which the cube of the row 1 and the level 0 in the column 30, 31, 32 or 33 is dug in one frame
- Action: the test counts the chunks that are built after the change in each run, and the frames in which the scene shows no drawn ground for a cell of a chunk that is being built
- Expected: chunks_built_for_column_30 = 1; computed V2.py
- Expected: chunks_built_for_column_31 = 2; computed V2.py
- Expected: chunks_built_for_column_32 = 2; computed V2.py
- Expected: chunks_built_for_column_33 = 1; computed V2.py
- Expected: frames_without_drawn_chunk = 0; computed V2.py

### Case 29: no hue in the picture

- Rules: V-TERRAIN.023
- Start: a test build with the pattern images of the Godot project in place of the probe patterns; the probe terrain of case 23, in which the cells (0, 0), (1, 0) and (2, 0) have the materials and the states of the cells (0, 0) to (2, 0) of case 18, and the cube (1, 1, 0) flows toward the higher column number
- Action: the test draws the picture at the clock readings 0 s and 1 s and counts the pixels of both pictures whose red, green and blue are not equal
- Expected: pixels_with_unequal_channels = 0; computed V2.py

### Case 30: no labels

- Rules: V-TERRAIN.024
- Start: the probe terrain of case 18
- Action: the chunks are built; the test counts the nodes of the scene that the scripts of this file add and that draw text: nodes of the Godot classes `Label`, `Label3D` and `RichTextLabel`
- Expected: text_nodes_of_terrain_drawing = 0; computed V2.py

### Case 31: the drawn height of a tunnel

- Rules: V-TERRAIN.007
- Start: four probe terrains, each the base probe terrain of 5 by 3 cells in which the cubes of the cells (1, 1), (2, 1) and (3, 1) at the levels -1 to 0 minus G are dug, for the tunnel heights G of 1, 2, 3 and 4
- Action: the chunks are built
- Expected: vertex_y_of_group_1_1_minus_1_for_height_1 = -0.5253; computed V2.py
- Expected: vertex_y_of_group_1_1_0_for_height_1 = 0; computed V2.py
- Expected: vertex_y_of_group_1_1_minus_2_for_height_1 = -1.0815; computed V2.py
- Expected: vertex_y_of_group_1_1_minus_1_for_height_2 = -0.6489; computed V2.py
- Expected: vertex_y_of_group_1_1_minus_1_for_height_3 = -0.7725; computed V2.py
- Expected: vertex_y_of_group_1_1_minus_1_for_height_4 = -0.7725; computed V2.py

### Case 32: the build check of the chunk side and of the drawn level height

- Rules: V-TERRAIN.011
- Start: seven test parameter files, each with one value changed: terrain.chunk.side 1, 0, 2 and 1.5; terrain.level.height_fraction 0, -0.001 and 0.001
- Action: the library `crates/godot-bridge` is built with each; build_fails_with_chunk_side_x and build_fails_with_level_height_x are 1 if the build with the value x fails and 0 otherwise
- Expected: build_fails_with_chunk_side_1 = 0; computed V2.py
- Expected: build_fails_with_chunk_side_0 = 1; computed V2.py
- Expected: build_fails_with_chunk_side_2 = 0; computed V2.py
- Expected: build_fails_with_chunk_side_1_5 = 1; computed V2.py
- Expected: build_fails_with_level_height_0 = 1; computed V2.py
- Expected: build_fails_with_level_height_minus_0_001 = 1; computed V2.py
- Expected: build_fails_with_level_height_0_001 = 0; computed V2.py

### Case 33: the build check of the shade factor and of the shares of water

- Rules: V-TERRAIN.011
- Start: fifteen test parameter files, each with one value changed: terrain.light.shade_factor 1, 0.99 and 1.01; terrain.water.opacity_fraction 1, 0.99, 1.01, 0, -0.01 and 0.01; terrain.water.overlay_fraction 1, 0.99, 1.01, 0, -0.01 and 0.01
- Action: the library `crates/godot-bridge` is built with each; build_fails_with_shade_x, build_fails_with_opacity_x and build_fails_with_overlay_x are 1 if the build with the value x fails and 0 otherwise
- Expected: build_fails_with_shade_1 = 0; computed V2.py
- Expected: build_fails_with_shade_0_99 = 0; computed V2.py
- Expected: build_fails_with_shade_1_01 = 1; computed V2.py
- Expected: build_fails_with_opacity_1 = 0; computed V2.py
- Expected: build_fails_with_opacity_0_99 = 0; computed V2.py
- Expected: build_fails_with_opacity_1_01 = 1; computed V2.py
- Expected: build_fails_with_opacity_0 = 0; computed V2.py
- Expected: build_fails_with_opacity_minus_0_01 = 1; computed V2.py
- Expected: build_fails_with_opacity_0_01 = 0; computed V2.py
- Expected: build_fails_with_overlay_1 = 0; computed V2.py
- Expected: build_fails_with_overlay_0_99 = 0; computed V2.py
- Expected: build_fails_with_overlay_1_01 = 1; computed V2.py
- Expected: build_fails_with_overlay_0 = 0; computed V2.py
- Expected: build_fails_with_overlay_minus_0_01 = 1; computed V2.py
- Expected: build_fails_with_overlay_0_01 = 0; computed V2.py

### Case 34: water at the edge of the map

- Rules: V-TERRAIN.019
- Start: the base probe terrain of 1 by 1 cell with the cube (0, 0, 0) dug and full of water, with no flow direction
- Action: the chunks are built. water_faces_toward_cells_outside_map is the count of water faces whose neighbour is a cube of a cell outside the map
- Expected: water_faces = 5; computed V2.py
- Expected: water_faces_toward_cells_outside_map = 4; computed V2.py

## 10. Questions for the owner

- Q-V2-001 (written for the recommended option)
- Q-V2-002 (written for the recommended option)
- Q-V2-003 (written for the recommended option)
- Q-V2-004 (written for the recommended option)
- Q-V2-005 (written for the recommended option)
- Q-V2-006 (written for the recommended option)
- Q-V2-007 (written for the recommended option)

## 11. Choices of the specification

| Choice | Rule | Why a player cannot see or use the difference |
|---|---|---|
| The cell (c, r) is drawn from c to c plus 1 along the axis X and from r to r plus 1 along the axis Z, and the cube at the level z from the product of z minus 1 and the drawn level height to the product of z and the drawn level height, so that the nominal ground surface lies at the coordinate Y equal to 0 | V-TERRAIN.001 | Every cube is placed the same way, so each cube keeps its place beside its neighbours; the camera (`V1-camera-views.md`) shows the same picture wherever the origin of the coordinates lies |
| The base values of the parameters of section 6 reach the scripts through a file that the build of the bridge writes, and not through the bridge at run time | V-TERRAIN.002, V-TERRAIN.003 | The scripts draw with the same numbers either way, and no rule of the simulation reads them |
| The drawn terrain, the built chunks and one clock reading are kept by the game process outside `crates/sim` | V-TERRAIN.004, V-TERRAIN.025 | No rule of the simulation reads them, so the course of a match is the same |
| The build of the bridge stops for greys that would make the lightest ground white, put the dark fill below black, or make the dark fill not darker than the lowest level with its darkest pattern in shade; for a chunk side that is no whole number of at least 1; for a drawn level height of at most 0; for a shade factor above 1; and for a share of water outside 0 to 1 | V-TERRAIN.011 | A failed build never reaches a player, and the values of `spec/params.toml` pass the checks. The drawing parameters have the key `origin`, so no changed set of a setup can change them (F-PARAM.005) |
| The ten patterns are image files with fixed names in the folder `godot/terrain/patterns/` | V-TERRAIN.012 | No player sees a file name or a folder; what a player sees is the image, whose look the owner judges in the art test of gap `GP-01` |
| The level below the lowest level counts as solid and the level above the highest level as open | V-TERRAIN.005 | No cube exists at these levels (W-TERRAIN.007); a dug cube at the lowest level shows a floor, below which nothing can be dug or built |
| A quad is split along its shorter diagonal, and a tie is broken by the order of the groups | V-TERRAIN.008 | Both splits join the same four vertices of the same two cubes; the split changes neither the level, nor the pattern, nor the cubes that a player reads from the quad |
| A quad and a water face belong to the chunk of the cell of their ground cube or water cube, and a change builds again the chunks of the cells beside the changed cell | V-TERRAIN.009 | The drawn ground is the same for every division into chunks; the division decides only how much is built again |
| The pattern coordinates come from the two drawing coordinates across the axis of the face, with linear filtering and one repetition per cell width | V-TERRAIN.013 | Each pattern keeps its own look on every face; on a slope it is stretched, and the state that it shows does not change |
| The angle between a normal and the direction toward the sun is rounded to whole degrees before it is compared | V-TERRAIN.017 | The rounding moves the edge between light and shade by at most half a degree of the slope of a face; a player reads no state from that edge |
| The water pattern starts at the moment at which the match scene is first shown | V-TERRAIN.021 | The pattern shows the direction of the flow by its movement; where it stands at a moment tells nothing about the match |
| The greys of the ground and of the water are computed in floating-point numbers | V-TERRAIN.016, V-TERRAIN.020, V-TERRAIN.022 | The difference from the exact grey is far below one step of a colour channel of the picture |

## 12. Change history

- Version 1, 2026-12-11: first version, task `PP4-03a`.
