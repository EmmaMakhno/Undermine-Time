# UNDERMINE TIME — MASTER PLAN

**Covers:** all work from the design document (`GDD.md`) to a released game and its support after release.
**Status:** proposed on 2026-12-07 and revised on 2026-12-09, after the owner changed the design document and decided who writes the plan and the specification. The sixteen decisions of Part 0 are the owner's. Everything else is this plan's proposal until the owner approves it.
**Written:** 2026-12-07, from `GDD.md` at commit `55a6687`. **Revised:** 2026-12-09, from `GDD.md` at commit `b1a9317`. `docs/decisions/2026-12-09-gdd-changes-applied.md` lists what changed in `GDD.md` between the two commits.

---

**Contents.**

| Part | Content |
|---|---|
| 0 | Decisions the owner made from 2026-12-07 to 2026-12-09 |
| 1 | Analyses: system inventory, gap audit, risk inventory, approach comparison |
| 2 | Stages |
| 3 | Milestones |
| 4 | Tasks |
| 5 | The specification |
| 6 | The first playable version |
| 7 | Every item of §21 and its milestone |
| 8 | Estimates of time and Claude usage |
| 9 | Working rules for Claude sessions |
| 10 | Questions for the owner; sources |

## How to read this plan

**Terms.**

- A **system** is a set of rules or program parts that one specification file describes. Part 1.1 lists the 88 systems, each with an identifier such as `W-WATER`.
- A **stage** is a period of the project with one goal. The stages are pre-production, production, alpha, beta, release, and post-release support (Part 2).
- A **milestone** is a state of the repository that the owner can check. Each milestone has a code: two letters for its stage and a number, such as `PP3`.
- A **task** is work that one Claude session finishes. Its code is the milestone code and a number, such as `PP3-04`.
- A **session** is one run of one of the two Claude models that `docs/prompts/master-plan.md` lists. It starts from a written task and ends with a commit pushed to `main`. The **highest model** is the higher-priced of the two. Part 0, decision 15, reserves the plan and the specification for it.
- A **throwaway prototype** is code that answers one question and is then deleted from `main`. All other code is built in the permanent codebase under the rules of §19 and is kept.
- The **first playable version** is the smallest build in which two players can play a real match to a victory (Part 6).
- The **specification** is the set of files under `spec/` that state every rule precisely enough to program and to test (Part 5). The GDD stays the source of design decisions. The specification is derived from it.

**Status words.** *Decided* means the owner chose it. The decision and its date are in Part 0. *Proposed* means this plan suggests it and the owner has not yet confirmed it. *Assumed* means an estimate depends on it and no measurement exists yet. *Unverified* means a claim about the outside world that was not checked against a primary source.

**How a task's result is checked.** Every task lists one or more of three checks:

- **T — tests.** The automated build runs the tests and they pass.
- **R — review session.** A second Claude session, started without the first session's conversation, compares the result with the specification and the GDD and reports differences. The check has passed when a review session finds no open difference.
- **O — owner.** The owner plays the build, looks at a picture, or reads a document and accepts it.

**Citations.** `§x.y` refers to a section of `GDD.md`. Sources for facts about the outside world are numbered `[S1]`, `[S2]`, … and listed at the end.

---

# PART 0. DECISIONS THE OWNER MADE FROM 2026-12-07 TO 2026-12-09

Eight questions were put to the owner before the rest of this plan was written, and the owner made eight further decisions by 2026-12-09. Each row gives the answer and what the plan does because of it. A later decision by the owner replaces a row here. The change is recorded with its date in `docs/decisions/`.

| # | Question | Owner's answer | What the plan does |
|---|---|---|---|
| 1 | Owner's hours per week | 30 or more | The owner's hours do not limit the speed of the project. Claude's usage limit per week does (Part 8). Tasks that do not depend on each other run as parallel sessions. |
| 2 | Money apart from the Claude subscription | Decided at each purchase | The plan uses the cheapest method for every item. Part 8 lists each possible purchase with the milestone at which it becomes due. No purchase is assumed. |
| 3 | Target release date | None yet | Part 8 gives a time range per stage. The owner sets a date at the exit of milestone `PP6`, when the speed of work has been measured. |
| 4 | Other people on the project | "Nobody else", with the added word "Diy" | The owner and Claude produce code, art, sound and tests themselves. No contractor and no second team member is planned. The plan interprets "Diy" as "do it yourself"; question `Q-01` (Part 10) asks which art and sound work the owner makes by hand. |
| 5 | Order of specification and build | (A) Complete specification first | All 88 systems are specified in 57 files, and the owner accepts the whole specification, before any game rule is programmed in the permanent codebase. Details below. |
| 6 | Meaning of "AI for human players" | "pathfinding and having the workers build the walls after I lay them out and farming the land and depositing resources in storage etc. … the soldiers fighting and targeting etc." | The term means the behaviour of a player's own units without further orders. It is the system `U-AUTO` together with pathfinding in `U-MOVE`. No delegation to a computer player, no adviser, no coach and no language model inside the game is planned. |
| 7 | How the first playable version is played | Both: a scripted computer opponent, and two humans over the internet | Milestone `PP5` builds both. Part 6 gives the content. |
| 8 | Public versions before the full release. The facts put to the owner: [S22][S23][S24]. | Full release only | No Early Access and no public test. The only public version before 1.0 is a demo, if the owner wants one (`Q-07`). Balance data come from automated matches between computer players and from testers the owner recruits. |

**Decisions of the same day, second round.**

| # | Subject | Owner's answer | What the plan does |
|---|---|---|---|
| 9 | What the owner is asked | "Stop asking about this … focus on making the specs and game … I don't need you to concern yourself with anything but making coherent plan, specs and game." | Sessions ask the owner only about game rules and about what the owner sees or hears in the game. For every question about money, subscriptions, stores, hosting, legal form and tools, a session takes the option that costs nothing and records it in `docs/decisions/`. Such an option stays open to a later decision of the owner. |
| 10 | Art and sound (`Q-01`, `Q-08`) | "You make the art or we get free art or have models create it with tools. I do music. Sound effects come from generated sounds or free sample packs." | Claude makes pictures by code, takes free licensed art, or produces art with generation tools. The owner makes the music, so the game has music. Sound effects are generated or come from free sample packs. Every outside file is recorded with its licence (`GP-10`). |
| 11 | Engine version (`Q-03`) | Godot 4.7 | The project starts on Godot 4.7 and godot-rust 0.5.6. §19.2 of the GDD states 4.7. |
| 12 | Test computers (`Q-04`) | A Windows PC | The Windows PC is the reference machine for every frame-rate threshold. `PP2-04` records its processor, graphics card and memory by a program. The owner tests no macOS and no Linux build by hand. |

**Decisions of 2026-12-08 and 2026-12-09.**

| # | Subject | Owner's answer | What the plan does |
|---|---|---|---|
| 13 | 43 questions about game rules and 24 points of wording, put to the owner in a form on 2026-12-08 | All answered by 2026-12-09 (`docs/decisions/2026-12-09-form-answers.md`) | The answers close 22 of the 29 design gaps of Part 1.2.1 completely and the other 7 in part, all six design decisions that §21 held on 2026-12-07, and the contradictions C1 to C6 of Part 10.3. They add rules and remove rules; Part 1.1 lists the systems concerned. |
| 14 | The proposal that turns the answers into changes to `GDD.md`, with 45 points the answers left open | "im not answering that. just do it." and "i want you to approve it" (`docs/decisions/2026-12-09-gdd-changes-approved.md`) | Every change of the proposal is approved, and every open point is decided by the reading the proposal recommended. Where the proposal and the owner's own words differ, the owner's words apply. A number that the proposal chose is provisional. `GDD.md` was changed on 2026-12-09 (`docs/decisions/2026-12-09-gdd-changes-applied.md`). Tasks `PP1-00a` to `PP1-00e` review that change in new sessions before any specification file is written. |
| 15 | Who writes the plan and the specification | "we cant have the plan or specs done by a lesser model." | `GDD.md`, this plan, the glossary, the parameter file and every specification file are written, reviewed and corrected by the main model of a session that the owner starts on the highest model. None of this work is given to a subagent on a lower-priced model. Forms, tools and other code may be given to one. Part 8 counts the sessions this needs. |
| 16 | Quality of the specification | "I want the plan for the specs written so that the specs are developed with the utmost quality" | Every specification file passes through five sessions instead of three: writing, a review against the GDD, a reading by a session that has not read the GDD, correction, and a closing review (Part 5.7). The file format gains a table that accounts for every sentence of the GDD sections the file covers, and a tool checks the format of every file (Part 5.2, 5.9). The first file is finished alone, and its procedure is corrected before the other files start (Part 5.10). Part 8 states the cost: about 170 sessions and 9 to 14 weeks more in pre-production than the plan of 2026-12-07. |

Defaults taken under decision 9, each open to a later decision of the owner:

- `Q-02`: the plan's implementation of decision 5 stands as written below.
- `Q-05`: automated builds stay inside the amount GitHub includes without payment. Linux runs on every change. Windows and macOS run as often as that amount allows. `PP1-16` measures the minutes and sets the frequency.
- `Q-11`: version 1.0 is released for Windows. Builds for Linux and macOS exist for the determinism check of §19.7 and are released only if the owner decides so.
- `Q-15`: not asked again. `PP1-17` reports the measured sessions per week.
- `PP0-05` (second copy of the repository) and `PP0-10` (§20 of the GDD as a pointer to this plan) are not performed. Part 3 of this plan replaces the order of §20. Since 2026-12-09, §20 states in one sentence that `PLAN.md` holds the plan in force, and keeps its phase lists.
- The measurement of how many units a low-performance computer simulates (§21, §9.2) runs on the machine of the automated build, which costs nothing, and on the owner's Windows PC (decision 12). `PP2-02` records the processor and memory of both machines.

**How the plan implements decision 5.** Three points are not in the wording of the question, and the owner can overrule each (`Q-02`).

1. **Two kinds of code are written before the specification is accepted.** The engine foundation of §20 Phase 0 holds no game rule: numbers, the tick loop, snapshots, the server, the bridge to Godot, the automated build. Throwaway prototypes are deleted once their measurement is recorded. Both are needed during the specification: the choice of the water rule (§7.1), the largest map (§3.2) and the update interval (§19.4) rest on measurements that only running code supplies.
2. **The build after the specification proceeds in milestones, and the first one is the first playable version.** The question described (A) as "then the whole game is built", with the first planned playtest after about 280 owner hours. This plan orders the build so that the first playable version is built and played first, after about 140 owner hours. Nothing is specified later than under (A) as described. Only the order of the build differs.
3. **A playtest can still prove a specified rule wrong.** The change procedure of Part 9 then applies: the GDD changes first, by the owner's decision. An index lists every specification section, test and source file that cites the rule. Those are corrected before other work continues.

**Consequences of decision 8 for other parts.**

- Computer players supply the balance data, because no public test supplies human matches. They must use every system well enough to produce meaningful results (risk `RD-04`). Milestone `AL1` therefore comes before any balance round.
- Human testers are recruited by the owner from milestone `PP6` on and receive builds directly or through Steam keys (Part 4, `BE1`).
- The store page still has to be public at least 2 weeks before release, and the store fee has to be paid at least 21 days before release [S20]. A demo and a "coming soon" page do not conflict with the decision. They are the only ways the public learns of the game before release.

**A correction to the questions.** The questions stated 59 rule systems and 29 others. The count of rule systems was 60, and decision 6 turned one further system into a rule system. The inventory of Part 1.1 holds 61 rule systems and 27 others. The total of 88 is unchanged. The decisions of 2026-12-09 add rules to existing systems and remove rules from them. No system was added or removed, so the 88 systems and the 57 files stand.

---

# PART 1. ANALYSES: SYSTEMS, GAPS, RISKS, APPROACH

## 1.1 System inventory: 88 systems in 17 dependency layers

The inventory lists every system the released game needs. The 61 systems in groups F to T hold rules and belong to `crates/sim` (§19.3). The 27 systems in groups N, V and A are the server, the Godot presentation, and the features that surround a match.

**Depends on** means: the system cannot be specified or built until the listed systems exist, because its rules read their state. A rule that a later system adds to an earlier one is recorded on the later system. Example: research decides which buildings a player may build (§11.3), so `P-RESEARCH` depends on `S-BUILD`, not the reverse. **Depended on by** is the same relation read in the other direction. A script generated that column from the first, so the two columns cannot disagree.

The last two columns give the specification file that describes the system (Part 5) and the milestone in which the system is first built (Part 3).

**Engine foundation (GDD §20 Phase 0)**

| ID | System | GDD | Depends on | Depended on by | File | Built |
|---|---|---|---|---|---|---|
| `F-FIX` | Fixed-point numbers and function tables (exp, ln, sqrt) | §19.4 | — | F-TICK, F-PARAM, S-TOWER, E-FOREST, E-MARKET | F1 | PP1 |
| `F-TICK` | Tick loop, tick-stamped commands in fixed order, seeded random generator | §19.3, §19.4 | F-FIX | F-STATE, F-JOBS, A-CI | F1 | PP1 |
| `F-STATE` | World state store: reversible state, ledger, ordered collections | §15.2, §15.3, §19.4, §19.5 | F-TICK | F-SNAP, F-SETUP, W-TERRAIN, U-UNIT, E-RES, T-CRYSTAL, N-PROTO | F2 | PP1 |
| `F-SNAP` | Snapshots, command log, replay to a tick | §15.6, §19.5 | F-STATE | T-REWIND, N-SERVER, N-FFI, A-SAVE, A-REPLAY | F2 | PP1 |
| `F-JOBS` | Parallel jobs that write separate data and merge in fixed order | §19.3, §19.4 | F-TICK | W-WATER | F1 | PP1 |
| `F-PARAM` | Shared parameter file and its loader | §23 | F-FIX | F-SETUP, W-TERRAIN, U-UNIT, A-BALANCE | F3 | PP1 |
| `F-SETUP` | Match setup: 2 to 8 players, teams, match speed, map; surrender, pauses by a player, messages | §3.2, §5.8 | F-PARAM, F-STATE | W-MAPGEN, V-MENU | F3 | PP5 |

**World**

| ID | System | GDD | Depends on | Depended on by | File | Built |
|---|---|---|---|---|---|---|
| `W-TERRAIN` | Terrain cells, 15 levels of 1/φ of a cell's width, materials, deposits as groups of cubes, surface properties, the record a rubble cube keeps | §3.1, §3.2, §3.4, §6.2, §8.5 | F-STATE, F-PARAM | W-SOIL, W-WATER, W-SUPPORT, W-MAPGEN, U-MOVE, U-SIGHT, S-BUILD, X-DIG, E-RES, V-TERRAIN | W1 | PP5 |
| `W-SOIL` | The pile rule for every soil surface: 1 level per cell along the grid and 2 on the diagonal, soil slides, burial of covered buildings | §6.3, §6.4 | W-TERRAIN, S-BUILD | S-HP, X-SPOIL, Y-BOMB | W4 | PP5 |
| `W-WATER` | Water in whole levels, never above its source; sources and inflow counted up to whole cubes; flow, pooling | §7.1, §7.7 | W-TERRAIN, F-JOBS | W-CHANNEL, W-FLOOD, W-MAPGEN | W2 | PR1 |
| `W-CHANNEL` | Waterways: any cell full of water doubles movement speed; drained cells become mud and dry | §7.2–§7.5, §17.2 | W-WATER, U-MOVE | W-SLUICE, E-MARKET | W3 | PR1 |
| `W-FLOOD` | Flooding of underground space; units in flooded cells; a building that water covers completely | §7.6 | W-WATER, X-TUNNEL, U-UNIT | S-UNDER | W5 | PR1 |
| `W-SLUICE` | Sluice gates and pumps | §7.8, §7.9 | W-CHANNEL, S-BUILD, S-HP | Y-SABOTAGE | W5 | PR1 |
| `W-SUPPORT` | Undermining: support zone, roof, supporting columns; collapse when the last column breaks; towers sink; structural states as a display of hit points | §5.3, §5.4, §6.5 | W-TERRAIN, S-BUILD, S-HP, X-DIG | Y-BOMB | W6 | PP5 |
| `W-MAPGEN` | Map generation: symmetric maps with equal shares, made again from the map's number; terrain, deposits, water and wild sources, crystal lodes, one entry point per player | §3.2, §7.1, §8.1, §9.2, §15.5, §21 | W-TERRAIN, W-WATER, E-RES, E-FOREST, S-ZONE, F-SETUP | — | W7 | PR4 |

**Units**

| ID | System | GDD | Depends on | Depended on by | File | Built |
|---|---|---|---|---|---|---|
| `U-UNIT` | Soldier units: composition, 100 hit points and 10 damage per second for every soldier, attacks, stacked resistance, range, height | §5.5, §10.1–§10.3 | F-STATE, F-PARAM | W-FLOOD, U-MOVE, U-COMBAT, U-SIGHT, U-MERGE, U-HEAL, E-POP, P-PROD, Y-CONVERT, V-UNITS | U1 | PP5 |
| `U-MOVE` | Movement and pathfinding on changing terrain: speeds, hill speed factors 1/φ and φ, cliffs of 2 levels or more, falls, one unit per cell, teammates pass each other, passing rule for openings | §5.5, §10.5, §17.1 | W-TERRAIN, U-UNIT | W-CHANNEL, U-WORK, U-COMBAT, S-WALL, X-TUNNEL, E-MARKET, T-WORM, V-ORDERS | U2 | PP5 |
| `U-WORK` | Workers: kinds of work, one load per trip, drop-off, hit points, attack when ordered | §6.2, §8.1, §9.1 | U-MOVE, E-RES | U-AUTO, U-SIGHT, S-BUILD, X-DIG, E-POP, Y-SPY | U3 | PP5 |
| `U-COMBAT` | Combat: damage in hits every \(t_{\mathrm{hit}}\), attack rounds, death | §10.2, §10.3, §5.7 | U-UNIT, U-MOVE | U-AUTO, U-ALERT, U-BRUTE, U-MUTANT, S-TOWER, S-HP, E-MARKET, Y-DETECT, G-FLIGHT, V-ORDERS | U4 | PP5 |
| `U-AUTO` | Unit behaviour without further orders: worker priorities, the switch order, repeated work, idle time; soldiers' choice of target, chasing, hold position, attack-move | Part 0 decision 6; §9.4, §10.11, §6.3 | U-WORK, U-COMBAT | — | U3 | PP5 |
| `U-SIGHT` | Sight radius, blocking, black/fog/visible map states on the surface and underground, geology discovery | §4.3, §5.1, §10.6, §18.5 | W-TERRAIN, U-UNIT, U-WORK, S-TOWER, S-WALL, S-ZONE | U-ALERT, U-INTEL, Y-SPY, G-AA, N-VIEW, V-VIEWS | U5 | PP5 |
| `U-ALERT` | Under-attack state | §5.5, §5.6, §5.7, §18.8 | U-COMBAT, U-SIGHT | S-GATE, V-AUDIO | S6 | PP5 |
| `U-INTEL` | Intelligence count and counter recommendation | §10.7 | U-SIGHT, P-RESEARCH | U-MERGE | U6 | PR3 |
| `U-MERGE` | Field merging and splitting; list of groupings ranked by intelligence | §10.8 | U-UNIT, P-COMBINE, U-INTEL | — | U6 | PR3 |
| `U-BRUTE` | Siege brutes: structure damage, tower-fire protection, ladders, stacking, climbing | §5.6, §5.7 | U-COMBAT, S-WALL, S-HP, P-COMBINE | — | U7 | PP5 |
| `U-MUTANT` | Mutants: path, crystal need, strength, destruction, reverting | §10.10 | U-COMBAT, P-COMBINE, S-ZONE, S-HP, T-CRYSTAL | — | U8 | PR3 |
| `U-HEAL` | Healing in hospitals | §10.9 | U-UNIT, S-BUILD, P-PROD | Y-MEDIC | U8 | PR3 |

**Structures**

| ID | System | GDD | Depends on | Depended on by | File | Built |
|---|---|---|---|---|---|---|
| `S-BUILD` | Building placement and construction: footprint, flat-ground rule, cost, construction by workers | §3.3, §3.4, §16 | W-TERRAIN, U-WORK, E-RES | W-SOIL, W-SLUICE, W-SUPPORT, U-HEAL, S-TOWER, S-HP, S-ZONE, S-UNDER, E-FARM, E-FOREST, E-MINE, E-MARKET, P-PROD, P-RESEARCH, V-BUILD | S1 | PP5 |
| `S-TOWER` | Towers: height cost curve, raising, footprint of 2 × 2 cells, top position, firing by height above the target's ground, housing, room inside | §4, §10.4 | S-BUILD, U-COMBAT, F-FIX | U-SIGHT, S-WALL, E-POP, G-BUILD | S2 | PP5 |
| `S-WALL` | Walls: nodes and segments 1 cell thick, height per segment, raising, underground extension counted from the surface, wall-top movement | §5.1–§5.4 | S-TOWER, U-MOVE | U-SIGHT, U-BRUTE, S-GATE, S-HP, S-ZONE, X-SPOIL, G-FLIGHT, V-DRAW | S3 | PP5 |
| `S-GATE` | Gates: placement, depth of 1 cell, closing time and opening time, passing and ducking | §5.5 | S-WALL, U-ALERT | G-FLIGHT | S6 | PP5 |
| `S-HP` | Structure hit points, the six ways to damage a structure, attack from a touching cell, destruction, breaches, rubble, repair by any number of workers | §5.7 | S-BUILD, S-WALL, U-COMBAT, W-SOIL | W-SLUICE, W-SUPPORT, U-BRUTE, U-MUTANT, E-RECYCLE, Y-BOMB | S4 | PP5 |
| `S-ZONE` | City centers, time towers, zone of control, closed rings, capture, elimination, the countdown, victory alone and as a team, an eliminated player's units and buildings | §5.8, §15.7 | S-BUILD, S-WALL | W-MAPGEN, U-SIGHT, U-MUTANT, E-POP, P-RESEARCH, Y-DETECT, T-CRYSTAL | S5 | PP5 |
| `S-UNDER` | Underground buildings | §6.6 | S-BUILD, X-DIG, W-FLOOD | — | X2 | PR1 |

**Excavation**

| ID | System | GDD | Depends on | Depended on by | File | Built |
|---|---|---|---|---|---|---|
| `X-DIG` | Digging soil and mining cubes: times, only soil is dug, one load per trip, shoring at 1 timber per underground cube | §6.2 | W-TERRAIN, U-WORK, E-RES | W-SUPPORT, S-UNDER, X-TUNNEL, X-SPOIL, E-MINE, E-RECYCLE | X1 | PP5 |
| `X-TUNNEL` | Tunnels: width, height, mouths, cost with shoring, underground movement | §6.1, §17.3 | X-DIG, U-MOVE | W-FLOOD, V-DRAW | X1 | PP5 |
| `X-SPOIL` | Pile sites, carrying dug soil, fill, refilling, ramps onto walls | §6.3, §6.4 | X-DIG, W-SOIL, S-WALL | V-DRAW | X2 | PP5 |

**Economy**

| ID | System | GDD | Depends on | Depended on by | File | Built |
|---|---|---|---|---|---|---|
| `E-RES` | Resources, storage maxima, drop-off rule, wild sources | §8.1 | F-STATE, W-TERRAIN | W-MAPGEN, U-WORK, S-BUILD, X-DIG, E-FARM, E-FOREST, E-MINE, E-RECYCLE, E-MARKET, P-PROD, P-RESEARCH, G-BUILD, T-CRYSTAL | E1 | PP5 |
| `E-FARM` | Agriculture: farms of 3 × 3 cells with one worker, fertility, depleted land, three methods, granary, irrigated fields and improved seed | §8.2, §8.3 | E-RES, S-BUILD | — | E2 | PR2 |
| `E-FOREST` | Forestry: wild forest, planting, growth curve, cutting, slash and burn, lumber mill | §8.4 | E-RES, S-BUILD, F-FIX | W-MAPGEN | E3 | PR2 |
| `E-MINE` | Stone and metal: deposits by depth, quarry, mine and smelting, faster mining, prospecting | §8.5, §8.6 | E-RES, X-DIG, S-BUILD | — | E4 | PP5 |
| `E-RECYCLE` | Recycling of ruins, rubble and gliders; recycled rubble becomes plain soil | §8.7 | E-RES, X-DIG, S-HP | G-BUILD | E4 | PR2 |
| `E-MARKET` | Market: trade offers and deals between players carried by trade carriers, trade embargoes, nonplayer market with moving prices | §8.8, §7.3, §17 | E-RES, S-BUILD, F-FIX, U-MOVE, U-COMBAT, W-CHANNEL | Y-SABOTAGE | E5 | PR2 |
| `E-POP` | Population count with spies, housing cap, population loss, the population target of about 300 per player | §4.4, §9, §12.1 | S-TOWER, S-ZONE, U-UNIT, U-WORK | P-PROD, Y-SPY | E6 | PP5 |

**Production and research**

| ID | System | GDD | Depends on | Depended on by | File | Built |
|---|---|---|---|---|---|---|
| `P-PROD` | Unit production: workers at city centers, barracks, food cost, times, queues | §5.8, §11.1 | S-BUILD, E-RES, U-UNIT, E-POP | U-HEAL, P-COMBINE, Y-BCONV | P1 | PP5 |
| `P-COMBINE` | Combining center: tubes, feeding, forging, the cost of merging, the extra timber of a brute's ladder, mutant on more than 6 | §11.2 | P-PROD | U-MERGE, U-BRUTE, U-MUTANT, P-RESEARCH | P1 | PP5 |
| `P-RESEARCH` | University, research tree with the combining center first, the research items of §8, §11.3, §12 and §13, city-center research, parallel slots, research gate on buildings | §11.3 | S-BUILD, E-RES, P-COMBINE, S-ZONE | U-INTEL, Y-SPY, Y-BCONV | P2 | PR2 |

**Spies**

| ID | System | GDD | Depends on | Depended on by | File | Built |
|---|---|---|---|---|---|---|
| `Y-SPY` | Spies: recruiting, cost, cap of 3, hit points, combo spies, disguise, enemy-control switch, work under disguise, sight | §12.1, §12.2 | U-WORK, U-SIGHT, P-RESEARCH, E-POP | Y-DETECT, Y-CRYSTAL, Y-CONVERT, Y-BOMB, Y-SABOTAGE, Y-MEDIC | Y1 | PR6 |
| `Y-DETECT` | Spy detection mode, automatic detection, a spy seen acting, spy against spy | §12.2 | Y-SPY, S-ZONE, U-COMBAT | — | Y1 | PR6 |
| `Y-CRYSTAL` | Crystal link; cloaking, phasing, stasis bombs | §12.2, §12.4 | Y-SPY, T-CRYSTAL | Y-BCONV | Y2 | PR6 |
| `Y-CONVERT` | Unit conversion | §5.8, §12.3 | Y-SPY, U-UNIT | — | Y3 | PR6 |
| `Y-BOMB` | Explosive charges and blasts | §12.4 | Y-SPY, W-SOIL, W-SUPPORT, S-HP | — | Y2 | PR6 |
| `Y-BCONV` | Building conversion and research capture | §12.5 | Y-CRYSTAL, P-PROD, P-RESEARCH | — | Y3 | PR6 |
| `Y-SABOTAGE` | Sabotage, black market, spy operation of sluices | §7.8, §12.2 | Y-SPY, E-MARKET, W-SLUICE | — | Y4 | PR6 |
| `Y-MEDIC` | Spy as field medic | §10.9, §12.6 | Y-SPY, U-HEAL | — | Y4 | PR6 |

**Gliders**

| ID | System | GDD | Depends on | Depended on by | File | Built |
|---|---|---|---|---|---|---|
| `G-BUILD` | Launchpad top; glider cost, building, storage, launch queue, weapon lockout, reuse, salvage | §13.1, §13.6–§13.8 | S-TOWER, E-RES, E-RECYCLE | G-FLIGHT | G1 | PR5 |
| `G-FLIGHT` | Glider flight: altitude segments, speed, steering, wall clearance, crash, landing, relaunch, tower capture and retaking; the starting glider of every player | §13.2–§13.5, §13.9–§13.11, §5.8 | G-BUILD, S-WALL, S-GATE, U-COMBAT | G-AA | G1 | PP5 (start), PR5 |
| `G-AA` | Anti-air fire: range counted toward the ground below the glider; a hit turns the glider and does no damage | §14 | G-FLIGHT, U-SIGHT | — | G1 | PR5 |

