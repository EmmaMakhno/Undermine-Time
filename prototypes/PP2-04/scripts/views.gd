## The views of §18.5: surface view, see-through ground with three settings, level views
## cut at one level with three styles, several levels at once, and the level of a selected unit.
class_name Views
extends RefCounted

const STYLE_FADED := 0     # cut with faded depth (default)
const STYLE_ONLY := 1      # cut level only
const STYLE_ALL := 2       # all levels
const STYLE_NAMES := ["cut with faded depth", "cut level only", "all levels"]
const SEE_NAMES := ["graded", "in sight only", "off"]

var terrain: TerrainView
var world: World
var objects: Array[Dictionary] = []   # {"mat": ShaderMaterial, "node": Node3D, "surface": bool}

var cut := 0                 # level (-7 .. +7) of the cut; 0: surface view
var multi: Array[int] = []   # levels shown together; empty: not in that mode
var style := STYLE_FADED
var see := 0
var show_all := false

var _hold_time := 1.0
var _held_since := -1.0
var _held_set: Array[int] = []


func _init(t: TerrainView) -> void:
	terrain = t
	world = t.world
	_hold_time = float(Cfg.rule("ui.level_view.hold_time"))
	var all := terrain.materials()
	for m in all:
		m.set_shader_parameter("alpha_visible", float(Cfg.p("view", "alpha_visible")))
		m.set_shader_parameter("alpha_fog", float(Cfg.p("view", "alpha_fog")))
		m.set_shader_parameter("fade_per_level", float(Cfg.p("view", "fade_per_level")))
		m.set_shader_parameter("fade_max", float(Cfg.p("view", "fade_max")))
		m.set_shader_parameter("fog_dim", float(Cfg.p("sight", "fog_dim")))
		m.set_shader_parameter("fog_surface_dim", float(Cfg.p("sight", "fog_surface_dim")))


func add_object(mat: ShaderMaterial, node: Node3D, surface: bool) -> void:
	for k in ["cube_tex", "column_tex", "level_h", "level_min", "level_count", "map_n"]:
		mat.set_shader_parameter(k, terrain.terrain_mat.get_shader_parameter(k))
	objects.append({"mat": mat, "node": node, "surface": surface})
	apply()


func set_surface() -> void:
	cut = 0
	multi.clear()
	apply()


func set_cut(level: int) -> void:
	cut = level
	multi.clear()
	apply()


func set_multi(levels: Array[int]) -> void:
	multi = levels.duplicate()
	multi.sort()
	cut = 0
	apply()


func cycle_style() -> void:
	style = (style + 1) % 3
	apply()


func cycle_see() -> void:
	see = (see + 1) % 3
	apply()


func toggle_show_all() -> void:
	show_all = not show_all
	terrain.set_show_all(show_all)
	apply()


## Number keys (§18.5): 1 to 7 cut at -1 to -7, with U held at +1 to +7; a single key acts
## at once. Two or more keys held together for the hold time show those levels together.
func number_key(k: int, u_held: bool) -> void:
	set_cut(k if u_held else -k)


func process(now: float) -> void:
	var held: Array[int] = []
	var u := Input.is_physical_key_pressed(KEY_U)
	for k in range(1, 8):
		if Input.is_physical_key_pressed(KEY_0 + k):
			held.append(k if u else -k)
	if held.size() >= 2:
		if held != _held_set:
			_held_set = held
			_held_since = now
		elif now - _held_since >= _hold_time and multi != held:
			set_multi(held)
	else:
		_held_set.clear()
		_held_since = -1.0


func is_level_view() -> bool:
	return cut != 0 or not multi.is_empty()


func describe() -> String:
	var s := ""
	if not multi.is_empty():
		s = "levels %s together" % [", ".join(PackedStringArray(multi.map(func(v): return "%+d" % v)))]
	elif cut != 0:
		s = "level view, cut at %+d" % cut
	else:
		s = "surface view"
	if is_level_view():
		s += " (%s)" % STYLE_NAMES[style]
	return s + "; see-through ground: " + SEE_NAMES[see] + ("; map states off" if show_all else "")


func apply() -> void:
	var h := world.h
	var mode := 0
	var top := 1000.0
	var bottom := -1000.0
	var mask := 0
	var under := false
	if not multi.is_empty():
		mode = 2
		for l in multi:
			mask |= 1 << world.li(l)
		top = (multi.max() + 1) * h
		under = multi.max() < 0
	elif cut != 0:
		mode = 1
		top = (cut + 1) * h
		bottom = cut * h
		under = cut < 0
	if mode != 0 and style == STYLE_ALL:
		mode = 3
	for m in terrain.materials():
		_set_params(m, mode, top, bottom, mask)
	for c in world.levels:
		var lv := c + world.lmin
		var on := false
		if mode == 1:
			on = lv == cut
		elif mode == 2:
			on = multi.has(lv)
		terrain.caps[c].visible = on
	for o in objects:
		var m: ShaderMaterial = o["mat"]
		_set_params(m, mode, top, bottom, mask)
		var node: Node3D = o["node"]
		if o["surface"]:
			# In an underground cut with faded depth, and with all levels, surface units and
			# buildings show as outlines (§18.5). With "cut level only" and with several levels
			# underground they are hidden: object.gdshader hides every level that is not shown.
			var outline := (mode == 3) or (under and style == STYLE_FADED and mode == 1)
			node.visible = not (mode == 1 and under and style == STYLE_ONLY)
			m.set_shader_parameter("mode", 1 if outline else 0)
			m.set_shader_parameter("clip_by_cut", not outline)


func _set_params(m: ShaderMaterial, mode: int, top: float, bottom: float, mask: int) -> void:
	m.set_shader_parameter("view_mode", mode)
	m.set_shader_parameter("cut_style", 1 if style == STYLE_ONLY else 0)
	m.set_shader_parameter("cut_top", top)
	m.set_shader_parameter("cut_bottom", bottom)
	m.set_shader_parameter("level_mask", mask)
	m.set_shader_parameter("see_mode", see)
	m.set_shader_parameter("show_all", show_all)
