# `PP2-06` — Review

## Round 1

The review agent of round 1 repeated every command of `docs/measurements/PP2-06.md` on 2026-12-11 on the same machine, at commit `9215b70` of the prototype and the report. It read the goal part of `docs/tasks/PP2-06.md` (above "## Result") and its section "Questions", which lies below the Result section; it did not read the Result section. It read the report, the five pictures, the code of `prototypes/PP2-06/`, GDD §3.1 to §3.3, §5.1 to §5.5, §6.1 to §6.5, §18.4, §18.5, §18.9 and §18.10, the glossary entries of support zone, roof, support column, collapse by undermining, tower sinking, shoring, pile site and ghost, rule W-TERRAIN.009 of `spec/W1-terrain.md`, the parameters the prototype reads, and risk `RD-09` of `PLAN.md` Part 1.3.

### How the commands were repeated

Every Godot run held the lock: `flock /home/user/measure.lock <command>`.

- `python3 prototypes/PP2-06/gen_rules.py --check`: "rules.cfg matches spec/params.toml".
- `sh prototypes/PP2-06/measure.sh`, twice. The script runs the tests and the autoplay, each under the lock. Wall time of the whole script: 31.5 s and 26.3 s.
- The five pictures, drawn into a scratch folder with the commands of `measure.sh pictures`: `PICTURE_SIZE=1920x1080 PICTURE_FRAMES=8 PICTURE_TIMEOUT=600 flock /home/user/measure.lock tools/picture/render.sh prototypes/PP2-06/shots/<shot>.tscn <scratch>/PP2-06-<name>.png`, then compared pixel by pixel with the committed files.
- The Windows export into a scratch folder: `flock /home/user/measure.lock godot --headless --path prototypes/PP2-06 --export-release "Windows Desktop" <scratch>/PP2-06.exe`, then `zip`.
- The start screen with the one-page instruction, drawn at two window sizes: `PICTURE_SIZE=1600x900` and `PICTURE_SIZE=1366x768` with `tools/picture/render.sh prototypes/PP2-06/main.tscn <scratch>/help-<size>.png`.
- Two probes of the shoring cost of the ghost (difference 1): a script `review_probe.gd` placed for the run in `prototypes/PP2-06/`, run with `flock /home/user/measure.lock godot --headless --path prototypes/PP2-06 --script res://review_probe.gd`, and deleted afterwards. It builds the map of the prototype, draws an excavation volume with the tool code, gives the order and runs the workers until no cube is left.

After the runs `git status` was clean under `prototypes/` and `docs/measurements/`.

Rule for a difference: a sentence of §6.2, §6.3, §6.5, §18.5 or §18.9 that the code does not follow, or follows differently, without the report saying so and without a question; a deterministic value that differs on repeat; a timing that differs by more than 15% from the reported value; a statement without a command or source; a game rule the prototype decided without a question; an owner step that would fail on Windows; a picture that does not show what the report says; a one-page instruction longer than one page or one that does not let a new player do the `RD-09` test.

### Machine

| Item | Report | Review | Same or different |
|---|---|---|---|
| Processor | not stated | Intel(R) Xeon(R) Processor @ 2.30GHz, 4 cores, 1 thread per core (`lscpu`) | — |
| Memory | not stated | 15 GiB (`free -h`) | — |
| Operating system | Linux | Ubuntu 24.04.5 LTS (`/etc/os-release`) | same |
| Godot | 4.7.2 | 4.7.2.stable.official.ed1daf0bf (`godot --version`) | same |

### Values

