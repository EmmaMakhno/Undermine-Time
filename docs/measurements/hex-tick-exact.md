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

## Second run (task `HX-28`, 2026-12-12)

This section measures the six cases again after the water and the upkeep of the route overlay were changed to methods that do less work and give the same state (task `HX-28`). The cases, the workload, the parts of a tick, the pass condition and the quiet-machine rule are those of the sections above, unchanged. Everything above this section is unchanged.

Terms used here, in addition to those above:

- A **body** is a body of water of W-WATER.010: a set of full prisms joined through faces.
- A **receiver** of a body is a dry open prism that is a face neighbour of a prism of the body (W-WATER.011).
- A **witness** is a full prism of a body that is a face neighbour of a prism that left the body since the last water update.
- An **area number** is the number that the overlay gives each component of its upper graph (`alt_par.rs`, "Area numbers in two levels").
- A **seed** is a slot from which the landmark propagation starts (`alt_par.rs`, "Terrain change").

### Profile before the change

Measured on the code of `HX-27` with 2,400 entities on 1 thread, before any change: instruction counts of `valgrind --tool=callgrind` over 100 warm-up and 100 measured ticks, and clock times of the upkeep steps from a temporary timer (load 0.58 at the start; the timer was removed afterwards).

| Part | Finding |
|---|---|
| Water | 42.5 million instructions per water update. Forming the due bodies takes 63 % of them (searching the changed cells and their neighbouring cells, then the flood fill), and receivers, distances and donors the rest. The two lakes with springs, about 7,250 and 7,330 prisms, are due and formed again in every update, although most updates move no prism of them or only whole levels of prisms. |
| Upkeep, area numbers | 0.49 ms per tick. The whole upper graph is numbered again in every tick (201 times in 200 ticks), with an array of 1 MB cleared each time. |
| Upkeep, block rebuilds | 0.29 ms per tick on 1 thread, 0.10 ms on 4 (about 5 blocks per tick, one job per block). |
| Upkeep, landmark propagation | 0.34 ms per tick on 1 thread, 0.17 ms on 4. About two thirds of its instructions go to the seeds: every slot of every rebuilt block and of every changed cross step is a seed, and its edges are tested for every one of the 16 landmarks, although few of these edges changed. |

### What was built

Code commit `3857829`. Code added to `prototypes/HX-01`; the results of the existing modules are unchanged (their tests pass):

- `src/water_keep.rs`: the flow of `W2-water.md` version 4 with the bodies kept between updates (method 1 of the task). Its module comment holds the proofs that the following give the bodies, receivers and moves of the rule.
  - **Bodies.** For each full prism, the body it belongs to; for each body, its prisms level by level and its first prism (W-WATER.015). At the start of a flow, the full prisms of each changed cell are compared with those at the start of the last flow: a prism that became full joins the body of its full face neighbours and joins their bodies into one; a prism that became dry leaves its body. A body can split only where prisms left it. The prisms that left one body fall into groups joined through faces; if the witnesses of every group are still joined, the body did not split, because every path inside the old body between two prisms that stay full passes each group only between two of its witnesses. Small searches (64 prisms from each witness) check this. Otherwise every cut-off part of the old body holds a witness, and the witnesses are sorted into bodies with searches of at most 512 prisms; a part whose search ends becomes a body of its own, and where no search decides, the body is formed again in full by W-WATER.010.
  - **Receivers.** Each body keeps the sorted set of its receivers with the key (receiving level, level, prism) of W-WATER.011. Whether a prism is a receiver of a body depends only on the prism, the prism below it and the bodies of its face neighbours, so after changes only the prisms of the changed cells and their neighbouring cells are computed again, also after the moves of each body within a flow; a prism whose face neighbour changes body is computed again too.
  - **Moves.** A pair with a donor prism makes a move if the donor's level lies above the receiving level of the receiver (W-WATER.014). The receivers come by ascending receiving level and the donors by descending level, so the number of moves at each donor level follows from the count of prisms at that level and the receiving levels alone, without the distances of W-WATER.012. If all prisms of a level move, all of them become dry in any order. The distances are computed (breadth-first from the first receiver) only for the last level that moves when some but not all of its prisms move; the prisms with the largest distances, then the first in prism order, give. The order of the moves of one body changes no entry, no counted inflow and no changed cell.
- `src/alt_par/keep.rs`, a child module of `alt_par.rs` (one line added there), for the upkeep (method 3):
  - **Area numbers kept.** `relabel_upper` numbers the areas in ascending order of their smallest upper node. After a change, only the upper nodes and edges of the listed blocks (the blocks whose upper edges are computed again) changed. If the upper nodes next to the listed blocks fall into the same groups when joined through the old nodes as through the new ones, the areas that lie wholly inside the listed blocks keep their smallest nodes, and every other area keeps its smallest node, then every number stays and only the new nodes of the listed blocks take the numbers of their areas. Otherwise the whole upper graph is numbered again as before.
  - **Fewer seeds.** The landmark propagation lowers a value only to make an edge feasible and stops when every edge is feasible; its result is the largest set of values that is feasible on every edge and nowhere above the values before the change, whatever the order of the seeds. So only the slots that have a new edge or an edge with a shorter time than before need to be seeds. The propagation stays one job per landmark, with all changes of the tick in one propagation per landmark, as in `HX-27`.
- `src/tick_exact.rs`: `Config::fast` selects the new water and upkeep; `src/bin/tick.rs` takes `fast` as a further argument and prints the new counts. `measure-tick.sh` takes `MODE=fast`; `summarize-tick.py` prints the new counts.
- `tests/tick_fast.rs`:
  - the kept bodies give, after every one of 200 water updates on the map of 256 × 256 cells with lakes, springs, lowered rims and ground raised and lowered next to the water, the same water and counted inflows as `water3.rs` with due bodies only and with every body due (the every-body probe); every tenth update the kept bodies and receiver sets equal those formed from scratch; bodies split and were formed again in full, and distances were computed;
  - the tick loop on 256 × 256 cells with 1,000 entities, fast against the methods of `HX-27`, for 120 ticks: after every tick the water, counted inflows, walk graph, area numbers, landmark values, cross steps and every block are equal, the water equals that of the every-body probe, and every 4th tick the kept bodies equal those formed from scratch; area numbers were kept in some ticks and numbered again in others; after the run the blocks, cross steps and area numbers equal a full rebuild of the overlay (`Alt::new`) on the changed map; 1, 2 and 4 threads give the state hash of `HX-27`;
  - the workload of this report on 512 × 512 cells, 700 ticks: for 2,400 entities the water, area numbers and landmark values equal those of `HX-27` after every tick; the state hash is `b4d31709411fba1b` for 2,400 entities and `f1d853b9269ced18` for 1,000, the hashes of `HX-27`.

`cargo test --release` passes (all tests of the prototype, 3 of them new) and `cargo build --release --lib --target aarch64-unknown-none` passes.

**Deviation: water not divided into jobs.** Method 2 of the task (bodies as parallel jobs) was not built. W-WATER.009 states that the work of the flow is not divided into jobs, and with method 1 the water takes about 0.09 ms per tick (see the results), so jobs could save at most that. A change of W-WATER.009 would need a question to the owner; none was recorded, because the measurement does not need it.

