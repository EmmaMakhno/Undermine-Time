## Draws the world: cubes in greyscale by elevation with a pattern per material (GDD §18.4),
## the views of §18.5, structures, workers, the ghost of a drawing tool (§18.9), shoring, pile
## sites and the support zone of the selected structure. Drawing only; floats are allowed here.
## Cell (x, y) is drawn at 3D x and -y, so that north (larger y) is away from the camera.
class_name Render
extends Node3D

const MATS := [World.SOIL, World.STONE, World.ORE, World.CRYSTAL]
const RUBBLE_KEY := 10
const UNKNOWN_KEY := 11

var w: World
var crew: Crew
var view: ViewState
var tools: DrawTools
var hl := 0.618              # drawn height of a level in cell widths (§3.2)
var selected := -1

var _mm := {}                # key -> MultiMeshInstance3D (opaque); key + 100: translucent
var _plates := {}            # "open", "shored", "ok", "red", "unknown", "pile", "sup", "broken"
var _struct_nodes := {}      # structure id -> MeshInstance3D
var _struct_drawn_base := {} # structure id -> float, for the sinking animation
var _worker_nodes: Array = []
var _carry_nodes: Array = []
var _grid: MeshInstance3D
var _site_flag: MeshInstance3D
var _dust: Array = []
var _falling := {}           # structure id -> seconds left of its fall (state "Collapsing", §6.5)
var _was_alive := {}         # structure id -> alive when last drawn
var _fall_time := 2.5
var freeze_fall := false     # pictures only: a fall drawn does not advance
var _fade := 0.13
var _fade_min := 0.25
var _alpha := 0.42
var terrain_dirty := true


func setup(world: World, c: Crew, v: ViewState, t: DrawTools) -> void:
	w = world
	crew = c
	view = v
	tools = t
	hl = float(Cfg.rule("terrain.level.height_fraction"))
	_fade = float(Cfg.p("view", "fade_per_level"))
	_fade_min = float(Cfg.p("view", "fade_min"))
	_alpha = float(Cfg.p("view", "translucent_alpha"))
	_fall_time = float(Cfg.p("view", "collapse_seconds"))
	var box := BoxMesh.new()
	box.size = Vector3(1.0, hl, 1.0)
	for key in MATS + [RUBBLE_KEY, UNKNOWN_KEY]:
		_mm[key] = _make_mm(box, _material(_pattern(key), false))
		_mm[key + 100] = _make_mm(box, _material(_pattern(key), true))
	var plate := BoxMesh.new()
	plate.size = Vector3(0.96, 0.04, 0.96)
	_plates["open"] = _make_mm(plate, _material(_pattern_frame(Color(1, 1, 1), Color(0.5, 0.5, 0.5)), false))
	_plates["shored"] = _make_mm(plate, _material(_pattern_shored(), false))
	_plates["sup"] = _make_mm(plate, _material(_pattern_frame(Color(1, 1, 1), Color(0, 0, 0, 0)), true))
	_plates["broken"] = _make_mm(plate, _material(_pattern_cross(), true))
	var gbox := BoxMesh.new()
	gbox.size = Vector3(0.9, hl * 0.9, 0.9)
	for k in ["ok", "red", "unknown", "pile"]:
		_plates[k] = _make_mm(gbox, _material(_pattern_frame(Color(1, 1, 1), Color(1, 1, 1, 0.55)), true))
	_grid = MeshInstance3D.new()
	var gm := StandardMaterial3D.new()
	gm.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	gm.vertex_color_use_as_albedo = true
	gm.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	_grid.material_override = gm
	add_child(_grid)
	_site_flag = MeshInstance3D.new()
	var cyl := CylinderMesh.new()
	cyl.top_radius = 0.06
	cyl.bottom_radius = 0.06
	cyl.height = 2.2
	_site_flag.mesh = cyl
	var fm := StandardMaterial3D.new()
	fm.albedo_color = Color(0.95, 0.8, 0.2)
	_site_flag.material_override = fm
	add_child(_site_flag)
	for wk in crew.workers:
		var n := MeshInstance3D.new()
		var cap := CapsuleMesh.new()
		cap.radius = 0.22
		cap.height = 1.28 * hl
		n.mesh = cap
		var wm := StandardMaterial3D.new()
		wm.albedo_color = Color(0.2, 0.45, 0.95)
		n.material_override = wm
		add_child(n)
		_worker_nodes.append(n)
		var cn := MeshInstance3D.new()
		var cb := BoxMesh.new()
		cb.size = Vector3(0.3, 0.2, 0.3)
		cn.mesh = cb
		var cmat := StandardMaterial3D.new()
		cmat.albedo_color = Color(0.55, 0.42, 0.3)
		cn.material_override = cmat
		add_child(cn)
		_carry_nodes.append(cn)