**Time**

| ID | System | GDD | Depends on | Depended on by | File | Built |
|---|---|---|---|---|---|---|
| `T-CRYSTAL` | Time crystals: outcroppings and lodes without regrowth, storage in time towers and city centers, spending ledger | §8.1, §15.1, §15.3, §15.5, §15.7 | E-RES, S-ZONE, F-STATE | U-MUTANT, Y-CRYSTAL, T-REWIND | T1 | PP5 |
| `T-REWIND` | Rewind requests without pause and without counter, the allowance of 600 s per player in the ledger, simultaneous requests | §15.2, §15.4, §15.6 | F-SNAP, T-CRYSTAL | T-WORM | T1 | PP5 |
| `T-WORM` | Time worms and portals | §15.8 | T-REWIND, U-MOVE | — | T2 | PR7 |

**Server and network**

| ID | System | GDD | Depends on | Depended on by | File | Built |
|---|---|---|---|---|---|---|
| `N-PROTO` | Protocol: command and view messages and their encoding | §19.3 | F-STATE | N-VIEW, N-SERVER, A-COMP | N1 | PP1 |
| `N-VIEW` | Per-player view: visible cells, fogged cells as last seen, changes only | §10.6, §19.6 | N-PROTO, U-SIGHT | N-NET, A-COMP, A-REPLAY | N2 | PP5 |
| `N-SERVER` | Match server, headless and in-process | §19.3, §19.6 | F-SNAP, N-PROTO | N-BRIDGE, N-NET, A-BALANCE, A-SAVE, A-TELEM | N1 | PP1 |
| `N-BRIDGE` | godot-bridge: Godot classes over the protocol and the in-process server | §19.3, §19.6 | N-SERVER | V-CAMERA, V-TERRAIN, V-UNITS, V-BUILD, V-AUDIO, V-MENU, A-TELEM | N1 | PP1 |
| `N-FFI` | sim-ffi: C interface kept compiling for consoles | §19.3, §19.8 | F-SNAP | — | N1 | PP1 |
| `N-NET` | Network transport, connection loss, reconnection | §19.6, §21 | N-SERVER, N-VIEW | N-ONLINE | N3 | PP5 |
| `N-ONLINE` | Accounts, lobby, matchmaking, store integration | §19.6, §21 | N-NET | — | N3 | PR8 |

**Presentation in Godot**

| ID | System | GDD | Depends on | Depended on by | File | Built |
|---|---|---|---|---|---|---|
| `V-CAMERA` | Camera, input, rebindable keys | §18.5, §18.9 | N-BRIDGE | V-VIEWS, V-ORDERS | V1 | PP5 |
| `V-TERRAIN` | Drawing terrain, water and mud | §3.2, §18.4, §18.6 | N-BRIDGE, W-TERRAIN | V-VIEWS, V-FX | V2 | PP5 |
| `V-VIEWS` | Surface view, see-through ground, level views, several levels shown at once | §18.5 | V-TERRAIN, V-CAMERA, U-SIGHT | V-DRAW | V1 | PP5 |
| `V-UNITS` | Unit figures, torso symbols, player colours, sizes, mutant figure, animation | §18.2 | N-BRIDGE, U-UNIT | V-FX, A-ACCESS | V3 | PP5 |
| `V-BUILD` | Models of buildings, towers, walls, gates and their states | §18.2, §18.3 | N-BRIDGE, S-BUILD | V-FX | V3 | PP5 |
| `V-FX` | Visual effects for damage, collapse, flooding, rewind, glider building, shown only where the player's sight reaches | §18.7 | V-TERRAIN, V-UNITS, V-BUILD | — | V4 | PP5 |
| `V-AUDIO` | Sound effects, music, attack alert | §18.8 | N-BRIDGE, U-ALERT | — | V4 | PP5 |
| `V-ORDERS` | Selection, the list of orders, control groups on F1 to F8 | §18.5, §18.10 | V-CAMERA, U-MOVE, U-COMBAT | V-DRAW, V-HUD | V5 | PP5 |
| `V-DRAW` | Drawing tools for walls, tunnels, excavation and fill volumes; the ghost with its shoring timber and its pile; pile-site warning | §6.3, §18.9 | V-ORDERS, V-VIEWS, S-WALL, X-TUNNEL, X-SPOIL | — | V5 | PP5 |
| `V-HUD` | Interface panels: resources, population, minimap, notifications, queues, research tree, merge lists, market and trade deals, rewind request and allowance, brute mode, spy and glider controls, messages | §2.4, §8.8, §10.7, §10.8, §11.3, §15.4 | V-ORDERS | A-REPLAY, A-TUTOR, A-ACCESS, A-L10N | V6 | PP5 |
| `V-MENU` | Main menu, match setup, lobby, settings, key rebinding | §5.8, §18.5 | N-BRIDGE, F-SETUP | A-L10N | V7 | PP5 |

**Whole-game features outside the rules**

| ID | System | GDD | Depends on | Depended on by | File | Built |
|---|---|---|---|---|---|---|
| `A-CI` | Automated build: tests, three-platform determinism check, no-standard-library build, headless Godot match, release packages | §19.7 | F-TICK | — | A1 | PP1 |
| `A-COMP` | Computer players at several difficulty levels | not in the GDD | N-PROTO, N-VIEW | A-BALANCE, A-TUTOR | A2 | PP5 |
| `A-BALANCE` | Automated matches between computer players, parameter sweeps, balance reports | §19.7, §20 Phase 12 | A-COMP, N-SERVER, F-PARAM | — | A2 | AL2 |
| `A-SAVE` | Saving, resuming, rejoining a match | not in the GDD; §19.5 supplies snapshots and the command log | F-SNAP, N-SERVER | — | A3 | PR8 |
| `A-REPLAY` | Match recordings, replay viewer, spectators | §19.4 | F-SNAP, N-VIEW, V-HUD | — | A3 | AL4 |
| `A-TUTOR` | Tutorial | not in the GDD | V-HUD, A-COMP | — | A4 | AL4 |
| `A-ACCESS` | Accessibility options | §18.2, §18.5 | V-HUD, V-UNITS | — | A5 | BE2 |
| `A-L10N` | Localization | not in the GDD | V-HUD, V-MENU | — | A5 | BE2 |
| `A-TELEM` | Match statistics and crash reports | not in the GDD | N-SERVER, N-BRIDGE | — | A6 | PP5 |

**Layers.**

| Layer | Systems |
|---|---|
| 0 | `F-FIX` |
| 1 | `F-TICK`, `F-PARAM` |
| 2 | `F-STATE`, `F-JOBS`, `A-CI` |
| 3 | `F-SNAP`, `F-SETUP`, `W-TERRAIN`, `U-UNIT`, `N-PROTO` |
| 4 | `W-WATER`, `U-MOVE`, `E-RES`, `N-SERVER`, `N-FFI` |
| 5 | `W-CHANNEL`, `U-WORK`, `U-COMBAT`, `N-BRIDGE`, `A-SAVE` |
| 6 | `U-AUTO`, `S-BUILD`, `X-DIG`, `V-CAMERA`, `V-TERRAIN`, `V-UNITS`, `V-MENU`, `A-TELEM` |
| 7 | `W-SOIL`, `S-TOWER`, `X-TUNNEL`, `E-FARM`, `E-FOREST`, `E-MINE`, `E-MARKET`, `V-BUILD`, `V-ORDERS` |
| 8 | `W-FLOOD`, `S-WALL`, `V-FX`, `V-HUD` |
| 9 | `S-HP`, `S-ZONE`, `S-UNDER`, `X-SPOIL`, `A-ACCESS`, `A-L10N` |
| 10 | `W-SLUICE`, `W-SUPPORT`, `W-MAPGEN`, `U-SIGHT`, `E-RECYCLE`, `E-POP`, `T-CRYSTAL` |
| 11 | `U-ALERT`, `P-PROD`, `G-BUILD`, `T-REWIND`, `N-VIEW`, `V-VIEWS` |
| 12 | `U-HEAL`, `S-GATE`, `P-COMBINE`, `T-WORM`, `N-NET`, `V-AUDIO`, `V-DRAW`, `A-COMP`, `A-REPLAY` |
| 13 | `U-BRUTE`, `U-MUTANT`, `P-RESEARCH`, `G-FLIGHT`, `N-ONLINE`, `A-BALANCE`, `A-TUTOR` |
| 14 | `U-INTEL`, `Y-SPY`, `G-AA` |
| 15 | `U-MERGE`, `Y-DETECT`, `Y-CRYSTAL`, `Y-CONVERT`, `Y-BOMB`, `Y-SABOTAGE`, `Y-MEDIC` |
| 16 | `Y-BCONV` |

**How the layers give the order.** A system's layer is one more than the highest layer among the systems it depends on. A system can be specified, and then built, once every system it depends on is specified, so every order that never places a system before a lower-layer system it depends on is valid. The specification is written in layer order (Part 5). Each build milestone takes its systems in layer order (Part 3).

**An identifier is a label and keeps its letters.** The GDD no longer has a material called spoil: dug soil is soil (§6.3). The system identifier `X-SPOIL`, the file name `X2-spoil-underground-buildings.md` and the directory `sim/spoil` keep the word, because `tools/spec-index` holds the list of identifiers and an identifier never changes (Part 5.3). The rules themselves use the glossary's words "dug soil" and "pile site".

**Systems that grow with every rule system.** `N-PROTO`, `N-VIEW`, `V-HUD`, `U-AUTO`, `A-COMP` and `W-MAPGEN` each gain a part whenever a rule system is added: a new command and view message, a new panel, a new kind of work that units perform without further orders, a new behaviour of the computer player, a new map feature. The table lists the dependencies of their first version. Every build milestone therefore contains tasks for these six systems.

**Consequences for the plan.**

1. **Four systems have the most dependents:** `S-BUILD` (15), `E-RES` (13), `W-TERRAIN` (10) and `U-UNIT` (10). A change to one of them changes the most other systems, so their specification files are reviewed by two review sessions instead of one, and changed afterwards only through the change procedure of Part 9.
2. **Spies and gliders occupy the last layers** (11 to 16), and no rule system outside their own groups depends on them. Spies are built last (`PR6`). Changing or removing one of them changes no other rule system. Gliders have one exception since 2026-12-09, stated in consequence 6.
3. **Fog of war (`U-SIGHT`) sits in layer 10** because sight depends on towers, walls and zones. The per-player view (`N-VIEW`) depends on it. Both are needed for every multiplayer match, so the plan builds them in the first playable version (`PP5`) and not at the end, where §20 Phase 8 places them.
4. **The order of §20 cannot be built as written.** Phase 2 implements brute ladders, siege brutes and breaches, which depend on units and combat from Phase 8. Phase 3 implements flooding damage, which depends on water from Phase 4. Phase 11 implements snapshots, which Phase 0 already requires. Part 3 replaces the order of §20. The content of the phases is kept.
5. **"AI for human players" is a rule system.** The owner defined it as the behaviour of a player's own units (Part 0, decision 6). `U-AUTO` sits in layer 6, and every system in which workers or soldiers act depends on its rules for who does what. It is specified together with workers (file `U3`) and built in the first playable version. Since 2026-12-09 the GDD states its rules in §9.4 and §10.11.
6. **Every match starts with a glider flight.** Each player arrives with 3 workers on a glider that the player steers and lands (§5.8, Start). The flight follows §13.2 to §13.9, so the flight rules of `G-FLIGHT` are needed in the first playable version. The start rule is recorded on `G-FLIGHT`, the later system, and file `G1` states it. `PP5` builds flight, steering, landing and crash. `PR5` builds launch towers, the building and storing of gliders, tower capture and anti-air fire.
7. **Trade carriers make the market depend on movement, combat and waterways.** A deal between players is carried by wagons and boats that move, can be attacked and travel faster on water (§8.8, §7.3). `E-MARKET` therefore depends on `U-MOVE`, `U-COMBAT` and `W-CHANNEL`. Its layer does not change, because `S-BUILD` already placed it in layer 7.

## 1.2 Gap audit: what a releasable game needs and the GDD does not yet define

Each gap has an identifier. The gaps were found on 2026-12-07. Section 1.2.1 states which of the design gaps the owner's decisions of 2026-12-09 closed and what remains of the others. The sections after it are unchanged, except where a row says otherwise.

### 1.2.1 Design: rules the GDD left open, and what remains open after 2026-12-09

**Items the GDD itself lists as open.** §21 holds 49 entries: 7 design decisions, 36 playtesting values, 2 technical decisions and 4 technical values. Every row marked *open* or *provisional* in §23 is covered by an entry of §21. Part 7 assigns each of the 49 to a specification file and a milestone.

**The 29 design gaps of 2026-12-07.** The second column cites the sections of `GDD.md` that now hold the rule, and the item of `docs/decisions/2026-12-09-form-answers.md` that decided it. A gap with an entry in the last column is closed in part. What remains is a question about a game rule; the session that writes the file in the last column puts it to the owner in a form (Part 5.7, step a).

| Gap | Subject | Closed by | What remains, and the file that asks |
|---|---|---|---|
| `GD-01` | What a player starts with | §5.8 Start, §8.1 (MS-02): 3 workers on a glider, a first city center at no cost | — |
| `GD-02` | Wall thickness and unit spacing behind the gate closing time | §5.1, §5.5 (WT-03, WT-04): walls 1 cell thick; the closing time of 3 s is itself the value | — |
| `GD-03` | Space one unit occupies | §10.5 (UC-04): one unit per cell, teammates pass each other | §21: whether units above a given size take more than one cell. File `U2`. |
| `GD-04` | How damage arrives, and which enemy a unit attacks | §10.2, §10.11 (UC-02, UC-03): hits every \(t_{\mathrm{hit}}\); choice of target, chasing, hold position, attack-move | `Q-GEN-018`: when the first hit of an attack lands. The value of \(t_{\mathrm{hit}}\). File `U4`. |
| `GD-05` | Hit points and fighting of workers and spies | §9.1, §12.1 (UC-07) | — |
| `GD-06` | Cost, construction time and footprint of the building types | §8.2, §16 (EC-02): the farm; §9.1 (WT-06): any number of workers build one structure | Cost, construction time and footprint of the other building types have no value in §23. File `S1` proposes provisional values. |
| `GD-07` | Research items | §8.3, §8.6, §11.3 (EC-01): the items and the rule that the combining center is researched first | Cost and duration of every item are playtesting values without a number (§21). File `P2` proposes provisional values. |
| `GD-08` | Farm size, workers and distance | §8.2 (EC-02) | The value of \(Y_{\max}\) (§21). File `E2`. |
| `GD-09` | What a deposit holds and what a worker carries | §6.2, §8.5 (EC-03, SW-04): a deposit is a group of cubes; one load per trip | How fast a worker gathers food and timber from a wild source. File `E1`. |
| `GD-10` | Glider speed | §13.3 (GL-01): 4 cells per second, provisional | — |
| `GD-11` | What a hit does to a glider | §14.5 (GL-02): the glider turns and takes no damage | — |
| `GD-12` | The level that sight is measured from | §4.3, §10.6 (UC-05): the height above the ground looked at, never below 0 | — |
| `GD-13` | Structural states | §6.5 (TD-01, TD-03): the states show hit points only; lost support shows nothing | — |
| `GD-14` | Surface water | §6.6, §7.1 to §7.7 (WA-01, WA-02) | — |
| `GD-15` | What a channel is | §7.2 (WA-02): any cell full of water | — |
| `GD-16` | The zone at a breach and between two players | §5.8 Closed rings (WT-02) | The reading of "no ZOC" is recorded as departure 8 of `2026-12-09-gdd-changes-applied.md`. File `S5` shows it to the owner. |
| `GD-17` | Elimination without a time tower | §5.8 Players without a time tower, Countdown (MS-03) | `Q-GEN-019`: elimination of a player with two time towers. File `S5`. |
| `GD-18` | Teams | §5.8 Teams (MS-01) | — |
| `GD-19` | Room inside a tower | §4.4 (WT-01) | — |
| `GD-20` | How a wall occupies cells | §5.1 (WT-03): 1 cell thick, no gaps at corners, no greatest length; a tower on 2 × 2 cells | Which cells a segment at an angle occupies; `Q-GEN-021`: hit points for each cell or for the whole segment. Files `S3`, `S4`. |
| `GD-21` | Orders of a brute | §5.6 (UC-06): ladder mode and breach mode | — |
| `GD-22` | How traded resources travel | §8.8 (EC-05): trade carriers | `Q-GEN-022`: how two players agree a deal. File `E5`. |
| `GD-23` | Spies and the population cap | §9.2, §12.1 (SP-02) | — |
| `GD-24` | Steepest step, and ground that is dug away | §10.5, §6.3 (TD-05) | — |
| `GD-25` | The pause at a rewind request | §15.4 (TR-02): no pause and no counter; 600 s of rewind per player and match | — |
| `GD-26` | An eliminated player's property | §5.8 (MS-05) | — |
| `GD-27` | The list of orders | §18.10 (UI-01) | — |
| `GD-28` | Surrender, pauses, messages | §5.8 (MS-09) | — |
| `GD-29` | Behaviour of units without orders | §9.4, §10.11 (EC-04, UC-03) | — |

**Questions found while the answers were applied.** `spec/questions.md` holds five open questions about game rules: `Q-GEN-018` to `Q-GEN-022`. Three stand in the table above. The other two: `Q-GEN-020`, what becomes rubble where a destroyed structure stood on a surface that is not soil (file `S4`); and `Q-GEN-021` (file `S4`).

**Numbers a rule uses that §23 does not list.** None of the five that were absent on 2026-12-07 is absent now: \(Y_{\max}\) and glider speed have rows, and \(w\), \(d\) and the sight radius in tunnels are no longer used by any rule. The numbers of `GD-06`, `GD-07` and `GD-09` in the table above have no row yet. The reading guide of the GDD states that §23 lists every number a rule uses, so each receives a row when its file is written, by the change procedure of Part 9.

### 1.2.2 Whole-game features the GDD does not define

| Gap | Feature | What the GDD defines | What is missing |
|---|---|---|---|
| `GW-01` | Map generation and its setup screen | Width and height are set separately; the smallest map has 128 cells on each side; maps are symmetric, every player's share holds identical resources and water, and the generator makes the same map again from its number (§3.2). Each player has one entry point on the map edge (§5.8). The largest map is open (§21). | The generation method, how equal the shares are measured, and the options of the setup screen. File `W7`. |
| `GW-02` | Interface | Level-view keys and several levels at once (§18.5), control groups on F1 to F8 (§18.5), the list of orders (§18.10), drawing tools (§18.9), merge list (§10.8), counter recommendation (§10.7), research tree window (§11.3), pile-site warning (§6.3), attack alert (§18.8), rebindable keys (§18.5). | Selection, minimap, resource and population display, notifications, production queues, the panels for market, spies and gliders, the rewind request with its allowance. Files `V5`, `V6`. |
| `GW-03` | Computer players | Nothing. Single-player matches exist (§19.6). | A computer player that uses every system; several difficulty levels; taking over a disconnected player; playing automated matches for balance (§20 Phase 12). |
| `GW-04` | "AI for human players" | Decided on 2026-12-07 (Part 0, decision 6): the behaviour of a player's own units without further orders. §9.4 and §10.11 state the rules since 2026-12-09. | Nothing in the GDD. File `U3` states the rules precisely. |
| `GW-05` | Saving, resuming, rejoining | Snapshots and the full command log exist for rewind (§19.5). | Save files, resuming a saved match, a disconnected player returning to a running match, and what the match does while a player is absent. |
| `GW-06` | Match recordings and spectators | A recording "replays exactly" (§19.4). | A viewer for recordings, watching a live match, and what a spectator may see. |
| `GW-07` | Tutorial | Nothing. | How a new player learns the rules of digging, water, structures, economy, units, spies, gliders and time. |
| `GW-08` | Accessibility | Melee and Ranged differ in a direction that red-green colour blindness preserves (§18.2). Keys are rebindable (§18.5). | Text size, colour settings for the other forms of colour blindness, sound alternatives for the alert, input alternatives to held keys. |
| `GW-09` | Localization | Nothing. | The languages, and the rule that no text is written into scenes or code. |
| `GW-10` | Match statistics and end screen | Nothing. | What a player sees when a match ends. |

### 1.2.3 Production: art, animation, effects, sound and music when Claude writes the code

Claude produces text: program code, shader code, vector drawings, and data files. A cloud session has no screen (§19.2) and no sound output. The table states for each kind of material what text can produce and what it cannot.

| Gap | Material | GDD | Produced by code | Missing |
|---|---|---|---|---|
| `GP-01` | Terrain, water, mud, lighting | §18.4, §18.6 | All of it: generated surfaces and shader code. | A look the owner accepts (art test `PP2-07`). |
| `GP-02` | Buildings, towers, walls, gates | §18.3, §16 | All of it. Tower shape depends on height and wall shape on the angle between nodes, so these shapes are generated by code under every production method. | One generated shape per building type of §16, and the look of each structural state (`GD-13`). |
| `GP-03` | Unit figures and their animation | §18.2, §5.5 | Figures assembled from simple shapes, moved by computed motion. An animated human figure as a model file is not reliably produced by code. | The production method. In order of cost: figures by code; figures the owner makes by hand; licensed figure sets; a contracted artist. Decided after `PP2-07`. Movements needed: walk, carry, dig, build, fight per damage type, die, climb, duck (§5.5), swim (§7.6). |
| `GP-04` | Torso symbols and icons | §18.2 | All of it, as vector drawings. `docs/` already holds reference pages for symbols and sizes. | The list of icons: buildings, research items, resources, orders, alerts. |
| `GP-05` | Visual effects | §18.7 | All of it: particles and shader code. | The list of effects, one per event: damage, collapse, flood, blast, rewind, glider building. |
| `GP-06` | Fonts | — | None. | One font whose licence permits distribution inside a game and which covers the languages of `GW-09`. |
| `GP-07` | Sound effects | §18.8 defines one sound, the attack alert. | Simple tones computed by code. Recorded or designed sound is not produced by code. | The list of sounds, and the method: computed tones; sounds the owner records; licensed libraries; a contracted sound designer. Decided at the sound test in `PR9`. |
| `GP-08` | Music | — | None. | Whether the game has music, and the method (`Q-08`). |
| `GP-09` | Store material | — | Screenshots and trailer scenes come from match recordings (`A-REPLAY`). | The main store picture and the trailer edit. |
| `GP-10` | Record of sources | — | A file `assets/SOURCES.md` with one line per asset: maker, tool, licence. | The rule that no asset enters the repository without its line. Steam's content survey asks which shipped content was made with AI tools: artwork, sound, text, localization [S25]. The record answers it. |
| `GP-11` | Seeing and hearing results | §19.2 | Unverified whether a cloud session can make Godot write pictures to a file. | Task `PP0-06` tests it. If it fails, every visible result is checked by the owner. |

### 1.2.4 Operations: what runs after a player starts the game

| Gap | Need | What exists | Missing |
|---|---|---|---|
| `GO-01` | A place where the server of an online match runs | The server is the only authority; a local match runs it inside the game process (§19.6). `crates/server` runs without Godot (§19.2). | Who runs the server of an online match. If one player's game runs it, that player's computer holds the full world, and the protection of §19.6 against revealing hidden units does not cover that player. If rented machines run it, each match costs money for as long as the game is sold (`Q-06`). |
| `GO-02` | Finding opponents | §21 leaves "online platform services" open. | The service. Steam offers lobbies of up to 250 users and matchmaking to every game on Steam, with no documented fee [S26]. |
| `GO-03` | Player identity | §21 leaves accounts open. | Whether the game has its own accounts. With Steam only, the Steam identity suffices. |
| `GO-04` | Connection between two homes | The network library is open (§21). | The library. Maintained Rust libraries on 2026-12-07: `quinn`, `renet` with `renet_steam`, `steamworks` [S16]. Steam relays connections between players of a Steam game [S26]; the relay needs a Steam application, which needs a partner account (`GR-01`). |
| `GO-05` | Updates | — | The rule that all players of a match run the same version, checked at connection. A recording or saved match replays only on the version that produced it, because replay recomputes the match (§19.4). |
| `GO-06` | Crash reports | — | The service and the player's consent. Official Sentry libraries exist for Godot 4.5 or later and for Rust [S13]. A report can include the command log of the match; determinism (§19.4) then reproduces the crash exactly on the developer's machine. |
| `GO-07` | Cheating | A modified client cannot reveal hidden units or change an outcome (§19.6). | A list of what remains: programs that give orders for a player; the player whose game runs the server reading the full world (`GO-01`); leaving a match to avoid a loss; pausing a match 3 times for 60 s (§5.8). |
| `GO-08` | Match statistics | — | Which numbers the server records for balance work, where they are stored, and the player's consent. |
| `GO-09` | A player loses the connection | — | How long the match waits, whether a computer player takes over (`GW-03`), and how the player returns (`GW-05`). |
| `GO-10` | Support | — | Where players report defects and who answers. One person does this in addition to development (risk `RB-07`). |

### 1.2.5 Release and business: store rules, legal checks, recruitment

| Gap | Need | Verified facts on 2026-12-07 | Missing |
|---|---|---|---|
| `GR-01` | A Steam partner account | It needs the legal identity of the signer, a bank account in the same legal name, a tax questionnaire and an identity check. Stated duration 15 to 30 days; Valve wrote on 2026-11-30 that it currently takes longer [S27]. | Whether the owner publishes as a person or as a company (`Q-09`). The plan starts this in `PR1`, because online play through Steam (`PR8`) needs the account. |
| `GR-02` | Store page and release timing | $100 fee per game. 21 days between paying the fee and release. The "coming soon" page is public at least 2 weeks before release. The store page is reviewed before the build; stated 3 to 5 business days, on 2026-11-03 up to 12 business days for builds [S20]. | The dates, counted backwards from the release date (Part 3, `AL6` and `BE4`). |
| `GR-03` | Price | — | The price (`AL6`). |
| `GR-04` | The name | A game called "UnderMine" by Thorium has been sold on Steam since 2019 and on Xbox, Switch and PlayStation. "UnderMine 2" has been in Early Access since 2025-07-22 [S28]. Three US trademark records for UNDERMINE were found; all are dead and none covers games. A complete trademark search could not be run: unverified. | A trademark search by a professional, and the owner's decision on the name, before the store page becomes public (`Q-10`, risk `RB-01`). |
| `GR-05` | Legal texts | — | Licence terms for players, a privacy notice (statistics and crash reports are personal data), and the list of third-party licences that the game must show: Godot, Rust libraries, fonts, assets. A build script generates the list. |
| `GR-06` | Age ratings | Steam requires no rating from a rating board. Its content survey generates the ratings that Germany, Brazil and Indonesia require [S25]. Xbox and Nintendo accept the free IARC questionnaire for games sold only as downloads [S30]. | The answers to the survey (`BE4`). |
| `GR-07` | Disclosure of AI use | Steam's survey asks about AI-made content that players see or hear. The current text does not list program code, and it has no explicit exemption for code [S25]. | The answers, from the record of `GP-10`. |
| `GR-08` | Platform rules | macOS runs only signed and notarized applications by default, and Steam requires notarization for new macOS applications. Notarization needs the Apple Developer Program at 99 USD per year [S18][S32]. Windows signing is optional [S18]. | Whether version 1.0 is released for macOS (`Q-11`). §19.8 lists macOS as supported; the fee is a purchase under decision 2. |
| `GR-09` | Demo and store events | A game may join Steam Next Fest once, with a public demo, before its release. Next dates: June 14–21, 2027 (registration until April 25, 2027) and October 2027. A Real-Time Strategy Fest runs May 10–17, 2027 [S24]. | Whether a demo is made and for which event (`Q-07`). |
| `GR-10` | Console porting | Console programs require a confidentiality agreement and, according to Godot's documentation, a registered legal entity [S29]. The Godot Foundation will supply console ports to licensed developers during 2027 [S9]. | Nothing before release. `PS4` makes the two checks of §19.8. |
| `GR-11` | Community and tester recruitment | — | Where the owner recruits testers and talks to players (`Q-12`). No public test exists (decision 8), so the store page and a demo are the only public contact before release. |
| `GR-12` | Other stores | Epic Games Store: $100 per game; the developer keeps all of the first $1 million per game per year, then 88% [S31]. Steam's relay is not guaranteed for players of other stores [S26]. | Nothing before release (`PS5`). |
| `GR-13` | Share of each sale that the store keeps | Above $10 million of revenue per game Steam keeps 25%, above $50 million 20% [S21]. The share below $10 million is in no public document of Valve; secondary sources state 30%: unverified. | Nothing in this plan depends on it. The owner reads the number in the Steam agreement during onboarding. |