**Deviation: block rebuilds not divided further.** The block rebuilds stay one job per block, as in `HX-27`; dividing a block into one job per boundary position was not built. With about 5 blocks per tick it would shorten the rebuild on 2 and 4 threads by at most the time of one block (estimate from the profile, not measured).

**Fault found and corrected before the timed runs.** The first version checked the witnesses of each group only within that group. On the map of 512 × 512 cells with 2,400 entities its water differed from that of `HX-27` from tick 436 on, while the tests on 256 × 256 cells passed: after one part of a body was split off, two parts of the rest that were witnesses of different groups kept one body. The check now sorts the witnesses of all groups of the old body together (section "What was built"), and the test on 512 × 512 cells compares every tick.

**Runs before the measurement.** While the code was written, the binary ran under the lock without the load rule, to profile and to compare (loads 0.4 to 1.7). Their numbers are not used here.

### Results of the second run

The 30 runs (5 rounds of the 6 cases, in the order of the first run) took place from 09:15:30 to about 09:18:30 UTC on 2026-12-12, each under the lock, with `MODE=fast sh measure-tick.sh` (code commit `3857829`). Before every run the 1-minute load average was below 0.5 (0.18 to 0.46; list per case below), so no run waited past the 3-hour limit. Raw output: `prototypes/HX-01/results-tick-fast.txt`.

Times in ms per tick, as in the first run. Mean tick: median of the 5 run means (lowest – highest run). 99th-percentile and slowest tick: median over the runs (highest run). Parts: medians of the part means.

| Entities | Threads | Mean tick | 99th percentile | Slowest tick | Upkeep | Routes | Walking | Water | Sight | Targets | Same state hash | Verdict | Load before the 5 runs |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2,400 | 1 | 2.212 (2.165 – 2.480) | 6.208 (7.795) | 16.770 (17.664) | 0.586 | 0.233 | 0.029 | 0.088 | 1.117 | 0.159 | yes | pass | 0.26, 0.18, 0.46, 0.25, 0.37 |
| 2,400 | 2 | 1.802 (1.702 – 1.925) | 5.261 (5.737) | 11.448 (14.069) | 0.431 | 0.201 | 0.031 | 0.092 | 0.897 | 0.150 | yes | pass | 0.32, 0.18, 0.46, 0.31, 0.42 |
| 2,400 | 4 | 1.536 (1.526 – 1.795) | 4.691 (4.995) | 8.510 (9.442) | 0.343 | 0.185 | 0.031 | 0.096 | 0.765 | 0.139 | yes | pass | 0.32, 0.33, 0.18, 0.31, 0.42 |
| 1,000 | 1 | 1.558 (1.463 – 1.630) | 6.766 (7.605) | 15.104 (22.044) | 0.614 | 0.127 | 0.014 | 0.088 | 0.633 | 0.078 | yes | pass | 0.45, 0.33, 0.18, 0.31, 0.42 |
| 1,000 | 2 | 1.245 (1.205 – 1.293) | 5.001 (5.373) | 9.491 (9.727) | 0.436 | 0.117 | 0.015 | 0.091 | 0.504 | 0.074 | yes | pass | 0.45, 0.33, 0.25, 0.37, 0.46 |
| 1,000 | 4 | 1.063 (0.999 – 1.312) | 4.461 (5.607) | 9.328 (11.815) | 0.348 | 0.111 | 0.014 | 0.091 | 0.427 | 0.073 | yes | pass | 0.45, 0.46, 0.25, 0.37, 0.46 |

**Determinism (point 5): pass.** All 15 runs of 2,400 entities give the state hash `b4d31709411fba1b`, all 15 runs of 1,000 entities `f1d853b9269ced18`: the hashes of the first run, so the new methods leave the state of every run unchanged. **Exactness (point 6): pass** (`tests/tick_exact.rs` and `tests/tick_fast.rs`).

Work per measured tick that the new methods count (the other counts equal those of the first run):

| Entities | Bodies taken | Prisms of bodies formed again in full | Distance searches | Upkeeps that numbered every area again | Seeds |
|---|---|---|---|---|---|
| 2,400 | 2.107 | 0.0 | 0.240 | 0.047 | 18.49 |
| 1,000 | 2.062 | 0.0 | 0.243 | 0.030 | 18.15 |

The first run formed 2.11 bodies with 4,306 prisms per tick; now 2.11 bodies per tick are taken from the kept ones and none was formed again in full in these runs. The first run's seeds were every slot of the rebuilt blocks and of the changed cross steps (not counted then); now 18.2 – 18.5 slots per tick are seeds.

**Largest passing entity count per thread count** (point 7): 1, 2 and 4 threads: 2,400.

### Result of the second run

**6 of 6 cases pass**, against 2 of 6 in the first run. With the water kept between updates and the upkeep changed as above, the worst case (2,400 entities) fits the 2.5 ms of §19.4 on 1 thread (2.212 ms), 2 threads (1.802 ms) and 4 threads (1.536 ms), with the same state as before in every run.

| Part | First run (6 cases) | Second run (6 cases) |
|---|---|---|
| Water, ms per tick | 0.614 – 0.656 | 0.088 – 0.096 |
| Upkeep, ms per tick | 0.735 – 1.001 | 0.343 – 0.614 |

What the numbers say:

1. **Water fell by a factor of about 7** (0.61 – 0.66 ms to 0.09 ms per tick, about 0.36 ms per water update). It no longer depends on the size of the lakes, only on the prisms that changed.
2. **Upkeep fell by 0.37 – 0.42 ms per tick** on every thread count. What remains is the block rebuilds and the landmark propagation, about 0.29 and 0.20 ms per tick on 1 thread (temporary timer during development, load above 0.5, not part of the timed runs).
3. **Sight is now the largest part** in every case: 1.117 ms with 2,400 entities on 1 thread, 0.765 ms on 4.
4. **The 99th-percentile tick still lies above 2.5 ms in every case** (4.5 – 6.8 ms; slowest ticks 8.5 – 22 ms). Water can no longer be the cause: a water update now takes about 0.36 ms (arithmetic from the mean). The slowest ticks were not attributed to a part, as in the first run.

**Part to change next**, if a margin or the 99th-percentile tick matters: sight (finding the observers to compute, the counts and the fog memory as jobs over map regions), then the block rebuilds (one job per boundary position) and the landmark propagation, and an attribution of the slowest ticks to parts.

### Commands of the second run

From `prototypes/HX-01`: `cargo build --release`, then `MODE=fast sh measure-tick.sh > results-tick-fast.txt` and `python3 summarize-tick.py results-tick-fast.txt`. One run: `flock /tmp/hx-measure.lock target/release/tick <entities> <threads> fast`. Tests: `cargo test --release --test tick_fast`.

## Third run: route rules (task `HX-29`, 2026-12-12)

This section measures the six cases again with route searches that follow the route rules of `spec/U2-movement.md` version 4 (status "reviewed") place for place: every unit of a command searches for itself (U-MOVE.018), the route among equally fast routes is the one of the tie order of U-MOVE.027(d), the route depends on the size of the unit through the opening heights and the ducking factor (U-MOVE.007, U-MOVE.013, U-MOVE.027(a)), a goal that cannot be reached gives the route to the substitute place (U-MOVE.028), and a unit whose next place an enemy unit holds waits and then makes the detour search (U-MOVE.024, U-MOVE.032). The first and second runs measured a search that returns the fastest time but not the places of U-MOVE.027(d), and let the units of a group share the route of the first unit, which U-MOVE.018 no longer allows. Everything above this section is unchanged.

