# One tick with every exact method on hexagonal cells

This report measures whether the server's work of one tick fits the 2.5 ms of §19.4 on the largest map (512 × 512 hexagonal cells), when every part of the tick uses a method that gives the exact result of its rule, all parts run together in one tick loop, and the parts that consist of independent jobs run on 1, 2 or 4 threads. Task `HX-27` writes it with the prototype `prototypes/HX-01/`. It continues `docs/measurements/hex-tick-fit.md` (task `HX-21`), which added parts that were measured one at a time and used approximate route and sight methods.

Terms used here:

- A **cell** is a hexagonal column of the map (§3.2); a **prism** is the volume of one cell at one level (`docs/decisions/2026-12-12-hex-switch.md`, section 2).
- A **tick** is one step of the simulation, 1/20 s of game time (§19.4, `sim.tick.rate`).
- An **entity** is a unit in the sense of §10.1: a soldier unit of 1 to 6 soldiers, a worker or a spy. Each entity walks, sees and chooses targets as one body.
- An **exact method** gives the result that the rule states in every case, not an approximation of it; a method that computes again only what a change can have altered is exact if its result equals a full computation.
- A **job** is a part of the work of one rule that reads the state and writes only its own output (§19.4, "Parallel jobs write separate data"). The **thread count** N is the number of threads that run the jobs: the main thread and N − 1 further threads.
- A **part** is one of the six timed pieces of the tick listed below.
- The **tick time** is the time on the clock from the start of the first part of a tick to the end of its last part.

## Cases, fixed before any measurement

Everything in this file down to the section "What was built" was written and committed before any code of this task ran. None of it is changed after the numbers are known.

Six cases: every combination of

- **entities** 2,400 and 1,000, and
- **thread count** N = 1, 2 and 4,

on the map of 512 × 512 cells. Each run computes 100 ticks of warm-up, which are not timed into the result, and then 600 measured ticks (30 s of game time).

**Entity counts.** The population is 300 per player and 8 players (§9.2). Population counts one per soldier, worker and spy, and a combined unit counts as its number of soldiers (§4.4, §9.2). The two counts are two rows of the table of `hex-tick-fit.md`, with its placement code `Population::mix`:

| Entities | Per player | Workers and spies | Soldier units | Soldiers per unit | Assumption |
|---|---|---|---|---|---|
| 2,400 | 300 | 100 | 200 | 1 | No soldier is merged: the largest entity count that population 300 allows, the worst case. |
| 1,000 | 125 | 50 | 75 | 3 or 4 (50 units of 3, 25 of 4: 250 soldiers) | Soldiers fight in units of 3 and 4; by §4.4 these 75 units count as 250 population. One third of the population as workers and spies, and one spy in every 10 of them, are assumptions of `HX-21`, not rules of the GDD. |

Range \(4.6+0.4\,n\) cell widths for a soldier unit of n soldiers (§10.2), 5 for a worker or spy; base sight radius \(R_0 = 5.6+0.4\,n\) rounded up to whole cells for a soldier unit, 5 for a worker, 10 for a spy (§10.6), as in `hex-tick-fit.md`.

## Workload, fixed before any measurement

**Map.** The hilly map `terrain::hills` of the earlier measurements (512 × 512 cells, seed 7, 15 levels from `spec/params.toml`), with water added:

- **Lakes.** 4 lakes of 48 × 48 cells, with their top-left cells at (column, row) (104, 104), (360, 104), (104, 360) and (360, 360). With L the lowest ground (level index of the lowest open prism above the solid ones) over the cells of a lake and the ring of cells around it, every cell of the lake gets its ground at L − 3 and full prisms at L − 3, L − 2 and L − 1: 3 levels deep, full to the brim, and closed on every side.
- **Springs.** 2 inflow sources (W-WATER.006) of 20 prisms per water update, at lakes 1 and 2 (the first two of the list): each in the cell east of the lake's middle row, (column 152, row 128) and (408, 128), at the level of that cell's ground (the first open prism above it). The water of a spring flows over the lake, raises it and leaves over its lowest rim.
- **Placement.** The entities are placed by `Population::mix` (seed 21) on a copy of the map in which the lake cells are blocked, so that no entity starts in a lake.