### 1.2.6 Project: what the repository and the sessions need

| Gap | Need | What exists | Missing |
|---|---|---|---|
| `GJ-01` | Repository layout | §19.3 fixes five crates and `godot/`. | Places for the specification, assets, tools, task records, measurements and playtest reports (Part 5, Part 9). |
| `GJ-02` | Automated builds | §19.7 fixes the checks, and requires the determinism check on Windows, macOS and Linux on every change. | The cost. On a private repository GitHub charges per minute: Linux $0.006, Windows $0.010, macOS $0.062, with $12 per month included in the free plan [S14]. Assumed 10 minutes per system per change, one change costs $0.78; 30 changes per day cost about $500 per month. Public repositories and the owner's own machines as build machines cost nothing [S14] (`Q-05`). |
| `GJ-03` | Task tracking | — | `STATUS.md` and one file per task under `docs/tasks/` (Part 9). |
| `GJ-04` | Backups | One remote repository. | A second copy, updated daily (`PP0-05`). Large art and sound files need a storage rule, decided with the art test (`PP2-07`). |
| `GJ-05` | Claude usage cost | — | Part 8. |
| `GJ-06` | Pinned versions | §19.2 pins Godot 4.6 and godot-rust 0.5 "at the start". | The start is now later than §19.2 assumed. Godot 4.7.2 is the newest stable version, and godot-rust 0.5.6 supports it. Godot 4.6 still has full support; Godot 4.5 has security fixes only, which shows the support 4.6 will have after the next release [S7][S8] (`Q-03`). |
| `GJ-07` | Exponential function in fixed-point numbers | The rules of §4.2, §5.5, §8.4, §8.7 and §8.8 use \(e^x\) or \(\ln\). §19.4 forbids floating-point numbers. | The `fixed` library has square root and no exponential or logarithm. The one maintained add-on with these functions is one year old [S17]. `PP1-07` builds the functions as tables inside `crates/sim` and tests them against reference values. |
| `GJ-08` | Signing keys and store passwords | — | A rule that they never enter the repository or a Claude session. Release packages are signed on the owner's machine or by secrets of the build service. |
| `GJ-09` | The session's machine | A cloud session starts from a fresh machine. | A setup script that installs the Rust version, the Godot program and the export files, so no session spends its time installing them (`PP0-03`). |
| `GJ-10` | The owner's test machines | — | Which computers and operating systems the owner tests on (`Q-04`). |

**Verified facts the foundation depends on.** Godot 4 runs without a window when started with the option `--headless`, and the godot-rust project loads its own extension that way in its automated tests [S10]. The Rust target `aarch64-unknown-none` of §19.7 installs with Rust's standard installer [S15]. Godot has no built-in test framework for GDScript projects. Two maintained add-ons exist, GUT and gdUnit4 [S19].

## 1.3 Risk inventory: what can end or reshape the project, and how each risk is settled

Each row states the risk, the prototype, measurement or playtest that settles it, the result that counts as failure, and the change to the plan after a failure. Part 4 holds the tasks cited here by code. Thresholds marked *proposed* are this plan's suggestion. The owner can change them before the measurement runs. A change that alters a decided GDD rule is always the owner's decision and is marked *owner decides*.

Two numbers used below follow from the GDD. The server must run 20 times faster than real time at 20 ticks per second (§19.4). That is 400 ticks per second, so the mean time for one tick is at most 2.5 ms. A map of \(n\) cells per side holds \(15n^2\) cubes: 0.98 million at 256 cells and 3.9 million at 512.

### 1.3.1 Technical risks: settled by prototypes and measurements

| Risk | What can go wrong | Settled by | Failure | Change after failure |
|---|---|---|---|---|
| `RT-01` Simulation speed | Water flow, soil sliding, sight for 8 players and structural support each visit many cubes per tick. Together they exceed 2.5 ms on a large map. | Prototype `PP2-01`: terrain, water and soil on maps of 128, 256, 512 and 1,024 cells per side, run with a broken dam that floods a tunnel network. Measured on the automated build's Linux machine and on the owner's PC. | Water and soil together take more than 1.0 ms mean per tick (proposed) on a 256-cell map with every candidate water rule. | The largest map becomes the largest size that passes (§3.2 lets measured speed set it). Water updates every \(n\)-th tick (§19.4 allows it). If a 128-cell map fails, water changes from flow between cells to one level per connected body of water: owner decides, because §7.1 fixes flow between neighbouring cells. |
| `RT-02` Water rule quality | No rule that is fast enough also conserves volume exactly in fixed-point numbers, levels out, fills connected tunnels, and passes the sluice flow of §7.8. | The same prototype runs four scenario tests on each candidate rule: dam break, U-shaped tunnel, pond filling from a spring, sluice opening. | No candidate passes all four within the time of `RT-01`. | As `RT-01`. |
| `RT-03` Memory and rewind time | The server holds the world, each player's last-seen copy of every cube for fog (§10.6), and the snapshots of the last 10 minutes at 10 s spacing, which are 60, and the command log of the whole match (§19.5). | Prototype `PP2-03`: a 3-hour scripted match with continuous digging and water flow; records memory, snapshot size, and the time to restore and replay. | More than 4 GB for one match (proposed) on the largest map, or a rewind slower than §19.5 states: 0.5 s within the last 10 minutes, 3 s before that. | Complete snapshots at fixed intervals between the change-only ones; a smaller largest map. If both fail, a cap on rewind length: owner decides, because §15.4 sets no cap. |
| `RT-04` Pathfinding | Terrain changes every tick. Routes run over ground, tunnels, wall tops, ramps, ladders and channels. Which openings a unit passes depends on its height (§5.5). | Prototype `PP2-02`: 2,400 units, which are 8 players at the population target of 300 (§9.2), on a 512-cell map with 100 terrain changes per second. | Movement and route search exceed 0.75 ms mean per tick (proposed), or more than 1% of ordered units do not arrive. | Units ordered together share one computed route field; routes are recomputed less often; the population bound is lowered through the map's stone (§9.2). |
| `RT-05` Drawing the terrain | Godot must draw smoothed ground from cubes (§3.2), see-through ground and level cuts (§18.5), clear water (§18.4) and the three map states, and rebuild the drawn ground as cubes change. | Prototype `PP2-04`: a generated 512-cell map in Godot with all views and continuous digging, on the owner's PC (question `Q-04`). | Fewer than 60 frames per second at 1920 × 1080, or the owner cannot follow a tunnel under a base in the level view. | Ground drawn without smoothing; fewer view styles: owner decides, because §18.5 fixes the views. |
| `RT-06` View size on the network | The server sends each of up to 8 clients only what its player sees (§19.6), 20 times per second, including changed terrain and water. | Prototype `PP2-05`: the view stream of one player during a large fight beside flowing water, encoded as `crates/protocol` would encode it. | More than 500 kbit/s mean per client (proposed), or more than 0.5 ms per tick to build 8 views. | Terrain and water changes are sent less often than unit changes; the stream is compressed. |
| `RT-07` Determinism | A floating-point number, a hash map, or a difference between processors makes two machines compute different states. Rewind and recordings then fail (§19.4). | The determinism check of §19.7 runs on every change from milestone `PP1` on. The build rejects floating-point types and hash maps in `crates/sim`. | Any difference in state at any tick between Windows, macOS and Linux, or between 1 and 16 threads. | No change to the plan. The change that caused the difference is removed before other work continues. |
| `RT-08` Rewind covers every system | A system keeps part of its state outside the reversible state, so a rewind restores a world that never existed (§15.6). | Every system gets the test of §19.7 when it is built: step, save, step, rewind, compare. | Any difference. | As `RT-07`. |
| `RT-09` godot-rust | The pinned versions (§19.2) fail to load on one desktop system, or an upgrade changes the interface. | Milestone `PP1` builds and loads the bridge on Windows, macOS and Linux in the automated build. Upgrades are separate tasks at stage boundaries (§19.2). The newest versions on 2026-12-07 are Godot 4.7.2 and godot-rust 0.5.6; Godot 4.6, which §19.2 pins, still receives full support [S7][S8]. | The bridge does not load on one of the three systems. | The C interface of `crates/sim-ffi` with a small C++ extension replaces godot-rust on that system (§19.8). |
| `RT-10` Network play | The delay between an order and its visible result exceeds the 0.1 s that §19.6 accepts, or two players behind home routers cannot connect. | The first online match between two homes, in milestone `PP6`: the first playable version is played online (Part 0, decision 7). | A delay above 0.25 s between two homes in one region (proposed), or a connection that needs manual router settings. | The relay service of Steam forwards the connection [S26], or matches run on rented servers (cost in Part 8). |
| `RT-11` Consoles | Rust output may not link with a console's tools, and godot-rust cannot be loaded there (§19.8). | Only a developer licensed by the console maker can check (§19.8). The Godot Foundation announced on 2026-12-04 that it will give licensed developers console ports of Godot free of charge during 2027 [S9]. Whether those ports load a Rust library is stated nowhere. Scheduled after release (`PS4`). | One of the two checks of §19.8 fails on a console. | That console is dropped, or `crates/sim` is translated for it (§19.8). The plan for PC does not change. |

### 1.3.2 Design risks: settled by playtests and automated matches

| Risk | What can go wrong | Settled by | Failure | Change after failure |
|---|---|---|---|---|
| `RD-01` The core premise (§22) | Players win by fighting only. Digging, undermining and rewinding cost more attention than they return, so players ignore them. Under decision 5 of Part 0 the whole specification exists when this is first tested. | Playtests of the first playable version (`PP6`): each tester plays at least 5 matches (proposed). The build records per match the cubes dug, structures collapsed by undermining, rewinds requested, and how the match ended. | In fewer than half of the matches a tester starts an undermining operation or a rewind without being asked to (proposed), or the owner judges digging operations tedious. | The owner revises the rules of excavation, structural support or rewind. The change procedure of Part 9 corrects the GDD, the specification files that cite the rule, and the code, before any further system is built. This is the reason the first playable version is built first. |
| `RD-02` Readability (§2.4) | A player cannot keep track of structures, tunnels, water, economy and army at once. Matches are decided by events the loser never noticed. | The playtest at every milestone exit from `PP6` on: after the match the tester answers five fixed questions about its state, and the build counts alerts that received no order within 30 s. | Testers answer fewer than 3 of 5 correctly on average (proposed). | Interface work and unit behaviour (`U-AUTO`) come before the next milestone. Whether a player may hand a whole area to the computer, which decision 6 of Part 0 does not include: owner decides. The owner may also remove a system from the default match setup. |
| `RD-03` Balance | One of the ten strategies of §2.3 beats all others, or one is never worth choosing. 83 units and about 210 numbers interact. | Automated matches between computer players that each follow one strategy (`A-BALANCE`), then matches between recruited testers in beta. No public test exists (Part 0, decision 8), so the automated matches supply most of the evidence. | After three rounds of changing provisional numbers, one strategy still wins more than 60% against every other (proposed). | The owner changes a rule, not a number. |
| `RD-04` Computer players | A computer player cannot dig a useful tunnel, flood one, cross a wall by glider, run a spy, or choose a rewind. Human players then beat every difficulty level by using those systems. | One scenario test per system: against a scripted defender that does not react, the computer player must collapse a tower by undermining, flood a tunnel, land a unit behind a wall, convert a building, and reverse a lost fight by rewind. | A scenario still fails after two tasks spent on that behaviour. | The computer player does not use that system below the highest difficulty level. Whether higher levels receive a resource bonus instead: owner decides. |
| `RD-05` Match length | Default timings give matches of 1.5 to 3 hours (§5.8). Five test matches cost a tester 7.5 to 15 hours, and testers abandon matches. | The first playable version records the length of each match and whether it ended in a victory. | More than one third of test matches end without a victory (proposed). | A faster match speed becomes the default (§5.8 offers speeds; their factors are open, §21). |
| `RD-06` Rewind without an answer | A rewind request takes effect at once, and no opponent can counter it (§15.4). The only limits are the crystals a player holds and the allowance of 600 s per match. A rewind may then decide a match by the count of crystals alone, or players may not use it at all. | The build counts in every playtest from `PP6` on: rewinds per match, seconds of allowance used, and whether the winner's last rewind reversed a fight the winner had lost. | In more than half of the matches the winner reversed a lost fight in the last 5 minutes, or fewer than 1 match in 5 contains a rewind (both proposed). | The allowance, the crystal cost, or a way to answer a rewind: owner decides. |
| `RD-07` Rules that can be abused | A sequence of legal actions wins without an answer or prevents a match from ending: burying buildings (§6.3), making a mutant beside an enemy (§10.10), 343 blast cubes per spy (§12.4), a walled player nobody can reach, a trade carrier destroyed to move prices (§8.8), a rewind that no opponent can answer (§15.4). | For every group of rule files, one review session has the single task of finding such a sequence (`PP3`). Automated matches then search for matches that do not end. | A sequence is found that the rules give no answer to. | Recorded in Part 10: owner decides. |
| `RD-08` Reading units | A player cannot tell the 83 torso symbols and six figure sizes apart at normal camera distance (§18.2). | In the first playable version, testers state the make-up of 20 units shown in a picture of a match. | Fewer than 80% stated correctly (proposed). | Larger symbols or stronger outlines: owner decides, because §18.2 fixes the look. |
| `RD-09` Commanding underground | The level views and drawing tools (§18.5, §18.9) do not let a player plan and follow an operation under a base. | Throwaway prototype `PP2-06`, then the first playable version. | After reading one page of instructions, the owner cannot dig a tunnel under a wall and collapse a tower within 10 minutes (proposed). | The views or tools are redesigned: owner decides. |
| `RD-10` Three or more players | Elimination order, two players attacking one, teams, and rewinds by several players at once give matches that the 2-player rules did not foresee (§5.8, §15.4, `Q-GEN-019`). | Playtests of milestone `PR4`, where matches of 3 to 8 players first exist. | The owner judges the results unacceptable. | Owner decides. |
| `RD-11` Fight results with hits | Every fight table of the GDD is computed for an even flow of damage (§10.2). With hits every \(t_{\mathrm{hit}}\), a unit that dies between two hits has dealt less damage than the tables assume, so a result can reverse, and the rule "up to 3 soldiers the larger unit always wins" can fail. | Task `PP3-50`: a tool computes every table from the rules of file `U4` and the parameter file, and lists each fight whose winner changed. | Any fight of §10.3 changes its winner, or a rule that §10 states in words no longer holds. | The owner decides: a different \(t_{\mathrm{hit}}\), a different rule for the first hit (`Q-GEN-018`), or the new results. The GDD tables change by the change procedure. |

### 1.3.3 Production risks: settled by trials of method and by measured speed of work

| Risk | What can go wrong | Settled by | Failure | Change after failure |
|---|---|---|---|---|
| `RP-01` Figures and animation | Claude writes code and cannot reliably produce animated human figures with distinct silhouettes (§18.2). Terrain, walls, towers, symbols and effects can be made by code; figures cannot. | Art test `PP2-07`: one soldier of each type, a 6-soldier unit, a worker, a tower, a wall with a gate, and terrain, made by the cheapest method, shown in Godot. | The owner rejects the look. | The next method in order of cost: figures made by code, then figures the owner makes by hand, then licensed figure sets, then a contracted artist. Every purchase is the owner's decision (Part 0, decision 2). |
| `RP-02` Sound and music | The same limit applies to sound. The GDD defines one sound (§18.8). | Sound test in `PR9`: 20 sounds from a licensed library, heard in a match. | The owner rejects them. | Sounds the owner records, or a contracted sound designer: owner decides. |
| `RP-03` The owner's review time | Every task ends with a check, and checks marked O wait for the owner. The owner's hours set the rate of the whole project. | Measured from `PP0` on: tasks waiting for the owner, and how long. | More than 10 tasks wait longer than 2 weeks (proposed). | Checks move from O to R wherever a test or a review session can decide; O stays at milestone exits. The schedule of Part 8 is recomputed. |
| `RP-04` Claude on a large codebase | A session reads at most 1 million tokens, and Claude Code shortens the conversation at 400,000 by default [S1]. The finished code is assumed to be 170,000 to 300,000 lines and does not fit into one session. Sessions then write code that contradicts the specification, repeat existing code, or weaken tests so that they pass. | The working rules of Part 9, and an audit task at every milestone exit that reports the largest files, repeated code, tests that cite no rule, and failed builds during the milestone. | Tasks need more than 1.5 sessions on average over a milestone, or the audit finds a rule programmed in two places with different results. | Tasks that reorganise the code come before the next milestone; later tasks are made smaller. |
| `RP-05` Claude cannot see the game | A cloud session has no screen (§19.2). Whether Godot can produce pictures inside a cloud session is unverified. | Task `PP0-06` tries it. | No picture can be produced. | Every check of something visible is an O check, or runs in a session attached to the owner's computer. |
| `RP-06` Models, limits and prices change | The project runs for a year or more, support included. Plan limits and prices of Claude change during it. | Part 8 is recomputed at the start of each stage from the usage measured so far. | The measured cost per month is higher than the owner accepts. | The lower-priced model runs more of the build tasks, and fewer sessions run in parallel. The plan and the specification stay on the highest model (Part 0, decision 15). The calendar time grows. |
| `RP-07` One person | The project stops when the owner stops. The repository has one remote copy. | Task `PP0-05` sets up a second copy that is updated every day. `STATUS.md` and the task files record the state after every task. | The owner pauses the project for a month or longer. | No change. Work resumes at the first task that `STATUS.md` shows as not done. |
| `RP-08` Playtesters | A multiplayer test needs 2 to 8 people for 1.5 to 3 hours. The owner has no regular testers, and no public test is planned (Part 0, decisions 4 and 8). | Recruitment starts in `PP6` (Part 4). | Fewer than 4 regular testers at alpha entry (proposed). | Automated matches supply more of the evidence. Whether a free public test is opened after all: owner decides. |
| `RP-09` A specification that cannot be programmed without guessing | A rule is missing, has two readings, or contradicts another file, and the defect is found only when a session programs it. The session then guesses, or the build stops for a question. Under decision 5 of Part 0 all 57 files exist before the first rule is programmed, so a defect of the procedure repeats in every file. | The procedure of Part 5.7. Three counts are recorded per file in `STATUS.md`: differences found by the two reviews, differences the closing review still finds, and questions that build sessions record about the file from `PP5` on. `PP1-19` reads the first counts after file `F1`. | The closing review finds more than 2 new differences per file on average, or build sessions record more than 1 question per 2 files (both proposed). | A second round of review and correction for the files concerned, and a correction of the procedure in `spec/README.md`. |
| `RP-10` The highest model's share of the usage limit | The plan and the specification are written on the highest model only (Part 0, decision 15). On a subscription that model may use at most half of the weekly limit [S3]. About 360 to 440 of the sessions of pre-production are of this kind (Part 8). | `PP1-17` measures the sessions per week that the limit allows on the highest model. | Fewer than 15 per week (proposed). | The calendar time of pre-production grows in proportion. The quality rules stay. |

### 1.3.4 Business risks: settled by searches, counts and the owner's decisions

| Risk | What can go wrong | Settled by | Failure | Change after failure |
|---|---|---|---|---|
| `RB-01` The name | A game called "UnderMine" is sold on Steam and three consoles, and its successor is in Early Access [S28]. Players confuse the two in store search, or the other publisher objects. No complete trademark search has been made. | A trademark search by a professional and the owner's decision (`Q-10`), before the store page is public (`AL6`). | The search finds a live mark for games that conflicts, or the professional advises against the name. | A new name. The title is kept in one text entry of the game and in the store material, so code does not change. |
| `RB-02` Nobody to play against at release | An online match needs 2 to 8 players at the same time. With no public version before release (decision 8), no group of players exists on the first day. | Wishlist count of the store page and, if made, the demo. Computer players at several difficulty levels make every match type playable alone. | The count is below the threshold the owner sets when the store page opens (`AL6`). | A demo in a store event before release, or a later release: owner decides. |
| `RB-03` Paying customers find the balance problems | Decision 8 removes the public test that would find them. | Automated matches (`AL2`) and matches between recruited testers (`BE1`). | At the exit of `BE1` one strategy of §2.3 wins more than 60% against every other, or fewer than 50 matches between humans were played (both proposed). | More test rounds before release. Whether a free public test is opened after all: owner decides. |
| `RB-04` Server cost | If rented machines run the matches (`GO-01`), the cost continues for as long as the game is sold, and income arrives once per buyer. | Measurement in `AL3`: memory and processor time of one match at the largest scale. The owner decides `Q-06` with that number. | The owner judges the monthly cost at the expected number of matches too high. | Matches run inside one player's game as the default, and rented machines only for ranked matches or not at all. |
| `RB-05` Store waiting periods | Partner onboarding and build review take longer than stated: both were delayed in November 2026 [S20][S27]. | Onboarding starts in `PR1`, about a stage earlier than needed. Part 3 counts the review periods backwards from the release date with the delayed durations. | The account is not active when `PR8` starts. | `PR8` builds online play on the direct connection of the first playable version and adds Steam's services when the account exists. |
| `RB-06` Licences and personal data | An asset, a font or a Rust library has a licence that forbids sale, or the game records data without a legal basis. | The source record (`GP-10`), an automated licence check of all Rust libraries in the build, and a review of the legal texts by a professional before release (a purchase; owner decides). | A licence conflict is found. | The asset or library is replaced. |
| `RB-07` Support work on one person | After release the owner answers defect reports, cheating reports and balance complaints in addition to all development. | Crash reports arrive with the command log and reproduce exactly (`GO-06`). `PS1` sets how often patches appear. | The owner cannot keep the patch interval. | A longer interval, announced on the store page. |
| `RB-08` Interest in the game is unknown | No number exists for how many people want this game. | The wishlist count after the store page opens (`AL6`). | Below the owner's threshold (as `RB-02`). | Owner decides: demo, more time before release, or release as planned. |
| `RB-09` One store | Release is on Steam only, and the relay of `GO-04` belongs to Steam. | The direct connection of the first playable version stays in the code as a second way to connect. | Steam changes its terms in a way the owner does not accept. | Other stores are added (`PS5`), and matches connect directly. |

## 1.4 Approach comparison: how much is specified before the first rule is programmed

Three orders of work were compared and put to the owner as a question. They differ in how much is specified before the first code that holds a game rule.

- **(A) Complete specification first.** Every system of Part 1.1 is specified, the 27 systems of groups N, V and A included. The build starts afterwards.
- **(B) Incremental.** Each milestone specifies its own systems, builds them, and ends with a playtest.
- **(C) Combined.** The 61 rule systems of groups F to T are specified completely. The systems of groups N, V and A are specified part by part, at the start of the milestone that first needs each part.

**Two kinds of code exist under all three.** A throwaway prototype answers one question, such as "which water rule is fast enough", and is deleted from `main` once the answer is recorded. It may break the rules of §19, because nothing is built on it. All other code is built in the permanent codebase under §19 and is kept. An early playable version, such as the first playable version of Part 6, is permanent code: later milestones add to it.

**Three things are the same under all three.** The engine foundation of §20 Phase 0 holds no game rule and is built while rules are specified. The prototypes of milestone `PP2` supply measurements the specification needs. The build is ordered so that the first playable version comes first and is played before further systems are built.

**Assumptions behind the numbers.** One specification file costs 2.5 sessions (writing, review, correction) and 1.5 owner hours (reading, answering its questions, accepting). Part 5 lists the 57 files. The first playable version contains 54 systems, 34 of them rule systems. They are in 25 rule files and 13 further files. Setup costs the owner 5 hours, foundation and prototypes 15, and building the first playable version 35. Claude's usage limit allows 30 to 40 sessions per week. All of these are assumed. None is measured.

| | (A) Complete specification first | (B) Incremental | (C) Combined |
|---|---|---|---|
| **Specified before the first rule is programmed** | 88 systems in 57 files | The 54 systems of the first playable version: 25 rule files and parts of 13 further files | 61 rule systems in 41 files, and parts of 13 further files |
| **Owner hours before the first playtest** | About 140 | About 105 | About 130 |
| **Sessions before the first playtest** | About 290 | About 205 | About 260 |
| **Calendar time to the first playtest** | 7 to 10 weeks | 5 to 7 weeks | 7 to 9 weeks |
| **What it costs** | Interface, computer players, online services, tutorial and saving are specified before any match has been played. Those files are the ones a playtest is most likely to change. | Contradictions between systems are found after code exists. Part of the early code is rewritten when a system specified later needs a different interface: assumed 10 to 20%. | Almost the cost of (A): the first playable version already needs parts of 13 of the 16 files that (C) postpones. |
| **What it protects against** | Contradictions between any two systems, and state that a system forgot to make reversible (§15.6). The owner makes every design decision in one period, knowing the whole game. | Writing specification for systems that a playtest later redesigns. | Contradictions between rule systems. |
| **Code thrown away** | Prototypes, by plan. Code changes later only where a playtest changes a rule. | Prototypes, and the rewritten part of early milestones. | As (A). |
| **Code kept** | Everything built after the specification. | Every milestone. | Every milestone. |
| **A rule proves wrong in play after code depends on it** | The GDD changes first. The index of rule identifiers (Part 5) lists every specification section, test and source file that cites the rule. All 57 files exist, so every effect of the change is found in the specification text; built systems also change in code and tests. | The GDD, one milestone's specification and its code change. Systems not yet specified are designed on the corrected rule. No index shows which later systems the old rule would have affected. | As (A) for rule systems. Effects on interface and surrounding features are found when those parts are specified. |

**The question's numbers and these numbers differ.** The question gave 280, 80 and 100 owner hours for (A), (B) and (C). It described (A) without a playtest before the end of the build, and it estimated 42 files where Part 5 now lists 57. With the first playable version built first under every approach, the three differ by at most 35 owner hours.

**Recommendation made: (C). Decision: (A), by the owner on 2026-12-07** (Part 0, decision 5). The recommendation followed from the cost row: under (A) the interface is specified before a match shows what it must do. The corrected numbers show that this cost is about 10 owner hours and 30 sessions.

**The numbers of this section are those of 2026-12-07.** Since decision 16 of Part 0 one specification file costs 5.5 sessions instead of 2.5, under all three approaches. The comparison between the approaches is unchanged by that; Part 8 holds the present numbers.

**How the plan limits the cost of (A).**

1. The files for interface, network and surrounding features are written last (`PP4`), after the rule files are accepted, so they describe accepted rules.
2. Two throwaway prototypes come before the interface files: the terrain and view prototype `PP2-04` and the digging and undermining prototype `PP2-06`. The owner has then seen and used the level views and drawing tools that the files describe.
3. The first playable version is the first build milestone. Its playtest (`PP6`) tests the core premise of §22 after about 140 owner hours.
4. Every rule has a fixed identifier, and a generated index connects it to specification text, tests and source files. A rule that a playtest proves wrong is corrected in every place the index lists.

---

# PART 2. STAGES FROM NOW TO SUPPORT AFTER RELEASE

| Stage | Goal | Milestones | The owner knows the stage is finished when |
|---|---|---|---|
| **Pre-production** | The whole game is specified, every risk that a measurement can settle is measured, and the core premise of §22 has been played. | `PP0`–`PP6` | The owner has accepted all 57 specification files, has played the first playable version against the computer and against a human, and has recorded the premise decision. |
| **Production** | Every system of the GDD exists in the game and has been played. | `PR1`–`PR9` | A match with water, the full economy, research, every unit feature, gliders, spies and time worms runs online for 2 to 8 players on a generated map, and the owner has played the content of each milestone. |
| **Alpha** | The complete game is balanced by automated matches, runs at the largest scale, and has every surrounding feature. | `AL1`–`AL6` | Computer players of every difficulty level use every system; the balance report shows no strategy outside the agreed range; the performance tests pass at the largest scale; tutorial, recordings and saving work; the store page is public. |
| **Beta** | People other than the owner have tested the game, and it is ready for sale. | `BE1`–`BE4` | Recruited testers have played the agreed number of matches; no known defect of the two highest classes (Part 9) is open; Steam has approved the release build. |
| **Release** | Version 1.0 is on sale. | `RL1` | The game can be bought, and every crash reported more than once in the first week is fixed. |
| **Post-release support** | The game stays playable, fair and on sale. | `PS1`–`PS5` | This stage has no end. Every 3 months the owner reviews defects, balance and income and decides the next 3 months. |

