# Godot development guide

This guide fixes which code runs in Godot and which runs in Rust, states what each layer may contain, and lists the checks a change must pass. It applies to every change under `godot/` and `crates/`. Where it differs from a generic Godot or hex-voxel guide, the GDD governs: §19 for the engine and code layout, §3.2 for cells and levels, §18.5 for underground views.

Terms used below:

- **Sim**: `crates/sim`, the Rust crate that holds every game rule (§19.3).
- **Server**: `crates/server`, the headless program that runs the sim, receives commands and sends each player a view (§19.3).
- **View**: the part of the world that one player sees, as the server sends it (§19.6).
- **Bridge**: `crates/godot-bridge`, the Rust library that Godot loads. It connects Godot to the server (§19.3).
- **Command**: a player's order, stamped with the tick at which the server applies it (§19.4).

## 1. Pinned versions and license

| Item | Value | Where it is pinned |
|---|---|---|
| Rust | 1.97.0 | `rust-toolchain.toml` |
| Godot | 4.7.2-stable, with export templates | `tools/setup.sh`; `docs/decisions/2026-12-07-pinned-versions.md` |
| godot-rust (gdext) | 0.5.6, feature `api-4-7` | `Cargo.toml` |

Consequence: an addon enters the project only after its supported Godot version is checked against 4.7.2. The addon versions in section 7 target different Godot releases, so each one needs this check.

Godot is released under the MIT license (godotengine.org/license). A redistributed build must include Godot's copyright notice and license text. Consequence: the export package carries that notice.

## 2. Which layer decides what

The sim decides every outcome. Godot draws views and converts input into commands. Godot never decides an outcome, so a modified client cannot change a result or read data outside its view (§19.2, §19.6).

Consequences:

- A number that decides an outcome (a range, cost, damage value or timer) is written in `spec/params.toml` and read by the sim. It is never typed into a scene or a GDScript file (§19.3; CLAUDE.md rule 5).
- Movement, pathing, mining jobs, combat and water flow are sim code (§19.1).
- Godot's pathfinding classes must not decide a unit's route. `AStarGrid2D` works only on 2D grids (Godot class reference). `AStar3D` works on `Vector3` points, whose components are floating-point numbers, and §19.4 forbids floating-point numbers in rules. A route shown to the player is requested from the sim.
- Vertical movement uses ramps (§6.4) and tunnels (§6.1). Ladders are not terrain: a ladder exists only as the climbing mode of a siege brute (§5.6). A design that places ladders on the grid contradicts §5.6.

## 3. Language rules

- `crates/sim` and `crates/protocol`: Rust without the standard library. `crates/sim` also uses no floating-point type, no hash map and no changeable static value. The build fails when one appears (CLAUDE.md rule 6; `.github/workflows/workspace.yml`).
- `godot/`: GDScript for scene logic only, such as choosing a mesh, playing an animation or opening a panel (§19.3). Type every variable and function signature:

  ```gdscript
  var selected_count: int = 0
  func select_unit(unit_id: int) -> void:
  ```

  Typing does not make a rule legal in GDScript. §19.3 still decides where a rule lives.
- Signals connect nodes inside `godot/`. Custom Resources hold presentation data: mesh references, colours, icon paths. A Resource that holds a cost, range or speed breaks §19.3.
- A GDScript Dictionary is acceptable for presentation. Hash-based collections are forbidden in the sim, whose iteration order must be fixed (§19.4, "Ordered collections only").

## 4. Terrain representation and drawing

The grid is square. §3.2: "square columns of the map, each split into the 15 levels of §3.1." Terrain elevation runs from −7 to +7 (§3.1). A cell is about 2.27 m wide and a level about 1.4 m tall, so a level is 1/φ ≈ 0.618 of a cell's width (§3.2, provisional). Hexagons appear only as symbols, such as the black hexagon of the combining center and the hexagonal outline of a balanced unit's symbol (§18.2).

Consequence: every cell count, every speed in cells per second (§10.5) and every slope rule (one level per cell, §6.3) assumes square cells. A hex grid changes all of them. It requires a GDD change under the change procedure in CLAUDE.md, so no hex addon enters the project while §3.2 states square cells.

Each cell holds, per level (§3.2): material; deposit size for resource materials; water volume; structural support; occupancy; and each player's map state (black, fog or visible). A surface cell also holds fertility, timber stock and surface condition.

Materials are soil, stone, metal ore, time crystal, spoil and open space (§3.2, §6.2). The block IDs of the earlier post map as follows:

| Earlier ID | GDD material | Note |
|---|---|---|
| 0 Air | open space | |
| 1 Dirt | soil | Displaced material is spoil, a separate material (§6.3). |
| 2 Stone | stone | Mined, not dug (§6.2). |
| 3 Ore | metal ore | Time crystal is a separate material and is also mined (§6.2). |

Storage: the sim keeps one value per (column, level) pair in flat arrays. The sim has no Godot objects, so it creates no node per cell (§19.3).

Chunks are presentation only. Group columns into square blocks of `CHUNK_COLUMNS` columns per side and build one mesh per block. Integer division in GDScript discards the fractional part (Godot int class reference), so −1 ÷ 16 gives 0 and places column −1 in block 0. Convert a coordinate with `floori(float(x) / float(CHUNK_COLUMNS))` in GDScript and with `x.div_euclid(CHUNK_COLUMNS)` in Rust, which rounds toward negative infinity.

Rebuild rule: when a cell changes, rebuild its block and each neighboring block that shares a border cell with it. A drawn face or surface at a block border depends on the cell across that border.

Drawing: Godot draws terrain smoothed. The simulation stays discrete (§3.2). The earlier post's per-face culling rule (emit a face only when the neighbor on that side is air) applies to any face the mesh builder emits. A smoothed surface is not a set of cube faces, so the mesh method is a Phase 1 choice (§20).

Level views (§18.5): the number keys 1 to 7 cut the world at levels −1 to −7; holding U with 1 to 7 cuts above ground; 0 returns to the surface view. Three styles exist: cut with faded depth (default), cut level only, and all levels. The earlier post used PageUp, PageDown and the mouse wheel. The wheel sets depth in the excavation-volume tool (§18.9), and §18.5 makes every key rebindable. Keep the §18.5 keys as the defaults.

Implementation: a cut is presentation state. Apply it by hiding or clipping meshes above the cut. Changing the cut neither rebuilds meshes nor changes sim state. A cut cannot reveal fogged cells, because the view omits them (§18.5, "Every view obeys sight").

## 5. Excavation and jobs

- Workers dig soil, farmland, spoil and fill. Stone, ore and crystal are mined only (§6.2). Mining applies to a volume only when the player turns mining on for that order (§18.9).
- Long walls, tunnels and excavation volumes are ordered as shapes, not as cell lists (§18.9). The shape is one command, and the sim expands it into jobs. Shift adds a shape to the end of the worker queue; Escape cancels (§18.9).
- The sim defines the order in which workers claim jobs. §19.4 requires simultaneous commands to resolve in a fixed order by player and arrival, so the claim order must depend only on the state, never on client timing.
- Excavated material is deposited, never deleted (§6.3). Piles slide until no cell exceeds its neighbor by more than one level (provisional). A pile that covers a building collapses it (§6.3, §6.5). A job system that discards material breaks this conservation rule.

## 6. Checklist for a new sim system

1. The rule is in `GDD.md` with its § number. If the rule is missing or contradicts another, record a question in `spec/questions.md` (CLAUDE.md, change procedure).
2. Every number the rule uses is in `spec/params.toml`.
3. Arithmetic uses fixed-point numbers, with no floating-point type (§19.4).
4. Collections are ordered, and iteration order is fixed (§19.4).
5. The system's state is part of the reversible world state (§19.5). A system added without it cannot be rewound.
6. Every function that implements a rule, and every test, cites the rule identifier, for example `W-WATER.014` (CLAUDE.md rule 4).
7. The checks are `cargo test --workspace --release --locked` and `cargo build --release --locked --package sim --package protocol --target aarch64-unknown-none`, the build without the standard library (§19.7). CI runs both on every push to `main` (`.github/workflows/workspace.yml`).

## 7. Addons and libraries from the earlier post

Status key: "checked" means confirmed in this session from the Godot asset library, a GitHub listing or a search result. "Unverified" means not confirmed. Source links are in section 10.

