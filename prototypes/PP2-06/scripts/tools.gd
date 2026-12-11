## The drawing tools of GDD §18.9: tunnels, excavation volumes and pile sites. This file holds
## the state of the tool and computes its ghost: the cubes, their state (usable, red, unknown),
## the cost with shoring timber (§6.2) and the pile the order will make (§6.3).
class_name DrawTools
extends RefCounted

const NONE := 0
const TUNNEL := 1
const VOLUME := 2
const PILE := 3
const TOOL_NAMES := ["none", "tunnel", "excavation volume", "pile site"]

const GOOD := 0
const RED := 1
const UNKNOWN := 2

var w: World
var crew: Crew
var tool := NONE
var points: Array = []          # tunnel points: Vector3i(x, y, floor level)
var width := 1
var height := 1
var mining := false
var vol_a := Vector2i(-1, -1)   # first corner of the volume rectangle
var vol_b := Vector2i(-1, -1)
var vol_level := 0              # the cut level the rectangle lies on
var vol_phase := 0              # 0: no rectangle, 1: dragging, 2: setting the depth
var depth := 1
var pile_site := Vector2i(-1, -1)   # chosen by the player; (-1, -1): the workers choose
var hover := Vector3i(-1, -1, 0)    # the cell under the mouse and the level of the next point
var ghost: Dictionary = {}

var _width_max := 6
var _height_max := 4
var _depth_max := 7
var _step_max := 1


func _init(world: World, c: Crew) -> void:
	w = world
	crew = c
	width = int(Cfg.p("tool", "tunnel_width"))
	height = int(Cfg.p("tool", "tunnel_height"))
	_width_max = int(Cfg.p("tool", "width_max"))
	_height_max = int(Cfg.p("tool", "height_max"))
	_depth_max = int(Cfg.p("tool", "depth_max"))
	_step_max = Cfg.ri("unit.move.step_levels_max")


func start(t: int) -> void:
	tool = t
	points.clear()
	vol_phase = 0
	depth = 1
	ghost = {}


func cancel() -> void:
	start(NONE)


func set_width(v: int) -> void:
	width = clampi(v, 1, _width_max)


func set_height(v: int) -> void:
	height = clampi(v, 1, _height_max)


func set_depth(v: int) -> void:
	depth = clampi(v, 1, _depth_max)


## Backspace removes the last point placed (§18.9).
func remove_last() -> void:
	if tool == TUNNEL and not points.is_empty():
		points.pop_back()
	elif tool == VOLUME and vol_phase > 0:
		vol_phase = 0


# ---------------------------------------------------------------- geometry

## Integer division rounded down, also for negative numbers.
static func fdiv(a: int, b: int) -> int:
	var q := a / b
	if (a % b != 0) and ((a < 0) != (b < 0)):
		q -= 1
	return q


## The cells of a line from a to b that touch along a side (no corner-only steps), so that a
## tunnel one cell wide can be walked along the grid.
static func line4(a: Vector2i, b: Vector2i) -> Array:
	var dx := absi(b.x - a.x)
	var dy := absi(b.y - a.y)
	var sx := 1 if b.x > a.x else -1
	var sy := 1 if b.y > a.y else -1
	var x := a.x
	var y := a.y
	var ix := 0
	var iy := 0
	var out: Array = [Vector2i(x, y)]
	while ix < dx or iy < dy:
		if (1 + 2 * ix) * dy < (1 + 2 * iy) * dx:
			x += sx
			ix += 1
		else:
			y += sy
			iy += 1
		out.append(Vector2i(x, y))
	return out


## Tunnel cells with their floor level: between two points at different levels the tunnel
## slopes evenly (§18.9). Each entry: [Vector2i cell, int floor level, bool too steep].
func tunnel_path(pts: Array) -> Array:
	var out: Array = []
	for k in range(1, pts.size()):
		var a: Vector3i = pts[k - 1]
		var b: Vector3i = pts[k]
		var cells := line4(Vector2i(a.x, a.y), Vector2i(b.x, b.y))
		var n := cells.size()
		var prev_level := a.z
		for i in n:
			if k > 1 and i == 0:
				continue
			var lv := a.z
			if n > 1:
				lv = a.z + fdiv(2 * (b.z - a.z) * i + (n - 1), 2 * (n - 1))
			var steep := absi(lv - prev_level) > _step_max
			prev_level = lv
			var dominant_x := absi(b.x - a.x) >= absi(b.y - a.y)
			out.append([cells[i], lv, steep, dominant_x])
	if pts.size() == 1:
		var p: Vector3i = pts[0]
		out.append([Vector2i(p.x, p.y), p.z, false, true])
	return out


## The cubes of a tunnel of the current width and height along `pts`.
func tunnel_cubes(pts: Array) -> Array:
	var cubes: Array = []
	var seen := {}
	var lo := -((width - 1) / 2)
	for e in tunnel_path(pts):
		var cell: Vector2i = e[0]
		for o in range(lo, lo + width):
			var c := cell + (Vector2i(0, o) if e[3] else Vector2i(o, 0))
			for z in range(e[1], e[1] + height):
				var v := Vector3i(c.x, c.y, z)
				if not seen.has(v):
					seen[v] = true
					cubes.append([v, e[2]])
	return cubes


