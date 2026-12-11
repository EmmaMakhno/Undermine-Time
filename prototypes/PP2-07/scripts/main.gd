# Showcase scene of the art test (task PP2-07). Builds terrain, figures and structures by
# code, moves the figures by computed motion, and lets the viewer orbit the camera and
# step through the stops.
#
# Environment variables for pictures (tools/picture/render.sh):
#   PP2_07_STOP  name of the stop to show at start (see STOPS)
#   PP2_07_TIME  animation time at start, seconds
#   PP2_07_MOVE  movement shown by every figure (see Figure.MODES)
#   PP2_07_UI    "0" hides the text
extends Node3D

const STOPS := [
	["line-up", "Every soldier unit of 1 to 3 soldiers: 3 singles and 6 duals (front), 10 triples (back)"],
	["sizes", "Melee units of 1 to 6 soldiers: figure heights h(n) of §18.2"],
	["wall", "Towers (left garrisoned), wall 2 levels high, gates of height 1, 2 and 3"],
	["six", "The 6-soldier unit 2 Melee · 2 Magic · 2 Ranged at the height-3 gate"],
	["fight", "Strikes per damage type: Ranged vs Melee, Melee vs Magic, Magic vs Ranged"],
	["worker", "Workers: digging, carrying, building"],
	["terrain", "Terrain: grey by level, materials by pattern, clear water with flow"],
	["close-up", "Close-up: the duals Melee-magic and Magic-ranged, torso symbols and sleeves"],
	["mutant", "A mutant beside a 6-soldier unit"],
	["movements", "Movements: walk, fight, die, duck, climb; workers dig, carry, build (swim: see the pond)"],
]

var t := 0.0
var paused := false
var figures: Array = []
var patrols: Array = []
var gates: Array = []
var labels: Array = []
var garrison: Figure
var banner_a: Node3D
var terrain: Terrain
var cam: Camera3D
var target := Vector3.ZERO
var yaw := 0.0
var elev := 0.3
var dist := 15.0
var stop_index := 0
var move_index := -1
var colour_index := 0
var info: Label
var help: Label
var show_ui := true
var _drag_rot := false
var _drag_pan := false


func _ready() -> void:
	Params.load_all()
	_environment()
	_terrain()
	_lineup()
	_sizes()
	_wall_scene()
	_fight_scene()
	_workers()
	_mutant()
	_movements()
	_camera_and_ui()
	var st := OS.get_environment("PP2_07_STOP")
	var found := 0
	for i in STOPS.size():
		if STOPS[i][0] == st:
			found = i
	t = float(OS.get_environment("PP2_07_TIME")) if OS.get_environment("PP2_07_TIME") != "" else 0.0
	var mv := OS.get_environment("PP2_07_MOVE")
	if mv != "":
		move_index = Figure.MODES.find(mv)
	show_ui = OS.get_environment("PP2_07_UI") != "0"
	_go_stop(found)
	_apply_move()
	# walkers start where they would be at the start time
	for p in patrols:
		_step_patrol(p, t)
	_update(0.0)


func _player_colour(i: int) -> Color:
	var list: Array = Params.look("colours", "players")
	return list[i % list.size()]


# ---------------------------------------------------------------- world

func _environment() -> void:
	var env := WorldEnvironment.new()
	var e := Environment.new()
	var sky := Sky.new()
	var psm := ProceduralSkyMaterial.new()
	psm.sky_top_color = Params.lc("sky", "top")
	psm.sky_horizon_color = Params.lc("sky", "horizon")
	psm.ground_horizon_color = Params.lc("sky", "horizon")
	psm.ground_bottom_color = Params.lc("sky", "ground")
	sky.sky_material = psm
	e.background_mode = Environment.BG_SKY
	e.sky = sky
	# a fixed white ambient light and no tone mapping, so that a lit surface shows its own
	# lightness (§18.4: the ground's lightness states its elevation)
	e.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	e.ambient_light_color = Color.WHITE
	e.ambient_light_energy = Params.lf("light", "ambient")
	e.tonemap_mode = Environment.TONE_MAPPER_LINEAR
	env.environment = e
	add_child(env)
	var sun := DirectionalLight3D.new()
	sun.rotation_degrees = Vector3(Params.lf("light", "sun_pitch"), Params.lf("light", "sun_yaw"), 0)
	sun.light_energy = Params.lf("light", "sun_energy")
	sun.shadow_enabled = true
	sun.directional_shadow_max_distance = Params.lf("light", "shadow_distance")
	add_child(sun)