**Order.** Stages follow each other. Inside a stage, milestones follow their numbers unless Part 3 states otherwise. `PP1`, `PP2` and `PP3` overlap, because prototypes and specification files that do not depend on each other run as parallel sessions.

---

# PART 3. MILESTONES: WHAT EACH PRODUCES AND HOW THE OWNER CHECKS IT

Each milestone states its goal, what it produces, its entry conditions, its exit conditions, and what it depends on. Every exit condition is something the owner can observe: a file to open, a build to play, or a page of the automated build to read.

## 3.1 Pre-production

### `PP0` — The repository is ready for task sessions

- **Goal.** A session can start any task from the repository alone, and its result is recorded where the next session finds it.
- **Produces.** `CLAUDE.md` with the working rules of Part 9; `STATUS.md`; `docs/tasks/`, `docs/decisions/`, `docs/measurements/`, `docs/playtests/`; `spec/` with its README, the first glossary and the first `params.toml` from §23; the tool `tools/spec-index`; a setup script for the session machine; a second copy of the repository; a report on whether a cloud session can obtain pictures from Godot.
- **Entry.** The owner approves this plan.
- **Exit.** `STATUS.md` shows every `PP0` task as done. The owner starts one trial task from its file in `docs/tasks/`, and it ends with a commit on `main` and an updated `STATUS.md`. The second copy shows yesterday's commit. Questions `Q-01` to `Q-05` are answered.
- **Depends on.** Nothing.

### `PP1` — Foundation (§20 Phase 0)

- **Goal.** The rule-free base of every system exists and passes its checks on three operating systems.
- **Produces.** The review of the changes that were made to `GDD.md`, the glossary and the parameter file on 2026-12-09, with its corrections (`PP1-00a` to `PP1-00e`). The file format of Part 5.2 in `spec/README.md`, with the checks of Part 5.9 in `tools/spec-index` (`PP1-18`). Specification files `F1`, `F2`, `F3`, `N1`, `A1`, accepted. The corrected procedure after the first file (`PP1-19`). The five crates of §19.3 and the Godot project, with one unit walking on flat ground. The automated build with every check of §19.7.
- **Entry.** `PP0` exit.
- **Exit.** `docs/tasks/PP1-00e-review.md` lists no open difference. File `F1` passed all five steps of Part 5.7 before any other file was started. The owner starts the Godot project on their own PC and sees the unit walk. The page of the automated build shows passing results for the tests, the determinism check on Windows, macOS and Linux, the build without the standard library, and the Godot match without a window. The test "step, save, step, rewind, compare" passes.
- **Depends on.** `PP0`.

### `PP2` — Prototypes and measurements

- **Goal.** Every risk that a measurement can settle is settled before the specification files that depend on it are written.
- **Produces.** One report per prototype in `docs/measurements/` and a summary. Decisions on the water rule (§21), the largest map (§3.2), the population per player (§9.2), the update interval and the number of soil slides per tick (§21), and the art method. The prototype code is deleted.
- **Entry.** The parts of `PP1` each prototype needs: fixed-point numbers for `PP2-01` to `PP2-03`, the bridge for `PP2-04`, `PP2-06` and `PP2-07`.
- **Exit.** The owner has read `docs/measurements/summary.md`, in which every risk of Part 1.3 settled here has its measured value beside its threshold. The owner has used prototypes `PP2-04` and `PP2-06` on their own PC and has accepted or rejected the art test. The directory `prototypes/` no longer exists on `main`.
- **Depends on.** `PP1`.

### `PP3` — Rule specification

- **Goal.** Every rule of the game is stated precisely enough to program and to test.
- **Produces.** The remaining 38 rule files of Part 5, each through the five steps of Part 5.7. `params.toml` with every number. The glossary. An owner's answer to every remaining part of a design gap (Part 1.2.1) and to `Q-GEN-018` to `Q-GEN-022`. The design decisions of §21 and the water rule, decided (Part 7). Every fight table of the GDD computed with hits (`PP3-50`).
- **Entry.** For each file: the files it needs (Part 5) are accepted, and the `PP2` report it depends on exists.
- **Exit.** `STATUS.md` shows all 41 rule files as accepted by the owner. `tools/spec-index` reports no rule without an identifier, no number outside `params.toml`, and no section of §3 to §17 without a rule that cites it. `spec/questions.md` holds no open question for a rule file.
- **Depends on.** `PP1`, `PP2`.

### `PP4` — Specification of presentation, network and surrounding features, and acceptance of the whole

- **Goal.** The remaining 14 files are written, and the specification is checked as a whole.
- **Produces.** Files `N2`, `N3`, `V1`–`V7`, `A2`–`A6`. Six reports on contradictions between files and six reports on matches walked through by hand (Part 5.11), and their corrections. The test list: one planned test for every number the GDD states as a result (§19.7). The task lists of Part 4 from `PP5` on, rewritten from the accepted specification.
- **Entry.** `PP3` exit. The owner has used prototypes `PP2-04` and `PP2-06`.
- **Exit.** The owner has accepted all 57 files. The twelve reviews list no open contradiction and no step without a rule. Every design and technical decision of §21 is decided (Part 7). The owner writes the acceptance entry in `docs/decisions/`. From that entry on, sessions may program game rules.
- **Depends on.** `PP3`.

### `PP5` — First playable version built

- **Goal.** Two players can play a complete match on one map with the systems of Part 6.
- **Produces.** 35 rule systems in `crates/sim` with their tests, among them the glider flight that starts every match (§5.8). The server with per-player views. A direct connection between two computers. The Godot client with views, orders, drawing tools and first panels. A scripted computer opponent. Match statistics. Installable packages.
- **Entry.** `PP4` exit.
- **Exit.** The owner installs the package and plays one match against the computer opponent to a victory or a defeat. The owner plays one online match against a second person. The automated build passes, including the rewind test and the determinism check over a scripted full match.
- **Depends on.** `PP4`.

### `PP6` — First playable playtests and premise decision

- **Goal.** The questions of Part 6 are answered from played matches.
- **Produces.** The playtest protocol. At least 10 matches against the computer and 10 between humans, with statistics (both proposed). The report. The owner's premise decision. Rule changes from that decision, made. Part 8 recomputed from measured speed, with a range for the release date.
- **Entry.** `PP5` exit. At least 2 recruited testers (risk `RP-08`).
- **Exit.** `docs/playtests/PP6-report.md` answers every question of Part 6 with numbers. The decision entry exists. Every change from the decision is on `main` and the automated build passes.
- **Depends on.** `PP5`.

## 3.2 Production

Every production milestone has the same entry condition, the exit of the milestone before it, and the same three closing exit conditions: the automated build passes with the rewind test over a scripted match that uses the new systems; the owner has played the new content; the playtest report of the milestone exists. The table lists what is specific.

| Milestone | Goal | Systems first built | Specific exit condition | Depends on |
|---|---|---|---|---|
| `PR1` Water | Water flows, fills channels and tunnels, and is controlled by sluices and pumps. | `W-WATER`, `W-CHANNEL`, `W-FLOOD`, `W-SLUICE`, `S-UNDER` | The owner floods an enemy tunnel by opening a sluice and drains a channel to mud. The speed test of risk `RT-01` passes on the largest map size. The owner has sent the Steam partner application (`GR-01`). | `PP6` |
| `PR2` Economy and research | Food, timber, recycling, trade and research work as §8 and §11.3 state. | `E-FARM`, `E-FOREST`, `E-RECYCLE`, `E-MARKET`, `P-RESEARCH` | The owner plays a match with farms under each of the three methods, planted forest, the nonplayer market and buildings made available by research. The tests of the numbers stated in §8 pass. | `PR1` (channels carry goods, §7.3) |
| `PR3` Military completion | Every unit rule of §10 works. | `U-INTEL`, `U-MERGE`, `U-MUTANT`, `U-HEAL` | The owner merges and splits units in the field from the ranked list, reads the intelligence count, makes a mutant and heals units in a hospital. | `PR2` (research) |
| `PR4` Generated maps, 3 to 8 players | Matches for 2 to 8 players start from the setup screen on generated maps. | `W-MAPGEN` | The owner generates maps of the smallest and the largest size for 2, 4 and 8 players. A match of 8 with computer players runs to a victory. A tool reports that the start areas are equal within the tolerance of file `W7`. | `PR1`, `PR2` |
| `PR5` Gliders | Units cross walls by air, and towers turn gliders off course. | `G-BUILD`, `G-AA`; `G-FLIGHT` completed | The owner lands a unit behind a wall, captures a tower from the air, and sees a tower turn a glider off course. The tests of the numbers stated in §13 and §14 pass. | `PR2` (recycling) |
| `PR6` Spies | Every spy action of §12 works. | `Y-SPY`, `Y-DETECT`, `Y-CRYSTAL`, `Y-CONVERT`, `Y-BOMB`, `Y-BCONV`, `Y-SABOTAGE`, `Y-MEDIC` | The owner performs each action once in a match: disguise, detection, unit conversion, explosive charge, building conversion, cloaking, phasing, stasis bomb, sabotage, black market, field medic. | `PR1`, `PR2`, `PR3` |
| `PR7` Time completion | Time worms exist, and rewind is verified over every system. | `T-WORM` | Time worms appear in a match after more than 5 minutes of rewind within 10 minutes (§15.8). The memory and rewind-time thresholds of risk `RT-03` hold in a scripted 3-hour match with every system active. | `PR6` |
| `PR8` Online play | Players find each other, reconnect, save and resume. | `N-ONLINE`, `A-SAVE` | The owner opens a lobby and a tester joins from another home. A player loses the connection, a computer player takes over, and the player returns. A match is saved and resumed. | `PR4`; the Steam account (`RB-05`) |
| `PR9` Art and sound, first complete pass | Every object and event has its figure, shape, effect and sound. | — | The owner plays a match in which nothing on the lists of files `V3` and `V4` is missing, and accepts or rejects each list entry. | `PR7` |

## 3.3 Alpha

| Milestone | Goal | Produces | Exit | Depends on |
|---|---|---|---|---|
| `AL1` Computer players of every difficulty level | A computer player uses every system. | `A-COMP` complete; difficulty levels; taking over a disconnected player. | The five scenario tests of risk `RD-04` pass. The owner beats the easiest level and loses to the hardest (proposed). | `PR9` |
| `AL2` Balance by automated matches | The 36 playtesting values of §21 are set. | `A-BALANCE`: one computer player profile per strategy of §2.3; parameter searches; balance reports. | The report shows each of the ten strategies of §2.3 winning between 40% and 60% of its matches against the others (proposed). Each number of the 36 entries in `params.toml` has the status "set" and cites a report. | `AL1` |
| `AL3` Performance at the largest scale | The thresholds of risks `RT-01` to `RT-06` hold in the complete game. | Measurements; optimisation tasks. | A scripted 3-hour match of 8 players on the largest map: server at 20 times real time or faster; 60 frames per second at 1920 × 1080 on the owner's PC; memory and view size under their thresholds. | `AL1` |
| `AL4` Tutorial, recordings, end screen | A new player can learn the game alone. | `A-TUTOR`, `A-REPLAY`, the end screen of `A-TELEM`. | A person who has never played finishes the tutorial and then beats the easiest computer player. The owner watches the recording of an earlier match. | `AL1` |
| `AL5` Art and sound, final pass | The look and sound are final. | Final figures, shapes, effects, icons, sounds, music if `Q-08` says so. | The owner accepts every entry of the lists in files `V3` and `V4`. | `PR9` |
| `AL6` Store page and legal preparation | The public can see the game and add it to a wishlist. | The name decision with its trademark search (`Q-10`). The public "coming soon" page. The price. Drafts of the legal texts. The generated licence list. The wishlist threshold of risk `RB-02`. | The store page is visible to the public. Decision entries exist for name, price and threshold. | The Steam account; `AL5` for the store pictures |

## 3.4 Beta

| Milestone | Goal | Produces | Exit | Depends on |
|---|---|---|---|---|
| `BE1` Matches between recruited testers | Humans other than the owner test balance and stability. | Builds for testers; defect records; a balance report from human matches. | At least 50 matches between humans are recorded (proposed). No defect of the two highest classes is open. The thresholds of risks `RD-02`, `RD-03` and `RD-06` hold. | `AL2`, `AL3`, `AL4` |
| `BE2` Accessibility and localization | Options and languages are complete. | `A-ACCESS`, `A-L10N`. | The owner switches to each language of `Q-14`, and a tool reports no untranslated text. Each option of file `A5` works. | `AL5` |
| `BE3` Demo | A public demo exists. Only if `Q-07` says so. | A demo build with its own content limits. | Steam's review accepts the demo, and it is registered for the chosen event. | `AL6` |
| `BE4` Release candidate | The build that will be sold is approved. | Signed packages; crash reports; the version check; the answered content survey; the release checklist. | The store fee was paid at least 21 days before the planned date, and the "coming soon" page was public at least 2 weeks [S20]. Steam shows the build as approved. The owner installs it from Steam on each supported system and plays one online match. | `BE1`, `BE2` |

## 3.5 Release and post-release support

| Milestone | Goal | Produces | Exit or review | Depends on |
|---|---|---|---|---|
| `RL1` Version 1.0 on sale | The game is sold. | The release; a patch process. | The game can be bought. Every crash reported more than once in the first week is fixed. | `BE4` |
| `PS1` Patches | Defects are corrected at a fixed interval. | Patches: every 2 weeks for 2 months, then monthly (proposed). | Reviewed every 3 months. | `RL1` |
| `PS2` Balance from recorded matches | Numbers follow what players do. | Balance reports from match statistics; changes to `params.toml`. | Reviewed every 3 months. | `RL1` |
| `PS3` Additions | New maps or features the owner decides. | Each addition passes through the change procedure of Part 9. | The owner's decision per addition. | `RL1` |
| `PS4` Console check | The two checks of §19.8 are made. | A report: whether Rust output links with each console's tools, and whether a custom module can be compiled into the console build of Godot. | The owner decides on a port. Needs a console licence (`GR-10`). | `RL1` |
| `PS5` Other stores and languages | The game reaches more buyers. | Packages for other stores; further languages. | The owner's decision per store and language. | `RL1` |

---

# PART 4. TASKS: ONE CLAUDE SESSION EACH

One row is one task, and one task is one Claude session, except where a row says otherwise. **Reads** lists what the session reads beyond `CLAUDE.md` and its task file. A code such as `W2` is the specification file of that code (Part 5). **Writes** lists what the session changes. `sim/x` stands for `crates/sim/src/x/` together with its tests in `crates/sim/tests/x/`. **Check** uses the letters of "How to read this plan": T tests, R review session, O owner.

A task that cannot finish in one session ends by writing a continuation task (Part 9). The lists from `PP5` on are rewritten from the accepted specification in task `PP4-24`. Until then they show the planned content and size of each milestone.

**Which model runs a task.** A task that writes, reviews or corrects `GDD.md`, this plan, the glossary, the parameter file or a specification file runs in the main model of a session started on the highest model, and gives no part of that work to a subagent (Part 0, decision 15). The tables mark these tasks with **H** in the column "Check" or in the heading of their table.


## `PP0` — The repository is ready for task sessions

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `PP0-01` | Write `CLAUDE.md` from Part 9, `STATUS.md` with one line per task of Part 4, and the template of a task file | Parts 4, 9 | `CLAUDE.md`, `STATUS.md`, `docs/tasks/TEMPLATE.md` | O |
| `PP0-02` | Create `spec/`: README with the file template and identifier rules of Part 5, `questions.md`, `changes.md`. Build the tool that writes `spec/index.md` and fails on a duplicate identifier, a rule without identifier, or a number that `params.toml` lacks | Part 5 | `spec/README.md`, `tools/spec-index/` | T, R |
| `PP0-03` | Setup script for the session machine: pinned Rust, the Godot program, export files (`GJ-09`) | §19.2; `Q-03` | `tools/setup.sh` | T: a fresh session builds the empty workspace |
| `PP0-04` | First automated build: runs `tools/spec-index` on every push | `Q-05` | `.github/workflows/` | T |
| `PP0-05` | Second copy of the repository, updated daily. The owner creates the second location (`GJ-04`) | — | a scheduled job; entry in `docs/decisions/` | O |
| `PP0-06` | Try to obtain a picture from Godot in a cloud session by drawing without a screen into a file; record the method or the failure (`RP-05`) | — | `docs/measurements/PP0-06.md`, `tools/picture/` | O sees the picture |
| `PP0-07` | Glossary, first version: every term the GDD defines, with its section | all of `GDD.md` | `spec/glossary.md` | R, O |
| `PP0-08` | `params.toml`, first version: one entry per row of §23 with identifier, value, unit, status and section. A test proves that every row of §23 has an entry | §23, §21 | `spec/params.toml` | T, R |
| `PP0-09` | Record the 8 decisions of Part 0 and the answers to `Q-01`–`Q-05` as dated entries | Parts 0, 10 | `docs/decisions/` | O |
| `PP0-10` | Change §20 of the GDD into a pointer to this plan, if the owner approves | §20 | `GDD.md` | O |

## `PP1` — Foundation

**Review of the changes of 2026-12-09 (H).** One session changed `GDD.md`, the parameter file, the glossary and the questions file on 2026-12-09, and no session has reviewed that work. Every specification file is derived from these four files, so they are reviewed first. The three review tasks run in parallel; none reads the conversation of the session that made the changes.

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `PP1-00a` | Review `GDD.md` against the owner's answers, part 1: the items TD, WA, WT and UC. For each item: the owner's own words, the proposal, the approval, and every sentence of `GDD.md` that states the rule. Report each sentence that says more, less or something else than the answer, and each place that still states the rule the answer replaced | `docs/decisions/2026-12-09-form-answers.md`, `-gdd-change-proposal.md`, `-gdd-changes-approved.md`, `-gdd-changes-applied.md`; the sections of `GDD.md` those items changed | `docs/tasks/PP1-00a-review.md` | R, H |
| `PP1-00b` | The same review, part 2: the items EC, SP, GL, TR, MS, UI and SW-01 to SW-24. In addition, for the whole document: every entry of §21 against the section it cites; every row of §23 against the section it cites; every cross-reference `§x.y` leads to a section that states what the reference says | as `PP1-00a`; all of `GDD.md` | `docs/tasks/PP1-00b-review.md` | R, H |
| `PP1-00c` | Review `spec/params.toml`, `spec/glossary.md` and `spec/questions.md` against the present `GDD.md`: each entry of the parameter file against its row of §23 and its section; each of the 545 glossary entries against the sentence that defines the term; the tables of chosen words; each answered question against the answer; each open question against the GDD | `GDD.md`, `spec/README.md`, the three files | `docs/tasks/PP1-00c-review.md` | R, H |
| `PP1-00d` | Correct every difference of the three reports. A correction to `GDD.md` cites the item of the answers file. A difference that the owner's answers do not decide becomes a question in `spec/questions.md` and is put to the owner in a form | the three reports | `GDD.md`, `spec/params.toml`, `spec/glossary.md`, `spec/questions.md`, `spec/index.md`, `docs/decisions/` | T, H |
| `PP1-00e` | Closing review: every difference of the three reports is corrected or answered with a reason; the corrections introduced no new difference; the automated build passes | the three reports, the changes of `PP1-00d` | `docs/tasks/PP1-00e-review.md` | R, H |

**Format and checks of specification files.**

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `PP1-18` | Bring `spec/README.md` to the file format of Part 5.2 and the procedure of Part 5.7, with one worked example of every section. Extend `tools/spec-index` by the checks of Part 5.9, each with a test that proves the tool fails on a file with that defect. The main model writes `spec/README.md`; the tool's code may be given to a subagent | Part 5; `spec/README.md`; `tools/spec-index/` | `spec/README.md`, `tools/spec-index/` | T, R, H for `spec/README.md` |
| `PP1-19` | Review of the procedure after file `F1`: count the differences each step found in `F1`, list the kinds of defect that the writing step let through, and correct `spec/README.md`, the task files of the other `PP1` files and, if a step proved useless or missing, Part 5.7 | the five task files of `PP1-01` with their results; `F1` | `spec/README.md`, `docs/tasks/`, Part 5 | R, O, H |

**Specification files (H).** Each row is five tasks, the steps a to e of Part 5.7: a writes the file, b reviews it against the GDD, c reads it as the session that will program it, d corrects it, e is the closing review. b and c run in parallel. The owner accepts the file after e. `PP1-01` is finished through step e, and `PP1-19` is done, before step a of any other file starts.

| Tasks | File | GDD sections read | Files read | Report read | Gaps and §21 items answered |
|---|---|---|---|---|---|
| `PP1-01` a–e | `F1-numbers-time-jobs.md` | §19.4, §19.3 | — | — | §21 tick rate, as the provisional value until `PP2-08` |
| `PP1-02` a–e | `F2-state-snapshots.md` | §15.2, §15.3, §19.4, §19.5, §15.6 | `F1` | `PP2-03` (correction after the report) | §21 snapshot interval |
| `PP1-03` a–e | `A1-automated-build.md` | §19.7 | `F1` | — | — |
| `PP1-04` a–e | `F3-parameters-match-setup.md` | §23, §3.2, §5.8 | `F1`, `F2` | — | §21 match speed factors; number and length of player pauses |
| `PP1-05` a–e | `N1-protocol-server-bridge.md` | §19.3, §19.6, §19.8, §18.10 | `F2` | — | — |

**Build.** These tasks start when the file they read is accepted.

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `PP1-06` | Workspace with the five crates and the Godot project; pinned versions; build rules that reject floating-point types and hash maps in `crates/sim` (`RT-07`) | `F1`, `N1`; §19.3 | workspace files, `godot/` | T |
| `PP1-07` | Fixed-point number type; tables for exp, ln and square root; tests against reference values (`GJ-07`) | `F1` | `sim/num` | T, R |
| `PP1-08` | Tick loop, tick-stamped commands in fixed order, seeded random generator | `F1` | `sim/tick` | T, R |
| `PP1-09` | State store: reversible state, ledger, ordered collections | `F2` | `sim/state` | T, R |
| `PP1-10` | Snapshots, command log, replay to a tick. Test on one unit on flat ground: step, save, step, rewind, compare | `F2` | `sim/snapshot` | T, R |
| `PP1-11` | Parallel jobs that merge in fixed order. Test: 1 thread and 16 threads give equal state | `F1` | `sim/jobs` | T, R |
| `PP1-12` | Loader of `params.toml`. The build fails when code reads a parameter the file lacks | `F3` | `sim/params` | T |
| `PP1-13` | Protocol messages for commands and views; the in-process server, first version | `N1` | `crates/protocol`, `crates/server` | T, R |
| `PP1-14` | `godot-bridge`, and a Godot scene that draws one unit moving | `N1` | `crates/godot-bridge`, `godot/` | T, O |
| `PP1-15` | `sim-ffi` C interface; build of `sim` and `protocol` for `aarch64-unknown-none` | `N1`; §19.8 | `crates/sim-ffi` | T |
| `PP1-16` | Automated build, complete: tests, determinism check on three systems, Godot match without a window, packages. Record the cost of one run | `A1`; `Q-05` | `.github/workflows/` | T, O |
| `PP1-17` | Milestone audit (Part 9). Recompute Part 8 from the sessions used so far, with the sessions per week on the highest model counted separately (`RP-10`). Write the task files of `PP2` and of the first `PP3` files | `STATUS.md` | `docs/measurements/PP1-audit.md`, Part 8, `docs/tasks/` | R, O, H |

## `PP2` — Prototypes and measurements

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `PP2-01` | Water and soil speed. Three candidate water rules on maps of 128, 256, 512 and 1,024 cells per side; four scenario tests each: dam break, U-shaped tunnel, pond from a spring, sluice opening. The pile rule of §6.3 with 8 neighbours, and the number of soil slides one tick can process (`RT-01`, `RT-02`; §21) | §7.1, §7.8, §6.3, §19.4 | `prototypes/water`, `docs/measurements/PP2-01.md` | O reads the report |
| `PP2-02` | Pathfinding. 2,400 units, with one unit per cell (§10.5), on a 512-cell map with 100 terrain changes per second (`RT-04`). The number of units at which the mean tick exceeds its limit, on the machine of the automated build and on the owner's PC: the measurement that §21 requires for the population per player | §5.5, §10.5, §9.2 | `prototypes/path`, `PP2-02.md` | O reads the report |
| `PP2-03` | Memory, snapshot size, and time to restore and replay, in a scripted 3-hour match with digging and water, with snapshots every 10 s kept for 10 minutes and rewinds of up to 600 s (`RT-03`) | §15.4, §19.5 | `prototypes/rewind`, `PP2-03.md` | O reads the report |
| `PP2-04` | Terrain and views in Godot on a generated 512-cell map with continuous digging: smoothed ground, see-through ground, level views, water (`RT-05`) | §3.2, §18.4, §18.5 | `prototypes/terrain-view`, `PP2-04.md` | O uses it |
| `PP2-05` | Size of one player's view stream during a large fight beside flowing water (`RT-06`) | §10.6, §19.6 | `prototypes/view-size`, `PP2-05.md` | O reads the report |
| `PP2-06` | Digging, level views with several levels at once, drawing tools with shoring and pile sites, and undermining by the rule of §6.5: support zone, roof, last supporting column, sinking towers (`RD-09`) | §6.2, §6.3, §6.5, §18.5, §18.9 | `prototypes/dig`, `PP2-06.md` | O uses it |
| `PP2-07` | Art test: one soldier of each type, a 6-soldier unit, a worker, a tower, a wall with a gate, terrain, by the cheapest method (`RP-01`) | §18.1–§18.4 | `prototypes/art`, `PP2-07.md` | O accepts or rejects |
| `PP2-08` | Summary: each measured value beside its threshold; the list of decisions the owner must make | reports `PP2-01`–`PP2-07` | `docs/measurements/summary.md` | O decides |
| `PP2-09` | Delete `prototypes/`. Record the decisions in `params.toml` and `docs/decisions/` | summary | `spec/params.toml`, `docs/decisions/` | T |

## `PP3` — Rule specification

Each row is five tasks, the steps a to e of Part 5.7, as in `PP1`, and every one of them runs on the highest model (H). Rows are in the order of writing: step a of a file starts once the files in its "Files read" column are accepted. Files with the same needs are written by parallel sessions. The last column lists what the writing session must settle with the owner: the remaining part of a design gap (Part 1.2.1), an open question of `spec/questions.md`, or an entry of §21 that needs a decision or a provisional number.

