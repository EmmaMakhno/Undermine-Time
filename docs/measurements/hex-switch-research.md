# Research for the switch from square cells to hexagonal cells

This file lists what in the repository depends on square cells, the design options for hexagonal cells, and whether each rule can be restated for them. Task `HX-01` writes it; `docs/measurements/hex-vs-square.md` holds the measurement, and `docs/hex-switch-plan.md` holds the decision. Sources are given as § of `GDD.md`, rule identifiers, `file:line`, or measurement. Line numbers refer to commit `3a014ab` of `main`.

Terms used below. A **hex** is a hexagonal prism cell: a hexagon-shaped column of the 15 levels of §3.1. **Pointy-top** hexes have a corner at the top and bottom, so their rows run left to right. **Offset coordinates** store a hex map as columns and rows, with every second row shifted by half a cell; **odd-r** shifts the odd rows to the right. **Axial coordinates** (q, r) give each hex two whole numbers along two of the three hex axes; the third, s = −q − r, completes **cube coordinates**.

## A1. What depends on square cells

### GDD text

| § | What it states | How it depends on the grid |
|---|---|---|
| §3.2 (GDD:162) | Cells are "square columns"; level height 1/φ of cell width; 31.7° slope at 1 level per cell | cell shape; meaning of "cell width" |
| §3.2 (GDD:164) | Width and height set independently, 128 to 512 "cells on each side"; 2 cells/s crosses 200 cells in 100 s | rectangular map, axis alignment; on hex the height counts rows |
| §3.2 (GDD:166) | Symmetric and balanced maps; a share is the cells closer to the entry point than to any other player's | symmetry of the lattice; the distance measure must be named |
| §3.3 (GDD:192) | Flat-terrain test over the footprint cells | footprint shape |
| §4.4 (GDD:292) | Tower level below water if water stands in a footprint cell or next to it | footprint, neighbours |
| §5.1 (GDD:340) | Wall 1 cell thick; an angled segment fills every cell its line touches, no corner gaps; tower 2 × 2; gate 1 deep | line drawing, diagonals, footprint |
| §5.3 (GDD:374) | Underground wall solid "in its columns" | footprint |
| §5.7 (GDD:527) | Attack from a touching cell, diagonals included; at most 3 units per side of a straight wall cell | neighbour count and type |
| §5.7 (GDD:536–556) | Breach target "three brutes on the same cell"; breach table | follows from GDD:527 |
| §5.8 (GDD:625) | Closed rings; open triangles of a breach between cell centres | cell centres, adjacency of a ring |
| §5.8 (GDD:633) | Ruins lie on the cells of a tower's footprint | footprint |
| §6.3 (GDD:737–739) | Pile rule: 8 neighbours, 1 level along the grid, 2 diagonally | neighbour types |
| §6.5 (GDD:775–787) | Support zone = footprint plus a ring 1 cell wide, diagonals included; 4 × 4 for a tower; "the most any of its four cells sank" | footprint, ring |
| §7.1 (GDD:842) | Water moves between neighbouring cells; flow rule open (§21) | neighbour count |
| §8.2 (GDD:1047) | Farm 3 × 3 cells; F is the average fertility of its 9 cells | footprint |
| §9.1 (GDD:1251) | Up to 3 workers per side of a straight wall cell | as GDD:527 |
| §10.5 (GDD:1501) | 2 cells/s; a step to a neighbouring cell 1 level up or down | neighbour, step length |
| §10.6 (GDD:1511–1560) | Sight radius in cells; blocking by the straight line | distance, line drawing |
| §12.4 (GDD:1827–1839) | Stasis cost per cell of area; charge box a × b × c; soil thrown onto rings around the box footprint | rectangle, ring |
| §16 (GDD:2237) | Catalog: farm "Field of 3 × 3 cells worked by one worker" | footprint, as GDD:1047 |
| §13 (GLOSSARY:387, 439) | Glider segment duration from D_map, the longer side | rectangular map |
| §18.5 (GDD:2460, 2490) | Level view drawn with the cell grid; one cell grid for all views | drawing |
| §18.9 (GDD:2540) | Excavation: drag a rectangle; label "8 × 5 × 3 = 120 cubes" | rectangle selection |
| §19.4 (GDD:2652) | Fixed point "1/65,536 of a cell" | cell as length unit |
| §19.7 (GDD:2694, 2700) | Tests of undermining and hill speed | footprint, distance |
| Playtesting values (GDD:2930, 2933) | "Soil pile slope, 1 level per cell along the grid and 2 per diagonal cell"; "tower footprint (2 × 2 cells)" | neighbour types, footprint, as GDD:737 and GDD:340 |
| §23 (GDD:3018, 3019, 3021, 3037, 3056, 3086, 3157) | Rows: smallest and largest map ("cells on each side"), pile slope, tower footprint, support zone, farm, charge shape | parameters; on hex the map height counts rows |
| §18.2 (GDD:2382) | Melee symbol "a square standing on a corner" | not the grid; a symbol |

