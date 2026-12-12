# Hexagonal cells against square cells: measured cost

This report measures whether a world of hexagonal cells costs the server more time and memory than the present world of square cells. Task `HX-01` writes it with the prototype `prototypes/HX-01/`. The decision of `docs/hex-switch-plan.md` rests on it.

## Thresholds, fixed before any measurement

These thresholds were written and committed before the prototype ran. They are not changed after the numbers are known.

1. **Ratio per scenario.** For each of the five scenarios below, the hex grid's result divided by the square grid's result is at most 1.5. Time scenarios compare the mean of the measured runs. The memory scenario compares bytes per map and bytes per cell of a snapshot. The determinism scenario passes only if every run of both grids gives the same final state hash, run to run.
2. **Speed at the largest map.** The server steps at least 20 times faster than real time (§19.4). At 20 ticks per second that is a mean of at most 2.5 ms per tick (`PLAN.md` Part 1.3). On the largest map, which is 512 cells on each side (§3.2, row "Map size" of §23, provisional), the hex grid's per-tick cost of the three time scenarios together must stay at or below 2.5 ms. The per-tick cost of each scenario is counted as follows, fixed before measuring:
   - water: the mean time per tick, with water updated in every 4th tick (`sim.slow_update.interval`, §19.4);
   - routes: the time of 1,000 route searches divided by 20, that is 1,000 searches in every second of play;
   - sight: the time of one full sight computation of 2,000 observers, counted in every tick.
   Each counting is chosen to overstate the per-tick cost: no rule of the GDD asks for 1,000 new routes per second or for sight of every observer in every tick.
3. **Result.** Go only if every ratio of point 1 passes and point 2 passes. Otherwise no-go.

## Scenarios

1. Water flow on a 512 × 512 map for a fixed number of ticks, with one source and a basin.
2. Route search for 1,000 units between random cells on a map with walls and tunnels, with the node limit `unit.route.node_max` of `spec/U2-movement.md`.
3. Sight and line of sight for 2,000 observers.
4. Memory per map, and snapshot size per cell.
5. Determinism: the same recorded run twice per grid, and the build for `aarch64-unknown-none` without the standard library.

Both grids hold the same number of cells, so a cell of each grid covers the same area of ground.

## Machine and build

| Property | Value | Source |
|---|---|---|
| Processor | Intel(R) Xeon(R) Processor @ 2.10GHz, 4 cores, a shared virtual machine | `lscpu` |
| Memory | 16,087 MiB | `free -m` |
| Rust | rustc 1.97.0 (2d8144b78 2026-07-07), pinned by `rust-toolchain.toml` | `rustc --version` |
| Profile | `cargo build --release` of the standalone crate `prototypes/HX-01` (optimisation level 3, no debug information, abort on panic) | `prototypes/HX-01/Cargo.toml` |

Commands: `cd prototypes/HX-01 && sh measure.sh > results.txt && python3 summarize.py results.txt`. The raw output is `prototypes/HX-01/results.txt`. Each time scenario ran 5 times on each grid. No other measurement ran on the machine at the same time; load from outside this session cannot be excluded.

## What the prototype computes

Both grids store a map of 512 × 512 cells row by row, each cell a column of 15 levels held as 16-bit masks (§3.1, §3.2). The hex grid uses pointy-top hexagons in "odd-r" offset coordinates: odd rows are shifted half a cell to the right. Both grids hold the same number of cells, so each cell covers the same ground. The library `src/lib.rs` uses whole numbers only, `Vec` and `BinaryHeap` only, and no standard library. The values `unit.route.node_max` (20,000), `unit.route.estimate_weight_percent` (110), `sim.slow_update.interval` (4) and `terrain.level.min`/`terrain.level.max` are read from `spec/params.toml` at start.