| Tasks | File | GDD sections read | Files read | Report read | Gaps and §21 items answered |
|---|---|---|---|---|---|
| `PP3-01` a–e | `W1-terrain.md` | §3.1, §3.2, §3.4, §6.2, §8.5 | `F2`, `F3` | — | §21 level height |
| `PP3-02` a–e | `U1-units.md` | §5.5, §10.1–§10.3 | `F2`, `F3` | — | — |
| `PP3-03` a–e | `W2-water.md` | §7.1, §7.7 | `F1`, `W1` | `PP2-01` | §21 water rule, update interval |
| `PP3-04` a–e | `U2-movement.md` | §5.5, §10.5, §17.1 | `W1`, `U1` | `PP2-02` | `GD-03`: §21 whether large units take more than one cell; §21 hill speed factors |
| `PP3-05` a–e | `E1-resources.md` | §8.1 | `F2`, `W1` | — | `GD-09`: gathering rates; §21 wild sources, storage maxima |
| `PP3-06` a–e | `W3-channels.md` | §7.2–§7.5, §17.2 | `W2`, `U2` | — | — |
| `PP3-07` a–e | `U4-combat.md` | §10.2, §10.3 | `U1`, `U2` | — | `GD-04`: `Q-GEN-018`; §21 \(t_{\mathrm{hit}}\) and soldier damage; §21 fight results with hits (with `PP3-50`) |
| `PP3-08` a–e | `U3-workers-unit-behaviour.md` | §6.2, §8.1, §9.1, §9.4, §10.11, Part 0 decision 6; §6.3, §10.5 | `U2`, `U4`, `E1` | — | §21 worker damage, idle time after construction  |
| `PP3-09` a–e | `S1-buildings.md` | §3.3, §3.4, §16 | `W1`, `U3`, `E1` | — | `GD-06`: cost, construction time and footprint of each building type |
| `PP3-10` a–e | `X1-digging-tunnels.md` | §6.2, §6.1, §17.3 | `W1`, `U2`, `U3`, `E1` | — | §21 digging and mining times, size of a load, shoring timber |
| `PP3-11` a–e | `W4-soil.md` | §6.3, §6.4 | `W1`, `S1` | `PP2-01` | §21 pile slope; soil slides per tick (`PP2-01`)  |
| `PP3-12` a–e | `S2-towers.md` | §4, §10.4 | `F1`, `U4`, `S1` | — | §21 tower cost constants |
| `PP3-13` a–e | `E2-farming.md` | §8.2, §8.3 | `S1`, `E1` | — | `GD-08`: §21 \(Y_{\max}\), permaculture timber |
| `PP3-14` a–e | `E3-forestry.md` | §8.4 | `F1`, `S1`, `E1` | — | §21 \(B_{\max}\) |
| `PP3-15` a–e | `E5-market.md` | §8.8, §7.3, §17 | `F1`, `S1`, `E1`, `U2`, `U4`, `W3` | — | `GD-22`: `Q-GEN-022`; §21 price rate, trade carrier values   |
| `PP3-16` a–e | `S3-walls.md` | §5.1–§5.4 | `U2`, `S2` | — | `GD-20`: the cells of a segment at an angle; §21 \(\beta\) |
| `PP3-17` a–e | `S4-structure-damage.md` | §5.7, §6.3 | `W4`, `U4`, `S1`, `S3` | — | `Q-GEN-020`, `Q-GEN-021`; §21 structure hit points and damage factors  |
| `PP3-18` a–e | `S5-zone-victory.md` | §5.8, §15.7 | `S1`, `S3` | — | `GD-16`: the reading of the breached ring; `GD-17`: `Q-GEN-019`; §21 city center and time tower costs, countdown |
| `PP3-19` a–e | `W5-flooding-sluices-pumps.md` | §7.6, §7.8, §7.9 | `W2`, `W3`, `U1`, `S1`, `S4`, `X1` | — | §21 pump flow rate, sluice hit points |
| `PP3-20` a–e | `W6-structural-support.md` | §5.3, §5.4, §6.5 | `W1`, `S1`, `S4`, `X1` | `PP2-06` | §21 support ring, roof thickness, sinking damage, limits between structural states  |
| `PP3-21` a–e | `W7-map-generation.md` | §3.2, §7.1, §8.1, §9.2, §15.5, §21 | `F3`, `W1`, `W2`, `S5`, `E1`, `E3` | `PP2-01`, `PP2-03`, `PP2-04` | §21 largest map; population per player (`PP2-02`) |
| `PP3-22` a–e | `U5-sight-fog.md` | §4.3, §5.1, §10.6, §18.5 | `W1`, `U1`, `U3`, `S2`, `S3`, `S5` | — | — |
| `PP3-23` a–e | `E4-mining-recycling.md` | §8.5, §8.6, §8.7 | `S1`, `S4`, `X1`, `E1` | — | §21 surface deposit size |
| `PP3-24` a–e | `E6-population.md` | §4.4, §9.1–§9.3, §12.1 | `U1`, `U3`, `S2`, `S5` | — | —  |
| `PP3-25` a–e | `T1-crystals-rewind.md` | §8.1, §15.1, §15.3, §15.5, §15.7, §15.2, §15.4, §15.6 | `F2`, `S5`, `E1` | — | §21 rewind allowance, crystal cost of a time tower |
| `PP3-26` a–e | `S6-gates-attack-alert.md` | §5.5, §5.6, §5.7, §18.8 | `U4`, `U5`, `S3` | — | — |
| `PP3-27` a–e | `X2-spoil-underground-buildings.md` | §6.3, §6.4, §6.6 | `W4`, `W5`, `S1`, `S3`, `X1` | — | — |
| `PP3-28` a–e | `P1-production-combining.md` | §5.8, §11.1, §11.2 | `U1`, `S1`, `E1`, `E6` | — | §21 food cost and production times, cost of merging |
| `PP3-29` a–e | `T2-time-worms.md` | §15.8 | `U2`, `T1` | — | §21 number and speed of time worms |
| `PP3-30` a–e | `U7-siege-brutes.md` | §5.6, §5.7 | `U4`, `S3`, `S4`, `P1` | — | §21 extra timber of a ladder |
| `PP3-31` a–e | `U8-mutants-healing.md` | §10.10, §10.9 | `U1`, `U4`, `S1`, `S4`, `S5`, `P1`, `T1` | — | §21 mutant values, hospital capacity |
| `PP3-32` a–e | `P2-research.md` | §11.3 | `S1`, `S5`, `E1`, `P1` | — | `GD-07`: cost and duration of every research item; §21 further research items; §21 glider drop as a research item |
| `PP3-33` a–e | `G1-gliders-anti-air.md` | §13, §14, §5.8 Start | `U4`, `U5`, `S2`, `S3`, `S5`, `S6`, `E1`, `E4` | — | §21 starting altitude, glider speed, glider building time, heading after a hit   |
| `PP3-34` a–e | `U6-intelligence-field-merging.md` | §10.7, §10.8 | `U1`, `U5`, `P1`, `P2` | — | — |
| `PP3-35` a–e | `Y1-spies-detection.md` | §12.1, §12.2 | `U3`, `U4`, `U5`, `S5`, `E6`, `P2` | — | §21 time a spy seen acting stays shown, spy damage taken |
| `PP3-36` a–e | `Y2-crystal-powers-explosives.md` | §12.2, §12.4 | `W4`, `W6`, `S4`, `Y1`, `T1` | — | §21 trigger range of a proximity mine |
| `PP3-37` a–e | `Y4-sabotage-field-medic.md` | §7.8, §12.2, §10.9, §12.6 | `W5`, `U8`, `E5`, `Y1` | — | — |
| `PP3-38` a–e | `Y3-conversion.md` | §5.8, §12.3, §12.5 | `U1`, `P1`, `P2`, `Y1`, `Y2` | — | §21 conversion times |

**Reviews across files (H).**

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `PP3-39` | Second review of file `W1` against the GDD, by a session that reads neither the first review nor its report, before step d of `W1` | `W1`; its GDD sections | review report | R |
| `PP3-40` | Second review of file `U1`, as `PP3-39` | `U1`; its GDD sections | review report | R |
| `PP3-41` | Second review of file `E1`, as `PP3-39` | `E1`; its GDD sections | review report | R |
| `PP3-42` | Second review of file `S1`, as `PP3-39` | `S1`; its GDD sections | review report | R |
| `PP3-43` | Search the world files for a sequence of legal actions that wins without an answer or prevents a match from ending (`RD-07`) | `W1`–`W7` | report; questions for the owner | R, O |
| `PP3-44` | The same search in the unit files | `U1`–`U8` | report | R, O |
| `PP3-45` | The same search in the structure and excavation files | `S1`–`S6`, `X1`, `X2` | report | R, O |
| `PP3-46` | The same search in the economy and production files | `E1`–`E6`, `P1`, `P2` | report | R, O |
| `PP3-47` | The same search in the spy files | `Y1`–`Y4` | report | R, O |
| `PP3-48` | The same search in the glider and time files | `G1`, `T1`, `T2` | report | R, O |
| `PP3-49` | Check that every number in a rule file has its entry in `params.toml` with a status, that every row of §23 is cited by a rule, and that every term of the game in a rule file has its glossary entry and is the chosen word | all rule files | `spec/params.toml`, `spec/glossary.md` | T, R |
| `PP3-50` | Fight tables with hits. A tool computes every fight result that the GDD states (§5.7, §10.3, §10.7, §10.8, §10.10, `docs/matchups.html`) from the rules of file `U4` and the parameter file, and lists each result that differs from the present tables (`RD-11`). The owner sees the list in a form and decides. The tables of the GDD and `docs/matchups.html` are then replaced by the change procedure. The main model writes the rules and the GDD tables; the tool's code may be given to a subagent | `U1`, `U4`; §10 | `tools/fights/`, `docs/measurements/PP3-50.md`, then `GDD.md`, `docs/matchups.html` | T, R, O |

## `PP4` — Specification of presentation, network and surrounding features, and acceptance

| Tasks | File | GDD sections read | Files read | Report read | Gaps and §21 items answered |
|---|---|---|---|---|---|
| `PP4-01` a–e | `V7-menus-setup-screen.md` | §5.8, §18.5 | `F3`, `N1` | — | `GW-01` (setup screen) |
| `PP4-02` a–e | `A6-statistics-crash-reports.md` | not in the GDD | `N1` | — | `GW-10`, `GO-06`, `GO-08` |
| `PP4-03` a–e | `V2-terrain-water-drawing.md` | §3.2, §18.4, §18.6 | `W1`, `N1` | `PP2-04` | — |
| `PP4-04` a–e | `V3-units-buildings-look.md` | §18.2, §18.3 | `U1`, `S1`, `N1` | `PP2-07` | `GP-02`–`GP-04` |
| `PP4-05` a–e | `N2-player-views.md` | §10.6, §19.6 | `U5`, `N1` | `PP2-05` | — |
| `PP4-06` a–e | `V1-camera-views.md` | §18.5, §18.9 | `U5`, `N1`, `V2` | `PP2-04`, `PP2-06` | — |
| `PP4-07` a–e | `N3-network-online-services.md` | §19.6, §21 | `N1`, `N2` | — | `GO-01`–`GO-05`, `GO-07`; §21 network library and services |
| `PP4-08` a–e | `V4-effects-sound.md` | §18.7, §18.8 | `S6`, `N1`, `V2`, `V3` | — | `GP-05`, `GP-07`, `GP-08` |
| `PP4-09` a–e | `V5-orders-drawing-tools.md` | §18.5, §18.10, §6.3, §18.9 | `U2`, `U4`, `S3`, `X1`, `X2`, `V1` | `PP2-06` | —  |
| `PP4-10` a–e | `A2-computer-players-balance-matches.md` | not in the GDD, §19.7, §20 Phase 12 | `F3`, `N1`, `N2` | — | `GW-03` |
| `PP4-11` a–e | `V6-panels.md` | §2.4, §5.6, §8.8, §10.7, §10.8, §11.3, §15.4 | `V5` | — | `GW-02`  |
| `PP4-12` a–e | `A3-saving-recordings-spectators.md` | not in the GDD; §19.5 supplies snapshots and the command log, §19.4 | `F2`, `N1`, `N2`, `V6` | — | `GW-05`, `GW-06` |
| `PP4-13` a–e | `A4-tutorial.md` | not in the GDD | `V6`, `A2` | — | `GW-07` |
| `PP4-14` a–e | `A5-accessibility-localization.md` | §18.2, §18.5, not in the GDD | `V3`, `V6`, `V7` | — | `GW-08`, `GW-09` |

**Review of the whole and acceptance (H).** `PP4-15` to `PP4-20` and `PP4-26` to `PP4-31` run in parallel. `PP4-21` corrects what they found.

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `PP4-15` | Contradiction review: world, excavation and structure files against each other | `W*`, `X*`, `S*`, `spec/index.md` | report | R |
| `PP4-16` | Contradiction review: unit, production and economy files against each other and against the first group | `U*`, `P*`, `E*` | report | R |
| `PP4-17` | Contradiction review: spy, glider and time files against all rule files | `Y*`, `G1`, `T*` | report | R |
| `PP4-18` | Reversible-state review: every piece of state in any file is listed as reversible state or as ledger (§15.2, §15.3, §15.6) | all rule files | report | R |
| `PP4-19` | Contradiction review: presentation, network and surrounding files against the rule files | `N*`, `V*`, `A*` | report | R |
| `PP4-20` | Coverage review: every rule sentence of §3 to §18 has a rule with an identifier | `GDD.md`, `spec/index.md` | report | R |
| `PP4-21` | Corrections from the twelve reviews (up to 8 tasks), each followed by a closing review of the changed sections | the twelve reports | the files concerned | R, O |
| `PP4-22` | Test list: one planned test for every number the GDD states as a result of its rules (§19.7) | `GDD.md`, all rule files | `spec/tests.md` | R |
| `PP4-23` | Exact content of the first playable version as a list of rule identifiers | Part 6, `spec/index.md` | `spec/first-playable.md` | R, O |
| `PP4-24` | Rewrite the task lists of Part 4 from `PP5` on from the accepted specification | all files | Part 4, `STATUS.md` | R, O |
| `PP4-25` | Acceptance of the whole specification by the owner | all files; the reports | entry in `docs/decisions/` | O |
| `PP4-26` | Walk-through 1 (Part 5.11): the first 10 minutes of a 2-player match, from the glider's entry to the first tower. At every step the session cites the rule that decides what happens next. A step without a rule, or with two rules that disagree, is a difference | all rule files, `spec/index.md` | report | R |
| `PP4-27` | Walk-through 2: a tunnel dug under a wall, the tower above it undermined and sunk, the defender flooding the tunnel through a sluice | as `PP4-26` | report | R |
| `PP4-28` | Walk-through 3: a siege with brutes in ladder mode and breach mode against a gate, a wall and tower fire, with repair from rubble | as `PP4-26` | report | R |
| `PP4-29` | Walk-through 4: economy from wild sources to farms, forest, mine, research and a trade deal whose carrier is destroyed | as `PP4-26` | report | R |
| `PP4-30` | Walk-through 5: a spy that works under disguise, is seen acting, converts a building and places a charge; a glider attack on a tower that turns the glider | as `PP4-26` | report | R |
| `PP4-31` | Walk-through 6: a match of 4 players in 2 teams with a lost time tower, the countdown, an elimination, two rewinds requested in one tick, a mutant, and time worms | as `PP4-26` | report | R |

## `PP5` — First playable version built

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `PP5-01` | Terrain: cells, 15 levels, materials, deposits, surface properties; the text format of hand-made maps | `W1` | `sim/terrain` | T, R |
| `PP5-02` | Match setup for 2 players; entry points; the first city center at no cost | `F3`, `S5` | `sim/setup` | T, R |
| `PP5-03` | Soldier units: composition, hit points, attacks, stacked resistance, range, height; all 83 units generated from the rules | `U1` | `sim/unit` | T, R |
| `PP5-04` | Movement: speeds, slopes, falls, space a unit occupies | `U2` | `sim/movement` | T, R |
| `PP5-05` | Pathfinding on changing terrain, with the passing rule for openings and one-unit-wide passages; speed test from `PP2-02` | `U2` | `sim/path` | T, R |
| `PP5-06` | Resources, storage maxima, drop-off rule, wild sources | `E1` | `sim/resources` | T, R |
| `PP5-07` | Workers: kinds of work, carrying, drop-off | `U3` | `sim/worker` | T, R |
| `PP5-08` | Combat: hits, attack rounds, damage, death; the fight tables of `PP3-50` as a test | `U4` | `sim/combat` | T, R |
| `PP5-09` | Unit behaviour: worker priorities, the switch order, repeated work, idle time; soldiers' choice of target, chasing, hold position, attack-move | `U3` | `sim/behaviour` | T, R |
| `PP5-10` | Buildings: placement, flat-ground rule, cost, construction by workers | `S1` | `sim/building` | T, R |
| `PP5-11` | Digging and mining: times, one load per trip, shoring | `X1` | `sim/dig` | T, R |
| `PP5-12` | Tunnels: width, height, mouths, movement underground | `X1` | `sim/tunnel` | T, R |
| `PP5-13` | The pile rule on every soil surface, soil slides, burial | `W4` | `sim/soil` | T, R |
| `PP5-14` | Towers: cost curve, raising, firing, housing | `S2` | `sim/tower` | T, R |
| `PP5-15` | Walls: nodes and segments, height, raising, underground extension, movement on top | `S3` | `sim/wall` | T, R |
| `PP5-16` | Structure hit points, damage, breaches, rubble, repair | `S4` | `sim/damage` | T, R |
| `PP5-17` | City center, time tower, zone of control, capture, elimination, victory | `S5` | `sim/zone` | T, R |
| `PP5-18` | Pile sites, carrying dug soil, fill, ramps onto walls | `X2` | `sim/spoil` | T, R |
| `PP5-19` | Undermining: support zone, roof, collapse, sinking towers; structural states | `W6` | `sim/support` | T, R |
| `PP5-20` | Sight: radius, blocking, the three map states on the surface and underground | `U5` | `sim/sight` | T, R |
| `PP5-21` | Stone and metal: deposits by depth, quarry, mine, smelting | `E4` | `sim/mining` | T, R |
| `PP5-22` | Population count and housing cap | `E6` | `sim/population` | T, R |
| `PP5-23` | Production: workers at city centers, barracks, food cost, times, queues | `P1` | `sim/production` | T, R |
| `PP5-24` | Combining center: units of 1 to 6 soldiers, siege brutes | `P1` | `sim/combine` | T, R |
| `PP5-25` | Under-attack state; gates: opening, closing, passing, ducking | `S6` | `sim/gate`, `sim/alert` | T, R |
| `PP5-26` | Siege brutes: structure damage, protection from tower fire, ladders, climbing; the numbers of §5.6 and §5.7 as tests | `U7` | `sim/brute` | T, R |
| `PP5-27` | Time crystals: sources, storage, spending ledger | `T1` | `sim/crystal` | T, R |
| `PP5-28` | Rewind: request, allowance, simultaneous requests; the tests of §19.7 | `T1` | `sim/rewind` | T, R |
| `PP5-29` | Scripted full match as a test: rewind test and determinism check across every system built so far (`RT-07`, `RT-08`) | `A1` | `crates/sim/tests/match` | T |
| `PP5-30` | Commands for every order of the first playable version; per-player view with fogged cells as last seen, sending changes only | `N1`, `N2` | `crates/protocol`, `crates/server` | T, R |
| `PP5-31` | Network transport and a direct connection between two computers by address; a lost connection ends the match cleanly | `N3` | `crates/server/net` | T, R |
| `PP5-32` | Camera, input, rebindable keys | `V1` | `godot/camera` | T, O |
| `PP5-33` | Terrain drawing from views, rebuilt as cubes change | `V2` | `godot/terrain` | O |
| `PP5-34` | Surface view, see-through ground, level views | `V1` | `godot/views` | O |
| `PP5-35` | Unit figures by the method chosen in `PP2-07`, torso symbols, player colours, sizes | `V3` | `godot/units` | O |
| `PP5-36` | Shapes of towers, walls, gates and buildings, generated from their parameters, with their states | `V3` | `godot/buildings` | O |
| `PP5-37` | Selection, unit orders, control groups | `V5` | `godot/orders` | T, O |
| `PP5-38` | Drawing tools for walls, tunnels, excavation and fill; pile-site warning | `V5` | `godot/draw` | O |
| `PP5-39` | Panels, part 1: resources, population, selection, production queue, minimap | `V6` | `godot/panels` | O |
| `PP5-40` | Panels, part 2: rewind request and allowance, alerts, notifications, messages | `V6` | `godot/panels` | O |
| `PP5-41` | Effects for damage, collapse and rewind; the attack alert sound | `V4` | `godot/effects`, `godot/audio` | O |
| `PP5-42` | Menu: match against the computer, host or join by address, key settings | `V7` | `godot/menu` | O |
| `PP5-43` | Scripted computer opponent: builds an economy, walls and an army, and attacks at set times | `A2` | `crates/server/computer` | T, R |
| `PP5-44` | Match statistics for the playtest: cubes dug, structures collapsed by undermining, rewinds requested and seconds of allowance used, time workers wait at a dig face, match length, how the match ended | `A6` | `crates/server/stats` | T |
| `PP5-45` | The hand-made 2-player map; automated mirror matches between two scripted opponents as a first balance check | `W1`, Part 6 | `maps/first.map` | T, O |
| `PP5-46` | Installable packages for the owner's and the testers' systems | `A1` | build workflow | O installs |
| `PP5-47` | Milestone audit; corrections from the owner's first matches (up to 6 tasks) | `STATUS.md` | audit report; corrections | R, O |
| `PP5-48` | The starting glider: flight in altitude segments, steering, landing, crash; the workers leave the glider (§5.8). Built after `PP5-17` | `G1` | `sim/flight` | T, R |
| `PP5-49` | Steering and view of the starting glider | `V5`, `V6` | `godot/orders`, `godot/panels` | O |

## `PP6` — First playable playtests and premise decision

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `PP6-01` | Playtest protocol: the questions of Part 6, the five state questions of `RD-02`, the unit test of `RD-08`, the forms | Part 6; Part 1.3 | `docs/playtests/PP6-protocol.md` | O |
| `PP6-02` | The owner plays at least 10 matches against the computer opponent (not a session) | protocol | statistics files | O |
| `PP6-03` | The owner recruits at least 2 testers and plays at least 10 online matches (not a session) | protocol; `Q-12` | statistics files, forms | O |
| `PP6-04` | Analysis: every question of Part 6 answered with numbers, every threshold compared | statistics, forms | `docs/playtests/PP6-report.md` | R, O |
| `PP6-05` | Premise decision by the owner: continue, or revise rules | report | entry in `docs/decisions/` | O |
| `PP6-06` | Rule changes from the decision, by the change procedure of Part 9 (up to 10 tasks) | decision; `spec/index.md` | `GDD.md` by the owner's wording, specification, code, tests | T, R, O |
| `PP6-07` | Recompute Part 8 from the measured speed; give a range for the release date; adjust the task lists of production | `STATUS.md` | Parts 4, 8 | O |

## `PR1` — Water

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `PR1-01` | Water volumes, sources and inflow, the flow rule chosen in `PP2`, pooling | `W2` | `sim/water` | T, R |
| `PR1-02` | Water in parallel jobs at the update interval; speed test on the largest map size (`RT-01`) | `W2` | `sim/water` | T |
| `PR1-03` | Surface water and earthworks: berms, effects on units, buildings and farms | `W2` | `sim/water` | T, R |
| `PR1-04` | Waterways: movement speed on water, drained cells, mud, drying | `W3` | `sim/channel` | T, R |
| `PR1-05` | Flooding of underground space; units in flooded cells; buildings that water covers | `W5` | `sim/flood` | T, R |
| `PR1-06` | Sluice gates and pumps | `W5` | `sim/sluice` | T, R |
| `PR1-07` | Underground buildings | `X2` | `sim/underground` | T, R |
| `PR1-08` | Commands and views for water | `N1`, `N2` | `crates/protocol` | T |
| `PR1-09` | Drawing of water, mud and surface states | `V2` | `godot/terrain` | O |
| `PR1-10` | Channel tool and sluice control | `V5`, `V6` | `godot/draw`, `godot/panels` | O |
| `PR1-11` | Unit behaviour: workers dig channels and operate sluices; units choose water routes | `U3` | `sim/behaviour` | T, R |
| `PR1-12` | Flooding effects and sounds | `V4` | `godot/effects` | O |
| `PR1-13` | Second hand-made map with a river and a lake | `W1` | `maps/` | O |
| `PR1-14` | Computer opponent builds channels and floods a tunnel (scenario test of `RD-04`) | `A2` | `crates/server/computer` | T |
| `PR1-15` | Milestone audit; scripted match with water as rewind and determinism test | `A1` | audit report | T, R |
| `PR1-16` | Playtest and report. The owner sends the Steam partner application (`GR-01`) | protocol | `docs/playtests/PR1-report.md` | O |

## `PR2` — Economy and research

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `PR2-01` | Farms, fertility, the three methods, granary; the numbers of §8.2 as tests | `E2` | `sim/farm` | T, R |
| `PR2-02` | Forest: wild forest, planting, growth curve | `E3` | `sim/forest` | T, R |
| `PR2-03` | Forest: cutting, slash and burn, lumber mill; the burning numbers of §8.4 as tests | `E3` | `sim/forest` | T, R |
| `PR2-04` | Recycling of ruins and rubble | `E4` | `sim/recycle` | T, R |
| `PR2-05` | Nonplayer market with moving prices | `E5` | `sim/market` | T, R |
| `PR2-06` | Trade offers and deals between players; trade carriers on land and on water; a destroyed carrier; a trade embargo | `E5` | `sim/market` | T, R |
| `PR2-07` | University, research tree, parallel slots, research as a condition for buildings | `P2` | `sim/research` | T, R |
| `PR2-08` | Commands and views for economy and research | `N1`, `N2` | `crates/protocol` | T |
| `PR2-09` | Unit behaviour: farm, forest and gathering work repeats; goods go to storage | `U3` | `sim/behaviour` | T, R |
| `PR2-10` | Research tree window (§11.3), market panel, farm and forest information | `V6` | `godot/panels` | O |
| `PR2-11` | Shapes and icons of the new buildings; burning effect | `V3`, `V4` | `godot/buildings`, `godot/effects` | O |
| `PR2-12` | Computer opponent farms, plants forest, researches and trades | `A2` | `crates/server/computer` | T |
| `PR2-13` | Milestone audit; scripted match as rewind and determinism test | `A1` | audit report | T, R |
| `PR2-14` | Playtest and report | protocol | `docs/playtests/PR2-report.md` | O |

## `PR3` — Military completion

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `PR3-01` | Intelligence count and counter recommendation | `U6` | `sim/intel` | T, R |
| `PR3-02` | Field merging and splitting; the ranked list of groupings; the forging times of §10.8 as tests | `U6` | `sim/merge` | T, R |
| `PR3-03` | Mutants: path, crystal need, strength, destruction, reverting | `U8` | `sim/mutant` | T, R |
| `PR3-04` | Healing in hospitals | `U8` | `sim/heal` | T, R |
| `PR3-05` | Commands and views | `N1`, `N2` | `crates/protocol` | T |
| `PR3-06` | Merge list (§10.8), intelligence display, hospital panel | `V6` | `godot/panels` | O |
| `PR3-07` | Unit behaviour: automatic merging (§10.8); wounded units | `U3` | `sim/behaviour` | T, R |
| `PR3-08` | Mutant figure; effects | `V3`, `V4` | `godot/units` | O |
| `PR3-09` | Computer opponent merges by intelligence and uses mutants | `A2` | `crates/server/computer` | T |
| `PR3-10` | Milestone audit; scripted match as rewind and determinism test | `A1` | audit report | T, R |
| `PR3-11` | Playtest and report | protocol | `docs/playtests/PR3-report.md` | O |

## `PR4` — Generated maps, 3 to 8 players

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `PR4-01` | Map generation: heights, materials, deposits by depth, total stone | `W7` | `sim/mapgen` | T, R |
| `PR4-02` | Map generation: water sources, wild sources, crystal outcroppings | `W7` | `sim/mapgen` | T, R |
| `PR4-03` | Map generation: start positions for 2 to 8 players and starting units; the tool that measures how equal the start areas are | `W7` | `sim/mapgen`, `tools/map-check` | T, R |
| `PR4-04` | Match setup, complete: 2 to 8 players, teams, match speeds, surrender, pauses, messages | `F3` | `sim/setup` | T, R |
| `PR4-05` | Elimination, the countdown, and an eliminated player's units and buildings with 3 to 8 players; victory as a team | `S5` | `sim/zone` | T, R |
| `PR4-06` | Setup screen with every option | `V7` | `godot/menu` | O |
| `PR4-07` | Eight views per tick within the threshold of `RT-06` | `N2` | `crates/server` | T |
| `PR4-08` | Computer opponent plays from any start position; a match of 8 computer players runs to a victory | `A2` | `crates/server/computer` | T |
| `PR4-09` | Minimap and colours for 8 players | `V6` | `godot/panels` | O |
| `PR4-10` | Milestone audit; scripted 8-player match as rewind and determinism test | `A1` | audit report | T, R |
| `PR4-11` | Playtest with 3 to 8 players (`RD-10`) and report | protocol | `docs/playtests/PR4-report.md` | O |

