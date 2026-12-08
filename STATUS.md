# STATUS

State of every task of `PLAN.md` Part 4. One line is one task and one Claude session.

States: open, in work, waiting for review, waiting for the owner, done, split, not performed.
A session sets "in work" before it changes anything, and sets the final state with the commit and the number of sessions used.
A defect found outside a task is added under "Defects outside tasks" and is not corrected by the session that found it.

## `PP0` — The repository is ready for task sessions

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `PP0-01` | Write `CLAUDE.md` from Part 9, `STATUS.md` with one line per task of Part 4, and the template of a task file | waiting for the owner (check O) | this commit | 1 |
| `PP0-02` | Create `spec/`: README with the file template and identifier rules of Part 5, `questions.md`, `changes.md`. Build the tool that writes `spec/index.md` and fails on a duplicate identifier, a rule without identifier, or a number that `params.toml` lacks | done after review and correction (52 tests; open items in `spec/README.md` section 9) | this commit | 1 |
| `PP0-03` | Setup script for the session machine: pinned Rust, the Godot program, export files (`GJ-09`) | done (script ran; Godot 4.7.2 starts) | this commit | 1 |
| `PP0-04` | First automated build: runs `tools/spec-index` on every push | done (build passed) | d26c2b5 | 1 |
| `PP0-05` | Second copy of the repository, updated daily. The owner creates the second location (`GJ-04`) | not performed (Part 0, decision 9) | | |
| `PP0-06` | Try to obtain a picture from Godot in a cloud session by drawing without a screen into a file; record the method or the failure (`RP-05`) | waiting for the owner (picture: docs/measurements/PP0-06.png) | this commit | 1 |
| `PP0-07` | Glossary, first version: every term the GDD defines, with its section | waiting for the owner (533 entries, corrected after review) | this commit | 1 |
| `PP0-08` | `params.toml`, first version: one entry per row of §23 with identifier, value, unit, status and section. A test proves that every row of §23 has an entry | done after review and correction (161 entries) | this commit | 1 |
| `PP0-09` | Record the 8 decisions of Part 0 and the answers to `Q-01`–`Q-05` as dated entries | done | this commit | 1 |
| `PP0-10` | Change §20 of the GDD into a pointer to this plan, if the owner approves | not performed (Part 0, decision 9) | | |

## `PP1` — Foundation

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `PP1-01a` | write `F1-numbers-time-jobs.md` | open | | |
| `PP1-01b` | review `F1-numbers-time-jobs.md` | open | | |
| `PP1-01c` | correct `F1-numbers-time-jobs.md` | open | | |
| `PP1-02a` | write `F2-state-snapshots.md` | open | | |
| `PP1-02b` | review `F2-state-snapshots.md` | open | | |
| `PP1-02c` | correct `F2-state-snapshots.md` | open | | |
| `PP1-03a` | write `A1-automated-build.md` | open | | |
| `PP1-03b` | review `A1-automated-build.md` | open | | |
| `PP1-03c` | correct `A1-automated-build.md` | open | | |
| `PP1-04a` | write `F3-parameters-match-setup.md` | open | | |
| `PP1-04b` | review `F3-parameters-match-setup.md` | open | | |
| `PP1-04c` | correct `F3-parameters-match-setup.md` | open | | |
| `PP1-05a` | write `N1-protocol-server-bridge.md` | open | | |
| `PP1-05b` | review `N1-protocol-server-bridge.md` | open | | |
| `PP1-05c` | correct `N1-protocol-server-bridge.md` | open | | |
| `PP1-06` | Workspace with the five crates and the Godot project; pinned versions; build rules that reject floating-point types and hash maps in `crates/sim` (`RT-07`) | open | | |
| `PP1-07` | Fixed-point number type; tables for exp, ln and square root; tests against reference values (`GJ-07`) | open | | |
| `PP1-08` | Tick loop, tick-stamped commands in fixed order, seeded random generator | open | | |
| `PP1-09` | State store: reversible state, ledger, ordered collections | open | | |
| `PP1-10` | Snapshots, command log, replay to a tick. Test on one unit on flat ground: step, save, step, rewind, compare | open | | |
| `PP1-11` | Parallel jobs that merge in fixed order. Test: 1 thread and 16 threads give equal state | open | | |
| `PP1-12` | Loader of `params.toml`. The build fails when code reads a parameter the file lacks | open | | |
| `PP1-13` | Protocol messages for commands and views; the in-process server, first version | open | | |
| `PP1-14` | `godot-bridge`, and a Godot scene that draws one unit moving | open | | |
| `PP1-15` | `sim-ffi` C interface; build of `sim` and `protocol` for `aarch64-unknown-none` | open | | |
| `PP1-16` | Automated build, complete: tests, determinism check on three systems, Godot match without a window, packages. Record the cost of one run | open | | |
| `PP1-17` | Milestone audit (Part 9). Recompute Part 8 from the sessions used so far | open | | |

