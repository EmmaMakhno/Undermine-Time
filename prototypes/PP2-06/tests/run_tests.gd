## Tests of the support rules and of the digging rules the prototype uses.
## Run: godot --headless --path prototypes/PP2-06 --script res://tests/run_tests.gd
## Exit code: the number of failed tests.
## No rule identifier exists yet for GDD §6.2, §6.3 and §6.5 (files X1, W1 and W6 are not
## written); each test cites the GDD section and the system identifier of PLAN.md Part 5.
extends SceneTree

var failed := 0
var passed := 0


func _initialize() -> void:
	Cfg.load_all()
	for t in [
		"test_support_zone_of_tower_is_4_by_4",
		"test_support_zone_of_wall_cell_is_3_by_3",
		"test_open_cube_inside_roof_does_not_break_column",
		"test_open_cube_below_roof_breaks_column",
		"test_open_cube_breaks_column_with_solid_between",
		"test_one_column_holds_the_structure",
		"test_collapse_when_last_column_breaks",
		"test_column_keeps_material_and_sinks_by_open_cubes",
		"test_tower_sinks_by_most_of_its_footprint",
		"test_tower_loses_one_seventh_per_level",
		"test_tower_destroyed_when_top_below_ground_around",
		"test_wall_cell_collapses_alone_and_leaves_rubble",
		"test_roof_reaching_lowest_level_cannot_be_undermined",
		"test_lost_support_does_not_change_state",
		"test_structural_state_bands",
		"test_shoring_costs_timber_under_ground_only",
		"test_pile_three_high_reaches_two_cells",
		"test_pile_rule_diagonal_limit",
		"test_tunnel_slopes_evenly",
		"test_scenario_plan_collapses_west_tower_only",
		"test_ghost_timber_equals_paid_timber",
		"test_default_pile_site_keeps_full_pile_clear",
	]:
		call(t)
	print("tests: %d passed, %d failed" % [passed, failed])
	quit(failed)


func check(cond: bool, what: String) -> void:
	if cond:
		passed += 1
	else:
		failed += 1
		printerr("FAIL: " + what)


## A flat world of soil with its surface at level 0.
func flat(n: int) -> World:
	var w := World.new(n, n)
	for y in n:
		for x in n:
			var lv: Array = []
			for z in range(w.lmin, w.lmax + 1):
				lv.append(World.SOIL if z <= 0 else World.OPEN)
			w.set_column(x, y, lv)
	w.init_known()
	return w


func tower(w: World, x: int, y: int, h: int) -> Dictionary:
	var cells: Array = []
	var side := Cfg.ri("tower.footprint.side")
	for dy in side:
		for dx in side:
			cells.append(Vector2i(x + dx, y + dy))
	var id := w.add_structure("tower", "tower", cells, h, 7000)
	return w.structures[id]


# §6.5, W-SUPPORT: a tower on 2 × 2 cells has a support zone of 4 × 4 cells.
func test_support_zone_of_tower_is_4_by_4() -> void:
	var w := flat(10)
	var t := tower(w, 4, 4, 5)
	check(w.support_zone(t).size() == 16, "§6.5 tower support zone has 16 columns")


# §6.5, W-SUPPORT: the support zone of a wall cell is that cell and the 8 cells around it.
func test_support_zone_of_wall_cell_is_3_by_3() -> void:
	var w := flat(10)
	var id := w.add_structure("wall", "wall", [Vector2i(5, 5)], 3, 4200)
	check(w.support_zone(w.structures[id]).size() == 9, "§6.5 wall cell support zone has 9 columns")


# §6.5, W-SUPPORT: the roof is the top H cubes below the surface; an open cube in the roof
# does not break the column.
func test_open_cube_inside_roof_does_not_break_column() -> void:
	var w := flat(10)
	var t := tower(w, 4, 4, 5)
	check(w.roof_bottom(t) == -4, "§6.5 roof of a 5-level tower on level 0 ends at -4")
	w.remove_cube(3, 3, -4)
	check(w.column_supports(3, 3, w.roof_bottom(t)), "§6.5 open cube in the roof keeps the column")