## `PR5` — Gliders

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `PR5-01` | Launchpad top; glider cost, building, storage, launch queue, weapon lockout, reuse, salvage | `G1` | `sim/glider` | T, R |
| `PR5-02` | Flight from launch towers: duration by tower height, the launch queue in flight; completion of the flight rules built in `PP5-48` | `G1` | `sim/flight` | T, R |
| `PR5-03` | Flight: wall clearance, crash, landing, relaunch, tower capture and retaking | `G1` | `sim/flight` | T, R |
| `PR5-04` | Anti-air fire: range toward the ground below the glider; a hit turns the glider | `G1` | `sim/antiair` | T, R |
| `PR5-05` | Commands and views | `N1`, `N2` | `crates/protocol` | T |
| `PR5-06` | Glider orders and panels: launch, steering, queue | `V5`, `V6` | `godot/orders`, `godot/panels` | O |
| `PR5-07` | Unit behaviour after landing; behaviour of tower crews | `U3` | `sim/behaviour` | T, R |
| `PR5-08` | Glider figures, effects, sounds | `V3`, `V4` | `godot/units` | O |
| `PR5-09` | Computer opponent lands a unit behind a wall (scenario test of `RD-04`) and defends with anti-air fire | `A2` | `crates/server/computer` | T |
| `PR5-10` | Milestone audit; scripted match as rewind and determinism test; the numbers of §13 as tests | `A1` | audit report | T, R |
| `PR5-11` | Playtest and report | protocol | `docs/playtests/PR5-report.md` | O |

## `PR6` — Spies

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `PR6-01` | Spies: recruiting, cost, cap of 3, hit points, combo spies, disguise | `Y1` | `sim/spy` | T, R |
| `PR6-02` | Spies: enemy-control switch, work under disguise, sight | `Y1` | `sim/spy` | T, R |
| `PR6-03` | Detection mode, automatic detection, a spy seen acting, spy against spy | `Y1` | `sim/detect` | T, R |
| `PR6-04` | Crystal link; cloaking, phasing, stasis bombs | `Y2` | `sim/spy_powers` | T, R |
| `PR6-05` | Explosive charges and blasts, with soil and structural support | `Y2` | `sim/charge` | T, R |
| `PR6-06` | Unit conversion; neutral units of an eliminated player | `Y3` | `sim/convert` | T, R |
| `PR6-07` | Building conversion and research capture | `Y3` | `sim/convert` | T, R |
| `PR6-08` | Sabotage, black market, spy operation of sluices | `Y4` | `sim/sabotage` | T, R |
| `PR6-09` | Spy as field medic | `Y4` | `sim/medic` | T, R |
| `PR6-10` | Commands and views; a test that the view of an enemy never contains what a disguise hides | `N1`, `N2` | `crates/protocol` | T, R |
| `PR6-11` | Spy orders and panels; inspection route (§12.2) | `V5`, `V6` | `godot/orders`, `godot/panels` | O |
| `PR6-12` | Unit behaviour: detection by units; the inspection route | `U3` | `sim/behaviour` | T, R |
| `PR6-13` | Spy figures, effects, sounds | `V3`, `V4` | `godot/units` | O |
| `PR6-14` | Computer opponent converts a building (scenario test of `RD-04`) and defends against spies | `A2` | `crates/server/computer` | T |
| `PR6-15` | Search in scripted matches for spy sequences without an answer (`RD-07`) | `Y1`–`Y4` | report | R, O |
| `PR6-16` | Milestone audit; scripted match as rewind and determinism test | `A1` | audit report | T, R |
| `PR6-17` | Playtest and report | protocol | `docs/playtests/PR6-report.md` | O |

## `PR7` — Time completion

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `PR7-01` | Time worms and portals | `T2` | `sim/worm` | T, R |
| `PR7-02` | Rewind audit: the state of every system, as the files list it, compared with the code; missing cases corrected (`RT-08`) | all rule files | audit report; corrections | T, R |
| `PR7-03` | Scripted 3-hour match with every system: memory, snapshot size, rewind time (`RT-03`) | `F2` | `docs/measurements/PR7-03.md` | T |
| `PR7-04` | Rewind panels for 2 to 8 players: request, allowance, requests of several players | `V6` | `godot/panels` | O |
| `PR7-05` | Effects and sounds for rewind and worms | `V4` | `godot/effects` | O |
| `PR7-06` | Computer opponent requests and counters rewinds; scenario test: it reverses a lost fight (`RD-04`) | `A2` | `crates/server/computer` | T |
| `PR7-07` | Milestone audit | `STATUS.md` | audit report | R |
| `PR7-08` | Playtest with the rewind counts of `RD-06`, and report | protocol | `docs/playtests/PR7-report.md` | O |

## `PR8` — Online play

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `PR8-01` | Connection loss, waiting, reconnection | `N3` | `crates/server/net` | T, R |
| `PR8-02` | Player identity and lobby through the chosen service | `N3` | `crates/server/online`, `godot/menu` | T, O |
| `PR8-03` | Finding opponents, invitations, relayed connections | `N3` | `crates/server/online` | T, O |
| `PR8-04` | Package of `crates/server` for rented machines, or the checks for a match hosted inside one player's game, as `Q-06` decides | `N3` | build workflow | T |
| `PR8-05` | Saving and resuming a match | `A3` | `crates/server/save` | T, R |
| `PR8-06` | Returning to a running match; a computer player holds the position meanwhile | `A3` | `crates/server` | T, R |
| `PR8-07` | Version check at connection (`GO-05`) | `N3` | `crates/protocol` | T |
| `PR8-08` | Lobby and invitation screens | `V7` | `godot/menu` | O |
| `PR8-09` | Review of the threat list (`GO-07`); a test that scans a view stream for data the player may not see | `N3` | report; test | T, R |
| `PR8-10` | Milestone audit | `STATUS.md` | audit report | R |
| `PR8-11` | Online playtest with recruited testers; thresholds of `RT-10`; report | protocol | `docs/playtests/PR8-report.md` | O |

## `PR9` — Art and sound, first complete pass

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `PR9-01` | List of every object and event against the figures, shapes, effects and sounds that exist | `V3`, `V4` | `docs/art-list.md` | R, O |
| `PR9-02` | Figures of workers and soldiers by the chosen method | `V3` | `godot/units`, `assets/` | O |
| `PR9-03` | The 83 torso symbols and six sizes, checked in a match picture (`RD-08`) | `V3` | `godot/units` | O |
| `PR9-04` | Figures of brutes, mutants, spies and gliders | `V3` | `godot/units` | O |
| `PR9-05` | The movements listed under `GP-03` | `V3` | `godot/units` | O |
| `PR9-06` | Shapes of all building types with their structural states | `V3` | `godot/buildings` | O |
| `PR9-07` | Terrain, water and lighting | `V2` | `godot/terrain` | O |
| `PR9-08` | Effects | `V4` | `godot/effects` | O |
| `PR9-09` | Icons and the look of the panels | `V6` | `godot/panels` | O |
| `PR9-10` | Sound list and first set; the sound test of `RP-02` | `V4` | `godot/audio`, `assets/` | O |
| `PR9-11` | Music, if `Q-08` says so | `V4` | `assets/` | O |
| `PR9-12` | Source record complete (`GP-10`); licence check | `assets/SOURCES.md` | report | T, R |
| `PR9-13` | Frame rate after the art pass (`RT-05`) | `V2` | `docs/measurements/PR9-13.md` | T, O |
| `PR9-14` | The owner's acceptance of each list entry; milestone audit | `docs/art-list.md` | audit report | O |

## `AL1` — Computer players of every difficulty level

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `AL1-01` | Structure of the computer player: goals, plans, one part per system; definition of the difficulty levels | `A2` | `crates/server/computer` | T, R |
| `AL1-02` | Economy and build order | `A2` | as above | T |
| `AL1-03` | Fortification: walls, towers, gates | `A2` | as above | T |
| `AL1-04` | Army: unit composition by intelligence; attack and defence | `A2` | as above | T |
| `AL1-05` | Excavation: tunnels and undermining; scenario test: it collapses a tower | `A2` | as above | T |
| `AL1-06` | Water; scenario test: it floods a tunnel | `A2` | as above | T |
| `AL1-07` | Gliders; scenario test: it lands a unit behind a wall | `A2` | as above | T |
| `AL1-08` | Spies; scenario test: it converts a building | `A2` | as above | T |
| `AL1-09` | Time; scenario test: it reverses a lost fight by rewind | `A2` | as above | T |
| `AL1-10` | Difficulty levels: what each level leaves out or delays | `A2` | as above | T, O |
| `AL1-11` | Taking over the position of a disconnected player | `A2`, `A3` | as above | T |
| `AL1-12` | Processor time of 7 computer players within the tick budget | `A2` | measurement report | T |
| `AL1-13` | Milestone audit; the owner plays each level | `STATUS.md` | audit report | R, O |

## `AL2` — Balance by automated matches

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `AL2-01` | Tool that runs batches of matches faster than real time and writes a result table | `A2` | `tools/balance` | T |
| `AL2-02` | One computer player profile for each of the ten strategies of §2.3 | `A2`; §2.3 | `crates/server/computer/profiles` | T, R |
| `AL2-03` | Search over ranges of values in `params.toml` | `A2` | `tools/balance` | T |
| `AL2-04` | Balance round: costs and rates of the economy, towers, walls, city centers | reports | `spec/params.toml`, report | T, O |
| `AL2-05` | Balance round: combat, structures, brutes, mutants | reports | as above | T, O |
| `AL2-06` | Balance round: digging, soil, water | reports | as above | T, O |
| `AL2-07` | Balance round: spies, gliders, time | reports | as above | T, O |
| `AL2-08` | Balance round: market, hospital, match speeds | reports | as above | T, O |
| `AL2-09` | Search for matches that do not end (`RD-07`) | result tables | report | T, R |
| `AL2-10` | Final balance report; status of the 36 playtesting values | all reports | `docs/measurements/AL2-balance.md` | O |

## `AL3` — Performance at the largest scale

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `AL3-01` | Scripted 3-hour match of 8 players on the largest map; report of where time and memory go | — | `docs/measurements/AL3-01.md` | T |
| `AL3-02` | Optimisation tasks from the report (up to 4): water, pathfinding, sight, views | report | the modules concerned | T |
| `AL3-03` | Frame rate with the armies of 8 players; drawing optimisation | `V2`, `V3` | `godot/` | T, O |
| `AL3-04` | Memory and snapshot size at the largest scale | `F2` | `sim/snapshot` | T |
| `AL3-05` | Report against every threshold of `RT-01` to `RT-06` | measurements | `docs/measurements/AL3-report.md` | O |

## `AL4` — Tutorial, recordings, end screen

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `AL4-01` | Lesson list of the tutorial | `A4` | `docs/tutorial-lessons.md` | R, O |
| `AL4-02` | Lessons: digging and building | `A4` | `godot/tutorial` | O |
| `AL4-03` | Lessons: economy and research | `A4` | as above | O |
| `AL4-04` | Lessons: army, siege, undermining | `A4` | as above | O |
| `AL4-05` | Lessons: water, spies, gliders, time | `A4` | as above | O |
| `AL4-06` | Recording file and viewer | `A3` | `crates/server/replay`, `godot/replay` | T, O |
| `AL4-07` | Watching a running match; what a spectator may see | `A3` | as above | T, O |
| `AL4-08` | End screen with match statistics | `A6` | `godot/panels` | O |
| `AL4-09` | Test with a person who has never played; report | protocol | `docs/playtests/AL4-report.md` | O |

## `AL5` — Art and sound, final pass

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `AL5-01` | Final figures and movements | `V3` | `godot/units`, `assets/` | O |
| `AL5-02` | Final buildings and terrain | `V2`, `V3` | `godot/` | O |
| `AL5-03` | Final effects and icons | `V4`, `V6` | `godot/` | O |
| `AL5-04` | Final look of panels and menus | `V6`, `V7` | `godot/` | O |
| `AL5-05` | Final sounds | `V4` | `assets/` | O |
| `AL5-06` | Music, if `Q-08` says so | `V4` | `assets/` | O |
| `AL5-07` | Trailer scenes from recordings | `A3` | `assets/store` | O |
| `AL5-08` | Store pictures | — | `assets/store` | O |
| `AL5-09` | The owner's acceptance of each list entry | `docs/art-list.md` | entry in `docs/decisions/` | O |

## `AL6` — Store page and legal preparation

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `AL6-01` | Result of the trademark search; the owner's decision on the name (`Q-10`) | `RB-01` | entry in `docs/decisions/` | O |
| `AL6-02` | Store page text and pictures; submission for review | `GR-02` | `docs/store/` | O |
| `AL6-03` | Price; wishlist threshold of `RB-02` | — | entry in `docs/decisions/` | O |
| `AL6-04` | Drafts of the licence terms and the privacy notice | `GR-05` | `docs/legal/` | O |
| `AL6-05` | Generator of the third-party licence list; automated licence check of all Rust libraries | `A1` | `tools/licences`, build workflow | T |
| `AL6-06` | Steam application: build upload script; passwords stay outside the repository (`GJ-08`) | `A1` | `tools/upload` | T, O |

## `BE1` — Matches between recruited testers

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `BE1-01` | Builds for testers through Steam keys; a defect form that attaches the match recording | `A3` | `docs/testing.md` | O |
| `BE1-02` | Defect classes and the defect list | Part 9 | `docs/defects.md` | O |
| `BE1-03` | Corrections from tester reports (up to 12 tasks) | `docs/defects.md` | the modules concerned | T, R |
| `BE1-04` | Balance report from matches between humans; changes | statistics | `spec/params.toml`, report | T, O |
| `BE1-05` | Check of the thresholds of `RD-02`, `RD-03`, `RD-06`; report | statistics, forms | `docs/playtests/BE1-report.md` | O |

## `BE2` — Accessibility and localization

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `BE2-01` | All text in translation files; the build fails on text written into scenes or code | `A5` | `godot/text`, build workflow | T |
| `BE2-02` | Translations into the languages of `Q-14`; each reviewed by a speaker the owner finds | `A5` | `godot/text` | O |
| `BE2-03` | Fonts and layout for each language | `A5` | `godot/` | O |
| `BE2-04` | Accessibility options: text size, colour settings, sound alternatives, input alternatives | `A5` | `godot/settings` | T, O |
| `BE2-05` | Screen reader support for the menus [S12], to the extent file `A5` states | `A5` | `godot/menu` | O |
| `BE2-06` | Check of every language and option | `A5` | report | R, O |

## `BE3` — Demo (only if `Q-07` says so)

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `BE3-01` | Content limits of the demo; the demo build | `Q-07` | build workflow | T, O |
| `BE3-02` | Demo page on the store; submission for review | — | `docs/store/` | O |
| `BE3-03` | Registration for the chosen event | [S24] | entry in `docs/decisions/` | O |

## `BE4` — Release candidate

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `BE4-01` | Signing; notarization for macOS if `Q-11` says so (`GR-08`) | `A1` | build workflow | T, O |
| `BE4-02` | Crash reports with the player's consent, including the command log (`GO-06`) | `A6` | `crates/server`, `godot/` | T |
| `BE4-03` | Answers to the store's content survey from the records: age rating, AI use (`GR-06`, `GR-07`) | `assets/SOURCES.md` | `docs/store/` | O |
| `BE4-04` | Release checklist; the way back to the previous build | — | `docs/release.md` | R, O |
| `BE4-05` | Full run on the release build: all tests, determinism check, scripted matches | `A1` | report | T |
| `BE4-06` | Submission of the build for review; corrections of what the review finds | — | — | O |
| `BE4-07` | The owner installs from Steam on each supported system and plays one online match | — | entry in `docs/decisions/` | O |

## `RL1` — Version 1.0 on sale

| Task | Work | Reads | Writes | Check |
|---|---|---|---|---|
| `RL1-01` | Release day: every step of the checklist is performed | `docs/release.md` | — | O |
| `RL1-02` | First week: crash reports read daily; corrections (up to 8 tasks) | crash reports | the modules concerned | T, R |
| `RL1-03` | Review after 4 weeks: defects, balance, income; plan of the first 3 months of support | statistics | `docs/decisions/` | O |

## `PS1`–`PS5` — Post-release support

Support has no fixed task list. Each patch is a set of correction tasks from `docs/defects.md`, each with the checks T and R, and ends with the full run of task `BE4-05` on the patch build. Each balance change and each addition passes through the change procedure of Part 9. `PS4` is one task for a developer with a console licence: the two checks of §19.8.

---

# PART 5. THE SPECIFICATION: EVERY RULE STATED ONCE, WITH A FIXED IDENTIFIER

The specification states every rule of the game precisely enough that one session can program it, a second session can check it, and a test can prove it. The GDD stays the source of design decisions: it says what the game does and why. The specification is derived from the GDD and never decides a design question itself.

**The measure of quality.** A specification file is good enough when three statements hold. Two sessions that program the file without contact produce programs that compute the same state at every tick. Every sentence of the GDD sections the file covers is found in the file as a rule, or is recorded as a sentence that states no rule. No rule of the file needs the GDD, the writer's conversation or a guess to be understood. Sections 5.2 to 5.12 exist to make these three statements true and to show the owner that they are true. The owner asked for this on 2026-12-09 (Part 0, decision 16). Every task of this part runs on the highest model (Part 0, decision 15).

## 5.1 Files live under `spec/`, one directory for the whole specification

```
spec/
  README.md        how to read and write specification files; the template; the procedure of 5.7
  glossary.md      every term, defined once
  params.toml      every number, defined once; the code reads this file
  index.md         generated: rule identifier -> specification section, tests, source files
  questions.md     open questions for the owner, grouped by file
  changes.md       every change to an accepted rule, with date and decision
  tests.md         the planned test for every number the GDD states as a result
  first-playable.md  the rule identifiers the first playable version contains
  calc/            one script per rule file; it computes the expected numbers of the file's tests from params.toml
  F1-numbers-time-jobs.md … A6-statistics-crash-reports.md    the 57 files of section 5.5
```

The rest of the repository: `crates/` and `godot/` as §19.3 fixes them; `assets/` for art and sound with `SOURCES.md`; `maps/`; `tools/`; `docs/tasks/`, `docs/decisions/`, `docs/measurements/`, `docs/playtests/`; `GDD.md`, `PLAN.md`, `CLAUDE.md` and `STATUS.md` at the root.

## 5.2 Every file has the same twelve sections

`spec/README.md` holds the template. Until task `PP1-18` is done, the template has the ten sections of 2026-12-07; `PP1-18` adds sections 3 and 11 of this list and renumbers the others. No rule file exists before `PP1-18`.

1. **Header.** Systems covered, GDD sections, files it needs, status (draft, reviewed, accepted), version.
2. **Function.** What the system does for the player, in a few sentences.
3. **Coverage of the GDD.** One row for every sentence of the GDD sections in the header, in the order of the GDD: the first words of the sentence, and either the identifiers of the rules that state it, or one of three marks with a reason. "Explanation": the sentence gives a reason, an example or a consequence that follows from rules already listed. "Other file": the sentence is a rule of another file, which the row cites. "Question": the sentence is unclear or contradicts another, and the row cites the question. A sentence without a row is a defect of the file. This table is how a reader checks that nothing of the GDD was left out.
4. **State.** Every value the system stores: name, type, unit, range, starting value, and whether it is reversible state or ledger (§15.2, §15.3). A value missing from this list may not exist in code. That is how risk `RT-08` is prevented in the specification text.
5. **Rules.** Each rule has an identifier (5.3), a statement in the form of 5.8, and the GDD section or owner decision it comes from.
6. **Parameters.** The identifiers of the numbers the rules use (5.4). Rule text cites the identifier and never repeats the number.
7. **Commands and events.** What a player can order and what the system reports to other systems and to the view. Each command states who may give it, its arguments with their ranges, and the rule that rejects an invalid one.
8. **Interactions.** The rule identifiers of other files that this file reads or changes, and for each the state value concerned. The other file lists the same interaction from its side.
9. **Tests.** For each rule, at least one case with starting state, action and expected result in numbers. For each limit a rule states, three cases: at the limit, one step below it and one step above it. Every number the GDD states as a result of the rule appears here (§19.7). Each expected number carries its source: "GDD" with the section that states it, or "computed" with the name of the script in `spec/calc/` that produces it from the parameter file.
10. **Questions for the owner.** Each question states what the GDD says, the options with their practical effects, and a recommendation. The file cannot be accepted while a question is open.
11. **Choices of the specification.** Every detail that a rule fixes and the GDD does not state, such as the order of two events in one tick, the direction of a rounding, or which of two equal candidates is taken first. Each row states the choice, the rule that holds it, and why a player cannot see or use the difference. A choice that a player can see or use is not allowed here: it is a game rule and goes to section 10 as a question.
12. **Change history.**

## 5.3 Rule identifiers stay the same when rules move

A rule identifier is the system identifier, a dot and a number: `W-WATER.014`. Four rules keep it stable.

1. The number is assigned once, in order of creation, and is never reused or renumbered.
2. The identifier contains no file name and no section number. A rule that moves to another section or file keeps its identifier. Only the index changes.
3. A withdrawn rule keeps its identifier with the status "withdrawn" and the decision that withdrew it. A rule split in two keeps its identifier for the first part and takes a new number for the second.
4. Every test and every source function that implements a rule carries the identifier in a comment of fixed form. `tools/spec-index` reads specification, tests and source, and writes `spec/index.md`: for each rule, where it is stated, which tests prove it, and which source files implement it.

The tool fails the automated build in five cases: a duplicate identifier; a citation of an identifier that does not exist; a rule of a built system without a test; a parameter that is used and not defined, or defined and not used; a GDD section cited that no longer exists. The last case catches a renumbering of the GDD. Section 5.9 lists the further checks that `PP1-18` adds.

## 5.4 One parameter file holds every number, and the code reads it

`spec/params.toml` has one entry per number:

```toml
[tower.range.base]          # identifier used in rule text and in code
value  = "6"                # exact decimal text; converted to fixed-point at build time
unit   = "cells"
status = "decided"          # decided | provisional | set
gdd    = "§4.3"
rules  = ["S-TOWER.007"]
range  = ["4", "8"]         # limits for balance searches; absent for decided values
```

- **decided**: the GDD states the value as decided. It changes only by the change procedure of Part 9.
- **provisional**: §21 lists the value as open, or the specification had to supply it. The entry cites the question that the owner answered.
- **set**: a balance round fixed the value. The entry cites the report (`AL2`).

The build converts the file into constants of `crates/sim`, so no number is typed into source code. A match can also start with a changed set of values: the set is part of the match setup and is stored in the recording, so the balance tool of `AL2` varies numbers without rebuilding and every recording replays with its own numbers. File `F3` fixes this mechanism. §23 of the GDD remains the table for readers. A test compares every row of §23 with its entry, so the two cannot differ.

On 2026-12-09 the file holds 214 entries: 141 with a value, 59 without a value yet, and 14 that are results of a formula. A rule file that uses an entry without a value proposes a provisional value to the owner as a question (5.12). A rule file that needs a number without a row in §23 adds the row and the entry by the change procedure.

**Expected numbers of tests are computed, not typed.** Every expected number of section 9 that follows from a formula is produced by the script `spec/calc/<file code>.py`. The script reads the parameter file and computes with exact fractions, then applies the rounding the rule states. A balance change then changes the parameter file, and the scripts give the new expected numbers; nobody edits an expected number by hand (Part 9.3, rule 3). The session of step b writes a second script without reading the first, and the two results must agree (5.7).

## 5.5 The files are written in the order of the dependency layers

A file's layer is one more than the highest layer among the files it needs. Files of one layer do not need each other and are written by parallel sessions. The four files that most others need, `S1`, `E1`, `W1` and `U1`, receive a second review against the GDD (`PP3-39` to `PP3-42`).

| Layer | File | Systems | Written in |
|---|---|---|---|
| 0 | `F1-numbers-time-jobs.md` | `F-FIX`, `F-TICK`, `F-JOBS` | `PP1` |
| 1 | `F2-state-snapshots.md` | `F-STATE`, `F-SNAP` | `PP1` |
| 1 | `A1-automated-build.md` | `A-CI` | `PP1` |
| 2 | `F3-parameters-match-setup.md` | `F-PARAM`, `F-SETUP` | `PP1` |
| 2 | `N1-protocol-server-bridge.md` | `N-PROTO`, `N-SERVER`, `N-BRIDGE`, `N-FFI` | `PP1` |
| 3 | `W1-terrain.md` | `W-TERRAIN` | `PP3` |
| 3 | `U1-units.md` | `U-UNIT` | `PP3` |
| 3 | `V7-menus-setup-screen.md` | `V-MENU` | `PP4` |
| 3 | `A6-statistics-crash-reports.md` | `A-TELEM` | `PP4` |
| 4 | `W2-water.md` | `W-WATER` | `PP3` |
| 4 | `U2-movement.md` | `U-MOVE` | `PP3` |
| 4 | `E1-resources.md` | `E-RES` | `PP3` |
| 4 | `V2-terrain-water-drawing.md` | `V-TERRAIN` | `PP4` |
| 5 | `W3-channels.md` | `W-CHANNEL` | `PP3` |
| 5 | `U4-combat.md` | `U-COMBAT` | `PP3` |
| 6 | `U3-workers-unit-behaviour.md` | `U-WORK`, `U-AUTO` | `PP3` |
| 7 | `S1-buildings.md` | `S-BUILD` | `PP3` |
| 7 | `X1-digging-tunnels.md` | `X-DIG`, `X-TUNNEL` | `PP3` |
| 8 | `W4-soil.md` | `W-SOIL` | `PP3` |
| 8 | `S2-towers.md` | `S-TOWER` | `PP3` |
| 8 | `E2-farming.md` | `E-FARM` | `PP3` |
| 8 | `E3-forestry.md` | `E-FOREST` | `PP3` |
| 8 | `E5-market.md` | `E-MARKET` | `PP3` |
| 8 | `V3-units-buildings-look.md` | `V-UNITS`, `V-BUILD` | `PP4` |
| 9 | `S3-walls.md` | `S-WALL` | `PP3` |
| 10 | `S4-structure-damage.md` | `S-HP` | `PP3` |
| 10 | `S5-zone-victory.md` | `S-ZONE` | `PP3` |
| 11 | `W5-flooding-sluices-pumps.md` | `W-FLOOD`, `W-SLUICE` | `PP3` |
| 11 | `W6-structural-support.md` | `W-SUPPORT` | `PP3` |
| 11 | `W7-map-generation.md` | `W-MAPGEN` | `PP3` |
| 11 | `U5-sight-fog.md` | `U-SIGHT` | `PP3` |
| 11 | `E4-mining-recycling.md` | `E-MINE`, `E-RECYCLE` | `PP3` |
| 11 | `E6-population.md` | `E-POP` | `PP3` |
| 11 | `T1-crystals-rewind.md` | `T-CRYSTAL`, `T-REWIND` | `PP3` |
| 12 | `S6-gates-attack-alert.md` | `S-GATE`, `U-ALERT` | `PP3` |
| 12 | `X2-spoil-underground-buildings.md` | `X-SPOIL`, `S-UNDER` | `PP3` |
| 12 | `P1-production-combining.md` | `P-PROD`, `P-COMBINE` | `PP3` |
| 12 | `T2-time-worms.md` | `T-WORM` | `PP3` |
| 12 | `N2-player-views.md` | `N-VIEW` | `PP4` |
| 12 | `V1-camera-views.md` | `V-CAMERA`, `V-VIEWS` | `PP4` |
| 13 | `U7-siege-brutes.md` | `U-BRUTE` | `PP3` |
| 13 | `U8-mutants-healing.md` | `U-MUTANT`, `U-HEAL` | `PP3` |
| 13 | `P2-research.md` | `P-RESEARCH` | `PP3` |
| 13 | `G1-gliders-anti-air.md` | `G-BUILD`, `G-FLIGHT`, `G-AA` | `PP3` |
| 13 | `N3-network-online-services.md` | `N-NET`, `N-ONLINE` | `PP4` |
| 13 | `V4-effects-sound.md` | `V-FX`, `V-AUDIO` | `PP4` |
| 13 | `V5-orders-drawing-tools.md` | `V-ORDERS`, `V-DRAW` | `PP4` |
| 13 | `A2-computer-players-balance-matches.md` | `A-COMP`, `A-BALANCE` | `PP4` |
| 14 | `U6-intelligence-field-merging.md` | `U-INTEL`, `U-MERGE` | `PP3` |
| 14 | `Y1-spies-detection.md` | `Y-SPY`, `Y-DETECT` | `PP3` |
| 14 | `V6-panels.md` | `V-HUD` | `PP4` |
| 15 | `Y2-crystal-powers-explosives.md` | `Y-CRYSTAL`, `Y-BOMB` | `PP3` |
| 15 | `Y4-sabotage-field-medic.md` | `Y-SABOTAGE`, `Y-MEDIC` | `PP3` |
| 15 | `A3-saving-recordings-spectators.md` | `A-SAVE`, `A-REPLAY` | `PP4` |
| 15 | `A4-tutorial.md` | `A-TUTOR` | `PP4` |
| 15 | `A5-accessibility-localization.md` | `A-ACCESS`, `A-L10N` | `PP4` |
| 16 | `Y3-conversion.md` | `Y-CONVERT`, `Y-BCONV` | `PP3` |

