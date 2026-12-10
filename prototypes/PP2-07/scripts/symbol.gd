# Type symbol of a soldier unit (§18.2, "Symbol colour" and "Symbol shape").
# m, g, r: numbers of Melee, Magic and Ranged soldiers.
class_name TypeSymbol
extends RefCounted


# §18.2: red = 1 - r/M, green = 1 - g/M, blue = 1 - m/M, M the largest count.
static func colour(m: int, g: int, r: int) -> Color:
	var big := float(maxi(m, maxi(g, r)))
	return Color(1.0 - float(r) / big, 1.0 - float(g) / big, 1.0 - float(m) / big)


# Distance of the outline from the centre in direction a (radians, 0 = right, counter-
# clockwise), for an outline of points up 1 and down 1.
static func radius(m: int, g: int, r: int, a: float) -> float:
	var k := mini(m, mini(g, r))
	var m1 := m - k
	var g1 := g - k
	var r1 := r - k
	var total := m + g + r
	var h := 3.0 * float(k) / float(total)            # step 3: share in complete sets
	var left := m1 + g1 + r1
	var shape := 0.0
	if left > 0:
		var t := float(g1) / float(left)               # step 2: leftover Magic share
		var kite := 1.0
		if m1 + r1 > 0:
			var y := float(r1) / float(m1 + r1)        # step 1: kite
			kite = _ray_polygon(a, [Vector2(0, 1), Vector2(1, y), Vector2(0, -1), Vector2(-1, y)])
		shape = (1.0 - t) * kite + t * 1.0
	var hexagon := _ray_polygon(a, _hexagon())
	return (1.0 - h) * shape + h * hexagon


static func _hexagon() -> Array:
	var pts := []
	for i in 6:
		var ang := PI * 0.5 + float(i) * TAU / 6.0
		pts.append(Vector2(cos(ang), sin(ang)))
	return pts


# Distance from the origin to the edge of a polygon (that holds the origin, or has it on
# its edge) along the ray at angle a.
static func _ray_polygon(a: float, pts: Array) -> float:
	var d := Vector2(cos(a), sin(a))
	var best := INF
	for i in pts.size():
		var p: Vector2 = pts[i]
		var q: Vector2 = pts[(i + 1) % pts.size()]
		var e := q - p
		var den := d.x * e.y - d.y * e.x
		if absf(den) < 1e-9:
			continue
		var s := (p.x * e.y - p.y * e.x) / den       # distance along ray
		var u := (p.x * d.y - p.y * d.x) / den       # position along edge
		if s >= -1e-9 and u >= -1e-6 and u <= 1.0 + 1e-6:
			best = minf(best, maxf(s, 0.0))
	if best == INF:
		return 0.0
	return best


# Outline points of the symbol, scaled so that the larger of its width and height is 1.
static func outline(m: int, g: int, r: int, samples: int) -> PackedVector2Array:
	var pts := PackedVector2Array()
	var minp := Vector2(INF, INF)
	var maxp := Vector2(-INF, -INF)
	for i in samples:
		var a := float(i) / float(samples) * TAU
		var p := Vector2(cos(a), sin(a)) * radius(m, g, r, a)
		pts.append(p)
		minp = minp.min(p)
		maxp = maxp.max(p)
	var size := maxp - minp
	var centre := (minp + maxp) * 0.5
	var s := 1.0 / maxf(size.x, size.y)
	for i in pts.size():
		pts[i] = (pts[i] - centre) * s
	return pts


# A flat mesh of the symbol in the XY plane facing +Z: the coloured shape and, behind it,
# its dark outline (§18.2: every symbol has a dark outline).
static func mesh(m: int, g: int, r: int, size: float, outline_width: float, outline_colour: Color) -> ArrayMesh:
	var samples := int(Params.lf("symbol", "samples"))
	var pts := outline(m, g, r, samples)
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var lift := Params.lf("symbol", "layer_gap")
	_fan(st, pts, size, outline_width, 0.0, outline_colour)
	_fan(st, pts, size, 0.0, lift, colour(m, g, r))
	return st.commit()


static func _fan(st: SurfaceTool, pts: PackedVector2Array, size: float, grow: float, z: float, c: Color) -> void:
	st.set_color(c)
	st.set_normal(Vector3(0, 0, 1))
	var n := pts.size()
	for i in n:
		var p: Vector2 = pts[i]
		var q: Vector2 = pts[(i + 1) % n]
		var pp := p * size + p.normalized() * grow
		var qq := q * size + q.normalized() * grow
		st.add_vertex(Vector3(0, 0, z))
		st.add_vertex(Vector3(qq.x, qq.y, z))
		st.add_vertex(Vector3(pp.x, pp.y, z))
