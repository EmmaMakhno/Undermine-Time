## Prototype PP2-04: terrain and views on a generated 512-cell map with continuous excavation.
## Risk RT-05 of PLAN.md Part 1.3. GDD §3.1, §3.2 (cubes drawn smoothed), §10.6 (map states),
## §18.4 (ground greyscale by elevation, clear water), §18.5 (see-through ground, level views).
##
## Command-line arguments after "--":
##   --bench             fly the fixed camera route for 60 s at 1920 x 1080 and write a result file
##   --bench-out=<path>  where the benchmark writes its result file
##   --measure --out=<path>   (with --headless) time chunk rebuilds after single dug cubes
extends Node3D

## Name of a picture preset (scenes in shots/); empty for normal use.
@export var shot := ""

var world: World
var terrain: TerrainView
var views: Views
var rig: CameraRig
var exc: Excavators
var bench: Bench = null

var startup := {}
var water_usec := PackedInt64Array()
var sight_usec := PackedInt64Array()         # applying sight on the main thread
var sight_work_usec := PackedInt64Array()    # searching sight on a worker thread

var _help: Label
var _stats: Label
var _note: Label
var _water_task := -1
var _water_out := PackedInt32Array()
var _water_t0 := 0
var _water_timer := 0.0
var _water_interval := 0.2
var _sight_timer := 0.0
var _sight_task := -1
var _sight_out := {}
var _sight_interval := 0.25
var _sight_radius := 5
var _mouse_timer := 0.0
var _mouse_interval := 0.1
var _follow := -1
var _level_before_c := []      # view before key C switched to the unit's level
var _frame_times := PackedFloat64Array()
var _enemy_nodes: Array = []

const HELP := "Move: W A S D or arrows, right mouse drag   Turn: Q E, middle mouse drag   Tilt: R F   Zoom: wheel, Page Up/Down   Overview: Home\n" \
	+ "Level view: 1-7 cut at -1..-7, hold U + 1-7 cut at +1..+7, hold two or more numbers 1 s: those levels together, 0 surface view\n" \
	+ "L level view style   T see-through ground setting   M map states on/off   Tab next own excavator (camera follows)   C level view at its level and back\n" \
	+ "Left mouse: excavate the cube under the pointer (cut level in a level view)   P pause scripted excavation   V vertical sync   F11 full screen   H hide this help"


func _ready() -> void:
	Cfg.load_all()
	var args := OS.get_cmdline_user_args()
	if args.has("--measure"):
		Measure.run(self, args)
		return
	_water_interval = float(Cfg.rule("sim.slow_update.interval")) / float(Cfg.rule("sim.tick.rate"))
	_sight_interval = 1.0 / float(Cfg.p("sight", "updates_per_second"))
	_sight_radius = int(Cfg.rule("sight.worker.radius"))
	_mouse_interval = 1.0 / float(Cfg.p("excavation", "mouse_cubes_per_second"))

	var t0 := Time.get_ticks_usec()
	world = World.new()
	world.generate()
	startup["generate_ms"] = (Time.get_ticks_usec() - t0) / 1000.0
	t0 = Time.get_ticks_usec()
	exc = Excavators.new(world)
	var pre := int(Cfg.p("excavation", "pre_steps"))
	var shot_cfg := _shot_config()
	pre += int(shot_cfg.get("extra_steps", 0))
	exc.pre_run(pre, _sight_radius)
	world.update_sight(exc.player_observers(), _sight_radius)
	var wu := int(Cfg.p("water", "presim_updates")) + int(shot_cfg.get("water_updates", 0))
	for _k in wu:
		water_update_now()
	startup["pre_excavation_ms"] = (Time.get_ticks_usec() - t0) / 1000.0

	terrain = TerrainView.new()
	terrain.name = "Terrain"
	add_child(terrain)
	terrain.setup(world)
	startup["build_all_ms"] = terrain.build_all() / 1000.0
	startup["chunks"] = world.nch * world.nch
	views = Views.new(terrain)

	var env := WorldEnvironment.new()
	var e := Environment.new()
	e.background_mode = Environment.BG_COLOR
	e.background_color = Cfg.p("view", "background")
	env.environment = e
	add_child(env)

	rig = CameraRig.new()
	rig.map_n = world.n
	add_child(rig)
	_scenery()
	_hud()
	views.apply()
	if shot != "":
		_apply_shot(shot_cfg)
	if args.has("--bench") or OS.get_cmdline_args().has("--bench"):
		bench = Bench.new(self)