Terms used here, in addition to those above:

- A **place** is a position of the walk graph (`lgraph.rs`): a cell and a floor level (U-MOVE.001). The **start place** of a search is the place of the unit; its **target** is the place the search leads to.
- The **remaining time** of a place is the smallest time of a chain of possible steps from it to the target (U-MOVE.027(c)).
- A **size class** is the set of unit sizes that receive the same route from the same start place toward the same target, because their possible steps and step times are the same (U-MOVE.027(a)).
- An **opening** is a place with an opening height G (U-MOVE.007); a unit **ducks** in an opening if its ducking count there is above 0.
- The **reference** is Dijkstra's search from the target over every place of the map, with the step times of the unit's size, followed by U-MOVE.027(d) step by step.

### Cases, fixed before any measurement of this task

Everything in this section down to the subsection "What was built in the third run" was written and committed before any code of this task ran. None of it is changed after numbers are known.

The six cases of the first run: entities 2,400 and 1,000, thread count N = 1, 2 and 4, on the map of 512 × 512 cells, 100 ticks of warm-up and 600 measured ticks per run. One run: `tick <entities> <threads> rules`.

### Workload of the third run, fixed before any measurement of this task

The workload of the first run holds (map, lakes, springs, placement, terrain changes, water, orders with their rates, groups and goals, sight, targets), with the upkeep and the water of the second run (`Config::fast`), and with these changes:

1. **Openings.** Every cell of a wall line of `terrain::hills` (column number ≡ 32 mod 64, or row number ≡ 32 mod 64) that holds no wall (a gap of the wall, or a cell where a tunnel row of `hills` crosses the wall) and has a surface place is an opening: its surface place gets the opening height G = 1 + (j mod 3), where j counts these cells from 0 in ascending cell number (row-major). No other place is an opening; the map has no places under ground (one layer), so there are no tunnel openings. The report states the count of openings of each height. A unit ducks only in an opening; there is no other duck place.
2. **Size classes.** The size of an entity is its count of soldiers; a worker and a spy route as a single (U-MOVE.027(a), U-UNIT.017). With 2,400 entities every soldier unit has 1 soldier (the first run, section "Cases"), so every entity has size 1. With 1,000 entities each player has 50 workers and spies (size 1), 50 soldier units of 3 and 25 of 4 (the assignment of `Population::mix`; the ratio 2 : 1 of units of 3 and 4 is the assumption of task `HX-21`, not a rule of the GDD; §4.4 counts them as 250 population). Unit height by U-UNIT.015 and full size by U-UNIT.016 with `unit.height.base` = 1 and `unit.height.soldiers_per_level` = 3 from `spec/params.toml`: size 1 has height 1 and full size; size 3 height 2, full size; size 4 height 2, interim size. So, by U-MOVE.007: size 1 passes every opening at full speed; size 3 cannot pass G = 1 and passes G = 2 and 3 at full speed; size 4 cannot pass G = 1, ducks in G = 2 with the ducking count 1 (n_G = 3), and passes G = 3 at full speed. These are three size classes in the case of 1,000 entities and one in the case of 2,400.
3. **Step times.** The step times of the walk graph of the first run (`lgraph.rs`: a flat step ONE, a step up UP, a step down DOWN; a step joins two places whose floors differ by at most one level and whose rooms hold the higher floor). A step into an opening is possible only for a unit whose height is not above G (U-MOVE.006(d)). A step of time T has two halves, the first of time ⌊T/2⌋ and the second of time T − ⌊T/2⌋ (U-MOVE.009, U-MOVE.025); the half whose place is an opening in which the unit ducks with the ducking count k takes its time multiplied by round(e^k · 2^16) / 2^16, rounded to the nearest whole number (the ducking factor e^(−k) of U-MOVE.013 divides the amount per tick of that half, U-MOVE.010). These step times are a model of the prototype, not the fixed-point numbers of U-MOVE.025; the search and the reference use the same step times. The walking of the tick loop stays one step per 10 ticks, as in the first run, whatever the step time.
4. **Order searches (U-MOVE.018).** Each order of the first run's order list gives every entity of the group, in ascending identifier, a route search of its own from its place toward the goal of the order: the target is the surface place of the goal cell (U-MOVE.027; the goal level is the ground level of the goal cell). There is no join and no route of a lead entity.
5. **U-MOVE.019 searches.** As in the first run: an entity that still has an order, stands with an empty route (its last step was broken off, see point 7) and received no order in this tick searches from its place toward its goal.
6. **Goals that cannot be reached (U-MOVE.028).** If the target lies in another area than the start place (the area numbers of the overlay; the step rule of the walk graph joins the same places for every size, so they are the areas of U-MOVE.031), the substitute place is the first place of the start area in the rings of cells around the goal cell (ascending hex distance, then row number, then column number, then level); the route leads to it, and is empty if the substitute place is the start place or if the unit cannot reach it. If the target lies in the area of the start place but no chain of possible steps of the unit's size leads to it (an opening too low on every way), the substitute place is the target itself and the route is empty. An entity whose route is empty or used up ends its order; U-MOVE.015 and the room search of U-MOVE.020 are left out. How often a goal is unreachable is counted, not assumed: the report gives the searches per tick whose target lies in another area and those whose route is empty.
7. **Walking with held places (U-MOVE.008, U-MOVE.024, U-MOVE.032).** A unit holds its place (in the walking of the first run a step is done in one tick, so the next place equals the place outside the step). Enemy units are the units of every other player (8 players, no teams). Entity i acts in the ticks t with (t + i) mod 10 = 0, in ascending identifier, with B the next place of its route: (a) if the step to B is not possible for its size, its route becomes empty and its order stays (U-MOVE.024(a), U-MOVE.022); (b) otherwise, if an enemy unit holds B, the entity waits: its wait count, which rises by 10 (the ticks since its last turn) in each such turn, is compared first: if it is below `unit.detour.wait_time` converted to ticks (1 s = 20 ticks), it rises by 10; otherwise the entity makes the detour search of U-MOVE.032 with D = `unit.detour.distance_max` (5) and the held places of that moment, and its wait count becomes 0; (c) the wait at an opening behind a unit that ducks (U-MOVE.024(c)) is left out: it starts no search; (d) otherwise the entity steps to B, and its wait count becomes 0. Several entities of one player may stand on one place. How often a unit meets an enemy unit on its route is counted from this walking, not assumed: the report gives the waits and the detour searches per tick.
8. **State hash.** Point 5 of the pass condition of the first run, with the routes of this run: in addition the wait count of every entity, and per tick the places of every route found. The hash differs from the first and second runs because the routes differ.

### Parts of a tick in the third run, fixed before any measurement of this task

The six parts of the first run in the same order. Changed parts:

| Part | Work | Threads |
|---|---|---|
| 1. Upkeep | The upkeep of the second run, then, for each size class other than size 1 and each rebuilt block that holds an opening that the class cannot pass or in which it ducks, the table of the times of that class between the boundary places of the block. | Block rebuilds, landmark propagation and class tables as jobs. |
| 2. Routes | (i) Substitute places and the grouping of the searches; (ii) order searches; (iii) U-MOVE.019 searches. The searches of (ii), and then those of (iii), are grouped by size class and target; each group is one job that computes the remaining times toward its target for its class and builds the route of each of its entities by U-MOVE.027(d). | (i) on one thread; (ii) and (iii) as jobs, one job per group; the routes are stored in ascending identifier. |
| 3. Walking | Point 7 of the workload, detour searches included. | 1 |

The report gives, per case, the time of each part, and within the routes the times of (i) substitute places, (ii) order searches and (iii) U-MOVE.019 searches, and within the walking the time of the detour searches.

### Pass condition of the third run, fixed before any measurement of this task

Points 1 to 4 and 7 of the pass condition of the first run hold unchanged: at least 5 release runs per case; mean tick, 99th-percentile tick (the 594th of 600) and slowest tick per run; per case the median of the run means with the lowest and highest run, the 99th-percentile and slowest tick as median over the runs and highest run, the parts as medians of the part means; **a case passes on time if its median mean tick is at most 2.5 ms**. In addition:

5. **Determinism.** For each entity count, every run with N = 1, 2 and 4 gives the same state hash (workload point 8). A difference fails every case of that entity count.
6. **Exactness.** The tests of the prototype check:
   - **Routes.** Every route of the tick scenario (order searches, U-MOVE.019 searches, detour searches, searches with a substitute place) equals the reference place for place, after every tick: on a map of 256 × 256 cells built as the workload map (lakes, springs, openings) with 1,000 entities (three size classes) for 150 ticks, every route of every tick; on the map of 512 × 512 cells with 1,000 and with 2,400 entities for 700 ticks, every route of every 20th tick. The reference of an order or U-MOVE.019 search is Dijkstra's search from its target over every place with the step times of the entity's size, then U-MOVE.027(d) step by step; with a target in another area, the substitute place is found by sorting every place of the map by (hex distance of its cell to the goal cell, row number, column number, level) and taking the first whose label in a labelling of the whole map equals that of the start place; the reference of a detour search is Dijkstra's search from the detour target over every place with only the search steps of U-MOVE.032, the held places taken from the places of all units of other players at the moment of the search.
   - **Area numbers.** After every tick of the test on 256 × 256 cells, two places have the same area number if and only if they have the same label in a labelling of the whole map (`lgraph::label_all`).
   - **Threads.** The state hash of the test on 256 × 256 cells is the same on 1, 2 and 4 threads.
   A failed test fails the result.
8. **Verdict.** A case passes if points 4, 5 and 6 pass. For each case that fails, the report names the part that costs the time and the next change to measure.

The quiet-machine rule of the first run holds unchanged: before each timed run the 1-minute load average is below 0.5, checked again at most every 60 s, the 3-hour limit included; each timed run holds `/tmp/hx-measure.lock`; the load before each run is reported.

### What was built in the third run

Code commit `187e8eb`. The modules of the first and second runs are unchanged: `tick <entities> <threads> fast` gives the state hashes of the second run (checked for 1,000 entities on 4 threads: `f1d853b9269ced18`), and their tests pass. New:

- **`src/alt_par/rules.rs`** (a child module of `alt_par.rs`, so that it reads the overlay without changing it): the size classes, the step times with ducking, the class tables, the search of a group, the substitute place and the detour search. The search of a group works as follows (the module comment gives the proof of each step).
  1. **Reduced times.** Each step x → y counts its time minus HALF × (floor of y − floor of x), with HALF half the time of a flat step. Toward one target this changes the remaining time of a place by an amount that depends only on the place, so the test of U-MOVE.027(d) gives the same answer with reduced times, and every step that touches no opening has the same reduced time in both directions, as the kept pairs of the overlay require.
  2. **One search per size class and target.** The searches of one tick with the same class and the same target form a group (U-MOVE.027(a) allows one computation of the remaining times for them). Inside the block of each start place, a search from the start gives its time to each boundary slot of the block; inside the block of the target, a search gives the time of each boundary slot to the target. Then a search runs backward from the target over the overlay, with keys g + h, where h of a node is the largest of the hex distance of its cell to the box of the start cells times ONE and, for 4 landmarks, the distance of its landmark value to the interval of the start values. h is consistent, so each node is closed with its remaining time. The search stops when the smallest key exceeds the largest upper bound of the remaining time of a start.
  3. **Remaining times inside a block.** When the route first enters a block, a search inside the block toward the boundary slots that the search of step 2 reached (with their values) and toward the target gives a value r for each place of the block. r is the time of a real chain to the target, so it is never below the remaining time, and it equals the remaining time on every place of a fastest route of a start of the group. These values are kept for the rest of the group.
  4. **The route.** From the start place, the next place is the first neighbouring place in the order of U-MOVE.003 whose step is possible and whose step time plus r equals r of the current place (U-MOVE.027(d)). With step 3 this gives the same places as the remaining times themselves. A neighbour whose hex distance to the target times ONE is too large fails the test without a search.
  5. **Class tables.** For a class that cannot pass an opening or ducks in one, every block holding such an opening keeps the times of that class between every two of its boundary slots, in both directions; the upkeep computes them again, as jobs, when it rebuilds the block. All other blocks use the kept pairs of the overlay.
  6. **Substitute place (U-MOVE.028).** The cells around the goal cell in rings of ascending hex distance, each ring in ascending row number, then column number, the places of a cell in ascending level; the first place with the area number of the start place.
  7. **Detour search (U-MOVE.032).** Dijkstra's search from the detour target over the places within hex distance D of the unit's cell, with the search steps of the rule and the held places of that moment, then U-MOVE.027(d) from the unit's place.
- **`src/tick_exact/rules.rs`**: the tick of the third run (`Sim::step_rules`), switched on by `tick ... rules`: the upkeep of the second run with the class tables as jobs, the routes in their three sub-parts, the walking with held places, waits and detours, and the state hash of workload point 8.
- **`src/route_ref.rs`**: the reference of pass-condition point 6. It shares no search code with the new method: Dijkstra's search over every place of the map with the true step times (not reduced), the substitute place by sorting every place of the map, the detour search over every place.
- **`tests/tick_rules.rs`**: the tests of point 6, and a fourth test: 120 groups of 6 start places chosen at random near openings and lakes, each route compared with the reference for all three size classes.
- **`src/bin/tick.rs`**: the argument `rules`, and a second output line `rules ...` with the sub-parts and the work counts. **`measure-tick.sh`**: `MODE=rules`. **`summarize-rules.py`**: the sub-parts and counts per case.

**Profile.** Before the timed runs, `valgrind --tool=callgrind` on a development build, 2,400 entities, 1 thread, 200 ticks: the search of the groups took 13.8 % of the instructions of the run. Within it, the backward search over the overlay (step 2) took about 55 %, the remaining times inside blocks (step 3) about 26 % and the searches from the start places about 17 %. Sight took about 34 % of the instructions, the largest part, as in the second run.
A second profile with the release build (debug information on, same run) gave the same split: the search of the groups 1,392 million of 10,096 million instructions, of which the remaining times inside blocks 358 million, the searches from start places and target 230 million, and the rest the backward search over the overlay and the route building, spread over many lines (heap operations about 80 million, bound checks of slices about 110 million). No change was made after the profile: no single line or function of the route search holds more than about a quarter of its time, and sight, not the routes, is the largest part of the case that fails (see the result).