## `PP2` — Prototypes and measurements

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `PP2-01` | Water and soil speed. Three candidate water rules on maps of 128, 256, 512 and 1,024 cells per side; four scenario tests each: dam break, U-shaped tunnel, pond from a spring, sluice opening (`RT-01`, `RT-02`) | open | | |
| `PP2-02` | Pathfinding. 2,000 units on a 512-cell map with 100 terrain changes per second (`RT-04`) | open | | |
| `PP2-03` | Memory, snapshot size, and time to restore and replay, in a scripted 3-hour match with digging and water (`RT-03`) | open | | |
| `PP2-04` | Terrain and views in Godot on a generated 512-cell map with continuous digging: smoothed ground, see-through ground, level views, water (`RT-05`) | open | | |
| `PP2-05` | Size of one player's view stream during a large fight beside flowing water (`RT-06`) | open | | |
| `PP2-06` | Digging, level views, drawing tools, and undermining under three candidate cavity rules (`RD-09`; §21) | open | | |
| `PP2-07` | Art test: one soldier of each type, a 6-soldier unit, a worker, a tower, a wall with a gate, terrain, by the cheapest method (`RP-01`) | open | | |
| `PP2-08` | Summary: each measured value beside its threshold; the list of decisions the owner must make | open | | |
| `PP2-09` | Delete `prototypes/`. Record the decisions in `params.toml` and `docs/decisions/` | open | | |