# §6.5, W-SUPPORT: one open cube below the roof breaks the column.
func test_open_cube_below_roof_breaks_column() -> void:
	var w := flat(10)
	var t := tower(w, 4, 4, 5)
	w.remove_cube(3, 3, -5)
	check(not w.column_supports(3, 3, w.roof_bottom(t)), "§6.5 open cube at -5 breaks the column")
	check(w.supporting_columns(t) == 15, "§6.5 15 of 16 columns support")


# §6.5, W-SUPPORT: "whether or not solid ground lies between that cube and the roof".
func test_open_cube_breaks_column_with_solid_between() -> void:
	var w := flat(10)
	var t := tower(w, 4, 4, 5)
	w.remove_cube(3, 3, -7)
	check(w.is_open(3, 3, -7) and not w.is_open(3, 3, -6), "test set-up: -6 solid, -7 open")
	check(not w.column_supports(3, 3, w.roof_bottom(t)), "§6.5 open cube at -7 under solid -6 breaks the column")


func _break_all_but(w: World, s: Dictionary, keep: Vector2i, level: int) -> void:
	for c in w.support_zone(s):
		if c != keep:
			w.remove_cube(c.x, c.y, level)


# §6.5, W-SUPPORT: a single column left standing holds the whole structure up.
func test_one_column_holds_the_structure() -> void:
	var w := flat(10)
	var t := tower(w, 4, 4, 5)
	_break_all_but(w, t, Vector2i(6, 6), -5)
	check(t.alive and not t.collapsed, "§6.5 one supporting column holds the tower")
	check(w.supporting_columns(t) == 1, "§6.5 exactly one column supports")
	check(w.events.is_empty(), "§6.5 no collapse event while one column supports")


# §6.5, W-SUPPORT: when the last supporting column breaks, the structure collapses at once.
func test_collapse_when_last_column_breaks() -> void:
	var w := flat(10)
	var t := tower(w, 4, 4, 5)
	_break_all_but(w, t, Vector2i(6, 6), -5)
	w.remove_cube(6, 6, -6)
	check(t.collapsed, "§6.5 the tower collapses when the last column breaks")
	check(w.events.size() == 1 and w.events[0].id == t.id, "§6.5 one collapse event for the tower")


# §6.5, W-SUPPORT: what falls. Every column of the zone keeps its material; its surface sinks
# by the number of open cubes it held.
func test_column_keeps_material_and_sinks_by_open_cubes() -> void:
	var w := flat(10)
	var t := tower(w, 4, 4, 5)
	w.remove_cube(3, 3, -3)  # in the roof: also falls
	var before := _solid_count(w, 3, 3)
	_break_all_but(w, t, Vector2i(-1, -1), -5)
	check(_solid_count(w, 3, 3) == before - 1, "§6.5 the column keeps all its material")
	check(w.top(3, 3) == -2, "§6.5 the column with 2 open cubes sinks by 2 levels")
	check(w.top(6, 6) == -1, "§6.5 a column with 1 open cube sinks by 1 level")
	for z in range(w.lmin, w.top(3, 3) + 1):
		check(not w.is_open(3, 3, z), "§6.5 no open cube is left below the surface at %d" % z)


func _solid_count(w: World, x: int, y: int) -> int:
	var n := 0
	for z in range(w.lmin, w.lmax + 1):
		if not w.is_open(x, y, z):
			n += 1
	return n


# §6.5, W-SUPPORT: the tower sinks by the most that any of its four cells sank.
func test_tower_sinks_by_most_of_its_footprint() -> void:
	var w := flat(10)
	var t := tower(w, 4, 4, 5)
	w.remove_cube(5, 5, -6)  # a footprint cell holds 2 open cubes after the layer below
	_break_all_but(w, t, Vector2i(-1, -1), -5)
	check(t.sunk == 2, "§6.5 the tower sinks by 2, the most of its footprint")
	check(t.base == -2, "§6.5 the tower stands on level -2")
	check(t.alive, "§6.5 a collapse does not destroy a tower by itself")


