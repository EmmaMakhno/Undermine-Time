## Scripted excavation at a steady rate: each excavator digs a tunnel one cell wide along
## its route, one cube per step (§6.1, §6.2). Where the route changes level, the step cell is
## dug two levels high so the tunnel stays joined. When a route ends, the excavator picks a
## new route from its own random sequence, so excavation never stops.
##
## Routes of the prototype:
## - A (yours): from your base down to level -3 and under the enemy base (RT-05: follow a
##   tunnel under a base in the level view).
## - B (yours): a loop under your own base at level -4, then to the pond, which floods the tunnels.
## - E (enemy): from the enemy base at level -2 under your base. Black until you see it (§10.6).
class_name Excavators
extends RefCounted

const PLAYER := 0
const ENEMY := 1

var world: World
var list: Array[Dictionary] = []
var step_time := 0.25
var paused := false


func _init(w: World) -> void:
	world = w
	step_time = 1.0 / float(Cfg.p("excavation", "cubes_per_second"))
	var pb := w.player_base
	var eb := w.enemy_base
	var pc: Vector2i = Cfg.p("map", "pond_centre")
	# Waypoints are (x, level, z) with the level from -7 to +7.
	_add("A", PLAYER, [Vector3i(pb.x + 22, 0, pb.y + 10), Vector3i(pb.x + 26, -3, pb.y + 10),
		Vector3i(pb.x + 90, -3, pb.y + 60), Vector3i(eb.x, -3, eb.y),
		Vector3i(eb.x + 40, -3, eb.y + 12), Vector3i(eb.x + 50, -4, eb.y + 60)], 1)
	_add("B", PLAYER, [Vector3i(pb.x - 18, 0, pb.y + 14), Vector3i(pb.x - 18, -4, pb.y + 10),
		Vector3i(pb.x - 18, -4, pb.y - 14), Vector3i(pb.x + 14, -4, pb.y - 14),
		Vector3i(pb.x + 14, -4, pb.y + 14), Vector3i(pb.x - 10, -4, pb.y + 14),
		Vector3i(pb.x - 10, -4, pb.y + 30), Vector3i(pc.x - 2, -4, pc.y - 18),
		Vector3i(pc.x - 2, -4, pc.y - 4)], 2)
	_add("E", ENEMY, [Vector3i(eb.x - 20, 0, eb.y - 16), Vector3i(eb.x - 24, -2, eb.y - 18),
		Vector3i(pb.x + 30, -2, pb.y + 4), Vector3i(pb.x - 40, -2, pb.y - 6)], 3)


func _add(name: String, owner: int, waypoints: Array, rng_seed: int) -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = world.seed * 31 + rng_seed
	var cells: Array[Vector3i] = []
	for k in range(1, waypoints.size()):
		_expand(waypoints[k - 1], waypoints[k], cells)
	var first: Vector3i = waypoints[0]
	var start := Vector3i(first.x, world.li(first.y), first.z)
	var node := MeshInstance3D.new()
	var e := {"name": name, "owner": owner, "cells": cells, "cell": start, "prev": start,
		"rng": rng, "acc": 0.0, "node": node}
	list.append(e)
	_dig_cell(e, start, start)


## Appends the cells from a to b (exclusive of a) in steps along x or z; the level changes
## evenly along the way, at most one level per cell. Cells are (x, level index, z).
func _expand(a: Vector3i, b: Vector3i, out: Array[Vector3i]) -> void:
	var x := a.x
	var z := a.z
	var total := absi(b.x - a.x) + absi(b.z - a.z)
	if total == 0:
		return
	var k := 0
	while x != b.x or z != b.z:
		var ex := absi(b.x - x) * absi(b.z - a.z)
		var ez := absi(b.z - z) * absi(b.x - a.x)
		if z == b.z or (x != b.x and ex >= ez):
			x += signi(b.x - x)
		else:
			z += signi(b.z - z)
		k += 1
		var level := int(round(lerpf(a.y, b.y, float(k) / total)))
		out.append(Vector3i(x, world.li(level), z))


func _new_route(e: Dictionary) -> void:
	var rng: RandomNumberGenerator = e["rng"]
	var c: Vector3i = e["cell"]
	var from := Vector3i(c.x, c.y + world.lmin, c.z)
	var to := Vector3i(clampi(c.x + rng.randi_range(-60, 60), 20, world.n - 20),
		rng.randi_range(-6, -1), clampi(c.z + rng.randi_range(-60, 60), 20, world.n - 20))
	var cells: Array[Vector3i] = e["cells"]
	_expand(from, to, cells)


## Runs one step of an excavator: moves into the next cell and digs it.
func step(e: Dictionary) -> void:
	var cells: Array[Vector3i] = e["cells"]
	if cells.is_empty():
		_new_route(e)
		if cells.is_empty():
			return
	var nxt: Vector3i = cells.pop_front()
	var cur: Vector3i = e["cell"]
	e["prev"] = cur
	e["cell"] = nxt
	_dig_cell(e, cur, nxt)


func _dig_cell(_e: Dictionary, cur: Vector3i, nxt: Vector3i) -> void:
	world.excavate(nxt.x, nxt.z, nxt.y)
	if nxt.y < cur.y:
		world.excavate(nxt.x, nxt.z, cur.y)
	elif nxt.y > cur.y:
		world.excavate(cur.x, cur.z, nxt.y)


## Runs the excavators without drawing, for the state before the first frame.
## Sight (§10.6) is updated after every step, as it would be while the excavators dig.
func pre_run(steps: int, sight_radius: int) -> void:
	for _s in steps:
		for e in list:
			step(e)
		world.update_sight(player_observers(), sight_radius)


## Advances by delta seconds at the steady rate; returns the count of steps made.
func process(delta: float) -> int:
	var made := 0
	for e in list:
		if not paused:
			e["acc"] += delta
			while e["acc"] >= step_time:
				e["acc"] -= step_time
				step(e)
				made += 1
		var node: MeshInstance3D = e["node"]
		var t := clampf(e["acc"] / step_time, 0.0, 1.0)
		node.position = cell_pos(e["prev"]).lerp(cell_pos(e["cell"]), t)
	return made


## Centre of the floor of an open cube (x, level index, z).
func cell_pos(c: Vector3i) -> Vector3:
	return Vector3(c.x + 0.5, (c.y + world.lmin) * world.h, c.z + 0.5)


## Cubes of your excavators, for sight (§10.6).
func player_observers() -> Array:
	var out := []
	for e in list:
		if e["owner"] == PLAYER:
			out.append(e["cell"])
	return out
