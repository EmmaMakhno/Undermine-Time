# Proposal: GDD wording for hexagonal cells

This file drafts the new wording of every GDD sentence that the switch to hexagonal cells changes (`docs/hex-switch-plan.md`, section 4, which lists the same sections and names the sections whose wording holds). It is a proposal: task `HX-05` applies it only after task `HX-04` records the owner's decision and the answers to the questions of the plan. Section numbers stay as they are. By the owner's order of 2026-12-12 (`docs/decisions/2026-12-12-hex-switch.md`, section 2) every use of "cube" for the volume of one cell at one level becomes "prism" in every section, including the sentences not listed here; "cube" stays only where it means the third power of a number. Each entry gives the present sentence and the proposed sentence; sentences not listed stay as they are.

## §3.2 Terrain representation

Present: "The simulation divides the world into cells: square columns of the map, each split into the 15 levels of §3.1."

Proposed: "The simulation divides the world into cells: hexagonal columns of the map, each split into the 15 levels of §3.1. The hexagons stand with a corner up and a corner down, so the cells form straight rows from left to right; every second row is shifted half a cell to the right. Each cell shares a side with 6 neighbouring cells, and all 6 lie at the same distance. A cell's width is the distance between the centres of two neighbouring cells. The volume of one cell at one level is a prism: a solid with a hexagonal top, a hexagonal bottom and six rectangular sides. A prism touches 8 others across a face: the prisms of the 6 neighbouring cells at the same level, the prism above it and the prism below it."

Present: "A level is not as tall as a cell is wide: a level's height is 1/φ ≈ 0.618 of a cell's width (provisional) … so a cell is about 2.27 m wide."

Proposed: unchanged; "a cell's width" now means the distance between the centres of two neighbouring cells.

Present: "**Map size.** The map's width and height in cells are set independently …"

Proposed: "**Map size.** The map's width in cells along a row and its height in rows are set independently … A unit crosses a map at 2 cells/s (§10.5), so a map 200 cells wide takes 100 s to cross; a map of 200 rows also takes 100 s, because rows lie 0.866 cell widths apart and a unit crossing them moves along the zig-zag between them."

Present (GDD:164): "The smallest map is 128 cells on each side (provisional). The largest map is 512 cells on each side (provisional), until measured server speed and memory set it (§21), since the server simulates every cube."

Proposed: "The smallest map is 128 cells along a row and 128 rows (provisional). The largest map is 512 cells along a row and 512 rows (provisional), until measured server speed and memory set it (§21), since the server simulates every prism."

Present (GDD:166): "A player's share is the cells closer to its entry point (§5.8, Start) than to any other player's."

Proposed: "A player's share is the cells whose centres lie closer to its entry point (§5.8, Start) than to any other player's, measured as the straight distance between cell centres."

Added after "Map generation": "On a symmetric map the shares are made equal by a half turn about the map's centre (2 players) or by mirroring across the middle row and the middle column (2 or 4 players); for the mirror across the middle column, every odd row has one cell fewer than the even rows. A half turn needs an even number of rows if every row is full, and an odd number if every odd row is one cell shorter; a mirror across the middle row needs an odd number of rows. A 4-player map with both mirrors therefore has an odd number of rows." (How match setup treats a height that the chosen symmetry does not allow: question `Q-GEN-077`.)

## §5.1 On the grid

Present: "**On the grid.** A wall is 1 cell thick. A segment at an angle to the grid fills every cell its straight line touches, so a diagonal wall has no gaps at its corners. A segment has no greatest length. A tower stands on 2 × 2 cells. A gate is 1 cell deep. All three sizes are provisional."

Proposed: "**On the grid.** A wall is 1 cell thick. A segment fills the cells of the straight line between its two nodes, each cell sharing a side with the next, so a wall has no gaps in any direction. Along the rows and along the two directions 60° from them a wall is a straight line of cells; at other angles it steps between those directions. A segment has no greatest length. A tower stands on 4 cells in the shape of a rhombus, two cells along a row and two along one of the slanted directions, turned in any of 3 directions. A gate is 1 cell deep. All three sizes are provisional."

## §5.7 Attacking from a touching cell; tower protection targets

Present: "A unit attacks a structure only from a cell that touches it, diagonal cells included. … so at most 3 units attack one cell of a straight wall from each side: the cell straight in front of it and the two cells diagonal to it."

Proposed: "A unit attacks a structure only from a cell that shares a side with it. … A wall cell has 6 neighbouring cells, 2 of which are wall cells, so at most 4 units attack one cell of a wall: 2 from each side of a straight wall, or 3 from one side and 1 from the other where the wall steps between directions."

Present: "1. **Breach:** three brutes attacking the same cell of a wall survive the fire of the two towers at the ends of its segment long enough to destroy the cell." and "Three brutes breach a wall within that time if the hit points of the cell they attack are at most 3 D_b T_s".

Proposed: "two brutes" and "2 D_b T_s", with the table column "Wall hit points 2 brutes can breach": 13,000; 4,500; 2,200; 80,000; 27,000; 13,000, rounded to two significant figures as the GDD rounds the column for three brutes (exact values in `docs/measurements/hex-switch-research.md`, A4). The ladder line stays: 224 s and 55 units. "Wall hit points per level must be set against this table so that a wall the attacker can climb is also one in which two brutes can breach a cell."