# §6.5, W-SUPPORT: a sinking tower loses 1/7 of its maximum hit points per level.
func test_tower_loses_one_seventh_per_level() -> void:
	var w := flat(10)
	var t := tower(w, 4, 4, 5)
	w.remove_cube(5, 5, -6)
	_break_all_but(w, t, Vector2i(-1, -1), -5)
	var per: int = t.hp_max / Cfg.ri("tower.sink.damage_divisor")
	check(t.hp == t.hp_max - 2 * per, "§6.5 2 levels sunk cost 2/7 of the hit points")
	check(t.height == 5, "§6.5 the tower keeps its height")


# §6.5, W-SUPPORT: a tower whose top ends below the ground around its support zone is destroyed.
func test_tower_destroyed_when_top_below_ground_around() -> void:
	var w := flat(12)
	var t := tower(w, 5, 5, 2)
	# Roof 0..-1. Open everything below the roof in the zone: 6 open cubes per column.
	for c in w.support_zone(t):
		for z in range(-7, -1):
			w.mat[w.idx(c.x, c.y, z)] = World.OPEN
	w.check_support()
	check(t.sunk == 6, "§6.5 the tower sinks by 6 levels")
	check(not t.alive, "§6.5 a tower whose top is below the surrounding ground (0) is destroyed")


# §6.5, W-SUPPORT: a wall cell whose last supporting column breaks collapses alone; it is
# destroyed and leaves rubble (§6.3).
func test_wall_cell_collapses_alone_and_leaves_rubble() -> void:
	var w := flat(12)
	var ids: Array = []
	for x in range(3, 8):
		ids.append(w.add_structure("wall", "wall %d" % x, [Vector2i(x, 5)], 3, 4200))
	var mid: Dictionary = w.structures[ids[2]]  # x = 5
	for c in w.support_zone(mid):
		w.remove_cube(c.x, c.y, -4)
	check(not mid.alive, "§6.5 the undermined wall cell is destroyed")
	var others_alive := true
	for i in [0, 1, 3, 4]:
		others_alive = others_alive and w.structures[ids[i]].alive
	check(others_alive, "§6.5 the other wall cells stand, each by its own support (§5.4)")
	check(w.rubble[w.idx(5, 5, w.top(5, 5))] == 1, "§6.3 the destroyed wall cell leaves rubble")


# §6.5, W-SUPPORT: a structure so tall that its roof reaches level -7 cannot be undermined.
func test_roof_reaching_lowest_level_cannot_be_undermined() -> void:
	var w := flat(10)
	var t := tower(w, 4, 4, 8)
	check(w.roof_bottom(t) == -7, "§6.5 the roof of an 8-level tower on level 0 reaches -7")
	for c in w.support_zone(t):
		w.remove_cube(c.x, c.y, -7)
	check(t.alive and not t.collapsed, "§6.5 the tower cannot be undermined")


# §6.5: lost support never changes the structural state.
func test_lost_support_does_not_change_state() -> void:
	var w := flat(10)
	var t := tower(w, 4, 4, 5)
	_break_all_but(w, t, Vector2i(6, 6), -5)
	check(w.structural_state(t) == "Stable" and t.hp == t.hp_max, "§6.5 the state stays Stable")


# §6.5: Stable above 2/3, Compromised from 1/3 to 2/3, Critical below 1/3.
func test_structural_state_bands() -> void:
	var w := flat(4)
	var s := {"alive": true, "hp": 0, "hp_max": 3000}
	var cases := [[3000, "Stable"], [2001, "Stable"], [2000, "Compromised"], [1000, "Compromised"],
		[999, "Critical"], [1, "Critical"]]
	for c in cases:
		s.hp = c[0]
		check(w.structural_state(s) == c[1], "§6.5 %d of 3000 is %s" % [c[0], c[1]])


