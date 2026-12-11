## The cubes of the map and the rules that change them, in integer arithmetic only:
## digging and shoring (GDD §6.2), the pile rule and pile sites (§6.3), and undermining
## (§6.5): support zone, roof, support column, collapse when the last supporting column
## breaks, what falls, and towers that sink.
## No rule identifier exists yet for these rules: the rule file W6-structural-support.md
## (task PP3-20) and X1 are not written. Functions cite the GDD section and the system
## identifier of PLAN.md Part 5 (W-SUPPORT, X-DIG, W-SOIL, X-SPOIL).
class_name World
extends RefCounted

const OPEN := 0
const SOIL := 1
const STONE := 2
const ORE := 3
const CRYSTAL := 4
const MAT_NAMES := ["open", "soil", "stone", "metal ore", "time crystal"]

# Directions in a fixed order (§6.3: slides are processed in a fixed order).
const DIR8 := [Vector2i(0, -1), Vector2i(1, 0), Vector2i(0, 1), Vector2i(-1, 0),
	Vector2i(1, -1), Vector2i(1, 1), Vector2i(-1, 1), Vector2i(-1, -1)]
const DIR4 := [Vector2i(0, -1), Vector2i(1, 0), Vector2i(0, 1), Vector2i(-1, 0)]

var nx := 0
var ny := 0
var lmin := 0
var lmax := 0
var nl := 0

var mat := PackedByteArray()      # material of each cube
var rubble := PackedByteArray()   # 1: the cube is rubble (§6.3)
var shored := PackedByteArray()   # 1: the cube was removed with ground above it (§6.2)
var known := PackedByteArray()    # 1: the player knows the cube's material (§18.5)
var tops := PackedInt32Array()    # level of the highest solid cube of each column; lmin-1 if none
var occ := PackedInt32Array()     # 1 + index of the structure standing on the cell; 0 if none

var structures: Array = []        # Dictionary per structure, see add_structure
var events: Array = []            # collapses since the last read, for the game and the tests
var dropped_columns: Array = []   # columns whose ground dropped in a collapse, for the workers
var timber_used := 0
var cubes_removed := 0

# Rule values (spec/params.toml through rules.cfg).
var ring := 1
var slope_max := 1
var diag_slope_max := 2
var shoring_cost := 1
var sink_divisor := 7
var band_count := 3

var _dirty := PackedByteArray()
var _queue := PackedInt32Array()
var _qhead := 0


func _init(size_x: int, size_y: int) -> void:
	nx = size_x
	ny = size_y
	lmin = Cfg.ri("terrain.level.min")
	lmax = Cfg.ri("terrain.level.max")
	nl = lmax - lmin + 1
	ring = Cfg.ri("undermining.support.ring_width")
	slope_max = Cfg.ri("soil.pile.slope_max")
	diag_slope_max = Cfg.ri("soil.pile.diagonal_slope_max")
	shoring_cost = Cfg.ri("excavation.shoring.timber_cost")
	sink_divisor = Cfg.ri("tower.sink.damage_divisor")
	band_count = Cfg.ri("structure.state.band_count")
	var n := nx * ny * nl
	mat.resize(n)
	mat.fill(SOIL)
	rubble.resize(n)
	shored.resize(n)
	known.resize(n)
	tops.resize(nx * ny)
	tops.fill(lmax)
	occ.resize(nx * ny)
	_dirty.resize(nx * ny)


# ---------------------------------------------------------------- indices

func inside(x: int, y: int) -> bool:
	return x >= 0 and y >= 0 and x < nx and y < ny


func col(x: int, y: int) -> int:
	return y * nx + x


func idx(x: int, y: int, z: int) -> int:
	return (y * nx + x) * nl + (z - lmin)


func m(x: int, y: int, z: int) -> int:
	if z > lmax:
		return OPEN
	if z < lmin:
		return STONE   # below level -7 nothing is open; it counts as solid
	return mat[idx(x, y, z)]


func is_open(x: int, y: int, z: int) -> bool:
	return m(x, y, z) == OPEN


func top(x: int, y: int) -> int:
	return tops[col(x, y)]


func _recompute_top(x: int, y: int) -> void:
	var z := lmax
	while z >= lmin and mat[idx(x, y, z)] == OPEN:
		z -= 1
	tops[col(x, y)] = z


## Sets a column from a list of materials, bottom (level -7) first. Used to build maps.
func set_column(x: int, y: int, levels: Array) -> void:
	for i in nl:
		mat[idx(x, y, lmin + i)] = levels[i] if i < levels.size() else OPEN
	_recompute_top(x, y)


func set_cube(x: int, y: int, z: int, material: int) -> void:
	mat[idx(x, y, z)] = material
	_recompute_top(x, y)