func _terrain() -> void:
	terrain = Terrain.new()
	add_child(terrain)
	terrain.setup(-44, -34, 88, 68)
	# materials strip, 3 x 3 cells each, all at level 0 except excavated ground at -1
	for k in Terrain.MAT_NAMES.size():
		var xa := -22 + k * 5
		for dz in 3:
			for dx in 3:
				var lvl := -1 if k == Terrain.Mat.EXCAVATED else 0
				terrain.set_cell(xa + dx, 11 + dz, lvl, k)
		var ml := _label(Terrain.MAT_NAMES[k], Vector3(xa + 1.5, 0.25, 14.9))
		ml.pixel_size *= Params.lf("ui", "material_label_scale")
	# pond: a bowl down to level -3, with mud along its near shore
	for z in range(17, 31):
		for x in range(-30, -6):
			var dx := (float(x) + 18.0) / 11.0
			var dz := (float(z) - 24.0) / 6.5
			var r := sqrt(dx * dx + dz * dz)
			if r < 1.0:
				terrain.set_cell(x, z, -int(ceil((1.0 - r) * 3.4)), Terrain.Mat.SOIL)
			elif r < 1.18 and z < 24:
				terrain.set_mat(x, z, Terrain.Mat.MUD)
	# channel from the hill to the pond, level -1
	for x in range(-9, 5):
		for z in range(23, 25):
			terrain.set_cell(x, z, -1, Terrain.Mat.SOIL)
	# hill up to level +6 with stone at the top, an ore vein and a crystal pocket
	for z in range(14, 34):
		for x in range(4, 30):
			var dx2 := (float(x) - 17.0) / 12.0
			var dz2 := (float(z) - 26.0) / 9.0
			var r2 := sqrt(dx2 * dx2 + dz2 * dz2)
			if r2 < 1.0:
				var lvl2 := int(round((1.0 - r2) * 7.0))
				var mat := Terrain.Mat.SOIL
				if lvl2 >= 5:
					mat = Terrain.Mat.STONE
				terrain.set_cell(x, z, lvl2, mat)
	for i in 5:
		terrain.set_mat(11 + i, 22 + (i % 2), Terrain.Mat.ORE)
		terrain.set_mat(12 + i, 23 + (i % 2), Terrain.Mat.ORE)
	for x in range(18, 21):
		for z in range(28, 30):
			terrain.set_mat(x, z, Terrain.Mat.CRYSTAL)
	# fields beside the hill
	for x in range(31, 40):
		for z in range(14, 22):
			terrain.set_mat(x, z, Terrain.Mat.FERTILE)
		for z in range(23, 31):
			terrain.set_mat(x, z, Terrain.Mat.DEPLETED)
	# a low ridge in the back left so that several levels of grey show
	for x in range(-44, -30):
		for z in range(28, 34):
			terrain.set_cell(x, z, int((x + 46) / 4), Terrain.Mat.SOIL)
	# workers' pit and pile
	for x in range(23, 27):
		for z in range(1, 4):
			terrain.set_cell(x, z, -1, Terrain.Mat.EXCAVATED)
	for x in range(30, 33):
		for z in range(6, 9):
			terrain.set_cell(x, z, 1 if (x == 31 and z == 7) else 0, Terrain.Mat.RUBBLE)
	terrain.build_mesh()
	var lh := Params.level_height()
	var wl := -Params.lf("water", "surface_below") * lh
	terrain.add_water(-30, 17, -6, 31, wl, Vector2.ZERO, 0.0)
	terrain.add_water(-9, 23, 5, 25, wl, Vector2(-1, 0), Params.lf("water", "flow_speed"))
	var swimmer := _fig(Figure.new().setup_soldier(0, 0, 1, _player_colour(0)), Vector3(-19, wl, 23), PI * 0.5, "swim")
	swimmer.name = "Swimmer"


