# Exact routes within the time of one tick: measured cost

This report measures whether a route search that always returns the fastest route can cost no more than the block search of the second measurement of `docs/measurements/hex-vs-square.md`, with its upkeep after terrain changes inside the share of one tick. Task `HX-25` writes it with the prototype `prototypes/HX-01/`, on hexagonal cells only. It continues `docs/measurements/hex-routes-exact.md` (task `HX-22`), whose overlay search was exact in every search but cost 372 ms per 1,000 searches against 94.4 ms. The owner requires fastest routes (`docs/decisions/2026-12-12-hex-switch.md`, section 6).

Terms used here:

- **Exact search**: Dijkstra's search over single cells, that is `prototypes/HX-01/src/path2.rs` with the estimate weight 0 % and no node limit. Its route time is the time of the fastest route.
- **Block**, **boundary cell**, **overlay**, **overlay search**: as in `docs/measurements/hex-routes-exact.md`. A block is a square of cells in (column, row); a boundary cell is a passable cell of a block with a step to a passable cell of another block; the overlay holds, for each block, the exact time between its boundary cells over steps inside the block.
- **Landmark**: a boundary cell chosen once; the overlay stores, for every boundary cell, a lower bound of the time between it and each landmark. The **landmark estimate** of the remaining time is derived from these values by the triangle inequality (method of Goldberg and Harrelson, 2005, "ALT"; the attribution is unverified until the paper is read).
- **Landmark propagation**: the work, after a terrain change that makes some step faster, that lowers the stored landmark values so that the estimate stays a lower bound of the remaining time.
- **Area numbers**: the number of the connected area of each cell, so that a search between two areas is refused at once.
- **Tick**: one step of the server, 1/20 s (§19.4).

## Thresholds, fixed before any measurement

These thresholds were written and committed before any code of this task ran. They are the thresholds of `HX-22`, unchanged. They are not changed after the numbers are known.

1. **Exactness.** For each of the 1,000 searches of the route scenario (map `hills`, 512 × 512 hexagonal cells, seed 7, the pairs of seed 11 of `routes2`, `hpa` and `routes3`), the new search finds a route if and only if the exact search finds one, and its route time equals the route time of the exact search: 100 % of the searches. The same holds after the terrain changes of point 3: after every tick of that scenario for 25 of the 1,000 pairs (a different 25 in each tick), and after the last tick for all 1,000 pairs, with every stored structure updated only by the per-tick work of point 3. The route returned as cells must be a chain of allowed steps from start to goal whose summed step times equal the returned time. A route slower than the exact route counts as a failure, whatever its speed.
2. **Speed.** The time of the 1,000 searches of the route scenario on the unchanged map, building the cell route of each search included, is at most **94.4 ms**: the mean time of the block search on hex in the second measurement, so that its counting of 8 searches per tick (0.755 ms per tick) still holds. The value compared is the median of at least 5 release runs; the lowest and highest runs are reported as well.
3. **Upkeep per tick.** Scenario: 200 terrain changes at random passable cells (seed 29, as in `HX-22`), each raising or lowering the ground of one cell by one level, applied 5 at a time (one tick at the rate of 100 changes per second of `PP2-02`). The work per tick is the rebuild of the overlay of every block the changes touch, the landmark propagation, and the update of the area numbers. Pass if this work costs at most **0.35 ms per tick** (5 × 0.07 ms), in one job, as the mean over the 40 ticks of the scenario; the value compared is the median of at least 5 release runs. The largest single tick is reported without threshold.
4. **Memory.** The bytes of the overlay, the landmark values, the area numbers and the work arrays of one search are reported. No threshold.
5. **Result.** Pass only if points 1, 2 and 3 pass for the same design (the same block size, the same landmarks, the same search). Each design variant that is measured is reported, also those that fail. If the thresholds fail, the report names the part that costs the time and the next change to measure.

## Reported without threshold

- **Mix of searches per tick**, stated here before any measurement. The GDD states the population of 300 units per player (§9.2), 2,400 units for 8 players, and lets a player select a group of units anywhere on the map (§10.8) and keep control groups (§18.5); it does not state how often orders are given, to how many units, or how far. The second measurement and `PP2-02` take one new order per unit every 15 s on average: 160 orders per second, 8 per tick, of which `PP2-02` sends 70 % less than 40 cells. Two mixes are counted:
  - **Mix A**, one search per order: per tick 5.6 searches between cells at most 40 steps apart (1,000 pairs of seed 31, as `routes3 short`) and 2.4 searches of the route scenario: cost = 5.6 × (time per short search) + 2.4 × (time per search of the route scenario).
  - **Mix B**, one search per command of a group: the same orders given to groups of 10 units (an assumption of this report, not a rule of the GDD), each group sharing one search: 0.8 searches per tick with the same split, cost = mix A / 10.
