# One tick within 2.5 ms on hexagonal cells: entity count, cores and map size

This report measures, on hexagonal cells, which combinations of entity count, number of processor cores and largest map size keep the server's work per tick within the 2.5 ms of §19.4, and checks that every fast method and every parallel run gives the same result as the direct method on one core. Task `HX-21` writes it with the prototype `prototypes/HX-01/`. It continues `docs/measurements/hex-speed-gaps.md` (task `HX-19`), which measured 3.285 ms per tick at 512 × 512 cells with 2,400 entities on one core.

Terms used here:

- A **cell** is a hexagonal column of the map (§3.2); a **prism** is the volume of one cell at one level (`docs/decisions/2026-12-12-hex-switch.md`, section 2).
- A **tick** is one step of the simulation, 1/20 s of game time (§19.4).
- A **block** is a square of 16 × 16 cells in offset coordinates (column, row), as in `HX-19`.
- An **entity** is a unit in the sense of §10.1: a soldier unit of 1 to 6 soldiers, a worker or a spy. Each entity walks, sees and searches for targets as one body; routes, steps, sight and target search are computed once per entity, whatever the number of soldiers in it.
- The **direct method** computes a result again from the whole state in every tick. The **fast method** computes again only what a change can have altered (`HX-19`).
- A **job** is a part of the work of one rule that reads the state and writes only its own output (§19.4, "Parallel jobs write separate data"). A **core count** N is the number of threads that run the jobs: the main thread and N − 1 further threads.
- **Per tick** is a mean over the ticks of one run, in milliseconds.

## Cases, fixed before any measurement

These cases, the counting, the pass condition and the determinism condition were written and committed before any code of this task ran. They are not changed after the numbers are known.

The grid of cases is every combination of:

- **Entities** 2,400, 1,600, 1,000 and 600;
- **Cores** N = 1, 2 and 4;
- **Largest map** 512 × 512, 384 × 384 and 256 × 256 cells.

That is 36 cases.

**Why these entity counts.** The population target is 300 per player and 8 players, 2,400 population in a match (§9.2). Population counts one per soldier, one per worker and one per spy (§4.4, §9.2), and a combined unit counts as its number of soldiers (§4.4, §9.2). A soldier unit holds 1 to 6 soldiers (§10.1) and walks as one body (§10.5: "Each unit stands on one cell, whatever its size"). The same 2,400 population therefore makes between 400 entities (every soldier in a unit of 6, no workers) and 2,400 entities (every soldier alone). The GDD fixes no share of workers and spies and no mean unit size; the four counts below rest on the stated assumptions, each per player with population 300:

| Entities in a match | Per player | Workers and spies | Soldier units | Soldiers per unit | Assumption |
|---|---|---|---|---|---|
| 2,400 | 300 | 100 | 200 | 1 | No soldier is merged: the largest entity count that population 300 allows. |
| 1,600 | 200 | 100 | 100 | 2 | Soldiers fight as duals, since every dual beats every single (§10.3). |
| 1,000 | 125 | 50 | 75 | 3 or 4 (50 units of 3, 25 of 4: 250 soldiers) | Soldiers fight as triples and quadruples; fewer workers late in a match. |
| 600 | 75 | 30 | 45 | 6 | Every soldier in a unit of the largest size (§10.1). |

One third of the population as workers and spies, and one spy in every 10 workers and spies, are assumptions of this task, not rules of the GDD.

**Values per entity.** A soldier unit of n soldiers has the attack range \(4.6+0.4\,n\) cells (§10.2) and the base sight radius \(R_0=5.6+0.4\,n\) cells (§10.6), rounded up to a whole cell because the sight tables of `src/sight2.rs` take whole radii: 6 for 1 soldier, 7 for 2 or 3, 8 for 4 to 6. Rounding up enlarges the counted work. A worker has the range of a single, 5 cells (§9.1), and \(R_0=5\) (§10.6). A spy has \(R_0=10\) (§10.6) and is given a range of 5 cells. Every entity searches for a target in every tick, also workers and spies, as in `HX-19`; this enlarges the counted work.

