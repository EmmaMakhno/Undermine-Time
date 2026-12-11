## Prototype PP2-06 (risk RD-09): digging, level views with several levels at once, drawing
## tools with shoring and pile sites, and undermining by GDD §6.5.
## Run modes (user arguments after "--"):
##   (none)        the game for the owner
##   --autoplay    no window: gives the orders of the hint of the help page, runs the
##                 simulation to the collapse and prints the game time (docs/measurements/PP2-06.md)
## The scene property `shot` builds a fixed state for a picture (shots/*.tscn).
extends Node3D

@export var shot := ""

var world: World
var crew: Crew
var view: ViewState
var tools: DrawTools
var render: Render
var hud: Hud
var cam: Camera3D

var cam_target := Vector3(20, 0, -16)
var cam_yaw := 0.0
var cam_pitch := 55.0
var cam_dist := 46.0

var first_order_ms := -1
var first_order_tick := -1
var collapse_ms := -1
var collapse_tick := -1
var collapse_text := ""
var result_path := ""
var orders_given := 0
var help_opened := 0
var shot_clock_ms := -1   # pictures only: the clock value to show, from proto.cfg [shot]; -1: the real clock
var _prev_tool := DrawTools.NONE
var _vol_release_y := 0.0
var _vol_depth_base := 1
var _slow_interval := 4
var _slides_max := 500
var _held_keys: Array = []


func _ready() -> void:
	Cfg.load_all()
	_slow_interval = Cfg.ri("sim.slow_update.interval")
	_slides_max = Cfg.ri("soil.slide.tick_count_max")
	Engine.physics_ticks_per_second = Cfg.ri("sim.tick.rate")
	if "--autoplay" in OS.get_cmdline_user_args():
		_autoplay()
		return
	_new_game()
	_build_scene()
	if shot != "":
		_make_shot(shot)


func _new_game() -> void:
	world = Scenario.build()
	crew = Crew.new(world)
	view = ViewState.new()
	tools = DrawTools.new(world, crew)
	first_order_ms = -1
	first_order_tick = -1
	collapse_ms = -1
	collapse_tick = -1
	collapse_text = ""
	orders_given = 0


func _build_scene() -> void:
	for c in get_children():
		c.queue_free()
	cam_pitch = float(Cfg.p("view", "camera_pitch_deg"))
	cam_dist = float(Cfg.p("view", "camera_distance"))
	var env := WorldEnvironment.new()
	var e := Environment.new()
	e.background_mode = Environment.BG_COLOR
	e.background_color = Color(0.09, 0.1, 0.13)
	e.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	e.ambient_light_color = Color(0.75, 0.75, 0.78)
	e.ambient_light_energy = 0.8
	env.environment = e
	add_child(env)
	var sun := DirectionalLight3D.new()
	sun.rotation_degrees = Vector3(-58, -35, 0)
	sun.light_energy = 0.9
	add_child(sun)
	cam = Camera3D.new()
	cam.fov = 50
	add_child(cam)
	render = Render.new()
	add_child(render)
	render.setup(world, crew, view, tools)
	render.selected = _structure_named("west tower")
	hud = Hud.new()
	add_child(hud)
	hud.help.visible = shot == ""
	_place_camera()


func _structure_named(n: String) -> int:
	for s in world.structures:
		if s.name == n:
			return s.id
	return -1


func _place_camera() -> void:
	var p := deg_to_rad(cam_pitch)
	var off := Vector3(sin(cam_yaw) * cos(p), sin(p), cos(cam_yaw) * cos(p)) * cam_dist
	cam.position = cam_target + off
	cam.look_at(cam_target, Vector3.UP)


# ---------------------------------------------------------------- simulation

func _physics_process(_delta: float) -> void:
	if world == null or shot != "":
		return
	sim_tick()


func sim_tick() -> void:
	var before := world.events.size()
	crew.step()
	if crew.tick % _slow_interval == 0:
		if world.settle(_slides_max) > 0:
			crew.relocate_all()
	if world.events.size() > before:
		crew.relocate_all()
		_on_events(before)
	if crew.tick % _slow_interval == 0 or world.events.size() > before:
		if render:
			render.terrain_dirty = true