- **Search after the terrain changes**: the time of the 1,000 searches after the 200 changes of point 3, because the landmark values then are lower bounds and no longer exact times.
- **Tunnels**: whether the walk graph of the prototype holds positions under ground. If it does not, tunnels at two depths are added to a copy of the scenario map, and the exactness of point 1 and the time of point 2 are measured on that map against Dijkstra's search over the same positions.
- **Stored routes**: the memory and time of storing only times in the blocks and rebuilding the cells of a route by a search inside each block, against storing the routes.

## Machine and build

The machine is the shared virtual machine of the earlier measurements (4 cores). Other agents build and measure on it at the same time; every timed run takes the lock `/tmp/hx-measure.lock` (`flock`), so that no two timed runs of the agents overlap, but builds and tests of other agents may still run during a timed run. Build: `cargo build --release` of `prototypes/HX-01`. At least 5 release runs per figure; median, lowest and highest are reported.

## What was built

Module `prototypes/HX-01/src/lgraph.rs` (walk graph of positions in layers), module `prototypes/HX-01/src/alt.rs` (overlay, landmarks, landmark propagation, area numbers in two levels, second level, searches; the module comment states the method in full), timing binary `prototypes/HX-01/src/bin/routes4.rs`, tests `prototypes/HX-01/tests/routes_fast.rs`.

1. **Symmetric times.** A step up costs exactly one flat step more than the same step down (UP − DOWN = ONE, as `HX-22` found). So the time of every route from a to b equals its symmetric time plus HALF × (floor of b − floor of a), where a flat step has the symmetric time ONE and a step up or down the symmetric time S1 = (UP + DOWN) / 2 = 73,269 in both directions, and HALF = ONE / 2. The second term is the same for every route between a and b, so every search of this task runs on an undirected graph with two step times. One landmark value per boundary position serves both directions, and the stored pair times of a block are the same in both directions.
2. **Overlay.** As `crp.rs` of `HX-22`, on symmetric times: kept pairs between boundary positions inside each block, one search tree per boundary position, cross steps stored per boundary position. A search first searches the block of the start and the block of the goal over all their positions; the overlay search starts at the boundary positions of the start block and ends at a virtual goal node joined to the boundary positions of the goal block (proof in the module comment).
3. **Landmarks (method point 1).** 16 landmarks (8 and 32 as variants) at equal distances along the map border, each the nearest boundary position in the largest area. Each boundary position stores the symmetric time to each landmark (4 bytes each). The estimate is the largest of the hex distance times ONE and |value at the node − value at the goal| over the 4 landmarks whose values differ most between start and goal ("active landmarks"); the value at the goal node is the smallest of (value at b + time from b to the goal) over the boundary positions b of the goal block. The module comment proves that this estimate never exceeds the remaining time and never falls by more than the time of an edge.
4. **Landmark propagation.** After each tick, every edge of the rebuilt blocks and every changed cross step is checked for each landmark: if the two values differ by more than the edge's time, the larger is lowered to the smaller plus the time, and the lowering is propagated in the order of the values to every neighbour whose value then exceeds its neighbour's value plus the edge's time. The values then are lower bounds of the times to the landmarks.
5. **Search from both ends (method point 2).** Forward from the start block and backward from the goal block, with p(v) = (estimate toward the goal) − (estimate toward the start) and keys doubled, so that both searches use the same reduced times; it stops when the two smallest keys together reach twice the best time found.
6. **Second level (method point 3).** Large blocks of 4 × 4 blocks (32 × 32 cells). An upper boundary position is a boundary position with a cross step into another large block. For each large block, one search from each upper boundary position over the first-level nodes inside the large block gives the kept pairs of the second level and a tree per upper boundary position. A search uses the first level in the large blocks of the start and the goal and the second level elsewhere.
7. **Area numbers in two levels (method point 4).** Components of the positions inside each block; an upper graph whose nodes are the block components, joined where a cross step joins them. After a tick, the upper edges of the rebuilt blocks, of the blocks of changed cross steps and of the neighbours of blocks whose components changed are listed again; the upper graph is labelled again (breadth-first fill) only if a block's components or upper edges changed.
8. **Cells of kept pairs without stored trees (method point 5).** Variant: a search inside the block from one end of the pair, then the tree is walked from the other end.
9. **Tunnels (method point 6).** The walk graph of `path2.rs` holds one position per cell: the ground. The "tunnels" of the map `hills` are trenches open to the sky. So `lgraph.rs` builds positions in layers (layer 0 the highest position of a cell, then each floor below it), and `add_tunnels` digs, on a copy of the map, 10 shallow tunnels (floor 3 levels below the ground, along every 48th row) and 10 deep tunnels (floor 6 levels below, along every 48th column), 150 cells long and 2 levels high, with ramps to the surface at both ends; they cross walls under ground. A step joins two positions of side neighbours whose floors differ by at most one level and whose rooms both hold the higher floor. This step rule for positions under ground is an assumption of this prototype; §6.1 and §5.5 tie tunnel use to unit height, which the prototype does not model.

