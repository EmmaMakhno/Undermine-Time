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
