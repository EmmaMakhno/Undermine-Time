## The cubes of the generated map, excavation, water and one player's map states.
##
## GDD §3.1: 15 levels, -7 to +7. §3.2: cells are square columns split into levels; a cube is
## one cell at one level; the generator makes the same map from the same number. §7.1: water
## counts in whole cubes. §10.6: each surface cell and underground cube is black, fog or
## visible for each player; this prototype keeps the map states of one player, "you".
##
## Storage:
## - masks[i]: solid cubes of column i = z * n + x. Bit p is level index p - 1 (level index
##   0 is the lowest level). Bit 0 is the rock below the lowest level and is always set.
## - wmask[i]: water cubes, same bits.
## - cubes[c * n * n + i]: one byte per cube: material in bits 0-2, map state in bits 3-4.
## - cols[i * 4 + k]: one RGBA texel per column: k = 0 see-through class (0 none, 1 fog,
##   2 visible), 1 top level index (255: none), 2 surface condition, 3 surface map state.
##
## What the player knows (§10.6: black shows nothing, fog shows terrain as last seen):
## - vmasks, vwmask: the solid and water cubes as the player last saw them. A black cube is
##   drawn solid, so the shape of what lies in black cubes is never drawn. A black surface
##   column is drawn as flat ground at level 0 (question PP2-04-Q4).
## - known: like cubes, with the material as last seen. The shaders read known (or cubes
##   with key M), uploaded as a texture array with one layer per level.
## - cols uses the drawn top (from vmasks); cols_real the real top (key M).
class_name World
extends RefCounted

const OPEN := 0
const SOIL := 1
const STONE := 2
const ORE := 3
const CRYSTAL := 4
const RUBBLE := 5
const DUG := 6

const BLACK := 0
const FOG := 1
const VISIBLE := 2

const COND_ORDINARY := 0
const COND_FARM := 1
const COND_FARM_DEPLETED := 2
const COND_MUD := 3

const SIDE_DX: Array[int] = [1, -1, 0, 0]
const SIDE_DZ: Array[int] = [0, 0, 1, -1]

var n := 0
var nn := 0
var levels := 0
var lmin := 0
var h := 0.618
var cs := 32
var nch := 0

var masks := PackedInt32Array()
var wmask := PackedInt32Array()
var cubes := PackedByteArray()
var cols := PackedByteArray()
var vmasks := PackedInt32Array()
var vwmask := PackedInt32Array()
var known := PackedByteArray()
var cols_real := PackedByteArray()
var flow := PackedVector2Array()

var dirty_layers := {}
var cols_dirty := false
var dirty_chunks := {}
var dirty_water_chunks := {}
var dug_count := 0

# Water (§7.1): cubes to start the next search of bodies from; key = column * 16 + level index.
var water_seeds := {}
var flow_cols := {}
var spring_col := -1
var spring_level_max := 0
var sink_cols := PackedInt32Array()

# Map states (§10.6): cubes visible now; key = level index * nn + column.
var _visible_now := {}

var seed := 0
var player_base := Vector2i.ZERO
var enemy_base := Vector2i.ZERO


func _init() -> void:
	levels = int(Cfg.rule("terrain.level.max")) - int(Cfg.rule("terrain.level.min")) + 1
	lmin = int(Cfg.rule("terrain.level.min"))
	h = float(Cfg.rule("terrain.level.height_fraction"))
	n = int(Cfg.rule("map.size.side_max"))
	nn = n * n
	cs = int(Cfg.p("mesh", "chunk_cells"))
	nch = (n + cs - 1) / cs
	seed = int(Cfg.p("map", "seed"))
	player_base = Cfg.p("map", "player_base")
	enemy_base = Cfg.p("map", "enemy_base")


# ---------------------------------------------------------------------------------------
# Small helpers
# ---------------------------------------------------------------------------------------

## Level index (0 .. levels - 1) of level z (-7 .. +7).
func li(z: int) -> int:
	return z - lmin


func inside(x: int, z: int) -> bool:
	return x >= 0 and z >= 0 and x < n and z < n


func is_solid(x: int, z: int, c: int) -> bool:
	if c < 0:
		return true
	if c >= levels or not inside(x, z):
		return false
	return ((masks[z * n + x] >> (c + 1)) & 1) == 1


func is_water(x: int, z: int, c: int) -> bool:
	if c < 0 or c >= levels or not inside(x, z):
		return false
	return ((wmask[z * n + x] >> (c + 1)) & 1) == 1


