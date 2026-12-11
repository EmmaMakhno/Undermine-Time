# `PP2-04` — Review

## Round 1

The review agent of round 1 repeated every command of `docs/measurements/PP2-04.md` on 2026-12-10 and 2026-12-11 on the same machine, at commit `8574c26` of the prototype and the report. It read the goal part of `docs/tasks/PP2-04.md` and its section "Questions", the report, the five pictures, the code in `prototypes/PP2-04/`, GDD §3.2, §10.6, §18.4 and §18.5, and `PLAN.md` risk `RT-05` and Part 0 item 12. It did not read the rest of the Result section of the task file.

### How the commands were repeated

- `sh prototypes/PP2-04/measure.sh`. The script checks `rules.cfg` against `spec/params.toml` ("rules.cfg matches spec/params.toml"), imports the project, runs the measurement without a window and then the benchmark under `xvfb-run` at 1920 × 1080, each under `flock /home/user/measure.lock`. Exit code 0. Stamp of the new files: `20261210-224136`.
- The measurement without a window was run a second time, alone: `flock /home/user/measure.lock godot --headless --path prototypes/PP2-04 -- --measure --out=<scratch>/measure-repeat.txt`.
- The five pictures: the loop of `measure.sh pictures`, with the output path changed to a scratch folder: `PICTURE_SIZE=1920x1080 PICTURE_FRAMES=8 PICTURE_TIMEOUT=600 flock /home/user/measure.lock tools/picture/render.sh prototypes/PP2-04/shots/<shot>.tscn <scratch>/PP2-04-<name>.png`. All five exit with code 0.
- Two pictures for this review only (difference 5): two entries were added for a short time to `SHOTS` in `scripts/main.gd` (camera at cell (122, 127), turn 0, tilt 1.35, distance 70, level view cut at −2; the second with key M, map states off) and drawn with `render.sh` in the same way. `main.gd` was then restored with `git checkout`.
- The Windows export: `flock /home/user/measure.lock godot --headless --path prototypes/PP2-04 --export-release "Windows Desktop" <scratch>/terrain-view.exe`. Exit code 0 in 11.7 s.
- The new files of `results/` and of the scratch folder were compared with the committed files. Afterwards the new files of `results/` were deleted; `git status` is clean under `prototypes/` and `docs/measurements/`.
- `lscpu`, `free -h` and `/etc/os-release` were run for the machine description.

Rule for a difference: a deterministic value (a count of chunks, triangles, cubes or levels; a pass or fail) differs at all; a timing differs by more than 15% from the reported value, or its pass or fail against a threshold changes. This machine draws in software, so frame rates are compared only with the report's own numbers of this machine. A statement without a command or source; a view or drawing rule of §3.2, §10.6, §18.4 or §18.5 that the prototype states it follows but does not, or leaves out without saying so; a game rule decided without a question; an owner step that would fail on Windows; a picture that does not show what the report says.

### Machine

| Item | Report | Review | Same or different |
|---|---|---|---|
| Processor | Intel(R) Xeon(R) Processor @ 2.30GHz, 4 logical processors | same (`lscpu`, benchmark file) | same |
| Graphics | Mesa llvmpipe (LLVM 20.1.2, 256 bits), OpenGL 4.5 Core, Mesa 25.2.8 | same (benchmark file) | same |
| Memory | 15.71 GiB | 15.71 GiB (benchmark file); `free -h`: 15Gi | same |
| Operating system | Ubuntu 24.04.5 LTS | same | same |
| Screen | virtual X screen 1920 × 1080 | "full screen on a 1920 x 1080 screen", drawn size 1920 × 1080 | same |
| Godot | 4.7.2-stable (official), `gl_compatibility` | same | same |

### Values of the table "Values beside thresholds"

Measurement without a window: run 1 is the run of `measure.sh`, run 2 the run alone. Benchmark: the run of `measure.sh`.

| Value | Reported | Review | Same or different |
|---|---|---|---|
| Frames per second, mean | 10.0, below 60 | 9.1, below 60 | same (−9%; fail unchanged) |
| Frames per second, 1% low | 4.8, below 60 | 4.4, below 60 | same (−8%) |
| Frames per second, lowest | 4.5 | 4.2 | same (−7%) |
| Slowest and fastest parts of the route | 6.4 and 5.6 (whole map), 14.0 (cut −3) | 5.9 and 5.1, 13.2 | same (−8%, −9%, −6%) |
| Rebuild of one changed chunk, one thread, mean and longest | 4.84 ms, 7.71 ms (458 chunks) | run 1: 7.03 ms, 10.09 ms; run 2: 5.10 ms, 9.42 ms (458 chunks) | different (mean +45% in run 1; longest +31% and +22%), difference 1 |
| Rebuild of all chunks one dug cube changes, mean, 95th percentile, longest | 5.54, 9.85, 12.63 ms (400 cubes) | run 1: 8.04, 14.66, 18.05 ms; run 2: 5.84, 10.62, 17.90 ms | different (longest +43% and +42%; run 1 mean +45%), difference 1 |
| Chunks changed per dug cube | 1.15 mean, 2 most | 1.15, 2 (both runs) | same |
| Time from a change to the rebuilt chunk on screen | 107 ms mean, 209 ms longest | 117.56 ms, 236.30 ms | same (+10%, +13%) |
| All 256 chunks at start-up, one thread and worker threads | 1,246 ms, 1,255 ms | run 1: 1,232 ms, 1,240 ms; run 2: 1,508 ms, 1,240 ms | same in run 1; run 2 one thread +21%, see difference 1 |
| Generation of the map | 994 ms | 1,002 ms; 995 ms | same |
| Ground triangles, start and after the benchmark | 663,300; 668,140 | 663,300; 667,988 | start same; the end value depends on the number of cubes dug in 60 s (605 against 588), so it is not deterministic |
| Water update on a worker thread, mean and longest | 1.14 ms, 3.88 ms; below 50 ms | 1.36 ms, 3.58 ms; below 50 ms | mean +19%, difference 2; threshold, difference 4 |
| Sight update on the main thread, mean and longest | 0.40 ms, 3.01 ms | 0.46 ms, 1.73 ms | longest −43%, difference 2; mean +15.0%, same |
| Memory of the process, no window | 139.6 MiB | 140.2 MiB (both runs) | same |
| Memory of the process, benchmark; video memory | 516.7 MiB; 38.5 MiB | 519.1 MiB; 38.5 MiB | same |