**Deviations from the text fixed before the measurement.** None. U-MOVE.015, the room search of U-MOVE.020 and the wait of U-MOVE.024(c) are left out as workload points 6 and 7 state.

### Results of the third run

**Exactness (point 6): pass.** `cargo test --release --test tick_rules` (all other tests of the prototype pass as well):

| Test | Routes compared with the reference | Of which | Result |
|---|---|---|---|
| 256 × 256 cells, 1,000 entities, three size classes, 150 ticks, every route of every tick | 1,494 order searches, 29 U-MOVE.019 searches, 60 detour searches (59 with a route) | 40 with the target in another area (substitute place), 11 empty, 944 of a size class other than size 1 | equal place for place; area numbers equal the labelling of the whole map after every tick |
| 512 × 512 cells, 1,000 entities, 700 ticks, every route of every 20th tick | 80 order, 7 U-MOVE.019, 7 detour searches (5 with a route) | 58 of a size class other than size 1 | equal; state hash `0a616da045750c38` |
| 512 × 512 cells, 2,400 entities, 700 ticks, every route of every 20th tick | 200 order, 12 U-MOVE.019, 18 detour searches (10 with a route) | | equal; state hash `17c761382d84ee46` |
| 120 groups of 6 start places at random near openings and lakes, each for the three size classes | 720 routes | 158 with the goal in another area, 16 empty, 159 that differ between size 1 and another size class | equal |
| State hash of the 256 × 256 test on 1, 2 and 4 threads | | | the same |

The 30 timed runs (5 rounds of the 6 cases, in the order of the first run) took place from 09:51:11 to about 09:56:30 UTC on 2026-12-12, each under the lock, with `MODE=rules sh measure-tick.sh` (code commit `187e8eb`). Before every run the 1-minute load average was below 0.5 (0.25 to 0.48; list per case below). Raw output: `prototypes/HX-01/results-tick-rules.txt`.

Times in ms per tick, as in the first run. Mean tick: median of the 5 run means (lowest – highest run). 99th-percentile and slowest tick: median over the runs (highest run). Parts: medians of the part means.

| Entities | Threads | Mean tick | 99th percentile | Slowest tick | Upkeep | Routes | Walking | Water | Sight | Targets | Same state hash | Verdict | Load before the 5 runs |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2,400 | 1 | 2.544 (2.374 – 2.667) | 7.046 (7.372) | 14.710 (19.019) | 0.594 | 0.365 | 0.050 | 0.101 | 1.253 | 0.179 | yes | **fail** | 0.33, 0.39, 0.28, 0.27, 0.38 |
| 2,400 | 2 | 2.102 (1.970 – 2.474) | 6.170 (6.711) | 9.680 (10.925) | 0.431 | 0.343 | 0.051 | 0.099 | 1.003 | 0.182 | yes | pass | 0.38, 0.44, 0.28, 0.27, 0.43 |
| 2,400 | 4 | 1.830 (1.783 – 2.153) | 5.527 (9.120) | 8.408 (23.484) | 0.349 | 0.360 | 0.051 | 0.103 | 0.818 | 0.159 | yes | pass | 0.38, 0.44, 0.42, 0.27, 0.43 |
| 1,000 | 1 | 2.238 (2.040 – 2.286) | 10.968 (11.107) | 31.207 (35.740) | 0.749 | 0.553 | 0.028 | 0.095 | 0.716 | 0.087 | yes | pass | 0.25, 0.44, 0.42, 0.33, 0.26 |
| 1,000 | 2 | 1.652 (1.558 – 1.770) | 7.398 (8.415) | 19.474 (21.417) | 0.528 | 0.382 | 0.028 | 0.093 | 0.553 | 0.076 | yes | pass | 0.25, 0.48, 0.46, 0.33, 0.26 |
| 1,000 | 4 | 1.411 (1.295 – 1.661) | 6.011 (6.410) | 13.836 (17.462) | 0.429 | 0.278 | 0.027 | 0.098 | 0.493 | 0.089 | yes | pass | 0.39, 0.48, 0.46, 0.38, 0.40 |

**Determinism (point 5): pass.** All 15 runs of 2,400 entities give the state hash `17c761382d84ee46`, all 15 runs of 1,000 entities `0a616da045750c38`, the hashes of the exactness tests on 512 × 512 cells (the same 700 ticks).

Sub-parts (ms per tick, medians over the runs). Tables: the class tables within the upkeep. Plan: sub-part (i), substitute places and grouping. Orders: (ii). Again: (iii), U-MOVE.019 searches. Detours: the detour searches within the walking.

| Entities | Threads | Tables | Plan | Orders | Again | Detours |
|---|---|---|---|---|---|---|
| 2,400 | 1 | 0.001 | 0.014 | 0.258 | 0.085 | 0.006 |
| 2,400 | 2 | 0.001 | 0.014 | 0.249 | 0.075 | 0.006 |
| 2,400 | 4 | 0.001 | 0.015 | 0.261 | 0.079 | 0.006 |
| 1,000 | 1 | 0.048 | 0.006 | 0.496 | 0.046 | 0.004 |
| 1,000 | 2 | 0.039 | 0.006 | 0.326 | 0.046 | 0.004 |
| 1,000 | 4 | 0.037 | 0.006 | 0.220 | 0.049 | 0.004 |

Work per measured tick (the same on every thread count):

| Entities | Order searches | U-MOVE.019 searches | Groups | Target in another area | Route empty | Waits | Detour searches (with a route) | Class tables | Nodes closed | Block remaining times | Route places | Searches inside blocks |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2,400 | 8.000 | 0.417 | 0.770 | 0.377 | 0.000 | 2.648 | 0.620 (0.357) | 0.000 | 570.3 | 11.43 | 742.9 | 20.61 |
| 1,000 | 3.335 | 0.117 | 1.317 | 0.097 | 0.000 | 1.358 | 0.320 (0.252) | 0.522 | 1,334.1 | 22.24 | 313.1 | 37.38 |

The map holds 417 openings, 139 of each height 1, 2 and 3. With 2,400 entities there is one size class and no class table; with 1,000 entities three size classes, with class tables of 1,662,976 bytes in total. "Route empty" counts searches whose target lies in the start area but cannot be reached by the size class, and searches whose substitute place is the start place or unreachable; none occurred in the measured ticks (the tests reached such cases, see above).

**Largest passing entity count per thread count** (point 7): 1 thread: 1,000; 2 and 4 threads: 2,400.

### Result of the third run

**5 of 6 cases pass; 2,400 entities on 1 thread fails** (2.544 ms, 0.044 ms above 2.5 ms; its runs lie between 2.374 and 2.667 ms). Every route equals the route of the rules place for place in every test, and the state hash is the same on 1, 2 and 4 threads.

| Routes, ms per tick | 2,400 × 1 | 2,400 × 2 | 2,400 × 4 | 1,000 × 1 | 1,000 × 2 | 1,000 × 4 |
|---|---|---|---|---|---|---|
| Second run (fastest time, shared route of a group) | 0.233 | 0.201 | 0.185 | 0.127 | 0.117 | 0.111 |
| Third run (route rules) | 0.365 | 0.343 | 0.360 | 0.553 | 0.382 | 0.278 |