func _on_events(from: int) -> void:
	for i in range(from, world.events.size()):
		var ev: Dictionary = world.events[i]
		var s: Dictionary = world.structures[ev.id]
		var txt: String = "%s collapsed" % s.name.capitalize()
		if s.kind == "tower":
			txt += ", sank %d level%s" % [ev.sink, "" if ev.sink == 1 else "s"]
			txt += (" and was destroyed" if ev.destroyed else ", hit points %d of %d (%s)" % [s.hp, s.hp_max, world.structural_state(s)])
			if collapse_tick < 0 and first_order_tick >= 0:
				collapse_tick = crew.tick
				collapse_ms = Time.get_ticks_msec()
				collapse_text = txt
				_write_result(true)
		else:
			txt += " and was destroyed"
		if hud:
			hud.say(txt, 8.0)


## Minutes and seconds of `ms`. In a picture the clock shows the fixed value of proto.cfg
## [shot], so that the picture does not depend on the time its capture takes.
func _elapsed_text(ms: int) -> String:
	if shot_clock_ms >= 0:
		ms = shot_clock_ms
	var s := ms / 1000
	return "%d:%02d" % [s / 60, s % 60]


func _result_file() -> String:
	var dir := OS.get_executable_path().get_base_dir()
	if OS.has_feature("editor") or dir == "":
		dir = ProjectSettings.globalize_path("user://")
	return dir.path_join("PP2-06-result.txt")


func _write_result(done: bool) -> void:
	if shot != "":
		return
	var now := Time.get_ticks_msec()
	var real_ms := (collapse_ms if done else now) - first_order_ms
	var game_ticks := (collapse_tick if done else crew.tick) - first_order_tick
	var rate := Cfg.ri("sim.tick.rate")
	var lines := [
		"Undermine Time prototype PP2-06, RD-09 test result",
		"date (UTC): " + Time.get_datetime_string_from_system(true),
		"tower collapsed: " + ("yes" if done else "no"),
		"time from the first order to %s: %d s (%s)" % ["the collapse" if done else "closing the program", real_ms / 1000, _elapsed_text(real_ms)],
		"game time from the first order: %d s" % (game_ticks / rate),
		"what happened: " + (collapse_text if done else "-"),
		"orders given: %d" % orders_given,
		"cubes removed: %d; timber used for shoring: %d; soil cubes piled: %d" % [world.cubes_removed, world.timber_used, crew.soil_piled],
		"help page opened: %d times" % help_opened,
	]
	var path := _result_file()
	var f := FileAccess.open(path, FileAccess.WRITE)
	if f == null:
		path = ProjectSettings.globalize_path("user://PP2-06-result.txt")
		f = FileAccess.open(path, FileAccess.WRITE)
	if f != null:
		f.store_string("\n".join(lines) + "\n")
		f.close()
		result_path = path


func _notification(what: int) -> void:
	if what == NOTIFICATION_WM_CLOSE_REQUEST and first_order_ms >= 0 and collapse_ms < 0 and shot == "":
		_write_result(false)


# ---------------------------------------------------------------- frame

func _process(delta: float) -> void:
	if world == null or render == null:
		return
	var keys: Array = []
	for k in range(1, 8):
		if Input.is_physical_key_pressed(KEY_0 + k):
			keys.append(k)
	view.process(Time.get_ticks_msec() / 1000.0, keys, Input.is_physical_key_pressed(KEY_U))
	if view.changed:
		view.changed = false
		render.terrain_dirty = true
		_update_hover()
	_move_camera(delta)
	if render.terrain_dirty:
		render.rebuild_terrain()
	render.update_structures(delta)
	render.update_workers(delta)
	render.update_overlays()
	hud.tick(delta)
	_update_text()