### Pictures

The five pictures drawn again were compared pixel by pixel with the committed pictures, without the text box at the bottom (rows 0 to 979). In four pictures no pixel differs by more than 15 of 255 grey steps; in `PP2-04-smooth-close.png` 0.02% of the pixels do. Each picture shows what the report says: the whole map with both bases, the tunnels and the black area beyond 330 cells; the smoothed ground close up beside the pond; see-through ground with the tunnels under your base; a level view cut at −3 with the tunnel of excavator A under the outlines of the enemy base; water in the pond and the stream. Same.

### Windows build and owner steps

- Export preset `Windows Desktop`: x86_64, `binary_format/embed_pck=true`, `codesign/enable=false`, `application/modify_resources=false` (no rcedit), `rules.cfg` and `proto.cfg` included. The export of the review gives `terrain-view.exe` of 109,363,896 bytes, the same size as the `terrain-view.exe` in `exports/PP2-04/terrain-view-PP2-04.zip` (SHA-256 of the zip: `b8f891f1966edb9a4da0b192505f5fb1ff25a12db2154db907536ab6fa775e02`). The SHA-256 of the two exe files differs; the pack holds the import caches of each export run. The zip holds `terrain-view.exe` and `run-benchmark.bat`, the names the owner steps use.
- `run-benchmark.bat`: `cd /d "%~dp0"`, then `"%~dp0terrain-view.exe" -- --bench`. `main.gd` reads `--bench` from the user arguments. A batch file waits for a program it starts, so `dir /b terrain-view-bench-*.txt` runs after the program has closed. Without `--quit` the program waits 15 s after the run and closes, as step 2 says. The file has Unix line ends; `cmd.exe` runs such a file correctly when it has no labels, and this one has none.
- Result file: in an exported build (`OS.has_feature("template")`) `bench.gd` writes `terrain-view-bench-<date>-<time>.txt` beside the exe, with `:` and `-` removed from the time, which is a valid Windows file name. If the folder cannot be written, it falls back to `user://` and shows that path on screen. Pass.
- Step 1 refers to a link that does not exist: difference 9.

### Notes that are not differences

- The report says the rebuild "takes 5.5 ms mean and 12.6 ms at most, on a worker thread". `measure.gd` measures this rebuild on the main thread ("rebuilt on this thread"); in the running program the same work runs on a worker thread. The report could say that the time was measured on one thread.
- On a screen smaller than 1920 × 1080 the benchmark opens a borderless window of 1920 × 1080 that is larger than the screen. The result file records the drawn size and the window, so the owner's result can be read correctly. The report could tell the owner that the screen should be at least 1920 × 1080.
- In `PP2-04-smooth-close.png` and `PP2-04-water.png` the edge of the pond is drawn as a row of spikes. The pond floor falls by 2 levels within one cell at its edge, and the surface nets method places one vertex per group of 2 × 2 × 2 cubes, which cannot make a smooth slope of 2 levels per cell. The report could say how steps of 2 or more levels per cell are drawn, because the owner will see them.

### Differences