# ---------------------------------------------------------------------------------------
# Frame
# ---------------------------------------------------------------------------------------

func _process(delta: float) -> void:
	if world == null:
		return
	var now := Time.get_ticks_msec() / 1000.0
	exc.process(delta)
	_sight_step(delta)
	_water_step(delta)
	if bench == null and shot == "" and Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT):
		_mouse_timer += delta
		if _mouse_timer >= _mouse_interval:
			_mouse_timer = 0.0
			_mouse_excavate()
	else:
		_mouse_timer = _mouse_interval
	terrain.update()
	views.process(now)
	for en in _enemy_nodes:
		var e: Dictionary = en
		var c: Vector3i = e["cell"]
		(e["node"] as Node3D).visible = views.show_all \
			or world.state(c.x, c.z, c.y) == World.VISIBLE
	if bench != null:
		bench.process()
	_update_stats(delta)


## Sight (§10.6) every sight interval: searched on a worker thread from a copy of the
## masks, applied on this thread.
func _sight_step(delta: float) -> void:
	_sight_timer += delta
	if _sight_task >= 0:
		if WorkerThreadPool.is_task_completed(_sight_task):
			WorkerThreadPool.wait_for_task_completion(_sight_task)
			_sight_task = -1
			var t0 := Time.get_ticks_usec()
			world.apply_sight(_sight_out)
			sight_usec.append(Time.get_ticks_usec() - t0)
		return
	if _sight_timer < _sight_interval:
		return
	_sight_timer = minf(_sight_timer - _sight_interval, _sight_interval)
	_sight_task = WorkerThreadPool.add_task(
		_sight_job.bind(world.masks.duplicate(), exc.player_observers()), false, "sight")


func _sight_job(m: PackedInt32Array, observers: Array) -> void:
	var t0 := Time.get_ticks_usec()
	_sight_out = world.compute_sight(m, observers, _sight_radius)
	sight_work_usec.append(Time.get_ticks_usec() - t0)


## One water update (§7.1) every update interval (sim.slow_update.interval ticks), searched
## on a worker thread from copies of the arrays and applied on this thread.
func _water_step(delta: float) -> void:
	_water_timer += delta
	if _water_task >= 0:
		if WorkerThreadPool.is_task_completed(_water_task):
			WorkerThreadPool.wait_for_task_completion(_water_task)
			_water_task = -1
			world.apply_water(_water_out)
		return
	if _water_timer < _water_interval:
		return
	_water_timer = minf(_water_timer - _water_interval, _water_interval)
	var seeds := PackedInt32Array(world.water_seeds.keys())
	world.water_seeds.clear()
	var m := world.masks.duplicate()
	var w := world.wmask.duplicate()
	_water_task = WorkerThreadPool.add_task(_water_job.bind(m, w, seeds), false, "water")


func _water_job(m: PackedInt32Array, w: PackedInt32Array, seeds: PackedInt32Array) -> void:
	var t0 := Time.get_ticks_usec()
	_water_out = World.water_moves(m, w, seeds, world.n, world.levels,
		int(Cfg.p("water", "body_cubes_max")))
	water_usec.append(Time.get_ticks_usec() - t0)


## One water update at once, on this thread (start-up and pictures).
func water_update_now() -> void:
	var seeds := PackedInt32Array(world.water_seeds.keys())
	world.water_seeds.clear()
	world.apply_water(World.water_moves(world.masks, world.wmask, seeds, world.n, world.levels,
		int(Cfg.p("water", "body_cubes_max"))))


