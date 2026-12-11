# `PP2-07` — Review

## Round 1

The review agent of round 1 repeated every command of `docs/measurements/PP2-07.md` on 2026-12-11 on the same machine, at commit `e6ddb1e` of the prototype and the report. It read the goal part of `docs/tasks/PP2-07.md` (above "## Result"), the questions `PP2-07-Q1` to `Q6`, the report, the 10 committed pictures, the code in `prototypes/PP2-07/`, GDD §18.1 to §18.4 and the sections they cite (§3.1, §3.2, §5.1, §5.2, §5.5, §5.6, §7.3, §7.6, §10.1 to §10.3, §10.10, §12.2), and `PLAN.md` `RP-01`, `GP-01` and `GP-03`. It did not read the conversation or notes of the session that wrote the prototype.

### How the commands were repeated

- The pictures. `pictures.sh` writes into `docs/measurements/`, so the review ran the same loop with the same environment variables (`PICTURE_SIZE=1920x1080 PICTURE_FRAMES=6 PP2_07_STOP PP2_07_TIME PP2_07_MOVE`), each `tools/picture/render.sh prototypes/PP2-07/main.tscn <scratch>/PP2-07-<name>.png` under `flock /home/user/measure.lock`, after `prototypes/PP2-07/prepare.sh`.
  - First attempt, in a fresh worktree of `main`: all 10 pictures are one plain grey colour and `render.sh` still reports success. The log shows `Failed to load script "res://scripts/main.gd" with error "Parse error"` and `Cannot infer the type of "duo" variable` and similar lines: the project has no `.godot/` folder in a fresh checkout, so the class names `Figure`, `Params`, `Gate` and the others are unknown. Difference 1.
  - After `flock /home/user/measure.lock godot --headless --path prototypes/PP2-07 --import`, which writes the class cache, the review drew all 10 pictures twice (rounds 1 and 2) into a scratch folder and compared them pixel by pixel with the committed pictures and with each other (Python, `PIL.ImageChops.difference`).
- The ground lightness. The report states no method for it; the task file says "the picture shows 135 to 138 where the ground is lit". The review measured (a) the grey value (`convert('L')`) in 5 regions of 41 × 21 pixels of level-0 soil in the terrain picture, committed and both review rounds, and (b) a scratch scene outside the repository: a copy of the project with one added scene of 15 flat plateaus of 3 × 3 cells at levels −7 to +7, the same light and environment as `main.gd`, seen from straight above; the median red value of the 13 × 13 pixels at the centre of each plateau.
- The Windows build. `flock /home/user/measure.lock godot --headless --path prototypes/PP2-07 --export-release "Windows Desktop" <scratch>/PP2-07-art-test.exe`, after `prepare.sh`, then `zip`. The delivered zip in `/home/user/Undermine-Time/exports/PP2-07/` was checked with `sha256sum`, `unzip -l` and `file`.
- After the runs, `git status` shows no change under `prototypes/` and `docs/measurements/` (the new `.godot/` folder and `params.toml` are excluded by `prototypes/PP2-07/.gitignore`).

Rule for a difference: a statement of §18.1 to §18.4 that the prototype says it follows but does not, or leaves out without saying so; a unit type or movement the report says is shown but is not; a game rule the prototype decided without a question; a picture that does not show what the report says, or that the owner cannot read; a deterministic value or picture that differs on repeat; an owner step that would fail on Windows; a statement without a source.

### Machine

| Item | Report | Review | Same or different |
|---|---|---|---|
| Processor | not stated ("this machine") | Intel(R) Xeon(R) Processor @ 2.30GHz, 4 cores (`lscpu`) | — |
| Memory | not stated | 15 GiB (`free -h`) | — |
| Operating system | not stated | Ubuntu 24.04.5 LTS, kernel 6.18.44-fc-v1523 | — |
| Godot | 4.7.2, compatibility renderer, software rendering | 4.7.2.stable.official.ed1daf0bf; xvfb, Mesa llvmpipe (`tools/picture/render.sh`) | same |

### Pictures