1. Chunk rebuild times without a window. The report says one changed chunk 4.84 ms mean and 7.71 ms longest; all chunks of one dug cube 5.54 ms mean, 9.85 ms 95th percentile, 12.63 ms longest; and in section "Machines": "repeated runs on this machine differed by about 5% for the chunk rebuild times". The review found, in two runs, one chunk 7.03 and 5.10 ms mean, 10.09 and 9.42 ms longest; all chunks of one dug cube 8.04 and 5.84 ms mean, 14.66 and 10.62 ms 95th percentile, 18.05 and 17.90 ms longest; all 256 chunks on one thread 1,232 and 1,508 ms. The longest rebuild per dug cube is 42% to 43% above the report in both runs, and the means of run 1 are 45% above. The spread between runs is up to 38%, not about 5%. Command: `flock /home/user/measure.lock godot --headless --path prototypes/PP2-04 -- --measure --out=<file>`. What must change: run the measurement several times, report the mean of the runs and their range for each timing, and replace the statement "about 5%" by the measured spread.
2. Water and sight timings of the benchmark. The report says water update 1.14 ms mean and sight update 3.01 ms longest. The review found 1.36 ms (+19%) and 1.73 ms (−43%). Neither has a threshold that changes. Command: the benchmark of `measure.sh`. What must change: as in difference 1, the mean and range of several benchmark runs.
3. Statement without a source. Section "Machines" says "4.65 and 4.84 ms per chunk in two runs". Only the run with 4.84 ms has a file in `prototypes/PP2-04/results/`; the run with 4.65 ms has no file and no stamp. What must change: commit the file of every run the report cites, or remove the value.
4. Threshold of the water update. The table gives "50 ms (one update interval of 0.2 s)". One update interval is `sim.slow_update.interval` / `sim.tick.rate` = 4 / 20 s = 0.2 s = 200 ms; 50 ms is one tick (1 / 20 s). The value and its explanation disagree, and no source gives either as a threshold for the time of one water update. What must change: state which time the update must fit in and why (one tick of 50 ms, or one update interval of 200 ms), with its source, or mark the row "none".
5. Black underground cubes show their shape in a level view. §18.5: "Every view obeys sight (§10.6): it never shows a cell, unit or material that the player's map state hides", and the cut level draws a black cell as "a plain dark fill, the same for every material". The report says "Black is drawn as a plain dark fill. The enemy tunnel stays black until seen." In `shaders/cap.gdshader` every open cube (`MAT_OPEN` or `MAT_DUG`) is discarded whatever its map state, while black solid cubes are drawn with grid lines; the ground mesh is built from all cubes, whatever their map state. So a black tunnel of the enemy shows as a path without grid lines in the cut level. Review picture: cut at −2 at cell (122, 127) under your base, with map states (`review_e.png`), shows the path of excavator E's tunnel across your base as a band without grid lines; the same view with key M (`review_e_all.png`) shows that tunnel at the same place. The same holds for fog: §10.6 shows fogged terrain "as it was when last seen", but the prototype draws the current cubes, so a cube dug by the enemy in a fogged area changes the drawn ground at once. What must change: draw black cubes of the cut level, and the ground of black cubes, the same whether they are solid or open (and draw fogged cubes as last seen), or state in the report that the prototype draws the shape of black and fogged cubes and that this breaks §18.5 and §10.6.
6. Units on hidden levels are drawn in the styles "cut level only" and "several levels at once". §18.5: "Cut level only: the cut level and nothing else"; several levels: "Every other level is hidden entirely". `shaders/object.gdshader` discards only fragments above `cut_top`; units below the cut level, for example an excavator at −5 in a cut at −3 with "cut level only", or at −6 while levels −2, −3 and −4 are shown, are still drawn. In the several-levels view below ground, `views.gd` also draws the surface buildings as outlines (`mode == 2 and under`), although the surface is not a shown level; the report names outlines only for the cut with faded depth. Found by reading the code; no command. What must change: hide objects whose level is not shown in these two styles, or state the deviation in the report.
7. Underground sight differs from §10.6 without a question or a statement. §10.6: an observer sees a cell when "the straight line between them is not blocked", out to \(R_0+h\), where each level the observer stands above the ground it looks at adds one cell. `World.update_sight` searches through open cubes from the observer, so sight follows a tunnel around bends, which a straight line cannot; and it counts each level of height difference against the radius (`dd.y` in the distance), which shortens sight downward where §10.6 lengthens it. The report says only "sight goes through open space only, 5 cells". What the player sees underground decides which cubes are black, fog or visible, and so what the level views and see-through ground show. What must change: follow §10.6, or record the rule the prototype uses as a question in the task file and state it in the report.
8. Items of §18.5 left out without saying so. §18.5 lists what the level view shows: tunnel connections, underground walls, water levels, flooded passages, foundations, excavated support areas; and a visible cell shows "any deposit". The prototype has no underground walls, foundations, excavated support areas or deposits, and no prospecting (§18.5, cells up to 2 cells away). The report does not say that these are left out. What must change: list in the report what of §18.5 the prototype does not draw, so the owner does not judge `RT-05` on a level view that lacks them without knowing.
9. Owner step 1 fails. It says "Download `terrain-view-PP2-04.zip` (see the task file `docs/tasks/PP2-04.md`, section Result, for the link)". The prerelease was refused (defect line of `PP2-04` in `STATUS.md`), so there is no download link; the zip lies at `/home/user/Undermine-Time/exports/PP2-04/` outside git and reaches the owner another way. What must change: step 1 states how the owner receives the zip, with its name, size and SHA-256 (`b8f891f1966edb9a4da0b192505f5fb1ff25a12db2154db907536ab6fa775e02`), without a link that does not exist.

Differences: 9

### Dispositions of round 1

The correction session of 2026-12-11 gave each difference a disposition. Runs after the correction: `measure.sh` 3 times (stamps `20261211-003556`, `20261211-003735`, `20261211-003924` in `prototypes/PP2-04/results/`); `measure.sh pictures` once; `python3 prototypes/PP2-04/summarize.py` prints every run with mean and range.