**Terrain changes.** 5 per tick (100 per second, task `PP2-02`), drawn with seed 29. Change j of tick t (j = 0 to 4, ticks counted from the first warm-up tick) lies within 8 cells (hex distance) of a randomly drawn entity if 5t + j is even, and at a random cell of the map otherwise. A change raises or lowers the ground of its cell by one level, each with even chance. A cell is drawn again if it holds a wall or building, if its ground after the change would lie below level index 3 or above level index 13, or, for a raise, if the prism that the raise fills holds water (W-WATER.005 would then move that water; this scenario leaves that rule out). Each change sets `water.changed` of its cell (W-WATER.017).

**Orders.** The 120 groups of `Population::mix` (15 per player) are the groups of commands. In tick t, ⌊(t+1)·120/300⌋ − ⌊t·120/300⌋ groups, each drawn at random (seed 43), receive a move order: each entity then receives an order every 15 s on average, the rate of `PP2-02`. In addition, group g receives one order in warm-up tick ⌊g·100/120⌋, so that the measured ticks start with walking entities. The goal of an order is, with chance 70 %, a cell at hex distance 1 to 40 from the cell of the lead entity of the group (the entity with the lowest identifier), and otherwise any cell of the map (`PP2-02`: 70 % of orders under 40 cells); a goal cell that holds a wall or building, or lies outside the map, is drawn again.

## The parts of a tick, fixed before any measurement

The tick runs these parts in this order. Each part is timed on the clock; the tick time is timed around all six.