- **Water.** Candidate C "connected body" of task `PP2-01` (`docs/measurements/PP2-01.md`), made independent of the grid. A cube's faces are its side neighbours at its level (square 4, hex 6) and the cubes above and below (2). Map: stone with its top at level -1; a basin 128 × 128 cells, 4 levels deep, in the middle; a full reservoir 64 × 64 cells, 3 levels deep, open toward the basin; one spring of 20 cubes per update on the far rim. 1,200 ticks (60 s), water updated every 4th tick. Every run checks that the water volume equals the start volume plus the spring's inflow.
- **Routes.** A* over surface cells. A step may rise or fall 1 level; 2 or more is a cliff. Uphill a step takes 1.618 times its flat time, downhill 0.618 times. Square: 8 neighbours, a diagonal step of length √2 (raw 92,682 in 16 fraction bits) that needs both side cells it passes between (U-MOVE.006 (d)), octile estimate. Hex: 6 neighbours of length 1, hex-distance estimate. Map: hills between levels -3 and +5 from a 16-cell lattice; walls every 64 cells in both directions with a gap every 24 cells; a tunnel along every 40th row. 1,000 random pairs of open cells, the same pairs (by column and row) on both grids.
- **Sight.** 2,000 observers on random cells, 8 players, base radius 5, 6, 7, 8 or 10 cells, eye 1 level above the ground. An observer sees a cell if the cell's centre lies within R0 + h cell widths (§10.6) and no ground on the straight line between them rises above the sight line. Square: Bresenham's line. Hex: the cube-coordinate line of Red Blob Games, done in whole numbers. A cell width of the hex grid is the distance between the centres of two side neighbours.
- **Memory.** Bytes per cell of the terrain state, the water rule's work arrays and the route search's work arrays; bytes of one snapshot entry of a changed cell.

## Results

Times are "mean (lowest run – highest run)" of 5 runs, in ms.

| Scenario | Square | Hex | Hex / square | Threshold 1 (≤ 1.5) |
|---|---|---|---|---|
| 1. Water, mean per tick | 0.1014 (0.0989 – 0.1036) | 0.1248 (0.1226 – 0.1267) | 1.23 | pass |
| 2. Routes, 1,000 searches | 1,361.8 (1,313.6 – 1,392.5) | 1,263.6 (1,222.4 – 1,314.7) | 0.93 | pass |
| 3. Sight, 2,000 observers | 18.15 (17.51 – 18.91) | 40.68 (39.54 – 42.65) | 2.24 | **fail** |
| 4. Memory per map | 38,010,880 bytes (145 per cell) | 38,010,880 bytes (145 per cell) | 1.00 | pass |
| 4. Snapshot entry of a changed cell | 9 bytes | 9 bytes | 1.00 | pass |
| 5. Determinism | 1 state hash in 5 runs, each scenario | 1 state hash in 5 runs, each scenario | — | pass |

Work done, from the same runs:

| Scenario | Square | Hex |
|---|---|---|
| Water cubes moved in 300 updates | 25,600 | 25,170 |
| Routes that reached their goal within 20,000 closed places | 851 of 1,000 | 824 of 1,000 |
| Places closed by 1,000 searches | 7,092,274 | 7,448,289 |
| Line-of-sight tests | 467,115 | 556,752 |
| Cells marked visible | 316,202 | 348,202 |

**Build without the standard library.** `cargo build --release --lib --target aarch64-unknown-none` passes. The binary was not run on a 64-bit ARM processor, because no such machine is available to this session; the determinism check therefore covers x86-64 only.

**Speed at the largest map (threshold 2).** Per-tick cost by the counting fixed above:

| Part | Square, ms per tick | Hex, ms per tick |
|---|---|---|
| Water | 0.101 | 0.125 |
| Routes: 1,000 searches ÷ 20 | 68.09 | 63.18 |
| Sight: full computation | 18.15 | 40.68 |
| Total | 86.3 | 104.0 |
| Against 2.5 ms | **fail** | **fail** |

## Result

**No-go.** Threshold 1 fails for sight (2.24 against 1.5). Threshold 2 fails on both grids (hex 104.0 ms per tick against 2.5 ms).

What the two failures say, so that a later decision can use them:

- **Threshold 2 fails for the square grid as well**, at 86.3 ms. The counting fixed before the measurement assumed 1,000 route searches in every second and a full sight computation of 2,000 observers in every tick; routes alone then cost 63 to 68 ms per tick on either grid. This counting is far heavier than the workload of task `PP2-02` (2,400 units, 100 terrain changes per second, `docs/measurements/PP2-02.md`), by which the square grid passes. The failure therefore says that the counting cannot tell the grids apart, not that hex is slower. It still decides this task, because the threshold may not change after the numbers are known.
- **Sight on hex costs 2.24 times sight on square.** Three causes add up. (a) With the same cell count, a hex cell width (centre to centre) is 1.075 times a square cell width, so a radius of R cells covers 1.155 times the ground and 1.19 times the line tests (556,752 against 467,115). (b) A hex line between two cells has up to 1.155 times the steps of a square line of the same length, because a hex distance counts steps along three axes. (c) Each hex line step updates three running coordinates and converts axial to offset coordinates; a Bresenham step updates two. (a) is a rule consequence: the GDD's radii in cells would cover more ground on hex. (b) and (c) are costs of this implementation; a table of precomputed lines per offset, the same for both grids, would remove most of (c). Neither was tried, because changing the prototype after seeing a failure would select a favourable result.