## Marks as known every cube that touches an open cube or the open sky (§18.5: geology is
## discovered by digging). The prototype has no fog: the player sees every open cell.
func init_known() -> void:
	for y in ny:
		for x in nx:
			for z in range(lmin, lmax + 1):
				known[idx(x, y, z)] = 1 if _touches_open(x, y, z) else 0


func _touches_open(x: int, y: int, z: int) -> bool:
	if is_open(x, y, z) or is_open(x, y, z + 1):
		return true
	if z > lmin and is_open(x, y, z - 1):
		return true
	for d in DIR4:
		var a: Vector2i = Vector2i(x, y) + d
		if inside(a.x, a.y) and is_open(a.x, a.y, z):
			return true
	return false


func _learn_around(x: int, y: int, z: int) -> void:
	for d in [Vector3i(0, 0, 1), Vector3i(0, 0, -1), Vector3i(1, 0, 0), Vector3i(-1, 0, 0),
			Vector3i(0, 1, 0), Vector3i(0, -1, 0)]:
		var a: Vector3i = Vector3i(x, y, z) + d
		if inside(a.x, a.y) and a.z >= lmin and a.z <= lmax:
			known[idx(a.x, a.y, a.z)] = 1


# ---------------------------------------------------------------- structures

## Adds a structure standing on `cells`. Its base is the level of the highest solid cube under
## it (§3.3: a tower levels its own foundation; the prototype map is flat under each structure).
func add_structure(kind: String, sname: String, cells: Array, height: int, hp_max: int) -> int:
	var base := lmin - 1
	for c in cells:
		base = maxi(base, top(c.x, c.y))
	var s := {"id": structures.size(), "kind": kind, "name": sname, "cells": cells,
		"height": height, "base": base, "hp": hp_max, "hp_max": hp_max, "alive": true,
		"sunk": 0, "collapsed": false}
	structures.append(s)
	for c in cells:
		occ[col(c.x, c.y)] = s.id + 1
	return s.id


## Support zone (§6.5, W-SUPPORT): the footprint and a ring `ring` cells wide around it,
## diagonals included; clipped to the map. A tower of 2 × 2 has 4 × 4 cells; a wall cell or a
## gate cell has 3 × 3. Returned in a fixed order (rows south to north, west to east).
func support_zone(s: Dictionary) -> Array:
	var lo := Vector2i(1 << 30, 1 << 30)
	var hi := Vector2i(-(1 << 30), -(1 << 30))
	for c in s.cells:
		lo = Vector2i(mini(lo.x, c.x), mini(lo.y, c.y))
		hi = Vector2i(maxi(hi.x, c.x), maxi(hi.y, c.y))
	var out: Array = []
	for y in range(lo.y - ring, hi.y + ring + 1):
		for x in range(lo.x - ring, hi.x + ring + 1):
			if inside(x, y):
				out.append(Vector2i(x, y))
	return out


## The lowest level of the roof (§6.5): the roof is the top H cubes of ground below the
## surface the structure stands on, that is levels base .. base - H + 1.
func roof_bottom(s: Dictionary) -> int:
	return s.base - s.height + 1


## Support column (§6.5, W-SUPPORT): the column supports the structure while every cube from
## the bottom of the roof down to level -7 is solid. One open cube anywhere below the roof
## breaks it. A roof that reaches level -7 leaves no cube below it: the column always supports.
func column_supports(x: int, y: int, roof_low: int) -> bool:
	for z in range(lmin, mini(roof_low, lmax + 1)):
		if mat[idx(x, y, z)] == OPEN:
			return false
	return true


## Number of columns of the support zone that still support the structure.
func supporting_columns(s: Dictionary) -> int:
	var n := 0
	var rb := roof_bottom(s)
	for c in support_zone(s):
		if column_supports(c.x, c.y, rb):
			n += 1
	return n


## Collapse by undermining (§6.5): a structure stands while at least one column of its
## support zone supports it; when the last supporting column breaks, it collapses at once.
## Structures are checked in the fixed order of their index.
func check_support() -> void:
	var again := true
	while again:
		again = false
		for s in structures:
			if s.alive and supporting_columns(s) == 0:
				_collapse(s)
				again = true