| Part | Work | Threads |
|---|---|---|
| 1. Upkeep | The 5 terrain changes applied to the map and the walk graph, then the upkeep of the exact route overlay of design D1 of `hex-routes-fast.md` (blocks of 8 × 8 cells, 16 landmarks): the overlay of every block that a change touches is rebuilt, the cross steps at the changed cells are computed again, the area numbers in two levels are updated, and the landmark values are propagated. | Block rebuilds as jobs, one job per block; landmark propagation as jobs, one job per landmark. Choosing the blocks, the cross steps and the area numbers on one thread. |
| 2. Routes | The orders of the tick and the route searches of `U-MOVE.018` and `U-MOVE.019`, all with the exact overlay search of D1 (search from one end, 4 active landmarks, stored trees), which always returns the time of a fastest route. For each order, the entities of the group in ascending identifier: the lead entity searches from its cell to the goal; every other entity makes a join search to the place of the lead route at position `unit.route.join_step_count` (8, counted from 1, without the start), or the last place if the route is shorter, and takes the join route followed by the rest of the lead route; if the lead found no route, or its route is empty, every entity searches to the goal itself. An entity that still has an order but no route (its last step was broken off, see part 3) and received no order in this tick searches from its cell to its goal (`U-MOVE.019`). The node limits of `U-MOVE.018` are not applied: the exact search has none. A search that finds no route ends the entity's order. | Lead searches and `U-MOVE.019` searches as jobs, one job per search; then the join searches as jobs. The routes are stored in ascending identifier. |
| 3. Walking | Entity i takes a step in the ticks t with (t + i) mod 10 = 0 (2 cells per second, §10.2, §10.5): it moves to the next place of its route if the walk graph still allows that step; otherwise its route becomes empty and its order stays (`U-MOVE.022`), so that part 2 of the next tick searches again. An entity whose route is used up has reached its goal and its order ends. Several entities may stand on one cell (the occupancy rule `U-MOVE.008` is left out). | 1 |
| 4. Water | In every 4th tick (`sim.slow_update.interval`), the flow of `spec/W2-water.md` version 3: inflow sources (W-WATER.007, W-WATER.008), then only the due bodies (W-WATER.016, W-WATER.019), each formed from the full prisms at the start of the flow, taken in prism order of their first prisms, with receivers, distances, donors and pairs of W-WATER.011 to W-WATER.014. | 1 (W-WATER.009: the flow is not divided into jobs) |
| 5. Sight | The exact line tree of `hex-sight-exact.md` (`sight_tree.rs`). An observer (every entity) is computed again only if it stepped into another cell, or if a terrain change of this tick lies in a cell that its last computation read or that the change brings within its radius \(R_0 + h\). Each computation gives two sets: the cells whose ground it sees (the line from its eye to the cell's ground, `Q-GEN-074` option 2) and the cells where it sees a unit (the line from its eye to the eye of a unit standing there, 1 level above the ground: `Q-GEN-084`, recommended option 1); the radius is \(R_0 + h\) for both. Each player keeps, per cell, the count of its observers that see the ground and the count of those that see a unit there; the new sets of an observer are counted before its old ones are removed, in ascending observer identifier. Fog memory as changes (`fog.rs`, fast method): for every cell whose column changed in this tick (terrain changes and water moves), each player that has seen the cell and does not see its ground keeps the column from before the change, unless it keeps an older one; a cell whose ground comes into a player's sight drops its entry. | Finding the observers to compute, the counts and the fog memory on one thread; the observer computations as jobs, one job per 4 observers. |
| 6. Targets | Per 8 × 8 block and per player, the list of the units of other players within 7 cell widths of the block (method C of `hex-targets.md`), kept up to date for the steps of the tick. The target rule of `Q-GEN-083`, recommended option 2: a unit keeps its target while the target lies within its range (§10.2) and the unit's player sees a unit at the target's cell; otherwise it takes, from the list of its block and player, the nearest unit within its range at a cell where its player sees a unit, of equally near units the one with the lowest identifier, or none. No unit dies in this scenario. Every entity, workers and spies included, chooses a target in every tick. The order of §10.11 (the enemy beaten one-on-one with the most hit points kept) is not modelled; the nearest enemy stands for it, as in `hex-targets.md`. | List upkeep on one thread; the target choice as jobs, one job per 64 entities. |

The threads are started once per run and wait between jobs. The time of handing out jobs and of waiting for the last job lies inside the timed parts.

## Pass condition, fixed before any measurement

1. **Runs.** Each case runs at least 5 times, each run a separate process of the release build.
2. **Per run.** The run's **mean tick** is the mean of the tick times of its 600 measured ticks. Its **99th-percentile tick** is the 594th of the 600 tick times in ascending order. Its **slowest tick** is the largest of them. The mean of each part over the 600 ticks is also reported.
3. **Per case.** The case's mean tick is the median of the mean ticks of its runs, reported with the lowest and the highest run. The 99th-percentile tick and the slowest tick are reported as the median over the runs and the highest run. The parts are reported as the medians of the part means.
4. **Time.** A case passes on time if its median mean tick is at most **2.5 ms** (§19.4: at least 20 times faster than real time at 20 ticks per second). The 99th-percentile tick and the slowest tick have no threshold.
5. **Determinism.** The **state hash** of a run is an FNV-1a hash of 64 bits over, after the last tick: the solid and water prisms of every cell, the counted inflow of each spring, the floor of every position of the walk graph, every landmark value and area number of the overlay, the cell, order and remaining route of every entity, every per-player count of both sight sets, every fog memory entry, and the target of every entity; and, per tick, the time of every route found and the target of every entity. For each entity count, every run with N = 1, 2 and 4 must give the same state hash. A difference in any run fails every case of that entity count, whatever its time.
6. **Exactness.** The tests of the prototype check, on a smaller map, that every method of the tick gives the exact result: the sight counts after the run equal those of every observer computed in full; the routes equal Dijkstra's search over the walk graph; the targets equal those of the target rule applied to every pair of units; the water with only due bodies equals the water with every body due (the every-body probe of `W2-water.md`); the overlay copy used here gives the landmark values and blocks of `alt.rs` after the same changes; and 1, 2 and 4 threads give the same state hash. A failed test fails the result.
7. **Verdict.** A case passes if points 4, 5 and 6 pass. The report states, per thread count, the largest of the two entity counts that passes, and, for each case that fails, the part to change next.

## Quiet machine, fixed before any measurement

Other agents build and test on the same machine (4 cores). Before each timed run, the load average of the last minute (first field of `/proc/loadavg`) must be below 0.5; if it is not, the run waits and checks again, at most once every 60 s. If the machine is not quiet within 3 hours of waiting, the runs are taken anyway and the load before each run is reported. Each timed run holds the lock `/tmp/hx-measure.lock` (`flock`), so that no other agent's timed run overlaps it. The load before each run is reported.

## What was built

Everything above this section was committed in `e4f789f` before any code of this task ran, and is unchanged. The machine: Intel(R) Xeon(R) Processor @ 2.10GHz, 4 cores, a shared virtual machine; rustc 1.97.0 pinned by `rust-toolchain.toml`; `cargo build --release` of `prototypes/HX-01` (code commit `a0bc510`).

Code added to the prototype; no existing module was changed:

- `src/alt_par.rs`: a copy of design D1 of `src/alt.rs`. The overlay, area numbers and landmark values stay in `Alt`; the arrays of one search are in `Work`, one per thread, so that searches run as jobs. The upkeep is split into `plan_update` (blocks to rebuild, cross steps), `block_data` (one block, a job), `install_blocks`, `update_areas` and `repair_one` (the landmark propagation of one landmark, a job). The second level, the search from both ends and the variant without stored trees are left out.
- `src/water3.rs`: the flow of `W2-water.md` version 3 (W-WATER.007, W-WATER.008, W-WATER.009 to W-WATER.019). The existing `src/water.rs` follows candidate C of `PP2-01`, which differs from version 3 in the order of receivers and donors (receiving level, distances); it was therefore not used.
- `src/sight_obs.rs`: one observer of the line tree of `src/sight_tree.rs`, giving both sets (ground, and eye to eye) in one computation, built from the public fields of `LineTrees`.
- `src/tick_exact.rs`: the map of the workload, the tick loop with its six parts, the target lists (a copy of `targets2::Reach8` with a search that takes only units its player sees), the state hash, and the interface `Host` through which the caller runs jobs and reads the clock, so that the library stays without the standard library.
- `src/bin/tick.rs`: the thread pool of `src/tickfit.rs` (copied; started once per run; a waiting thread spins, then yields) and one run of a case: `tick <entities> <threads>`.
- `tests/tick_exact.rs`: the checks of pass condition point 6, on a map of 256 × 256 cells (water and overlay) and the tick loop with 1,000 entities for 80 ticks:
  - the overlay copy, updated block by block and landmark by landmark, holds the same blocks, area numbers and landmark values as `alt.rs` after 40 ticks of 5 terrain changes, and 300 searches give the route times of Dijkstra's search (`lgraph::Reference`) with routes made of allowed steps;
  - water with only due bodies equals water with every body due (every-body probe) after 100 updates with rim cells of the lakes lowered, and the volume is kept;
  - in every tick, every target equals the target rule applied to every pair of units; after the run the sight counts equal every observer computed in full, the union of the observers' sets equals `LineTrees::compute` (ground) and `compute_with(EYE)` (eye to eye) for every player and cell, the fog memory equals full copies kept in every tick for every player and cell, and 200 searches on the changed map give Dijkstra's route times;
  - 1, 2 and 4 threads give the same state hash.
- `measure-tick.sh` (the 5 rounds of the 6 cases, the load check and the lock), `summarize-tick.py`, and the raw output `results-tick.txt`.

`cargo test --release` passes (all tests of the prototype, 3 of them new) and `cargo build --release --lib --target aarch64-unknown-none` passes.

**Deviation: placement of the lakes.** With the lakes at the corners stated above and their cells blocked for the placement, `Population::mix` stops: groups of the battle areas of seed 21 stand where lakes 1 and 3 lie, and a group whose cells all lie in a lake cannot be placed. This was found when the first build ran, before any tick had been timed. The rule used instead (`tick_exact::lakes`): the entities are placed by `Population::mix` (seed 21) on the hills map without lakes, exactly as in `hex-tick-fit.md`; lake k then takes the first corner (c_k + 8 i, r_k + 8 j) around its corner (c_k, r_k) above, in ascending order of max(|i|, |j|), then j, then i, for i and j from −6 to 6, at which the lake with a ring of 8 cells lies inside the map, does not meet an earlier lake with its ring, and holds no start cell of the 2,400 entities of seed 21 (so the map is the same for both entity counts). Lake size, depth, fill and the springs (east of the middle row of the first two lakes) are as stated. No other value of the sections above was changed.

**Runs before the measurement.** Before the timed set, the binary ran without the lock to check that it works: once with 2,400 entities on 1 thread for 20 ticks (it printed a mean of 3.10 ms at a load of 0.74), three times with 1,000 entities on 1, 2 and 4 threads for 60 ticks (only the state hash was read; it was the same), and once each for 2,400 entities on 4 threads and 1,000 entities on 2 threads for the full 700 ticks (output discarded). Nothing above this section and nothing in the code was changed after them.

## Results

The 30 runs (5 rounds of the 6 cases, round 1 of every case, then round 2, and so on) took place from 08:27:45 to 08:35 UTC on 2026-12-12, each under the lock. Before every run the 1-minute load average was below 0.5 (0.18 to 0.45; list per case below), so no run waited past the 3-hour limit. The load that remains comes from the session's own previous run and from other agents' processes; the lock only keeps their timed runs apart.

Times in ms per tick. Mean tick: median of the 5 run means (lowest – highest run). 99th-percentile and slowest tick: median over the runs (highest run). Parts: medians of the part means.

| Entities | Threads | Mean tick | 99th percentile | Slowest tick | Upkeep | Routes | Walking | Water | Sight | Targets | Same state hash | Verdict | Load before the 5 runs |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2,400 | 1 | 3.176 (2.927 – 3.190) | 7.860 (9.265) | 15.151 (15.884) | 0.964 | 0.237 | 0.028 | 0.614 | 1.157 | 0.162 | yes | **fail** | 0.24, 0.21, 0.35, 0.18, 0.26 |
| 2,400 | 2 | 2.803 (2.544 – 3.132) | 7.008 (8.950) | 10.902 (17.794) | 0.819 | 0.200 | 0.031 | 0.644 | 0.944 | 0.165 | yes | **fail** | 0.30, 0.27, 0.40, 0.25, 0.26 |
| 2,400 | 4 | 2.600 (2.479 – 3.368) | 6.322 (10.934) | 10.309 (13.755) | 0.758 | 0.192 | 0.031 | 0.656 | 0.786 | 0.146 | yes | **fail** | 0.30, 0.27, 0.40, 0.25, 0.40 |
| 1,000 | 1 | 2.511 (2.304 – 2.831) | 7.485 (10.192) | 14.225 (24.485) | 1.001 | 0.131 | 0.015 | 0.621 | 0.657 | 0.084 | yes | **fail** | 0.44, 0.21, 0.38, 0.20, 0.40 |
| 1,000 | 2 | 2.167 (2.050 – 2.339) | 6.059 (7.695) | 10.751 (13.595) | 0.809 | 0.117 | 0.015 | 0.633 | 0.517 | 0.077 | yes | pass | 0.44, 0.21, 0.38, 0.20, 0.45 |
| 1,000 | 4 | 1.964 (1.841 – 2.043) | 5.253 (6.899) | 10.855 (11.289) | 0.735 | 0.117 | 0.014 | 0.619 | 0.444 | 0.070 | yes | pass | 0.21, 0.35, 0.18, 0.20, 0.45 |

**Determinism (point 5): pass.** All 15 runs of 2,400 entities give the state hash `b4d31709411fba1b`, all 15 runs of 1,000 entities `f1d853b9269ced18`, whatever the thread count. **Exactness (point 6): pass** (`tests/tick_exact.rs`).

Work per measured tick, the same in every run of an entity count:

| Entities | Orders | Route searches (of them join searches) | Routes found | Blocks rebuilt | Steps (broken off) | Observers computed | Water moves | Bodies formed (prisms) | Units with a target | Fog entries at the end |
|---|---|---|---|---|---|---|---|---|---|---|
| 2,400 | 0.400 | 8.585 (7.283) | 8.252 | 5.04 | 186.3 (0.587) | 272.9 | 28.3 | 2.11 (4,306) | 493.8 | 2,747 |
| 1,000 | 0.400 | 3.507 (2.873) | 3.438 | 5.04 | 82.2 (0.173) | 120.2 | 28.3 | 2.06 (4,344) | 194.3 | 2,834 |

**Largest passing entity count per thread count** (point 7): 1 thread: neither (1,000 entities fail by 0.011 ms, 2.511 against 2.5; the range of the runs crosses 2.5 ms); 2 threads: 1,000; 4 threads: 1,000. 2,400 entities fail on every thread count, by 0.10 ms on 4 threads (2.600).

## Result

**2 of 6 cases pass**: 1,000 entities on 2 and on 4 threads. With every exact method together in one tick loop, the largest map fits the 2.5 ms of §19.4 only if the 2,400 population forms about 1,000 entities (soldiers in units of 3 and 4) and the server runs the jobs on at least 2 threads. 2,400 entities (every soldier alone) fail on 1, 2 and 4 threads.

What the numbers say:

1. **Parts that do not depend on the entity count take 1.4 – 1.6 ms.** Upkeep of the route overlay (0.74 – 1.00 ms) and water (0.61 – 0.66 ms) cost the same with 1,000 and 2,400 entities; together they are more than half of the budget. Upkeep falls from 0.96 – 1.00 ms on 1 thread to 0.74 – 0.76 ms on 4: the block rebuilds and the 16 landmark propagations run as jobs, but the planning, the area numbers and the waiting for the slowest landmark stay. HX-25 measured 0.496 ms for the same upkeep of D1 on 40 ticks of changes at random cells; here half of the changes lie near entities and every change follows the workload of this report; the cause of the difference was not measured.
2. **Sight is the largest part that grows with the entities**: 1.157 ms for 273 observers per tick on 1 thread with 2,400 entities, 0.786 ms on 4 threads. The finding of the observers to compute, the counting and the fog memory stay on one thread.
3. **Routes are small**: 0.19 – 0.24 ms with 2,400 entities, because the units of a group share the lead route and the join searches are short (7.3 of 8.6 searches per tick).
4. **The 99th-percentile tick is 2 to 3 times the mean and lies above 2.5 ms in every case** (5.3 – 7.9 ms; slowest ticks 10 – 24 ms). Water is computed in every 4th tick only, so its mean of about 0.62 ms per tick stands for about 2.5 ms in each water tick (arithmetic from the mean, not timed per tick). The slowest ticks were not attributed to a part: the binary keeps the parts per tick only as means.

**Part to change next.** For 2,400 entities on 4 threads 0.10 ms are missing, and for 1,000 entities on 1 thread 0.011 ms. In order of size:

1. **Water**: spread the flow over the 4 ticks of an update interval, or keep the bodies of the two lakes that the springs keep due instead of forming them again in every update (about 4,300 prisms formed per tick). W-WATER.009 forbids dividing the flow into jobs.
2. **Upkeep**: the landmark propagation and the area numbers (see `hex-routes-fast.md`, "Next change to measure").
3. **Sight**: computing the marking of observers and the fog memory as jobs over map regions.

## Values not measured

- The parts per tick in the slowest ticks; the time of each job.
- Entity counts between 1,000 and 2,400; maps smaller than 512 × 512 cells.
- Deaths, buildings and towers as observers, the order of §10.11 for targets, the node limits of `U-MOVE.018`, the occupancy rule `U-MOVE.008`, displaced water (W-WATER.005), tunnels under ground.
- The reference machine of §19.4 (not known), the owner's PC, a 64-bit ARM processor (only the build for `aarch64-unknown-none` was checked), more than 4 cores.

## Commands

From `prototypes/HX-01`: `cargo build --release`, then `sh measure-tick.sh > results-tick.txt` and `python3 summarize-tick.py results-tick.txt`. One run: `flock /tmp/hx-measure.lock target/release/tick <entities> <threads>`. Tests: `cargo test --release --test tick_exact`; build for the server target: `cargo build --release --lib --target aarch64-unknown-none`.