Size: 28 places; about 45 sentences. The places GDD:2237, 2930, 2933, 3018 and 3019 were added by the correction of review `HX-03` (difference D11).

### Rule files (from `spec/index.md` and the files themselves)

| File (version, status) | Rules that depend on the grid | Kind of dependence | Expected numbers that depend on it |
|---|---|---|---|
| `W1-terrain.md` (2, reviewed) | W-TERRAIN.004, .005, .019 | rectangle of (column, row); edge of map | 21 in cases 7, 8, 16, 23 (W1.py) |
| `W2-water.md` (1, draft) | W-WATER.004 to .013 (10) | 6 face neighbours with 4 at the side; breadth-first distance through faces; ties by row, column | 16 clearly (cases 5, 6, 18, 22); about 80 more in one-row cases (W2.py) |
| `U2-movement.md` (1, draft) | U-MOVE.001–004, 006, 016–020, 023, 025–029 (16), 5 more indirectly | 8 neighbours; diagonal step √2 (raw 6,074,000,999 at 32 fraction bits, rounded down by F-FIX.014); corner rule; octile estimate; row-major tie-breaks | 179 in 19 cases, 130 of them clearly (U2.py) |
| `V2-terrain-water-drawing.md` (1, draft) | V-TERRAIN.001, 002, 004–009, 011(d), 013, 014, 017, 019, 021 (14) | box per square cell; surface nets on 2 × 2 × 2 groups; square chunks; 4 flow directions; 6 water faces | 69 in 17 cases (V2.py) |
| `F1-numbers-time-jobs.md` (17, reviewed) | F-JOBS.001–004, 007 | square regions of `sim.job.region_size`; row-major region numbers and cell order | 24 in cases 63–68 (F1.py) |
| `F2-state-snapshots.md` (11, reviewed) | F-STATE.009, 016, 017, F-SNAP.001, 023 | cell key (row, column), row-major | 6 in case 8 (F2.py) |
| `F3-parameters-match-setup.md` (6, reviewed) | F-SETUP.001, 005, 010, 041 | width × height rectangle with limits per side | about 27 in 7 cases (F3.py); none on neighbours |
| `N1-protocol-server-bridge.md` (7, reviewed) | N-PROTO.010, N-FFI.007, N-FFI.009 | map width and height; snapshot cell key | 2 (N1.py) |
| `E1-resources.md` (1, draft) | E-RES.011, 015, 017, 020 | route length from U2; row-major order; edge | about 11 in cases 19, 20, 23 |
| `U1-units.md` (2, reviewed) | U-UNIT.014 | cell as length unit only | 0 |
| `V7-menus-setup-screen.md` | V-MENU.008, 019, 026, 027 | width and height fields | numbers are limits, not geometry |
| `A1-automated-build.md` | A-CI.030, 042 | speed match at the largest width and height | none on geometry |

Size: about 63 rules directly; about 330 expected numbers clearly affected, all computed by `spec/calc/` scripts. Rule files not yet written (W3, W4, S1, S2, U4, X1, E2, W7, V5, N2) will hold most of the footprint, wall, pile, support-zone and map-generation rules.

### Parameters (`spec/params.toml`, §23)