func _move_camera(delta: float) -> void:
	var mv := Vector2.ZERO
	if Input.is_physical_key_pressed(KEY_W) or Input.is_physical_key_pressed(KEY_UP):
		mv.y += 1
	if Input.is_physical_key_pressed(KEY_S) or Input.is_physical_key_pressed(KEY_DOWN):
		mv.y -= 1
	if Input.is_physical_key_pressed(KEY_A) or Input.is_physical_key_pressed(KEY_LEFT):
		mv.x -= 1
	if Input.is_physical_key_pressed(KEY_D) or Input.is_physical_key_pressed(KEY_RIGHT):
		mv.x += 1
	var turn := 0.0
	if Input.is_physical_key_pressed(KEY_Q):
		turn -= 1.0
	if Input.is_physical_key_pressed(KEY_E):
		turn += 1.0
	if mv != Vector2.ZERO or turn != 0.0:
		var fwd := Vector3(-sin(cam_yaw), 0, -cos(cam_yaw))
		var right := Vector3(cos(cam_yaw), 0, -sin(cam_yaw))
		cam_target += (fwd * mv.y + right * mv.x) * delta * cam_dist * 0.5
		cam_yaw += turn * delta * 1.5
		_place_camera()
		_update_hover()


func _update_text() -> void:
	var lines: Array = []
	lines.append("View: " + view.describe())
	var t: String = "Tool: " + DrawTools.TOOL_NAMES[tools.tool]
	if tools.tool == DrawTools.TUNNEL:
		t += "  width %d, height %d  ([ ] width, Shift+[ ] height)" % [tools.width, tools.height]
	if tools.tool == DrawTools.VOLUME:
		t += "  depth %d" % tools.depth
	if tools.tool != DrawTools.NONE:
		t += "  mining " + ("on" if tools.mining else "off") + " (M)"
	lines.append(t)
	lines.append("Workers: %d of %d busy; orders: %d with %d cubes left; timber %d%s" % [
		crew.busy_count(), crew.workers.size(), crew.orders.size(), crew.cubes_left(),
		crew.timber, "  — NO TIMBER for shoring" if crew.no_timber else ""])
	lines.append("Dug: %d cubes; mined: stone %d, ore %d, crystal %d" % [world.cubes_removed,
		crew.mined[World.STONE], crew.mined[World.ORE], crew.mined[World.CRYSTAL]])
	if tools.pile_site.x >= 0:
		lines.append("Pile site set by you: (%d, %d)" % [tools.pile_site.x, tools.pile_site.y])
	if render.selected >= 0:
		var s: Dictionary = world.structures[render.selected]
		lines.append("")
		lines.append("Selected: %s, height %d, stands on level %+d%s" % [s.name, s.height, s.base,
			(", sank %d" % s.sunk) if s.sunk > 0 else ""])
		var state := "Collapsing" if render.is_falling(s.id) else world.structural_state(s)
		lines.append("  hit points %d of %d: %s" % [s.hp, s.hp_max, state])
		if s.alive:
			var rb := world.roof_bottom(s)
			var zone := world.support_zone(s)
			lines.append("  support zone %d columns; still supporting: %d" % [zone.size(), world.supporting_columns(s)])
			if rb > world.lmin:
				lines.append("  roof: levels %+d to %+d; a column breaks with one open cube from %+d down to %+d" % [s.base, rb, rb - 1, world.lmin])
			else:
				lines.append("  roof reaches level %+d: it cannot be undermined" % world.lmin)
	var falling: Array = []
	for st in world.structures:
		if render.is_falling(st.id):
			falling.append(st.name)
	if not falling.is_empty():
		lines.append("Collapsing: " + ", ".join(PackedStringArray(falling)))
	lines.append("")
	if first_order_ms < 0:
		lines.append("Clock: starts with your first order")
	elif collapse_ms < 0:
		lines.append("Clock: %s" % _elapsed_text(Time.get_ticks_msec() - first_order_ms))
	else:
		lines.append("Clock stopped at %s: %s" % [_elapsed_text(collapse_ms - first_order_ms), collapse_text])
		if result_path != "":
			lines.append("Result written to " + result_path)
	lines.append("H: instructions   Ctrl+R: start again")
	hud.status.text = "\n".join(lines)
	if not tools.ghost.is_empty():
		hud.ghost_label.text = tools.ghost.label
		var mp := get_viewport().get_mouse_position()
		hud.ghost_label.position = mp + Vector2(22, 18)
	else:
		hud.ghost_label.text = ""
	if collapse_ms >= 0:
		hud.big.text = "Tower collapsed after %s" % _elapsed_text(collapse_ms - first_order_ms)
	elif first_order_ms >= 0:
		hud.big.text = _elapsed_text(Time.get_ticks_msec() - first_order_ms)
	else:
		hud.big.text = ""