## Results

Times are median (lowest – highest) of 5 release runs, 512 × 512 hexagonal cells, recorded set of 2026-12-12 07:51–07:58 UTC, every timed run under the lock `/tmp/hx-measure.lock`; other agents built and tested on the same 4 cores during the set (load average 1.0 – 3.2). In the same set, the overlay search of `HX-22` (`routes3 search 32`) took 339.8 ms (330.1 – 408.8) and the block search `hpa` 101.1 ms (96.8 – 105.8).

Two designs carry the result:

- **D1**: one level of blocks of 8 × 8 cells, 16 landmarks, 4 active, search from one end, stored trees.
- **D2**: D1 with the second level of 32 × 32 cells.

**Threshold 1, exactness: pass for every design and variant measured.** The 1,000 searches give 968 routes with the time of Dijkstra's search and 32 searches that both refuse (different areas). After every tick of the 40 ticks, the 25 searches of that tick equal Dijkstra's search (1,000 of 1,000), and after the last tick all 1,000 searches do; the area numbers give the same areas as a labelling of the whole map after every tick. Every route is a chain of allowed steps whose step times sum to the returned time. Designs checked: D1, D2, search from both ends, 8, 32 landmarks and 16 active, hex distance only, cells of kept pairs by search, blocks of 16 and 32. Command: `routes4 check <side> 1 [options]`. One defect was found and corrected before this record: the variant "cells of kept pairs by search" first shared work arrays with the block rebuild and left times in them, so after terrain changes 275 of the 1,000 per-tick searches returned a wrong time; with its own work arrays it is exact, and the test `update_after_terrain_changes_stays_exact` now runs this case.

**Threshold 2, speed: fail.**

| Design | 1,000 searches, ms | Nodes closed per search | Threshold |
|---|---|---|---|
| D1 | 543.4 (509.8 – 618.0) | 2,094.7 | ≤ 94.4 |
| D2 | 181.8 (164.5 – 189.2) | 437.1 | ≤ 94.4 |
| D1 from both ends | 565.1 (553.2 – 631.2) | 2,038.0 | |
| D1, 16 of 16 landmarks active | 523.7 (474.4 – 575.7) | 1,778.4 | |
| D1, 32 landmarks, 8 active | 451.9 (442.1 – 503.5) | 1,550.2 | |
| D1, 8 landmarks | 612.5 (596.0 – 691.4) | 2,624.5 | |
| D1, hex distance only (no landmarks) | 1,442.6 (1,435.6 – 1,592.9) | 7,146.4 | |
| One level of 16 × 16 | 276.5 (273.4 – 307.4) | 958.0 | |
| One level of 32 × 32 | 212.5 (204.9 – 233.0) | 349.6 | |

D2 costs 1.93 times the threshold, D1 5.8 times.

**Threshold 3, upkeep per tick: fail for every design measured.**

| Design | ms per tick (mean of 40 ticks) | Largest tick, ms | Landmark values lowered per tick |
|---|---|---|---|
| D1 | 0.496 (0.478 – 0.597) | 4.07 (3.95 – 5.03) | 1,140 |
| D1, 8 landmarks | 0.370 (0.343 – 0.536) | 1.74 (1.48 – 2.37) | 289.5 |
| D2 | 15.34 (14.65 – 16.24) | 21.09 (19.92 – 25.75) | 1,140 |
| One level of 16 × 16 | 1.230 (1.165 – 1.556) | 2.92 (2.68 – 5.65) | 478.3 |
| One level of 32 × 32 | 4.377 (4.163 – 6.247) | 5.87 (5.49 – 9.29) | 138.1 |
| Threshold | ≤ 0.35 | | |