func _label(text: String, pos: Vector3) -> Label3D:
	var l := Label3D.new()
	l.text = text
	l.position = pos
	l.billboard = BaseMaterial3D.BILLBOARD_ENABLED
	l.pixel_size = Params.lf("ui", "label_pixel")
	l.font_size = int(Params.lf("ui", "label_font"))
	l.outline_size = int(Params.lf("ui", "label_outline"))
	l.modulate = Color.WHITE
	l.outline_modulate = Color(0, 0, 0)
	add_child(l)
	labels.append(l)
	return l


func _fig(f: Figure, pos: Vector3, facing: float, mode: String) -> Figure:
	f.position = pos
	f.rotation.y = facing
	f.mode = mode
	f.phase = float(figures.size()) * Params.lf("anim", "phase_step")
	add_child(f)
	figures.append(f)
	return f


func _unit_name(m: int, g: int, r: int) -> String:
	var parts := []
	var n := m + g + r
	if n <= 3:
		for i in m:
			parts.append("Melee")
		for i in g:
			parts.append("Magic")
		for i in r:
			parts.append("Ranged")
		var s := "-".join(parts).to_lower()
		return s.substr(0, 1).to_upper() + s.substr(1)
	if m > 0: parts.append("%d Melee" % m)
	if g > 0: parts.append("%d Magic" % g)
	if r > 0: parts.append("%d Ranged" % r)
	return " · ".join(parts)


func _lineup() -> void:
	var front := [[1, 0, 0], [0, 1, 0], [0, 0, 1], [2, 0, 0], [0, 2, 0], [0, 0, 2], [1, 0, 1], [1, 1, 0], [0, 1, 1]]
	var back := [[3, 0, 0], [0, 3, 0], [0, 0, 3], [2, 1, 0], [2, 0, 1], [1, 2, 0], [0, 2, 1], [1, 0, 2], [0, 1, 2], [1, 1, 1]]
	var step := Params.lf("layout", "lineup_step")
	for k in front.size():
		var u: Array = front[k]
		var x := (float(k) - float(front.size() - 1) * 0.5) * step
		_fig(Figure.new().setup_soldier(u[0], u[1], u[2], _player_colour(0)), Vector3(x, 0, 2), 0.0, "idle")
		_label(_unit_name(u[0], u[1], u[2]), Vector3(x, 0.08, 3.3))
	for k in back.size():
		var u2: Array = back[k]
		var x2 := (float(k) - float(back.size() - 1) * 0.5) * step
		_fig(Figure.new().setup_soldier(u2[0], u2[1], u2[2], _player_colour(0)), Vector3(x2, 0, -3.0), 0.0, "idle")
		_label(_unit_name(u2[0], u2[1], u2[2]), Vector3(x2, 0.08, -1.9))


func _sizes() -> void:
	var step := Params.lf("layout", "sizes_step")
	for n in range(1, 7):
		var x := 13.0 + float(n - 1) * step
		_fig(Figure.new().setup_soldier(n, 0, 0, _player_colour(0)), Vector3(x, 0, -9.0), 0.0, "idle")
		_label("%d Melee, h = %.2f levels" % [n, Params.figure_height(n)], Vector3(x, 0.08, -7.9))