# ---------------------------------------------------------------- picking

## The cell under the mouse and the level a click there uses. In a level view the cell lies on
## the cut level (§18.5); in the surface view it is the ground, and the level is the surface.
func pick(mouse: Vector2) -> Vector3i:
	var o := cam.project_ray_origin(mouse)
	var d := cam.project_ray_normal(mouse)
	var hl := render.hl
	if view.is_level_view():
		var lv := view.work_level()
		var yv := (lv + 0.5) * hl
		if absf(d.y) < 1e-5:
			return Vector3i(-1, -1, 0)
		var t := (yv - o.y) / d.y
		if t < 0:
			return Vector3i(-1, -1, 0)
		var p := o + d * t
		var c := Vector2i(floori(p.x), floori(-p.z))
		if not world.inside(c.x, c.y):
			return Vector3i(-1, -1, 0)
		return Vector3i(c.x, c.y, lv)
	var t2 := 0.0
	while t2 < 300.0:
		var p := o + d * t2
		var c := Vector2i(floori(p.x), floori(-p.z))
		if world.inside(c.x, c.y):
			var top_y := (world.top(c.x, c.y) + 1) * hl
			var o2 := world.occ[world.col(c.x, c.y)]
			if o2 != 0 and world.structures[o2 - 1].alive:
				var s: Dictionary = world.structures[o2 - 1]
				top_y = (s.base + 1 + s.height) * hl
			if p.y <= top_y:
				return Vector3i(c.x, c.y, world.top(c.x, c.y))
		elif p.y < world.lmin * hl:
			break
		t2 += 0.04
	return Vector3i(-1, -1, 0)


func _update_hover() -> void:
	if cam == null or shot != "":
		return
	var h := pick(get_viewport().get_mouse_position())
	tools.hover = h
	if tools.tool == DrawTools.VOLUME and tools.vol_phase == 1 and h.x >= 0:
		tools.vol_b = Vector2i(h.x, h.y)
	if tools.tool == DrawTools.TUNNEL or tools.tool == DrawTools.VOLUME:
		tools.compute_ghost()


# ---------------------------------------------------------------- input

func _unhandled_input(ev: InputEvent) -> void:
	if world == null or shot != "":
		return
	if ev is InputEventMouseMotion:
		if tools.tool == DrawTools.VOLUME and tools.vol_phase == 2:
			var dz := int((ev.position.y - _vol_release_y) / 30.0)
			tools.set_depth(_vol_depth_base + dz)
			tools.compute_ghost()
		else:
			_update_hover()
		if ev.button_mask & MOUSE_BUTTON_MASK_MIDDLE:
			cam_yaw -= ev.relative.x * 0.006
			cam_pitch = clampf(cam_pitch + ev.relative.y * 0.2, 25.0, 89.0)
			_place_camera()
	elif ev is InputEventMouseButton:
		_mouse_button(ev)
	elif ev is InputEventKey and ev.pressed and not ev.echo:
		_key(ev)