Parts per tick, timed apart (`routes4 tick_parts`): D1: rebuild of blocks and cross steps 0.283 ms (0.235 – 0.365), area numbers 0.095 ms (0.074 – 0.110), landmark propagation 0.270 ms (0.193 – 0.275). D2 adds the second level: 14.12 ms (12.03 – 15.50) per tick, which rebuilds at least the 5 large blocks of the 5 changes, so at most about 2.8 ms per large block. The upper graph of the area numbers was labelled again in 5 of the 40 ticks; one such labelling costs 0.48 ms (0.36 – 0.53). The parts were timed in separate runs on a loaded machine, so their sum differs from the mean per tick.

**Point 4, memory (D1):** overlay 19,569,768 bytes, of which stored trees 6,372,672; landmark values 8,388,608 (16 × 4 bytes × 131,072 node numbers; with 8 landmarks 4,194,304); area numbers 1,048,576; work arrays of one search 3,148,464; walk graph 1,849,372. D2 adds 1,758,160 bytes of second-level pairs and 15,586,304 bytes of second-level trees. The overlay of D1 has 99,573 boundary positions and 500,520 kept pairs.

**No design passes points 1, 2 and 3 together (point 5): fail.** D1 is 5.8 times over the search threshold and 1.4 times over the upkeep threshold (1.06 times with 8 landmarks, where the search is 6.5 times over). D2 is 1.93 times over the search threshold and 44 times over the upkeep threshold.

## Results reported without threshold

**Mix of searches per tick** (counted as stated before the measurement; short searches: `routes4 short`, 1,000 pairs at most 40 steps apart):

| Design | Short search, ms per 1,000 | Mix A, ms per tick | Mix B, ms per tick |
|---|---|---|---|
| D1 | 38.6 (37.6 – 40.4), 96.1 nodes closed | 5.6 × 0.0386 + 2.4 × 0.5434 = 1.520 | 0.152 |
| D2 | 33.8 (33.1 – 41.1), 59.7 nodes closed | 5.6 × 0.0338 + 2.4 × 0.1818 = 0.625 | 0.063 |

**Search after the 200 terrain changes:** D1 532.3 ms (526.3 – 559.8), 2,131.4 nodes closed; D2 177.3 ms (174.7 – 186.8), 444.1 nodes closed. The landmark values, lowered by the propagation, are lower bounds after the changes; the search closes 1.7 % more nodes than on the unchanged map.

**Tunnels.** The prototype's walk graph of `HX-01` and `HX-22` holds no positions under ground. On the map with tunnels (3 layers, 2,756 positions under ground), D1 equals Dijkstra's search over the same positions in all 1,000 searches of the route scenario and in all 1,000 searches of seed 37 with one end under ground (927 reach, 73 both refuse). 1,000 searches cost 662.3 ms (619.9 – 726.9) between surface cells and 658.5 ms (633.4 – 805.7) with one end under ground; overlay 83,190,840 bytes and landmark values 33,554,432 bytes, because every block keeps slots for 3 layers. None of the 968 routes of the route scenario became faster through these tunnels (the walls of `hills` have a gap every 24 cells).

**Stored routes (method point 5).** Without stored trees the overlay of D1 needs 13,197,096 bytes instead of 19,569,768 (6,372,672 less); finding the cells of each kept pair by a search inside its block raises the time of 1,000 searches from 543.4 ms to 674.1 ms (663.0 – 717.9) for D1 and from 181.8 ms to 332.9 ms (312.4 – 377.0) for D2.

## Where the time goes

**The search closes a wide band of nodes, and on hills a better estimate cannot narrow it.** At the start of a search, the estimate reaches on average 89.4 % of the fastest symmetric time with the hex distance and 96.8 % with 16 landmarks (97.1 % with 32; 200 searches, `routes4 bounds 8 1`). Two altered copies of the map separate the causes (`routes4 bounds_flat`, `bounds_nowalls`, untimed):

| Map | Hex distance estimate | Landmark estimate | Nodes closed per search (D1) |
|---|---|---|---|
| `hills` | 89.4 % | 96.8 % | 2,094.7 |
| All ground at one level, walls kept | 98.3 % | 99.2 % | 689.7 |
| Hills kept, no walls | 93.3 % | 98.3 % | 2,139.9 |