1. Chunk rebuild times without a window.
   Disposition: Corrected (timing noise; the code of the chunk rebuild did not change). The measurement without a window was run 3 more times under the lock. The report and the Result section now give each timing as the mean of 6 runs (the run before round 1, the 2 runs of the review, 3 new runs) with the smallest and largest run: one chunk 5.29 ms mean (runs 4.77 to 7.03), longest 8.82 ms (6.54 to 12.08); all chunks of one dug cube 6.05 ms (5.46 to 8.04), 95th percentile 10.88 ms (9.65 to 14.66), longest 14.97 ms (11.87 to 18.05); all 256 chunks on one thread 1,276 ms (1,216 to 1,508). The statement "about 5%" was replaced by the measured spread: the one-chunk mean of the largest run is 47% above that of the smallest. The rebuild is now stated as measured on one thread (note of the review).
2. Water and sight timings of the benchmark.
   Disposition: Corrected. The benchmark was run 3 more times; the report gives the mean of 5 runs with the range: water update 1.19 ms mean (1.08 to 1.36), longest 4.22 ms (2.61 to 5.73). The sight search changed with difference 7 and now runs on a worker thread; its values are given for the 3 new runs only (search 2.60 ms mean, 2.50 to 2.68; applied on the main thread 0.34 ms, 0.29 to 0.37), and the old values of the report and of the review are listed beside them as values of the old code.
3. Statement without a source ("4.65 ms").
   Disposition: Corrected. The value 4.65 ms was removed; it had no file. Every value of the report now comes from a file in `prototypes/PP2-04/results/` or from the review's table of round 1.
4. Threshold of the water update.
   Disposition: Corrected. The row now names 50 ms as the length of one tick, from `sim.tick.rate` = 20 ticks per second (`spec/params.toml`, §19.4, §21 "Technical values"), and a paragraph below the table states that no source gives a threshold for one water update, that the prototype updates the water every 4 ticks = 200 ms (`sim.slow_update.interval`, §19.4), and that 200 ms is the time between two updates, not the time one update may take.
5. Black underground cubes show their shape; fogged ground drawn as current.
   Disposition: Corrected. `world.gd` keeps what the player knows beside the cubes as they are: `vmasks` (solid cubes), `vwmask` (water cubes), `known` (material and map state) and `cols` (drawn top of each column). A cube is copied into them only while the player sees it (`World.refresh`): its map state is visible, or it lies at or above the ground of a visible surface cell. Black cubes stay solid and keep the material they had, so the ground mesh, the cut faces (`cap.gdshader`) and the water draw a plain dark fill with no shape; fogged cubes stay as last seen. A black surface cell is drawn as flat dark ground at level 0; the GDD does not state that height, so question `PP2-04-Q4` was added (recommended option implemented). Key M draws the cubes as they are and rebuilds the map. So that water can still be watched as it flows, the surface within 6 cells of the pond and the stream is visible (deviation 8 of the task file). New picture `docs/measurements/PP2-04-level-black-tunnel.png`: the view of the review picture `review_e.png` (cut at −2 at cell (122, 127)); the enemy tunnel E is no longer drawn. All six pictures were drawn again with `tools/picture/render.sh` and looked at.
6. Units on hidden levels; surface buildings as outlines in several levels.
   Disposition: Corrected. `object.gdshader` now gives each unit the level of the open cube it stands in and each fragment of a structure its own level. With "cut level only" it hides every unit not on the cut level and every part of a structure outside it; with several levels it hides every level not shown; with faded depth it draws the units below the cut faded like the ground. `views.gd` draws surface buildings and units as outlines only in an underground cut with faded depth and in the style "all levels"; with several levels underground they are hidden, because the surface is not a shown level. The report states these rules.
7. Underground sight differs from §10.6.
   Disposition: Corrected. `World.compute_sight` now follows §10.6: an open cube is seen when the straight line from the centre of the observer's cube to the centre of the cube runs through open cubes only (`World.line_open`), within \(R_0+h\) cells measured across the map, where \(h\) is the count of levels the observer stands above the cube, so sight no longer follows a tunnel round a bend and reaches farther downward. Solid cubes beside a seen open cube become known (§10.6, §18.5). The GDD leaves three details open (cube units or drawn units for the line, lines through an edge or corner, radius across the map or in three dimensions); question `PP2-04-Q3` records them with options, and the recommended option is implemented. The search runs on a worker thread from a copy of the cubes, because it takes 2.6 ms mean and up to 16.7 ms.
8. Items of §18.5 left out without saying so.
   Disposition: Corrected. The report has a new section "What of §18.5 the prototype does not draw" with the reason for each item: underground walls (no wall rules, §5.3), foundations and excavated support areas (no support zones, §6.5, no shoring, §6.2), deposits (the generator makes none, §8.5), prospecting (§8.6), units inside structures other than your tower, selection and orders. Deviation 9 of the task file names them.
9. Owner step 1 fails.
   Disposition: Corrected. Step 1 now says that the parent session sends `terrain-view-PP2-04-2.zip` to the owner as a file in the session, with its size (38,168,070 bytes) and SHA-256 (`9d07709f4e4b50909ca86375439f03c9fe9d9229b82adad5c327688a5d44f1f3`), and what the zip holds. The zip was exported again after the code change; it lies at `/home/user/Undermine-Time/exports/PP2-04/` outside git.

## Round 2

