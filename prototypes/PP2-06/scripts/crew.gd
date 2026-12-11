## The player's workers and their dig orders (GDD §6.2, §6.3, §9.4 in short form).
## A worker takes the nearest cube of an order it can reach, walks there at unit.move.speed,
## digs or mines it, carries it (one cube per trip, worker.carry.cubes_max) to the order's pile
## site or, for a mined cube, to the camp, and starts again. Integer arithmetic only.
class_name Crew
extends RefCounted

const IDLE := 0
const WALK_DIG := 1
const DIG := 2
const SEEK_DROP := 3
const WALK_DROP := 4
const STATE_NAMES := ["idle", "walking to dig", "digging", "looking for the pile", "carrying"]

var w: World
var workers: Array = []
var orders: Array = []
var orders_by_id := {}
var member := PackedInt32Array()   # 1 + id of the order a cube belongs to; 0 if none
var reserved := PackedByteArray()  # 1: a worker is on its way to dig the cube
var timber := 0
var mined := {World.STONE: 0, World.ORE: 0, World.CRYSTAL: 0}
var soil_piled := 0
var tick := 0
var last_pile := Vector2i(-1, -1)
var camp := Vector2i.ZERO
var no_timber := false

var _next_order_id := 1
var _ticks_per_cell := 10
var _ticks_per_diag := 14
var _cube_ticks := {}
var _searches_per_tick := 3
var _nz := 0
var _step_max := 1
var _pile_radius_max := 12
var _pile_gap := 1
var _pile_underground := 1


func _init(world: World) -> void:
	w = world
	var n := w.nx * w.ny * w.nl
	member.resize(n)
	reserved.resize(n)
	_nz = w.nl + 1
	var rate := Cfg.ri("sim.tick.rate")
	var speed := Cfg.ri("unit.move.speed")
	_ticks_per_cell = rate / speed
	_ticks_per_diag = _ticks_per_cell * int(Cfg.p("proto", "diagonal_step_per_mille")) / 1000
	_step_max = Cfg.ri("unit.move.step_levels_max")
	_cube_ticks = {
		World.SOIL: int(Cfg.p("proto", "soil_cube_time_ticks")),
		World.STONE: int(Cfg.p("proto", "stone_cube_time_ticks")),
		World.ORE: int(Cfg.p("proto", "ore_cube_time_ticks")),
		World.CRYSTAL: int(Cfg.p("proto", "crystal_cube_time_ticks")),
	}
	_searches_per_tick = int(Cfg.p("proto", "searches_per_tick"))
	_pile_radius_max = int(Cfg.p("pile", "search_radius_max"))
	_pile_gap = int(Cfg.p("pile", "gap_cells"))
	_pile_underground = int(Cfg.p("pile", "underground_levels"))
	timber = int(Cfg.p("proto", "timber_start"))
	camp = Cfg.p("map", "camp")
	var count := int(Cfg.p("proto", "worker_count"))
	for i in count:
		var cx: int = camp.x - 2 + (i % 5)
		var cy: int = camp.y - 1 + (i / 5) * 2
		var start := Vector3i(cx, cy, w.top(cx, cy) + 1)
		workers.append({"id": i, "pos": start, "state": IDLE, "path": [], "step_left": 0,
			"step_total": 0, "target": Vector3i.ZERO, "order": 0, "carry": World.OPEN,
			"dig_left": 0, "dig_total": 0, "pile": Vector2i(-1, -1), "wait": 0})


# ---------------------------------------------------------------- nodes

## A worker stands in an open cube whose floor is solid, outside every structure.
func walkable(x: int, y: int, z: int) -> bool:
	if not w.inside(x, y) or z < w.lmin or z > w.lmax + 1:
		return false
	if not w.is_open(x, y, z) or w.is_open(x, y, z - 1):
		return false
	return w.structure_at_cube(x, y, z) < 0 and w.structure_at_cube(x, y, z - 1) < 0