Without walls the landmark estimate is better (98.3 %) and the search still closes as many nodes. On hills many routes between two cells differ in time by less than 1 or 2 %, because a detour over a gentler slope costs almost the same as the direct route. An A* search closes every node whose time from the start plus its estimate lies below the fastest time; with a remaining error of 1 – 2 % that is a band some tens of cells wide along a route of about 300 cells (an estimate from the geometry of the band; the width was not measured). Search from both ends does not narrow it either (2,038 against 2,095 nodes). Fewer nodes per cell of the band help: the second level (D2) cuts the nodes closed to 437, and one level of 32 × 32 to 350, but both levels cost too much to keep up to date.

**Cost per node.** D1 spends about 260 ns per closed node (7.3 edges, 2.4 entries to the open list per closed node); a call-count profile (`valgrind --tool=callgrind`) puts about 27 % of the instructions in the search loop, about 22 % in the binary heap and its comparisons, and about 15 % in reading edges. D2 spends about 420 ns per closed node, because each second-level node has more kept pairs (3,995 edges checked per search) and the cells of a route pass through two levels of trees.

**Upkeep.** The rebuild of one block of 8 × 8 cells costs about 0.06 ms (24 searches inside the block from its boundary positions); a tick rebuilds 5 blocks. The second level needs, for each changed large block, one search from each of its upper boundary positions (a block of 32 × 32 cells has 59.5 boundary positions on average, `HX-22`) over its 448 first-level slots: at most about 2.8 ms per large block. Landmark propagation lowers 1,140 values per tick with 16 landmarks and 290 with 8: every terrain change of one level makes some step faster (see the facts below), and a faster step lowers the times to a landmark of every node whose route to it uses that step.

**Next change to measure.** The search needs the node density of the second level (D2, 437 nodes closed, 1.93 times the threshold at 420 ns per node), and the second level's upkeep must fall from 14.1 ms to well under 0.35 ms per tick. Candidates, in this order: (1) after a change, search again only from the upper boundary positions whose stored tree uses a changed first-level pair or could use a faster one (a check of each changed pair against the tree's stored times), instead of from all about 60; (2) a second level of 16 × 16 cells (2 × 2 blocks: about 44 upper boundary positions over about 96 first-level nodes per large block); (3) a bucket queue in place of the binary heap in the search and in the second-level rebuild. Each must keep threshold 1.

## Facts found outside the thresholds

1. **A raised cell can make routes faster.** Method point 1 of `docs/tasks/HX-25.md` states that a change that makes steps slower, "a wall built, ground raised", keeps every stored time a valid lower bound. A wall built removes steps and does keep it. Raising the ground of one cell by one level makes every step out of that cell toward a neighbour at the new height faster (flat instead of up) and, for a cell in a dip one level below its neighbours, the crossing faster: up and down cost 2 × S1 = 2.236 flat steps, two flat steps cost 2. Lowering a cell on a bump one level above its neighbours does the same. So every change of one level can lower times, and this prototype runs the landmark propagation after every change; the checks above confirm the estimate stays a lower bound.
2. **Symmetric times halve the landmark values.** Because the time from a to b equals the time from b to a plus ONE × (floor of b − floor of a), one stored value per landmark gives the bounds for both directions, and the stored pair times of a block need one value per pair.
3. **The full labelling of the upper graph costs 0.48 ms**, more than the whole upkeep threshold, but it is needed only when a block's components or upper edges change (5 of 40 ticks here); the mean per tick of the area numbers is 0.095 ms.

## Commands

From `prototypes/HX-01`, after `cargo build --release`: `flock /tmp/hx-measure.lock target/release/routes4 <scenario> <side> 5 [options]` with scenario `search`, `tick`, `tick_parts`, `after`, `short` (side 8; 16 and 32 for `search` and `tick`) and options `upper=4`, `both`, `active=16`, `k=32 active=8`, `k=8`, `hex`, `search_routes`; `flock /tmp/hx-measure.lock target/release/routes4 tunnels 8 5`; untimed: `routes4 check <side> 1 [options]`, `routes4 bounds 8 1`, `routes4 bounds_flat 8 1`, `routes4 bounds_nowalls 8 1`. Comparison: `flock /tmp/hx-measure.lock target/release/routes3 search 32 5`, `flock /tmp/hx-measure.lock target/release/hx-01 hpa hex 512 5`. Tests: `cargo test --release --test routes_fast`; build for the server target: `cargo build --release --lib --target aarch64-unknown-none`.