What the numbers say:

1. **The route rules cost 0.13 – 0.17 ms per tick more with 2,400 entities and 0.17 – 0.43 ms more with 1,000.** With 2,400 entities the 8 order searches per tick fall into 0.77 groups per tick (one size class; the entities of one order share their target), so one group search serves about 10 entities, and the jobs of the groups give no gain from more threads (0.343 – 0.365 ms on every thread count). With 1,000 entities the three size classes split each order into about 3 groups, each with its own overlay search (1,334 nodes closed per tick against 570); these groups run as jobs, so the routes fall from 0.553 ms on 1 thread to 0.278 ms on 4.
2. **The class tables cost little**: 0.04 – 0.05 ms per tick with 1,000 entities, 0.52 tables per tick.
3. **Waits and detours are rare and cheap**: 1.4 – 2.6 waits and 0.3 – 0.6 detour searches per tick, 0.004 – 0.006 ms.
4. **Sight is still the largest part** in every case with 2,400 entities: 1.253 ms of the 2.544 ms on 1 thread. Sight, upkeep, water and targets of 2,400 × 1 are 0.18 ms slower in sum (2.127 against 1.950 ms) than in the second run with the same code for those parts. In part this comes from the work (the walking differs, so 276.8 observers and 534.5 target computations per tick against 272.9 and 493.8). The machine itself may also have been slower. That second cause was not measured; it is unverified.
5. **The 99th-percentile tick lies above 2.5 ms in every case** (5.5 – 11.0 ms); with 1,000 entities on 1 thread it rose to 11.0 ms and the slowest tick to 31 ms. An order tick there computes about 3 groups on one thread. The slowest ticks were not attributed to a part, as in the earlier runs.

**Part that costs the time, and next change**, for 2,400 entities on 1 thread: sight (1.25 ms, half of the tick); it is the part to change next, as the second run already stated (finding the observers to compute, the counts and the fog memory over map regions). Within the routes (0.365 ms), by the profile: the backward search over the overlay about 55 %, the remaining times inside blocks about 26 %, the searches from the start places about 17 %. A route change to measure is a search inside a block over precomputed step lists of the block (this search serves both of the last two shares), which keeps every result. A faster method with other routes is excluded by the task.

### Commands of the third run

From `prototypes/HX-01`: `cargo build --release`, then `MODE=rules sh measure-tick.sh > results-tick-rules.txt`, `python3 summarize-tick.py results-tick-rules.txt` and `python3 summarize-rules.py results-tick-rules.txt`. One run: `flock /tmp/hx-measure.lock target/release/tick <entities> <threads> rules`. Tests: `cargo test --release --test tick_rules`. Profile: `valgrind --tool=callgrind target/release/tick 2400 1 200 rules` with `CARGO_PROFILE_RELEASE_DEBUG=true`.

## Fourth run: sight (task `HX-30`, 2026-12-12)

This section measures the six cases again after part 5 of the tick (sight and fog memory) was changed to a method that does less work and gives the same sets, counts and fog memory (task `HX-30`). Everything above this section is unchanged.

Terms used here, in addition to those above:

- An **observer computation** is the computation of the two sets of one observer by the line tree (part 5 of the first run): the cells where it sees a unit, and the cells whose ground it sees.
- The **reach** of an observer computation is the largest radius it looks at (`sight_obs::ObsTables::observe`); the cells of the line tree within that reach are the cells it reads.
- A **batch** is up to 8 observer computations whose observers stand in rows of the same parity, so that they use the same line tree; a **lane** is one observer of a batch.
- The **bit sets** of an observer are its two sets stored as bits over the 64 × 64 cells around its cell.
- A **difference** of an observer is a cell whose unit count or ground count changes when the new sets of the observer replace its old sets.

### Cases, workload and pass condition of the fourth run

Fixed before any timed run of this task, and taken unchanged from the third run: the six cases (entities 2,400 and 1,000; thread count N = 1, 2 and 4; 100 ticks of warm-up and 600 measured ticks), the workload of the third run with its route rules (`tick <entities> <threads> rules`), the pass condition of the third run (points 1 to 8; a case passes on time if its median mean tick is at most 2.5 ms), and the quiet-machine rule (1-minute load below 0.5 before each run, checked again at most every 60 s; `flock /tmp/hx-measure.lock`). One run: `tick <entities> <threads> sight`; the argument `sight` selects the sight of this task and keeps every other part of `rules`.

Exactness condition of this task, in addition to point 6 of the third run:

1. After every tick of the tick scenario on 256 × 256 cells (1,000 entities, 150 ticks), the new sight gives the same ground set and eye-to-eye set of every observer, the same per-player counts of both sets, the same cells seen by each player, and the same fog memory of every player and cell as the sight of the third run; and the sets of every observer equal the observer computed in full on the present map.
2. On the map of 512 × 512 cells (1,000 and 2,400 entities, 700 ticks), the same comparisons, without the computation in full, after every 20th tick.
3. The state hash of every run equals the hash of the third run for its entity count: `17c761382d84ee46` for 2,400 entities and `0a616da045750c38` for 1,000, on 1, 2 and 4 threads.

A faster method with a different result fails, whatever its time.

### Profile before the change

Measured on the code of the third run with 2,400 entities on 1 thread, before any change. Clock times of the four steps of part 5 from a temporary timer (development run under the lock at a load of 0.61 to 0.85, so the values are high; the timer was removed afterwards), and instruction counts of `valgrind --tool=callgrind` over 100 warm-up and 200 measured ticks:

| Step of part 5 | Time ms per tick | Finding |
|---|---|---|
| Finding the observers to compute | 0.015 | 276.8 observers per tick; 84.9 of them stand in the cell of their last computation (marked by a terrain change), the rest stepped. |
| Observer computations (jobs) | 0.75 – 0.85 | About 32,000 instructions per observer: reading the ground and slope of each cell within the reach (443.6 cells on average) about 5,200; the horizon of each node (1,040.9 nodes on average) about 12,000; the test of each cell and writing the list about 8,000. |
| Set differences and per-player counts (main thread) | 0.50 | The whole new list is counted and the whole old list removed: 183.8 cells per list, 2 × 2 counts per cell, about 100,000 count changes per tick in arrays of 4 MB each, 5 ns per change. |
| Fog memory | 0.013 | |

The counts and the observer computations cost the time; finding the observers and the fog memory together cost less than 0.03 ms and were left on one thread.

### What was built in the fourth run

New code in `prototypes/HX-01`; the modules of the first three runs give the same results as before (`tick ... rules` gives the hashes of the third run):