The review agent of round 2 checked the correction of round 1 (commit `f178d2a`) on 2026-12-11 on the session machine, at that commit of the prototype, the report and the task file. It read the task file `docs/tasks/PP2-04.md` (the goal part, the section "Questions" and, because it was printed with the file, the Result section), the report `docs/measurements/PP2-04.md`, round 1 of this file with its dispositions, the six pictures, the code in `prototypes/PP2-04/`, and GDD §3.2, §10.6, §18.4 and §18.5. It did not read the conversation or the notes of an earlier session.

### How the commands were repeated

- `sh prototypes/PP2-04/measure.sh` (run 1, stamp `20261211-004620`, 00:46 to 00:48 UTC). The script reports "rules.cfg matches spec/params.toml", runs the measurement without a window and then the benchmark under `xvfb-run` at 1920 × 1080, each under `flock /home/user/measure.lock`. Exit code 0. The two new files were moved out of `results/` into a scratch folder.
- The session machine was restarted between run 1 and the next runs. After the restart it reports another processor: Intel(R) Xeon(R) Processor @ 2.10GHz (`lscpu` and the benchmark files), not the 2.30 GHz of the report and of run 1. The measurement without a window and the benchmark were run 3 more times on it, with the commands of `measure.sh` and the output in a scratch folder: `flock /home/user/measure.lock godot --headless --path prototypes/PP2-04 -- --measure --out=<scratch>/measure-repeat<n>.txt`, and the `xvfb-run` command of `measure.sh` with `--bench-out=<scratch>/bench-repeat<n>.txt`. All exit with code 0. During run 2 a check of this review (a Python copy of the sight search, below) ran outside the lock; run 2 is listed but not used. During runs 3 and 4 the review ran nothing else; a log of the processes (`ps`, every 5 s) during run 4 shows another agent's program for a few seconds during the measurement without a window and nothing during the benchmark.
- The six pictures: the loop of `measure.sh pictures` with the output in a scratch folder: `PICTURE_SIZE=1920x1080 PICTURE_FRAMES=8 PICTURE_TIMEOUT=600 flock /home/user/measure.lock tools/picture/render.sh prototypes/PP2-04/shots/<shot>.tscn <scratch>/PP2-04-<name>.png`. All six exit with code 0.
- The Windows export: `flock /home/user/measure.lock godot --headless --path prototypes/PP2-04 --export-release "Windows Desktop" <scratch>/terrain-view.exe`. Exit code 0.
- A check of the sight search in Godot: a script run with `flock /home/user/measure.lock godot --headless --path prototypes/PP2-04 --script <scratch>/sightcheck.gd` builds a cave of three open cubes and calls `World.compute_sight` and `World.line_open` (difference 1).
- A Python copy of `World.compute_sight`, `World._see` and `World.line_open` (`<scratch>/py/sight.py`) compared the search with a test of every open cube within the radius by `line_open`, on 120 random grids of 24 × 24 cells and 15 levels with 15% to 50% of the cubes solid (differences 1 and 2).
- `git status` is clean under `prototypes/` and `docs/measurements/` after the runs.

Rule for a difference: as in round 1. The report now gives each timing as the mean of several runs with the smallest and largest run (disposition of differences 1 and 2 of round 1). A single run of the review on the same machine is compared with that: a timing is the same if it lies within 15% of the reported mean or within the reported range widened by 15% on each side. Runs on another machine are not compared.

### Machine

| Item | Report | Review, run 1 | Review, runs 2 to 4 | Same or different |
|---|---|---|---|---|
| Processor | Intel(R) Xeon(R) Processor @ 2.30GHz, 4 logical processors | same (benchmark file) | Intel(R) Xeon(R) Processor @ 2.10GHz, 4 logical processors (`lscpu`, benchmark files) | run 1 same; runs 2 to 4 another machine |
| Graphics | Mesa llvmpipe (LLVM 20.1.2, 256 bits), OpenGL 4.5 Core, Mesa 25.2.8 | same | same | same |
| Memory | 15.71 GiB | same | same | same |
| Operating system | Ubuntu 24.04.5 LTS | same | same | same |
| Screen | virtual X screen 1920 × 1080 | drawn size 1920 × 1080 | same | same |
| Godot | 4.7.2-stable (official), `gl_compatibility` | same | same | same |

### Values of the table "Values beside thresholds"

Reported: mean of the runs (smallest to largest run). Run 1 is on the machine of the report. Runs 3 and 4 are on the 2.10 GHz machine, for information only; run 2 is left out (see above).