## `PP3` — Rule specification

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `PP3-01a` | write `W1-terrain.md` | open | | |
| `PP3-01b` | review `W1-terrain.md` | open | | |
| `PP3-01c` | correct `W1-terrain.md` | open | | |
| `PP3-02a` | write `U1-units.md` | open | | |
| `PP3-02b` | review `U1-units.md` | open | | |
| `PP3-02c` | correct `U1-units.md` | open | | |
| `PP3-03a` | write `W2-water.md` | open | | |
| `PP3-03b` | review `W2-water.md` | open | | |
| `PP3-03c` | correct `W2-water.md` | open | | |
| `PP3-04a` | write `U2-movement.md` | open | | |
| `PP3-04b` | review `U2-movement.md` | open | | |
| `PP3-04c` | correct `U2-movement.md` | open | | |
| `PP3-05a` | write `E1-resources.md` | open | | |
| `PP3-05b` | review `E1-resources.md` | open | | |
| `PP3-05c` | correct `E1-resources.md` | open | | |
| `PP3-06a` | write `W3-channels.md` | open | | |
| `PP3-06b` | review `W3-channels.md` | open | | |
| `PP3-06c` | correct `W3-channels.md` | open | | |
| `PP3-07a` | write `U4-combat.md` | open | | |
| `PP3-07b` | review `U4-combat.md` | open | | |
| `PP3-07c` | correct `U4-combat.md` | open | | |
| `PP3-08a` | write `U3-workers-unit-behaviour.md` | open | | |
| `PP3-08b` | review `U3-workers-unit-behaviour.md` | open | | |
| `PP3-08c` | correct `U3-workers-unit-behaviour.md` | open | | |
| `PP3-09a` | write `S1-buildings.md` | open | | |
| `PP3-09b` | review `S1-buildings.md` | open | | |
| `PP3-09c` | correct `S1-buildings.md` | open | | |
| `PP3-10a` | write `X1-digging-tunnels.md` | open | | |
| `PP3-10b` | review `X1-digging-tunnels.md` | open | | |
| `PP3-10c` | correct `X1-digging-tunnels.md` | open | | |
| `PP3-11a` | write `W4-soil.md` | open | | |
| `PP3-11b` | review `W4-soil.md` | open | | |
| `PP3-11c` | correct `W4-soil.md` | open | | |
| `PP3-12a` | write `S2-towers.md` | open | | |
| `PP3-12b` | review `S2-towers.md` | open | | |
| `PP3-12c` | correct `S2-towers.md` | open | | |
| `PP3-13a` | write `E2-farming.md` | open | | |
| `PP3-13b` | review `E2-farming.md` | open | | |
| `PP3-13c` | correct `E2-farming.md` | open | | |
| `PP3-14a` | write `E3-forestry.md` | open | | |
| `PP3-14b` | review `E3-forestry.md` | open | | |
| `PP3-14c` | correct `E3-forestry.md` | open | | |
| `PP3-15a` | write `E5-market.md` | open | | |
| `PP3-15b` | review `E5-market.md` | open | | |
| `PP3-15c` | correct `E5-market.md` | open | | |
| `PP3-16a` | write `S3-walls.md` | open | | |
| `PP3-16b` | review `S3-walls.md` | open | | |
| `PP3-16c` | correct `S3-walls.md` | open | | |
| `PP3-17a` | write `S4-structure-damage.md` | open | | |
| `PP3-17b` | review `S4-structure-damage.md` | open | | |
| `PP3-17c` | correct `S4-structure-damage.md` | open | | |
| `PP3-18a` | write `S5-zone-victory.md` | open | | |
| `PP3-18b` | review `S5-zone-victory.md` | open | | |
| `PP3-18c` | correct `S5-zone-victory.md` | open | | |
| `PP3-19a` | write `W5-flooding-sluices-pumps.md` | open | | |
| `PP3-19b` | review `W5-flooding-sluices-pumps.md` | open | | |
| `PP3-19c` | correct `W5-flooding-sluices-pumps.md` | open | | |
| `PP3-20a` | write `W6-structural-support.md` | open | | |
| `PP3-20b` | review `W6-structural-support.md` | open | | |
| `PP3-20c` | correct `W6-structural-support.md` | open | | |
| `PP3-21a` | write `W7-map-generation.md` | open | | |
| `PP3-21b` | review `W7-map-generation.md` | open | | |
| `PP3-21c` | correct `W7-map-generation.md` | open | | |
| `PP3-22a` | write `U5-sight-fog.md` | open | | |
| `PP3-22b` | review `U5-sight-fog.md` | open | | |
| `PP3-22c` | correct `U5-sight-fog.md` | open | | |
| `PP3-23a` | write `E4-mining-recycling.md` | open | | |
| `PP3-23b` | review `E4-mining-recycling.md` | open | | |
| `PP3-23c` | correct `E4-mining-recycling.md` | open | | |
| `PP3-24a` | write `E6-population.md` | open | | |
| `PP3-24b` | review `E6-population.md` | open | | |
| `PP3-24c` | correct `E6-population.md` | open | | |
| `PP3-25a` | write `T1-crystals-rewind.md` | open | | |
| `PP3-25b` | review `T1-crystals-rewind.md` | open | | |
| `PP3-25c` | correct `T1-crystals-rewind.md` | open | | |
| `PP3-26a` | write `S6-gates-attack-alert.md` | open | | |
| `PP3-26b` | review `S6-gates-attack-alert.md` | open | | |
| `PP3-26c` | correct `S6-gates-attack-alert.md` | open | | |
| `PP3-27a` | write `X2-spoil-underground-buildings.md` | open | | |
| `PP3-27b` | review `X2-spoil-underground-buildings.md` | open | | |
| `PP3-27c` | correct `X2-spoil-underground-buildings.md` | open | | |
| `PP3-28a` | write `P1-production-combining.md` | open | | |
| `PP3-28b` | review `P1-production-combining.md` | open | | |
| `PP3-28c` | correct `P1-production-combining.md` | open | | |
| `PP3-29a` | write `T2-time-worms.md` | open | | |
| `PP3-29b` | review `T2-time-worms.md` | open | | |
| `PP3-29c` | correct `T2-time-worms.md` | open | | |
| `PP3-30a` | write `U7-siege-brutes.md` | open | | |
| `PP3-30b` | review `U7-siege-brutes.md` | open | | |
| `PP3-30c` | correct `U7-siege-brutes.md` | open | | |
| `PP3-31a` | write `U8-mutants-healing.md` | open | | |
| `PP3-31b` | review `U8-mutants-healing.md` | open | | |
| `PP3-31c` | correct `U8-mutants-healing.md` | open | | |
| `PP3-32a` | write `P2-research.md` | open | | |
| `PP3-32b` | review `P2-research.md` | open | | |
| `PP3-32c` | correct `P2-research.md` | open | | |
| `PP3-33a` | write `G1-gliders-anti-air.md` | open | | |
| `PP3-33b` | review `G1-gliders-anti-air.md` | open | | |
| `PP3-33c` | correct `G1-gliders-anti-air.md` | open | | |
| `PP3-34a` | write `U6-intelligence-field-merging.md` | open | | |
| `PP3-34b` | review `U6-intelligence-field-merging.md` | open | | |
| `PP3-34c` | correct `U6-intelligence-field-merging.md` | open | | |
| `PP3-35a` | write `Y1-spies-detection.md` | open | | |
| `PP3-35b` | review `Y1-spies-detection.md` | open | | |
| `PP3-35c` | correct `Y1-spies-detection.md` | open | | |
| `PP3-36a` | write `Y2-crystal-powers-explosives.md` | open | | |
| `PP3-36b` | review `Y2-crystal-powers-explosives.md` | open | | |
| `PP3-36c` | correct `Y2-crystal-powers-explosives.md` | open | | |
| `PP3-37a` | write `Y4-sabotage-field-medic.md` | open | | |
| `PP3-37b` | review `Y4-sabotage-field-medic.md` | open | | |
| `PP3-37c` | correct `Y4-sabotage-field-medic.md` | open | | |
| `PP3-38a` | write `Y3-conversion.md` | open | | |
| `PP3-38b` | review `Y3-conversion.md` | open | | |
| `PP3-38c` | correct `Y3-conversion.md` | open | | |
| `PP3-39` | Second review of file `W1` | open | | |
| `PP3-40` | Second review of file `U1` | open | | |
| `PP3-41` | Second review of file `E1` | open | | |
| `PP3-42` | Second review of file `S1` | open | | |
| `PP3-43` | Search the world files for a sequence of legal actions that wins without an answer or prevents a match from ending (`RD-07`) | open | | |
| `PP3-44` | The same search in the unit files | open | | |
| `PP3-45` | The same search in the structure and excavation files | open | | |
| `PP3-46` | The same search in the economy and production files | open | | |
| `PP3-47` | The same search in the spy files | open | | |
| `PP3-48` | The same search in the glider and time files | open | | |
| `PP3-49` | Check that every number in a rule file has its entry in `params.toml` with a status, and every term its glossary entry | open | | |