func _make_mm(mesh: Mesh, mat: Material) -> MultiMeshInstance3D:
	var mm := MultiMesh.new()
	mm.transform_format = MultiMesh.TRANSFORM_3D
	mm.use_colors = true
	mm.mesh = mesh
	var inst := MultiMeshInstance3D.new()
	inst.multimesh = mm
	inst.material_override = mat
	add_child(inst)
	return inst


func _material(tex: Texture2D, translucent: bool) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_texture = tex
	m.vertex_color_use_as_albedo = true
	m.uv1_triplanar = true
	m.uv1_world_triplanar = true
	m.uv1_scale = Vector3(1, 1, 1)
	m.texture_filter = BaseMaterial3D.TEXTURE_FILTER_NEAREST
	m.roughness = 0.95
	if translucent:
		m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		m.cull_mode = BaseMaterial3D.CULL_DISABLED
	return m


# ---------------------------------------------------------------- patterns (§18.4)

func _img() -> Image:
	return Image.create(16, 16, false, Image.FORMAT_RGBA8)


func _pattern(key: int) -> Texture2D:
	var im := _img()
	for y in 16:
		for x in 16:
			var v := 1.0
			match key:
				World.SOIL:
					v = 0.82 if ((x * 7 + y * 13) % 23 == 0 or (x * 5 + y * 3) % 31 == 0) else 1.0
				World.STONE:
					var row := y / 4
					var off := 4 if row % 2 == 1 else 0
					v = 0.5 if (y % 4 == 0 or (x + off) % 8 == 0) else 1.0
				World.ORE:
					v = 0.3 if ((x % 5 == 2 and y % 5 == 2) or (x % 5 == 3 and y % 5 == 2) or (x % 5 == 2 and y % 5 == 3)) else 1.0
				World.CRYSTAL:
					var d := absi(x - 8) + absi(y - 8)
					v = 0.35 if (d == 6 or d == 3) else 1.0
				RUBBLE_KEY:
					v = 0.55 if ((x + y) % 5 == 0 or (x - y + 16) % 5 == 0) else 1.0
				UNKNOWN_KEY:
					v = 1.0
			if x == 0 or y == 0:
				v *= 0.9
			im.set_pixel(x, y, Color(v, v, v, 1.0))
	return ImageTexture.create_from_image(im)


func _pattern_frame(edge: Color, inner: Color) -> Texture2D:
	var im := _img()
	for y in 16:
		for x in 16:
			var e := x < 2 or y < 2 or x > 13 or y > 13
			im.set_pixel(x, y, edge if e else inner)
	return ImageTexture.create_from_image(im)


func _pattern_shored() -> Texture2D:
	var im := _img()
	var wood := Color(0.62, 0.42, 0.22)
	for y in 16:
		for x in 16:
			var c := Color(0.5, 0.5, 0.5)
			if x < 2 or y < 2 or x > 13 or y > 13 or absi(x - y) <= 1 or absi(x + y - 15) <= 1:
				c = wood
			im.set_pixel(x, y, c)
	return ImageTexture.create_from_image(im)