func _wall_scene() -> void:
	var z := -10.0
	var colour := _player_colour(0)
	var ta := Structures.tower(int(Params.lf("layout", "tower_a_levels")), colour)
	ta.position = Vector3(-20, 0, z)
	add_child(ta)
	banner_a = ta.get_node("Banner")
	var tb := Structures.tower(int(Params.lf("layout", "tower_b_levels")), colour)
	tb.position = Vector3(9, 0, z)
	add_child(tb)
	tb.get_node("Banner").visible = false
	var wl := int(Params.lf("layout", "wall_levels"))
	var gx := [-14.0, -7.0, 1.0]
	for i in 3:
		var gt := Structures.gate(i + 1, wl)
		gt.position = Vector3(gx[i], 0, z)
		add_child(gt)
		gates.append(gt)
		_label("Gate %d: opening %.1f levels" % [i + 1, Params.opening_height(i + 1)], Vector3(gx[i], 0.08, z + 1.4))
	var half := Params.lf("structure", "gate_opening_width") * 0.5 + Params.lf("structure", "gate_post")
	var ends := [[-19.0, gx[0] - half], [gx[0] + half, gx[1] - half], [gx[1] + half, gx[2] - half], [gx[2] + half, 8.0]]
	for e in ends:
		add_child(Structures.wall(Vector3(e[0], 0, z), Vector3(e[1], 0, z), wl))
	# garrison of tower A (§10.4), a Ranged soldier at the top position
	garrison = _fig(Figure.new().setup_soldier(0, 0, 1, colour), Vector3(-20, ta.get_meta("top_y"), z), 0.0, "fight")
	# gate 1: a 2-soldier unit ducks (§5.5); a 1-soldier unit stands beside for scale
	var duo := _fig(Figure.new().setup_soldier(1, 0, 1, colour), Vector3(gx[0], 0, z), 0.0, "walk")
	_patrol(duo, gates[0], 2)
	_fig(Figure.new().setup_soldier(1, 0, 0, colour), Vector3(gx[0] + 1.6, 0, z + 1.6), 0.0, "idle")
	# gate 2: a 3-soldier unit passes at normal speed
	var tri := _fig(Figure.new().setup_soldier(1, 1, 1, colour), Vector3(gx[1], 0, z), 0.0, "walk")
	_patrol(tri, gates[1], 3)
	# gate 3: the 6-soldier unit
	var six := _fig(Figure.new().setup_soldier(2, 2, 2, colour), Vector3(gx[2], 0, z), 0.0, "walk")
	six.name = "Six"
	_patrol(six, gates[2], 6)
	# a soldier climbing (the ladder is a prop)
	_fig(Figure.new().setup_soldier(0, 1, 0, colour), Vector3(5, 0, z + 0.95), PI, "climb")


# A figure that walks back and forth through a gate. It ducks and slows where §5.5 says.
func _patrol(f: Figure, gt: Gate, n: int) -> void:
	var reach := Params.lf("layout", "patrol_reach")
	gt.watched.append(f)
	patrols.append({"fig": f, "gate": gt, "n": n, "s": 0.0, "dir": 1.0, "a": f.position + Vector3(0, 0, reach), "b": f.position - Vector3(0, 0, reach)})


# §5.5: passing rule and ducking speed v = v0 exp(-k), k soldiers above n_G.
func _gate_speed(n: int, g: int) -> float:
	var per := int(Params.rule("unit.height.soldiers_per_level"))
	var n_g := 1 if g == 1 else per * (g - 1)
	if n <= n_g:
		return 1.0
	return exp(-float(n - n_g))


func _fight_scene() -> void:
	var pairs := [[[0, 0, 1], [1, 0, 0]], [[1, 0, 0], [0, 1, 0]], [[0, 1, 0], [0, 0, 1]]]
	var rows := [-5.0, 0.0, 5.0]
	for i in 3:
		var a: Array = pairs[i][0]
		var b: Array = pairs[i][1]
		var rng := Params.rule("unit.range.base") + Params.rule("unit.range.per_soldier")
		var xa := -38.0
		_fig(Figure.new().setup_soldier(a[0], a[1], a[2], _player_colour(0)), Vector3(xa, 0, rows[i]), PI * 0.5, "fight")
		var fb := _fig(Figure.new().setup_soldier(b[0], b[1], b[2], _player_colour(1)), Vector3(xa + rng, 0, rows[i]), -PI * 0.5, "fight")
		fb.phase += Params.rule("soldier.hit.interval") * 0.5
		_label("%s vs %s" % [_unit_name(a[0], a[1], a[2]), _unit_name(b[0], b[1], b[2])], Vector3(xa + rng * 0.5, 0.08, rows[i] + 1.3))


