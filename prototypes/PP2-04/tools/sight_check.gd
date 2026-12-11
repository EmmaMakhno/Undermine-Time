## Check of the underground sight of the prototype (§10.6, question PP2-04-Q3; review round 2,
## differences 1 and 2). Run from the repository root:
##   flock /home/user/measure.lock godot --headless --path prototypes/PP2-04 --script res://tools/sight_check.gd
## 1. Search against a test of every cube: on random grids, World.compute_sight must hold
##    exactly the cubes that a test of every open cube within the radius by World.line_open
##    gives (each with the solid cubes beside it). Prints the cubes missed and the cubes extra.
## 2. Case of review round 2: open cubes (2, 1, 11), (1, 1, 11), (1, 0, 12), observer at
##    (2, 1, 11); the line to (1, 0, 12) passes and the search must hold that cube.
## 3. Share of lines whose result changed with the corner rule of review round 2: the rule
##    before (at a corner, 3 cubes tested: those beside the cube the line leaves) against
##    World.line_open (6 cubes), for every line from cube (6, 7, 6) to each other open cube.
## Exit code 0 if checks 1 and 2 pass.
extends SceneTree

const WorldScript := preload("res://scripts/world.gd")


func _grid(rng: RandomNumberGenerator, size: int, lv: int, solid: float) -> World:
	var w: World = WorldScript.new()
	w.n = size
	w.nn = size * size
	w.levels = lv
	w.masks = PackedInt32Array()
	w.masks.resize(w.nn)
	for i in w.nn:
		var bits := 1
		for c in lv:
			if rng.randf() < solid:
				bits |= 1 << (c + 1)
		w.masks[i] = bits
	return w


func _open(w: World, x: int, z: int, c: int) -> bool:
	return ((w.masks[z * w.n + x] >> (c + 1)) & 1) == 0


func _brute(w: World, o: Vector3i, r0: int) -> Dictionary:
	var now := {}
	w._see(w.masks, o, now)
	for c in w.levels:
		for z in w.n:
			for x in w.n:
				var t := Vector3i(x, c, z)
				if t == o or not _open(w, x, z, c):
					continue
				var r := r0 + maxi(0, o.y - c)
				var dx := x - o.x
				var dz := z - o.z
				if dx * dx + dz * dz <= r * r and w.line_open(w.masks, o, t):
					w._see(w.masks, t, now)
	return now


## The corner rule before review round 2: at a corner only the 3 cubes beside the cube the
## line leaves are tested. Otherwise the same as World.line_open.
func _line_open_before(w: World, a: Vector3i, b: Vector3i) -> bool:
	var m := w.masks
	var ax := absi(b.x - a.x)
	var ay := absi(b.y - a.y)
	var az := absi(b.z - a.z)
	var sx := signi(b.x - a.x)
	var sy := signi(b.y - a.y)
	var sz := signi(b.z - a.z)
	var kx := 1
	var ky := 1
	var kz := 1
	var p := a
	while p != b:
		var tx := INF if kx > ax else (2.0 * kx - 1.0) / (2.0 * ax)
		var ty := INF if ky > ay else (2.0 * ky - 1.0) / (2.0 * ay)
		var tz := INF if kz > az else (2.0 * kz - 1.0) / (2.0 * az)
		var tm := minf(tx, minf(ty, tz))
		var mx := tx == tm
		var my := ty == tm
		var mz := tz == tm
		if int(mx) + int(my) + int(mz) > 1:
			var side_open := (mx and not w._solid_in(m, p.x + sx, p.z, p.y)) \
				or (my and not w._solid_in(m, p.x, p.z, p.y + sy)) \
				or (mz and not w._solid_in(m, p.x, p.z + sz, p.y))
			if not side_open:
				return false
		if mx:
			p.x += sx
			kx += 1
		if my:
			p.y += sy
			ky += 1
		if mz:
			p.z += sz
			kz += 1
		if p != b and w._solid_in(m, p.x, p.z, p.y):
			return false
	return true


func _init() -> void:
	var ok := true
	var r0 := 5
	var rng := RandomNumberGenerator.new()
	rng.seed = 20261211

	# Check 1.
	var grids := 120
	var found := 0
	var missed := 0
	var extra := 0
	var observers_n := 0
	for g in grids:
		var w := _grid(rng, 24, 15, 0.15 + 0.35 * float(g) / float(grids - 1))
		for k in 4:
			var o := Vector3i(rng.randi_range(0, 23), rng.randi_range(0, 14), rng.randi_range(0, 23))
			w.masks[o.z * w.n + o.x] &= ~(1 << (o.y + 1))
			observers_n += 1
			var want := _brute(w, o, r0)
			var got := w.compute_sight(w.masks, [o], r0)
			found += want.size()
			for key in want:
				if not got.has(key):
					missed += 1
			for key in got:
				if not want.has(key):
					extra += 1
	print("Check 1: %d grids of 24 x 24 cells and 15 levels, 15%% to 50%% solid, %d observers: %d cubes in sight by the test of every cube; search missed %d, search extra %d" % [
		grids, observers_n, found, missed, extra])
	if missed != 0 or extra != 0:
		ok = false

	# Check 2.
	var w2 := _grid(rng, 16, 15, 1.0)
	for c in [Vector3i(2, 1, 11), Vector3i(1, 1, 11), Vector3i(1, 0, 12)]:
		w2.masks[c.z * w2.n + c.x] &= ~(1 << (c.y + 1))
	var o2 := Vector3i(2, 1, 11)
	var t2 := Vector3i(1, 0, 12)
	var line2 := w2.line_open(w2.masks, o2, t2)
	var held2 := w2.compute_sight(w2.masks, [o2], r0).has(t2.y * w2.nn + t2.z * w2.n + t2.x)
	print("Check 2: line to (1, 0, 12) passes: %s; search holds the cube: %s" % [line2, held2])
	if not (line2 and held2):
		ok = false

	# Check 3.
	var lines := 0
	var changed := 0
	for g in 200:
		var w3 := _grid(rng, 12, 15, 0.5)
		var a := Vector3i(6, 7, 6)
		w3.masks[a.z * w3.n + a.x] &= ~(1 << (a.y + 1))
		for c in w3.levels:
			for z in w3.n:
				for x in w3.n:
					var b := Vector3i(x, c, z)
					if b == a or not _open(w3, x, z, c):
						continue
					lines += 1
					if w3.line_open(w3.masks, a, b) != _line_open_before(w3, a, b):
						changed += 1
	print("Check 3: 200 grids of 12 x 12 cells and 15 levels, half solid: %d lines from (6, 7, 6); result changed by the corner rule: %d (%.2f%%)" % [
		lines, changed, 100.0 * changed / lines])

	print("sight_check: " + ("PASS" if ok else "FAIL"))
	quit(0 if ok else 1)