## `PP4` — Specification of presentation, network and surrounding features, and acceptance

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `PP4-01a` | write `V7-menus-setup-screen.md` | open | | |
| `PP4-01b` | review `V7-menus-setup-screen.md` | open | | |
| `PP4-01c` | correct `V7-menus-setup-screen.md` | open | | |
| `PP4-02a` | write `A6-statistics-crash-reports.md` | open | | |
| `PP4-02b` | review `A6-statistics-crash-reports.md` | open | | |
| `PP4-02c` | correct `A6-statistics-crash-reports.md` | open | | |
| `PP4-03a` | write `V2-terrain-water-drawing.md` | open | | |
| `PP4-03b` | review `V2-terrain-water-drawing.md` | open | | |
| `PP4-03c` | correct `V2-terrain-water-drawing.md` | open | | |
| `PP4-04a` | write `V3-units-buildings-look.md` | open | | |
| `PP4-04b` | review `V3-units-buildings-look.md` | open | | |
| `PP4-04c` | correct `V3-units-buildings-look.md` | open | | |
| `PP4-05a` | write `N2-player-views.md` | open | | |
| `PP4-05b` | review `N2-player-views.md` | open | | |
| `PP4-05c` | correct `N2-player-views.md` | open | | |
| `PP4-06a` | write `V1-camera-views.md` | open | | |
| `PP4-06b` | review `V1-camera-views.md` | open | | |
| `PP4-06c` | correct `V1-camera-views.md` | open | | |
| `PP4-07a` | write `N3-network-online-services.md` | open | | |
| `PP4-07b` | review `N3-network-online-services.md` | open | | |
| `PP4-07c` | correct `N3-network-online-services.md` | open | | |
| `PP4-08a` | write `V4-effects-sound.md` | open | | |
| `PP4-08b` | review `V4-effects-sound.md` | open | | |
| `PP4-08c` | correct `V4-effects-sound.md` | open | | |
| `PP4-09a` | write `V5-orders-drawing-tools.md` | open | | |
| `PP4-09b` | review `V5-orders-drawing-tools.md` | open | | |
| `PP4-09c` | correct `V5-orders-drawing-tools.md` | open | | |
| `PP4-10a` | write `A2-computer-players-balance-matches.md` | open | | |
| `PP4-10b` | review `A2-computer-players-balance-matches.md` | open | | |
| `PP4-10c` | correct `A2-computer-players-balance-matches.md` | open | | |
| `PP4-11a` | write `V6-panels.md` | open | | |
| `PP4-11b` | review `V6-panels.md` | open | | |
| `PP4-11c` | correct `V6-panels.md` | open | | |
| `PP4-12a` | write `A3-saving-recordings-spectators.md` | open | | |
| `PP4-12b` | review `A3-saving-recordings-spectators.md` | open | | |
| `PP4-12c` | correct `A3-saving-recordings-spectators.md` | open | | |
| `PP4-13a` | write `A4-tutorial.md` | open | | |
| `PP4-13b` | review `A4-tutorial.md` | open | | |
| `PP4-13c` | correct `A4-tutorial.md` | open | | |
| `PP4-14a` | write `A5-accessibility-localization.md` | open | | |
| `PP4-14b` | review `A5-accessibility-localization.md` | open | | |
| `PP4-14c` | correct `A5-accessibility-localization.md` | open | | |
| `PP4-15` | Contradiction review: world, excavation and structure files against each other | open | | |
| `PP4-16` | Contradiction review: unit, production and economy files against each other and against the first group | open | | |
| `PP4-17` | Contradiction review: spy, glider and time files against all rule files | open | | |
| `PP4-18` | Reversible-state review: every piece of state in any file is listed as reversible state or as ledger (§15.2, §15.3, §15.6) | open | | |
| `PP4-19` | Contradiction review: presentation, network and surrounding files against the rule files | open | | |
| `PP4-20` | Coverage review: every rule sentence of §3 to §18 has a rule with an identifier | open | | |
| `PP4-21` | Corrections from the six reviews (up to 6 tasks) | open | | |
| `PP4-22` | Test list: one planned test for every number the GDD states as a result of its rules (§19.7) | open | | |
| `PP4-23` | Exact content of the first playable version as a list of rule identifiers | open | | |
| `PP4-24` | Rewrite the task lists of Part 4 from `PP5` on from the accepted specification | open | | |
| `PP4-25` | Acceptance of the whole specification by the owner | open | | |