## Highest solid level index of a column mask, -1 if only the rock below remains.
func top_of_mask(m: int) -> int:
	var p := levels
	while p > 0 and ((m >> p) & 1) == 0:
		p -= 1
	return p - 1


func top_index(x: int, z: int) -> int:
	return top_of_mask(masks[z * n + x])


func material(x: int, z: int, c: int) -> int:
	return cubes[c * nn + z * n + x] & 7


func state(x: int, z: int, c: int) -> int:
	return (cubes[c * nn + z * n + x] >> 3) & 3


func _set_state_key(key: int, s: int) -> void:
	var v := cubes[key]
	var nv := (v & ~0x18) | (s << 3)
	if nv != v:
		cubes[key] = nv
		known[key] = (known[key] & ~0x18) | (s << 3)
		dirty_layers[key / nn] = true


## True if the player sees cube c of column i now (§10.6): its map state is visible, or it
## lies at or above the real top of a column whose surface cell is visible (the ground
## surface and the air and water over it).
func _known_now(i: int, c: int) -> bool:
	if ((cubes[c * nn + i] >> 3) & 3) == VISIBLE:
		return true
	return cols[i * 4 + 3] == VISIBLE and c >= top_of_mask(masks[i])


## Copies cube c of column i into what the player knows if the player sees it now, or
## always with force. Marks the drawn ground, water and textures that change.
func refresh(i: int, c: int, force := false) -> void:
	if not force and not _known_now(i, c):
		return
	var bit := 1 << (c + 1)
	var key := c * nn + i
	var nk := (known[key] & 0x18) | (cubes[key] & 7)
	if nk != known[key]:
		known[key] = nk
		dirty_layers[c] = true
	var nv := (vmasks[i] & ~bit) | (masks[i] & bit)
	if nv != vmasks[i]:
		vmasks[i] = nv
		_dirty_around(i % n, i / n, false)
		_update_col(i)
	var nw := (vwmask[i] & ~bit) | (wmask[i] & bit)
	if nw != vwmask[i]:
		vwmask[i] = nw
		_dirty_around(i % n, i / n, true)


func surface_y(x: int, z: int) -> float:
	return (top_index(x, z) + lmin + 1) * h


func chunk_of(x: int, z: int) -> int:
	return (z / cs) * nch + (x / cs)


## Marks the chunks whose drawn ground uses the sample of cell (x, z).
func _dirty_around(x: int, z: int, water: bool) -> void:
	var cx0 := maxi(0, (x - 1)) / cs
	var cx1 := mini(n - 1, x + 1) / cs
	var cz0 := maxi(0, (z - 1)) / cs
	var cz1 := mini(n - 1, z + 1) / cs
	for cz in range(cz0, cz1 + 1):
		for cx in range(cx0, cx1 + 1):
			if water:
				dirty_water_chunks[cz * nch + cx] = true
			else:
				dirty_chunks[cz * nch + cx] = true


# ---------------------------------------------------------------------------------------
# Map generation (§3.2): the same seed gives the same map.
# ---------------------------------------------------------------------------------------

var _tops := PackedByteArray()   # top level index + 1 of each column during generation
var _layer_out := []
var _layer_mutex := Mutex.new()