Directly geometric: `soil.pile.slope_max` (1, provisional, line 103), `soil.pile.diagonal_slope_max` (2, provisional, 112), `wall.segment.thickness` (1, 253), `tower.footprint.side` (2, 261), `gate.passage.depth` (1, 270), `structure.attack.units_per_side` (formula giving 3, 478), `undermining.support.ring_width` (1, 500), `farm.field.side` (3, 761), `spy.charge.side_max` (7, 1500), `sim.job.region_size` (32, 2401), `terrain.chunk.side` (32, 2477), `terrain.level.height_fraction` (0.618, 56), `map.size.side_min`/`side_max` (128/512, 66/75), `unit.route.estimate_weight_percent` (110, octile), `unit.route.node_max` (20,000), `unit.route.join_step_count` (8), `unit.route.join_node_max` (2,000). Distances in cells with no stated metric: sight radii, `tower.range.base`, `unit.range.*`, `zone.unwalled.radius`, `mine.research.prospecting_radius`, `worker.assign.reach_distance`. 18 entries change meaning; 9 more need their metric stated.

### Glossary (`spec/glossary.md`)

About 50 entries, among them: cell (157, "a square column"), cell outside the map, neighbouring cell (949, 8 neighbours), diagonal step (369), octile distance (985), estimate (465), face neighbour (489), water face (1721, "a square side"), flow direction (537), group of the shape grid (637), quad (1127), chunk (189), region (1173), region number (1175), pile and soil pile slope (1063, 1367), support zone (1487), tower (1587), farm (495), charge shape (179), attacking from a touching cell (61), wall thickness (1709), open triangle (993), D_map (387).

### Questions already open that concern geometry (`spec/questions.md`)

`Q-U2-001` (diagonal steps), `Q-U2-004` (route search, octile estimate, node limit), `Q-W2-001` (flow rule), `Q-W2-002` (water at the map edge), `Q-V2-001` (smoothing, chunks), `Q-GEN-047` (breach triangles), `Q-GEN-059` (pockets on a symmetric map), `Q-GEN-065` to `Q-GEN-067` (charge boxes), `Q-A1-002` (20 times real time as the measure of the largest map).

### Code, tools, Godot

- `crates/sim/src/jobs/regions.rs:9–41, 69–70, 130–178`: `MapCell` (column, row), regions as column and row ranges, square regions of `sim.job.region_size`, row-major order. `crates/sim/src/jobs/parallel.rs:205–292`: divides the map by width and height. `crates/sim/src/state/values.rs:87–92`: `terrain.map_width`. Tests: `crates/sim/tests/jobs/common.rs:256–288` (a rule that adds the left and right neighbours in a row), `tests/jobs/regions.rs`. No terrain, water, movement or sight code exists yet.
- `crates/protocol`, `crates/server`, `crates/godot-bridge`, `crates/sim-ffi`: stubs with no geometry.
- `godot/`: only `project.godot` and the extension files; no drawing, picking or camera code.
- `tools/`, `.github/workflows/`: no geometry.
- `prototypes/PP2-01` to `PP2-07`: all square (for example `PP2-01/src/world.rs:6–19`, `PP2-02/src/map.rs:492`, `PP2-04/scripts/mesher.gd`). Task `PP2-09` deletes them; only their measured values carry on.
- `docs/decisions/2026-12-09-form-answers.md:32, 52, 61, 103`: the owner's own words "standard square grid", "Coherent Square-Grid Geometry", "evaluate all 8 neighbors", workers "on the squares next to a wall". These are the owner's earlier decisions that a switch reverses.

## A2. Design options for hexagonal cells

