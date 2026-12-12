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