func _update_stats(delta: float) -> void:
	_frame_times.append(delta)
	if _frame_times.size() > 60:
		_frame_times.remove_at(0)
	var sum := 0.0
	for f in _frame_times:
		sum += f
	var avg := sum / _frame_times.size()
	var vp := get_viewport().get_visible_rect().size
	_stats.text = "%d frames/s (%.1f ms)   %d x %d   %s\n%s\nchunks waiting %d   cubes excavated %d   triangles %d   map %d x %d cells, %d levels, map number %d%s" % [
		Engine.get_frames_per_second(), avg * 1000.0, int(vp.x), int(vp.y),
		RenderingServer.get_video_adapter_name(), views.describe(), terrain.busy_chunks(),
		world.dug_count, terrain.triangles, world.n, world.n, world.levels, world.seed,
		"   excavation paused" if exc.paused else ""]


# ---------------------------------------------------------------------------------------
# Input
# ---------------------------------------------------------------------------------------

func _unhandled_input(event: InputEvent) -> void:
	if world == null or bench != null:
		return
	if not (event is InputEventKey) or not event.pressed or event.echo:
		return
	var k: int = event.physical_keycode
	if k >= KEY_1 and k <= KEY_7:
		views.number_key(k - KEY_0, Input.is_physical_key_pressed(KEY_U))
		_level_before_c.clear()
	elif k == KEY_0:
		views.set_surface()
		_level_before_c.clear()
	elif k == KEY_L:
		views.cycle_style()
	elif k == KEY_T:
		views.cycle_see()
	elif k == KEY_M:
		views.toggle_show_all()
	elif k == KEY_TAB:
		_follow_next()
	elif k == KEY_C:
		_toggle_unit_level()
	elif k == KEY_P:
		exc.paused = not exc.paused
	elif k == KEY_H:
		_help.visible = not _help.visible
	elif k == KEY_V:
		var on := DisplayServer.window_get_vsync_mode() != DisplayServer.VSYNC_DISABLED
		DisplayServer.window_set_vsync_mode(
			DisplayServer.VSYNC_DISABLED if on else DisplayServer.VSYNC_ENABLED)
	elif k == KEY_F11:
		var fs := DisplayServer.window_get_mode() == DisplayServer.WINDOW_MODE_FULLSCREEN
		DisplayServer.window_set_mode(
			DisplayServer.WINDOW_MODE_MAXIMIZED if fs else DisplayServer.WINDOW_MODE_FULLSCREEN)
	elif k == KEY_HOME:
		rig.follow = null
		_follow = -1
		rig.set_view(Vector3(world.n * 0.5, 0, world.n * 0.5), -0.6, 1.1, 620.0)
	elif k == KEY_ESCAPE:
		rig.follow = null
		_follow = -1


## Tab: the camera follows the next of your excavators; after the last, it stops following.
func _follow_next() -> void:
	var own := []
	for e in exc.list:
		if e["owner"] == Excavators.PLAYER:
			own.append(e)
	_follow += 1
	if _follow >= own.size():
		_follow = -1
		rig.follow = null
		return
	rig.follow = own[_follow]["node"]
	rig.dist = minf(rig.dist, 70.0)


## C: §18.5 "One key switches to a level view cut at the level of the selected unit, and
## switches back." The selected unit is the excavator the camera follows.
func _toggle_unit_level() -> void:
	if not _level_before_c.is_empty():
		var before: Array = _level_before_c
		_level_before_c = []
		if before[1].is_empty():
			if before[0] == 0:
				views.set_surface()
			else:
				views.set_cut(before[0])
		else:
			var lv: Array[int] = []
			lv.assign(before[1])
			views.set_multi(lv)
		return
	if _follow < 0:
		_follow_next()
		if _follow < 0:
			return
	var own := exc.list.filter(func(e): return e["owner"] == Excavators.PLAYER)
	var c: Vector3i = own[_follow]["cell"]
	_level_before_c = [views.cut, views.multi.duplicate()]
	views.set_cut(c.y + world.lmin)