**Placement and movement**, as in `HX-19` except for the counts: the hilly map of the earlier measurements (seed 7) at the case's map size; 30 battle areas of 4 groups, the 4 groups of an area belonging to 4 different players, group g belonging to player g mod 8, so each player has 15 groups. A player's T = entities / 8 entities are split over its 15 groups as evenly as possible: its group k (k = 0 to 14 in placement order) holds ⌊(k+1)T/15⌋ − ⌊kT/15⌋ entities. A player's j-th entity in placement order is a worker or spy when ⌊(j+1)W/T⌋ > ⌊jW/T⌋, with W the workers and spies of the player; every 10th of these, starting with the first, is a spy. The player's soldier units u = 0, 1, … take ⌊(u+1)S/U⌋ − ⌊uS/U⌋ soldiers each, with S soldiers and U units per player. Each entity stands on its own cell at the start and steps to a neighbouring cell once every 10 ticks (2 cells per second, §10.2, §10.5); a group walks in one of 6 directions, chosen again every 50 ticks, and takes the next direction at a wall, the map edge or a cliff of 2 levels or more. 5 prisms are dug away in every tick, each the top prism of a random cell near one of 40 digging places, place k at the starting cell of the first entity of group 3k.

## Counting per tick, fixed before any measurement

The total per tick of a case is the sum of the parts below, each measured in the same run, in a release build. Times are taken only around the work of each part; walking, digging and the hashes lie outside the timed parts. The parts are those of `HX-19`, with routes and block rebuilds measured at each map size instead of taken from the second measurement.

| Part | Work counted | Ticks of one run | Cores |
|---|---|---|---|
| Water | Candidate C (`src/water.rs`) on the moving-water map of the second measurement at the case's map size (reservoir, basin and spring; sizes in fractions of the map side), updated in every 4th tick (`sim.slow_update.interval`); donors and receivers sorted by prism index before pairing (`sort_lists`, the order that `HX-19` result 3 found necessary). Mean over all ticks. | 1,200 | 1 |
| Route searches | Each entity receives a new order every 15 s on average (the rate of task `PP2-02`): entities / 300 searches per tick, as the hierarchical search of `src/hpa.rs` between two random open cells of the map, as in the second measurement. Tick t runs ⌊(t+1)·E/300⌋ − ⌊t·E/300⌋ searches, E the entity count. | 200 | 1 |
| Block rebuilds | 5 terrain changes per tick, each in another block, each rebuilding one block (as `HX-19` and the second measurement counted): 5 × (time to build the whole block graph of the map) / (number of blocks of the map). | one build | 1 |
| Sight on change | `src/sight3.rs`: an observer is computed again only when it steps into another cell or a prism changes that its last computation read. Finding these observers runs on one core. Computing them runs as jobs over ranges of the list of observers to compute, on N cores; each job writes only the visible cells and the read range of its own observers. The per-player counts of seeing observers are then raised and lowered in ascending observer identifier on one core, the same order as the one-core method. | 200 | N (jobs), 1 (rest) |
| Targets | Block lists of `src/targets.rs`: list upkeep on one core; each entity's search for the nearest enemy within its range runs as jobs over ranges of entities on N cores, each job writing only the targets of its own entities. | 200 | N (jobs), 1 (upkeep) |
| Fog memory | Fast method of `src/fog.rs` (changes only) for 8 players. | 200 | 1 |
| Blast query | One query per tick at a random cell, all entities within 7 cell widths, through the block lists. | 200 | 1 |

The water part does not run as jobs over the regions of `F-JOBS.001`: candidate C forms bodies of water that cross region bounds and moves a prism from any column of a body to any other, so a job per region would write cells of other regions. Dividing it by regions needs a change of the water rule, which this task does not make. Route searches and block rebuilds also stay on one core.

The jobs of one rule are handed to the N threads in chunks of a fixed number of observers or entities, in whichever order the threads take them; the result does not depend on that order, because each job writes only its own entries. The threads are started once per run and wait between rules; the time of handing out jobs and of waiting for the last job is inside the timed parts.

## Pass condition, fixed before any measurement

1. **Runs.** Each case runs at least 5 times as separate processes. A case's total is the median of the totals of its runs; the lowest and highest run are reported beside it.
2. **Time.** A case passes on time if its median total is at most 2.5 ms (§19.4: at least 20 times faster than real time at 20 ticks per second). A case whose median passes but whose highest run exceeds 2.5 ms is reported as "pass, range crosses 2.5 ms"; it still passes.
3. **Determinism.** In every run of a case, these hashes (FNV-1a, 64 bits) equal those of the direct method on one core for the same map size and entity count:
   - sight: per tick, per player and cell, visible or not;
   - targets: per tick, per entity, the identifier of its target or none;
   - fog memory: at the end of the run, per player and every cell it has seen, the remembered column (direct method: full copies);
   - blast queries: per query, the sorted identifiers found.

   The direct method on one core runs once per map size and entity count. For N = 2 and 4 the hashes must also equal those of N = 1. A difference in any run fails the case, whatever its time.