## `PP5` — First playable version built

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `PP5-01` | Terrain: cells, 15 levels, materials, deposits, surface properties; the text format of hand-made maps | open | | |
| `PP5-02` | Match setup for 2 players and starting conditions | open | | |
| `PP5-03` | Soldier units: composition, hit points, attacks, stacked resistance, range, height; all 83 units generated from the rules | open | | |
| `PP5-04` | Movement: speeds, slopes, falls, space a unit occupies | open | | |
| `PP5-05` | Pathfinding on changing terrain, with the passing rule for openings and one-unit-wide passages; speed test from `PP2-02` | open | | |
| `PP5-06` | Resources, storage maxima, drop-off rule, wild sources | open | | |
| `PP5-07` | Workers: kinds of work, carrying, drop-off | open | | |
| `PP5-08` | Combat: attack timing, projectiles, damage, death; the 195 fights of §10.2 as a test | open | | |
| `PP5-09` | Unit behaviour: which worker takes which job, repeated work, idle units, stances, automatic attack and choice of target | open | | |
| `PP5-10` | Buildings: placement, flat-ground rule, cost, construction by workers | open | | |
| `PP5-11` | Digging and mining: times, one cube per trip, human chains | open | | |
| `PP5-12` | Tunnels: width, height, mouths, movement underground | open | | |
| `PP5-13` | Soil piles: slope limit, sliding, burial | open | | |
| `PP5-14` | Towers: cost curve, raising, firing, housing | open | | |
| `PP5-15` | Walls: nodes and segments, height, raising, underground extension, movement on top | open | | |
| `PP5-16` | Structure hit points, damage, breaches, rubble, repair | open | | |
| `PP5-17` | City center, time tower, zone of control, capture, elimination, victory | open | | |
| `PP5-18` | Spoil sites, hauling, fill, ramps onto walls | open | | |
| `PP5-19` | Structural support, cavity rule, structural states, collapse | open | | |
| `PP5-20` | Sight: radius, blocking, the three map states on the surface and underground | open | | |
| `PP5-21` | Stone and metal: deposits by depth, quarry, mine, smelting | open | | |
| `PP5-22` | Population count and housing cap | open | | |
| `PP5-23` | Production: worker training, barracks, costs, times, queues | open | | |
| `PP5-24` | Combining center: units of 1 to 6 soldiers, siege brutes | open | | |
| `PP5-25` | Under-attack state; gates: opening, closing, passing, ducking | open | | |
| `PP5-26` | Siege brutes: structure damage, protection from tower fire, ladders, climbing; the numbers of §5.6 and §5.7 as tests | open | | |
| `PP5-27` | Time crystals: sources, storage, spending ledger | open | | |
| `PP5-28` | Rewind: request, pause, counter, simultaneous requests; the tests of §19.7 | open | | |
| `PP5-29` | Scripted full match as a test: rewind test and determinism check across every system built so far (`RT-07`, `RT-08`) | open | | |
| `PP5-30` | Commands for every order of the first playable version; per-player view with fogged cells as last seen, sending changes only | open | | |
| `PP5-31` | Network transport and a direct connection between two computers by address; a lost connection ends the match cleanly | open | | |
| `PP5-32` | Camera, input, rebindable keys | open | | |
| `PP5-33` | Terrain drawing from views, rebuilt as cubes change | open | | |
| `PP5-34` | Surface view, see-through ground, level views | open | | |
| `PP5-35` | Unit figures by the method chosen in `PP2-07`, torso symbols, player colours, sizes | open | | |
| `PP5-36` | Shapes of towers, walls, gates and buildings, generated from their parameters, with their states | open | | |
| `PP5-37` | Selection, unit orders, control groups | open | | |
| `PP5-38` | Drawing tools for walls, tunnels, excavation and fill; spoil-site warning | open | | |
| `PP5-39` | Panels, part 1: resources, population, selection, production queue, minimap | open | | |
| `PP5-40` | Panels, part 2: rewind request and counter, alerts, notifications | open | | |
| `PP5-41` | Effects for damage, collapse and rewind; the attack alert sound | open | | |
| `PP5-42` | Menu: match against the computer, host or join by address, key settings | open | | |
| `PP5-43` | Scripted computer opponent: builds an economy, walls and an army, and attacks at set times | open | | |
| `PP5-44` | Match statistics for the playtest: cubes dug, structures collapsed by undermining, rewinds requested and countered, match length, how the match ended | open | | |
| `PP5-45` | The hand-made 2-player map; automated mirror matches between two scripted opponents as a first balance check | open | | |
| `PP5-46` | Installable packages for the owner's and the testers' systems | open | | |
| `PP5-47` | Milestone audit; corrections from the owner's first matches (up to 6 tasks) | open | | |

## `PP6` — First playable playtests and premise decision

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `PP6-01` | Playtest protocol: the questions of Part 6, the five state questions of `RD-02`, the unit test of `RD-08`, the forms | open | | |
| `PP6-02` | The owner plays at least 10 matches against the computer opponent (not a session) | open | | |
| `PP6-03` | The owner recruits at least 2 testers and plays at least 10 online matches (not a session) | open | | |
| `PP6-04` | Analysis: every question of Part 6 answered with numbers, every threshold compared | open | | |
| `PP6-05` | Premise decision by the owner: continue, or revise rules | open | | |
| `PP6-06` | Rule changes from the decision, by the change procedure of Part 9 (up to 10 tasks) | open | | |
| `PP6-07` | Recompute Part 8 from the measured speed; give a range for the release date; adjust the task lists of production | open | | |

## `PR1` — Water

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `PR1-01` | Water volumes, sources and inflow, the flow rule chosen in `PP2`, pooling | open | | |
| `PR1-02` | Water in parallel jobs at the update interval; speed test on the largest map size (`RT-01`) | open | | |
| `PR1-03` | Surface water and earthworks: berms, effects on units, buildings and farms | open | | |
| `PR1-04` | Channels: filled, drained, mud, drying; movement speed on water | open | | |
| `PR1-05` | Flooding of underground space; flooded units; swimming | open | | |
| `PR1-06` | Sluice gates and pumps | open | | |
| `PR1-07` | Underground buildings | open | | |
| `PR1-08` | Commands and views for water | open | | |
| `PR1-09` | Drawing of water, mud and surface states | open | | |
| `PR1-10` | Channel tool and sluice control | open | | |
| `PR1-11` | Unit behaviour: workers dig channels and operate sluices; units choose water routes | open | | |
| `PR1-12` | Flooding effects and sounds | open | | |
| `PR1-13` | Second hand-made map with a river and a lake | open | | |
| `PR1-14` | Computer opponent builds channels and floods a tunnel (scenario test of `RD-04`) | open | | |
| `PR1-15` | Milestone audit; scripted match with water as rewind and determinism test | open | | |
| `PR1-16` | Playtest and report. The owner sends the Steam partner application (`GR-01`) | open | | |