| Picture | Pixels different from the committed picture, round 1 / round 2 (of which by more than 15 of 255) | Round 1 against round 2 | Same or different |
|---|---|---|---|
| lineup | 8.26% (7.99%) / 8.22% (7.98%) | 0.42% | different, difference 2 |
| sizes | 6.50% (6.21%) / 6.52% (6.22%) | 0.10% | different, difference 2 |
| unit6 | 0.83% (0.31%) / 0.87% (0.33%) | 1.05% | same |
| worker | 0.35% (0.17%) / 0.36% (0.19%) | 0.17% | same |
| wall | 15.83% (15.14%) / 15.78% (15.13%) | 0.20% | different, difference 2 |
| terrain | 0.40% (0.06%) / 0.42% (0.06%) | 0.12% | same |
| closeup | 0.56% (0.06%) / 0.59% (0.07%) | 0.04% | same |
| fight | 5.60% (5.54%) / 5.64% (5.56%) | 0.09% | different, difference 2 |
| movements | 0.46% (0.16%) / 0.43% (0.16%) | 0.06% | same |
| mutant | 4.10% (3.93%) / 4.30% (3.95%) | 0.26% | different, difference 2 |

"Same" means only edge pixels and the moving water differ; no figure, structure or label moved.

### Ground lightness

| Value | Reported | Review | Same or different |
|---|---|---|---|
| Level 0, lit soil, terrain picture | 135 to 138 of 255 (task file; no region named) | medians 133 to 134, single pixels 128 to 140, in all 5 regions; the same in the committed picture and both review rounds | same within the pattern of the soil; no method in the report, difference 9 |
| Level 0, flat plateau seen from above (review scene) | — | 134 (128 to 139) | — |
| Step between neighbouring levels, lit (levels −4 to +7) | 15 even steps (§18.4); `look.cfg` gives 0.12 to 0.88, which is 13.8 of 255 per level | 14 to 17, mean 15.5 | difference 9 |
| Level +7, lit | 0.88 of white, 224 of 255 (`look.cfg`) | 241 | difference 9 |
| Levels −7, −6, −5 at the bottom of 3 × 3 pits | 0.12, 0.17, 0.23 of white (31, 45, 58 of 255) | 17, 25, 53: in the sun's shadow | difference 10 |

### Windows build

| Item | Report | Review | Same or different |
|---|---|---|---|
| Export with preset "Windows Desktop" | builds; x86_64, pck embedded, no signing, no rcedit | builds, exit code 0; `export_presets.cfg` has `binary_format/embed_pck=true`, `binary_format/architecture="x86_64"`, `codesign/enable=false`, `application/modify_resources=false`; `include_filter="*.toml, *.cfg"` puts `params.toml` and `look.cfg` into the build (both names are in the exe) | same |
| Delivered zip | 38,169,815 bytes, SHA-256 `892d8ba8…c5d2`, one file `PP2-07-art-test.exe` | 38,169,815 bytes, same SHA-256; holds one file of 109,417,600 bytes, `PE32+ executable (GUI) x86-64, for MS Windows` | same |
| Review's own build | — | exe 109,419,312 bytes, zip 38,170,148 bytes: 1,712 bytes larger, built from a newer `main`; Godot exports are not byte for byte repeatable | not a difference |
| Owner steps 1 to 4 | unzip, double-click, "More info", "Run anyway", keys | the steps fit an unsigned exe with the pck embedded; the exe carries the class cache because the export runs the import first | same |

### Other checks