func generate() -> void:
	masks.resize(nn)
	wmask.resize(nn)
	wmask.fill(0)
	cols.resize(nn * 4)
	cols.fill(0)
	flow.resize(nn)
	flow.fill(Vector2.ZERO)
	_tops.resize(nn)

	# Ground height from smooth noise, in whole levels.
	var hn := FastNoiseLite.new()
	hn.seed = seed
	hn.noise_type = FastNoiseLite.TYPE_SIMPLEX_SMOOTH
	hn.frequency = 0.0055
	hn.fractal_octaves = 4
	var himg := hn.get_image(n, n, false, false, true)
	himg.convert(Image.FORMAT_L8)
	var hd := himg.get_data()

	var pond_c: Vector2i = Cfg.p("map", "pond_centre")
	var pond_r := int(Cfg.p("map", "pond_radius"))
	var pond_top := li(int(Cfg.p("map", "pond_water_top")))
	var s0: Vector2i = Cfg.p("map", "stream_start")
	var s1: Vector2i = Cfg.p("map", "stream_end")
	var base_r := float(Cfg.p("map", "base_radius"))
	var zero_c := li(0)

	for z in n:
		for x in n:
			var i := z * n + x
			var v := hd[i] / 255.0
			var top := clampi(int(round((v - 0.42) * 17.0)), -3, levels - 1 + lmin)
			var t := float(top)
			# Flat areas: the two bases, the pond and the stream stand on level 0 ground.
			var w := 0.0
			w = maxf(w, _flat_weight(Vector2(x, z).distance_to(Vector2(player_base)), base_r))
			w = maxf(w, _flat_weight(Vector2(x, z).distance_to(Vector2(enemy_base)), base_r))
			w = maxf(w, _flat_weight(Vector2(x, z).distance_to(Vector2(pond_c)), pond_r + 8.0))
			w = maxf(w, _flat_weight(_dist_segment(Vector2(x, z), Vector2(s0), Vector2(s1)), 8.0))
			t = lerpf(t, 0.0, w)
			_tops[i] = clampi(int(round(t)) - lmin, 0, levels - 1) + 1

	# Pond: a basin whose floor deepens to the centre.
	for z in range(pond_c.y - pond_r, pond_c.y + pond_r + 1):
		for x in range(pond_c.x - pond_r, pond_c.x + pond_r + 1):
			var d := Vector2(x, z).distance_to(Vector2(pond_c)) / pond_r
			if d > 1.0:
				continue
			var floor_c := pond_top - 1 - int(3.0 * (1.0 - d * d))
			_tops[z * n + x] = floor_c + 1

	# Stream: a trench two cells wide whose bed falls from level -2 to level -5.
	var sl := s1.x - s0.x
	for k in range(0, sl + 1):
		var bed := li(-2) - int(3.0 * k / sl)
		for dz in 2:
			_tops[(s0.y + dz) * n + s0.x + k] = bed + 1
	spring_col = s0.y * n + s0.x
	spring_level_max = li(-1)
	for k in range(sl - 2, sl + 1):
		for dz in 2:
			sink_cols.append((s0.y + dz) * n + s0.x + k)

	# Materials of every cube, one level per job (§3.2: soil, stone, metal ore, time crystal).
	_layer_out.resize(levels)
	var gid := WorkerThreadPool.add_group_task(_gen_layer, levels, -1, true, "generate levels")
	WorkerThreadPool.wait_for_group_task_completion(gid)
	cubes = PackedByteArray()
	for c in levels:
		cubes.append_array(_layer_out[c])
	_layer_out.clear()

	for i in nn:
		var top := int(_tops[i]) - 1
		masks[i] = (1 << (top + 2)) - 1

	# Pond water up to its top level (§7.1, whole cubes).
	for z in range(pond_c.y - pond_r, pond_c.y + pond_r + 1):
		for x in range(pond_c.x - pond_r, pond_c.x + pond_r + 1):
			if Vector2(x, z).distance_to(Vector2(pond_c)) / pond_r > 1.0:
				continue
			var i := z * n + x
			var top := top_of_mask(masks[i])
			for c in range(top + 1, pond_top + 1):
				wmask[i] |= 1 << (c + 1)

	_surface_details(pond_c, pond_r, zero_c)
	_init_map_states()
	_init_known(zero_c)
	for i in nn:
		_update_col(i)
	_tops.clear()


## What the player knows at the start: the ground of every surface cell that is not black,
## as generated; every underground cube is black and drawn solid (it is solid at the start
## anyway); a black surface column is drawn as flat ground up to level 0 with no water.
func _init_known(zero_c: int) -> void:
	vmasks = masks.duplicate()
	vwmask = wmask.duplicate()
	known = cubes.duplicate()
	cols_real = cols.duplicate()
	var flat := (1 << (zero_c + 2)) - 1
	for i in nn:
		if cols[i * 4 + 3] == BLACK:
			vmasks[i] = flat
			vwmask[i] = 0


static func _flat_weight(d: float, r: float) -> float:
	if d <= r:
		return 1.0
	return 1.0 - smoothstep(r, r + 30.0, d)


static func _dist_segment(p: Vector2, a: Vector2, b: Vector2) -> float:
	var ab := b - a
	var t := clampf((p - a).dot(ab) / ab.length_squared(), 0.0, 1.0)
	return p.distance_to(a + ab * t)