| Value | Reported | Run 1 | Runs 3; 4 (2.10 GHz) | Same or different |
|---|---|---|---|---|
| Frames per second, mean | 9.5 (9.1 to 10.0), below 60 | 9.8 | 8.0; 7.6 | same (+3%; fail unchanged) |
| same, 1% low | 4.6 (4.2 to 5.1) | 5.3 | 4.2; 4.2 | same (+15.2%, within the range widened by 15%) |
| same, lowest | 4.5 (4.0 to 5.0) | 5.1 | 4.1; 4.1 | same (+13%) |
| Rebuild of one changed chunk, one thread, mean | 5.29 ms (4.77 to 7.03), 458 chunks | 4.78 ms, 458 chunks | 5.88; 6.11 ms | same (−10%) |
| same, longest | 8.82 ms (6.54 to 12.08) | 6.79 ms | 10.55; 12.24 ms | same (within the range) |
| Rebuild of all chunks one dug cube changes, mean | 6.05 ms (5.46 to 8.04), 400 cubes | 5.47 ms, 400 cubes | 6.73; 6.99 ms | same (−10%) |
| same, 95th percentile | 10.88 ms (9.65 to 14.66) | 9.74 ms | 11.94; 12.79 ms | same (−10%) |
| same, longest | 14.97 ms (11.87 to 18.05) | 11.84 ms | 16.98; 16.75 ms | same (within the range widened by 15%) |
| Chunks changed per dug cube | 1.15 mean, 2 at most | 1.15, 2 | 1.15, 2; 1.15, 2 | same |
| Change to rebuilt chunk on screen, mean | 112 ms (107 to 118) | 109.47 ms | 131.70; 136.70 ms | same (−2%) |
| same, longest | 223 ms (199 to 251) | 193.78 ms | 239.88; 245.12 ms | same (−13%) |
| All 256 chunks at start-up, one thread | 1,276 ms (1,216 to 1,508) | 1,208 ms | 1,534; 1,515 ms | same (−5%) |
| same, worker threads | 1,296 ms (1,240 to 1,381) | 1,297 ms | 1,346; 1,490 ms | same |
| Generation of the map, after the correction | 1,141 ms (1,130 to 1,150) | 1,124 ms | 1,376; 1,416 ms | same (−1.5%) |
| Scripted excavation before the first frame with sight, after the correction | 342 ms (340 to 345) | 341 ms | 431; 422 ms | same |
| Ground triangles, cubes as they are | 663,300 | 663,300 | 663,300; 663,300 | same |
| Ground triangles as you know them, after the benchmark | 641,948 to 642,012 (594 to 607 cubes dug) | 642,036 (610 cubes dug) | 641,772 (572); 641,796 (566) | not deterministic: depends on the number of cubes dug in 60 s, as in round 1 |
| Water update on a worker thread, mean | 1.19 ms (1.08 to 1.36), below 50 ms | 1.13 ms | 1.66; 1.74 ms | same (−5%; below 50 ms) |
| same, longest | 4.22 ms (2.61 to 5.73), below 50 ms | 6.41 ms | 14.22; 7.18 ms | same (within the range widened by 15%; below 50 ms) |
| Sight search on a worker thread, mean | 2.60 ms (2.50 to 2.68) | 2.59 ms | 3.55; 3.49 ms | same |
| same, longest | 13.56 ms (11.57 to 16.70) | 15.08 ms | 18.62; 20.90 ms | same (+11%) |
| Sight applied on the main thread, mean | 0.34 ms (0.29 to 0.37) | 0.29 ms | 0.36; 0.40 ms | same (within the range) |
| same, longest | 1.68 ms (1.42 to 1.92) | 1.37 ms | 1.74; 1.66 ms | same (within the range widened by 15%) |
| Memory of the process, no window, after the correction | 147 MiB (147.0 to 147.1) | 147.3 MiB | 147.1; 147.1 MiB | same |
| Memory of the process, benchmark; video memory | 519 MiB (517 to 522); 38.5 MiB | 521.4 MiB; 38.1 MiB | 525.4; 552.8 MiB; 38.1 MiB | same |

The means and ranges of the report were recomputed from the files in `prototypes/PP2-04/results/` (`python3 prototypes/PP2-04/summarize.py`) and the values of round 1 of this file. Each agrees with the report.

### Pictures

The six pictures drawn again were compared pixel by pixel with the committed pictures, without the text box at the bottom (rows 0 to 979). Share of pixels that differ by more than 15 of 255 grey steps: whole map 0.015%, smooth close 0.206%, see-through 0.004%, level view with the tunnel under the base 0%, water 0.266% (the water moves), level view with the black tunnel 0%. Each picture shows what the report and the Result section say: the whole map with the visible ring around your base, the pond and the stream, fog, and black beyond 330 cells drawn flat; the smoothed ground close up with the pond; see-through ground with your tunnels under your base; the level view at −3 with tunnel A under the enemy buildings drawn as outlines and black ground around the tunnel; the pond with ripples and shine; the level view at −2 under your base in which the tunnel of excavator E is not drawn. Same.

### Windows build and owner steps

- `/home/user/Undermine-Time/exports/PP2-04/terrain-view-PP2-04-2.zip`: 38,168,070 bytes (`stat`), SHA-256 `9d07709f4e4b50909ca86375439f03c9fe9d9229b82adad5c327688a5d44f1f3` (`sha256sum`), the values of the report and of step 1. It holds `terrain-view.exe` (109,370,712 bytes) and `run-benchmark.bat` (331 bytes, byte for byte the same as `prototypes/PP2-04/package/run-benchmark.bat`). Same.
- The export of the review gives `terrain-view.exe` of 109,370,712 bytes, the size of the exe in the zip. Same.
- Step 1 now names the zip, its size and SHA-256 and how it reaches the owner; it no longer refers to a link. Steps 2 to 4 are unchanged and were found to work in round 1. Same.

### Dispositions of round 1, checked