## What falls (§6.5): in each column of the support zone, the solid cubes above the open cubes
## drop into them; the column keeps all its material and its surface sinks by the number of
## open cubes it held. A tower sinks by the most that a cell of its footprint sank, keeps its
## height and loses 1/7 of its maximum hit points per level (tower.sink.damage_divisor); it is
## destroyed when its top ends below the ground around its support zone (question 2 of the
## task file: the lowest cell around). A wall cell or a gate is destroyed and leaves rubble.
func _collapse(s: Dictionary) -> void:
	var sink_of := {}
	for c in support_zone(s):
		sink_of[c] = _compact_column(c.x, c.y)
	var sink := 0
	for c in s.cells:
		sink = maxi(sink, sink_of.get(c, 0))
	var destroyed := true
	if s.kind == "tower":
		s.base -= sink
		s.sunk += sink
		s.hp -= sink * (s.hp_max / sink_divisor)
		var around := _lowest_around_zone(s)
		destroyed = s.hp <= 0 or s.base + s.height < around
	s.collapsed = true
	if destroyed:
		_destroy(s)
	events.append({"type": "collapse", "id": s.id, "name": s.name, "kind": s.kind,
		"sink": sink, "destroyed": destroyed})
	# Other structures that stand on a compacted column sink with their ground and keep
	# their hit points (§5.4; question 3 of the task file).
	for o in structures:
		if o.alive and o.id != s.id:
			var nb := lmin - 1
			var touched := false
			for c in o.cells:
				if sink_of.has(c):
					touched = true
				nb = maxi(nb, top(c.x, c.y))
			if touched and nb < o.base:
				o.sunk += o.base - nb
				o.base = nb


func _compact_column(x: int, y: int) -> int:
	var t := top(x, y)
	var solids: Array = []
	var flags: Array = []
	var opened := 0
	for z in range(lmin, t + 1):
		var i := idx(x, y, z)
		if mat[i] == OPEN:
			opened += 1
		else:
			solids.append(mat[i])
			flags.append(rubble[i])
	if opened == 0:
		return 0
	dropped_columns.append(Vector2i(x, y))
	for k in range(0, t - lmin + 1):
		var i := idx(x, y, lmin + k)
		if k < solids.size():
			mat[i] = solids[k]
			rubble[i] = flags[k]
		else:
			mat[i] = OPEN
			rubble[i] = 0
		shored[i] = 0
	_recompute_top(x, y)
	for z in range(lmin, lmax + 1):
		if _touches_open(x, y, z):
			known[idx(x, y, z)] = 1
	_mark_dirty_around(x, y)
	return opened


func _lowest_around_zone(s: Dictionary) -> int:
	var zone := support_zone(s)
	var inzone := {}
	for c in zone:
		inzone[c] = true
	var low := lmax + 1
	for c in zone:
		for d in DIR8:
			var a: Vector2i = c + d
			if inside(a.x, a.y) and not inzone.has(a):
				low = mini(low, top(a.x, a.y))
	return low


## A destroyed structure leaves rubble on the surface cube of each cell it stood on (§6.3).
func _destroy(s: Dictionary) -> void:
	s.alive = false
	for c in s.cells:
		occ[col(c.x, c.y)] = 0
		var t := top(c.x, c.y)
		if t >= lmin:
			rubble[idx(c.x, c.y, t)] = 1
		_mark_dirty_around(c.x, c.y)


## Structural state (§6.5): shown only, from hit points in band_count equal bands:
## Stable above 2/3, Compromised from 1/3 to 2/3, Critical below 1/3; Destroyed at the end.
## Lost support never changes it.
func structural_state(s: Dictionary) -> String:
	if not s.alive:
		return "Destroyed"
	# hp * bands compared with hp_max * k, in integers.
	if s.hp * band_count > s.hp_max * (band_count - 1):
		return "Stable"
	if s.hp * band_count >= s.hp_max:
		return "Compromised"
	return "Critical"


# ---------------------------------------------------------------- digging

## The structure that occupies cube (x, y, z) above ground, or -1.
func structure_at_cube(x: int, y: int, z: int) -> int:
	var o := occ[col(x, y)]
	if o == 0:
		return -1
	var s: Dictionary = structures[o - 1]
	if z > s.base and z <= s.base + s.height:
		return s.id
	return -1


## A cube a dig order may remove (§6.2): soil (rubble of soil included) is dug; stone, metal
## ore and time crystal only with mining turned on. The ground a structure stands on is not dug
## from beside it (prototype rule, see the task file).
func diggable(x: int, y: int, z: int, mining: bool) -> bool:
	if not inside(x, y) or z < lmin or z > lmax:
		return false
	var mt := mat[idx(x, y, z)]
	if mt == OPEN:
		return false
	var o := occ[col(x, y)]
	if o != 0 and z >= structures[o - 1].base:
		return false
	return mt == SOIL or mining


## Shoring (§6.2, X-DIG): removing a cube that has ground above it costs
## excavation.shoring.timber_cost timber; a cube with open sky above it costs none.
func shoring_needed(x: int, y: int, z: int) -> bool:
	return top(x, y) > z


