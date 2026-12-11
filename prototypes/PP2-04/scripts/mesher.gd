## Builds the smoothed ground of one chunk from the cubes (GDD §3.2: "Godot draws the terrain smoothed").
##
## Method: surface nets. Each cube is a sample point at its centre, solid or open. Every
## group of 2 x 2 x 2 neighbouring samples that holds both solid and open samples gets one
## vertex, placed at the mean of the midpoints of its edges that join a solid and an open
## sample. Every pair of neighbouring samples, one solid and one open, gets one quad that
## joins the vertices of the four groups around that pair. Flat ground stays flat; a step
## of one level per cell becomes a slope of 31.7 degrees, the slope §3.2 states.
##
## Input is the column masks of World: bit p of a column is the cube at level index p - 1;
## bit 0 is the rock below the lowest level and is always set. The simulation stays in
## whole cubes; this class only draws them (§19.4).
##
## A chunk computes the vertices of the groups that touch its cells and emits the quads of
## the sample pairs it owns, so neighbouring chunks share their border vertices exactly.
class_name ChunkMesher
extends RefCounted

var verts := PackedVector3Array()
var norms := PackedVector3Array()
var idx := PackedInt32Array()

var _loc := PackedInt32Array()   # masks of the chunk's columns and a border of one column
var _w := 0                       # columns per side of _loc
var _vid := PackedInt32Array()    # vertex index of each group, -1 if not made yet
var _d := 0                       # groups per side
var _x0 := 0
var _z0 := 0
var _lmin := 0
var _h := 0.618


## Builds the chunk whose first cell is (x0, z0) and that is cs cells wide.
## n: cells on each side of the map; levels: count of levels; lmin: lowest level;
## h: drawn height of a level in cell widths (terrain.level.height_fraction).
func build(masks: PackedInt32Array, n: int, levels: int, lmin: int, h: float,
		x0: int, z0: int, cs: int) -> void:
	_x0 = x0
	_z0 = z0
	_lmin = lmin
	_h = h
	_w = cs + 2
	_loc.resize(_w * _w)
	# Outside the map every level is open; only the rock bit stays set. The map edge
	# therefore shows its cut face.
	for lb in _w:
		var b := z0 - 1 + lb
		for la in _w:
			var a := x0 - 1 + la
			if a < 0 or b < 0 or a >= n or b >= n:
				_loc[lb * _w + la] = 1
			else:
				_loc[lb * _w + la] = masks[b * n + a]
	_d = cs + 1
	_vid.resize(_d * _d * (levels + 1))
	_vid.fill(-1)
	verts.clear()
	norms.clear()
	idx.clear()

	var level_bits := ((1 << levels) - 1) << 1   # bits of the levels themselves

	# Pairs along x between samples a and a + 1. The chunk at the west edge of the map
	# also owns the pair between the outside column -1 and column 0.
	var a_first := x0 - 1 if x0 == 0 else x0
	for b in range(z0, z0 + cs):
		if b >= n:
			break
		for a in range(a_first, x0 + cs):
			if a >= n:
				break
			var m0 := _m(a, b)
			var m1 := _m(a + 1, b)
			var diff := (m0 ^ m1) & level_bits
			while diff != 0:
				var p := _lowest_bit(diff)
				diff &= ~(1 << p)
				var c := p - 1
				var solid_first := ((m0 >> p) & 1) == 1
				_quad(_g(a, b - 1, c - 1), _g(a, b, c - 1), _g(a, b, c), _g(a, b - 1, c),
					solid_first)

	# Pairs along z between samples b and b + 1.
	var b_first := z0 - 1 if z0 == 0 else z0
	for b in range(b_first, z0 + cs):
		if b >= n:
			break
		for a in range(x0, x0 + cs):
			if a >= n:
				break
			var m0 := _m(a, b)
			var m1 := _m(a, b + 1)
			var diff := (m0 ^ m1) & level_bits
			while diff != 0:
				var p := _lowest_bit(diff)
				diff &= ~(1 << p)
				var c := p - 1
				var solid_first := ((m0 >> p) & 1) == 1
				_quad(_g(a - 1, b, c - 1), _g(a, b, c - 1), _g(a, b, c), _g(a - 1, b, c),
					not solid_first)

	# Pairs along the vertical between level index c and c + 1, from the rock (c = -1) up.
	for b in range(z0, mini(z0 + cs, n)):
		for a in range(x0, mini(x0 + cs, n)):
			var m := _m(a, b)
			var diff := (m ^ (m >> 1)) & ((1 << (levels + 1)) - 1)
			while diff != 0:
				var p := _lowest_bit(diff)
				diff &= ~(1 << p)
				var c := p - 1
				var solid_below := ((m >> p) & 1) == 1
				_quad(_g(a - 1, b - 1, c), _g(a, b - 1, c), _g(a, b, c), _g(a - 1, b, c),
					solid_below)