## §6.3 Piles

Present: "Soil is checked against all 8 cells next to it. It stands at most 1 level higher than a neighbouring cell along the grid, and at most 2 levels higher than a diagonal neighbour (provisional). … Checking the diagonal neighbours too keeps piles round instead of diamond-shaped. A pile therefore spreads as it grows: a pile 3 levels high reaches 2 cells out from its top in every grid direction."

Proposed: "Soil is checked against all 6 cells next to it. It stands at most 1 level higher than any neighbouring cell (provisional). … Because all 6 neighbours lie at the same distance, one limit gives a pile the same slope in all 6 directions; its outline is a hexagon. A pile therefore spreads as it grows: a pile 3 levels high reaches 2 cells out from its top in each of the 6 directions."

## §6.5 Support zone

Present: "A structure's support zone is the cells of its footprint and every cell next to the footprint, diagonals included: a ring one cell wide all around it (provisional). A tower on 2 × 2 cells (§5.1) has a support zone of 4 × 4 cells. … the support zone of a wall cell is that cell and the 8 cells around it".

Proposed: "A structure's support zone is the cells of its footprint and every cell that shares a side with the footprint: a ring one cell wide all around it (provisional). A tower on 4 cells (§5.1) has a support zone of 14 cells. … the support zone of a wall cell is that cell and the 6 cells around it".

Present (Towers sink): "(the most that any of its four cells sank)". Proposed: unchanged.

## §8.2 Farm size

Present: "A farm is a fixed field of 3 × 3 cells worked by one worker (provisional)."

Proposed: "A farm is a fixed field of 9 cells in the shape of a rhombus, three cells along a row and three along one of the slanted directions, worked by one worker (provisional)."

## §9.1 Workers on one structure

Present: "Each works from a cell that touches it, diagonal cells included, so up to 3 workers work on one cell of a straight wall from each side (§5.7)."

Proposed: "Each works from a cell that shares a side with it, so up to 2 workers work on one cell of a straight wall from each side (§5.7)."

## §10.5 Movement

Present: "A step to a neighbouring cell 1 level higher or lower can be walked".

Proposed: unchanged, with the added sentence: "Every step goes to one of the 6 neighbouring cells and is one cell width long. A route that does not run along a row or a slanted direction steps between two of them and is up to 15.5 % longer than the straight distance."

## §10.6 Sight radius

Added: "A sight radius is measured between the centres of cells, in cell widths." (Question `Q-GEN-073`: a radius of R cell widths covers the same ground as today, 1.155 times as many cells and 1.155 times the share of a map of the same cell count.)

## §12.4 Charge shapes

Present: "a box of whole prisms, a cells wide, b cells deep and c levels high".

Proposed: "a box of whole prisms, a cells along a row, b rows deep and c levels high".

## §16 Building and infrastructure catalog

Present (row "Farm", GDD:2237): "Field of 3 × 3 cells worked by one worker, at any distance from a granary; standard, intensive, or permaculture (§8.2)".

Proposed: "Field of 9 cells in a rhombus worked by one worker, at any distance from a granary; standard, intensive, or permaculture (§8.2)".

## §18.5 and §18.9

§18.5, present: "The cut level is drawn sharp, with the cell grid shown." Proposed: "The cut level is drawn sharp, with the hexagonal cell grid shown in lines thinner than and coloured apart from the unit symbols (§18.2)."

§18.9, present: "the player drags a rectangle on the cut level to set the x and y size". Proposed: "the player drags a rectangle on the cut level; the volume holds every cell whose centre lies in it, x cells along each row and y rows". The label example becomes "8 × 5 × 3 = 120 prisms".

## Playtesting values

Present (GDD:2930): "Soil pile slope, 1 level per cell along the grid and 2 per diagonal cell (§6.3); shoring timber per underground cube (§6.2)."

Proposed: "Soil pile slope, 1 level per neighbouring cell (§6.3); shoring timber per underground prism (§6.2)."

Present (GDD:2933): "Wall thickness (1 cell), tower footprint (2 × 2 cells) and gate depth (1 cell) (§5.1)."

Proposed: "Wall thickness (1 cell), tower footprint (4 cells in a rhombus) and gate depth (1 cell) (§5.1)."

## §23 rows

| Row | Present | Proposed |
|---|---|---|
| Smallest map (GDD:3018) | 128 cells on each side | 128 cells along a row and 128 rows |
| Largest map (GDD:3019) | 512 cells on each side | 512 cells along a row and 512 rows |
| Soil pile slope | at most 1 level above a neighbour along the grid, 2 levels above a diagonal neighbour | at most 1 level above each of the 6 neighbours |
| Tower footprint | 2 cells on each side | 4 cells in a rhombus |
| Undermining support zone | the footprint and a ring 1 cell wide | unchanged (14 cells for a tower) |
| Farm | a square 3 cells on each side, worked by 1 worker | a rhombus of 9 cells, worked by 1 worker |
| Charge shape | a box of whole prisms, at most 7 cells wide and deep and at most 7 levels high | at most 7 cells along a row, 7 rows deep and 7 levels high |