func _pattern_cross() -> Texture2D:
	var im := _img()
	for y in 16:
		for x in 16:
			var on := absi(x - y) <= 1 or absi(x + y - 15) <= 1 or x < 2 or y < 2 or x > 13 or y > 13
			im.set_pixel(x, y, Color(1, 1, 1, 1) if on else Color(0, 0, 0, 0))
	return ImageTexture.create_from_image(im)


# ---------------------------------------------------------------- terrain

## Greyscale by elevation (§18.4): darkest at -7, lightest at +7, in 15 even steps, never pure
## black or white.
func grey(z: int) -> float:
	return 0.16 + 0.74 * float(z - w.lmin) / float(w.nl - 1)


func cube_xform(x: int, y: int, z: int) -> Transform3D:
	return Transform3D(Basis(), Vector3(x + 0.5, (z + 0.5) * hl, -(y + 0.5)))


func _key_of(x: int, y: int, z: int) -> int:
	if w.known[w.idx(x, y, z)] == 0:
		return UNKNOWN_KEY
	if w.rubble[w.idx(x, y, z)] == 1:
		return RUBBLE_KEY
	return w.m(x, y, z)


func rebuild_terrain() -> void:
	var lists := {}
	for key in _mm:
		lists[key] = []
	var open_list: Array = []
	var shored_list: Array = []
	var shown: Array = []
	var top_cut := w.lmax
	var mode := "surface"
	if not view.multi.is_empty():
		mode = "multi"
		shown = view.multi
		top_cut = view.multi.max()
	elif view.cut != 0:
		mode = ["faded", "only", "all"][view.style]
		top_cut = view.cut
		shown = [view.cut]
	if not view.multi.is_empty() and view.style == ViewState.STYLE_ALL:
		mode = "all"
	var low_shown: int = shown.min() if not shown.is_empty() else w.lmin
	for y in w.ny:
		for x in w.nx:
			var t := w.top(x, y)
			for z in range(w.lmin, mini(t, top_cut) + 1):
				var mt := w.m(x, y, z)
				if mt == World.OPEN:
					if (mode == "faded" or mode == "only" or mode == "multi") and shown.has(z):
						if w.shored[w.idx(x, y, z)] == 1:
							shored_list.append([x, y, z])
						else:
							open_list.append([x, y, z])
					elif mode == "all" and z < t:
						var g := grey(z)
						lists[World.SOIL].append([cube_xform(x, y, z), Color(g, g, g)])
					continue
				if mode == "all":
					continue
				if (mode == "only" or mode == "multi") and not shown.has(z):
					continue
				if not _exposed(x, y, z, top_cut, mode, shown):
					continue
				var key := _key_of(x, y, z)
				var g := grey(z)
				var a := 1.0
				var translucent := false
				if mode == "faded" and z < top_cut:
					g *= maxf(_fade_min, 1.0 - _fade * float(top_cut - z))
				if mode == "multi" and z > low_shown:
					a = _alpha
					translucent = true
				var col := Color(g, g, g, a)
				if key == UNKNOWN_KEY:
					col = Color(0.07, 0.07, 0.08, a)
				lists[key + (100 if translucent else 0)].append([cube_xform(x, y, z), col])
	for key in _mm:
		_fill(_mm[key].multimesh, lists[key])
	var ol: Array = []
	for e in open_list:
		var g := grey(e[2])
		ol.append([_plate_xform(e[0], e[1], e[2]), Color(g, g, g)])
	_fill(_plates["open"].multimesh, ol)
	var sl: Array = []
	for e in shored_list:
		var g := 0.5 + 0.5 * grey(e[2])
		sl.append([_plate_xform(e[0], e[1], e[2]), Color(g, g, g)])
	_fill(_plates["shored"].multimesh, sl)
	_build_grid(top_cut if mode != "surface" and mode != "all" else -100)
	terrain_dirty = false


func _plate_xform(x: int, y: int, z: int) -> Transform3D:
	return Transform3D(Basis(), Vector3(x + 0.5, z * hl + 0.03, -(y + 0.5)))