func _workers() -> void:
	var c := _player_colour(0)
	var lh := Params.level_height()
	# two diggers at the edge of the pit, facing it
	_fig(Figure.new().setup_worker(c), Vector3(24.3, 0, 4.7), PI, "dig")
	var digger2 := _fig(Figure.new().setup_worker(c), Vector3(25.9, 0, 4.7), PI, "dig")
	digger2.phase += Params.lf("anim", "dig_period") * 0.5
	var carrier := _fig(Figure.new().setup_worker(c), Vector3(27.4, 0, 5.4), 0.0, "carry")
	patrols.append({"fig": carrier, "gate": null, "n": 1, "s": 0.0, "dir": 1.0, "a": Vector3(27.4, 0, 5.4), "b": Vector3(29.8, 0, 7.2)})
	_fig(Figure.new().setup_worker(c), Vector3(22.2, 0, 6.6), PI * 0.35, "build")
	# a soldier for comparison: workers are visibly distinct from soldiers (§18.2)
	_fig(Figure.new().setup_soldier(1, 0, 0, c), Vector3(21.0, 0, 4.4), 0.3, "idle")
	_label("Workers (no symbol) beside a Melee soldier", Vector3(25, 0.08, 8.9))


func _mutant() -> void:
	_fig(Figure.new().setup_mutant(7), Vector3(40, 0, -6), -0.3, "idle")
	_fig(Figure.new().setup_soldier(6, 0, 0, _player_colour(1)), Vector3(36, 0, -6), 0.3, "idle")
	_label("Mutant, 6 levels", Vector3(40, 0.08, -3.5))
	_label("6 Melee, 3 levels", Vector3(36, 0.08, -4.5))


func _movements() -> void:
	# one Melee-magic-ranged figure per movement, in a row at the right
	# (swimming is shown by the swimmer in the pond)
	var moves := ["walk", "fight", "die", "duck", "climb"]
	var phases: Array = Params.look("layout", "moves_phases")
	for i in moves.size():
		var x := 13.0 + float(i) * Params.lf("layout", "moves_step")
		var f := _fig(Figure.new().setup_soldier(1, 1, 1, _player_colour(2)), Vector3(x, 0, -16.0), PI, moves[i])
		f.phase = phases[i]
		_label(moves[i], Vector3(x, 0.08, -17.4))
	var wmoves := ["dig", "carry", "build"]
	for i in wmoves.size():
		var x2 := 13.0 + float(i + moves.size()) * Params.lf("layout", "moves_step")
		var w := _fig(Figure.new().setup_worker(_player_colour(2)), Vector3(x2, 0, -16.0), PI, wmoves[i])
		w.phase = phases[i + moves.size()]
		_label("worker: " + wmoves[i], Vector3(x2, 0.08, -17.4))


# ---------------------------------------------------------------- camera, keys, text

func _camera_and_ui() -> void:
	cam = Camera3D.new()
	cam.fov = Params.lf("camera", "fov")
	cam.far = Params.lf("camera", "far")
	add_child(cam)
	var layer := CanvasLayer.new()
	add_child(layer)
	var ls := LabelSettings.new()
	ls.font_size = int(Params.lf("ui", "font"))
	ls.outline_size = int(Params.lf("ui", "outline"))
	ls.outline_color = Color(0, 0, 0)
	info = Label.new()
	info.label_settings = ls
	info.position = Vector2(16, 12)
	layer.add_child(info)
	help = Label.new()
	help.label_settings = ls
	help.anchor_top = 1.0
	help.anchor_bottom = 1.0
	help.offset_left = 16
	help.offset_top = -int(Params.lf("ui", "font")) * 2 - 16
	help.text = "Tab / Shift+Tab or 1-9, 0: next / previous / chosen view   M: movement of all figures   N: own movements   G: open or close gates   T: tower garrison   P: player colour   L: labels   Space: pause   H: hide text\nMouse: left drag turns, right drag moves, wheel zooms   Arrow keys turn   W A S D move   Q / E zoom   Esc: quit"
	layer.add_child(help)