| Value | Reported | Review | Same or different |
|---|---|---|---|
| Rule copy check | rules.cfg matches spec/params.toml | same | same |
| Tests | 52 passed, 0 failed | 52 passed, 0 failed (both runs) | same |
| Autoplay: cubes of the tunnel and the volume | 10 and 16 | 10 and 16 (both runs) | same |
| Autoplay: ticks and game time to the collapse | 2787 ticks, 139 s (2 min 19 s) | 2787 ticks, 139 s (both runs) | same |
| Autoplay: cubes removed, timber used, soil piled | 26, 25, 25 | 26, 25, 25 (both runs) | same |
| Autoplay: outcome | West Tower collapsed, sank 1 level, hit points 6000 of 7000 (Stable) | same (both runs) | same |
| Autoplay: computer time | 18721 ms | 18829 ms and 19022 ms (+0.6%, +1.6%) | same |
| Pictures | five PNG files, each below 300 kB | five files, 147 to 284 kB; `base-above`, `tools` and `support-before` are the same as the committed files pixel for pixel | different for `level-multi` and `tower-after`: differences 4 and 5 |
| Windows export | exe 109 MB, zip 38,159,786 bytes | exe 109,353,424 bytes, zip 38,159,784 bytes; the export took 3 s and reported no error | same (the zip differs by 2 bytes and in SHA-256 because zip stores file times; the exe is not compared) |

### Rules traced to the code

The undermining rule of §6.5, sentence by sentence (`scripts/world.gd`):

- Support zone: footprint and a ring of `undermining.support.ring_width` cells, diagonals included; 16 columns for a 2 × 2 tower, 9 for a wall cell and for the 1-cell gate (`support_zone`). Follows.
- Roof: the top H cubes of ground below the surface the structure stands on, levels `base` to `base − H + 1`, with `base` the terrain elevation of W-TERRAIN.009 under the structure (`roof_bottom`). The same levels in every column of the zone: question 1. Follows.
- Support column: every cube from the cube below the roof down to −7 solid; one open cube anywhere there breaks it, also with solid ground between; a roof that reaches −7 leaves nothing to break (`column_supports`). Follows; the tests `test_open_cube_inside_roof_does_not_break_column`, `test_open_cube_below_roof_breaks_column`, `test_open_cube_breaks_column_with_solid_between` and `test_roof_reaching_lowest_level_cannot_be_undermined` check it.
- Collapse: checked after every removed cube and every slide, in the fixed order of the structures, repeated until no structure falls (`check_support`); one column holds the structure. Follows.
- What falls: in each column of the zone the solid cubes drop into the open cubes, the material and the rubble marks move with them, the surface sinks by the number of open cubes (`_compact_column`). Follows.
- Towers sink: by the most that a footprint cell sank; height kept; `sink × (hit points / tower.sink.damage_divisor)` lost, exact for the prototype's 7,000 hit points; destroyed when `base + height` is below the lowest terrain elevation of the cells next to the zone (question 2). Follows.
- Wall cells and the gate: each with its own zone; a collapsed one is destroyed and leaves rubble on the surface cube of its cell (`_destroy`). Follows.
- Structural state: from hit points in three bands, Stable above 2/3, Compromised from 1/3 to 2/3, Critical below 1/3, in integers; lost support does not change it. Follows. "Collapsing" is not shown: difference 3.
- Other structures on a sunk column sink with it and keep their hit points (question 3).

Digging, shoring and piles (§6.2, §6.3; `scripts/world.gd`, `scripts/crew.gd`):

- Only soil is dug; stone, metal ore and time crystal only with mining on, at the prototype's longer times; a mined cube goes to the camp. Follows, with the times listed as prototype values.
- One cube per trip at 2 cells/s (10 ticks per cell). Follows.
- Shoring: 1 timber for a removed cube with a ground cube above it, none under open sky; a worker waits without timber. Follows in the simulation. The ghost's timber does not always match: difference 1.
- Pile rule: 8 neighbours, 1 level along the grid and 2 diagonally, a slide to the lowest neighbour over the limit, fixed order, at most `soil.slide.tick_count_max` slides per update every `sim.slow_update.interval` ticks; stone, ore and crystal never slide. Follows. Columns under a structure take no part: simplification 5 of the report.
- Pile sites: difference 2.

Integer arithmetic: `world.gd`, `crew.gd`, `tools.gd` and `scenario.gd` use only `int`; floating point appears in drawing, the camera, the view hold time and the clock text. Determinism: no random numbers in the rules; dictionaries are only looked up or iterated in insertion order. Both autoplay runs gave the same values.