- Rule values: every rule value the code reads exists in `spec/params.toml` with the value of the GDD: `figure.single.height` 1.28, `figure.head.height_fraction` 0.24, `figure.largest.height` 3, `figure.size.smallest_jump_percent` 11, `figure.mutant.height_factor` 2, `opening.draw.height_base` 0.6, `opening.draw.height_per_level` 0.8, `terrain.level.height_fraction` 0.618, `terrain.level.min` −7, `terrain.level.max` 7, `tower.footprint.side` 2, `wall.segment.thickness` 1, `gate.passage.depth` 1, `gate.close.time` 3, `gate.open.time_divisor` 3, `unit.move.speed` 2, `unit.range.base` 4.6, `unit.range.per_soldier` 0.4, `soldier.strike.time` 0.5, `soldier.hit.interval` 1, `unit.height.soldiers_per_level` 3. Pass.
- h(n): `Params.figure_height` computes h(2) = h(1)/0.76 and jumps that fall by the same step and end at 11%; it gives 1.28, 1.68, 2.02, 2.37, 2.70, 3.00 levels, the table of §18.2. Pass.
- D(G) = 0.6 + 0.8 G gives 1.4, 2.2 and 3.0 levels (§18.2). Gate timing: opens in 3 s / 3 = 1 s, closes in 3 s, closing pauses while a watched unit is in the opening (§5.5). Passing and ducking speed v₀e^(−k) with n_G = 1 and 3(G − 1) (§5.5). Pass.
- Type symbol: colour red = 1 − r/M, green = 1 − g/M, blue = 1 − m/M; shape by kite, rounding and hexagon (§18.2). Checked in the line-up and close-up: Melee-magic is a red rounded diamond, Magic-ranged a blue rounded downward triangle, Melee-magic-ranged a black hexagon, 2 Melee · 1 Magic orange, 1 Melee · 2 Magic rose, 2 Magic · 1 Ranged violet. Symbol on front and back, with a dark outline, unlit so its colour is exact. Workers and mutants carry no symbol; mutants have no player-coloured sleeves (§18.2). Pass.
- Unit types: the line-up holds 3 singles, 6 duals and 10 triples, the 19 units of 1 to 3 soldiers (combinations with repetition of 3 types: C(5, 3) = 10 triples). Pass.
- Game rules the prototype needed and the GDD does not give are recorded as questions: player colours (`Q1`), worker height (`Q2`), strikes of a unit of several types (`Q3`), whip reach (`Q4`), gate width (`Q5`), the look of a ladder brute (`Q6`). Pass.
- Movements of `GP-03` (walk, carry, dig, build, fight per damage type, die, climb, duck, swim) all exist in `figure.gd`. Exceptions: differences 5, 6 and 8.

### Notes that are not differences

- `PLAN.md` `GJ-04` says that a storage rule for large art and sound files is "decided with the art test (`PP2-07`)". The method chosen produces no art files, so no rule is needed yet; the report could say so in one sentence.
- The 2-soldier figure ducks to about 1.45 levels by the angles of `look.cfg` (estimate from `_duck`: legs bent 0.45 rad, torso bent 0.55 rad), above the 1.4-level opening of gate 1. The review could not see the figure in the opening in any picture (difference 3), so this is not checked.
- The comment in `scripts/terrain.gd` says "the renderer converts vertex colours to linear". The measured lightness (level 0 at 134 with sun energy 0.3 and ambient 0.23) fits a vertex colour that is not converted. The review did not verify this against the Godot source.

### Differences

1. **The pictures cannot be drawn from a fresh checkout.** The report says `pictures.sh` draws each picture. In a fresh worktree of `main` it produces 10 plain grey pictures, and `render.sh` reports success: without the `.godot/` folder, Godot does not know the class names of the scripts (`Figure`, `Params`, `Gate`, `Terrain`, `Structures`, `Mats`, `TypeSymbol`), and `main.gd` fails with "Parse error". The pictures work only after an editor import or after `export.sh` has run once. What must change: `prepare.sh` (or `pictures.sh`) runs `flock /home/user/measure.lock godot --headless --path <project> --import` before drawing, and the report says so.

2. **The pictures are not drawn at a fixed animation time.** The report says "Each picture is a single frame at a fixed animation time". `main.gd` adds the real frame time (`delta` of `_process`) to the animation time in each of the 6 frames that `render.sh` draws before the capture, so the time of the captured frame depends on how fast the machine draws. Five of the 10 pictures differ from the committed pictures on 4% to 16% of the pixels (table "Pictures"): in the wall picture the 3-soldier and 6-soldier units stand in gates 2 and 3 in both review rounds and are elsewhere in the committed picture; the movement figures in the back of the sizes and mutant pictures have other poses; the horizon band of the sizes picture differs. What must change: in picture mode the animation time stays at `PP2_07_TIME` (no added frame time, or a fixed step per frame), and the 10 pictures are drawn again.

3. **The wall picture does not show what item 4 says.** Item 4 says "Two towers (the left one garrisoned: a soldier on top and a banner)" and "A 2-soldier unit ducks through gate 1". The camera looks at the wall from the inside (yaw 200°), so the garrisoned tower with its banner is on the right and gate 1 is the right-hand gate. In the committed picture no unit is in gate 1; the ducking 2-soldier unit is not visible. What must change: the camera or the text, so that "left" is true, and an animation time at which the 2-soldier unit is in the opening of gate 1 and ducks.

4. **The 6-soldier picture does not show that the unit fits the height-3 gate.** Item 3 says the unit walks "through the height-3 gate, whose opening is 3.0 levels tall, the unit's height". In the picture the figure is in front of the gate, nearer the camera, so it looks about 1.5 times as tall as the opening. The owner cannot judge from it that h(6) equals D(3) (§18.2). What must change: a frame with the figure inside the opening, or a camera from the side, so that the head and the lintel are at the same distance.