# §6.2, X-DIG: removing a cube with ground above it costs 1 timber; with open sky, none.
func test_shoring_costs_timber_under_ground_only() -> void:
	var w := flat(6)
	check(w.remove_cube(2, 2, 0) == 0, "§6.2 the surface cube costs no timber")
	check(w.remove_cube(2, 2, -1) == 0, "§6.2 the cube under it now has open sky: no timber")
	var cost := Cfg.ri("excavation.shoring.timber_cost")
	check(w.remove_cube(3, 2, -1) == cost, "§6.2 a cube with ground above costs the shoring timber")
	check(w.shored[w.idx(3, 2, -1)] == 1, "§6.2 the dug space is shored")


# §6.3, W-SOIL: a pile 3 levels high reaches 2 cells out from its top in every grid direction.
func test_pile_three_high_reaches_two_cells() -> void:
	var w := flat(21)
	var c := Vector2i(10, 10)
	var guard := 0
	while w.top(c.x, c.y) < 3 and guard < 400:
		guard += 1
		w.add_soil_on_top(c.x, c.y)
		while w.settling_pending():
			w.settle(Cfg.ri("soil.slide.tick_count_max"))
	check(w.top(c.x, c.y) == 3, "§6.3 the pile reaches 3 levels")
	check(w.top(c.x + 2, c.y) == 1 and w.top(c.x + 3, c.y) == 0, "§6.3 it reaches 2 cells out to the east")
	check(w.top(c.x, c.y - 2) == 1 and w.top(c.x, c.y - 3) == 0, "§6.3 it reaches 2 cells out to the south")


# §6.3, W-SOIL: soil stands at most 2 levels above a diagonal neighbour, 1 above a grid neighbour.
func test_pile_rule_diagonal_limit() -> void:
	var w := flat(21)
	for i in 60:
		w.add_soil_on_top(10, 10)
		while w.settling_pending():
			w.settle(Cfg.ri("soil.slide.tick_count_max"))
	var ok := true
	for y in range(1, 20):
		for x in range(1, 20):
			for k in 8:
				var d: Vector2i = World.DIR8[k]
				var lim := 1 if k < 4 else 2
				if w.top(x, y) - w.top(x + d.x, y + d.y) > lim:
					ok = false
	check(ok, "§6.3 every slope meets the pile rule after settling")


# §18.9: between two points at different levels the tunnel slopes evenly.
func test_tunnel_slopes_evenly() -> void:
	var w := flat(20)
	var crew := Crew.new(w)
	var t := DrawTools.new(w, crew)
	var path := t.tunnel_path([Vector3i(2, 2, 0), Vector3i(2, 7, -5)])
	var levels: Array = []
	for e in path:
		levels.append(e[1])
	check(levels == [0, -1, -2, -3, -4, -5], "§18.9 levels 0 to -5 over 6 cells: %s" % [levels])
	var steep := t.tunnel_path([Vector3i(2, 2, 0), Vector3i(2, 4, -5)])
	var any_steep := false
	for e in steep:
		any_steep = any_steep or e[2]
	check(any_steep, "§18.9, §10.5 a slope of more than 1 level per cell is marked")


# §6.5 on the prototype map: the plan of the help page collapses the west tower and no wall cell.
func test_scenario_plan_collapses_west_tower_only() -> void:
	var main = load("res://scripts/main.gd").new()
	main.world = Scenario.build()
	main.crew = Crew.new(main.world)
	var plan: Array = main.plan_orders()
	for o in plan:
		for c in o[1]:
			if main.world.m(c.x, c.y, c.z) != World.OPEN:
				main.world.remove_cube(c.x, c.y, c.z)
	var names: Array = []
	for e in main.world.events:
		names.append(e.name)
	check(names == ["west tower"], "§6.5 only the west tower collapses: %s" % [names])
	main.free()