func _solid_in_view(x: int, y: int, z: int, top_cut: int, mode: String, shown: Array) -> bool:
	if not w.inside(x, y):
		return false
	if z > top_cut:
		return false
	if (mode == "only" or mode == "multi") and not shown.has(z):
		return false
	return w.m(x, y, z) != World.OPEN


func _exposed(x: int, y: int, z: int, top_cut: int, mode: String, shown: Array) -> bool:
	if not _solid_in_view(x, y, z + 1, top_cut, mode, shown):
		return true
	if x == 0 or y == 0 or x == w.nx - 1 or y == w.ny - 1:
		return true
	for d in World.DIR4:
		if not _solid_in_view(x + d.x, y + d.y, z, top_cut, mode, shown):
			return true
	return false


func _fill(mm: MultiMesh, items: Array) -> void:
	mm.instance_count = items.size()
	for i in items.size():
		mm.set_instance_transform(i, items[i][0])
		mm.set_instance_color(i, items[i][1])


func _build_grid(level: int) -> void:
	if level < w.lmin:
		_grid.mesh = null
		return
	var im := ImmediateMesh.new()
	im.surface_begin(Mesh.PRIMITIVE_LINES)
	var yv := (level + 1) * hl + 0.015
	var c := Color(0.0, 0.0, 0.0, 0.45)
	for x in w.nx + 1:
		im.surface_set_color(c)
		im.surface_add_vertex(Vector3(x, yv, 0))
		im.surface_set_color(c)
		im.surface_add_vertex(Vector3(x, yv, -w.ny))
	for y in w.ny + 1:
		im.surface_set_color(c)
		im.surface_add_vertex(Vector3(0, yv, -y))
		im.surface_set_color(c)
		im.surface_add_vertex(Vector3(w.nx, yv, -y))
	im.surface_end()
	_grid.mesh = im


# ---------------------------------------------------------------- structures

func _struct_material(s: Dictionary, outline: bool) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	var base := Color(0.86, 0.84, 0.8)
	if s.kind == "gate":
		base = Color(0.45, 0.33, 0.22)
	m.albedo_color = base
	if outline:
		m.albedo_color = Color(base.r, base.g, base.b, 0.22)
		m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	return m