5. **The fight picture shows one of the three strikes.** Item 8 says "Strikes per damage type: whip (Melee), arrow (Ranged), energy blast (Magic)". The figures are about 50 pixels tall; only the blast is visible (a white dot between Melee and Magic); no whip reaching a target and no arrow can be seen; the labels are about 8 pixels tall. What must change: a nearer camera, or one picture per damage type, at the animation time at which each hit lands (§10.2: the strike ends and the drawing shows the whip striking, the blast hitting or the arrow touching the target).

6. **The worker picture does not show carrying.** Item 5 says "Workers digging a pit, carrying soil, building". The carrying worker walks away from the camera and its soil block is hidden by its body. Carrying is visible in the movements picture (item 9). What must change: the camera or the carrier's direction in item 5, or the text of item 5.

7. **The pond does not read as water.** §18.4: "the water itself shows by surface shine, ripples, and flow". Item 6 says "a pond and a channel with clear, flowing water". In the terrain picture the channel shows moving light streaks, but the pond shows no shine and no ripples: it reads as dry ground in grey terraces, and the swimmer reads as a figure lying on the ground. What must change: standing water shows by shine or ripples at the camera of item 6 (for example a stronger ripple normal or a light reflection), or the report states that standing water is not yet visible and asks the owner about it.

8. **The duck movement is shown by a unit that never ducks.** The movements picture labels a Melee-magic-ranged unit (3 soldiers) "duck". By §5.5 only interim sizes (2, 4, 5 soldiers) duck; a 3-soldier unit passes gate 2 at normal speed and is blocked by gate 1. The picture teaches the owner a rule that the game does not have. What must change: the duck figure of the movements row is a unit of 2, 4 or 5 soldiers.

9. **The ground lightness has no source in the report, and the lit steps are larger than set.** The report (`docs/measurements/PP2-07.md`) states no lightness measurement; the task file states "135 to 138" without the region or the command. The review measured 133 to 134 (medians; 128 to 140 single pixels) for level 0, and in a scene of flat plateaus 134 for level 0, a step of 14 to 17 per level (mean 15.5) instead of 13.8, and 241 instead of 224 for level +7 (table "Ground lightness"). The steps are even, as §18.4 requires, but the scale is about 1.1 times the values of `look.cfg`, so level +7 comes near white. What must change: the report names the command and the pixel regions of the measurement and states the measured values for several levels against the values of `look.cfg`; if the end values matter, the light or the end values are set so that the measured values match.

10. **In shadow the lightness no longer states the elevation.** §18.4: "The ground's lightness states its elevation". The sun casts hard shadows (`shadow_enabled = true`). In the review scene the plateaus at levels −7, −6 and −5, at the bottom of pits, are in shadow and measure 17, 25 and 53 instead of steps of 15; in the committed wall picture the shadow of the right tower on level-0 ground measures 62 (median of 11 × 11 pixels at x 1700, y 770) against 133 to 135 for lit level-0 ground, which is the lightness of lit levels −4 and −5 (70 and 53). A player can read a shadow as a pit. The report does not mention this. What must change: either the shadows are made light enough that a shadowed level stays lighter than the level below it, or a question records the options (hard shadows, soft shadows, no ground shadows) with their effect on reading elevation, with a recommended option.

11. **Labels that the owner cannot read.** Item 1 asks the owner to judge each of the 19 units, but the unit names under the figures in the line-up and wall pictures are about 5 to 8 pixels tall and cannot be read at 1920 × 1080; the same holds for most labels in the movements and fight pictures. The help line at the bottom of every picture is cut at the right edge ("H: hide te"). What must change: labels large enough to read in each picture in which the report refers to them, and a help line that fits the width (or is hidden in the pictures).

12. **Items of §18.2 and §18.3 left out without saying so.** The report does not state that the following are not shown: the spy (§18.2: seen by the enemy as the enemy's own worker; its look to its own player is not stated); production buildings in the shape and colour of their type symbol, tubes to the combining center, the combining center as a black hexagon, the university, resource buildings and sluice gates (§18.3). Most are outside the task's list, but `PP5-35` and `PP4-04` will rely on this test. What must change: one sentence or list in the report naming what of §18.2 to §18.4 is not shown and where it will be made.

Differences: 12