func _mouse_excavate() -> void:
	var r := rig.ray(get_viewport().get_mouse_position())
	var o: Vector3 = r[0]
	var d: Vector3 = r[1]
	var lv := 0
	if views.cut != 0:
		lv = views.cut
	elif not views.multi.is_empty():
		lv = views.multi.max()
	if lv != 0:
		if absf(d.y) < 0.0001:
			return
		var y := (lv + 0.5) * world.h
		var p := o + d * ((y - o.y) / d.y)
		world.excavate(int(floor(p.x)), int(floor(p.z)), world.li(lv), true)
		return
	var t := 0.0
	while t < 4000.0:
		var p := o + d * t
		var x := int(floor(p.x))
		var z := int(floor(p.z))
		if world.inside(x, z):
			var top := world.top_index(x, z)
			if p.y <= (top + world.lmin + 1) * world.h:
				world.excavate(x, z, top, true)
				return
		elif p.y < world.lmin * world.h:
			return
		t += 0.3


# ---------------------------------------------------------------------------------------
# Units and structures
# ---------------------------------------------------------------------------------------

func _obj_mat(color: Color, is_box: bool, half: Vector3) -> ShaderMaterial:
	var m := ShaderMaterial.new()
	m.shader = load("res://shaders/object.gdshader")
	m.set_shader_parameter("base_color", color)
	m.set_shader_parameter("box", is_box)
	m.set_shader_parameter("half_size", half)
	return m


func _box(pos: Vector3, size: Vector3, color: Color, surface: bool) -> MeshInstance3D:
	var mi := MeshInstance3D.new()
	var bm := BoxMesh.new()
	bm.size = size
	mi.mesh = bm
	mi.position = pos + Vector3(0, size.y * 0.5, 0)
	var m := _obj_mat(color, true, size * 0.5)
	mi.material_override = m
	mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(mi)
	views.add_object(m, mi, surface)
	return mi


func _figure(color: Color) -> Array:
	var holder := MeshInstance3D.new()
	var body := MeshInstance3D.new()
	var cm := CapsuleMesh.new()
	var hgt := float(Cfg.rule("figure.single.height")) * world.h
	cm.height = hgt
	cm.radius = 0.28
	body.mesh = cm
	body.position.y = hgt * 0.5
	var m := _obj_mat(color, false, Vector3.ONE)
	body.material_override = m
	holder.add_child(body)
	return [holder, m]


## The player's base and the enemy base (§4, §5): a keep, houses, a tower with units on its
## levels, walls with a gate; surface units of the player. Structures are drawn at their
## rated heights in levels (§18.2).
func _scenery() -> void:
	var h := world.h
	var you := Color(0.25, 0.5, 1.0)
	var foe := Color(1.0, 0.32, 0.25)
	var stone := Color(0.78, 0.76, 0.72)
	for side in 2:
		var b: Vector2i = world.player_base if side == 0 else world.enemy_base
		var accent := you if side == 0 else foe
		var gy := h   # top of the level-0 ground
		var c := Vector3(b.x, gy, b.y)
		_box(c, Vector3(8, 4 * h, 8), stone, true)
		_box(c + Vector3(0, 4 * h, 0), Vector3(8.2, 0.25 * h, 8.2), accent, true)
		for off: Vector3 in [Vector3(-10, 0, -9), Vector3(10, 0, -9), Vector3(-10, 0, 9),
				Vector3(10, 0, 9)]:
			_box(c + off, Vector3(4, 2 * h, 4), stone, true)
			_box(c + off + Vector3(0, 2 * h, 0), Vector3(4.2, 0.2 * h, 4.2), accent, true)
		# Walls 3 levels high on a square of 44 cells with a gate gap on the east side.
		_box(c + Vector3(0, 0, -22), Vector3(45, 3 * h, 1), stone, true)
		_box(c + Vector3(0, 0, 22), Vector3(45, 3 * h, 1), stone, true)
		_box(c + Vector3(-22, 0, 0), Vector3(1, 3 * h, 43), stone, true)
		_box(c + Vector3(22, 0, -12.5), Vector3(1, 3 * h, 19), stone, true)
		_box(c + Vector3(22, 0, 12.5), Vector3(1, 3 * h, 19), stone, true)
		# A tower 10 levels high; its own units stand on levels 2, 5 and 8 (seen in a level
		# view above ground, §18.5).
		var tp := c + Vector3(14, 0, -14)
		_box(tp, Vector3(3, 10 * h, 3), stone, true)
		if side == 0:
			for lv: int in [2, 5, 8]:
				var f := _figure(accent)
				var node: MeshInstance3D = f[0]
				node.position = tp + Vector3(0, float(lv) * h, 0)
				add_child(node)
				views.add_object(f[1], node, false)
			for k in 6:
				var f := _figure(accent)
				var node: MeshInstance3D = f[0]
				node.position = c + Vector3(-4 + k * 1.6, 0, 13)
				add_child(node)
				views.add_object(f[1], node, true)
	for e in exc.list:
		var col := you if e["owner"] == Excavators.PLAYER else foe
		var f := _figure(col)
		var node: MeshInstance3D = e["node"]
		node.add_child(f[0])
		add_child(node)
		views.add_object(f[1], f[0], false)
		node.position = exc.cell_pos(e["cell"])
		if e["owner"] == Excavators.ENEMY:
			_enemy_nodes.append(e)