func _mouse_button(ev: InputEventMouseButton) -> void:
	if ev.button_index == MOUSE_BUTTON_WHEEL_UP or ev.button_index == MOUSE_BUTTON_WHEEL_DOWN:
		if not ev.pressed:
			return
		var up := ev.button_index == MOUSE_BUTTON_WHEEL_UP
		if tools.tool == DrawTools.VOLUME and tools.vol_phase == 2:
			_vol_depth_base += -1 if up else 1
			tools.set_depth(tools.depth + (-1 if up else 1))
			tools.compute_ghost()
		else:
			cam_dist = clampf(cam_dist * (0.9 if up else 1.1), 8.0, 120.0)
			_place_camera()
			_update_hover()
		return
	if ev.button_index == MOUSE_BUTTON_RIGHT and ev.pressed:
		render.selected = -1
		return
	if ev.button_index != MOUSE_BUTTON_LEFT:
		return
	var h := pick(ev.position)
	if ev.pressed:
		match tools.tool:
			DrawTools.NONE:
				render.selected = _structure_near(h)
			DrawTools.TUNNEL:
				if h.x >= 0:
					tools.points.append(h)
					tools.compute_ghost()
			DrawTools.VOLUME:
				if not view.is_level_view():
					hud.say("The excavation volume is drawn in a level view: press 1 to 7 first.")
				elif tools.vol_phase == 2:
					_confirm()
				elif h.x >= 0:
					tools.vol_a = Vector2i(h.x, h.y)
					tools.vol_b = tools.vol_a
					tools.vol_level = h.z
					tools.vol_phase = 1
					tools.compute_ghost()
			DrawTools.PILE:
				if h.x >= 0:
					var c := Vector2i(h.x, h.y)
					if world.occ[world.col(c.x, c.y)] != 0:
						hud.say("A pile site cannot be on a structure.")
					else:
						tools.pile_site = c
						hud.say("Pile site set at (%d, %d). Backspace in the P tool clears it." % [c.x, c.y])
						tools.tool = _prev_tool
						tools.compute_ghost()
	else:
		if tools.tool == DrawTools.VOLUME and tools.vol_phase == 1:
			tools.vol_phase = 2
			_vol_release_y = ev.position.y
			_vol_depth_base = tools.depth
			tools.compute_ghost()


func _structure_near(h: Vector3i) -> int:
	if h.x < 0:
		return -1
	var best := -1
	var best_d := 1 << 30
	for s in world.structures:
		if not s.alive:
			continue
		for c in s.cells:
			var d := maxi(absi(c.x - h.x), absi(c.y - h.y))
			if d <= 1 and d < best_d:
				best = s.id
				best_d = d
	return best


func _key(ev: InputEventKey) -> void:
	var k := ev.physical_keycode
	if k >= KEY_0 and k <= KEY_7:
		view.number_key(k - KEY_0, Input.is_physical_key_pressed(KEY_U))
		return
	match k:
		KEY_H:
			hud.help.visible = not hud.help.visible
			if hud.help.visible:
				help_opened += 1
		KEY_V:
			view.cycle_style()
		KEY_T:
			tools.start(DrawTools.TUNNEL)
			_update_hover()
		KEY_X:
			tools.start(DrawTools.VOLUME)
			if not view.is_level_view():
				hud.say("Excavation volume: switch to a level view (1 to 7), then drag a rectangle.")
		KEY_P:
			if tools.tool == DrawTools.PILE:
				tools.tool = _prev_tool
			else:
				_prev_tool = tools.tool
				tools.tool = DrawTools.PILE
				hud.say("Click the cell where the dug soil goes.")
		KEY_M:
			tools.mining = not tools.mining
			tools.compute_ghost()
		KEY_BRACKETLEFT, KEY_BRACKETRIGHT:
			var dv := 1 if k == KEY_BRACKETRIGHT else -1
			if ev.shift_pressed:
				tools.set_height(tools.height + dv)
			else:
				tools.set_width(tools.width + dv)
			tools.compute_ghost()
		KEY_ESCAPE:
			if tools.tool == DrawTools.NONE:
				hud.help.visible = false
			tools.cancel()
		KEY_BACKSPACE:
			if tools.tool == DrawTools.PILE:
				tools.pile_site = Vector2i(-1, -1)
				tools.tool = _prev_tool
				hud.say("Pile site cleared: the workers choose it.")
			else:
				tools.remove_last()
			tools.compute_ghost()
		KEY_ENTER, KEY_KP_ENTER:
			_confirm()
		KEY_HOME:
			cam_target = Vector3(20, 0, -16)
			cam_yaw = 0.0
			cam_pitch = float(Cfg.p("view", "camera_pitch_deg"))
			cam_dist = float(Cfg.p("view", "camera_distance"))
			_place_camera()
		KEY_R:
			if ev.ctrl_pressed:
				_new_game()
				_build_scene()
				hud.help.visible = false