4. **Verdict.** A case passes if points 2 and 3 pass.
5. **Largest passing combination.** For each core count, the report names the largest map at which some entity count passes, and at that map the largest entity count that passes; it also lists, for each map size, the largest entity count that passes.

## Machine

The machine of the earlier measurements: a shared virtual machine with 4 cores. Other sessions may run heavy work on the same machine at the same time; times can therefore vary between runs, and the 4-core cases compete most with that work. The reference machine of §19.4 is not known: no rule names the processor on which the server must reach 20 times real time.

## What was built

Everything above this section was committed in `52a5f06` before any code of this task ran. The machine: Intel(R) Xeon(R) Processor @ 2.10GHz, 4 cores, 16,087 MiB, a shared virtual machine; rustc 1.97.0 pinned by `rust-toolchain.toml`; `cargo build --release` of `prototypes/HX-01`.

Commands: `cd prototypes/HX-01 && sh measure4.sh > results4.txt && python3 summarize4.py results4.txt`. The raw output is `prototypes/HX-01/results4.txt`. Code added to the prototype, hex only:

- `src/units.rs`: `Population::mix`, the placement and the mix of soldier units, workers and spies stated above for each entity count.
- `src/targets.rs`: `fast_one`, the search of one entity, which `fast` now calls for every entity (same results).
- `src/sight3.rs`: `tick` split into `mark_changes` (finding the observers to compute again) and the computing and counting, with `take_dirty`, `apply`, `give_back`, `surface` and `low`, so that the binary can compute the observers as jobs. `tick` still does both parts in the same order.
- `src/sight2.rs`: `SightTables` can be copied, so that each thread has its own working arrays.
- `src/water.rs`: the comment of `sort_lists`; this task measures water with it on.
- `src/tickfit.rs`, part of the binary only: the threads that run the jobs (started once per run; a thread waits between rules by spinning, then by yielding the processor), the parts of the count, the direct methods on one core, and the commands `tickfit <side> <entities> <threads> <runs>` and `tickfit-direct <side> <entities>`. The library stays without the standard library.
- `tests/tick_fit.rs`: the mix of each entity count gives 300 population per player and the stated counts; sight split into marking, computing and counting gives the same counts and the same cells entering sight as `tick`; the search of one entity gives the targets of `fast` and of the direct method.

`measure4.sh` runs the 5 runs of all 36 cases interleaved (round 1 of every case, then round 2, and so on), each run a separate process, each holding the lock `/tmp/hx-measure.lock` so that no other session's timed run ran at the same time. Other sessions still built and tested on the machine during the runs: the 1-minute load average before a run had a median of 1.89 (lowest 1.23, highest 2.76) on 4 cores.

**Deviation.** A first complete set of the 180 runs was taken before the coordinator of the parallel sessions ordered every timed run to hold that lock; it was discarded and the whole set taken again under the lock. Its summary was seen before the second set ran. The cases, the counting and the conditions were not changed between the two sets; they are those of `52a5f06`.

`cargo test --release` passes (12 tests) and `cargo build --release --lib --target aarch64-unknown-none` passes.

## Results

Times are "median (lowest run – highest run)" of 5 runs, in ms per tick. The columns of the parts are the medians of each part over the 5 runs; medians of parts need not add up to the median of the totals. Water, routes, rebuilds, fog and the blast query run on one core in every case; sight and targets run as jobs on the case's core count.