func _hud() -> void:
	var layer := CanvasLayer.new()
	add_child(layer)
	var box := StyleBoxFlat.new()
	box.bg_color = Color(0, 0, 0, 0.55)
	box.content_margin_left = 8
	box.content_margin_right = 8
	box.content_margin_top = 4
	box.content_margin_bottom = 4
	_help = Label.new()
	_help.text = HELP
	_help.add_theme_font_size_override("font_size", 15)
	_help.add_theme_stylebox_override("normal", box)
	_help.position = Vector2(8, 8)
	layer.add_child(_help)
	_stats = Label.new()
	_stats.add_theme_font_size_override("font_size", 15)
	_stats.add_theme_stylebox_override("normal", box)
	_stats.anchor_top = 1.0
	_stats.anchor_bottom = 1.0
	_stats.grow_vertical = Control.GROW_DIRECTION_BEGIN
	_stats.position = Vector2(8, -8)
	_stats.offset_left = 8
	_stats.offset_bottom = -8
	layer.add_child(_stats)
	_note = Label.new()
	_note.add_theme_font_size_override("font_size", 22)
	_note.add_theme_stylebox_override("normal", box)
	_note.anchor_left = 0.5
	_note.anchor_right = 0.5
	_note.anchor_top = 0.5
	_note.anchor_bottom = 0.5
	_note.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_note.grow_vertical = Control.GROW_DIRECTION_BOTH
	_note.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_note.visible = false
	layer.add_child(_note)


func show_note(text: String) -> void:
	_note.text = text
	_note.visible = true


# ---------------------------------------------------------------------------------------
# Picture presets for tools/picture/render.sh (docs/measurements/PP2-04-*.png)
# ---------------------------------------------------------------------------------------

const SHOTS := {
	"whole_map": {"target": Vector3(256, 0, 256), "yaw": -0.6, "pitch": 1.12, "dist": 610.0},
	"smooth_close": {"target": Vector3(150, 0, 160), "yaw": 2.4, "pitch": 0.5, "dist": 34.0},
	"see_through": {"target": Vector3(128, 0, 140), "yaw": -0.5, "pitch": 1.0, "dist": 75.0},
	"level_tunnel_base": {"target": Vector3(285, 0, 250), "yaw": -0.5, "pitch": 1.1,
		"dist": 95.0, "cut": -3},
	"water": {"target": Vector3(160, 0, 222), "yaw": 0.3, "pitch": 0.65, "dist": 70.0,
		"extra_steps": 140, "water_updates": 160},
	# Review round 1, difference 5: the enemy tunnel E at level -2 under your base, unseen.
	"level_black_tunnel": {"target": Vector3(122, 0, 127), "yaw": 0.0, "pitch": 1.35,
		"dist": 70.0, "cut": -2},
}


func _shot_config() -> Dictionary:
	return SHOTS.get(shot, {})


func _apply_shot(cfg: Dictionary) -> void:
	if cfg.is_empty():
		return
	rig.set_view(cfg["target"], cfg["yaw"], cfg["pitch"], cfg["dist"])
	if cfg.has("cut"):
		views.set_cut(cfg["cut"])
	_help.visible = false
