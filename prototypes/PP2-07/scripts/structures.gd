# Towers, walls and gates built from boxes by code (§18.3, §5.1, §5.5).
# World units: 1 = the width of a cell; a level is Params.level_height() tall (§3.2).
# Walls, towers and terrain are drawn at their rated heights; an opening of rated
# height G is drawn D(G) = 0.6 + 0.8 G levels tall (§18.2).
class_name Structures
extends RefCounted


static func _stone() -> Material:
	return Mats.cel(Params.lc("colours", "stone"))


static func _stone_dark() -> Material:
	return Mats.cel(Params.lc("colours", "stone_groove"), false)


# Horizontal grooves, one at each level, so that the height can be counted (§18.3:
# towers show their height).
static func _level_grooves(parent: Node3D, size_x: float, size_z: float, levels: int, y0: float) -> void:
	var lh := Params.level_height()
	var g := Params.lf("structure", "groove")
	for i in range(1, levels):
		Mats.mesh_instance(Mats.box(Vector3(size_x + g, g, size_z + g)), _stone_dark(), parent, Vector3(0, y0 + float(i) * lh, 0))


static func _merlons(parent: Node3D, length: float, depth: float, y: float, along_x: bool) -> void:
	var size := Params.lf("structure", "merlon")
	var lh := Params.level_height()
	var count := maxi(2, int(round(length / (size * 2.0))))
	var step := length / float(count)
	for i in count:
		var off := -length * 0.5 + step * (float(i) + 0.5)
		var pos := Vector3(off, y + lh * 0.25, 0) if along_x else Vector3(0, y + lh * 0.25, off)
		var sz := Vector3(size, lh * 0.5, depth) if along_x else Vector3(depth, lh * 0.5, size)
		Mats.mesh_instance(Mats.box(sz), _stone(), parent, pos)


# A tower of `levels` levels on a footprint of tower.footprint.side cells (§5.1).
# garrison: a figure for the top position (§10.4), or null. Its state shows by the figure
# and by a banner in the player's colour (§18.3: towers show their garrison state).
static func tower(levels: int, player_colour: Color) -> Node3D:
	var t := Node3D.new()
	t.name = "Tower"
	var side := Params.rule("tower.footprint.side")
	var lh := Params.level_height()
	var h := float(levels) * lh
	var inset := Params.lf("structure", "tower_inset")
	Mats.mesh_instance(Mats.box(Vector3(side - inset, h, side - inset)), _stone(), t, Vector3(0, h * 0.5, 0))
	_level_grooves(t, side - inset, side - inset, levels, 0.0)
	# top platform with merlons on each side
	var lip := Params.lf("structure", "tower_lip")
	Mats.mesh_instance(Mats.box(Vector3(side, lh * 0.2, side)), _stone(), t, Vector3(0, h + lh * 0.1, 0))
	for k in 4:
		var e := Node3D.new()
		e.rotation.y = float(k) * PI * 0.5
		e.position.y = h + lh * 0.2
		t.add_child(e)
		var row := Node3D.new()
		row.position.z = side * 0.5 - lip
		e.add_child(row)
		_merlons(row, side, lip * 2.0, 0.0, true)
	# door and windows
	var dark := Mats.cel(Params.lc("colours", "opening"), false)
	Mats.mesh_instance(Mats.box(Vector3(0.45, lh * 1.2, 0.05)), dark, t, Vector3(0, lh * 0.6, (side - inset) * 0.5))
	for i in range(2, levels, 2):
		Mats.mesh_instance(Mats.box(Vector3(0.14, lh * 0.45, 0.05)), dark, t, Vector3(0, float(i) * lh + lh * 0.45, (side - inset) * 0.5))
	# banner pole and banner (shown while garrisoned)
	var banner := Node3D.new()
	banner.name = "Banner"
	banner.position = Vector3(-side * 0.5 + lip, h + lh * 0.2, -side * 0.5 + lip)
	t.add_child(banner)
	Mats.mesh_instance(Mats.cylinder(0.025, 0.025, lh * 2.5), Mats.cel(Params.lc("colours", "wood")), banner, Vector3(0, lh * 1.25, 0))
	Mats.mesh_instance(Mats.box(Vector3(0.6, lh * 0.7, 0.03)), Mats.cel(player_colour), banner, Vector3(0.3, lh * 2.1, 0))
	t.set_meta("top_y", h + lh * 0.2)
	return t


