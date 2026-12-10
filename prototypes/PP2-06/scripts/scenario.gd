## The prototype's map: one enemy wall row with a gate and two towers on it, ground of several
## materials, and the player's camp to the south. The same map every time (no random numbers).
class_name Scenario
extends RefCounted


static func build() -> World:
	var w := World.new(int(Cfg.p("map", "size_x")), int(Cfg.p("map", "size_y")))
	var lmin := w.lmin
	for y in w.ny:
		for x in w.nx:
			var surface := _surface(x, y)
			var levels: Array = []
			for z in range(lmin, w.lmax + 1):
				levels.append(World.SOIL if z <= surface else World.OPEN)
			w.set_column(x, y, levels)
	# Stone: a deep layer under the west part of the enemy base, levels -7 and -6.
	for y in range(18, 31):
		for x in range(5, 17):
			for z in [-7, -6]:
				w.set_cube(x, y, z, World.STONE)
	# Stone: a ridge from level -7 up to -2 between the camp and the wall, east of the middle.
	for y in range(14, 20):
		for x in range(14, 18):
			for z in range(-7, -1):
				w.set_cube(x, y, z, World.STONE)
	# Stone: an outcrop that reaches the surface in the south-west.
	for y in range(9, 13):
		for x in range(3, 7):
			for z in range(-7, w.top(x, y) + 1):
				w.set_cube(x, y, z, World.STONE)
	# Metal ore: a pocket at levels -3 and -2.
	for y in range(15, 18):
		for x in range(22, 25):
			for z in [-3, -2]:
				w.set_cube(x, y, z, World.ORE)
	# Time crystal: one cube at level -4.
	w.set_cube(25, 20, -4, World.CRYSTAL)
	w.init_known()

	var row := int(Cfg.p("base", "wall_row"))
	var tside := Cfg.ri("tower.footprint.side")
	var tw := int(Cfg.p("base", "tower_west_x"))
	var te := int(Cfg.p("base", "tower_east_x"))
	var gx := int(Cfg.p("base", "gate_x"))
	var th := int(Cfg.p("base", "tower_height"))
	var wh := int(Cfg.p("base", "wall_height"))
	var gh := int(Cfg.p("base", "gate_height"))
	var thp := int(Cfg.p("proto", "tower_hit_points"))
	var ghp := int(Cfg.p("proto", "gate_hit_points"))
	var whp := wh * Cfg.ri("structure.wall.level_hit_points")
	w.add_structure("tower", "west tower", _square(tw, row - tside + 1, tside), th, thp)
	w.add_structure("tower", "east tower", _square(te, row - tside + 1, tside), th, thp)
	w.add_structure("gate", "gate", [Vector2i(gx, row)], gh, ghp)
	for x in w.nx:
		if (x >= tw and x < tw + tside) or (x >= te and x < te + tside) or x == gx:
			continue
		w.add_structure("wall", "wall cell %d" % x, [Vector2i(x, row)], wh, whp)
	return w


static func _square(x0: int, y0: int, side: int) -> Array:
	var out: Array = []
	for y in range(y0, y0 + side):
		for x in range(x0, x0 + side):
			out.append(Vector2i(x, y))
	return out


## Surface level of each column: level 0 with a low hill on the player's side.
static func _surface(x: int, y: int) -> int:
	var dx := x - 31
	var dy := y - 10
	var d2 := dx * dx + dy * dy
	if d2 <= 4:
		return 2
	if d2 <= 16:
		return 1
	return 0