func _m(a: int, b: int) -> int:
	return _loc[(b - _z0 + 1) * _w + (a - _x0 + 1)]


static func _lowest_bit(v: int) -> int:
	var p := 0
	while ((v >> p) & 1) == 0:
		p += 1
	return p


## Vertex index of the group of samples (a..a+1, b..b+1, c..c+1); made on first use.
func _g(a: int, b: int, c: int) -> int:
	var key := ((c + 1) * _d + (b - _z0 + 1)) * _d + (a - _x0 + 1)
	var v := _vid[key]
	if v >= 0:
		return v
	var p0 := c + 1
	var m00 := _m(a, b)
	var m10 := _m(a + 1, b)
	var m01 := _m(a, b + 1)
	var m11 := _m(a + 1, b + 1)
	# s_xyz: solid (1) or open (0) at corner (x, y, z) of the group.
	var s000 := (m00 >> p0) & 1
	var s010 := (m00 >> (p0 + 1)) & 1
	var s100 := (m10 >> p0) & 1
	var s110 := (m10 >> (p0 + 1)) & 1
	var s001 := (m01 >> p0) & 1
	var s011 := (m01 >> (p0 + 1)) & 1
	var s101 := (m11 >> p0) & 1
	var s111 := (m11 >> (p0 + 1)) & 1
	var sx := 0.0
	var sy := 0.0
	var sz := 0.0
	var cnt := 0
	# Edges along x.
	if s000 != s100:
		sx += 0.5; cnt += 1
	if s010 != s110:
		sx += 0.5; sy += 1.0; cnt += 1
	if s001 != s101:
		sx += 0.5; sz += 1.0; cnt += 1
	if s011 != s111:
		sx += 0.5; sy += 1.0; sz += 1.0; cnt += 1
	# Edges along y.
	if s000 != s010:
		sy += 0.5; cnt += 1
	if s100 != s110:
		sx += 1.0; sy += 0.5; cnt += 1
	if s001 != s011:
		sy += 0.5; sz += 1.0; cnt += 1
	if s101 != s111:
		sx += 1.0; sy += 0.5; sz += 1.0; cnt += 1
	# Edges along z.
	if s000 != s001:
		sz += 0.5; cnt += 1
	if s100 != s101:
		sx += 1.0; sz += 0.5; cnt += 1
	if s010 != s011:
		sy += 1.0; sz += 0.5; cnt += 1
	if s110 != s111:
		sx += 1.0; sy += 1.0; sz += 0.5; cnt += 1
	var fx := 0.5
	var fy := 0.5
	var fz := 0.5
	if cnt > 0:
		fx = sx / cnt
		fy = sy / cnt
		fz = sz / cnt
	# Sample (a, b, c) lies at the centre of its cube: x = a + 0.5, z = b + 0.5,
	# y = (level + 0.5) * h with level = c + lmin. A cube of level L spans y = L*h .. (L+1)*h.
	var pos := Vector3(a + 0.5 + fx, (c + _lmin + 0.5 + fy) * _h, b + 0.5 + fz)
	# Normal: the direction from solid to open, the negative gradient of solidity.
	var gx := float((s100 + s110 + s101 + s111) - (s000 + s010 + s001 + s011))
	var gy := float((s010 + s110 + s011 + s111) - (s000 + s100 + s001 + s101)) / _h
	var gz := float((s001 + s101 + s011 + s111) - (s000 + s100 + s010 + s110))
	var nrm := Vector3(-gx, -gy, -gz)
	if nrm.length_squared() < 0.0001:
		nrm = Vector3.UP
	v = verts.size()
	verts.append(pos)
	norms.append(nrm.normalized())
	_vid[key] = v
	return v


## Two triangles from four vertices in order. Godot draws faces whose corners run clockwise
## as seen from the front; keep_order selects which side is the front.
func _quad(v0: int, v1: int, v2: int, v3: int, keep_order: bool) -> void:
	if keep_order:
		idx.append_array(PackedInt32Array([v0, v1, v2, v0, v2, v3]))
	else:
		idx.append_array(PackedInt32Array([v0, v2, v1, v0, v3, v2]))


## The arrays for ArrayMesh.add_surface_from_arrays, or an empty array if the chunk is empty.
func arrays() -> Array:
	if idx.is_empty():
		return []
	var arr := []
	arr.resize(Mesh.ARRAY_MAX)
	arr[Mesh.ARRAY_VERTEX] = verts
	arr[Mesh.ARRAY_NORMAL] = norms
	arr[Mesh.ARRAY_INDEX] = idx
	return arr