## Removes one cube. Returns the timber it cost. Then applies the pile rule around it and
## checks every structure's support (§6.5).
func remove_cube(x: int, y: int, z: int) -> int:
	var i := idx(x, y, z)
	if mat[i] == OPEN:
		return 0
	var cost := 0
	if shoring_needed(x, y, z):
		cost = shoring_cost
		shored[i] = 1
	mat[i] = OPEN
	rubble[i] = 0
	known[i] = 1
	_recompute_top(x, y)
	_learn_around(x, y, z)
	timber_used += cost
	cubes_removed += 1
	_mark_dirty_around(x, y)
	check_support()
	return cost


## Puts one cube of soil on top of a column (a worker drops its load on a pile site, §6.3).
## Returns false if the column is full.
func add_soil_on_top(x: int, y: int) -> bool:
	var t := top(x, y)
	if t >= lmax:
		return false
	var i := idx(x, y, t + 1)
	mat[i] = SOIL
	known[i] = 1
	shored[i] = 0
	tops[col(x, y)] = t + 1
	_mark_dirty_around(x, y)
	return true


# ---------------------------------------------------------------- pile rule

func _mark_dirty_around(x: int, y: int) -> void:
	_mark_dirty(x, y)
	for d in DIR8:
		_mark_dirty(x + d.x, y + d.y)


func _mark_dirty(x: int, y: int) -> void:
	if not inside(x, y):
		return
	var c := col(x, y)
	if _dirty[c] == 0:
		_dirty[c] = 1
		_queue.append(c)


## One update of terrain settling (§6.3, §19.4, W-SOIL): every soil surface obeys the pile
## rule. Soil stands at most slope_max levels above a grid neighbour and diagonal_slope_max
## above a diagonal neighbour; soil above that slides one cube at a time to the lowest such
## neighbour. At most `limit` slides are processed, in a fixed order. Stone, ore and crystal
## never slide, and a column under a structure neither gives nor takes soil (prototype rule).
## Returns the number of slides.
func settle(limit: int) -> int:
	var slides := 0
	while slides < limit and _qhead < _queue.size():
		var c := _queue[_qhead]
		_qhead += 1
		_dirty[c] = 0
		var x := c % nx
		var y := c / nx
		if _slide_from(x, y):
			slides += 1
	if _qhead >= _queue.size():
		_queue = PackedInt32Array()
		_qhead = 0
	return slides


func settling_pending() -> bool:
	return _qhead < _queue.size()


func _slide_from(x: int, y: int) -> bool:
	if occ[col(x, y)] != 0:
		return false
	var t := top(x, y)
	if t < lmin or mat[idx(x, y, t)] != SOIL:
		return false
	var best := -1
	var best_top := 0
	for k in 8:
		var d: Vector2i = DIR8[k]
		var a := Vector2i(x + d.x, y + d.y)
		if not inside(a.x, a.y) or occ[col(a.x, a.y)] != 0:
			continue
		var limit := slope_max if k < 4 else diag_slope_max
		var at := top(a.x, a.y)
		if t - at > limit and at + 1 <= lmax and (best < 0 or at < best_top):
			best = k
			best_top = at
	if best < 0:
		return false
	var dd: Vector2i = DIR8[best]
	var i := idx(x, y, t)
	mat[i] = OPEN
	rubble[i] = 0
	_recompute_top(x, y)
	add_soil_on_top(x + dd.x, y + dd.y)
	_mark_dirty_around(x, y)
	check_support()
	return true


## The pile that `cubes` cubes of soil make on cell `site` by the pile rule, computed on a copy
## of the surface heights (for the ghost of a drawing tool, §18.9). Returns a Dictionary from
## cell to the number of cubes added there.
func pile_shape(site: Vector2i, cubes: int) -> Dictionary:
	var h := {}
	var added := {}
	var get_h := func(c: Vector2i) -> int:
		return h[c] if h.has(c) else top(c.x, c.y)
	for n in cubes:
		var c := site
		# Drop the cube on the site and let it slide down until every slope meets the limit.
		var guard := 0
		while guard < 64:
			guard += 1
			var t: int = get_h.call(c) + 1
			var moved := false
			var best := Vector2i(-1, -1)
			var best_h := 0
			for k in 8:
				var d: Vector2i = DIR8[k]
				var a := c + d
				if not inside(a.x, a.y) or occ[col(a.x, a.y)] != 0:
					continue
				var limit := slope_max if k < 4 else diag_slope_max
				var ah: int = get_h.call(a)
				if t - ah > limit and (best.x < 0 or ah < best_h):
					best = a
					best_h = ah
			if best.x >= 0:
				c = best
				moved = true
			if not moved:
				break
		var nh: int = get_h.call(c) + 1
		if nh > lmax:
			break
		h[c] = nh
		added[c] = added.get(c, 0) + 1
	return added