1. Chunk rebuild times. The report gives the mean and range of 6 runs; the numbers agree with the files and with round 1; "about 5%" is replaced by the measured spread; the rebuild is stated as measured on one thread. Run 1 of this round lies within the stated ranges. Closed.
2. Water and sight timings. The report gives the mean and range of 5 runs (water) and of 3 runs (sight after the correction), and lists the old values of the sight on the main thread separately. Run 1 agrees. Closed.
3. The value 4.65 ms is removed; every value of the report has a file in `results/` or a row of round 1. Closed.
4. The water threshold is stated as one tick of 50 ms from `sim.tick.rate` = 20 ticks per second, with a paragraph that no source gives a threshold for one update and that 200 ms is the interval between updates. Closed.
5. Black and fogged cubes. Traced against §10.6 and §18.5 sentence by sentence:
   - §10.6 table, black: "Nothing, not even terrain". `World._init_known` copies every column, then sets each black surface column to solid up to level 0 and without water (`vmasks`, `vwmask`); the ground mesh (`TerrainView._draw_masks`), the water mesh (`World.water_arrays`) and the cut faces read these. The shape of black ground is not drawn; its height is replaced by level 0, which question `PP2-04-Q4` records.
   - §10.6 table, fog: "Terrain and structures as they were when last seen; no units". A cube is copied into `vmasks`, `vwmask` and `known` only by `World.refresh`, which does nothing unless `World._known_now` is true (the cube is visible, or lies at or above the real top of a column whose surface cell is visible), except for cubes dug with the mouse. `excavate`, `apply_water` and `apply_sight` call `refresh`; a cube the enemy digs in fog therefore does not change the drawn ground. Enemy units are shown only while their cube is visible (`main.gd`, `_enemy_nodes`).
   - §18.5 "Every view obeys sight (§10.6): it never shows a cell, unit or material that the player's map state hides." The terrain, cap and water shaders read `known` (material and state), not `cubes`; a black cube is drawn with the colour 0.035 whatever its material (`terrain.gdshader`, `cap.gdshader`), and black water is discarded (`water.gdshader`). No generated cube is open under ground (the generator has no caverns), so the black cubes start solid in `vmasks`, and an unseen tunnel is not drawn. Picture `PP2-04-level-black-tunnel.png` confirms it for tunnel E.
   - §18.5 cut level: "Black: a plain dark fill, the same for every material"; "Fog: its material ... as last seen"; "Visible: its material, ... open space, water ...". `cap.gdshader` draws a black cube as a dark fill with the grid, a fogged cube with its material as last seen, darkened by `fog_dim`, and discards open cubes of what the player knows. Agrees.
   - §18.5 see-through: "Black cells never show through in any setting." The see-through class of a column is 0 unless a cube under its top is fog or visible (`World._update_col`), and the terrain shader keeps a black surface cell opaque. Agrees.
   - §18.5 "Geology is discovered by digging ... Before that, the cell is black, even directly under the player's own base." Every underground cube starts black; `_known_now` treats only the top solid cube of a visible column as known from the surface. Agrees.
   Closed.
6. Units and structures on hidden levels. Traced against §18.5: "Cut level only: the cut level and nothing else": `object.gdshader` with `view_mode` 1 and `cut_style` 1 discards a unit whose level (from the centre of its figure, `origin_y`, 0.64 level above its feet) is not the cut level, and every fragment of a structure below the cut; `views.gd` hides surface objects in this style underground. "Every other level is hidden entirely" (several levels): `view_mode` 2 discards every fragment and unit whose level is not in `level_mask`; surface objects are no longer drawn as outlines there. "Cut with faded depth ... Surface units and buildings show as outlines": outlines for `mode == 1` underground with faded depth, units below the cut faded by `depth_fade`. "All levels" (`mode == 3`) keeps surface outlines; §18.5 does not say what this style shows of the surface, and the report states it. Closed.
7. Underground sight. Traced against §10.6: "An underground observer sees through open space only, out to its sight radius by the rule above": `compute_sight` adds an open cube only if `line_open` passes and its distance across the map is at most \(R_0+h\). "\(h\) ... the level of the ground the observer stands on ... minus the level of the ground in the cell looked at. Where that ground is as high as the observer or higher, \(h=0\)": \(h\) = `maxi(0, o.y - t.y)`, the difference of the levels of the two open cubes, which equals the difference of the levels of the ground under them. \(R_0=5\) is `sight.worker.radius`; an excavator is a worker. "Higher ground between the observer and a cell hides that cell": `line_open` returns false at the first solid cube on the line. "An underground cell's material ... become known when an open cell beside it is in sight": `_see` marks the six solid neighbours of each open cube in sight. Sight no longer follows a bend, and the radius grows downward. The open details are recorded in `PP2-04-Q3`. The search does not find every cube that this rule shows (difference 1), the corner rule of the code is narrower than `PP2-04-Q3` states (difference 2), and option 3 of `PP2-04-Q3` states a wrong effect (difference 3). Closed for what round 1 named; new differences 1 to 3.
8. Items of §18.5 left out. The new section of the report lists underground walls, foundations, excavated support areas, deposits, prospecting, units inside structures other than your tower, and selection and orders, each with its reason, and names what is drawn (tunnel connections, water levels, flooded passages). Checked against every list of §18.5; nothing else that §18.5 draws is missing. Deviation 9 of the task file names the same items. Closed.
9. Owner step 1. See "Windows build and owner steps". Closed.

### New questions and deviations