| Map | Entities | Cores | Total per tick | Water | Routes | Rebuilds | Sight | Targets | Fog | Blast | Same as direct, one core | Verdict |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 512 | 2,400 | 1 | 3.552 (3.440 – 3.952) | 0.318 | 0.805 | 0.402 | 1.726 | 0.338 | 0.008 | 0.001 | yes | **fail** |
| 512 | 2,400 | 2 | 2.988 (2.739 – 3.614) | 0.282 | 0.831 | 0.448 | 1.235 | 0.189 | 0.009 | 0.001 | yes | **fail** |
| 512 | 2,400 | 4 | 2.595 (2.362 – 2.779) | 0.288 | 0.790 | 0.384 | 0.874 | 0.124 | 0.008 | 0.001 | yes | **fail** |
| 512 | 1,600 | 1 | 2.704 (2.599 – 3.283) | 0.300 | 0.548 | 0.397 | 1.286 | 0.184 | 0.008 | 0.001 | yes | **fail** |
| 512 | 1,600 | 2 | 2.367 (2.063 – 2.461) | 0.303 | 0.578 | 0.440 | 0.905 | 0.109 | 0.008 | 0.001 | yes | pass |
| 512 | 1,600 | 4 | 2.261 (2.060 – 2.502) | 0.314 | 0.590 | 0.400 | 0.697 | 0.093 | 0.009 | 0.001 | yes | pass, range crosses 2.5 ms |
| 512 | 1,000 | 1 | 2.404 (2.204 – 2.508) | 0.309 | 0.456 | 0.497 | 1.047 | 0.107 | 0.009 | 0.001 | yes | pass, range crosses 2.5 ms |
| 512 | 1,000 | 2 | 1.815 (1.671 – 2.211) | 0.296 | 0.344 | 0.394 | 0.659 | 0.062 | 0.009 | 0.001 | yes | pass |
| 512 | 1,000 | 4 | 1.559 (1.530 – 6.406) | 0.328 | 0.337 | 0.394 | 0.436 | 0.066 | 0.008 | 0.000 | yes | pass, range crosses 2.5 ms |
| 512 | 600 | 1 | 1.604 (1.512 – 1.657) | 0.290 | 0.204 | 0.394 | 0.622 | 0.057 | 0.007 | 0.000 | yes | pass |
| 512 | 600 | 2 | 1.420 (1.280 – 1.528) | 0.306 | 0.203 | 0.385 | 0.452 | 0.045 | 0.008 | 0.000 | yes | pass |
| 512 | 600 | 4 | 1.657 (1.285 – 4.595) | 0.282 | 0.262 | 0.463 | 0.353 | 0.130 | 0.007 | 0.000 | yes | pass, range crosses 2.5 ms |
| 384 | 2,400 | 1 | 3.388 (3.064 – 3.775) | 0.139 | 0.598 | 0.390 | 1.822 | 0.361 | 0.008 | 0.001 | yes | **fail** |
| 384 | 2,400 | 2 | 2.664 (2.593 – 3.105) | 0.148 | 0.610 | 0.392 | 1.270 | 0.216 | 0.008 | 0.001 | yes | **fail** |
| 384 | 2,400 | 4 | 2.263 (2.088 – 5.131) | 0.139 | 0.593 | 0.377 | 0.993 | 0.175 | 0.007 | 0.001 | yes | pass, range crosses 2.5 ms |
| 384 | 1,600 | 1 | 2.483 (2.251 – 2.863) | 0.142 | 0.413 | 0.368 | 1.358 | 0.189 | 0.008 | 0.001 | yes | pass, range crosses 2.5 ms |
| 384 | 1,600 | 2 | 2.118 (1.949 – 2.731) | 0.137 | 0.466 | 0.425 | 0.958 | 0.130 | 0.008 | 0.001 | yes | pass, range crosses 2.5 ms |
| 384 | 1,600 | 4 | 1.783 (1.600 – 3.233) | 0.135 | 0.429 | 0.411 | 0.675 | 0.086 | 0.008 | 0.001 | yes | pass, range crosses 2.5 ms |
| 384 | 1,000 | 1 | 1.787 (1.731 – 2.168) | 0.140 | 0.245 | 0.371 | 0.943 | 0.097 | 0.007 | 0.000 | yes | pass |
| 384 | 1,000 | 2 | 1.560 (1.314 – 1.887) | 0.193 | 0.246 | 0.406 | 0.646 | 0.058 | 0.007 | 0.001 | yes | pass |
| 384 | 1,000 | 4 | 1.389 (1.237 – 2.108) | 0.158 | 0.248 | 0.373 | 0.485 | 0.059 | 0.007 | 0.000 | yes | pass |
| 384 | 600 | 1 | 1.358 (1.278 – 1.408) | 0.159 | 0.149 | 0.378 | 0.603 | 0.054 | 0.007 | 0.000 | yes | pass |
| 384 | 600 | 2 | 1.406 (1.134 – 1.533) | 0.173 | 0.193 | 0.399 | 0.473 | 0.043 | 0.007 | 0.000 | yes | pass |
| 384 | 600 | 4 | 1.097 (1.041 – 3.331) | 0.175 | 0.169 | 0.416 | 0.311 | 0.043 | 0.007 | 0.000 | yes | pass, range crosses 2.5 ms |
| 256 | 2,400 | 1 | 3.615 (3.516 – 4.569) | 0.089 | 0.512 | 0.431 | 2.014 | 0.605 | 0.006 | 0.001 | yes | **fail** |
| 256 | 2,400 | 2 | 2.842 (2.572 – 3.895) | 0.083 | 0.566 | 0.441 | 1.466 | 0.374 | 0.006 | 0.001 | yes | **fail** |
| 256 | 2,400 | 4 | 2.405 (2.101 – 4.467) | 0.083 | 0.501 | 0.464 | 1.105 | 0.209 | 0.008 | 0.001 | yes | pass, range crosses 2.5 ms |
| 256 | 1,600 | 1 | 2.958 (2.498 – 3.078) | 0.088 | 0.358 | 0.436 | 1.562 | 0.323 | 0.006 | 0.001 | yes | **fail** |
| 256 | 1,600 | 2 | 2.028 (1.963 – 2.785) | 0.088 | 0.322 | 0.394 | 1.049 | 0.179 | 0.007 | 0.001 | yes | pass, range crosses 2.5 ms |
| 256 | 1,600 | 4 | 1.736 (1.544 – 2.018) | 0.109 | 0.298 | 0.376 | 0.825 | 0.139 | 0.008 | 0.001 | yes | pass |
| 256 | 1,000 | 1 | 1.947 (1.770 – 2.662) | 0.089 | 0.226 | 0.369 | 1.084 | 0.163 | 0.006 | 0.001 | yes | pass, range crosses 2.5 ms |
| 256 | 1,000 | 2 | 1.502 (1.364 – 1.614) | 0.085 | 0.203 | 0.383 | 0.711 | 0.088 | 0.006 | 0.001 | yes | pass |
| 256 | 1,000 | 4 | 1.327 (1.228 – 1.946) | 0.085 | 0.208 | 0.440 | 0.498 | 0.177 | 0.006 | 0.001 | yes | pass |
| 256 | 600 | 1 | 1.498 (1.301 – 1.792) | 0.085 | 0.126 | 0.485 | 0.730 | 0.085 | 0.006 | 0.000 | yes | pass |
| 256 | 600 | 2 | 1.151 (1.037 – 1.341) | 0.076 | 0.110 | 0.365 | 0.509 | 0.051 | 0.006 | 0.000 | yes | pass |
| 256 | 600 | 4 | 0.970 (0.921 – 1.126) | 0.080 | 0.111 | 0.370 | 0.323 | 0.035 | 0.005 | 0.001 | yes | pass |