**First version of the hex line.** The first run computed each hex line step with three 64-bit divisions, while the square line used additions only. That made the comparison unequal, so the hex line was rewritten without divisions before the results above were taken. Both versions mark exactly the same cells (state hash `34e8733fbcd03e2f` in both). First-version times, runs 1 to 4: square 20.4 – 22.1 ms, hex 52.6 – 57.5 ms, ratio about 2.6.

## Values not measured

- The owner's PC and the machine of the automated build were not measured.
- No run on `aarch64`; only the build.
- Soil slides with one neighbour type (§6.3) were not measured. The pile rule on hex checks 6 neighbours against 8 on square, so it does fewer checks per slide.

# Second measurement (owner's order of 2026-12-12)

After the first result the owner asked for the code to be reworked with the methods that strategy games already use for sight and route search on large maps, and for the measurement to be repeated. This section was written and committed before any code of the second measurement ran. The first measurement and its no-go stay above, unchanged.

## What changes in the prototype, for both grids alike

1. **Sight: one comparison per cell.** In place of walking the whole line from the observer to every cell, the cells around an observer are visited in order of their distance in steps from it. Each cell keeps the steepest slope toward any ground between it and the observer (its horizon), which it takes from its predecessor: the cell before it on the straight line from the observer. A cell is visible if its own slope is not below its predecessor's horizon. The order and the predecessors are computed once per grid, and per row parity on the hex grid, as tables of offsets. This is the method of viewshed algorithms such as XDraw (Franklin and Ray, 1994; unverified until the research of this task reads it). A cell's result can differ from the exact walk of measurement 1 where the line to its predecessor differs from the line to the cell; the report states the share of cells that differ.
2. **Routes: no search toward an unreachable goal, and cheaper steps.** Every cell gets the number of its connected area of walkable cells, computed once per map; a search between two areas is refused at once. Neighbour index offsets are precomputed, the map has a border of closed cells so that no step checks the edge, and the open list holds one 64-bit key per entry.

## Thresholds of the second measurement

1. **Ratio per scenario:** as in the first measurement, hex divided by square at most 1.5 in each of the five scenarios.
2. **Speed at the largest map:** hex per-tick cost of water, routes and sight together at most 2.5 ms on 512 × 512 cells (§19.4). The counting is taken from rates the GDD and task `PP2-02` state, and still overstates them:

   (Note added by the correction of review `HX-03`, difference D4: the counting below is unchanged. The claim that it overstates the rates holds for routes only. For sight it is not shown, because the route line counts 2,400 units and the sight line 2,000 observers; see "Second measurement: result", fact 2.)
   - water: mean per tick, as before;
   - routes: 8 full route searches per tick. Task `PP2-02` gives each of 2,400 units (8 players at the population target of 300, §9.2) a new order every 15 s on average: 160 orders per second, 8 per tick. Each order is counted as a full search between two random cells anywhere on the map, although `PP2-02` sends 70 % of orders less than 40 cells and lets units of a group share one route;
   - sight: the time of a full computation for 2,000 observers multiplied by 300/2,000. A unit moves at most 0.1 cell per tick (§10.5, §19.4), so a moving observer changes cell at most once in 10 ticks: at most 200 of 2,000 observers per tick. Up to 100 more are counted for the 5 terrain changes per tick of `PP2-02`.
3. **Result:** go only if every ratio passes and point 2 passes.

## Second measurement: what was built

Commands: `cd prototypes/HX-01 && sh measure2.sh > results2.txt && python3 summarize2.py results2.txt`; raw output `prototypes/HX-01/results2.txt`. Same machine, compiler and map as the first measurement. Both grids run the same code; only the neighbour tables differ.

- **Sight, one comparison per cell** (`src/sight2.rs`), as fixed above, with two further bounds that keep the result exact: (a) an observer visits cells only out to R0 plus its eye minus the lowest ground of the 16 × 16 blocks around it (§10.6: h is never larger), and (b) an observer farther from the map edge than its reach uses precomputed index offsets and needs no edge check. Both bounds left the visible cells unchanged (the same state hash before and after each).
- **Routes, hierarchical search** (`src/hpa.rs`, HPA*, Botea, Müller and Schaeffer 2004; the paper could not be read from this session, its link answers 404, so the method is stated in the code in full). The map is split into blocks of 16 × 16 cells. Each unbroken run of crossing steps between two neighbouring blocks, split where a block holds separate areas, gives one crossing node pair. Within each block the cheapest route between every two of its nodes is stored. A search runs over this graph (6,248 nodes on hex, 9,372 on square), then copies the stored routes and searches only inside the start and goal blocks. The area numbers of the cells refuse searches between unconnected areas. The flat search with the changes listed above (`src/path2.rs`) was also measured: 657 – 746 ms on hex and 957 – 1,035 ms on square for 1,000 searches, which is not enough for 8 searches per tick.