## Gives the drawn order to the workers (§18.9): Enter replaces the orders, Shift+Enter adds it
## to the end of the queue.
func _confirm() -> void:
	var append := Input.is_key_pressed(KEY_SHIFT)
	if tools.tool == DrawTools.TUNNEL:
		if tools.points.size() < 2:
			hud.say("A tunnel needs a start and at least one more point.")
			return
		tools.hover = Vector3i(-1, -1, 0)
	elif tools.tool == DrawTools.VOLUME:
		if tools.vol_phase != 2:
			hud.say("Drag a rectangle first.")
			return
	else:
		return
	var g := tools.compute_ghost()
	if g.is_empty() or g.order.is_empty():
		hud.say("The order has no cube that can be dug.")
		return
	give_order(DrawTools.TOOL_NAMES[tools.tool], g.order, tools.pile_site, tools.mining, append)
	hud.say("Order given: %d cubes%s." % [g.order.size(), " (added to the queue)" if append else ""])
	tools.start(tools.tool)
	_update_hover()


func give_order(kind: String, cubes: Array, pile: Vector2i, mining: bool, append: bool) -> void:
	crew.add_order(kind, cubes, pile, mining, append)
	orders_given += 1
	if first_order_ms < 0:
		first_order_ms = Time.get_ticks_msec()
		first_order_tick = crew.tick


# ---------------------------------------------------------------- the plan of the hint

## The orders of the hint on the help page, built with the same tools as the player's clicks.
func plan_orders() -> Array:
	var t := DrawTools.new(world, crew)
	var tw := int(Cfg.p("base", "tower_west_x"))
	var row := int(Cfg.p("base", "wall_row"))
	var side := Cfg.ri("tower.footprint.side")
	var ring := Cfg.ri("undermining.support.ring_width")
	var tower: Dictionary = world.structures[_structure_named("west tower")]
	var under := world.roof_bottom(tower) - 1
	var zone_south := row - side + 1 - ring
	var tx := tw
	t.start(DrawTools.TUNNEL)
	var y0 := 12
	var z0 := world.top(tx, y0)
	t.points = [Vector3i(tx, y0, z0), Vector3i(tx, y0 + (z0 - under), under),
		Vector3i(tx, zone_south - 1, under)]
	t.hover = Vector3i(-1, -1, 0)
	var g1 := t.compute_ghost()
	t.start(DrawTools.VOLUME)
	t.vol_a = Vector2i(tw - ring, zone_south)
	t.vol_b = Vector2i(tw + side - 1 + ring, row + ring)
	t.vol_level = under
	t.vol_phase = 2
	t.depth = 1
	var g2 := t.compute_ghost()
	return [["tunnel", g1.order, false], ["excavation volume", g2.order, true]]


func _autoplay() -> void:
	_new_game()
	var plan := plan_orders()
	for o in plan:
		give_order(o[0], o[1], Vector2i(-1, -1), false, o[2])
	var rate := Cfg.ri("sim.tick.rate")
	var limit := rate * 3600
	var t0 := Time.get_ticks_msec()
	while collapse_tick < 0 and crew.tick < limit:
		sim_tick()
	var secs := float(crew.tick) / rate
	var out := "autoplay: tunnel %d cubes, volume %d cubes; collapse after %d ticks = %d s of game time (%d min %d s); cubes removed %d; timber used %d; soil piled %d; computer time %d ms; %s" % [
		plan[0][1].size(), plan[1][1].size(), crew.tick, int(secs), int(secs) / 60, int(secs) % 60,
		world.cubes_removed, world.timber_used, crew.soil_piled, Time.get_ticks_msec() - t0,
		collapse_text if collapse_text != "" else "NO COLLAPSE"]
	print(out)
	get_tree().quit(0 if collapse_tick >= 0 else 1)