## Fills level index c with materials. Runs on a worker thread; reads only _tops.
func _gen_layer(c: int) -> void:
	var out := PackedByteArray()
	out.resize(nn)
	var z := c + lmin
	var stone_n := FastNoiseLite.new()
	stone_n.seed = seed + 11
	stone_n.frequency = 0.03
	stone_n.offset = Vector3(0, 0, c * 7.0)
	var ore_n := FastNoiseLite.new()
	ore_n.seed = seed + 23
	ore_n.frequency = 0.06
	ore_n.offset = Vector3(0, 0, c * 9.0)
	var cry_n := FastNoiseLite.new()
	cry_n.seed = seed + 37
	cry_n.frequency = 0.08
	cry_n.offset = Vector3(0, 0, c * 11.0)
	var sd := _noise_bytes(stone_n)
	var od := _noise_bytes(ore_n)
	var cd := _noise_bytes(cry_n)
	for i in nn:
		var top := int(_tops[i]) - 1
		if c > top:
			continue
		var depth := top - c
		var m := SOIL
		if depth >= 3 and sd[i] > 150:
			m = STONE
		if z <= -2 and od[i] > 200:
			m = ORE
		if z <= -4 and cd[i] > 212:
			m = CRYSTAL
		out[i] = m
	_layer_mutex.lock()
	_layer_out[c] = out
	_layer_mutex.unlock()


func _noise_bytes(nz: FastNoiseLite) -> PackedByteArray:
	var img := nz.get_image(n, n, false, true, true)
	img.convert(Image.FORMAT_L8)
	return img.get_data()


func _surface_details(pond_c: Vector2i, pond_r: int, _zero_c: int) -> void:
	# Farmland near the player base, fertile and depleted (§18.4, §8.2), and mud around the pond (§7.5).
	var fs := int(Cfg.p("map", "farmland_size"))
	var fx := player_base.x - 22
	var fz := player_base.y + 8
	for z in range(fz, fz + fs):
		for x in range(fx, fx + fs):
			cols[(z * n + x) * 4 + 2] = COND_FARM
			cols[(z * n + x + fs + 2) * 4 + 2] = COND_FARM_DEPLETED
	for z in range(pond_c.y - pond_r - 3, pond_c.y + pond_r + 4):
		for x in range(pond_c.x - pond_r - 3, pond_c.x + pond_r + 4):
			var d := Vector2(x, z).distance_to(Vector2(pond_c))
			if d > pond_r and d <= pond_r + 2.5:
				cols[(z * n + x) * 4 + 2] = COND_MUD
	# Rubble (§6.3) on the surface beside the enemy base.
	for z in range(enemy_base.y - 30, enemy_base.y - 22):
		for x in range(enemy_base.x - 6, enemy_base.x + 6):
			var c := top_index(x, z)
			cubes[c * nn + z * n + x] = (cubes[c * nn + z * n + x] & ~7) | RUBBLE


## §10.6: the map starts black except what the player has seen. The prototype starts with
## the surface seen before (fog) out to black_distance from the player base, and every
## underground cube black. The surface is visible around the player base and, so that the
## water can be watched as it flows, around the pond and along the stream; no observers are
## drawn there, and the surface map states do not change while the prototype runs.
func _init_map_states() -> void:
	var black_d := float(Cfg.p("map", "black_distance"))
	var vis_r := float(Cfg.p("map", "base_radius"))
	var pond_c: Vector2i = Cfg.p("map", "pond_centre")
	var pond_w := float(Cfg.p("map", "pond_radius")) + float(Cfg.p("map", "water_watch_margin"))
	var s0: Vector2i = Cfg.p("map", "stream_start")
	var s1: Vector2i = Cfg.p("map", "stream_end")
	var stream_w := float(Cfg.p("map", "water_watch_margin"))
	for z in n:
		for x in n:
			var p := Vector2(x, z)
			var d := p.distance_to(Vector2(player_base))
			var s := FOG
			if d > black_d:
				s = BLACK
			elif d <= vis_r or p.distance_to(Vector2(pond_c)) <= pond_w \
					or _dist_segment(p, Vector2(s0), Vector2(s1)) <= stream_w:
				s = VISIBLE
			cols[(z * n + x) * 4 + 3] = s


## Recomputes the texels of column i: drawn top level and see-through class (§18.5) in
## cols, the real top level in cols_real.
func _update_col(i: int) -> void:
	var m := vmasks[i]
	var top := top_of_mask(m)
	cols[i * 4 + 1] = 255 if top < 0 else top
	var best := 0
	for c in range(0, top):
		if ((m >> (c + 1)) & 1) == 0:
			var s := (cubes[c * nn + i] >> 3) & 3
			if s == VISIBLE:
				best = 2
				break
			if s == FOG:
				best = 1
	cols[i * 4] = best
	var rtop := top_of_mask(masks[i])
	cols_real[i * 4] = best
	cols_real[i * 4 + 1] = 255 if rtop < 0 else rtop
	cols_real[i * 4 + 2] = cols[i * 4 + 2]
	cols_real[i * 4 + 3] = cols[i * 4 + 3]
	cols_dirty = true