func _go_stop(i: int) -> void:
	stop_index = (i + STOPS.size()) % STOPS.size()
	var stop_name: String = STOPS[stop_index][0]
	var v: Array = Params.look("stops", stop_name)
	target = Vector3(v[0], v[1], v[2])
	yaw = deg_to_rad(v[3])
	elev = deg_to_rad(v[4])
	dist = v[5]


func _apply_move() -> void:
	var mv: String = "" if move_index < 0 else Figure.MODES[move_index]
	for f in figures:
		var fig: Figure = f
		if fig.mode == "swim" or fig == garrison:
			continue
		fig.override_mode = mv


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo:
		var k: int = event.keycode
		if k == KEY_TAB:
			_go_stop(stop_index + (-1 if event.shift_pressed else 1))
		elif k >= KEY_1 and k <= KEY_9:
			_go_stop(k - KEY_1)
		elif k == KEY_0:
			_go_stop(9)
		elif k == KEY_M:
			move_index = (move_index + 1) % Figure.MODES.size()
			_apply_move()
		elif k == KEY_N:
			move_index = -1
			_apply_move()
		elif k == KEY_G:
			for gt in gates:
				gt.toggle()
		elif k == KEY_T:
			garrison.visible = not garrison.visible
			banner_a.visible = garrison.visible
		elif k == KEY_P:
			colour_index += 1
			_recolour()
		elif k == KEY_L:
			for l in labels:
				l.visible = not l.visible
		elif k == KEY_SPACE:
			paused = not paused
		elif k == KEY_H:
			show_ui = not show_ui
		elif k == KEY_ESCAPE:
			get_tree().quit()
	elif event is InputEventMouseButton:
		if event.button_index == MOUSE_BUTTON_LEFT:
			_drag_rot = event.pressed
		elif event.button_index == MOUSE_BUTTON_RIGHT or event.button_index == MOUSE_BUTTON_MIDDLE:
			_drag_pan = event.pressed
		elif event.button_index == MOUSE_BUTTON_WHEEL_UP and event.pressed:
			dist = maxf(Params.lf("camera", "min_dist"), dist * Params.lf("camera", "zoom_step"))
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN and event.pressed:
			dist = minf(Params.lf("camera", "max_dist"), dist / Params.lf("camera", "zoom_step"))
	elif event is InputEventMouseMotion:
		var rel: Vector2 = event.relative
		if _drag_rot:
			yaw -= rel.x * Params.lf("camera", "turn_per_pixel")
			elev = clampf(elev + rel.y * Params.lf("camera", "turn_per_pixel"), deg_to_rad(Params.lf("camera", "min_elev")), deg_to_rad(Params.lf("camera", "max_elev")))
		elif _drag_pan:
			_pan(Vector2(-rel.x, -rel.y) * dist * Params.lf("camera", "pan_per_pixel"))


func _pan(v: Vector2) -> void:
	var right := Vector3(cos(yaw), 0, -sin(yaw))
	var fwd := Vector3(-sin(yaw), 0, -cos(yaw))
	target += right * v.x - fwd * v.y


# Every figure's sleeves take the next player colour (§18.2: sleeves state the owner).
func _recolour() -> void:
	var c := _player_colour(colour_index)
	var old_figs := figures.duplicate()
	for f in old_figs:
		var fig: Figure = f
		if fig.kind == Figure.Kind.MUTANT:
			continue
		var nf := Figure.new()
		if fig.kind == Figure.Kind.WORKER:
			nf.setup_worker(c)
		else:
			nf.setup_soldier(fig.m, fig.g, fig.r, c)
		nf.position = fig.position
		nf.rotation = fig.rotation
		nf.mode = fig.mode
		nf.override_mode = fig.override_mode
		nf.phase = fig.phase
		nf.visible = fig.visible
		nf.name = fig.name
		add_child(nf)
		figures[figures.find(fig)] = nf
		for p in patrols:
			if p["fig"] == fig:
				p["fig"] = nf
		for gt in gates:
			var idx: int = gt.watched.find(fig)
			if idx >= 0:
				gt.watched[idx] = nf
		if fig == garrison:
			garrison = nf
		fig.queue_free()