## Draws the structures. In a level view below ground they show as outlines (§18.5, cut with
## faded depth). A level view above ground cuts through them: only their levels up to the cut
## are drawn, solid (§18.5). A structure that is destroyed is drawn falling into the ground for
## view.collapse_seconds with the label "Collapsing" (§6.5: Collapsing is shown while a
## structure falls; in the rules it is already destroyed).
func update_structures(delta: float) -> void:
	var cut_above := _cut_above_ground()
	var outline := view.is_level_view() and cut_above < 0
	for s in w.structures:
		var n: MeshInstance3D = _struct_nodes.get(s.id)
		if n == null:
			n = MeshInstance3D.new()
			var b := BoxMesh.new()
			var lo := Vector2i(1 << 20, 1 << 20)
			var hi := Vector2i(-1, -1)
			for c in s.cells:
				lo = Vector2i(mini(lo.x, c.x), mini(lo.y, c.y))
				hi = Vector2i(maxi(hi.x, c.x), maxi(hi.y, c.y))
			var sz := Vector2(hi.x - lo.x + 1, hi.y - lo.y + 1)
			var inset := 0.0 if s.kind == "tower" else 0.12
			b.size = Vector3(sz.x - inset, s.height * hl, sz.y - inset)
			n.mesh = b
			n.set_meta("center", Vector2(lo.x + sz.x * 0.5, lo.y + sz.y * 0.5))
			add_child(n)
			if s.kind == "tower":
				var band := MeshInstance3D.new()
				var bb := BoxMesh.new()
				bb.size = Vector3(sz.x + 0.06, 0.18, sz.y + 0.06)
				band.mesh = bb
				var bm := StandardMaterial3D.new()
				bm.albedo_color = Color(0.85, 0.2, 0.18)
				band.material_override = bm
				band.position = Vector3(0, s.height * hl * 0.5 - 0.3, 0)
				band.name = "Band"
				n.add_child(band)
			var lab := Label3D.new()
			lab.name = "State"
			lab.text = "Collapsing"
			lab.billboard = BaseMaterial3D.BILLBOARD_ENABLED
			lab.no_depth_test = true
			lab.font_size = 64
			lab.outline_size = 16
			lab.modulate = Color(1.0, 0.55, 0.2)
			lab.visible = false
			add_child(lab)
			n.set_meta("label", lab)
			_struct_nodes[s.id] = n
			_struct_drawn_base[s.id] = float(s.base)
			_was_alive[s.id] = s.alive
		if _was_alive[s.id] and not s.alive:
			_falling[s.id] = _fall_time
		_was_alive[s.id] = s.alive
		var ctr: Vector2 = n.get_meta("center")
		var lab3: Label3D = n.get_meta("label")
		var fall_left: float = _falling.get(s.id, 0.0)
		if fall_left > 0.0 and not freeze_fall:
			fall_left = maxf(0.0, fall_left - delta)
			_falling[s.id] = fall_left
			if fall_left == 0.0:
				_falling.erase(s.id)
		var falling := fall_left > 0.0
		n.visible = s.alive or falling
		lab3.visible = falling
		n.material_override = _struct_material(s, outline)
		var target := float(s.base)
		var drawn: float = _struct_drawn_base[s.id]
		if drawn > target:
			drawn = maxf(target, drawn - delta * 0.8)
			_struct_drawn_base[s.id] = drawn
			if randf() < 0.5:
				_spawn_dust(n.get_meta("center"), drawn)
		# Levels drawn: all of them; up to the cut in a level view above ground; while falling,
		# fewer and fewer as the structure goes into the ground.
		var shown := float(s.height)
		if cut_above >= 0:
			shown = clampf(float(cut_above) - drawn, 0.0, float(s.height))
		if falling:
			shown = minf(shown, float(s.height) * fall_left / _fall_time)
			if randf() < 0.3 and not freeze_fall:
				_spawn_dust(ctr, drawn)
		n.scale = Vector3(1.0, maxf(shown / float(s.height), 0.001), 1.0)
		if s.alive and shown <= 0.0:
			n.visible = false
		var band_node := n.get_node_or_null("Band")
		if band_node != null:
			band_node.visible = shown >= float(s.height)
		n.position = Vector3(ctr.x, (drawn + 1.0) * hl + shown * hl * 0.5, -ctr.y)
		lab3.position = Vector3(ctr.x, (drawn + 1.0 + float(s.height)) * hl + 0.8, -ctr.y)


## The cut level of a level view above ground (U with 1 to 7, alone or several levels), or -1.
func _cut_above_ground() -> int:
	if not view.multi.is_empty():
		var top_level: int = view.multi.max()
		return top_level if top_level > 0 else -1
	return view.cut if view.cut > 0 else -1


## Starts the fall of a destroyed structure with `fraction` of the fall time left (pictures).
func start_fall(id: int, fraction: float) -> void:
	_falling[id] = _fall_time * fraction


## True while the structure is drawn falling, that is, while its state shows "Collapsing".
func is_falling(id: int) -> bool:
	return _falling.has(id)


func _spawn_dust(ctr: Vector2, base: float) -> void:
	var p := CPUParticles3D.new()
	p.one_shot = true
	p.amount = 24
	p.lifetime = 1.4
	p.explosiveness = 0.8
	p.emission_shape = CPUParticles3D.EMISSION_SHAPE_BOX
	p.emission_box_extents = Vector3(1.6, 0.2, 1.6)
	p.direction = Vector3(0, 1, 0)
	p.spread = 70.0
	p.initial_velocity_min = 0.5
	p.initial_velocity_max = 1.5
	p.gravity = Vector3(0, -0.6, 0)
	var sm := SphereMesh.new()
	sm.radius = 0.12
	sm.height = 0.24
	p.mesh = sm
	var dm := StandardMaterial3D.new()
	dm.albedo_color = Color(0.7, 0.66, 0.6, 0.7)
	dm.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	p.material_override = dm
	p.position = Vector3(ctr.x, (base + 1.0) * hl, -ctr.y)
	add_child(p)
	p.emitting = true
	_dust.append([p, 2.0])