- **`src/sight_keep.rs`**: the observer computation in batches, with the proofs in its comments.
  1. **Batches of 8 observers.** The horizon of a node is the larger of its parent's horizon and its cell's slope; the line tree depends only on the parity of the observer's row. The 8 observers of a batch follow the same nodes in the same order, and the horizons of a node for the 8 lanes are taken together, as 8 numbers of 16 bits side by side. Slope ranks lie below 2^15 (checked when the tables are built). A lane whose reach is smaller than the largest reach of its batch also computes nodes beyond its reach; their horizons are never read for that lane.
  2. **The target test of 8 lanes together**: the limit R0 + max(0, eye − ground) of §10.6, the reach, the eye-to-eye test and the ground test for the 8 lanes of one cell, with the 128-bit instructions of SSE2 on x86-64 and a portable version elsewhere; a test compares both on 200,000 random cases.
  3. **Bit sets.** The test writes the two sets as bits over the 64 × 64 cells around the observer instead of a list.
  4. **Differences.** The old bit sets are moved to the window of the new cell and compared word by word; only cells whose count changes become entries. The cells of a line tree lie at most 26 columns from the observer, so this holds while the column changed by at most 5 and the row by at most 31; a step changes each by at most 1. If the observer moved farther (never in the scenario), every new cell is added and then every old cell removed, the order of work of the third run.
- **`src/tick_exact/sight.rs`**: part 5 with `sight_keep.rs` (`Sim::new_sight`). Finding the observers and the fog memory are the code of the third run. The observers to compute are sorted by row parity, reach and identifier and cut into batches; each batch is one job, which also computes the differences of its observers. The main thread applies the differences in ascending observer identifier, as the third run applied the lists. Within one observer, the cells whose ground came into sight are listed in ascending cell number instead of the order of the tree; that list only drops fog entries and marks cells as seen, after all column changes of the tick are kept, so the order changes nothing.
- **`src/bin/tick.rs`**: the argument `sight`, a line `sight ...` with the steps of part 5 and its counts, and a line `slow ...` with the parts of the 1 % slowest measured ticks (the 6 of 600 above the 99th percentile) and the work done in them. **`measure-tick.sh`**: `MODE=sight`. **`summarize-sight.py`**: the steps of part 5 and the slowest ticks per case.
- **`tests/tick_sight.rs`**: exactness conditions 1 to 3 (the hashes on 256 × 256 cells for 1, 2 and 4 threads, on 512 × 512 cells for 4 threads; the timed runs give them for every thread count), the comparison of the two versions of the target test, and a test of the differences: for 20,000 random pairs of old and new bit sets, kept, moved by one cell, moved by up to 4 cells and moved far, with values outside the used words that must be ignored, the differences give the same counts and the same cells whose ground came into sight as adding every new cell and then removing every old cell.

**Deviations from the text fixed before the timed runs.** None.

### Results of the fourth run

**Exactness: pass.** `cargo test --release --test tick_sight` (all other tests of the prototype pass as well):

| Test | Compared | Result |
|---|---|---|
| 256 × 256 cells, 1,000 entities, 150 ticks, after every tick | both sets of every observer, both per-player counts, cells seen, fog memory of every player and cell, against the third run (1 thread against 3 threads); the sets of every observer against the observer computed in full on the present map; 24,205 observer computations, 848,424 difference entries, 440 fog entries at the end | equal; same state hash |
| 256 × 256 cells, 1,000 entities, 150 ticks, 1, 2 and 4 threads | state hash | equal to the third run |
| 512 × 512 cells, 1,000 and 2,400 entities, 700 ticks, after every 20th tick and after the last | the same comparisons as on 256 × 256 cells, without the computation in full | equal; hashes `0a616da045750c38` and `17c761382d84ee46` |
| Target test of 8 lanes, 200,000 random cases | SSE2 version against the portable version | equal |
| Differences, 20,000 random pairs of bit sets | counts and cells whose ground came into sight, against adding every new cell and then removing every old cell | equal |

The 30 timed runs (5 rounds of the 6 cases, in the order of the first run) took place from 10:34:14 to about 10:38:20 UTC on 2026-12-12, each under the lock, with `MODE=sight sh measure-tick.sh` (code commit `fb192c1`). Before every run the 1-minute load average was below 0.5 (0.18 to 0.49; list per case below). Raw output: `prototypes/HX-01/results-tick-sight.txt`.

Times in ms per tick, as in the first run. Mean tick: median of the 5 run means (lowest – highest run). 99th-percentile and slowest tick: median over the runs (highest run). Parts: medians of the part means.

| Entities | Threads | Mean tick | 99th percentile | Slowest tick | Upkeep | Routes | Walking | Water | Sight | Targets | Same state hash | Verdict | Load before the 5 runs |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2,400 | 1 | 2.236 (2.099 – 2.551) | 6.803 (7.815) | 14.284 (14.605) | 0.573 | 0.362 | 0.053 | 0.098 | 0.965 | 0.181 | yes | pass | 0.22, 0.41, 0.49, 0.28, 0.44 |
| 2,400 | 2 | 1.767 (1.665 – 1.859) | 5.634 (6.131) | 9.881 (10.963) | 0.435 | 0.355 | 0.051 | 0.099 | 0.662 | 0.166 | yes | pass | 0.22, 0.46, 0.49, 0.34, 0.44 |
| 2,400 | 4 | 1.463 (1.377 – 1.828) | 5.040 (7.126) | 10.070 (17.971) | 0.343 | 0.356 | 0.048 | 0.096 | 0.460 | 0.149 | yes | pass | 0.36, 0.46, 0.22, 0.34, 0.21 |
| 1,000 | 1 | 2.022 (1.937 – 2.072) | 10.554 (12.084) | 29.652 (45.170) | 0.728 | 0.559 | 0.028 | 0.089 | 0.542 | 0.080 | yes | pass | 0.36, 0.46, 0.22, 0.34, 0.21 |
| 1,000 | 2 | 1.497 (1.420 – 1.583) | 7.540 (8.182) | 20.870 (23.804) | 0.519 | 0.401 | 0.028 | 0.091 | 0.373 | 0.080 | yes | pass | 0.36, 0.18, 0.22, 0.39, 0.21 |
| 1,000 | 4 | 1.148 (1.031 – 1.198) | 4.809 (5.473) | 12.807 (15.780) | 0.428 | 0.278 | 0.023 | 0.085 | 0.266 | 0.074 | yes | pass | 0.41, 0.18, 0.28, 0.39, 0.27 |

**Determinism (point 5): pass.** All 15 runs of 2,400 entities give the state hash `17c761382d84ee46`, all 15 runs of 1,000 entities `0a616da045750c38`: the hashes of the third run, so the new sight leaves the state of every run unchanged.

Steps of part 5 (ms per tick, medians over the runs). Compute: reach, batches, observer computations and differences, on the clock. Differences: the time of the differences inside the jobs, summed over the threads (thread time, part of compute). Counts: applying the differences on the main thread.

| Entities | Threads | Find | Compute | of it differences (thread time) | Counts | Fog memory | Sight, fourth run | Sight, third run |
|---|---|---|---|---|---|---|---|---|
| 2,400 | 1 | 0.015 | 0.793 | 0.141 | 0.142 | 0.013 | 0.965 | 1.253 |
| 2,400 | 2 | 0.015 | 0.475 | 0.170 | 0.157 | 0.015 | 0.662 | 1.003 |
| 2,400 | 4 | 0.015 | 0.285 | 0.182 | 0.165 | 0.015 | 0.460 | 0.818 |
| 1,000 | 1 | 0.009 | 0.433 | 0.072 | 0.084 | 0.012 | 0.542 | 0.716 |
| 1,000 | 2 | 0.009 | 0.254 | 0.086 | 0.096 | 0.014 | 0.373 | 0.553 |
| 1,000 | 4 | 0.008 | 0.152 | 0.088 | 0.092 | 0.014 | 0.266 | 0.493 |

