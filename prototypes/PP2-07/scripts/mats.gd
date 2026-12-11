# Materials of the restrained cel shading of §18.1: lighting in hard bands (toon diffuse)
# and a dark outline drawn by an enlarged back-face copy of each part.
class_name Mats
extends RefCounted

static var _cache: Dictionary = {}


# A cel-shaded material of colour c. outline: draw the dark outline. Emission e (0 none).
static func cel(c: Color, outline: bool = true, emission: float = 0.0, rough: float = -1.0) -> StandardMaterial3D:
	var key := "%s|%s|%s|%s" % [c.to_html(), outline, emission, rough]
	if _cache.has(key):
		return _cache[key]
	var m := StandardMaterial3D.new()
	m.albedo_color = c
	m.diffuse_mode = BaseMaterial3D.DIFFUSE_TOON
	m.specular_mode = BaseMaterial3D.SPECULAR_DISABLED
	m.roughness = Params.lf("shading", "roughness") if rough < 0.0 else rough
	if emission > 0.0:
		m.emission_enabled = true
		m.emission = c
		m.emission_energy_multiplier = emission
	if outline:
		m.next_pass = outline_pass()
	_cache[key] = m
	return m


static func outline_pass() -> StandardMaterial3D:
	if _cache.has("outline"):
		return _cache["outline"]
	var o := StandardMaterial3D.new()
	o.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	o.albedo_color = Params.lc("colours", "outline")
	o.cull_mode = BaseMaterial3D.CULL_FRONT
	o.grow = true
	o.grow_amount = Params.lf("shading", "outline_width")
	_cache["outline"] = o
	return o


# A flat colour that lighting does not change, for symbols, so that their colour is exact.
static func flat(vertex_colours: bool = true) -> StandardMaterial3D:
	var key := "flat|%s" % vertex_colours
	if _cache.has(key):
		return _cache[key]
	var m := StandardMaterial3D.new()
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.vertex_color_use_as_albedo = vertex_colours
	m.vertex_color_is_srgb = true
	m.cull_mode = BaseMaterial3D.CULL_DISABLED
	_cache[key] = m
	return m


static func mesh_instance(mesh: Mesh, mat: Material, parent: Node3D, pos: Vector3 = Vector3.ZERO) -> MeshInstance3D:
	var mi := MeshInstance3D.new()
	mi.mesh = mesh
	mi.material_override = mat
	mi.position = pos
	parent.add_child(mi)
	return mi


static func box(size: Vector3) -> BoxMesh:
	var b := BoxMesh.new()
	b.size = size
	return b


static func sphere(r: float, rings: int = 8, segs: int = 14) -> SphereMesh:
	var s := SphereMesh.new()
	s.radius = r
	s.height = r * 2.0
	s.rings = rings
	s.radial_segments = segs
	return s


static func cylinder(r_top: float, r_bottom: float, h: float, segs: int = 12) -> CylinderMesh:
	var c := CylinderMesh.new()
	c.top_radius = r_top
	c.bottom_radius = r_bottom
	c.height = h
	c.radial_segments = segs
	c.rings = 1
	return c


static func capsule(r: float, h: float) -> CapsuleMesh:
	var c := CapsuleMesh.new()
	c.radius = r
	c.height = maxf(h, r * 2.0)
	c.radial_segments = 12
	c.rings = 4
	return c