func _process(delta: float) -> void:
	var dt := 0.0 if paused else delta
	_keys(delta)
	_update(dt)


func _keys(delta: float) -> void:
	var turn := Params.lf("camera", "key_turn") * delta
	if Input.is_key_pressed(KEY_LEFT): yaw += turn
	if Input.is_key_pressed(KEY_RIGHT): yaw -= turn
	if Input.is_key_pressed(KEY_UP): elev = minf(elev + turn, deg_to_rad(Params.lf("camera", "max_elev")))
	if Input.is_key_pressed(KEY_DOWN): elev = maxf(elev - turn, deg_to_rad(Params.lf("camera", "min_elev")))
	var pan := Params.lf("camera", "key_pan") * dist * delta
	var v := Vector2.ZERO
	if Input.is_key_pressed(KEY_A): v.x -= pan
	if Input.is_key_pressed(KEY_D): v.x += pan
	if Input.is_key_pressed(KEY_W): v.y -= pan
	if Input.is_key_pressed(KEY_S): v.y += pan
	if v != Vector2.ZERO: _pan(v)
	if Input.is_key_pressed(KEY_Q): dist = maxf(Params.lf("camera", "min_dist"), dist * (1.0 - delta))
	if Input.is_key_pressed(KEY_E): dist = minf(Params.lf("camera", "max_dist"), dist * (1.0 + delta))


func _update(dt: float) -> void:
	t += dt
	for gt in gates:
		gt.step(dt)
	for p in patrols:
		_step_patrol(p, dt)
	for f in figures:
		var fig: Figure = f
		fig.pose(t)
	cam.position = target + Vector3(sin(yaw) * cos(elev), sin(elev), cos(yaw) * cos(elev)) * dist
	cam.look_at(target)
	info.visible = show_ui
	help.visible = show_ui
	var mv: String = "own movement of each figure" if move_index < 0 else Figure.MODES[move_index]
	info.text = "%d  %s — %s\nMovement: %s%s" % [stop_index + 1 if stop_index < 9 else 0, STOPS[stop_index][0], STOPS[stop_index][1], mv, "   (paused)" if paused else ""]


func _step_patrol(p: Dictionary, dt: float) -> void:
	var fig: Figure = p["fig"]
	var a: Vector3 = p["a"]
	var b: Vector3 = p["b"]
	var length := a.distance_to(b)
	var gt: Gate = p["gate"]
	var speed := Params.rule("unit.move.speed")
	var in_gate := false
	var factor := 1.0
	if gt != null:
		var local := gt.to_local(fig.global_position)
		var depth := Params.rule("gate.passage.depth")
		in_gate = absf(local.z) < depth * 0.5 + Params.lf("structure", "gate_clear")
		factor = _gate_speed(p["n"], gt.rated)
		# a closed or closing gate stops a unit that has not entered the opening
		var near := absf(local.z) < depth * 0.5 + Params.lf("structure", "gate_clear") + Params.lf("layout", "gate_wait")
		var heading := (gt.global_position - fig.global_position).dot((b - a) * p["dir"]) > 0.0
		if not in_gate and near and heading and gt.amount < 1.0:
			fig.mode = "idle"
			return
	var ducking := in_gate and factor < 1.0
	fig.walk_speed_factor = factor if ducking else 1.0
	fig.mode = "duck" if ducking else ("carry" if fig.kind == Figure.Kind.WORKER else "walk")
	if fig.override_mode != "" and fig.override_mode != "walk":
		return
	var s: float = p["s"] + p["dir"] * speed * (factor if ducking else 1.0) * dt
	if s > length:
		s = length
		p["dir"] = -1.0
	elif s < 0.0:
		s = 0.0
		p["dir"] = 1.0
	p["s"] = s
	fig.position = a.lerp(b, s / length)
	var d: Vector3 = (b - a) * p["dir"]
	fig.rotation.y = atan2(d.x, d.z)