§18.9 (`scripts/tools.gd`, `scripts/main.gd`): tunnel width and height with the bracket keys and the unit sizes that pass (§5.5 passing rule checked for heights 1 and 2 against the table of §5.5); the level of the next point from the view; an even slope between points; excavation volume dragged on the cut level with the depth set downward by mouse or wheel; ghost with size, cubes, red and unknown cubes, cost of the known cubes only, pile site and pile; Shift adds to the queue; Escape cancels; Backspace removes the last point. Follows, except difference 1.

§18.5 (`scripts/views.gd`, `scripts/render.gd`): keys 1 to 7, U with 1 to 7, 0; several levels after 1 s of holding; the three styles; the cut level drawn with the grid; black cells for unknown geology; greyscale by elevation. Follows; what is not built and not listed: difference 3.

Windows steps: the preset "Windows Desktop" is x86_64, embeds the pck, has code signing and resource changes off. `_result_file` in `scripts/main.gd` writes `PP2-06-result.txt` into the folder of the exe (`OS.get_executable_path().get_base_dir()`), and into `user://` if that fails; after a collapse the screen shows the path. A folder unzipped on the desktop is writable, so step 5 works.

### Notes that are not differences

- The hint asks for a tunnel and then a volume. The page says that Enter alone replaces the orders and that Shift+Enter adds; it does not say that a click that confirms a volume also replaces them unless Shift is held. A player who confirms the volume while the tunnel is being dug cancels the rest of the tunnel, and the workers cannot reach the volume. The test measures such difficulties; the report could name this one so that the owner's answer can be read against it.
- `_arrive` in `scripts/crew.gd` counts a load as piled even when the site and its 8 neighbours are all at level +7 and the cube cannot be laid down; the cube is then lost, against "It cannot simply disappear" (§6.3). A plateau at +7 needs far more soil than the test digs, so this case does not arise in the test.
- The result file is written on closing only if an order was given; step 5 of "For the owner" says "If you close the program before a tower collapses, it writes the same file" without that condition.

### Differences

1. The ghost's shoring timber is lower than the timber the workers pay when they dig a cube before the cube above it in the same order. §18.9: the ghost is labelled with "its resource cost, shoring timber included (§6.2)". `compute_ghost` in `scripts/tools.gd` (lines 241 to 245) counts no timber for a cube whose ground above is removed by the same order, which holds only if the workers dig each column from the top down. The workers take the nearest cube of the order (`_find_job` in `scripts/crew.gd`) and dig the cube one level below their feet in the next column (`_adjacent_cubes`), so they remove cubes under undug cubes, and `remove_cube` then charges 1 timber (§6.2). Report value: "The ghost shows each cube ... the timber for shoring"; no statement that the timber paid can be higher. Review value: on the map of the prototype, with every cube known, an excavation volume over x 28 to 34, y 7 to 13 cut at +2: depth 2, ghost 58 cubes and timber 0, paid 1 timber; depth 3, ghost 107 cubes and timber 0, paid 14 timber (probe command above). The underground orders of the hint are not affected (each of their cubes has ground above that the order does not remove). What must change: either the workers dig the cubes of one column of an order from the top down, so that the ghost's timber is the timber paid, or the ghost and the report state that the timber can be higher; whether workers must dig from the top down is a game rule and needs a question in the task file.

2. The default pile site follows a rule that the report states only in part and that adds game rules without a question. §6.3: "By default the workers choose the pile site: the nearest place where the pile, at its full size for the job, can never cover one of the player's own buildings." Report value: "the workers take the nearest free cell 3 to 12 cells from the start of the order." Review value, from `default_pile_site` and `_pile_ok` in `scripts/crew.gd` (lines 192 to 224): (a) an order whose first cube lies more than one level below the surface of its column uses the pile site of the previous order when one exists, not the nearest cell; (b) a cell is refused if any structure, the enemy's included, stands within 3 cells of it, if a cell of the order lies within 2 cells of it, or if its surface is at +4 or higher; (c) with no cell found, the soil goes to the camp. The distances 3, 12 and 2 and the level limit are typed into `crew.gd` and are not in `proto.cfg`, although the report says the values of the prototype alone are read from `proto.cfg`. Keeping the pile away from the tunnel mouth and from enemy structures, and taking the previous site for an underground order, are game rules the GDD does not state. What must change: the report states the rule the code follows; the distances move to `proto.cfg`; the task file records a question on what the default pile site keeps clear of (the order's own mouth, enemy structures) and from where "nearest" is measured, with the option the prototype takes.