# ---------------------------------------------------------------------------------------
# Excavation (§6.2): removing a cube of ground. The prototype removes any material and
# keeps no dug soil (no piles, no material balance).
# ---------------------------------------------------------------------------------------

## seen: the player watches this excavation (the mouse of the prototype), so the cube
## becomes known even where no unit sees it; it is then fog if it was black.
func excavate(x: int, z: int, c: int, seen := false) -> bool:
	if c < 0 or c >= levels or not inside(x, z):
		return false
	var i := z * n + x
	if ((masks[i] >> (c + 1)) & 1) == 0:
		return false
	masks[i] &= ~(1 << (c + 1))
	var key := c * nn + i
	cubes[key] = (cubes[key] & 0x18) | DUG
	dirty_layers[c] = true
	if seen and ((cubes[key] >> 3) & 3) == BLACK:
		_set_state_key(key, FOG)
	refresh(i, c, seen)
	_update_col(i)
	_dirty_around(x, z, false)
	dug_count += 1
	# Water beside the new open cube starts to move (§7.1).
	for d in [Vector3i(1, 0, 0), Vector3i(-1, 0, 0), Vector3i(0, 0, 1), Vector3i(0, 0, -1),
			Vector3i(0, 1, 0)]:
		if is_water(x + d.x, z + d.z, c + d.y):
			water_seeds[((z + d.z) * n + x + d.x) * 16 + c + d.y] = true
	return true


# ---------------------------------------------------------------------------------------
# Map states (§10.6, §18.5). An underground observer sees an open cube when the straight
# line between them runs through open space only and the cube lies within R0 + h cells,
# measured across the map (horizontally), where h is the count of levels the observer
# stands above the cube (0 if the cube is as high or higher). A solid cube becomes known
# when an open cube beside it is in sight. Details the GDD leaves open: PP2-04-Q3.
# ---------------------------------------------------------------------------------------

const DIRS6: Array[Vector3i] = [Vector3i(1, 0, 0), Vector3i(-1, 0, 0), Vector3i(0, 0, 1),
	Vector3i(0, 0, -1), Vector3i(0, 1, 0), Vector3i(0, -1, 0)]

## The 26 cubes around a cube: those that share a face, an edge or a corner with it.
static func _dirs26() -> Array[Vector3i]:
	var out: Array[Vector3i] = []
	for dy in [-1, 0, 1]:
		for dz in [-1, 0, 1]:
			for dx in [-1, 0, 1]:
				if dx != 0 or dy != 0 or dz != 0:
					out.append(Vector3i(dx, dy, dz))
	return out

var _d26: Array[Vector3i] = _dirs26()


## Sight at once on this thread (start-up and pictures).
func update_sight(observers: Array, r0: int) -> void:
	apply_sight(compute_sight(masks, observers, r0))


## The cubes in sight, keys level index * nn + column. Reads only m (a copy of masks during
## play) and values fixed after generation, so it runs on a worker thread.
## observers: cubes (x, level index, z) of the player's units underground; r0: R0 of §10.6.
## Candidates are the open cubes joined to the observer through open cubes, where each
## step goes to one of the 26 cubes around a cube, within r0 plus the observer's level index
## across the map (the largest radius any cube below can have). Each candidate is then tested
## with the straight line and its own radius. This finds every cube that line_open shows:
## the cubes a passing line runs through are open, each follows the one before as one of
## its 26 neighbours, and none lies farther across the map than the end of the line
## (review round 2, difference 1; checked against a test of every cube by
## tools/sight_check.gd).
func compute_sight(m: PackedInt32Array, observers: Array, r0: int) -> Dictionary:
	var now := {}
	for o: Vector3i in observers:
		if not inside(o.x, o.z) or o.y < 0 or o.y >= levels:
			continue
		var rmax := r0 + o.y
		var queue: Array[Vector3i] = [o]
		var seen := {o: true}
		var head := 0
		_see(m, o, now)
		while head < queue.size():
			var q: Vector3i = queue[head]
			head += 1
			for d: Vector3i in _d26:
				var t := q + d
				if seen.has(t) or not inside(t.x, t.z) or t.y < 0 or t.y >= levels:
					continue
				seen[t] = true
				if _solid_in(m, t.x, t.z, t.y):
					continue
				var dx := t.x - o.x
				var dz := t.z - o.z
				var d2 := dx * dx + dz * dz
				if d2 > rmax * rmax:
					continue
				queue.append(t)
				var r := r0 + maxi(0, o.y - t.y)
				if d2 <= r * r and line_open(m, o, t):
					_see(m, t, now)
	return now