func _node(x: int, y: int, z: int) -> int:
	return (y * w.nx + x) * _nz + (z - w.lmin)


func _unnode(n: int) -> Vector3i:
	var z := n % _nz + w.lmin
	var c := n / _nz
	return Vector3i(c % w.nx, c / w.nx, z)


## Shortest walk (Dial's algorithm on step times in ticks) from `start` to the first node that
## `goal` accepts. Returns the path without the start, or null when no node is accepted.
func _search(start: Vector3i, goal: Callable) -> Variant:
	var total := w.nx * w.ny * _nz
	var dist := PackedInt32Array()
	dist.resize(total)
	dist.fill(1 << 30)
	var prev := PackedInt32Array()
	prev.resize(total)
	prev.fill(-1)
	var nb := _ticks_per_diag + 1
	var buckets: Array = []
	for i in nb:
		buckets.append([])
	var s := _node(start.x, start.y, start.z)
	dist[s] = 0
	buckets[0].append(s)
	var pending := 1
	var d := 0
	while pending > 0:
		var b: Array = buckets[d % nb]
		buckets[d % nb] = []
		for u in b:
			pending -= 1
			if dist[u] != d:
				continue
			var p := _unnode(u)
			if goal.call(p):
				var path: Array = []
				var v: int = u
				while v != s:
					path.push_front(_unnode(v))
					v = prev[v]
				return path
			for k in 8:
				var dd: Vector2i = World.DIR8[k]
				var ax := p.x + dd.x
				var ay := p.y + dd.y
				if not w.inside(ax, ay):
					continue
				var cost := _ticks_per_cell if k < 4 else _ticks_per_diag
				for dz in range(-_step_max, _step_max + 1):
					var az := p.z + dz
					if k >= 4 and dz != 0:
						continue
					if not walkable(ax, ay, az):
						continue
					if k >= 4 and (not w.is_open(ax, p.y, p.z) or not w.is_open(p.x, ay, p.z)
							or w.structure_at_cube(ax, p.y, p.z) >= 0
							or w.structure_at_cube(p.x, ay, p.z) >= 0):
						continue
					var v2 := _node(ax, ay, az)
					var nd := d + cost
					if nd < dist[v2]:
						dist[v2] = nd
						prev[v2] = u
						buckets[nd % nb].append(v2)
						pending += 1
		d += 1
	return null


# ---------------------------------------------------------------- orders

## Adds a dig order. Without `append` it replaces every order (§18.9: Shift adds the shape to
## the end of the worker queue instead of replacing it).
func add_order(kind: String, cubes: Array, pile: Vector2i, mining: bool, append: bool) -> int:
	if not append:
		clear_orders()
	var id := _next_order_id
	_next_order_id += 1
	var list: Array = []
	for c in cubes:
		if w.diggable(c.x, c.y, c.z, mining) and member[w.idx(c.x, c.y, c.z)] == 0:
			list.append(c)
			member[w.idx(c.x, c.y, c.z)] = id
	if pile.x < 0:
		pile = default_pile_site(list)
	last_pile = pile
	var o := {"id": id, "kind": kind, "cubes": list, "pile": pile, "mining": mining}
	orders.append(o)
	orders_by_id[id] = o
	return id


func clear_orders() -> void:
	for o in orders:
		for c in o.cubes:
			var i := w.idx(c.x, c.y, c.z)
			member[i] = 0
			reserved[i] = 0
	orders.clear()
	orders_by_id.clear()
	for wk in workers:
		if wk.state == WALK_DIG or wk.state == DIG:
			wk.state = IDLE
			wk.path = []


