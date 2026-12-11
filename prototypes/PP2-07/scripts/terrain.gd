# A piece of terrain in the style of §18.4: each cell has a level (§3.1) and a material;
# the ground is drawn smoothed (§3.2), its lightness states the cell's level in 15 even
# steps, and its material shows by surface pattern. Water is drawn clear over it.
class_name Terrain
extends Node3D

enum Mat { SOIL, STONE, ORE, CRYSTAL, EXCAVATED, RUBBLE, FERTILE, DEPLETED, MUD }
const MAT_NAMES := ["Soil", "Stone", "Metal ore", "Time crystal", "Excavated ground", "Rubble", "Fertile farmland", "Depleted farmland", "Mud"]

var x0 := 0
var z0 := 0
var w := 0
var d := 0
var levels: PackedInt32Array
var mats: PackedInt32Array
var ground_shader := preload("res://shaders/ground.gdshader")
var water_shader := preload("res://shaders/water.gdshader")
var water_materials: Array = []


func setup(x_min: int, z_min: int, width: int, depth: int) -> void:
	x0 = x_min
	z0 = z_min
	w = width
	d = depth
	levels.resize(w * d)
	mats.resize(w * d)
	levels.fill(0)
	mats.fill(Mat.SOIL)


func inside(i: int, j: int) -> bool:
	return i >= 0 and j >= 0 and i < w and j < d


func set_cell(x: int, z: int, level: int, mat: int = -1) -> void:
	var i := x - x0
	var j := z - z0
	if not inside(i, j):
		return
	var zmin := int(Params.rule("terrain.level.min"))
	var zmax := int(Params.rule("terrain.level.max"))
	levels[j * w + i] = clampi(level, zmin, zmax)
	if mat >= 0:
		mats[j * w + i] = mat


func level_at(x: int, z: int) -> int:
	var i := clampi(x - x0, 0, w - 1)
	var j := clampi(z - z0, 0, d - 1)
	return levels[j * w + i]


func set_mat(x: int, z: int, mat: int) -> void:
	var i := x - x0
	var j := z - z0
	if inside(i, j):
		mats[j * w + i] = mat


# Height of the ground at a cell corner: the mean of the four cells that share it, so
# the ground is drawn smoothed (§3.2).
func corner_height(ci: int, cj: int) -> float:
	var sum := 0.0
	for dj in [-1, 0]:
		for di in [-1, 0]:
			var i := clampi(ci + di, 0, w - 1)
			var j := clampi(cj + dj, 0, d - 1)
			sum += float(levels[j * w + i])
	return sum * 0.25 * Params.level_height()


func ground_height(x: float, z: float) -> float:
	var fx := x - float(x0)
	var fz := z - float(z0)
	var ci := int(floor(fx))
	var cj := int(floor(fz))
	var u := fx - float(ci)
	var v := fz - float(cj)
	var h00 := corner_height(ci, cj)
	var h10 := corner_height(ci + 1, cj)
	var h01 := corner_height(ci, cj + 1)
	var h11 := corner_height(ci + 1, cj + 1)
	return lerpf(lerpf(h00, h10, u), lerpf(h01, h11, u), v)


func _normal(ci: int, cj: int) -> Vector3:
	var hx := corner_height(ci + 1, cj) - corner_height(ci - 1, cj)
	var hz := corner_height(ci, cj + 1) - corner_height(ci, cj - 1)
	return Vector3(-hx, 2.0, -hz).normalized()


func build_mesh() -> void:
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	for j in d:
		for i in w:
			var lvl := levels[j * w + i]
			var l := Params.ground_lightness(lvl)
			var c := Color(l, l, l)   # sRGB; the renderer converts vertex colours to linear
			var mat := float(mats[j * w + i])
			var corners := [Vector2i(i, j), Vector2i(i + 1, j), Vector2i(i + 1, j + 1), Vector2i(i, j + 1)]
			var verts := []
			for k in 4:
				var cc: Vector2i = corners[k]
				verts.append(Vector3(float(x0 + cc.x), corner_height(cc.x, cc.y), float(z0 + cc.y)))
			for idx in [0, 1, 2, 0, 2, 3]:
				var cc2: Vector2i = corners[idx]
				st.set_color(c)
				st.set_uv2(Vector2(mat, 0))
				st.set_normal(_normal(cc2.x, cc2.y))
				st.add_vertex(verts[idx])
	var mesh := st.commit()
	var mi := MeshInstance3D.new()
	mi.mesh = mesh
	var sm := ShaderMaterial.new()
	sm.shader = ground_shader
	sm.set_shader_parameter("pattern_strength", Params.lf("ground", "pattern_strength"))
	mi.material_override = sm
	mi.name = "Ground"
	add_child(mi)


# A water surface over the rectangle of cells [x_a, x_b) x [z_a, z_b) at height y, with
# a visible flow direction (zero vector for standing water).
func add_water(x_a: int, z_a: int, x_b: int, z_b: int, y: float, flow: Vector2, speed: float) -> void:
	var pm := PlaneMesh.new()
	pm.size = Vector2(float(x_b - x_a), float(z_b - z_a))
	pm.subdivide_width = 1
	pm.subdivide_depth = 1
	var mi := MeshInstance3D.new()
	mi.mesh = pm
	mi.position = Vector3((x_a + x_b) * 0.5, y, (z_a + z_b) * 0.5)
	var sm := ShaderMaterial.new()
	sm.shader = water_shader
	sm.set_shader_parameter("clarity", Params.lf("water", "clarity"))
	sm.set_shader_parameter("flow_dir", flow.normalized() if flow.length() > 0.0 else Vector2.ZERO)
	sm.set_shader_parameter("flow_speed", speed)
	sm.set_shader_parameter("ripple_strength", Params.lf("water", "ripple_strength"))
	sm.set_shader_parameter("streak_strength", Params.lf("water", "streak_strength"))
	mi.material_override = sm
	mi.name = "Water"
	add_child(mi)
	water_materials.append(sm)