**Determinism.** In all 180 runs the hashes of sight, targets, fog memory and blast queries equal those of the direct method on one core for the same map and entity count, and those of the 1-core runs; water and route hashes are the same in every run of a map and entity count. Every case passes point 3.

Work done, equal in every run of a map and entity count:

| Map | Entities | Observers computed per tick | Unit-ticks with a target, of 200 × entities | Routes found, of searches |
|---|---|---|---|---|
| 512 | 2,400 | 410.2 | 118,114 of 480,000 | 1,544 of 1,600 |
| 512 | 1,600 | 279.4 | 75,936 of 320,000 | 1,030 of 1,066 |
| 512 | 1,000 | 177.2 | 44,209 of 200,000 | 643 of 666 |
| 512 | 600 | 109.9 | 29,911 of 120,000 | 383 of 400 |
| 384 | 2,400 | 427.5 | 124,715 of 480,000 | 1,595 of 1,600 |
| 384 | 1,600 | 292.7 | 76,531 of 320,000 | 1,063 of 1,066 |
| 384 | 1,000 | 186.6 | 47,244 of 200,000 | 664 of 666 |
| 384 | 600 | 113.9 | 30,972 of 120,000 | 399 of 400 |
| 256 | 2,400 | 513.7 | 237,851 of 480,000 | 1,600 of 1,600 |
| 256 | 1,600 | 353.0 | 150,591 of 320,000 | 1,066 of 1,066 |
| 256 | 1,000 | 225.8 | 92,969 of 200,000 | 666 of 666 |
| 256 | 600 | 139.2 | 56,740 of 120,000 | 400 of 400 |