## The default pile site (§6.3; question 6 of the task file, option 1): "the nearest place
## where the pile, at its full size for the job, can never cover one of the player's own
## buildings". The player has no building in the prototype. The prototype takes:
## - nearest to the first cell of the order; for an order whose first cube lies more than
##   pile.underground_levels levels below the surface of its column (an order reached through
##   an earlier tunnel), the site of the previous order, which stands for the mouth the soil
##   leaves through;
## - the full-size pile: the pile of the order's soil cubes by the pile rule (World.pile_shape),
##   with its reach in cells and its height;
## - a site whose full-size pile stays below level terrain.level.max and keeps pile.gap_cells
##   free cells between itself and every structure (the enemy's too) and every cell of the order;
## - searched in square rings up to pile.search_radius_max cells out; with none found, the camp.
func default_pile_site(cubes: Array) -> Vector2i:
	if cubes.is_empty():
		return last_pile if last_pile.x >= 0 else camp
	var start: Vector3i = cubes[0]
	var cols := {}
	var soil := 0
	for c in cubes:
		cols[Vector2i(c.x, c.y)] = true
		if w.m(c.x, c.y, c.z) == World.SOIL:
			soil += 1
	if start.z < w.top(start.x, start.y) - _pile_underground and last_pile.x >= 0:
		return last_pile
	var shape := w.pile_shape(Vector2i(start.x, start.y), soil)
	var reach := 0
	var high := 0
	for c in shape:
		reach = maxi(reach, maxi(absi(c.x - start.x), absi(c.y - start.y)))
		high = maxi(high, shape[c])
	for r in range(1, _pile_radius_max + 1):
		for dy in range(-r, r + 1):
			for dx in range(-r, r + 1):
				if maxi(absi(dx), absi(dy)) != r:
					continue
				var c := Vector2i(start.x + dx, start.y + dy)
				if _pile_ok(c, cols, reach + _pile_gap, high):
					return c
	return camp


func _pile_ok(c: Vector2i, cols: Dictionary, clear: int, high: int) -> bool:
	if not w.inside(c.x, c.y) or w.top(c.x, c.y) + high > w.lmax:
		return false
	for dy in range(-clear, clear + 1):
		for dx in range(-clear, clear + 1):
			var a := Vector2i(c.x + dx, c.y + dy)
			if not w.inside(a.x, a.y):
				continue
			if w.occ[w.col(a.x, a.y)] != 0 or cols.has(a):
				return false
	return true


func _target_order(x: int, y: int, z: int) -> int:
	if not w.inside(x, y) or z < w.lmin or z > w.lmax:
		return 0
	var i := w.idx(x, y, z)
	var id := member[i]
	if id == 0 or reserved[i] != 0:
		return 0
	var o: Dictionary = orders_by_id.get(id, {})
	if o.is_empty() or not w.diggable(x, y, z, o.mining):
		return 0
	if _order_cube_above(x, y, z, id, o.mining):
		return 0
	return id


## Top-down digging (question 5 of the task file): a worker takes a cube of an order only when
## no cube of the same order that is still to be removed lies above it in the same column. So a
## cube pays shoring timber (§6.2) only for ground that the order does not remove, which is the
## timber the ghost shows (§18.9).
func _order_cube_above(x: int, y: int, z: int, id: int, mining: bool) -> bool:
	for zz in range(z + 1, w.lmax + 1):
		if member[w.idx(x, y, zz)] == id and w.diggable(x, y, zz, mining):
			return true
	return false


## Cubes a worker standing at `p` can dig: the floor and the ceiling of its cube, and the cubes
## of the 4 neighbouring columns from one level below its feet to one level above.
func _adjacent_cubes(p: Vector3i) -> Array:
	var out: Array = [Vector3i(p.x, p.y, p.z - 1), Vector3i(p.x, p.y, p.z + 1)]
	for d in World.DIR4:
		for dz in [-1, 0, 1]:
			out.append(Vector3i(p.x + d.x, p.y + d.y, p.z + dz))
	return out