Work per measured tick (the same on every thread count): 2,400 entities: 276.8 observer computations in 35.5 batches, 84.9 of them at the cell of the last computation, 37.0 without any difference, 55.0 difference entries per observer computed (the third run counted and removed 2 × 183.8 cells per observer); 1,000 entities: 120.2 observer computations in 15.9 batches, 38.4 at the same cell, 16.0 without any difference, 61.4 entries per observer. Instruction counts (`valgrind --tool=callgrind`, 2,400 entities, 1 thread, 300 ticks): about 17,500 instructions per observer computation (third run about 32,000), of which about 8,300 for reading the ground and the two slope ranks of each cell, 1,600 for the horizons (one eighth of a batch) and 4,000 for the target test and the bit sets; the differences about 2,700 per observer.

**Largest passing entity count per thread count** (point 7): 1, 2 and 4 threads: 2,400.

### Slowest ticks of the fourth run

The 1 % slowest ticks of a run are the 6 of its 600 measured ticks above the 99th percentile. Mean of each part over those 6 ticks, first run of each case (ms; the line `slow` of `results-tick-sight.txt`, `summarize-sight.py`):

| Entities | Threads | Tick | Upkeep | Routes | of it order searches | Walking | Water | Sight | Targets | Ticks with a water update | Groups searched | Route searches |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2,400 | 1 | 8.962 | 4.636 | 2.224 | 2.021 | 0.067 | 0.261 | 1.555 | 0.221 | 3 | 1.33 | 14.00 |
| 2,400 | 2 | 6.640 | 3.113 | 2.315 | 2.226 | 0.052 | 0.252 | 0.716 | 0.192 | 3 | 1.00 | 13.67 |
| 2,400 | 4 | 11.656 | 3.405 | 3.969 | 3.604 | 0.072 | 0.342 | 0.738 | 3.130 | 4 | 1.00 | 13.67 |
| 1,000 | 1 | 16.924 | 4.180 | 11.831 | 11.637 | 0.037 | 0.056 | 0.703 | 0.117 | 1 | 2.33 | 5.83 |
| 1,000 | 2 | 10.829 | 3.100 | 7.088 | 6.914 | 0.033 | 0.053 | 0.470 | 0.086 | 1 | 2.83 | 7.17 |
| 1,000 | 4 | 8.744 | 2.962 | 5.298 | 5.109 | 0.039 | 0.000 | 0.366 | 0.080 | 0 | 2.83 | 7.33 |

The last three columns are means over the 6 ticks: water updates are counted as ticks; group searches and route searches (order and U-MOVE.019) per tick, against means over all measured ticks of 0.77 groups and 8.42 searches (2,400 entities) and 1.32 groups and 3.45 searches (1,000). Measured ticks 66 and 584 are among the slowest in every first run with 2,400 entities, and ticks 574, 594, 66 and 542 in every first run with 1,000, because the workload is the same on every thread count. With 2,400 entities on 4 threads the targets took 3.1 ms in the slow ticks of the first run, against 0.15 ms on average; this did not recur in the medians over all runs (0.77 ms), and its cause was not found. In the first runs, the 6 slowest ticks need 3.0 to 4.6 ms of upkeep (medians over all runs 1.6 to 5.6 ms) against a mean of 0.34 to 0.73 ms over all ticks, and 2.0 to 11.6 ms of order searches against a mean of 0.22 to 0.50 ms. Sight takes 0.37 to 1.56 ms in them, 1.1 to 1.6 times its mean.

Which step of the upkeep: a development run after the timed runs (temporary timer per upkeep step, removed afterwards; 2,400 and 1,000 entities on 1 thread; load 0.63, so the times are high) showed the upkeep of the slow ticks made of the landmark propagation (11.9, 6.6 and 5.4 ms in measured ticks 66, 7 and 302 with 2,400 entities; 13.6 and 11.0 ms in ticks 66 and 3 with 1,000) and of numbering every area again (1.2 to 1.5 ms in ticks 66 and 312 with 2,400 entities, 66 and 542 with 1,000). The remaining slow ticks (584 and 12 with 2,400 entities; 574 and 594 with 1,000) have an upkeep of 0.4 to 0.8 ms and are slow by their order searches. Over all ticks of that run the landmark propagation took 0.18 ms (2,400) and 0.28 ms (1,000) of the mean upkeep, the block rebuilds 0.32 ms.

### Result of the fourth run

**6 of 6 cases pass**, against 5 of 6 in the third run. With the sight of this task, 2,400 entities on 1 thread take 2.236 ms (third run 2.544 ms, fail); one of its 5 runs lay above 2.5 ms (2.551 ms), the median lies 0.26 ms below. The state of every run is that of the third run.

| Sight, ms per tick | 2,400 × 1 | 2,400 × 2 | 2,400 × 4 | 1,000 × 1 | 1,000 × 2 | 1,000 × 4 |
|---|---|---|---|---|---|---|
| Third run | 1.253 | 1.003 | 0.818 | 0.716 | 0.553 | 0.493 |
| Fourth run | 0.965 | 0.662 | 0.460 | 0.542 | 0.373 | 0.266 |

What the numbers say:

1. **The counts fell from about 0.50 ms to 0.14 ms per tick** (2,400 entities, 1 thread): only 55 difference entries per observer computed are applied, against 2 × 184 cells counted and removed in the third run.
2. **The observer computations take about 45 % fewer instructions**, but their time fell less: compute (with the differences) takes 0.79 ms on 1 thread, the observer computations alone about 0.65 ms against 0.75 – 0.85 ms in the profile before the change. Reading the ground and the slope ranks of each cell, one lane at a time, is now the largest share.
3. **Sight now gains from more threads** (0.965, 0.662, 0.460 ms on 1, 2, 4 threads), because the differences moved into the jobs; the counts (0.14 – 0.17 ms) and finding the observers stay on the main thread.
4. **The slowest ticks are not made by sight.** In them the landmark propagation of the upkeep or the order searches take several milliseconds. The 99th-percentile tick stays above 2.5 ms in every case (4.8 – 10.6 ms).

**Next change to measure**, if a margin or the 99th-percentile tick matters: the landmark propagation of the upkeep (largest part of the slowest ticks, up to 13.6 ms in one tick), then the order searches of an order tick (up to 11.6 ms with 1,000 entities on 1 thread; the search inside a block over precomputed step lists named by the third run was not built in this task), then, within sight, the counts as one job per player on 2 and 4 threads.

### Commands of the fourth run

From `prototypes/HX-01`: `cargo build --release`, then `MODE=sight sh measure-tick.sh > results-tick-sight.txt`, `python3 summarize-tick.py results-tick-sight.txt`, `python3 summarize-rules.py results-tick-sight.txt` and `python3 summarize-sight.py results-tick-sight.txt`. One run: `flock /tmp/hx-measure.lock target/release/tick <entities> <threads> sight`. Tests: `cargo test --release --test tick_sight`. Profile: `valgrind --tool=callgrind target/release/tick 2400 1 200 sight` with `CARGO_PROFILE_RELEASE_DEBUG=true`.