## 5.6 The glossary gives every concept one word

`spec/glossary.md` holds one entry per term: the term, its definition, its GDD section, and its symbol if a formula uses one. Its table of chosen words lists, for each concept that the GDD once wrote in several ways, the word in force and the words it replaced. A specification file uses only glossary terms for the concepts of the game, and one concept keeps one term in every file. A session that needs a term the glossary lacks adds the entry in the same commit as the rule that uses it. The tool rejects a replaced word (5.9, check 7), and task `PP3-49` checks the whole.

## 5.7 Every file passes through five sessions

**Changed on 2026-12-10** (`docs/decisions/2026-12-10-faster-procedure.md`): every file not yet past step b passes three steps, a, b and d. Step b applies the checklists of steps b and c below in one report. Step d also sets the status "reviewed" and writes the page for the owner (5.12). Steps c and e, and the second reviews `PP3-39` to `PP3-42`, are not performed. The text below describes the procedure of the files `F1`, `F2`, `F3`, `A1` and `N1`.

Each step is one task and one session. No session of steps b, c and e has the conversation of an earlier step; it has the repository only. `spec/README.md` holds the checklists in full.

| Step | Session | Reads | Produces |
|---|---|---|---|
| a | **Writes the file.** | The file's GDD sections completely; the files it needs; the glossary; the parameter entries of those sections; the open questions for the file | The file with status "draft"; `spec/calc/<code>.py`; questions in `spec/questions.md` and in a form for the owner |
| b | **Reviews against the GDD.** Runs in parallel with c. | First the GDD sections only, then the file | `docs/tasks/<code>b-review.md`; its own calculation script, which is deleted after the comparison |
| c | **Reads as the programmer.** Runs in parallel with b. | The file, the files it needs, the glossary and the parameter file. Not the GDD. | `docs/tasks/<code>c-review.md` |
| d | **Corrects.** | Both reports, the owner's answers, the file, its GDD sections | The corrected file; each difference of both reports marked "corrected" or "not a defect" with the reason |
| e | **Closing review.** | Both reports, the corrected file, its GDD sections | `docs/tasks/<code>e-review.md`; the file with status "reviewed" and the page for the owner (5.12) if no difference is open |

**Step a, writing.** The session works in this order, and each step leaves its result in the file.

1. It reads the GDD sections sentence by sentence and fills the coverage table (5.2, section 3) before it writes any rule.
2. It lists every point where the GDD is silent, unclear or contradictory, and every parameter of the file without a value. Each point that a player can see or use becomes a question with options, their effects in play and a recommendation. The session builds one form for all questions of the file, as `docs/questions-form.html` is built, with the recommended option preselected, and shows it to the owner. It does not ask a point the owner has answered.
3. It writes the state, then the rules in the form of 5.8, then commands, events and interactions. A rule that depends on an unanswered question is written for the recommended option and marked with the question's identifier.
4. It writes the tests and the calculation script, and runs the script.
5. It fills the choices of the specification (5.2, section 11).
6. It runs `tools/spec-index` and reads its own file once from the first line to the last against the nine conditions of 5.8.

**Step b, review against the GDD.** The session first reads only the GDD sections and writes its own list of the rules it expects, one line each. It then reads the file and reports:

- every expected rule that the file lacks, and every rule of the file that the GDD sections do not support;
- every row of the coverage table that is wrong: a sentence missing, or a sentence marked "Explanation" that states a rule;
- every rule that fails one of the nine conditions of 5.8, with the condition;
- every expected number of the tests that its own script does not reproduce;
- every stored value that a rule uses and section 4 does not list, and every value listed without the mark reversible or ledger;
- every choice of the specification that a player can see or use;
- every conflict with a file this file needs;
- every term that is not the glossary's chosen word, and every term the glossary lacks.

**Step c, reading as the programmer.** The session has not read the GDD and reports what a session that programs the file would have to guess. For every rule it writes down the inputs it reads, the state it changes and the step of the tick, using only the file. It reports:

- every rule for which two programs could differ: an order not fixed, a rounding not stated, a range not stated, a case not covered;
- every state of the system that no rule handles, found by listing the combinations of the conditions that the rules state;
- every command for which the file does not say what happens when it is invalid;
- every test that a wrong program could pass, and every rule whose test it could not write from the file alone.

**Step d, correction.** The session corrects the file for every difference of both reports. It may reject a difference only with a reason that cites the GDD or an owner decision. It enters the owner's answers, removes the question marks from the rules concerned, and runs the calculation script and the tool again. Before it ends, it treats every rule and every test case that it changed or added as new: it reads each against the nine conditions of 5.8, and it reads every other rule and case of the file that names the same rule, state value, parameter or term against the changed sentence (`spec/README.md`, section 13.4, points 8 to 11). Task `PP1-19` added this sentence: in file `F1` the corrections closed all 55 differences of steps b and c and introduced 8 new ones in two rounds, which cost four further sessions (`docs/measurements/PP1-19.md`).

**Step e, closing review.** The session checks each difference of both reports against the corrected file, reads every changed rule against the nine conditions, and reads the whole file once more against its GDD sections for anything the corrections broke. If it finds no open difference, it sets the status "reviewed". If it finds one, it writes it into its report, and two further tasks follow: a correction and a second closing review. The file reaches the owner only with a closing review that lists no open difference.

**Counts.** Each review writes into `STATUS.md` how many differences it found. These counts are the measurement of risk `RP-09`. For file `F1`: step b 23, step c 32, of which 7 defects were found by both; the closing reviews 5, 3 and 0. Steps b and c are both kept, because 16 differences were found by step b alone and 25 by step c alone.

## 5.8 A rule is one statement that a test can prove

A rule is written so that a session can program it and a test can prove it without reading anything except the file, the files it needs, the glossary and the parameter file. Nine conditions make that true. The review of step b checks each rule against all nine.

1. **One behaviour.** A rule states one condition and one effect. Two effects are two rules.
2. **Complete condition.** The rule states when it applies: the state that must hold, and the step of the tick in which the rule is evaluated. File `F1` lists the steps of a tick in their fixed order, and every rule file places its rules in that list.
3. **Exact effect.** The rule states which state values change and to what. A quantity is a parameter, a state value, or a formula of the two.
4. **Exact arithmetic.** The simulation uses fixed-point numbers (§19.4). A formula states the order of its operations, the direction of every rounding, and what happens when a value leaves its range. File `F1` fixes the number format and the default rounding; a rule states only what departs from the default.
5. **Fixed order.** Where a rule acts on several things in one tick, it states their order, so that the result does not depend on the order of storage. Where several candidates are equal, it states which is taken.
6. **Defined words.** Every word for a concept of the game is the term that `spec/glossary.md` chose. Every state value is one that section 4 of some file lists.
7. **No open wording.** A rule contains none of the words that leave a reading open: "about", "roughly", "usually", "normally", "should", "may" for an action of the simulation, "and so on", "for example" as part of the rule, "quickly", "soon", "nearby". `spec/README.md` holds the list.
8. **Origin.** The rule cites the GDD section or the owner decision it comes from. A rule that states more than its origin states is a choice of the specification (5.2, section 11) or a question.
9. **Test.** Section 9 holds at least one case that fails if the rule is removed or changed.

## 5.9 A tool checks the form of every file on every change

`tools/spec-index` runs in the automated build. Task `PP1-18` adds the checks below to those of 5.3. Each check has a test that proves the tool fails on a file with the defect. The tool checks form. Whether a rule is correct and complete is checked by the sessions of 5.7.

1. The file has the twelve sections of 5.2 in their order.
2. Every rule identifier of section 5 appears in the coverage table or cites an owner decision, and every row of the coverage table cites a rule that exists or carries one of the three marks.
3. Every rule identifier of section 5 appears in a test of section 9.
4. Every parameter that a rule cites is listed in section 6, and every parameter listed there is cited by a rule.
5. Every value of section 4 carries the mark "reversible" or "ledger".
6. Every interaction of section 8 cites a rule that exists; when both files exist, each lists the interaction.
7. No rule contains a word of the list of 5.8, condition 7, and no rule contains a word that the glossary's table of chosen words lists as replaced.
8. No number stands in a rule outside a parameter reference, except the numbers that `spec/README.md` allows, such as the counts in "one of two".
9. Every expected number of section 9 marked "computed" equals the output of the file's calculation script.
10. A file with status "reviewed" or "accepted" has no open question.

## 5.10 The first file is finished alone, and the procedure is corrected from it

File `F1` passes through all five steps before step a of any other file starts. Task `PP1-19` then reads the five results and answers three questions with numbers. Which kinds of defect did the writing step let through? Did step b and step c find different defects, so that both are needed? Did the closing review still find defects? The task corrects `spec/README.md` and the task files of the other files, and proposes a change to 5.7 if a step proved useless or missing. A defect of the procedure is then corrected once, in the first file, and not 57 times. The milestone audits of `PP1`, `PP3` and `PP4` repeat the three questions from the counts in `STATUS.md`.

## 5.11 Groups of files and the whole specification are reviewed again

A review of one file cannot find a contradiction between two files that do not need each other, or a situation that no file covers. Four kinds of review search for those.

1. **Search for abusable sequences**, one session per group of rule files (`PP3-43` to `PP3-48`, risk `RD-07`).
2. **Six reviews of the whole** (`PP4-15` to `PP4-20`): contradictions between groups of rule files, reversible state, presentation against rules, and coverage of the GDD sentence by sentence.
3. **Six matches walked through by hand** (`PP4-26` to `PP4-31`). A session follows a written course of a match step by step. At each step it cites the rule that decides what happens next and computes the new state. A step that no rule decides is a missing rule. A step that two rules decide differently is a contradiction. The six courses together touch every file.
4. **The fight tables** (`PP3-50`): a tool computes every fight result the GDD states from the rules, so a difference between rule text and stated result is found before code exists.

The glossary and the parameter file are checked as a whole in `PP3-49`.

## 5.12 The owner decides every game rule and accepts every file

A session that finds a contradiction or a gap in the GDD does not resolve it. It writes the finding into `spec/questions.md` with options and a recommendation, and the owner decides. If the decision changes a rule of the GDD, the owner approves the new wording of the GDD first.

1. **Questions.** The owner receives the questions of one file together, in one form, in step a. Each question states the facts with their numbers in ordinary words, each option by its effect in a match, and the recommended option, which is preselected. The form keeps the answers outside the browser window, as `docs/questions-form.html` does.
2. **Acceptance.** After step e the owner receives the file with one page in ordinary words, `docs/acceptance/<file code>.md`, which the session of step e writes: what the system does in a match, the answers the owner gave, the provisional numbers the file proposes, and the choices of the specification. The owner accepts the file or returns it with remarks. The acceptance and its date are recorded on that page and in `STATUS.md`, and the header of the file then says "accepted". A returned file goes through steps d and e again.
3. **After acceptance** a file changes only by the change procedure of Part 9.4.

---

# PART 6. THE FIRST PLAYABLE VERSION TESTS THE CENTRAL PREMISE

The first playable version is the smallest build in which two players can play a real match to a victory. It exists to test the central premise of §22 before the remaining 26 rule systems are built: "players do not merely fight over territory. They engineer the conditions under which territory can be occupied, defended, supplied, attacked, and ultimately transformed." It is permanent code, built from the accepted specification, and every later milestone adds to it.

## 6.1 The playtest must answer questions that come from §22 and from the risks

Each question comes from §22 or from a risk of Part 1.3. The build records the numbers in the third column for every match (task `PP5-44`). Thresholds are in the risk tables and are proposed, not decided.

| # | Question | Measured by | Source |
|---|---|---|---|
| 1 | Do players change the ground to win? Do matches contain undermining and earthworks that a tester starts unasked and that change the outcome? | Share of matches with an undermining operation or a rewind started unasked; structures collapsed by undermining; whether the winner used them. | §22; `RD-01` |
| 2 | Is the handling of dug soil a decision or a burden? | Share of worker time spent carrying dug soil; pile-site warnings ignored; time workers wait for a free place at the dig face; the tester's answer. | §22 "Dug soil changes the surface and must be deposited somewhere"; `RD-01`; §21, whether the human chain returns |
| 3 | Does rewind change matches without deciding them alone? | Rewinds requested per match; crystals spent; seconds of the allowance used; whether the winner's last rewind reversed a lost fight. | §22 "Time Crystals allow players to reverse events, each player up to 10 minutes per match"; `RD-06` |
| 4 | Can a player keep track of surface, underground and army together? | Five fixed questions about the state of the match after it ends; alerts that received no order within 30 s. | §2.4; `RD-02` |
| 5 | Can a player plan and follow an operation underground with the level views and drawing tools? | Time a new tester needs to dig a tunnel under a wall and collapse a tower after reading one page. | §18.5, §18.9; `RD-09` |
| 6 | Do fortifications leave more than one working way in? | How each defended wall was crossed: gate, ladder, breach, tunnel, collapse. | §22 "Ladders suit raids; breaches … suit full assaults" |
| 7 | Can players read the make-up of units? | Make-up of 20 units stated from a picture of a match. | §18.2; `RD-08` |
| 8 | How long is a match, and does it end? | Length of each match; share that end in a victory. | §5.8; `RD-05` |
| 9 | Do units without further orders do what the player expects? | Orders given to correct a worker's choice of job; time workers stand idle while jobs are open; the tester's list of unexpected behaviour. | Part 0, decision 6; `GD-29` |
| 10 | Is the delay between an order and its visible result acceptable between two homes? | Measured delay; the tester's answer. | §19.6; `RT-10` |

## 6.2 It contains only systems that a question needs

| Content | Systems | Needed for question |
|---|---|---|
| One hand-made map for 2 players with all 15 levels; its size comes from the measurements of `PP2` | `W-TERRAIN`, `F-SETUP` | 1, 8 |
| Digging, mining, tunnels with shoring, pile sites, fill, ramps, the pile rule | `X-DIG`, `X-TUNNEL`, `X-SPOIL`, `W-SOIL` | 1, 2, 5 |
| Undermining: support zone, collapse, sinking towers | `W-SUPPORT` | 1 |
| Towers, walls, gates, structure damage, breaches | `S-BUILD`, `S-TOWER`, `S-WALL`, `S-GATE`, `S-HP`, `U-ALERT` | 6 |
| Siege brutes, ladders | `U-BRUTE` | 6 |
| Workers; food and timber from wild sources (§8.1); stone and metal from deposits; storage; population and housing. These make digging, towers and soldiers compete for the same resources. | `U-WORK`, `E-RES`, `E-MINE`, `E-POP` | 1, 2 |
| Three barracks and the combining center: units of 1 to 6 soldiers, all 83 kinds | `U-UNIT`, `U-COMBAT`, `P-PROD`, `P-COMBINE` | 6, 7 |
| Movement and pathfinding on changing ground | `U-MOVE` | 9 |
| Unit behaviour without further orders | `U-AUTO` | 9 |
| Sight and the three map states, underground included. A tunnel is a surprise only while the enemy has not seen it. | `U-SIGHT`, `N-VIEW` | 1, 4 |
| City center, time tower, zone of control, victory on the ruins of a time tower (§5.8) | `S-ZONE` | 8 |
| Time crystals; rewind requests with the allowance of 600 s | `T-CRYSTAL`, `T-REWIND` | 3 |
| The start of a match: each player steers a glider with 3 workers to a site and founds the first city center (§5.8) | `G-FLIGHT` (flight, steering, landing, crash) | 8 |
| Level views, see-through ground, drawing tools, orders, first panels, minimal menu, minimal effects, the attack alert | `V-CAMERA`, `V-TERRAIN`, `V-VIEWS`, `V-UNITS`, `V-BUILD`, `V-ORDERS`, `V-DRAW`, `V-HUD`, `V-MENU`, `V-FX`, `V-AUDIO` | 4, 5, 7 |
| A scripted computer opponent, and a direct connection between two computers (Part 0, decision 7) | `A-COMP`, `N-NET` | 3, 10 |
| Match statistics | `A-TELEM` | all |
| The foundation of `PP1` | `F-FIX`, `F-TICK`, `F-STATE`, `F-SNAP`, `F-JOBS`, `F-PARAM`, `N-PROTO`, `N-SERVER`, `N-BRIDGE`, `N-FFI`, `A-CI` | — |

## 6.3 What it leaves out, and what that does to the answers

| Left out | Why the questions can be answered without it | Effect on the answers | Built in |
|---|---|---|---|
| Water, channels, flooding, sluices, pumps, underground buildings | Water is the largest technical risk (`RT-01`, `RT-02`). Undermining and tunnels work without water. | Flooding is the defender's answer to tunnels (§7.6). Without it tunnels are stronger than in the full game, and question 1 is answered too favourably. The report states this. | `PR1` |
| Farming, forestry growth, recycling, market, research | These economy systems do not affect the ten questions. Every building of this version can be built without research. | Matches are shorter than in the full game (question 8). | `PR2` |
| Intelligence, field merging, mutants, healing | Units are merged in the combining center only, which refuses a seventh soldier in this version. | None on the ten questions. | `PR3` |
| Generated maps; 3 to 8 players; teams | One fixed map removes differences between maps from the results. | Nothing is learned about matches of 3 or more players (`RD-10`). | `PR4` |
| Launch towers, building and storing gliders, tower capture from the air, anti-air fire | The starting glider needs flight, steering and landing only. | Walls are harder to cross than in the full game (question 6). | `PR5` |
| Spies | No other rule system depends on them. | None on the ten questions. | `PR6` |
| Time worms | They appear only after more than 5 minutes of rewind within 10 minutes (§15.8). | Frequent use of rewind has no cost beyond crystals (question 3). | `PR7` |
| Lobby, reconnection, saving | Two players connect by address. | A lost connection ends the test match. | `PR8` |
| Final figures and sound | The cheapest method that the owner accepted in `PP2-07` is used. | Question 7 is tested on figures that may still change. | `PR9`, `AL5` |
| A computer player that plans undermining or rewinds | The scripted opponent shows whether the systems work and can be controlled. Matches between humans show whether they win matches. | Questions 1 and 3 are answered from the matches between humans only. | `AL1` |

## 6.4 The owner decides from the report

Task `PP6-04` writes the report: every question with its numbers and the proposed threshold beside them. The owner then records one of two decisions (`PP6-05`). **Continue**: production starts with `PR1`. **Revise**: the owner changes rules, and the change procedure of Part 9 corrects the GDD, the specification and the code before `PR1` starts.

---

# PART 7. EVERY ITEM OF §21, AND THE MILESTONE BY WHICH IT MUST BE DECIDED

§21 holds 49 entries since 2026-12-09: 7 design decisions, 36 playtesting values, 2 technical decisions and 4 technical values. The six design decisions that §21 held on 2026-12-07 were all made by the owner on 2026-12-09, and the technical decision on the keys for control groups was made with them: F1 to F8 (§18.5). Under decision 5 of Part 0 the specification is complete before rules are programmed, so every design decision and technical decision that a rule needs is made during pre-production. A playtesting value needs two dates: a provisional value when its specification file is written, because code and tests need a number, and a final value after balance rounds.

## 7.1 Design decisions: six by the exit of `PP3`, one after the first playtests

| # | Entry of §21 | Decided in | Reason for that point |
|---|---|---|---|
| D1 | Largest map width and height (§3.2) | File `W7`, after the summary `PP2-08` | The largest map follows from measured speed, memory and frame rate. |
| D2 | Population the map's stone allows; 300 per player is provisional (§9.2) | Summary `PP2-08`, from the measurement of `PP2-02`; written into files `E6` and `W7` | §21 requires a measurement of how many units a low-performance computer simulates. The stone that map generation places follows from the number. |
| D3 | Research items beyond those listed in §8, §11.3, §12 and §13 (§11.3) | File `P2` | The research tree is a list that panels, computer players and the tutorial all read. |
| D4 | Fight results with hits (§10.2) | File `U4` fixes the rule for hits (`Q-GEN-018`) and a provisional \(t_{\mathrm{hit}}\); task `PP3-50` computes the tables | Every fight table of the GDD is stated for an even flow of damage. Tests of combat need the results with hits (`RD-11`). |
| D5 | Whether the human chain returns (§6.2) | `PP6-05`, from the report of the first playtests | §21 considers it again only if testing shows that carrying limits digging at a full dig face. Question 2 of Part 6 measures that. No file specifies a chain before the decision. |
| D6 | Whether units above a given size take more than one cell (§10.5) | File `U2`, after the report `PP2-02` | Pathfinding and the passing rules of walls, breaches and tunnels read the space a unit takes. |
| D7 | Whether a later research item lets towers drop a glider one level per hit (§14.5) | File `P2`, with file `G1` | It is a research item; D3 decides the list. |

## 7.2 Technical decisions: both by the exit of `PP4`

| # | Entry of §21 | Decided in | Reason for that point |
|---|---|---|---|
| T1 | Cell-to-cell water flow rule (§7.1) | Summary `PP2-08`, written into file `W2` | §21 states that measured speed chooses it. §20 placed the measurement in Phase 4; file `W2` cannot be written without the rule, so the measurement moves to `PP2-01`. |
| T2 | Network library and online platform services (§19.6) | File `N3` | The first playable version needs the transport (`PP5-31`). §20 placed the choice in Phase 12; decision 7 of Part 0 moves it forward. The services of Steam are confirmed when the partner account exists (`PR8`). |

## 7.3 Technical values: all four in the summary `PP2-08`

| # | Entry of §21 | Decided from | Reason for that point |
|---|---|---|---|
| V1 | Tick rate, 20 per second (§19.4) | `PP2-01`, `PP2-02` | Every time budget in the specification is stated per tick. File `F1` is written with 20 and corrected if the value changes. |
| V2 | Snapshot interval, 10 s (§19.5) | `PP2-03` | Memory and rewind time are measured with it (`RT-03`); file `F2` is corrected if it changes. |
| V3 | Water and terrain update interval (§19.4) | `PP2-01` | The water rule and the interval are chosen together (`RT-01`). |
| V4 | Soil slides processed per tick (§19.4) | `PP2-01` | The pile rule applies to every soil surface (§6.3), so one collapse can start many slides. The number per tick sets how fast a slope settles and how long a tick takes. |

## 7.4 Playtesting values: provisional in `PP3`, final in `AL2`, confirmed in `BE1`

Every value receives its provisional number in the file shown, with the status "provisional" in `params.toml`. Where §23 has no number yet, the writing session proposes one to the owner as a question (Part 5.12). Values first corrected in `PP6` affect the first playable version, so its playtest gives them a first correction. Balance rounds in `AL2` set all 36, because only then do computer players use every system. Matches between humans in `BE1` confirm them or reopen them. The numbers P1 to P36 follow the order of §21.

| # | Entry of §21 | File | First corrected in | Reason |
|---|---|---|---|---|
| P1 | Food, timber and metal cost of merging (§11.2); extra timber of a brute's ladder (§5.6) | `P1`, `U7` | `PP6` | Sets army make-up, and how often ladders and breaches appear (question 6 of Part 6). |
| P2 | Hit points of towers, gates, sluices and buildings; damage to structures 25%, brute damage 4×, brute protection 10% (§5.7, §7.8) | `S4`, `W5` | `PP6` | Sets how long a siege lasts. |
| P3 | Wall hit points per level 1,400; repair time 2× (§5.7) | `S4` | `PP6` | As P2. |
| P4 | Support ring 1 cell, roof thickness, tower sinking damage 1/7 per level, limits between structural states (§6.5) | `W6` | `PP6` | Decides how much digging an undermining costs (question 1). |
| P9 | Surface deposit size \(S_0\), 10 cubes; ratio 2 per level (§8.5) | `E4` | `PP6` | Sets how much stone and ore digging yields. |
| P12 | Crystal cost of a time tower (§15.7) | `T1` | `PP6` | Caps crystal storage in city centers. |
| P14 | Wall cost fraction \(\beta\) (§5.2) | `S3` | `PP6` | Sets how much wall a player can afford. |
| P15 | Amount in each wild source; whether a source other than time crystal regrows (§8.1, §15.5) | `E1` | `PP6` | The only source of food and timber in the first playable version. |
| P16 | Storage maximum per building; the city center's bare minimum (§8.1) | `E1` | `PP6` | Limits what a player can save for one large tower. |
| P20 | Tower cost constants \(C\), \(a\), \(H_0\); shares of stone, timber, metal (§4.2) | `S2` | `PP6` | Sets tower height, and with it range, sight and housing. |
| P21 | Food cost and production time of workers and each soldier type (§11.1) | `P1` | `PP6` | Sets army size against digging. |
| P22 | Soldier damage per second; time between hits \(t_{\mathrm{hit}}\) (§10.2) | `U4` | `PP6` | Sets the length of every fight, and with D4 its result. |
| P23 | Worker damage, 9 per second; spy damage taken, 50% (§9.1, §12.1) | `U3`, `Y1` | `PP6` for the worker, `PR6` for the spy | Workers fight in the first playable version; spies are built in `PR6`. |
| P24 | Glider speed (§13.3); time a launch tower takes to build one glider (§13.7); heading a hit gives a glider (§14.5) | `G1` | `PP6` for the speed, `PR5` for the others | The starting glider flies at this speed. |
| P29 | Rewind allowance per player, 600 s (§15.4) | `T1` | `PP6` | Limits rewind (question 3, `RD-06`). |
| P30 | Time to dig a cube of soil and to mine a cube of stone, ore and crystal (§6.2) | `X1` | `PP6` | Decides whether undermining is fast enough to be chosen (question 1). |
| P31 | Size of a load in resource units (§6.2) | `X1` | `PP6` | Sets how many trips a building costs. |
| P32 | Pile slope, 1 level per cell along the grid and 2 per diagonal cell (§6.3); shoring timber per underground cube (§6.2) | `W4`, `X1` | `PP6` | Decides how much ground a pile covers (question 2) and what a tunnel costs. |
| P33 | Level height as a fraction of cell width; hill speed factors (§3.2, §10.5) | `W1`, `U2` | `PP6` | Sets how much a slope slows an army. |
| P34 | Idle time of a worker after construction (§9.4) | `U3` | `PP6` | Part of the behaviour that question 9 tests. |
| P35 | Cost of city centers after the first and of the time tower; population a city center houses (§5.8, §15.7) | `S5` | `PP6` | Sets match length (question 8). |
| P36 | Starting altitude of the first glider; elimination countdown; match speed factors; number and length of player pauses (§5.8) | `G1`, `S5`, `F3` | `PP6` | The altitude sets how far from its entry point a player can settle. |
| P5 | Pump flow rate; dependence on lift height (§7.9) | `W5` | `PR1` | Built in `PR1`. |
| P6 | Yield of a standard farm on fresh land \(Y_{\max}\); farm size (§8.2) | `E2` | `PR2` | Built in `PR2`. |
| P7 | Timber of a permaculture farm per 15 minutes (§8.2) | `E2` | `PR2` | Built in `PR2`. |
| P8 | Most timber one cell holds, \(B_{\max}\) (§8.4) | `E3` | `PR2` | Built in `PR2`. |
| P10 | Effects of the agricultural and mining research items (§8.3, §8.6); cost and duration of every research item (§11.3) | `E2`, `E4`, `P2` | `PR2` | Built in `PR2`. |
| P17 | Nonplayer market price rate \(\lambda\); price factors after a destroyed trade carrier and how long they last; hit points, speed and capacity of a trade carrier (§8.8) | `E5` | `PR2` | Built in `PR2`. |
| P11 | Mutant damage taken, 25% (§10.10) | `U8` | `PR3` | Built in `PR3`. §21 derives it from a target share of mutants reaching the time tower; automated matches measure that share in `AL2`. |
| P13 | Hospital capacity (§10.9) | `U8` | `PR3` | Built in `PR3`. |
| P25 | Rate of a mutant's hits on structures (§10.10) | `U8` | `PR3` | Built in `PR3`. |
| P18 | Time a spy takes to convert a unit, and a building (§12.3, §12.5) | `Y3` | `PR6` | Built in `PR6`. |
| P19 | Faster conversion of an eliminated player's neutral units (§5.8) | `Y3` | `PR6` | Built in `PR6`. |
| P26 | Trigger range of a proximity mine (§12.4) | `Y2` | `PR6` | Built in `PR6`. |
| P27 | Time a spy seen acting stays shown as a spy (§12.2) | `Y1` | `PR6` | Built in `PR6`. |
| P28 | Number and speed of time worms (§15.8) | `T2` | `PR7` | Built in `PR7`. |