func _find_job(wk: Dictionary) -> bool:
	var found := [Vector3i.ZERO, 0]
	var goal := func(p: Vector3i) -> bool:
		for c in _adjacent_cubes(p):
			var id := _target_order(c.x, c.y, c.z)
			if id != 0:
				found[0] = c
				found[1] = id
				return true
		return false
	var path = _search(wk.pos, goal)
	if path == null:
		return false
	wk.path = path
	wk.target = found[0]
	wk.order = found[1]
	reserved[w.idx(found[0].x, found[0].y, found[0].z)] = 1
	wk.state = WALK_DIG
	wk.step_left = 0
	return true


func _find_drop(wk: Dictionary) -> bool:
	var site: Vector2i = wk.pile if wk.carry == World.SOIL else camp
	var goal := func(p: Vector3i) -> bool:
		return absi(p.x - site.x) <= 1 and absi(p.y - site.y) <= 1 and p.z == w.top(p.x, p.y) + 1
	var path = _search(wk.pos, goal)
	if path == null:
		return false
	wk.path = path
	wk.state = WALK_DROP
	wk.step_left = 0
	return true


# ---------------------------------------------------------------- tick

## One simulation tick for every worker, in the fixed order of their numbers.
func step() -> void:
	tick += 1
	var budget := _searches_per_tick
	no_timber = false
	for wk in workers:
		match wk.state:
			IDLE:
				if wk.wait > 0:
					wk.wait -= 1
				elif budget > 0 and not orders.is_empty():
					budget -= 1
					if not _find_job(wk):
						wk.wait = 40
			WALK_DIG, WALK_DROP:
				_walk(wk)
			DIG:
				_dig(wk)
			SEEK_DROP:
				if wk.wait > 0:
					wk.wait -= 1
				elif budget > 0:
					budget -= 1
					if not _find_drop(wk):
						wk.wait = 40
	_retire_orders()


func _walk(wk: Dictionary) -> void:
	if wk.path.is_empty():
		_arrive(wk)
		return
	var nxt: Vector3i = wk.path[0]
	if wk.step_left == 0:
		if not walkable(nxt.x, nxt.y, nxt.z):
			_replan(wk)
			return
		var diag: bool = nxt.x != wk.pos.x and nxt.y != wk.pos.y
		wk.step_total = _ticks_per_diag if diag else _ticks_per_cell
		wk.step_left = wk.step_total
	wk.step_left -= 1
	if wk.step_left == 0:
		wk.pos = nxt
		wk.path.pop_front()
		if wk.path.is_empty():
			_arrive(wk)


func _replan(wk: Dictionary) -> void:
	wk.path = []
	wk.step_left = 0
	if wk.state == WALK_DIG:
		reserved[w.idx(wk.target.x, wk.target.y, wk.target.z)] = 0
		wk.state = IDLE
	else:
		wk.state = SEEK_DROP


func _arrive(wk: Dictionary) -> void:
	if wk.state == WALK_DIG:
		var t: Vector3i = wk.target
		var o: Dictionary = orders_by_id.get(wk.order, {})
		if o.is_empty() or not w.diggable(t.x, t.y, t.z, o.mining):
			reserved[w.idx(t.x, t.y, t.z)] = 0
			wk.state = IDLE
			return
		wk.dig_total = _cube_ticks[w.m(t.x, t.y, t.z)]
		wk.dig_left = wk.dig_total
		wk.pile = o.pile
		wk.state = DIG
	elif wk.state == WALK_DROP:
		if wk.carry == World.SOIL:
			var site: Vector2i = wk.pile
			var done := w.add_soil_on_top(site.x, site.y)
			var k := 0
			while not done and k < 8:
				var d: Vector2i = World.DIR8[k]
				if w.inside(site.x + d.x, site.y + d.y) and w.occ[w.col(site.x + d.x, site.y + d.y)] == 0:
					done = w.add_soil_on_top(site.x + d.x, site.y + d.y)
				k += 1
			soil_piled += 1
		else:
			mined[wk.carry] += 1
		wk.carry = World.OPEN
		wk.state = IDLE