| Name | Checked facts | Fit with this project |
|---|---|---|
| Godot RTS Advanced Lite | Asset library entry v0.3.0, MIT, targets Godot 4.7, typed GDScript, team relations, Compatibility renderer. Its AGENTS.md and llms.txt files: unverified; the search found neither. | Reference for selection and UI. Its game logic is GDScript, which §19.3 forbids for rules. |
| Open RTS (godot-open-rts) | Repository `williamsokol/godot-open-rts` exists. Its contents: unverified. A different project named Open RTS exists on itch.io. | Reference only. Name the repository, not the title, when citing it. |
| RTS Entity Controller | Unverified. | Movement and combat rules belong in the sim, so no addon of this kind fits. |
| HexGrid (David-Bambi) | Asset library v1.0.1, MIT, Godot 4.5, installs as `addons/hex_grid/`. Its hex math and pathfinding: unverified. | Does not fit: the grid is square (§3.2). |
| godot-gdhexgrid (romlok) | Named as the source of the hex code in a Godot tileset demo. Its API and flat-top support: unverified. | Does not fit: the grid is square. |
| godot-hex-map (dmlary) | A third-party index describes it as a GDExtension for hex 3D maps in Godot 4. The repository was not opened. | Does not fit: hex geometry, and a native library (see the last row). |
| Hex Strategy Map | Asset library 5136, Godot 4.6 or later, pure GDScript, offset and cube coordinates, Dijkstra and A*, line of sight. | Does not fit the rules. Keep it out unless §3.2 changes. |
| Beehave | MIT. The Godot 4.x branch is Beehave 2.x. v2.9.3 targets Godot 4.7 per its release notes; the asset library lists 2.9.2. Implementation language: unverified. | Behavior trees for presentation. An AI that decides outcomes belongs in the sim. |
| LimboAI | MIT. Behavior trees and hierarchical state machines. A C++ plugin. Asset library 1.8.1 for Godot 4.6 or later. | Native library. §19.8 states that a console may not load libraries at runtime, so a native addon adds a console-port risk. |

Decision: this guide adopts no addon. An addon enters `godot/` only after its Godot version is checked against 4.7.2 and its role is presentation.

## 8. Repository rules

- The repository already has an agent rules file: `CLAUDE.md` (task start, claim rule, commit rule, writing rule). A second file such as AGENTS.md would duplicate it and split the rules. Do not add one.
- Git: commit and merge into `main`, then push `main`. Never open a pull request (CLAUDE.md). Commit each step whose check passes, so that `git revert` of one commit undoes one step.
- Checks: T (the automated build passes on `main` after the push), R (a review found no open difference), O (the owner has looked at the result) (CLAUDE.md rule 7). An editor bridge through the Model Context Protocol is not one of these checks. Adding one changes the process and needs a record in `docs/decisions/`.
- Build the bridge before opening the Godot project: `cargo build --release -p godot-bridge`. `godot/undermine_time.gdextension` loads the release build of the bridge for both debug and release Godot builds, so the release build must exist.
- `godot/.godot/` is the editor's import cache and is ignored by `godot/.gitignore`.
- Reviewability: `.tscn` scenes are text and reviewable. Binary `.scn` scenes are not (Godot TSCN file format reference). Images, audio and binary models are not reviewable as text, so a review names them by path. Resource files (`.tres`) are text in Godot 4: unverified in this session.

## 9. Open point for the owner

Record in `spec/questions.md` and do not decide in code: where computer-player decisions run. §19.1 lists the server's and the sim's duties, and computer-player decisions appear in neither list (§5.8 describes a computer player that takes over a surrendered player's units). Recommended option: run them in the sim, so that they are tested, replayed and rewound like every other decision.

## 10. Sources

- Godot class reference, AStarGrid2D (2D grids): https://docs.godotengine.org/en/4.2/classes/class_astargrid2d.html
- Godot class reference, int (division discards the fraction; `-5 % 3` is `-2`): https://docs.godotengine.org/en/4.1/classes/class_int.html
- Godot TSCN file format (text scenes, compared with binary SCN): https://docs.godotengine.org/en/stable/engine_details/file_formats/tscn.html
- Godot license (MIT): https://godotengine.org/license/
- RTS Advanced Lite, asset library and GitHub: https://github.com/openclawaimac/godot-rts-advanced-lite
- Open RTS repository: https://github.com/williamsokol/godot-open-rts
- HexGrid repository: https://github.com/David-Bambi/godot-hexgrid
- godot-gdhexgrid, named in a tileset demo: https://github.com/db0/godot-hexgrid_tileset_demo
- godot-hex-map repository (from a third-party index, not opened): https://github.com/dmlary/godot-hex-map
- Hex Strategy Map, asset library: https://www.godotengine.org/asset-library/asset/5136
- Beehave repository and releases: https://github.com/bitbrain/beehave
- LimboAI repository: https://github.com/limbonaut/limboai
- LimboAI, asset library: https://godotengine.org/asset-library/asset/4852