## Applies the cubes in sight on the main thread: map states, what the player knows.
func apply_sight(now: Dictionary) -> void:
	var cols_touched := {}
	for key in _visible_now:
		if not now.has(key):
			_set_state_key(key, FOG)
			cols_touched[key % nn] = true
	for key in now:
		if not _visible_now.has(key):
			_set_state_key(key, VISIBLE)
			cols_touched[key % nn] = true
			refresh(key % nn, key / nn)
	_visible_now = now
	for i in cols_touched:
		_update_col(i)


## Marks open cube t and the solid cubes beside it as in sight.
func _see(m: PackedInt32Array, t: Vector3i, now: Dictionary) -> void:
	now[t.y * nn + t.z * n + t.x] = true
	for d: Vector3i in DIRS6:
		var u := t + d
		if u.y < 0 or u.y >= levels or not inside(u.x, u.z):
			continue
		if _solid_in(m, u.x, u.z, u.y):
			now[u.y * nn + u.z * n + u.x] = true


func _solid_in(m: PackedInt32Array, x: int, z: int, c: int) -> bool:
	if c < 0:
		return true
	if c >= levels or not inside(x, z):
		return false
	return ((m[z * n + x] >> (c + 1)) & 1) == 1


## True if the straight line from the centre of cube a to the centre of cube b, in cube
## units (one level counts as one cube), passes through open cubes only. Where the line
## runs exactly through an edge or corner of cubes, it passes if one of the cubes it
## touches there, other than the cube it leaves and the cube it enters, is open
## (PP2-04-Q3): 2 cubes at an edge, 6 at a corner. Cubes are (x, level index, z).
func line_open(m: PackedInt32Array, a: Vector3i, b: Vector3i) -> bool:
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
		# Fraction of the line at the next crossing of each axis; equal fractions are equal
		# floats, because each is one correctly rounded division of the same rational number.
		var tx := INF if kx > ax else (2.0 * kx - 1.0) / (2.0 * ax)
		var ty := INF if ky > ay else (2.0 * ky - 1.0) / (2.0 * ay)
		var tz := INF if kz > az else (2.0 * kz - 1.0) / (2.0 * az)
		var tm := minf(tx, minf(ty, tz))
		var mx := tx == tm
		var my := ty == tm
		var mz := tz == tm
		var crossing := int(mx) + int(my) + int(mz)
		if crossing > 1:
			# The cubes touched at the edge or corner: p moved along one crossing axis, or,
			# at a corner, along two of the three.
			var cx := sx if mx else 0
			var cy := sy if my else 0
			var cz := sz if mz else 0
			var side_open := (mx and not _solid_in(m, p.x + cx, p.z, p.y)) \
				or (my and not _solid_in(m, p.x, p.z, p.y + cy)) \
				or (mz and not _solid_in(m, p.x, p.z + cz, p.y))
			if not side_open and crossing == 3:
				side_open = not _solid_in(m, p.x + cx, p.z, p.y + cy) \
					or not _solid_in(m, p.x + cx, p.z + cz, p.y) \
					or not _solid_in(m, p.x, p.z + cz, p.y + cy)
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
		if p != b and _solid_in(m, p.x, p.z, p.y):
			return false
	return true


# ---------------------------------------------------------------------------------------
# Water (§7.1): whole cubes. The prototype uses the "connected body" rule that PP2-01
# measured and recommended (its question 1): each update, every body of water that changed
# moves its highest top cubes to the lowest open dry cubes beside it, one cube per receiving
# cube, while the receiving cube lies lower. The search runs on a worker thread.
# ---------------------------------------------------------------------------------------