**Deviation from the thresholds of `ba0bbaf`.** Commit `ba0bbaf` ("What changes in the prototype", item 2) fixed the route method before any code ran: the flat search with area numbers, precomputed neighbour offsets, a closed border and 64-bit open-list keys. That method is `src/path2.rs`. By the counting of `ba0bbaf` it costs 5.3 – 6.0 ms per tick on hex and 7.7 – 8.3 ms on square, so it fails threshold 2 on both grids. The hierarchical search `src/hpa.rs` is not named in `ba0bbaf`. It was written after the times of `path2.rs` had been seen and had failed threshold 2. The reason given for it is the owner's order of the second measurement: "research how other RTS and 4X games solve it and solve it properly". The go below therefore rests on a method chosen after a failed result. This is the selection of a favourable result that default 5 of `docs/decisions/2026-12-12-hex-switch-measurement.md` names, and the go does not follow from `ba0bbaf` alone. Both searches were committed together in `ab84564`, 9 minutes after `ba0bbaf`.
- **Not changed:** water and memory layout.

**A defect of the first measurement found here.** The hex line's tie-break nudge was (+1, +1, −2) at a scale of 3 n, so a line could pick a wrong cell, in one checked case the observer's own cell. The cause is the size of the nudge against the scale. Along a line of n steps a coordinate takes values 1/n of a cell apart; when n is odd, a value that is not a tie can lie 1/(2 n) of a cell from a rounding boundary. The nudge of s, 2/(3 n) of a cell, is larger than 1/(2 n), so it moved such values across the boundary. Equal parts on q and r are not the cause: Red Blob Games' implementation page (section 3.2, hex_linedraw, read 2026-12-12) uses (+1e-6, +1e-6, −2e-6). Review `HX-03` confirmed this in a copy of the prototype: (+1, +1, −2) at 1,024 n passes the test below, and both (+1, +1, −2) and (+1, +2, −3) at 3 n fail it. The condition is that each part of the nudge is smaller than 1/(2 n) of a cell. The nudge is now (+1, +2, −3) at a scale of 1,024 n, which meets it, and the test `hex_line_predecessor_is_one_step_nearer` checks every line within 26 cells for both row parities. The first-measurement sight on hex, run again with the corrected line, takes 41.4 – 42.0 ms (state hash `6b2514457a02e74b`), so its no-go stands unchanged.

## Second measurement: results

Times are "mean (lowest – highest)" of 5 runs, in ms, 512 × 512 cells.

| Scenario | Square | Hex | Hex / square | Threshold 1 (≤ 1.5) |
|---|---|---|---|---|
| 1. Water, mean per tick | 0.1052 (0.0970 – 0.1270) | 0.1538 (0.1432 – 0.1688) | 1.46 | pass |
| 2. Routes, 1,000 hierarchical searches | 147.6 (125.2 – 168.9) | 94.4 (87.2 – 103.0) | 0.64 | pass |
| 3. Sight, 2,000 observers | 8.52 (8.22 – 8.96) | 8.88 (8.62 – 9.65) | 1.04 | pass |
| 4. Memory per map | 49,020,928 bytes (187 per cell) plus 631,444 stored route cells (2.5 MB) | 49,020,928 bytes (187 per cell) plus 276,354 stored route cells (1.1 MB) | 0.97 | pass |
| 4. Snapshot entry of a changed cell | 9 bytes | 9 bytes | 1.00 | pass |
| 5. Determinism | 1 state hash in 5 runs, each scenario | 1 state hash in 5 runs, each scenario | — | pass |

The water ratio 1.46 is that of the recorded set. The run of review `HX-03` gave 1.526, which fails threshold 1 (see "Water spread"). The memory ratio counts each stored route cell as 4 bytes: (49,020,928 + 1,105,416) / (49,020,928 + 2,525,776) = 0.972.

Work done and quality:

| Value | Square | Hex |
|---|---|---|
| Routes found (goal in the same connected area, 968 of 1,000 pairs) | 968 | 968 |
| Routes found by the flat search with the node limit, first measurement | 851 | 824 |
| Route time against the fastest route (flat search, no limit, exact estimate): mean / worst | 1.043 / 1.324 | 1.064 / 1.327 |
| Places closed by the searches inside blocks / graph nodes closed, 1,000 searches | 2,584,789 / 419,305 | 1,861,777 / 333,037 |
| Building the block graph, whole map | 122 – 160 ms | 65 – 80 ms |
| Sight: cells examined | 1,153,516 | 1,087,000 |
| Sight: cells marked visible / by the exact walk of every line | 317,578 / 316,202 | 346,563 / 348,126 |
| Sight: marks that differ from the exact walk | 10,074 (3.2 %) | 17,243 (5.0 %) |

**Water spread.** The water code is the same as in the first measurement, where the ratio was 1.23 (`git diff 93df420 ab84564 -- prototypes/HX-01/src/water.rs` is empty). Three more sets of 5 runs each, outside the measurement and for information only, give 1.36 (square 0.1178 ms, runs 0.0957 – 0.2162; hex 0.1596 ms, runs 0.1339 – 0.2006). Review `HX-03` ran 4 more sets of 5 runs on the same kind of shared machine: 1.526, 1.510, 1.653 and 1.439. Across these 9 sets, water on hex measured 1.23 to 1.65 times water on square. The 5 sets of this task passed threshold 1 (1.23 in the first measurement, 1.46 recorded, 1.36 for the three extra sets together). 3 of the 4 sets of the review failed it. The code did not change, so the spread comes from the shared machine; single hex runs reached 0.2735 ms against a mean of 0.19 ms. 8 face neighbours against 6 predict 1.33. The thresholds fix no rule for repeated sets. Water costs about 0.19 ms per tick on hex at 512 cells, 8 % of the 2.5 ms limit.

**Speed at the largest map (threshold 2):**

| Part | Square, ms per tick | Hex, ms per tick |
|---|---|---|
| Water | 0.105 | 0.154 |
| Routes: 8 searches | 1.180 | 0.755 |
| Sight: 300 of 2,000 observers | 1.278 | 1.332 |
| Total | 2.564 | 2.241 |
| Against 2.5 ms | fail | **pass** |

## Second measurement: result

**Go for the recorded set and the later route method only.** In the recorded set every ratio is at most 1.5 and the hex total is 2.241 ms against 2.5 ms, by the counting of `ba0bbaf`. Two facts found after the recorded set restrict this go:

- Water failed threshold 1 in 3 of the 4 sets of review `HX-03` (see "Water spread"). The go holds for the recorded set only.
- The route method that passes threshold 2 is not the method fixed in `ba0bbaf`, which fails it (see "Deviation from the thresholds of `ba0bbaf`").

Whether to switch on these facts was for the owner to decide. The owner ordered the switch on 2026-12-12 (`docs/decisions/2026-12-12-hex-switch.md`, section 1); that order was given before the facts of review `HX-03` were known, and section 5 of that file records them.

Further facts limit what the result means:

1. **Rebuilding blocks after terrain changes is not in the counted total.** A terrain change alters the stored routes of the block that holds it. Building the whole graph takes 0.063 – 0.078 ms per block on hex and 0.119 – 0.156 ms on square in this task's runs, and 0.072 – 0.103 ms per block on hex in the review run. Five changes per tick (`PP2-02`), each in another block, add at least 0.36 ms on hex and 0.68 ms on square, counting one block per change; with the review's block times, up to about 0.5 ms on hex. A change at a block's edge also changes the crossing nodes that the block shares with its neighbour, so the neighbour is rebuilt as well (`src/hpa.rs`, line 11), and the cost is then larger. The hex total is therefore at least 2.60 ms and the square total at least 3.24 ms, both above 2.5 ms. This cost was not foreseen when the counting was written. It concerns both grids; hex needs fewer nodes per block and rebuilds faster.
2. **The counting overstates routes; it does not overstate sight.** It counts 8 full searches between random cells per tick, where `PP2-02` sends 70 % of orders less than 40 cells and lets the units of a group share one route. The sight line counts 2,000 observers, but the route line counts 2,400 units (§9.2). With 2,400 moving units, at most 240 change cell per tick (§10.5), plus the 100 counted for terrain changes: 340 observers. Towers and buildings also observe (§10.6). With 2,400 units the sight term is 340/2,000 of the full computation, which gives a hex total of 2.42 ms (recorded set) and 2.58 ms (review run, above 2.5 ms).
3. **The sight result is an approximation of the exact line.** 3.2 % (square) and 5.0 % (hex) of the visible marks differ from the walk of every line. If the specification adopts this method, a rule file must state it as the rule of §10.6, or a method with smaller error (a horizon interpolated from two predecessors, as XDraw does) must be measured.