## `PR2` — Economy and research

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `PR2-01` | Farms, fertility, the three methods, granary; the numbers of §8.2 as tests | open | | |
| `PR2-02` | Forest: wild forest, planting, growth curve | open | | |
| `PR2-03` | Forest: cutting, slash and burn, lumber mill; the burning numbers of §8.4 as tests | open | | |
| `PR2-04` | Recycling of ruins and rubble | open | | |
| `PR2-05` | Nonplayer market with moving prices | open | | |
| `PR2-06` | Deals between players | open | | |
| `PR2-07` | University, research tree, parallel slots, research as a condition for buildings | open | | |
| `PR2-08` | Commands and views for economy and research | open | | |
| `PR2-09` | Unit behaviour: farm, forest and gathering work repeats; goods go to storage | open | | |
| `PR2-10` | Research tree window (§11.3), market panel, farm and forest information | open | | |
| `PR2-11` | Shapes and icons of the new buildings; burning effect | open | | |
| `PR2-12` | Computer opponent farms, plants forest, researches and trades | open | | |
| `PR2-13` | Milestone audit; scripted match as rewind and determinism test | open | | |
| `PR2-14` | Playtest and report | open | | |

## `PR3` — Military completion

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `PR3-01` | Intelligence count and counter recommendation | open | | |
| `PR3-02` | Field merging and splitting; the ranked list of groupings; the forging times of §10.8 as tests | open | | |
| `PR3-03` | Mutants: path, crystal need, strength, destruction, reverting | open | | |
| `PR3-04` | Healing in hospitals | open | | |
| `PR3-05` | Commands and views | open | | |
| `PR3-06` | Merge list (§10.8), intelligence display, hospital panel | open | | |
| `PR3-07` | Unit behaviour: automatic merging (§10.8); wounded units | open | | |
| `PR3-08` | Mutant figure; effects | open | | |
| `PR3-09` | Computer opponent merges by intelligence and uses mutants | open | | |
| `PR3-10` | Milestone audit; scripted match as rewind and determinism test | open | | |
| `PR3-11` | Playtest and report | open | | |

## `PR4` — Generated maps, 3 to 8 players

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `PR4-01` | Map generation: heights, materials, deposits by depth, total stone | open | | |
| `PR4-02` | Map generation: water sources, wild sources, crystal outcroppings | open | | |
| `PR4-03` | Map generation: start positions for 2 to 8 players and starting units; the tool that measures how equal the start areas are | open | | |
| `PR4-04` | Match setup, complete: 2 to 8 players, match speeds, victory conditions, teams if the owner decided them (`GD-18`) | open | | |
| `PR4-05` | Elimination, neutral units and a defeated player's property with 3 to 8 players (`GD-17`, `GD-26`) | open | | |
| `PR4-06` | Setup screen with every option | open | | |
| `PR4-07` | Eight views per tick within the threshold of `RT-06` | open | | |
| `PR4-08` | Computer opponent plays from any start position; a match of 8 computer players runs to a victory | open | | |
| `PR4-09` | Minimap and colours for 8 players | open | | |
| `PR4-10` | Milestone audit; scripted 8-player match as rewind and determinism test | open | | |
| `PR4-11` | Playtest with 3 to 8 players (`RD-10`) and report | open | | |

## `PR5` — Gliders

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `PR5-01` | Launchpad top; glider cost, building, storage, launch queue, weapon lockout, reuse, salvage | open | | |
| `PR5-02` | Flight: altitude segments, duration by tower height, horizontal movement, steering | open | | |
| `PR5-03` | Flight: wall clearance, crash, landing, relaunch, tower capture and retaking | open | | |
| `PR5-04` | Anti-air fire | open | | |
| `PR5-05` | Commands and views | open | | |
| `PR5-06` | Glider orders and panels: launch, steering, queue | open | | |
| `PR5-07` | Unit behaviour after landing; behaviour of tower crews | open | | |
| `PR5-08` | Glider figures, effects, sounds | open | | |
| `PR5-09` | Computer opponent lands a unit behind a wall (scenario test of `RD-04`) and defends with anti-air fire | open | | |
| `PR5-10` | Milestone audit; scripted match as rewind and determinism test; the numbers of §13 as tests | open | | |
| `PR5-11` | Playtest and report | open | | |

## `PR6` — Spies

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `PR6-01` | Spies: training, cap of 3, combo spies, disguise | open | | |
| `PR6-02` | Spies: enemy-control switch, work under disguise, sight | open | | |
| `PR6-03` | Detection mode, automatic detection, spy against spy | open | | |
| `PR6-04` | Crystal link; cloaking, phasing, stasis bombs | open | | |
| `PR6-05` | Explosive charges and blasts, with soil and structural support | open | | |
| `PR6-06` | Unit conversion; neutral units of a defeated player | open | | |
| `PR6-07` | Building conversion and research capture | open | | |
| `PR6-08` | Sabotage, black market, spy operation of sluices | open | | |
| `PR6-09` | Spy as field medic | open | | |
| `PR6-10` | Commands and views; a test that the view of an enemy never contains what a disguise hides | open | | |
| `PR6-11` | Spy orders and panels; inspection route (§12.2) | open | | |
| `PR6-12` | Unit behaviour: detection by units; the inspection route | open | | |
| `PR6-13` | Spy figures, effects, sounds | open | | |
| `PR6-14` | Computer opponent converts a building (scenario test of `RD-04`) and defends against spies | open | | |
| `PR6-15` | Search in scripted matches for spy sequences without an answer (`RD-07`) | open | | |
| `PR6-16` | Milestone audit; scripted match as rewind and determinism test | open | | |
| `PR6-17` | Playtest and report | open | | |