- `PP2-04-Q3`. What the GDD says is quoted correctly from §10.6 and §3.2. Each option states its effect in play and the recommended option is marked; the prototype uses it. The effect of option 3 is wrong (difference 3).
- `PP2-04-Q4`. What the GDD says is quoted correctly from §10.6 ("Nothing, not even terrain") and §18.5 ("a plain dark fill, the same for every material"). Three options, each with its effect in play; option 3 is marked as forbidden by §10.6; option 1 is recommended and used. In the whole-map picture the edge of the map in the black area shows as a faint line against the background, as option 1 says. Same.
- Deviation 8 (fixed surface map states, the surface around the pond and the stream visible without an observer) agrees with `World._init_map_states` and `water_watch_margin=6` in `proto.cfg`, and the report states it. Same.
- Deviation 9 agrees with the report section. Same.

### Notes that are not differences

- After the restart of the session machine, runs 3 and 4 on the 2.10 GHz processor were 10% to 40% slower than run 1 and than the report (for example water update mean 1.66 and 1.74 ms against 1.19 ms; sight search mean 3.55 and 3.49 ms against 2.60 ms; frames per second 8.0 and 7.6 against 9.5). No value changes its pass or fail. A later session that measures on this machine measures on another processor than the report and should say so in the table "Machines".
- In `PP2-04-level-black-tunnel.png` a small lighter patch of a few cells lies inside your base, left of the six figures. The review did not determine which cubes it shows; the report's sentence "the cut level shows only a plain dark fill with the grid" refers to the place of tunnel E, where the cut level is dark. The report could name the patch.

### Differences

1. The sight search misses cubes that the stated sight rule shows. The report (section "Underground sight") and `PP2-04-Q3` option 1 say an excavator sees an open cube when the straight line between the centres runs through open cubes only, within \(R_0+h\) across the map, and that a line through a corner passes if one of the cubes it touches there is open. `World.compute_sight` tests the line only for open cubes that its search reaches from the observer by steps to the six face neighbours; its comment says "a straight line through open space passes only such cubes". This is not true at a corner where three axes cross at once: `line_open` passes there when one face neighbour of the cube it leaves is open, and then steps diagonally to a cube that need not share a face with any open cube the search reached. Godot check (`sightcheck.gd`): open cubes (2, 1, 11), (1, 1, 11) and (1, 0, 12) (x, level index, z), observer at (2, 1, 11): `line_open` to (1, 0, 12) returns true; `compute_sight` does not hold (1, 0, 12). Python copy, 120 random grids: the search misses 25 of the 34,091 cubes that a test of every cube in the radius finds, none in the other direction; with steps to all 26 neighbouring cubes the search misses none. Effect in play: rare, at the edges of caves and stepped tunnels a cube that the rule shows stays black or fogged. What must change: let the search step to all 26 neighbouring cubes (recommended; the Python copy then agrees with the full test), or state in the report and in the comment of `compute_sight` that cubes reached only across a corner are not found.
   Disposition proposal: correct the code (26 neighbours in `compute_sight`), measure the sight search again, and remove the sentence of the comment.
2. At a corner, `World.line_open` tests 3 of the 6 cubes the line touches there. `PP2-04-Q3` option 1, the report and the comment of `line_open` say: "a line that runs exactly through an edge or corner passes if one of the cubes it touches there is open". At an edge (two axes cross) the code tests the two cubes beside the cube it leaves, which are the cubes the line touches there besides the two it runs between: agrees. At a corner (three axes cross) the line touches six cubes besides the two it runs between; the code tests only the three that share a face with the cube it leaves, not the three that share a face with the cube it enters. Python copy of `line_open`, all lines from cube (6, 7, 6) to the other open cubes of 200 random grids of 12 × 12 cells and 15 levels with half the cubes solid: the result differs from the stated rule for 404 of 215,814 lines (0.19%). Found by reading the code; the count by the Python copy. What must change: test all six cubes at a corner, or state the narrower rule in `PP2-04-Q3` option 1, the report and the comment.
   Disposition proposal: change the wording of `PP2-04-Q3` option 1, the report and the comment to the rule the code uses ("at a corner, one of the three cubes that share a face with the cube the line leaves"), because with the search of difference 1 a cube reached only across such an edge is not found anyway; or change the code to the stated rule together with difference 1. Either closes the difference; the owner's answer to `PP2-04-Q3` is not affected.
3. The effect of option 3 of `PP2-04-Q3` is wrong. Option 3 says: drawn units (a level 0.618 cells high) are "the same as option 1 for straight tunnels; lines that change level cross more levels per cell, so sight up and down a ramp is shorter". A straight line between two cube centres crosses the boundary planes of each axis at the same fractions of its length whatever the height of a level, because scaling one axis keeps those fractions (`line_open` computes them as \((2k-1)/(2a)\) for each axis alone). So the line passes the same cubes in drawn units as in cube units, and with the radius measured across the map (option 1 of part c) option 3 shows exactly what option 1 shows. It differs only if the radius is also measured in height. The owner would choose between options by an effect that does not occur. What must change: state the effect of option 3 correctly (no difference to option 1 while the radius is measured across the map; with a radius measured in three dimensions, the stated difference in height), or remove option 3 and part (a) of the question.
   Disposition proposal: rewrite option 3 as "the same cubes as option 1: scaling the height of a level does not change which cubes a straight line between two cube centres passes; it matters only for a radius measured in height (part c)", and keep option 1 recommended.

Differences: 3