# A straight wall segment from a to b (positions on the ground), `levels` levels high,
# wall.segment.thickness cells thick (§5.1).
static func wall(a: Vector3, b: Vector3, levels: int) -> Node3D:
	var w := Node3D.new()
	w.name = "Wall"
	var lh := Params.level_height()
	var h := float(levels) * lh
	var thick := Params.rule("wall.segment.thickness")
	var length := a.distance_to(b)
	w.position = (a + b) * 0.5
	w.rotation.y = atan2(-(b.z - a.z), b.x - a.x)
	Mats.mesh_instance(Mats.box(Vector3(length, h, thick * Params.lf("structure", "wall_fill"))), _stone(), w, Vector3(0, h * 0.5, 0))
	_level_grooves(w, length, thick * Params.lf("structure", "wall_fill"), levels, 0.0)
	# merlons on both edges of the wall top, where units walk (§5.1)
	for side in [-1.0, 1.0]:
		var row := Node3D.new()
		row.position = Vector3(0, h, side * thick * Params.lf("structure", "wall_fill") * 0.42)
		w.add_child(row)
		_merlons(row, length, thick * 0.12, 0.0, true)
	return w


# A gate of rated height G (§5.5), gate.passage.depth cells deep, as a node with two posts,
# a lintel and two door leaves. The opening is D(G) levels tall (§18.2).
static func gate(g: int, wall_levels: int) -> Gate:
	var gt := Gate.new()
	gt.name = "Gate%d" % g
	gt.rated = g
	var lh := Params.level_height()
	var depth := Params.rule("gate.passage.depth")
	var width := Params.lf("structure", "gate_opening_width")
	var post := Params.lf("structure", "gate_post")
	var open_h := Params.opening_height(g) * lh
	var top := maxf(open_h + Params.lf("structure", "gate_lintel") * lh, float(wall_levels) * lh)
	for side in [-1.0, 1.0]:
		Mats.mesh_instance(Mats.box(Vector3(post, top, depth)), _stone(), gt, Vector3(side * (width + post) * 0.5, top * 0.5, 0))
		_merlons_post(gt, side * (width + post) * 0.5, top, post, depth)
	var lintel_h := top - open_h
	Mats.mesh_instance(Mats.box(Vector3(width, lintel_h, depth)), _stone(), gt, Vector3(0, open_h + lintel_h * 0.5, 0))
	# the rated height G, as marks on the lintel: one mark per level
	for i in g:
		Mats.mesh_instance(Mats.box(Vector3(0.08, 0.08, 0.04)), _stone_dark(), gt,
				Vector3((float(i) - float(g - 1) * 0.5) * 0.16, open_h + lintel_h * 0.5, depth * 0.5 + 0.01))
	# door leaves, hinged on the posts, opening toward -Z (inside)
	var wood := Mats.cel(Params.lc("colours", "door"))
	var band := Mats.cel(Params.lc("colours", "metal"))
	for side in [-1.0, 1.0]:
		var hinge := Node3D.new()
		hinge.position = Vector3(side * width * 0.5, 0, -depth * 0.5 + 0.06)
		gt.add_child(hinge)
		var leaf_w := width * 0.5
		Mats.mesh_instance(Mats.box(Vector3(leaf_w, open_h, 0.08)), wood, hinge, Vector3(-side * leaf_w * 0.5, open_h * 0.5, 0))
		for j in 2:
			Mats.mesh_instance(Mats.box(Vector3(leaf_w, 0.05, 0.1)), band, hinge, Vector3(-side * leaf_w * 0.5, open_h * (0.25 + 0.5 * float(j)), 0))
		gt.leaves.append(hinge)
		gt.sides.append(side)
	gt.opening_height = open_h
	return gt


static func _merlons_post(parent: Node3D, x: float, top: float, post: float, depth: float) -> void:
	var lh := Params.level_height()
	Mats.mesh_instance(Mats.box(Vector3(post * 0.9, lh * 0.35, depth * 0.3)), _stone(), parent, Vector3(x, top + lh * 0.17, depth * 0.3))
	Mats.mesh_instance(Mats.box(Vector3(post * 0.9, lh * 0.35, depth * 0.3)), _stone(), parent, Vector3(x, top + lh * 0.17, -depth * 0.3))