func animate_now() -> void:
	for s in w.structures:
		_struct_drawn_base[s.id] = float(s.base)


# ---------------------------------------------------------------- workers

func update_workers(_delta: float) -> void:
	for i in crew.workers.size():
		var wk: Dictionary = crew.workers[i]
		var p: Vector3i = wk.pos
		var pos := Vector3(p.x + 0.5, p.z * hl, -(p.y + 0.5))
		if (wk.state == Crew.WALK_DIG or wk.state == Crew.WALK_DROP) and not wk.path.is_empty() and wk.step_total > 0:
			var nxt: Vector3i = wk.path[0]
			var f := 1.0 - float(wk.step_left) / float(wk.step_total)
			pos = pos.lerp(Vector3(nxt.x + 0.5, nxt.z * hl, -(nxt.y + 0.5)), f)
		var n: MeshInstance3D = _worker_nodes[i]
		n.position = pos + Vector3(0, 0.64 * hl, 0)
		var hidden := view.is_level_view() and p.z > view.work_level() + 1 and view.style != ViewState.STYLE_ALL
		n.visible = not hidden
		var cn: MeshInstance3D = _carry_nodes[i]
		cn.visible = n.visible and wk.carry != World.OPEN
		cn.position = pos + Vector3(0, 1.28 * hl + 0.1, 0)
	var keep: Array = []
	for d in _dust:
		d[1] -= _delta
		if d[1] <= 0.0:
			d[0].queue_free()
		else:
			keep.append(d)
	_dust = keep


# ---------------------------------------------------------------- ghost and support

func update_overlays() -> void:
	var g := tools.ghost
	var lists := {"ok": [], "red": [], "unknown": [], "pile": []}
	if not g.is_empty():
		for e in g.cubes:
			var v: Vector3i = e[0]
			var k: String = ["ok", "red", "unknown"][e[1]]
			var col: Color = [Color(0.3, 0.95, 0.4, 0.5), Color(1.0, 0.15, 0.1, 0.6), Color(0.55, 0.62, 0.85, 0.55)][e[1]]
			lists[k].append([cube_xform(v.x, v.y, v.z), col])
		for c in g.pile:
			var t := w.top(c.x, c.y)
			for k in g.pile[c]:
				lists["pile"].append([cube_xform(c.x, c.y, t + 1 + k), Color(0.75, 0.55, 0.3, 0.45)])
	for k in lists:
		_fill(_plates[k].multimesh, lists[k])
	# Pile site flag: the site of the order being drawn, else the site the player set.
	var site := Vector2i(-1, -1)
	if not g.is_empty():
		site = g.site
	elif tools.pile_site.x >= 0:
		site = tools.pile_site
	_site_flag.visible = site.x >= 0
	if site.x >= 0:
		_site_flag.position = Vector3(site.x + 0.5, (w.top(site.x, site.y) + 1) * hl + 1.1, -(site.y + 0.5))
	# Support zone of the selected structure: green plates for columns that support it, red
	# crosses for broken columns (§18.5 "excavated support areas").
	var sup: Array = []
	var brk: Array = []
	if selected >= 0 and w.structures[selected].alive:
		var s: Dictionary = w.structures[selected]
		var rb := w.roof_bottom(s)
		for c in w.support_zone(s):
			var yv := (w.top(c.x, c.y) + 1) * hl + 0.06
			if view.is_level_view():
				yv = (view.work_level() + 1) * hl + 0.06
			var xf := Transform3D(Basis(), Vector3(c.x + 0.5, yv, -(c.y + 0.5)))
			if w.column_supports(c.x, c.y, rb):
				sup.append([xf, Color(0.25, 0.95, 0.35, 0.9)])
			else:
				brk.append([xf, Color(1.0, 0.2, 0.15, 0.95)])
	_fill(_plates["sup"].multimesh, sup)
	_fill(_plates["broken"].multimesh, brk)