**Largest passing combination** (pass condition, point 5):

| Cores | Largest map with a passing case | Largest passing entity count at 512 / 384 / 256 cells |
|---|---|---|
| 1 | 512, with 1,000 entities | 1,000 / 1,600 / 1,000 |
| 2 | 512, with 1,600 entities | 1,600 / 1,600 / 1,600 |
| 4 | 512, with 1,600 entities | 1,600 / 2,400 / 2,400 |

## Result

27 of 36 cases pass and 9 fail; every case gives the same results as the direct method on one core. The 2,400 population of 8 players at 300 fits at 512 × 512 cells on 1 core if it forms at most 1,000 entities (soldiers mostly in units of 3 or 4), and on 2 or 4 cores if it forms at most 1,600 entities (soldiers in duals). 2,400 entities, every soldier alone, fail at 512 cells on every core count (2.595 ms on 4 cores) and pass only on 4 cores at 384 and 256 cells, with the highest run above 2.5 ms in both.

What the numbers say:

1. **Entities.** Sight, targets and routes grow with the entity count; at 512 cells on 1 core the total falls from 3.552 ms at 2,400 entities to 1.604 ms at 600. Water and block rebuilds do not depend on entities and take about 0.7 ms at 512 cells (0.3 water, 0.4 rebuilds), more than a quarter of the budget.
2. **Cores.** Running sight and targets as jobs saves 0.56 ms at 512 cells with 2,400 entities on 2 cores and 0.96 ms on 4 cores; sight falls from 1.726 to 0.874 ms on 4 cores, half, not a quarter, because finding the observers to compute and keeping the counts stay on one core and the threads wait for the last job. With 600 entities 4 cores save nothing measurable (1.657 against 1.604 ms on 1 core, with one run at 4.595 ms): the jobs are too small for the cost of handing them out on a shared machine.
3. **Map size.** A smaller map does not make the tick cheaper in this counting. Water and routes fall with the map (water 0.32 to 0.09 ms, routes at 2,400 entities 0.81 to 0.51 ms), but the 30 battle areas stand closer together, so more entities have enemies within range and more observers are computed again after each step and each dug prism (410 per tick at 512 cells, 514 at 256). At 2,400 entities on 1 core, 256 cells cost 3.615 ms against 3.552 at 512. The largest map therefore does not set the limit alone; the entity count and the density of the fighting do.
4. **Spread.** On this shared machine the highest of 5 runs lay up to about 4 times the median (512 cells, 1,000 entities, 4 cores: 6.406 against 1.559 ms), most often in 4-core cases, which compete most with other work. 12 of the 27 passing cases have their highest run above 2.5 ms.
5. **Water** measured 0.28 – 0.33 ms per tick at 512 cells, twice the 0.154 ms of the second measurement on the same map, with the pairing sorted by prism index and on a machine under load. Which of the two causes the difference was not measured.

## Methods that could close the gap, not measured

- Route searches as jobs: each search reads the block graph and writes only its own route; 0.8 ms at 2,400 entities would divide among cores as target search does.
- Rebuilding a block's stored routes only for the block that changed, and as jobs per changed block; the counting estimates 0.4 ms from the build of the whole graph and no rebuild of a single block was run.
- Units ordered together sharing one route (task `PP2-02` lets the units of a group share one route), which divides the route searches by the size of a group.
- Fewer target searches: a unit whose target stays in range keeps it without a new search, and a unit far from every enemy block finds none at once (`HX-19`, result 1).
- Water as jobs over the bodies of water, each body one job, if the water rule makes bodies independent within one update.
- A thread that waits on a blocking primitive instead of spinning, and pinning threads to cores, which may lower the spread on a shared machine.

## Values not measured

- Towers and buildings as observers and tower target search (§4.3, §10.6).
- The reference machine of §19.4, the build machine and the owner's PC; a 64-bit ARM processor (only the build for `aarch64-unknown-none` was checked).
- More than 4 cores.
- Entity counts and mixes other than the four stated, and populations above 300 per player.