## Computes the moves of one update. Runs on a worker thread on copies of the arrays.
## Returns pairs (from key, to key), key = column * 16 + level index.
static func water_moves(m: PackedInt32Array, w: PackedInt32Array, seeds: PackedInt32Array,
		n_: int, levels_: int, body_max: int) -> PackedInt32Array:
	var out := PackedInt32Array()
	var visited := {}
	var claimed := {}
	for s in seeds:
		if visited.has(s):
			continue
		var si := s >> 4
		var sc := s & 15
		if ((w[si] >> (sc + 1)) & 1) == 0:
			continue
		var queue := PackedInt32Array([s])
		visited[s] = true
		var head := 0
		var donors := PackedInt32Array()
		var receivers := {}
		while head < queue.size() and head < body_max:
			var k := queue[head]
			head += 1
			var i := k >> 4
			var c := k & 15
			var x := i % n_
			var z := i / n_
			# Above: water joins the body; open and dry makes this a top cube (a donor).
			if c + 1 >= levels_:
				donors.append((levels_ - 1 - c) << 20 | i)
			else:
				var ka := k + 1
				if ((w[i] >> (c + 2)) & 1) == 1:
					if not visited.has(ka):
						visited[ka] = true
						queue.append(ka)
				elif ((m[i] >> (c + 2)) & 1) == 0:
					donors.append(((levels_ - 1 - c) << 20) | i)
			# Below and the four sides.
			for dd in 5:
				var j := i
				var cc := c
				if dd == 0:
					cc = c - 1
					if cc < 0:
						continue
				elif dd == 1:
					if x + 1 >= n_:
						continue
					j = i + 1
				elif dd == 2:
					if x == 0:
						continue
					j = i - 1
				elif dd == 3:
					if z + 1 >= n_:
						continue
					j = i + n_
				else:
					if z == 0:
						continue
					j = i - n_
				var kj := j * 16 + cc
				if ((w[j] >> (cc + 1)) & 1) == 1:
					if not visited.has(kj):
						visited[kj] = true
						queue.append(kj)
				elif ((m[j] >> (cc + 1)) & 1) == 0:
					receivers[kj] = true
		if donors.is_empty() or receivers.is_empty():
			continue
		# Receivers lowest first; ties by column number, so the result does not depend on order.
		var rs := PackedInt32Array()
		for kr in receivers:
			if not claimed.has(kr):
				rs.append(((kr & 15) << 20) | (kr >> 4))
		rs.sort()
		donors.sort()
		var cnt := mini(rs.size(), donors.size())
		for q in cnt:
			var dl := levels_ - 1 - (donors[q] >> 20)
			var rl := rs[q] >> 20
			if rl >= dl:
				break
			var kd := (donors[q] & 0xFFFFF) * 16 + dl
			var kr2 := (rs[q] & 0xFFFFF) * 16 + rl
			claimed[kr2] = true
			out.append(kd)
			out.append(kr2)
	return out


## Applies the moves of one update on the main thread, then the spring and the sink.
func apply_water(moves: PackedInt32Array) -> void:
	var next := {}
	var q := 0
	while q + 1 < moves.size():
		var kd := moves[q]
		var kr := moves[q + 1]
		q += 2
		var di := kd >> 4
		var dc := kd & 15
		var ri := kr >> 4
		var rc := kr & 15
		if ((wmask[di] >> (dc + 1)) & 1) == 0:
			continue
		if ((wmask[ri] >> (rc + 1)) & 1) == 1 or ((masks[ri] >> (rc + 1)) & 1) == 1:
			continue
		wmask[di] &= ~(1 << (dc + 1))
		wmask[ri] |= 1 << (rc + 1)
		refresh(di, dc)
		refresh(ri, rc)
		next[kr] = true
		# A water cube under the donor now borders an open cube: keep its body active.
		if dc > 0 and ((wmask[di] >> dc) & 1) == 1:
			next[di * 16 + dc - 1] = true
		_dirty_around(di % n, di / n, true)
		_dirty_around(ri % n, ri / n, true)
		if di != ri:
			var dv := Vector2(ri % n - di % n, ri / n - di / n)
			if dv.length_squared() > 0.0:
				dv = dv.normalized()
				flow[ri] = (flow[ri] + dv).limit_length(1.0)
				flow[di] = (flow[di] + dv).limit_length(1.0)
				flow_cols[ri] = true
				flow_cols[di] = true
	# Spring: one cube per update at the lowest open dry cube of its column (§7.1 springs).
	var add := int(Cfg.p("water", "spring_cubes_per_update"))
	for _k in add:
		var m := masks[spring_col]
		var w := wmask[spring_col]
		for c in range(0, spring_level_max + 1):
			if ((m >> (c + 1)) & 1) == 0 and ((w >> (c + 1)) & 1) == 0:
				wmask[spring_col] |= 1 << (c + 1)
				refresh(spring_col, c)
				next[spring_col * 16 + c] = true
				_dirty_around(spring_col % n, spring_col / n, true)
				break
	# Sink: the end of the stream takes water out of the map (stands for an outflow).
	for i in sink_cols:
		if wmask[i] != 0:
			wmask[i] = 0
			for c in levels:
				refresh(i, c)
			_dirty_around(i % n, i / n, true)
	# Flow markers fade when water stops moving.
	var gone := []
	for i in flow_cols:
		flow[i] *= 0.8
		if flow[i].length_squared() < 0.003:
			flow[i] = Vector2.ZERO
			gone.append(i)
		_dirty_around(i % n, i / n, true)
	for i in gone:
		flow_cols.erase(i)
	for k in water_seeds:
		next[k] = true
	water_seeds = next