# ---------------------------------------------------------------- pictures

func _make_shot(name: String) -> void:
	var plan := plan_orders()
	var west: Dictionary = world.structures[_structure_named("west tower")]
	match name:
		"base_above":
			cam_target = Vector3(20, 0, -19)
			cam_dist = 40.0
			cam_pitch = 52.0
			render.selected = -1
		"level_multi":
			_dig_all(plan[0][1])
			var vol: Array = plan[1][1]
			_dig_all(vol.slice(0, 9))
			view.set_multi([-5, -4, -3])
			first_order_ms = Time.get_ticks_msec()
			shot_clock_ms = int(Cfg.p("shot", "level_multi_clock_ms"))
			cam_target = Vector3(12, -2, -17)
			cam_dist = 30.0
			cam_pitch = 62.0
		"tools":
			# The hint's tunnel is dug; the player draws a wider tunnel along it. The cubes next to
			# the dug tunnel are known, so the ghost shows their cost with shoring timber.
			_dig_all(plan[0][1])
			view.set_cut(-5)
			tools.start(DrawTools.TUNNEL)
			tools.width = 3
			tools.points = [Vector3i(10, 14, -2)]
			tools.hover = Vector3i(10, 21, -5)
			tools.pile_site = Vector2i(14, 9)
			tools.compute_ghost()
			cam_target = Vector3(11, -2, -15)
			cam_dist = 26.0
			cam_pitch = 60.0
			hud.ghost_label.text = tools.ghost.label
		"support_before":
			_dig_all(plan[0][1])
			var vol2: Array = plan[1][1]
			_dig_all(vol2.slice(0, vol2.size() - 1))
			view.set_cut(-5)
			render.selected = west.id
			first_order_ms = Time.get_ticks_msec()
			shot_clock_ms = int(Cfg.p("shot", "support_before_clock_ms"))
			cam_target = Vector3(11, -3, -21)
			cam_dist = 22.0
			cam_pitch = 64.0
		"tower_after":
			first_order_ms = Time.get_ticks_msec()
			shot_clock_ms = int(Cfg.p("shot", "tower_after_clock_ms"))
			first_order_tick = 0
			_dig_all(plan[0][1])
			_dig_all(plan[1][1])
			_on_events(0)
			render.animate_now()
			render.selected = west.id
			cam_target = Vector3(12, 0, -23)
			cam_dist = 20.0
			cam_pitch = 30.0
			cam_yaw = 0.5
		"collapsing":
			# A wall cell west of the west tower whose 9 support columns are broken at -3, under
			# its roof of 3 levels: it collapses and is drawn falling, with the state Collapsing.
			var cell: Dictionary = world.structures[_structure_named("wall cell 6")]
			for c in world.support_zone(cell):
				world.remove_cube(c.x, c.y, world.roof_bottom(cell) - 1)
			_on_events(0)
			render.freeze_fall = true
			render.start_fall(cell.id, 0.55)
			render.selected = cell.id
			cam_target = Vector3(7, 0, -24)
			cam_dist = 18.0
			cam_pitch = 35.0
			cam_yaw = 0.4
		"cut_above":
			# A level view above ground, cut at +3 (U with 3): the towers, 5 levels high, are cut
			# through and drawn up to level +3; the wall and the gate, 3 levels high, whole.
			view.set_cut(3)
			render.selected = -1
			cam_target = Vector3(19, 0, -24)
			cam_dist = 30.0
			cam_pitch = 40.0
	render.terrain_dirty = true
	_place_camera()
	if tools.tool != DrawTools.NONE:
		tools.compute_ghost()
	await get_tree().process_frame
	if name == "tools":
		var sp := cam.unproject_position(render.cube_xform(10, 21, -5).origin)
		hud.ghost_label.position = sp + Vector2(22, 18)


func _dig_all(cubes: Array) -> void:
	for c in cubes:
		if world.m(c.x, c.y, c.z) != World.OPEN:
			crew.timber -= world.remove_cube(c.x, c.y, c.z)
	crew.relocate_all()