## Runs the workers as the game does (Main.sim_tick without drawing) until no order is left or
## `limit` ticks have passed. Returns the number of ticks.
func run_crew(w: World, crew: Crew, limit: int) -> int:
	var interval := Cfg.ri("sim.slow_update.interval")
	var slides := Cfg.ri("soil.slide.tick_count_max")
	while not crew.orders.is_empty() and crew.tick < limit:
		var before := w.events.size()
		crew.step()
		if crew.tick % interval == 0 and w.settle(slides) > 0:
			crew.relocate_all()
		if w.events.size() > before:
			crew.relocate_all()
	return crew.tick


# §18.9 with §6.2 (X-DIG), question 5 of the task file: the ghost's shoring timber is the timber
# the workers pay. The volumes are the probe of review round 1 (difference 1): on the prototype
# map with every cube known, x 28 to 34, y 7 to 13, cut at +2, depth 2 and depth 3: the paid
# timber equals the ghost's. The same rectangle cut at 0 with depth 2 lies under the hill: there
# the hill's soil slides into the dug cells by the pile rule (§6.3) before the cubes under it are
# dug, so less is paid than the ghost shows; the check is that the ghost's timber is the most.
func test_ghost_timber_equals_paid_timber() -> void:
	for probe in [[2, 2], [2, 3], [0, 2]]:
		var level: int = probe[0]
		var d: int = probe[1]
		var w := Scenario.build()
		w.known.fill(1)
		var crew := Crew.new(w)
		var t := DrawTools.new(w, crew)
		t.start(DrawTools.VOLUME)
		t.vol_a = Vector2i(28, 7)
		t.vol_b = Vector2i(34, 13)
		t.vol_level = level
		t.vol_phase = 2
		t.depth = d
		var g := t.compute_ghost()
		crew.add_order("excavation volume", g.order, Vector2i(-1, -1), false, false)
		var ticks := run_crew(w, crew, Cfg.ri("sim.tick.rate") * 600)
		print("probe cut %+d depth %d: ghost %d cubes, timber %d; paid timber %d, cubes removed %d, ticks %d" % [
			level, d, g.ok, g.timber, w.timber_used, w.cubes_removed, ticks])
		check(crew.orders.is_empty(), "§6.2 the probe volume cut %+d depth %d is dug out" % [level, d])
		if level == 2:
			check(w.timber_used == g.timber, "§18.9 cut %+d depth %d: ghost timber %d, paid %d" % [level, d, g.timber, w.timber_used])
		else:
			check(w.timber_used <= g.timber, "§18.9 cut %+d depth %d: paid %d is at most the ghost's %d" % [level, d, w.timber_used, g.timber])


# §6.3 (X-SPOIL), question 6 of the task file, option 1: the default pile site of the hint's
# tunnel is one where the pile at its full size keeps pile.gap_cells free cells to every
# structure and to every cell of the order.
func test_default_pile_site_keeps_full_pile_clear() -> void:
	var main = load("res://scripts/main.gd").new()
	main.world = Scenario.build()
	main.crew = Crew.new(main.world)
	var w: World = main.world
	var cubes: Array = main.plan_orders()[0][1]
	var site: Vector2i = main.crew.default_pile_site(cubes)
	var shape := w.pile_shape(site, cubes.size())
	var gap := int(Cfg.p("pile", "gap_cells"))
	var cols := {}
	for c in cubes:
		cols[Vector2i(c.x, c.y)] = true
	var clear := true
	for p in shape:
		for dy in range(-gap, gap + 1):
			for dx in range(-gap, gap + 1):
				var a: Vector2i = p + Vector2i(dx, dy)
				if w.inside(a.x, a.y) and (w.occ[w.col(a.x, a.y)] != 0 or cols.has(a)):
					clear = false
	check(site != main.crew.camp and shape.size() > 0, "§6.3 a site near the order is found: %s" % [site])
	check(clear, "§6.3 the full pile at %s keeps %d free cells to structures and the order" % [site, gap])
	main.free()