3. Parts of §18.5 and §6.5 are not built, and neither "What was built" nor the list of simplifications says so. Review value, from `scripts/render.gd`, `scripts/views.gd` and `scripts/main.gd`: (a) the surface view has no see-through ground and no switch between the settings Graded, In sight only and Off (§18.5, "See-through ground"); (b) there is no key that switches to a level view cut at the level of a selected unit, and workers cannot be selected (§18.5, "Selected units"); (c) a level view above ground (U with 1 to 7) draws the towers whole, as outlines, instead of cutting through them (§18.5, "A level view above ground cuts through towers and other structures"); (d) the structural state "Collapsing", shown while a structure falls (§6.5), is never shown; the text goes from the state of the hit points to "Destroyed" or keeps the state of a sunk tower. Report value: simplification 6 lists other features left out (fill tool, backfilling, underground walls, spies, enemy units, the pile warning) but not these. What must change: the report lists (a) to (d) as simplifications, or the prototype builds them.

4. The clock values in the pictures `PP2-06-level-multi.png` and `PP2-06-support-before.png` have no source and change on repeat. `_make_shot` in `scripts/main.gd` sets `shot_offset_ms` to 151,000 and 342,000 ms and adds the real time that passes between the start of the scene and the capture. Report value: the report says only of `PP2-06-tower-after.png` that its clock value is set by the picture script; the committed pictures show 2:31 and 5:42. Review value: the redrawn `level-multi` shows 2:32 (228 pixels differ, all in the two clock texts); `support-before` showed 5:42 again. The values 2:31, 5:42 and 6:08 also do not match the measured time of the hint's orders, 2 min 19 s, so a reader can take them for measurements of something else. What must change: the report states for every picture that its clock value is set by the picture script, and the picture script shows a fixed value that does not depend on the time the capture takes.

5. The committed picture `PP2-06-tower-after.png` was not drawn by the committed code. Report value: the committed picture shows in the status panel the line "Result written to" with no path after it. Review value: the picture drawn with the committed code has no such line, because `_update_text` in `scripts/main.gd` (lines 288 and 289) writes the line only when `result_path` is not empty, and `_write_result` writes nothing in picture mode; 9,926 pixels differ, all in the status panel (x 10 to 762, y 321 to 374). What must change: the picture is drawn again with the code that is committed, and the report says at which commit the pictures were drawn.

6. The one-page instruction does not fit in a window less than about 860 pixels high, so on a common laptop screen its first line is lost. `Hud._ready` in `scripts/hud.gd` gives the page a fixed size of 1,120 × 840 pixels centred in the window, with text at 16 pixels; `project.godot` sets no stretch mode, so nothing scales with the window, and the text does not scroll. Report value: "The game opens with the one-page instruction"; no window size is stated, and the owner's screen size is not known. Review value: drawn at 1600 × 900 the page fits; drawn at 1366 × 768 the first line, "UNDERMINE TIME — digging prototype PP2-06 ... H shows or hides this page", lies above the window, and the status line "H: instructions" lies under the page, so the page no longer shows how to close it. A maximized window on a 1366 × 768 screen is smaller still (the taskbar and the title bar take about 70 pixels), so part of the "Task." line is also lost (computed from the layout; not drawn). What must change: the page scales with the window or scrolls, the key that closes it is shown on a line that is always visible, and the report states the smallest window size at which the page was checked.

Differences: 6

### Dispositions of round 1

The correcting agent of round 1 (session `session_01BsZbzTqYej41s3Mzi2kNMk/pp2-06-fix1`) gave each difference a disposition. Every Godot run held the lock `/home/user/measure.lock`.