---

# PART 8. ESTIMATES: 880 TO 1,170 SESSIONS AND 34 TO 56 WEEKS TO VERSION 1.0, ALL ASSUMED

No speed of work has been measured for specification files or for code, so every number here follows from assumptions. Task `PP1-17` replaces the assumptions with measured values after about 45 tasks, and task `PP6-07` does so again before production. The numbers were recomputed on 2026-12-09 for two decisions of the owner: the plan and the specification run on the highest model only (Part 0, decision 15), and a specification file takes five sessions instead of three (decision 16).

## 8.1 Assumptions that measurements will replace

| # | Assumption | Value | Replaced by a measurement in |
|---|---|---|---|
| E1 | Sessions the usage limit allows per week | 30 to 40 in total, of which 15 to 20 on the highest model. Plan limits are published only as multiples of the smallest paid plan, not as numbers of sessions, and the highest model may use at most half of the weekly limit [S3]. | `PP1-17` |
| E2 | Sessions per task | A specification file: 7 to 9. File `F1` used 9: the five steps of Part 5.7, and two further rounds of a correction with a closing review, because the first closing review found 5 new differences and the second 3 (`docs/measurements/PP1-19.md`). 7 holds if the checks that `PP1-19` added to step d remove one of the two rounds; this is assumed, not measured. Before `PP1-19` the value was 5.5: one further round for one file in four. The numbers of 8.2 and the totals of this part are still computed with 5.5. With 7 to 9 the 57 files need 86 to 200 sessions more on the highest model, which is 4 to 13 weeks more at the 15 to 20 sessions per week of E1. `PP1-17` recomputes 8.2 from the five files of `PP1`. Any other task: 1, plus 1 review session where its check includes R, plus 0.3 for corrections. | `PP1-17`, and `PP1-19` after the first file |
| E3 | Growth of the task lists after `PP5` | Up to 50%: playtests add correction tasks, and the lists are rewritten from the accepted specification (`PP4-24`). | `PP6-07` |
| E4 | Tokens per session | 10 million read from cache, 1 million written to cache or read fresh, 0.1 million output. | `PP1-17` |
| E5 | Owner hours | 1.5 per specification file; 0.75 per task with check O; 2 per test match (§5.8 gives 1.5 to 3 hours for a match at default speed). | `PP6-07` |
| E6 | Art and sound the owner makes by hand | Not counted until `Q-01` is answered. | `PP2-07` |

## 8.2 Sessions, owner hours and calendar time per stage

The base number of sessions is counted from the task lists of Part 4 under E2. The upper number adds E3. For pre-production it adds 20%.

| Stage | Tasks listed | Sessions | Owner hours | Calendar time | What limits the calendar time |
|---|---|---|---|---|---|
| Pre-production | 408, of which 285 write, review or correct a specification file and 5 review the changes of 2026-12-09 | 540 to 650, of which 360 to 440 on the highest model | about 220: 86 for specification files, 36 for O checks, 40 for 20 test matches, 58 for questions and reports | 18 to 29 weeks | E1 for the highest model: its sessions divided by 15 to 20 per week. The other sessions run beside them. |
| Production | 113 | 205 to 310 | about 135: 31 for O checks, 90 for 5 test matches per milestone, 15 for reports | 6 to 11 weeks | E1 |
| Alpha | 52 | 75 to 115 | about 85 | 3 to 5 weeks | E1, and the store page review [S20] |
| Beta | 21 | 45 to 70 | about 85, of which 40 in matches with testers | 6 to 10 weeks | The 50 matches between recruited testers; the store periods of 21 days and 2 weeks, and the build review [S20] |
| Release | 3 | 14 to 20 | about 30 | 1 week, then 4 weeks to the first review | — |
| **To version 1.0** | **597, and up to 40 correction tasks** | **880 to 1,170** | **560 to 810** | **34 to 56 weeks** | |

**Reading the table.** At 30 owner hours per week the owner's hours amount to 19 to 27 weeks, less than the calendar time, so decision 1 of Part 0 stays valid: the usage limit sets the speed. Pre-production is the stage that the two decisions of 2026-12-09 lengthen: from 9 to 15 weeks to 18 to 29 weeks. Two thirds of its sessions write or check the plan and the specification, and these run on the highest model, which may use half of the weekly limit. If the limit allows only 10 such sessions per week, pre-production takes 36 to 44 weeks. Post-release support is not estimated. `RL1-03` plans its first 3 months.

**What the calendar time is computed from.** No working time of a human programmer enters any number. The calendar time of a stage before beta is its number of sessions divided by E1. Three quantities therefore set the total, and the speed of Claude changes only the first.

- **Claude's usage limit (E1).** If the limit allows more sessions per week than E1 assumes, the stages before beta shorten until the owner's hours limit them.
- **The owner's hours (E5).** Reading specification files, checking tasks, answering questions and playing test matches take about 470 to 680 hours outside beta. Those are 16 to 23 weeks at 30 hours per week, and 10 to 15 weeks at 45 hours per week. No number of sessions shortens them.
- **Waiting periods outside the project.** Beta takes 6 to 10 weeks, whatever the other two quantities are.

With a usage limit that is never reached, the total is about 22 to 33 weeks at 30 owner hours per week, and about 16 to 25 weeks at 45. A shorter time than that requires fewer owner hours per task: fewer test matches, a faster match speed in tests (§5.8), or fewer tasks with check O.

**The date.** With a start in December 2026 the range gives a release between August 2027 and January 2028. The owner sets no date before `PP6-07` (Part 0, decision 3).

## 8.3 Claude usage costs between $800 and $19,000, depending on the way of paying

`docs/prompts/master-plan.md` lists the two Claude models that run the sessions. Their prices per million tokens on 2026-12-07 [S2]:

| Model | Input | Output | Written to cache | Read from cache | One session under E4 |
|---|---|---|---|---|---|
| The higher-priced model | $8 | $40 | $10 | $0.20 | about $16 |
| The lower-priced model | $4 | $20 | $5 | $0.20 | about $9 |

| Way of paying | Cost of 880 to 1,170 sessions | Condition |
|---|---|---|
| Per token, higher-priced model for every session | $14,000 to $19,000 | — |
| Per token, higher-priced model for the plan and the specification, lower-priced model for the build tasks whose check is T | $10,000 to $14,000 | About 360 to 440 sessions on the higher-priced model before the build, and reviews on it afterwards. |
| Subscription at $200 per month | $1,600 to $2,600 for 8 to 13 months | The weekly limit must carry E1. It is 10 times the limit of the smallest paid plan, and the higher-priced model may use at most half of it [S3]. |
| Subscription at $100 per month | $800 to $1,300 | The weekly limit is half of the above, with the same rule for the higher-priced model [S3]. Pre-production then takes about twice as long. |

Sessions in the cloud are included in a subscription and count against the same limit. Usage beyond the limit is billed per token [S4][S5]. Anthropic states a typical cost of $150 to $250 per developer per month for per-token use [S6]. This project plans far more sessions per month than that figure assumes.

**Which model runs which task.** Decided on 2026-12-09 (Part 0, decision 15): the higher-priced model writes, reviews and corrects `GDD.md`, this plan, the glossary, the parameter file and every specification file, in the main model of the session and without a subagent on the lower-priced model. Proposed for the rest: the higher-priced model runs every review session and builds the systems with the highest technical risk: water, pathfinding, sight, rewind, computer players. The lower-priced model builds the tasks whose check is T and whose specification is accepted, and writes forms and tools. `PP1-17` compares the two on the first build tasks: sessions per task and defects found in review.

## 8.4 Possible purchases, each decided by the owner when it becomes due

Prices marked unverified were not checked against a primary source.

| Purchase | Due at | Price | Without it |
|---|---|---|---|
| Claude subscription (`Q-15`) | Now | $100 or $200 per month [S3] | No sessions. |
| Build minutes on GitHub (`Q-05`) | `PP1-16` | $0.006 to $0.062 per minute; about $500 per month if every change is checked on three systems [S14] | The owner's own machines run the builds, or the repository is public. |
| Steam fee | `PR1`, with the partner application | $100 per game, returned after $1,000 of revenue [S20] | No Steam application, so no test of Steam's lobby and relay. |
| Licensed figures, sounds, music, fonts | `PP2-07`, `PR9` | Unverified | Figures and sounds by code, or by the owner's hand. |
| Trademark search by a professional (`Q-10`) | `AL6` | Unverified | Risk `RB-01` stays open. |
| Review of the legal texts by a professional | `BE4` | Unverified | Risk `RB-06` stays open. |
| Apple Developer Program (`Q-11`) | `BE4` | 99 USD per year [S32] | No release for macOS. |
| Rented machines for match servers (`Q-06`) | `PR8`, decided in `AL3` | Unverified; grows with the number of matches | Matches run inside one player's game. |
| Review of translations by speakers (`Q-14`) | `BE2` | Unverified | English only. |
| Crash report service | `BE4` | Unverified | Crash reports are written to a file that the player sends by hand. |

---

# PART 9. WORKING RULES: THE REPOSITORY HOLDS EVERYTHING A SESSION NEEDS

A session keeps no memory of earlier sessions. These rules make the repository carry everything a session needs and everything it learned. Task `PP0-01` writes them into `CLAUDE.md`, which every session reads first.

## 9.1 How a session starts and what it reads

1. The owner starts a session with one line: the task code. A task marked H in Part 4 is started on the highest model.
2. The session reads `CLAUDE.md`, then the task's line in `STATUS.md`, then the task file `docs/tasks/<code>.md`. The task file states the goal, the files to read, the files to write, the check, and the condition for "done".
3. The session reads the files in the task's read list completely. It finds related rules through `spec/index.md`. It does not read the whole GDD or the whole codebase.
4. The session marks the task "in work" in `STATUS.md` before it changes anything.

The audit task at the end of each milestone writes the task files of the next milestone from Part 4.

## 9.2 Where a session records its work

| What | Where |
|---|---|
| Code, specification, tools | `main`. `CLAUDE.md` forbids pull requests; a session that works on its own branch also pushes that work to `main`. |
| State of the task: open, in work, waiting for review, waiting for the owner, done, split | `STATUS.md`, with the commit and the number of sessions used |
| What was done, what was not, deviations, test results | The result section of the task file |
| A question only the owner can answer | `spec/questions.md` for a rule; the task file for anything else. The session states what the GDD says, the options with their effects, and a recommendation. It does not decide. |
| A decision of the owner | `docs/decisions/<date>-<topic>.md` |
| A measurement | `docs/measurements/` |
| A defect outside the task | A new line in `STATUS.md`. The session does not correct it. |

## 9.3 Rules of work

1. One task per session. A session writes only the files in its write list.
2. A session never changes a rule in `GDD.md`, and never changes an accepted specification file outside the change procedure (9.4).
3. A session never changes the expected numbers of a test to make the test pass. If the rule seems wrong, it stops and records a question.
4. Every function that implements a rule and every test cites the rule identifier (Part 5.3).
5. No number is typed into code. Code reads parameters (Part 5.4).
6. `crates/sim` obeys §19.4: no floating-point types, no hash maps, no standard library. The build enforces this.
7. A task is done when its check has passed: for T, the automated build passes on `main` after the push. A session that cannot finish writes a continuation task that states the remaining work, and marks its task "split".
8. A review session starts without the conversation of the session it reviews. It reads the task file, the changes and the specification, and writes the differences into `docs/tasks/<code>-review.md`. A separate correction session corrects them.
9. Sessions that write different directories may run in parallel. A session whose push is rejected fetches `main`, merges, runs the tests again and pushes.
10. Signing keys and store passwords never enter the repository or a session (`GJ-08`).
11. `GDD.md`, this plan, the glossary, the parameter file and every specification file are written, reviewed and corrected by the main model of a session started on the highest model. A session gives none of this work to a subagent on a lower-priced model. Forms, tools and other code may be given to one (Part 0, decision 15).
12. A specification file passes through the five steps of Part 5.7. A session of step b, c or e does not read the conversation or the notes of an earlier step.

## 9.4 How the GDD, the specification and the code stay consistent

Authority has one order: `GDD.md`, then the specification, then the tests, then the code. A change is made in the same order and never starts at the specification, the tests or the code. This is the **change procedure**:

1. A session, a playtest or the owner finds a rule that is wrong, missing or contradictory. The finding is recorded as a question (9.2).
2. The owner decides and records the decision. If it changes a rule of the GDD, the owner approves the new wording of the GDD. The commit that changes `GDD.md` cites the decision.
3. A session lists, from `spec/index.md`, every rule that cites the changed section. It corrects those rules, the parameters and the glossary, keeps the identifiers, adds a line to `spec/changes.md` and raises the version of each changed file. A review session checks the changed sections.
4. For systems already built, a session corrects the tests first, from the specification, and then the code. The index lists both.
5. The automated build passes, and `STATUS.md` records the change as done.

Three mechanisms detect a difference that the procedure missed:

- **Tests cite rules and sections.** A changed rule that alters a stated result fails a test that cites it (§19.7).
- **The tool** `tools/spec-index` fails the build when a rule of a built system has no test, when a parameter is unused or undefined, or when §23 and `params.toml` differ (Part 5.3, 5.4).
- **The milestone audit.** One session reports the largest files, repeated code, tests that cite no rule, 10 rules sampled and compared between specification and code, failed builds, and sessions per task (risk `RP-04`).

A balance change is a change of a parameter with the status "provisional". The owner decides it from a balance report, and one commit changes `params.toml` and §23 together.

## 9.5 When the owner must review

| The owner reviews | Before |
|---|---|
| Every specification file, with its page in ordinary words (Part 5.12) | Its acceptance; any file that needs it can then be accepted |
| Every question a session records, put to the owner in one form per file with the recommended option preselected | The task that depends on the answer |
| Every task with check O | The task counts as done |
| Every milestone exit | The next milestone starts |
| Every change to the wording of `GDD.md` | The commit |
| Every purchase (Part 0, decision 2) | The purchase |
| Every threshold marked "proposed" | Its measurement runs (`Q-13`) |
| Every balance change | `params.toml` changes |
| Everything the public or a tester sees: store page, legal texts, builds, messages | It is sent |

The owner does not review the code of a task whose checks are T and R, unless the review report lists a difference that the correction session did not close.

## 9.6 Defect classes decide what must be corrected before an exit

| Class | Meaning | Examples |
|---|---|---|
| 1 | The match is lost or its result is wrong. | A crash; two machines computing different states; a rewind that restores a state that never existed; a view that contains hidden information; a rule that gives a result different from the specification. |
| 2 | A system cannot be used as specified. | An order that units do not perform; a sequence of actions without an answer (`RD-07`); speed below a threshold of Part 1.3. |
| 3 | The game works and something looks or reads wrong. | A wrong picture, word or sound. |
| 4 | A wish. | A proposed new option. |

Classes 1 and 2 are the "two highest classes" of the exit conditions in Part 2 and Part 3.

---

# PART 10. QUESTIONS ONLY THE OWNER CAN ANSWER

Each question states what the GDD or this plan says, the options with their practical effects, the recommended option with its reason, and the task that needs the answer. The plan proceeds on the recommended option until the owner answers. Questions the owner has answered are removed from this part; 10.1 states where each answer is recorded.

## 10.1 Questions that are closed

| Question | Subject | Closed by |
|---|---|---|
| `Q-01` | Which art and sound work the owner makes by hand | Part 0, decision 10 |
| `Q-02` | How the plan implements "complete specification first" | Not asked (Part 0, decision 9). The plan stands as written in Part 0. |
| `Q-03` | Engine version | Part 0, decision 11: Godot 4.7 and godot-rust 0.5.6 |
| `Q-04` | Test computers | Part 0, decision 12: a Windows PC |
| `Q-05` | Where the automated builds run | Not asked. Default of Part 0: inside the amount GitHub includes without payment |
| `Q-08` | Music | Part 0, decision 10: the owner makes the music |
| `Q-11` | Release for macOS | Not asked. Default of Part 0: Windows only |
| `Q-15` | Which Claude subscription | Not asked. `PP1-17` reports the measured sessions per week |
| The 43 questions about game rules and 24 points of wording of 2026-12-08 | Design gaps `GD-01` to `GD-29`, the six design decisions of §21, the keys for control groups | Part 0, decisions 13 and 14; `docs/decisions/2026-12-09-form-answers.md` |

## 10.2 Questions needed later

Under decision 9 of Part 0 the owner is not asked `Q-06`, `Q-09`, `Q-10` and `Q-12`. The session that needs the answer takes the recommended option that costs nothing and records it.

**`Q-06` Who runs the server of an online match?** Needed by `PR8`. Decided with the measurements of `AL3`.
§19.6 makes the server the only authority, so a modified client cannot reveal hidden units. The GDD does not say whose computer runs the server of an online match (`GO-01`).

- (a) One player's game runs it, and Steam relays the connection [S26]. No running cost. That player's computer holds the full world, so a modified program on that computer can read hidden units.
- (b) Rented machines run every online match. The protection of §19.6 holds for every player. The cost continues for as long as the game is sold. By §19.4 a match needs at most one twentieth of a processor core. Memory is the limit, proposed at 4 GB for the largest match (`RT-03`).
- **(c) Both: matches among friends inside one player's game, ranked matches on rented machines — recommended, with the final choice in `AL3`.** Reason: §19.6 already requires one code path for every kind of match, so both cost little extra work, and the measured memory per match gives the real price before you commit.

**`Q-07` Is there a demo, and for which store event?** Needed by `PP6-07`.
You chose no public version before the full release except a demo. A game may join Steam Next Fest once, before release, with a public demo. The next dates are June 14–21, 2027 (registration until April 25, 2027) and October 2027 [S24]. Part 8 estimates the release between August 2027 and January 2028.

- **(a) Decide at `PP6-07` — recommended.** The measured speed then shows which event is 1 to 3 months before release. The event of June 2027 is earlier than the earliest release date that Part 8 gives. Reason: the event can be used once, and it is the only large public showing this plan has before release.
- (b) No demo. Risks `RB-02` and `RB-08` are then settled by the wishlist count alone.
- (c) Fix June 2027 now. The demo must be submitted by May 24, 2027, when the plan is in production at the earliest.
- (d) Fix October 2027 now.

**`Q-09` Do you publish as a private person or as a company?** Needed before the Steam application in `PR1`.
Steam requires the legal identity of the signer and a bank account in the same legal name, and onboarding takes 15 to 30 days or more [S27]. Console programs require a registered legal entity according to Godot's documentation [S29]. The plan does not know your country or tax situation and recommends no option. It recommends one step: ask an accountant before `PR1`, because the application has to carry the final legal name.

**`Q-10` Does the game keep the name "Undermine Time"?** Needed by `AL6`.
A game called "UnderMine" has been sold on Steam since 2019 and on three consoles, and "UnderMine 2" is in Early Access [S28]. No complete trademark search has been made.

- **(a) Keep the name and have a professional search trademarks before the store page opens — recommended.** Reason: the name states the two core ideas of the game, and a search before the page is public costs less than a new name after it. The search is a purchase.
- (b) Choose a new name now. This source of risk disappears. Documents and repository are renamed.
- (c) Keep the name without a search. Risk `RB-01` stays open.

**`Q-12` Where do you recruit testers?** Needed by `PP6-03`.
No public test is planned. The plan needs 2 testers for `PP6`, 4 regular testers at the start of alpha, and 50 matches between humans in `BE1` (all proposed).

- (a) People you know. The public learns nothing of the game. The number of matches is limited by their time.
- **(b) A private chat server with invitations posted in strategy-game communities — recommended.** Builds go only to people you invite. Reason: 50 matches of 1.5 to 3 hours each need more people than most personal circles supply, and automated matches cannot answer questions 1 to 5 of Part 6.
- (c) Paid testers. A purchase.

**`Q-13` Do you accept the thresholds marked "proposed"?** Needed before each measurement.
Parts 1.3, 3 and 6 contain thresholds that this plan proposed: for example 1.0 ms per tick for water and soil (`RT-01`), 4 GB per match (`RT-03`), 60 frames per second (`RT-05`), half of the test matches with an unasked undermining or rewind (`RD-01`), 60% as the highest win rate of one strategy (`RD-03`), 50 matches between humans (`RB-03`).

- **(a) Accept all as starting values — recommended.** You can change each one until its measurement runs. Reason: a threshold fixed before the measurement cannot be moved to fit the result.
- (b) Set your own values now. Please list them.

**`Q-14` Which languages does version 1.0 have?** Needed by `PP4` (file `A5`) and `BE2`.
The GDD states none. Godot supports translation files, plural forms and right-to-left text [S11].

- **(a) English only, with further languages after release, chosen from sales by country — recommended.** Reason: the rule that all text lives in translation files is built in every case, so a later language needs no code change. Each language adds a review by a speaker and layout checks.
- (b) English and further languages at release. Please list them.

## 10.3 Questions about game rules that are open

The ten contradictions that this section listed on 2026-12-07 are closed. The owner's answers of 2026-12-09 decided C1 to C6: the level sight is measured from, teams, the gate closing time, the numbers §23 lacked, trade carriers, and the room inside a tower. C7 to C10 concerned the order of §20, the dates of two technical decisions, the cost of the automated build and the engine version; Part 0 and Part 3 settle them.

What remains open is a question about a game rule in each case. The plan resolves none of them. The session that writes the file shown puts the question to the owner in the form of that file (Part 5.12), with the facts, the options by their effects in a match, and a recommended option.

| Question | Subject | File |
|---|---|---|
| `Q-GEN-018` | When the first hit of an attack lands | `U4` |
| `Q-GEN-019` | Whether a player with two time towers is eliminated when an enemy builds on the ruins of one | `S5` |
| `Q-GEN-020` | What becomes rubble where a destroyed structure stood on a surface that is not soil | `S4` |
| `Q-GEN-021` | Whether a wall segment has one count of hit points for its whole length | `S4` |
| `Q-GEN-022` | How two players agree a trade deal | `E5` |
| `GD-06` | Cost, construction time and footprint of each building type | `S1` |
| `GD-07` | Cost and duration of each research item | `P2` |
| `GD-09` | How fast a worker gathers food and timber | `E1` |
| `GD-20` | Which cells a wall segment at an angle occupies | `S3` |
| §21, design decisions | The seven entries of Part 7.1 | The file or task that Part 7.1 gives |
| §23, entries without a value | 59 entries of `spec/params.toml` have no value yet | The file that first uses each entry proposes a provisional value |

---

# SOURCES

All sources were read on 2026-12-07.

| # | Subject | Address |
|---|---|---|
| S1 | Claude Code: context size and automatic shortening of the conversation | https://code.claude.com/docs/en/model-config |
| S2 | Claude prices per token | https://platform.claude.com/docs/en/about-claude/pricing |
| S3 | Claude subscriptions and their limits | https://claude.com/pricing ; https://support.claude.com/en/articles/11145838 ; https://support.claude.com/en/articles/15424964 ; https://support.claude.com/en/articles/17728952 |
| S4 | Usage beyond a subscription's limit | https://support.claude.com/en/articles/12429409 |
| S5 | Cloud sessions | https://code.claude.com/docs/en/claude-code-on-the-web |
| S6 | Typical cost of Claude Code | https://code.claude.com/docs/en/costs |
| S7 | Godot releases and support policy | https://godotengine.org/download/archive/ ; https://docs.godotengine.org/en/stable/about/release_policy.html |
| S8 | godot-rust versions and compatibility | https://crates.io/crates/godot ; https://godot-rust.github.io/book/toolchain/compatibility.html |
| S9 | Godot on consoles | https://godotengine.org/consoles/ ; https://godotengine.org/article/godot-foundation-receives-donation-of-console-porting-technology-from-w4-games/ |
| S10 | Godot without a window | https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_dedicated_servers.html |
| S11 | Godot localization | https://docs.godotengine.org/en/stable/tutorials/i18n/localization_using_gettext.html ; https://docs.godotengine.org/en/stable/tutorials/i18n/internationalizing_games.html |
| S12 | Godot screen reader support | https://godotengine.org/releases/4.5/ ; https://docs.godotengine.org/en/stable/about/list_of_features.html |
| S13 | Crash report libraries | https://docs.sentry.io/platforms/godot/ ; https://docs.sentry.io/platforms/rust/ |
| S14 | GitHub Actions prices | https://docs.github.com/en/billing/reference/actions-runner-pricing ; https://docs.github.com/en/billing/reference/product-usage-included |
| S15 | Rust platform support | https://doc.rust-lang.org/stable/rustc/platform-support.html |
| S16 | Rust network libraries | https://crates.io/crates/quinn ; https://crates.io/crates/renet ; https://crates.io/crates/renet_steam ; https://crates.io/crates/steamworks |
| S17 | Fixed-point libraries | https://docs.rs/fixed/latest/fixed/ ; https://crates.io/crates/fixed_analytics |
| S18 | Signing of Godot exports | https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_macos.html ; https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_windows.html |
| S19 | Test add-ons for GDScript | https://github.com/bitwes/Gut ; https://github.com/godot-gdunit-labs/gdUnit4 |
| S20 | Steam fee, waiting periods, reviews | https://partner.steamgames.com/steamdirect ; https://partner.steamgames.com/doc/gettingstarted/appfee ; https://partner.steamgames.com/doc/store/releasing ; https://partner.steamgames.com/doc/store/review_process |
| S21 | Steam revenue share above $10 million | https://steamcommunity.com/groups/steamworks/announcements/detail/1697191267930157838 |
| S22 | Steam Early Access | https://partner.steamgames.com/doc/store/earlyaccess |
| S23 | Steam Playtest | https://partner.steamgames.com/doc/features/playtest |
| S24 | Steam Next Fest and store events | https://partner.steamgames.com/doc/marketing/upcoming_events/nextfest ; https://partner.steamgames.com/doc/marketing/upcoming_events |
| S25 | Steam content survey: AI disclosure, age ratings | https://partner.steamgames.com/doc/gettingstarted/contentsurvey |
| S26 | Steam multiplayer services | https://partner.steamgames.com/doc/features/multiplayer/steamdatagramrelay ; https://partner.steamgames.com/doc/features/multiplayer/matchmaking ; https://partner.steamgames.com/doc/home |
| S27 | Steam partner onboarding | https://partner.steamgames.com/doc/gettingstarted/onboarding |
| S28 | The game "UnderMine" | https://store.steampowered.com/app/656350/UnderMine/ ; https://store.steampowered.com/app/1869780/UnderMine_2/ |
| S29 | Console developer programs | https://developer.nintendo.com/the-process ; https://developer.microsoft.com/en-US/games/publish ; https://partners.playstation.net/ |
| S30 | Age ratings on consoles | https://docs.xbox.com/publishing/game-publishing/concepts/age-ratings.md ; https://developer.nintendo.com/faq |
| S31 | Epic Games Store terms | https://dev.epicgames.com/docs/epic-games-store/get-started/get-started-steps/onboarding |
| S32 | Apple Developer Program and notarization | https://developer.apple.com/support/enrollment/ ; https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution ; https://partner.steamgames.com/doc/store/application/platforms |

Two facts in this plan have no primary source and are marked unverified where they appear: Steam's share of sales below $10 million of revenue, and the result of a complete trademark search.