## `PR7` — Time completion

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `PR7-01` | Time worms and portals | open | | |
| `PR7-02` | Rewind audit: the state of every system, as the files list it, compared with the code; missing cases corrected (`RT-08`) | open | | |
| `PR7-03` | Scripted 3-hour match with every system: memory, snapshot size, rewind time (`RT-03`) | open | | |
| `PR7-04` | Rewind panels for 2 to 8 players: request, counter, pause | open | | |
| `PR7-05` | Effects and sounds for rewind and worms | open | | |
| `PR7-06` | Computer opponent requests and counters rewinds; scenario test: it reverses a lost fight (`RD-04`) | open | | |
| `PR7-07` | Milestone audit | open | | |
| `PR7-08` | Playtest with the pause count of `RD-06`, and report | open | | |

## `PR8` — Online play

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `PR8-01` | Connection loss, waiting, reconnection | open | | |
| `PR8-02` | Player identity and lobby through the chosen service | open | | |
| `PR8-03` | Finding opponents, invitations, relayed connections | open | | |
| `PR8-04` | Package of `crates/server` for rented machines, or the checks for a match hosted inside one player's game, as `Q-06` decides | open | | |
| `PR8-05` | Saving and resuming a match | open | | |
| `PR8-06` | Returning to a running match; a computer player holds the position meanwhile | open | | |
| `PR8-07` | Version check at connection (`GO-05`) | open | | |
| `PR8-08` | Lobby and invitation screens | open | | |
| `PR8-09` | Review of the threat list (`GO-07`); a test that scans a view stream for data the player may not see | open | | |
| `PR8-10` | Milestone audit | open | | |
| `PR8-11` | Online playtest with recruited testers; thresholds of `RT-10`; report | open | | |

## `PR9` — Art and sound, first complete pass

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `PR9-01` | List of every object and event against the figures, shapes, effects and sounds that exist | open | | |
| `PR9-02` | Figures of workers and soldiers by the chosen method | open | | |
| `PR9-03` | The 83 torso symbols and six sizes, checked in a match picture (`RD-08`) | open | | |
| `PR9-04` | Figures of brutes, mutants, spies and gliders | open | | |
| `PR9-05` | The movements listed under `GP-03` | open | | |
| `PR9-06` | Shapes of all building types with their structural states | open | | |
| `PR9-07` | Terrain, water and lighting | open | | |
| `PR9-08` | Effects | open | | |
| `PR9-09` | Icons and the look of the panels | open | | |
| `PR9-10` | Sound list and first set; the sound test of `RP-02` | open | | |
| `PR9-11` | Music, if `Q-08` says so | open | | |
| `PR9-12` | Source record complete (`GP-10`); licence check | open | | |
| `PR9-13` | Frame rate after the art pass (`RT-05`) | open | | |
| `PR9-14` | The owner's acceptance of each list entry; milestone audit | open | | |

## `AL1` — Computer players of every difficulty level

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `AL1-01` | Structure of the computer player: goals, plans, one part per system; definition of the difficulty levels | open | | |
| `AL1-02` | Economy and build order | open | | |
| `AL1-03` | Fortification: walls, towers, gates | open | | |
| `AL1-04` | Army: unit composition by intelligence; attack and defence | open | | |
| `AL1-05` | Excavation: tunnels and undermining; scenario test: it collapses a tower | open | | |
| `AL1-06` | Water; scenario test: it floods a tunnel | open | | |
| `AL1-07` | Gliders; scenario test: it lands a unit behind a wall | open | | |
| `AL1-08` | Spies; scenario test: it converts a building | open | | |
| `AL1-09` | Time; scenario test: it reverses a lost fight by rewind | open | | |
| `AL1-10` | Difficulty levels: what each level leaves out or delays | open | | |
| `AL1-11` | Taking over the position of a disconnected player | open | | |
| `AL1-12` | Processor time of 7 computer players within the tick budget | open | | |
| `AL1-13` | Milestone audit; the owner plays each level | open | | |

## `AL2` — Balance by automated matches

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `AL2-01` | Tool that runs batches of matches faster than real time and writes a result table | open | | |
| `AL2-02` | One computer player profile for each of the ten strategies of §2.3 | open | | |
| `AL2-03` | Search over ranges of values in `params.toml` | open | | |
| `AL2-04` | Balance round: costs and rates of the economy, towers, walls, city centers | open | | |
| `AL2-05` | Balance round: combat, structures, brutes, mutants | open | | |
| `AL2-06` | Balance round: digging, soil, water | open | | |
| `AL2-07` | Balance round: spies, gliders, time | open | | |
| `AL2-08` | Balance round: market, hospital, match speeds | open | | |
| `AL2-09` | Search for matches that do not end (`RD-07`) | open | | |
| `AL2-10` | Final balance report; status of the 27 playtesting values | open | | |