Sources: Red Blob Games, "Hexagonal Grids" (https://www.redblobgames.com/grids/hexagons/), read 2026-12-12: the distance formula "(abs(q) + abs(q + r) + abs(r)) / 2", the count 1 + 3N(N+1) of hexes within N steps, and "Store Hex(q, r) at array[r][q + floor(r/2)] … equivalent to odd-r offset" for rectangular maps were read on the page. The sections on neighbour offsets, line drawing and pixel-to-hex did not render for the fetch; the neighbour offsets and the line algorithm used below are checked instead by the tests `prototypes/HX-01/tests/geometry.rs` (neighbours symmetric and at distance 1; consecutive line cells touch; step i lies at distance i). Godot documentation (stable), read 2026-12-12: `TileSet` has "TILE_SHAPE_HEXAGON" and "TILE_OFFSET_AXIS_HORIZONTAL / VERTICAL"; `TileMapLayer.local_to_map(local_position)` "Returns the map coordinates of the cell containing the given local_position". Rust `core` provides `div_euclid`, `rem_euclid` and `alloc::collections::BinaryHeap` without the standard library (the prototype builds for `aarch64-unknown-none`).

| Decision | Options | Effect | Recommendation |
|---|---|---|---|
| Orientation | pointy-top; flat-top | Pointy-top keeps straight rows left to right, so a map width counts cells along a straight line and §3.2 "width and height set independently" holds; columns zig-zag. Flat-top is the same turned 90°. Straight walls exist only along 3 axes 60° apart either way. | Pointy-top: the camera looks along rows, and a crossing of H rows takes H steps of which each advances √3/2 cell width, so the crossing time of §3.2 holds for both axes. |
| Coordinates in the sim | offset odd-r; axial; cube | Offset keeps (column, row), the rectangle, row-major memory, the snapshot key and the protocol unchanged (F-STATE.009, F-SNAP.023, N-FFI.009). Axial makes neighbours and distance uniform but turns a rectangle into a parallelogram of indices. Cube adds a redundant third number. | Store and send offset (column, row) as today; convert to axial inside neighbour, distance and line functions. All operations are whole-number additions and comparisons; negative axial q appears and needs signed types (`i32`) and `div_euclid`. |
| Distance, line, range, sight | hex distance; cube-lerp line; ring loops | Distance (|dq| + |dr| + |dq+dr|)/2 replaces octile and needs no √2. A line needs rounding of a three-coordinate interpolation. A fixed nudge breaks ties identically in every run; the prototype uses (+1, +2, −3) at a scale of 1,024 n, where n is the number of steps of the line. The nudge moves no value that is not a tie across a rounding boundary only if each of its parts is smaller than 1/(2 n) of a cell; the first nudge, (+1, +1, −2) at a scale of 3 n, broke this condition. A remainder form needs no division (prototype `grid.rs`). Range N holds 1 + 3N(N+1) cells. | Hex distance for routes; Euclidean distance between centres (x in half widths, y in rows: (2dq + dr)² + 3dr² ≤ 4R²) for radii stated as ground distance; the remainder-form line. |
| Footprints | tower: 3-hex triangle, 4-hex rhombus, 7-hex flower; farm: 7-hex flower, 9-hex rhombus (3 × 3 in axial) | Keeping the cell count keeps cost per cell, the support-zone work and the farm's land use. A 4-hex rhombus and a 9-hex rhombus are the axial counterparts of 2 × 2 and 3 × 3, but each has 3 orientations to choose at placement. A 7-hex flower is symmetric but has 1.75 times a tower's ground (or 0.78 times a farm's). | Tower: 4-hex rhombus, rotatable. Farm: 9-hex rhombus. Gate: 1 hex deep, as wide as its wall. A rule question for the owner, because the player sees the shape. |
| Support zone | footprint plus ring of side neighbours | 4-hex rhombus plus ring: 4 + 10 = 14 columns (square: 16). A wall cell: 1 + 6 = 7 (square: 9). | Ring of side neighbours; consequence: undermining a tower digs 14 columns, 12.5 % fewer. |
| Walls | line of cells between nodes; thickness 1 | A hex line is a chain of side neighbours, so a 1-hex wall never has a corner gap and "every cell the line touches" becomes "every cell of the hex line". Off-axis walls zig-zag, and some of their cells have 3 open neighbours on one side and 1 on the other. | Hex line; thickness 1. |
| Touching cells | side neighbours only (6) | A cell of a straight (on-axis) wall has 2 open neighbours on each side: at most 2 units per side instead of 3. | 2 per side; the breach table changes (A4). |
| Pile slope | one neighbour type | All 6 neighbours lie at one cell width: one limit, 1 level per neighbour. The diagonal limit `soil.pile.diagonal_slope_max` disappears. | One limit of 1 level; parameter withdrawn. |
| Ramp slope | "cell width" = centre distance (flat to flat); = corner to corner; = equal-area square side | With cell width = centre distance and 1/φ kept, a slope of 1 level per cell stays 31.7°. Equal area with the square cell would make the centre distance 1.075 times the square width, and the slope arctan(1/(1.618 × 1.075)) = 29.9°. | Cell width = distance between the centres of two side neighbours; keep 1/φ and 31.7°. Consequence: a hex then covers √3/2 = 0.866 of a square cell's ground, and a map of the same cell count covers 13.4 % less ground. |
| Water | 8 face neighbours (6 side, 2 vertical) | Conservation, fixed order and the connected-body rule carry over unchanged (measured: volume kept in every run). Cost 1.23 times square. The open question `Q-W2-001` is not changed in kind. | Keep candidate C; neighbours in a fixed order (east, west, upper pair, lower pair). |
| Drawing tools | offset rectangle; axial parallelogram; hex range | A screen rectangle selects the hexes whose centres it holds: W columns × H rows of offset coordinates, so "8 × 5 × 3 = 120 cubes" still counts columns × rows × levels. A charge box becomes the same selection. | Offset rectangle for excavation and charges; tunnel and wall tools draw hex lines. |
| Map generation | mirror and point symmetries of the hex lattice | Each symmetry of an odd-r map depends on the parity of the row count (rows numbered from 0). With full rows, a half turn about the centre (2 players) holds only for an even number of rows, and a mirror across the middle row (2 players) only for an odd number. With every odd row one cell shorter, the mirror across the middle column holds for any number of rows, and the half turn and the row mirror hold only for an odd number. A 4-player map with both mirrors therefore needs an odd number of rows, for example 511, not 512. (Checked by enumerating the cell centres of maps of 8 and 9 columns by 8 and 9 rows, review `HX-03`, difference D9.) 3- and 6-fold rotations of the hex lattice do not keep a rectangle. The square lattice gives the same player counts for a rectangle of any size, plus a 4-fold rotation on a square map. | Same player counts as today for symmetric maps; balanced maps for the rest; odd rows one cell shorter. A symmetric map limits the heights a player may choose; question `Q-GEN-077` asks how match setup treats a height the chosen symmetry does not allow. |
| Mesh and view | surface nets on hex prisms; chunks of offset ranges; Godot hexagonal TileSet for picking | Surface nets of V-TERRAIN.006 rest on 2 × 2 × 2 groups of a cubic lattice and would need a new formulation for a triangular-prism dual lattice. Chunks can stay ranges of columns and rows. Picking: `TileMapLayer.local_to_map` with a hexagonal TileSet, or the same conversion in GDScript. | A new drawing rule set for V2; the largest single piece of work of a switch. |

## A3. Measurement

`docs/measurements/hex-vs-square.md`. First measurement: water 1.23, routes 0.93, sight 2.24, memory 1.00, snapshot 1.00, determinism passed; the 2.5 ms limit failed on both grids: no-go. Second measurement, with sight by one comparison per cell and hierarchical route search for both grids: water 1.46, routes 0.64, sight 1.04, memory 0.97; hex 2.241 ms per tick at 512 cells: go for the recorded set and the later route method only. Review `HX-03` measured water at 1.526 in its run, and the route method that passes is not the one fixed in `ba0bbaf`; that file states both facts and the other limits.

## A4. Can each rule be restated for hex?

"Same" keeps the meaning and the number; "changed number" keeps the meaning with a new number; "not at all" would block a switch.

| Rule | Result | New number and derivation | Effect on balance |
|---|---|---|---|
| §3.2 cells, slope 31.7° | same | cell width = centre distance; 1/φ kept | a hex covers 0.866 of a square's ground |
| §3.2 map width and height | same | offset rows and columns | crossing 200 cells still 100 s on both axes |
| §3.2 symmetric and balanced maps | same for 2 and 4 players | odd rows one cell shorter for the column mirror; each symmetry needs a row count of a given parity (A2, row "Map generation") | a symmetric map limits the heights a player may choose (`Q-GEN-077`) |
| §3.3 flat footprint | same | over the footprint hexes | none |
| §5.1 wall 1 thick, no corner gaps | same | hex line | off-axis walls zig-zag on screen |
| §5.1 tower 2 × 2 | changed shape, same count | 4-hex rhombus | none on cost; 3 orientations |
| §5.1 gate 1 deep | same | 1 hex | none |
| §5.7 3 units per side of a wall cell | changed number | 2: an on-axis wall cell has 2 open side neighbours per side | breach takes 1.5 times as long with the maximum crowd |
| §5.7 breach target "three brutes" | changed number | two brutes; wall hit points 2 brutes can breach = 2 D_b T_s | breach table falls to 2/3, see below |
| §5.6 ladder numbers (4.0 s, 7.1 s, 55 units) | same | a level still counts as one cell of distance; one unit climbs at a time | none |
| §5.8 open triangle | same | cell centres in axial-to-pixel whole numbers | none |
| §6.3 pile 1 along / 2 diagonal | changed number | one limit, 1 level per neighbour | piles spread in 6 directions instead of 8; the height falls by 1 level per step in all 6 directions, so the outline of a pile is a hexagon |
| §6.5 support zone 4 × 4 = 16 | changed number | 14 for a tower, 7 for a wall cell (9 today) | undermining a tower needs 12.5 % fewer columns dug |
| §6.5 "the most any of its four cells sank" | same | 4 cells of the rhombus | none |
| §7.1 flow between neighbours | same | 6 side neighbours | water spreads in 6 directions |
| §8.2 farm 3 × 3, 9 cells | changed shape, same count | 9-hex rhombus | none on yield |
| §9.1 3 workers per side | changed number | 2 | repair and building of one wall cell 1.5 times slower at the maximum crowd |
| §10.5 2 cells/s, step 1 level | same | every step has length 1 | paths not along the 3 axes are up to 2/√3 = 1.155 times the straight distance, against 1.082 for octile steps; no diagonal-step length or corner rule |
| §10.5 hill-speed test 22.36 cells | same | a straight line of cells along an axis | none |
| §10.6 sight radius | same rule, more cells | radius in centre distances, in cell widths | With the chosen cell width (centre distance, A2 row "Ramp slope"), a radius of R cell widths covers the same ground as today and 1.155 times as many cells. A map of the same cell count covers 13.4 % less ground, so each radius covers 1.155 times the share of the map. A radius reaches R columns along a row but 1.155 R rows across rows, and a unit crosses one row per step. The measurement used equal area per cell instead, where a radius of R cells covers 1.155 times the ground (measured 1.19 times the tests); its costs depend on cell counts only. |
| §12.4 charge box a × b × c | same | offset columns × rows × levels | none |
| §12.4 stasis cost per cell of area | same | count of hexes in the radius | none |
| §18.9 rectangle of an excavation | same | offset rectangle | ragged left and right edges on screen |
| §19.4 fixed point, determinism | same | whole numbers, fixed neighbour order | none |

No rule is "not at all": every rule that cites a cell shape or count can be restated.

**Breach table recomputed (§5.7, GDD:543–556).** T_s = H_b / (2 t D_g (1 − r)^k), with soldiers of 100 hit points dealing 10/s, t = 0.1, r = 0.33. A Melee-magic-ranged brute has H_b = 300, k = 1, D_b = 30/s; a 2 Melee · 2 Magic · 2 Ranged brute has H_b = 600, k = 2, D_b = 60/s. The hit points that n brutes can breach are n D_b T_s.

| Brute | Garrison per tower | T_s | 3 brutes (square, GDD) | 3 brutes, exact | 2 brutes (hex) |
|---|---|---|---|---|---|
| Melee-magic-ranged | 1 | 223.9 s | 20,000 | 20,149 | 13,433 |
| Melee-magic-ranged | 3 | 74.6 s | 6,700 | 6,716 | 4,478 |
| Melee-magic-ranged | 6 | 37.3 s | 3,400 | 3,358 | 2,239 |
| 2 · 2 · 2 | 1 | 668.3 s | 120,000 | 120,294 | 80,196 |
| 2 · 2 · 2 | 3 | 222.8 s | 40,000 | 40,098 | 26,732 |
| 2 · 2 · 2 | 6 | 111.4 s | 20,000 | 20,049 | 13,366 |

Rounded as the GDD rounds the 3-brute column (two significant figures), the 2-brute column reads 13,000; 4,500; 2,200; 80,000; 27,000; 13,000.

The ladder line (224 s, 55 units over a 4-level wall) does not change. The GDD's rule "wall hit points per level must be set so that a wall the attacker can climb is also one in which three brutes can breach a cell" would then read "two brutes", and wall hit points per level would have to fall to 2/3 to keep the same breach time, or the tower protection of 10 % would have to fall to 6.7 % (t enters T_s inversely: 0.1 × 2/3) to keep the same wall hit points.