## Water surfaces of one chunk as arrays for ArrayMesh: tops of water cubes under open dry
## cubes and the sides of water cubes beside open dry cubes. COLOR holds the flow direction.
## real: draw the water as it is (key M); otherwise as the player knows it.
func water_arrays(k: int, real := false) -> Array:
	var wm := wmask if real else vwmask
	var sm := masks if real else vmasks
	var x0 := (k % nch) * cs
	var z0 := (k / nch) * cs
	var v := PackedVector3Array()
	var nr := PackedVector3Array()
	var col := PackedColorArray()
	var ix := PackedInt32Array()
	var drop := 0.06 * h
	for z in range(z0, mini(z0 + cs, n)):
		for x in range(x0, mini(x0 + cs, n)):
			var i := z * n + x
			var w := wm[i]
			if w == 0:
				continue
			var m := sm[i]
			var f := flow[i]
			var fc := Color(f.x * 0.5 + 0.5, f.y * 0.5 + 0.5, f.length(), 1.0)
			var tops := w & ~(w >> 1) & ~(m >> 1)
			for p in range(1, levels + 1):
				if ((w >> p) & 1) == 0:
					continue
				var c := p - 1
				var y0 := (c + lmin) * h
				var y1 := (c + lmin + 1) * h
				var is_top := ((tops >> p) & 1) == 1
				if is_top:
					y1 -= drop
					_wquad(v, nr, col, ix, Vector3(x, y1, z), Vector3(x + 1, y1, z),
						Vector3(x + 1, y1, z + 1), Vector3(x, y1, z + 1), Vector3.UP, fc)
				# Sides toward open dry cubes.
				for d in 4:
					var ax: int = x + SIDE_DX[d]
					var az: int = z + SIDE_DZ[d]
					if not inside(ax, az):
						continue
					var j := az * n + ax
					if ((wm[j] >> p) & 1) == 1 or ((sm[j] >> p) & 1) == 1:
						continue
					match d:
						0:
							_wquad(v, nr, col, ix, Vector3(x + 1, y0, z + 1), Vector3(x + 1, y0, z),
								Vector3(x + 1, y1, z), Vector3(x + 1, y1, z + 1), Vector3.RIGHT, fc)
						1:
							_wquad(v, nr, col, ix, Vector3(x, y0, z), Vector3(x, y0, z + 1),
								Vector3(x, y1, z + 1), Vector3(x, y1, z), Vector3.LEFT, fc)
						2:
							_wquad(v, nr, col, ix, Vector3(x, y0, z + 1), Vector3(x + 1, y0, z + 1),
								Vector3(x + 1, y1, z + 1), Vector3(x, y1, z + 1), Vector3.BACK, fc)
						3:
							_wquad(v, nr, col, ix, Vector3(x + 1, y0, z), Vector3(x, y0, z),
								Vector3(x, y1, z), Vector3(x + 1, y1, z), Vector3.FORWARD, fc)
	if ix.is_empty():
		return []
	var arr := []
	arr.resize(Mesh.ARRAY_MAX)
	arr[Mesh.ARRAY_VERTEX] = v
	arr[Mesh.ARRAY_NORMAL] = nr
	arr[Mesh.ARRAY_COLOR] = col
	arr[Mesh.ARRAY_INDEX] = ix
	return arr


static func _wquad(v: PackedVector3Array, nr: PackedVector3Array, col: PackedColorArray,
		ix: PackedInt32Array, a: Vector3, b: Vector3, c: Vector3, d: Vector3, nrm: Vector3,
		fc: Color) -> void:
	var s := v.size()
	v.append_array(PackedVector3Array([a, b, c, d]))
	nr.append_array(PackedVector3Array([nrm, nrm, nrm, nrm]))
	col.append_array(PackedColorArray([fc, fc, fc, fc]))
	# Drawn from both sides (the water material does not cull), so the order is free.
	ix.append_array(PackedInt32Array([s, s + 1, s + 2, s, s + 2, s + 3]))