## `AL3` — Performance at the largest scale

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `AL3-01` | Scripted 3-hour match of 8 players on the largest map; report of where time and memory go | open | | |
| `AL3-02` | Optimisation tasks from the report (up to 4): water, pathfinding, sight, views | open | | |
| `AL3-03` | Frame rate with the armies of 8 players; drawing optimisation | open | | |
| `AL3-04` | Memory and snapshot size at the largest scale | open | | |
| `AL3-05` | Report against every threshold of `RT-01` to `RT-06` | open | | |

## `AL4` — Tutorial, recordings, end screen

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `AL4-01` | Lesson list of the tutorial | open | | |
| `AL4-02` | Lessons: digging and building | open | | |
| `AL4-03` | Lessons: economy and research | open | | |
| `AL4-04` | Lessons: army, siege, undermining | open | | |
| `AL4-05` | Lessons: water, spies, gliders, time | open | | |
| `AL4-06` | Recording file and viewer | open | | |
| `AL4-07` | Watching a running match; what a spectator may see | open | | |
| `AL4-08` | End screen with match statistics | open | | |
| `AL4-09` | Test with a person who has never played; report | open | | |

## `AL5` — Art and sound, final pass

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `AL5-01` | Final figures and movements | open | | |
| `AL5-02` | Final buildings and terrain | open | | |
| `AL5-03` | Final effects and icons | open | | |
| `AL5-04` | Final look of panels and menus | open | | |
| `AL5-05` | Final sounds | open | | |
| `AL5-06` | Music, if `Q-08` says so | open | | |
| `AL5-07` | Trailer scenes from recordings | open | | |
| `AL5-08` | Store pictures | open | | |
| `AL5-09` | The owner's acceptance of each list entry | open | | |

## `AL6` — Store page and legal preparation

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `AL6-01` | Result of the trademark search; the owner's decision on the name (`Q-10`) | open | | |
| `AL6-02` | Store page text and pictures; submission for review | open | | |
| `AL6-03` | Price; wishlist threshold of `RB-02` | open | | |
| `AL6-04` | Drafts of the licence terms and the privacy notice | open | | |
| `AL6-05` | Generator of the third-party licence list; automated licence check of all Rust libraries | open | | |
| `AL6-06` | Steam application: build upload script; passwords stay outside the repository (`GJ-08`) | open | | |

## `BE1` — Matches between recruited testers

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `BE1-01` | Builds for testers through Steam keys; a defect form that attaches the match recording | open | | |
| `BE1-02` | Defect classes and the defect list | open | | |
| `BE1-03` | Corrections from tester reports (up to 12 tasks) | open | | |
| `BE1-04` | Balance report from matches between humans; changes | open | | |
| `BE1-05` | Check of the thresholds of `RD-02`, `RD-03`, `RD-06`; report | open | | |

## `BE2` — Accessibility and localization

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `BE2-01` | All text in translation files; the build fails on text written into scenes or code | open | | |
| `BE2-02` | Translations into the languages of `Q-14`; each reviewed by a speaker the owner finds | open | | |
| `BE2-03` | Fonts and layout for each language | open | | |
| `BE2-04` | Accessibility options: text size, colour settings, sound alternatives, input alternatives | open | | |
| `BE2-05` | Screen reader support for the menus [S12], to the extent file `A5` states | open | | |
| `BE2-06` | Check of every language and option | open | | |

## `BE3` — Demo (only if `Q-07` says so)

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `BE3-01` | Content limits of the demo; the demo build | open | | |
| `BE3-02` | Demo page on the store; submission for review | open | | |
| `BE3-03` | Registration for the chosen event | open | | |

## `BE4` — Release candidate

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `BE4-01` | Signing; notarization for macOS if `Q-11` says so (`GR-08`) | open | | |
| `BE4-02` | Crash reports with the player's consent, including the command log (`GO-06`) | open | | |
| `BE4-03` | Answers to the store's content survey from the records: age rating, AI use (`GR-06`, `GR-07`) | open | | |
| `BE4-04` | Release checklist; the way back to the previous build | open | | |
| `BE4-05` | Full run on the release build: all tests, determinism check, scripted matches | open | | |
| `BE4-06` | Submission of the build for review; corrections of what the review finds | open | | |
| `BE4-07` | The owner installs from Steam on each supported system and plays one online match | open | | |

## `RL1` — Version 1.0 on sale

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|
| `RL1-01` | Release day: every step of the checklist is performed | open | | |
| `RL1-02` | First week: crash reports read daily; corrections (up to 8 tasks) | open | | |
| `RL1-03` | Review after 4 weeks: defects, balance, income; plan of the first 3 months of support | open | | |

## `PS1`–`PS5` — Post-release support

| Task | Work | State | Commit | Sessions |
|---|---|---|---|---|

## Defects outside tasks

| Found by | Defect | State |
|---|---|---|
| `PP0-08` | `tools/spec-index` accepts a `param:` reference only to an entry that has `value`. 57 entries of `spec/params.toml` have `value_missing` or `formula_only`, so a rule file that cites one fails the tool. Correct before `PP1-01`. | done |
| `PP0-08` | Seven differences between §23 and the sections it cites, and four numbers that §23 lacks, are listed in the result of `docs/tasks/PP0-08.md`. Enter them in `spec/questions.md` when the file that needs each is written. | done: `Q-GEN-001` to `Q-GEN-017` |