func volume_cubes() -> Array:
	var cubes: Array = []
	var a := Vector2i(mini(vol_a.x, vol_b.x), mini(vol_a.y, vol_b.y))
	var b := Vector2i(maxi(vol_a.x, vol_b.x), maxi(vol_a.y, vol_b.y))
	for z in range(vol_level, vol_level - depth, -1):
		for y in range(a.y, b.y + 1):
			for x in range(a.x, b.x + 1):
				cubes.append([Vector3i(x, y, z), false])
	return cubes


# ---------------------------------------------------------------- ghost

## The ghost of §18.9: every cube with its state, the size, the number of cubes, the timber for
## shoring, and the pile site with the pile it will make. Cells the order cannot use are red;
## cells of unknown geology are unknown and are not counted in the cost.
func compute_ghost() -> Dictionary:
	var raw: Array = []
	var label := ""
	if tool == TUNNEL:
		var pts := points.duplicate()
		if hover.x >= 0:
			pts.append(hover)
		if pts.is_empty():
			ghost = {}
			return ghost
		raw = tunnel_cubes(pts)
		var cells := tunnel_path(pts).size()
		label = "Tunnel %d × %d, %d cells long" % [width, height, cells]
		label += "; " + fit_text()
	elif tool == VOLUME and vol_phase > 0:
		raw = volume_cubes()
		var sx := absi(vol_b.x - vol_a.x) + 1
		var sy := absi(vol_b.y - vol_a.y) + 1
		label = "Volume %d × %d × %d = %d cubes" % [sx, sy, depth, sx * sy * depth]
	else:
		ghost = {}
		return ghost
	# The cubes this order removes for certain: known and usable. Red cubes stay, and an unknown
	# cube may be stone that stays, so ground of either kind above a cube counts for shoring.
	var inorder := {}
	for e in raw:
		var u: Vector3i = e[0]
		if not e[1] and w.inside(u.x, u.y) and u.z >= w.lmin and u.z <= w.lmax \
				and w.known[w.idx(u.x, u.y, u.z)] == 1 and w.diggable(u.x, u.y, u.z, mining):
			inorder[u] = true
	var cubes: Array = []
	var ok := 0
	var red := 0
	var unknown := 0
	var timber := 0
	var soil := 0
	var mined := 0
	var order_cubes: Array = []
	for e in raw:
		var v: Vector3i = e[0]
		if not w.inside(v.x, v.y) or v.z < w.lmin or v.z > w.lmax:
			if w.inside(v.x, v.y) and v.z > w.lmax:
				continue
			cubes.append([v, RED])
			red += 1
			continue
		var mt := w.m(v.x, v.y, v.z)
		if mt == World.OPEN:
			if w.structure_at_cube(v.x, v.y, v.z) >= 0:
				cubes.append([v, RED])
				red += 1
			continue
		var st := GOOD
		if e[1]:
			st = RED
		elif w.known[w.idx(v.x, v.y, v.z)] == 0:
			st = UNKNOWN
		elif not w.diggable(v.x, v.y, v.z, mining):
			st = RED
		cubes.append([v, st])
		if st == RED:
			red += 1
			continue
		order_cubes.append(v)
		if st == UNKNOWN:
			unknown += 1
			continue
		ok += 1
		if mt == World.SOIL:
			soil += 1
		else:
			mined += 1
		# Shoring timber (§6.2): ground above the cube that this order does not remove. The
		# workers dig each column of an order from the top down (Crew._order_cube_above), so this
		# is the timber they pay, unless soil slides onto the column while the order is dug.
		for z in range(v.z + 1, w.top(v.x, v.y) + 1):
			if w.m(v.x, v.y, z) != World.OPEN and not inorder.has(Vector3i(v.x, v.y, z)):
				timber += w.shoring_cost
				break
	var site := pile_site
	if site.x < 0:
		site = crew.default_pile_site(order_cubes)
	var shape := w.pile_shape(site, soil)
	var pile_high := 0
	for c in shape:
		pile_high = maxi(pile_high, shape[c])
	var cost := _n(ok, "cube")
	if mined > 0:
		cost += " (%d mined)" % mined
	if unknown > 0:
		cost += ", %d unknown (not counted)" % unknown
	if red > 0:
		cost += ", %d red (cannot be used)" % red
	label += "\n" + cost + "; timber %d for shoring" % timber
	label += "\nPile site (%d, %d)%s: %s, up to %s high on %s" % [
		site.x, site.y, "" if pile_site.x >= 0 else " chosen by the workers", _n(soil, "cube"),
		_n(pile_high, "level"), _n(shape.size(), "cell")]
	ghost = {"cubes": cubes, "order": order_cubes, "ok": ok, "red": red, "unknown": unknown,
		"timber": timber, "site": site, "pile": shape, "label": label, "soil": soil}
	return ghost


## Which unit sizes fit through a tunnel of the current height (§6.1 with the passing rule of
## §5.5): S(n) = base + floor(n / soldiers_per_level).
func fit_text() -> String:
	var base := Cfg.ri("unit.height.base")
	var per := Cfg.ri("unit.height.soldiers_per_level")
	var normal := 0
	var any := 0
	for n in range(1, 7):
		var s := base + n / per
		if s < height:
			normal = n
			any = n
		elif s == height:
			any = n
			if n == 1 or n % per == 0:
				normal = n
	return "units of up to %s pass at normal speed, up to %d ducking" % [_n(normal, "soldier"), any]


static func _n(n: int, word: String) -> String:
	return "%d %s%s" % [n, word, "" if n == 1 else "s"]