1. Corrected. `Crew._order_cube_above` in `scripts/crew.gd`: a worker takes a cube of an order only when no cube of the same order that is still to be removed lies above it in the same column; a removed cube stays a cell of its order, so soil that slides into it by the pile rule is dug again (§18.9, "Workers dig every soil cell in the volume"); after a collapse the cells of an order in the columns that dropped leave the order (`Crew._forget_dropped`). `compute_ghost` in `scripts/tools.gd` treats red and unknown cubes as staying when it counts ground above. Question 5 of the task file records the digging order with three options; the prototype takes option 1. New test `test_ghost_timber_equals_paid_timber` runs the review's probe: depth 2, ghost 58 cubes and 0 timber, paid 0; depth 3, ghost 107 cubes and 0 timber, paid 0 (111 cubes removed, with the soil that slid in). A third volume under the hill (cut at 0, depth 2) pays 8 against a ghost of 90, because the hill's soil slides into the dug cells before the cubes under it are dug; the test checks that the paid timber is at most the ghost's there, and the report, section "Rules followed", row "Digging order within an order", states both effects.
2. Corrected. `Crew.default_pile_site` follows question 6, option 1, recorded in the task file with three options: nearest to the first cell of the order (for an order starting more than 1 level under the surface, the previous order's site, standing for the mouth); the full-size pile of the order's soil (`World.pile_shape`) must stay below +7 and keep 1 free cell to every structure, the enemy's included, and to every cell of the order; search up to 12 cells; else the camp. The values are in `proto.cfg`, section `[pile]` (`search_radius_max`, `gap_cells`, `underground_levels`); no distance is typed into `crew.gd`. The report, row "Pile sites", states the whole rule. New test `test_default_pile_site_keeps_full_pile_clear`. The autoplay values did not change.
3. Corrected. (d) "Collapsing" is shown: a destroyed structure is drawn sinking into the ground for `view.collapse_seconds` (2.5 s, `proto.cfg`) with a label "Collapsing", and the status text shows that state (`Render.update_structures`, `Render.is_falling`, `Main._update_text`); picture `PP2-06-collapsing.png`. (c) A level view above ground now cuts through the structures and draws their levels up to the cut, solid; picture `PP2-06-cut-above.png`. (a) and (b) are not built and are listed in the report, simplification 9, with the reason: see-through ground (the prototype has no fog, so Graded and In sight only would show the same; the surface view is the setting Off) and the key to a selected unit's level (units cannot be selected; the workers take orders as one crew).
4. Corrected. `shot_offset_ms` is replaced by `shot_clock_ms`, set from `proto.cfg` section `[shot]`; `_elapsed_text` shows that value in a picture whatever time the capture takes. Clocks: `level-multi` 1:40, `support-before` 2:15, `tower-after` 2:19 (the autoplay's game time). The report states for every picture that its clock is set, and which value is measured.
5. Corrected. All pictures were drawn again with `sh prototypes/PP2-06/measure.sh pictures` (each run under the lock) from the code of the commit that holds them; the report says so. A second drawing of all seven was the same byte for byte. `tower-after` has no "Result written to" line.
6. Corrected. `Hud._layout_help` in `scripts/hud.gd` sizes the page to the window with a 12-pixel margin; the first line, which names the key H, is a fixed title above a scroll area; the text takes the largest font size from 16 to 11 pixels at which it fits, and scrolls below that. Drawn at 1366 × 698, 1366 × 768 and 1920 × 1080: the whole page shows without scrolling in all three. The report states the sizes. The page also now says that a click that confirms a volume replaces the orders unless Shift is held (first note of round 1).


## Round 2

The review agent of round 2 (session `session_01BsZbzTqYej41s3Mzi2kNMk/pp2-06-review2`) repeated every command of `docs/measurements/PP2-06.md` on 2026-12-11 at commit `57621e1` of the prototype and the report. Main had not changed these files since that commit. It read the whole task file `docs/tasks/PP2-06.md`, the Result section included, as well as the report, round 1 and its dispositions above, the seven pictures, the code of `prototypes/PP2-06/` and the correction commit `57621e1`, and GDD §6.2, §6.3, §6.5, §18.5 and §18.9. It did not read the conversation or the notes of an earlier agent.

### How the commands were repeated

Every Godot run held the lock: `flock /home/user/measure.lock <command>`.

- `sh prototypes/PP2-06/measure.sh` runs the rule copy check (`gen_rules.py --check`), the tests and the autoplay. After that, the autoplay ran twice more with `flock /home/user/measure.lock timeout 600 godot --headless --path prototypes/PP2-06 -- --autoplay`.
- The seven pictures were drawn into a scratch folder with the commands of `measure.sh pictures`: `PICTURE_SIZE=1920x1080 PICTURE_FRAMES=8 PICTURE_TIMEOUT=600 flock /home/user/measure.lock tools/picture/render.sh prototypes/PP2-06/shots/<shot>.tscn <scratch>/PP2-06-<name>.png`. Each was then compared with the committed file using `cmp`.
- The instruction page was drawn at `PICTURE_SIZE=1366x768` and `1366x698` with `tools/picture/render.sh prototypes/PP2-06/main.tscn <scratch>/help-<size>.png`.
- The Windows export went into a scratch folder: `flock /home/user/measure.lock godot --headless --path prototypes/PP2-06 --export-release "Windows Desktop" <scratch>/PP2-06.exe`, then `zip`. The zip handed to the owner was checked with `stat -c %s` and `sha256sum`, and unzipped with `unzip`.
- Two probes of the digging order ran on a copy of the project in a scratch folder. `probe.gd` draws an excavation volume with the tool code, on the prototype map with every cube known, and runs the workers as `run_crew` of the tests does, with a pile site that the player clicks. `probe2.gd` gives the orders of the hint (`Main.plan_orders`), with the tunnel's pile site clicked next to the tunnel mouth. The command was `flock /home/user/measure.lock timeout 600 godot --headless --path <scratch copy> --script res://probe.gd` (and `timeout 900` for `probe2.gd`). No file of the repository was changed.

After the runs, `git status` was clean under `prototypes/` and `docs/measurements/`.

Rule for a difference: the same as in round 1.

### Machine

| Item | Round 1 | Round 2 | Same or different |
|---|---|---|---|
| Processor | Intel(R) Xeon(R) Processor @ 2.30GHz, 4 cores | Intel(R) Xeon(R) Processor @ 2.10GHz, 4 cores, 1 thread per core (`lscpu`); the machine was started again at 05:45 UTC | different |
| Memory | 15 GiB | 15 GiB (`free -h`) | same |
| Godot | 4.7.2 | 4.7.2 | same |

### Values

| Value | Reported | Review | Same or different |
|---|---|---|---|
| Rule copy check | rules.cfg matches spec/params.toml | same | same |
| Tests | table "Tests and commands": `tests: 52 passed, 0 failed`; Tests paragraph and Result: 22 functions, 60 checks | `tests: 60 passed, 0 failed` | different in the table: difference 1 |
| Probe lines of `test_ghost_timber_equals_paid_timber` | 58/0/0/58; 107/0/0/111; 98/90/8/187 | not printed by `measure.sh` (it keeps only the lines `tests:` and `FAIL`); the checks pass | same |
| Autoplay: tunnel and volume cubes, ticks, game time | 10 and 16; 2787 ticks; 139 s | same (3 runs) | same |
| Autoplay: cubes removed, timber, soil piled, outcome | 26, 25, 25; West Tower collapsed, sank 1 level, 6000 of 7000 (Stable) | same (3 runs) | same |
| Autoplay: computer time | 19,373 to 19,658 ms | 23,581, 24,710 and 26,490 ms (+21% to +36%) | see the notes |
| Pictures | seven files, the same byte for byte when drawn twice | all seven the same byte for byte as the committed files (147,306 to 283,606 bytes) | same |
| Instruction page | fits 1366 × 698, 1366 × 768, 1920 × 1080 without scrolling | 1366 × 768 and 1366 × 698: the whole page shows on one page, with no scroll bar; the title line with "H shows or hides this page" is at the top | same |
| Windows export | exe 109,360,048 bytes, zip 38,166,244 bytes | exe 109,360,048 bytes, zip 38,166,244 bytes; the export reported no error | same (see the notes) |
| `exports/PP2-06/PP2-06-windows-2.zip` | 38,166,244 bytes, SHA-256 `aab01fa4…2722` | 38,166,244 bytes, SHA-256 `aab01fa4b2cf83183a65151972e0b3a53b2b20be61824b9f0e626103be312722`; it holds `PP2-06.exe`, the same byte for byte as `prototypes/PP2-06/build/PP2-06.exe` of the correcting agent's worktree, which was exported at 00:48 UTC. No file of `prototypes/PP2-06/` in that worktree is newer than the export. | same |

### Dispositions of round 1, checked

1. Top-down digging. `Crew._order_cube_above` and `_target_order` follow question 5, option 1. A dug cube stays a member of its order (`_dig` no longer clears `member`), and `_forget_dropped` takes the cells of collapsed columns out of the orders. `compute_ghost` counts red and unknown cubes as ground that stays. Question 5 states what the GDD says (§6.2, §18.9 with quotes), three options, each with its effect in play, and a recommended option. The test passes. Corrected, but the stated limit of option 1 is not true in every case: differences 2 and 3.
2. Default pile site. `default_pile_site` and `_pile_ok` follow question 6, option 1. The three values are read from `proto.cfg` `[pile]`, and no distance is typed into `crew.gd`. Question 6 states the GDD sentences of §6.3, three options with their effects, and a recommended option. The report row "Pile sites" states the rule the code follows. Corrected. See the note on a site reused for an underground order.
3. §18.5 and "Collapsing". "Collapsing" is shown only for a destroyed structure, during `view.collapse_seconds`, and the status text shows it (`Main._update_text`, `Render.is_falling`). This follows §6.5: "Collapsing is shown while a structure falls; in the rules it is already destroyed". A tower that sinks is not destroyed and is not shown as collapsing, which agrees with "A collapse does not destroy a tower by itself". `PP2-06-collapsing.png` shows wall cell 6 with the label and the state. `PP2-06-cut-above.png` shows the towers cut at +3. Simplification 9 lists see-through ground and the selected-unit key with their reasons. Corrected.
4. Picture clocks. `shot_clock_ms` comes from `proto.cfg` `[shot]`. The redrawn pictures are the same byte for byte, and the report marks each clock value as set. Corrected.
5. Pictures from the committed code. All seven, redrawn, are the same byte for byte. `tower-after` has no "Result written to" line. Corrected.
6. Instruction page. `Hud._layout_help` fits the page to the window, with the title line fixed at the top. The page was checked at 1366 × 768 and 1366 × 698 (above). Corrected. The page also states that a click that confirms a volume replaces the orders unless Shift is held.

### Notes that are not differences

- Computer time of the autoplay: +21% to +36% against the report. The processor of this run is not the one of the report and of round 1 (2.10 GHz against 2.30 GHz; the machine was started again before this review). Another agent's measurement waited for the lock between the runs. The time is not a threshold value. At 8.5 to 9.5 ms per tick on average, the report's conclusion still holds: the time per tick stays far below the 50 ms of a tick at 20 ticks per second. The report could name the processor its timing was measured on.
- The exported exe differs from the exe in the zip in 20 bytes near its end, inside the embedded pck (a resource identifier and the pck's file hashes). Its size is the same. A Godot export is not reproducible byte for byte, so the zip cannot be checked by a new export. The zip holds the exe exported in the correcting agent's worktree after the last change to the code.
- An order that starts more than 1 level under the surface reuses the previous order's site, and the code does not check the full-size pile of the two orders together against the gap of question 6. In the hint, the default site (7, 9) takes 25 cubes and nothing slides back (26 cubes removed). The report states the reuse.
- The instruction page is 1,120 pixels wide at both sizes checked. The status panel at the top left shows beside it, and faintly through it. The text stays readable.
- The `measure.sh` default run does not print the probe lines that the report quotes from `test_ghost_timber_equals_paid_timber`. They show only in the full test output.

### Differences

1. The table "Tests and commands" of the report gives an old test count. Report value: row `sh prototypes/PP2-06/measure.sh`, result "`tests: 52 passed, 0 failed`". Review value: `tests: 60 passed, 0 failed`, which agrees with the report's own Tests paragraph (22 test functions, 60 checks) and with the Result section. Command: `sh prototypes/PP2-06/measure.sh`.
   Disposition proposal: change the row to "`tests: 60 passed, 0 failed`".

2. The timber paid can be far higher than the ghost's timber, against what the report and question 5 state. §18.9: the ghost is labelled with "its resource cost, shoring timber included (§6.2)". Report value, row "Digging order within an order": "the timber paid equals the ghost's, except that ground above a cube can slide away into a dug cell before the cube is dug, which lowers the timber paid". Question 5, option 1, names only the effect that lowers the timber. The Result section says the ghost's timber "is the most paid for a volume under the hill". Review value, from `probe.gd`: a volume on flat ground, x 15 to 19, y 5 to 9, cut at 0, with every cube under open sky, has a ghost of 50 cubes and 0 timber. With the pile site that the workers choose, it paid 0 timber and removed 69 cubes. With a pile site that the player clicks at (20, 7), next to the volume, it paid all 300 timber and removed 2,684 cubes, and after 1,200 s of game time the order was not done. With a site at (21, 7), one cell away, the result was 300 timber and 2,738 cubes, not done. A volume of 3 × 3 × 1 (x 15 to 17, y 5 to 7) with the site at (18, 6) has a ghost of 9 cubes and 0 timber; it paid 92 timber and removed 400 cubes. The cause: soil from the pile slides onto an order column above its top order cube. That cube then has ground above it, which the order does not remove, and pays 1 timber (§6.2). Simplification 10 names the repeated digging but not the timber. The comment in `compute_ghost` ("unless soil slides onto the column while the order is dug") says that the timber can rise, but the report does not.
   Disposition proposal: the report (row "Digging order within an order", simplification 10, the Tests paragraph) and the effect text of question 5, option 1, state that soil sliding onto an order's columns from a pile the player places next to the order raises the timber paid above the ghost's, with the probe values above. The "paid ≤ ghost" claim is limited to the default pile site. If the correction of difference 3 keeps clicked piles away from the order, the statement can say so instead.

3. Since the correction of round 1, a pile site that the player clicks next to the tunnel mouth stops the `RD-09` test: the orders of the hint never end and the tower never collapses. The correction keeps a dug cube as a cell of its order, so soil that slides into it is dug again (§18.9, "Workers dig every soil cell in the volume"). Before the correction, `_dig` took the cube out of the order, and an order ended once each cell had been dug once. Review value, from `probe2.gd`: the hint's orders, with the default site (7, 9), collapse the west tower after 2,787 ticks (26 cubes, 25 timber), as the autoplay does. With the tunnel's pile site clicked on a cell next to the mouth (10, 12), at (10, 11), (11, 12) or (9, 12), no structure collapsed in 24,000 ticks (1,200 s of game time, twice the 10 minutes of `RD-09`). The workers removed 536 to 541 cubes, and both orders were still open: the pile slides back into the mouth, and the workers carry the same soil back and forth. The instruction page says only "P pile site: click the cell where the dug soil goes". Simplification 10 says the workers dig the same soil again "for as long as the order lasts", but not that the order then never ends. None of this is stated where the owner reads it (section "For the owner", the instruction page). An owner who clicks a site beside the mouth, which §6.3 offers ("The player can instead click a pile site"), fails the test because of the prototype, not because of the views and tools that `RD-09` measures.
   Disposition proposal: make a clicked pile site unable to feed soil back into its own order. Either the P tool shows a site red when its full-size pile (`World.pile_shape`) would come within `pile.gap_cells` of a cell of the order, in the same way as for the default site, or a cell that has been dug once leaves the order again when the soil that slides into it comes from the order's own pile. Whether a clicked site next to the dig is refused, warned or allowed is a game rule (§6.3 provides a warning only for the player's own buildings). It becomes question 7 of the task file, with the options and their effects, and the prototype takes the recommended option. The instruction page and "For the owner" state the outcome. A test runs the hint with a clicked site next to the mouth and checks that the tower collapses.

Differences: 3