func _dig(wk: Dictionary) -> void:
	var t: Vector3i = wk.target
	var o: Dictionary = orders_by_id.get(wk.order, {})
	if o.is_empty() or not w.diggable(t.x, t.y, t.z, o.mining):
		reserved[w.idx(t.x, t.y, t.z)] = 0
		wk.state = IDLE
		return
	if wk.dig_left > 1:
		wk.dig_left -= 1
		return
	# Shoring (§6.2): the cube is removed only when the timber for it is there.
	if w.shoring_needed(t.x, t.y, t.z) and timber < w.shoring_cost:
		no_timber = true
		return
	var material := w.m(t.x, t.y, t.z)
	timber -= w.remove_cube(t.x, t.y, t.z)
	# The cube stays a cell of the order: soil that slides into it by the pile rule (§6.3) is
	# dug again, as §18.9 says that workers dig every soil cell in the volume.
	reserved[w.idx(t.x, t.y, t.z)] = 0
	wk.carry = material
	wk.dig_left = 0
	wk.state = SEEK_DROP
	relocate_all()


func _retire_orders() -> void:
	var keep: Array = []
	for o in orders:
		var left := 0
		for c in o.cubes:
			if member[w.idx(c.x, c.y, c.z)] == o.id and w.diggable(c.x, c.y, c.z, o.mining):
				left += 1
		if left > 0:
			keep.append(o)
		else:
			for c in o.cubes:
				var i := w.idx(c.x, c.y, c.z)
				if member[i] == o.id:
					member[i] = 0
					reserved[i] = 0
			orders_by_id.erase(o.id)
	orders = keep


## Moves every worker whose cube is no longer a place to stand: down into an open space under
## it, or up out of ground that a collapse filled.
func relocate_all() -> void:
	_forget_dropped()
	for wk in workers:
		var p: Vector3i = wk.pos
		if walkable(p.x, p.y, p.z):
			continue
		var z := p.z
		if w.is_open(p.x, p.y, z):
			while z > w.lmin and not walkable(p.x, p.y, z):
				z -= 1
		if not walkable(p.x, p.y, z):
			z = p.z
			while z <= w.lmax + 1 and not walkable(p.x, p.y, z):
				z += 1
		if z > w.lmax + 1:
			z = w.top(p.x, p.y) + 1
		wk.pos = Vector3i(p.x, p.y, z)
		wk.path = []
		wk.step_left = 0
		if wk.state == WALK_DIG:
			reserved[w.idx(wk.target.x, wk.target.y, wk.target.z)] = 0
			wk.state = IDLE
		elif wk.state == WALK_DROP:
			wk.state = SEEK_DROP


## A collapse (§6.5) drops the ground of whole columns, so the cells of an order in those
## columns no longer hold the cubes the player drew. The prototype takes them out of the orders,
## and a worker on its way to such a cube looks for another one.
func _forget_dropped() -> void:
	if w.dropped_columns.is_empty():
		return
	var cols := {}
	for c in w.dropped_columns:
		cols[c] = true
		for z in range(w.lmin, w.lmax + 1):
			var i := w.idx(c.x, c.y, z)
			member[i] = 0
			reserved[i] = 0
	w.dropped_columns.clear()
	for wk in workers:
		if (wk.state == WALK_DIG or wk.state == DIG) and cols.has(Vector2i(wk.target.x, wk.target.y)):
			wk.state = IDLE
			wk.path = []
			wk.step_left = 0


func busy_count() -> int:
	var n := 0
	for wk in workers:
		if wk.state != IDLE:
			n += 1
	return n


func cubes_left() -> int:
	var n := 0
	for o in orders:
		for c in o.cubes:
			if member[w.idx(c.x, c.y, c.z)] == o.id and w.diggable(c.x, c.y, c.z, o.mining):
				n += 1
	return n
