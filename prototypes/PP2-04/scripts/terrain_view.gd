## Draws the world: one mesh of smoothed ground per chunk, rebuilt on worker threads only
## where cubes changed; one water mesh per chunk; the textures that hold each cube's
## material and map state; and one face per level for level views (§3.2, §18.4, §18.5).
## It draws the world as the player knows it (§10.6: World.vmasks, vwmask, known), or as it
## is while key M (show_all) is on.
class_name TerrainView
extends Node3D

var world: World
var terrain_mat: ShaderMaterial
var water_mat: ShaderMaterial
var cap_mats: Array[ShaderMaterial] = []
var caps: Array[MeshInstance3D] = []
var chunk_nodes: Array[MeshInstance3D] = []
var water_nodes: Array[MeshInstance3D] = []
var cube_tex: Texture2DArray
var col_tex: ImageTexture

var _in_flight := {}       # chunk -> task id
var _redo := {}
var _results: Array = []
var _mutex := Mutex.new()
var _jobs_per_frame := 8
var _water_per_frame := 6

# Statistics for the benchmark and the report.
var build_usec := PackedInt64Array()    # worker time of each chunk rebuild after the start
var latency_usec := PackedInt64Array()  # time from the change to the new mesh on screen
var triangles := 0
var show_all := false


func setup(w: World) -> void:
	world = w
	_jobs_per_frame = int(Cfg.p("mesh", "jobs_per_frame"))
	_water_per_frame = int(Cfg.p("mesh", "water_rebuilds_per_frame"))
	terrain_mat = ShaderMaterial.new()
	terrain_mat.shader = load("res://shaders/terrain.gdshader")
	water_mat = ShaderMaterial.new()
	water_mat.shader = load("res://shaders/water.gdshader")
	_make_textures()
	for k in world.nch * world.nch:
		var mi := MeshInstance3D.new()
		mi.material_override = terrain_mat
		mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		add_child(mi)
		chunk_nodes.append(mi)
		var wi := MeshInstance3D.new()
		wi.material_override = water_mat
		wi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		add_child(wi)
		water_nodes.append(wi)
	var cap_shader: Shader = load("res://shaders/cap.gdshader")
	for c in world.levels:
		var m := ShaderMaterial.new()
		m.shader = cap_shader
		m.set_shader_parameter("layer", c)
		var plane := PlaneMesh.new()
		plane.size = Vector2(world.n, world.n)
		var mi := MeshInstance3D.new()
		mi.mesh = plane
		mi.material_override = m
		mi.position = Vector3(world.n * 0.5, (c + world.lmin + 1) * world.h + 0.002, world.n * 0.5)
		mi.visible = false
		mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		add_child(mi)
		caps.append(mi)
		cap_mats.append(m)
	for m in materials():
		m.set_shader_parameter("cube_tex", cube_tex)
		m.set_shader_parameter("column_tex", col_tex)
		m.set_shader_parameter("level_h", world.h)
		m.set_shader_parameter("level_min", world.lmin)
		m.set_shader_parameter("level_count", world.levels)
		m.set_shader_parameter("map_n", world.n)


func materials() -> Array[ShaderMaterial]:
	var out: Array[ShaderMaterial] = [terrain_mat, water_mat]
	out.append_array(cap_mats)
	return out


func _make_textures() -> void:
	var imgs: Array[Image] = []
	for c in world.levels:
		imgs.append(_layer_image(c))
	cube_tex = Texture2DArray.new()
	cube_tex.create_from_images(imgs)
	col_tex = ImageTexture.create_from_image(_col_image())
	world.dirty_layers.clear()
	world.cols_dirty = false


func _layer_image(c: int) -> Image:
	var src := world.cubes if show_all else world.known
	return Image.create_from_data(world.n, world.n, false, Image.FORMAT_R8,
		src.slice(c * world.nn, (c + 1) * world.nn))


func _col_image() -> Image:
	return Image.create_from_data(world.n, world.n, false, Image.FORMAT_RGBA8,
		world.cols_real if show_all else world.cols)


## The solid cubes the ground is drawn from.
func _draw_masks() -> PackedInt32Array:
	return world.masks if show_all else world.vmasks


## Key M: draws the world as it is (true) or as the player knows it (false); uploads every
## texture and rebuilds every chunk.
func set_show_all(on: bool) -> void:
	show_all = on
	for c in world.levels:
		cube_tex.update_layer(_layer_image(c), c)
	world.dirty_layers.clear()
	col_tex.update(_col_image())
	world.cols_dirty = false
	for k in _in_flight:
		WorkerThreadPool.wait_for_task_completion(_in_flight[k])
	_in_flight.clear()
	_redo.clear()
	_mutex.lock()
	_results.clear()
	_mutex.unlock()
	build_all()


## Builds every chunk at once on all worker threads and waits (start-up and pictures).
func build_all() -> int:
	var t0 := Time.get_ticks_usec()
	var snap := _draw_masks().duplicate()
	var count := world.nch * world.nch
	var out := []
	out.resize(count)
	var gid := WorkerThreadPool.add_group_task(_build_into.bind(snap, out), count, -1, true,
		"build chunks")
	WorkerThreadPool.wait_for_group_task_completion(gid)
	for k in count:
		_apply_terrain(k, out[k])
	for k in count:
		_apply_water(k)
	world.dirty_chunks.clear()
	world.dirty_water_chunks.clear()
	return Time.get_ticks_usec() - t0


func _build_into(k: int, snap: PackedInt32Array, out: Array) -> void:
	var a := _mesh_arrays(snap, k)
	_mutex.lock()
	out[k] = a
	_mutex.unlock()


func _mesh_arrays(snap: PackedInt32Array, k: int) -> Array:
	var m := ChunkMesher.new()
	m.build(snap, world.n, world.levels, world.lmin, world.h,
		(k % world.nch) * world.cs, (k / world.nch) * world.cs, world.cs)
	return m.arrays()


func _apply_terrain(k: int, arrays: Array) -> void:
	var node := chunk_nodes[k]
	if node.mesh != null:
		triangles -= node.mesh.get_meta("tris", 0)
	if arrays.is_empty():
		node.mesh = null
		return
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	var tris: int = arrays[Mesh.ARRAY_INDEX].size() / 3
	mesh.set_meta("tris", tris)
	triangles += tris
	node.mesh = mesh


func _apply_water(k: int) -> void:
	var arrays := world.water_arrays(k, show_all)
	if arrays.is_empty():
		water_nodes[k].mesh = null
		return
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	water_nodes[k].mesh = mesh


## A worker thread job: rebuilds one chunk from a copy of the masks.
func _job(k: int, snap: PackedInt32Array, t_change: int) -> void:
	var t0 := Time.get_ticks_usec()
	var arrays := _mesh_arrays(snap, k)
	var dt := Time.get_ticks_usec() - t0
	_mutex.lock()
	_results.append([k, arrays, dt, t_change])
	_mutex.unlock()


## Called once per frame: uploads changed textures, starts and applies chunk rebuilds,
## rebuilds changed water meshes.
func update() -> void:
	for c in world.dirty_layers:
		cube_tex.update_layer(_layer_image(c), c)
	world.dirty_layers.clear()
	if world.cols_dirty:
		col_tex.update(_col_image())
		world.cols_dirty = false

	# Start rebuilds of changed chunks. One copy of the masks serves all jobs of this frame.
	var started := 0
	var snap := PackedInt32Array()
	var now := Time.get_ticks_usec()
	for k in world.dirty_chunks.keys():
		if started >= _jobs_per_frame:
			break
		world.dirty_chunks.erase(k)
		if _in_flight.has(k):
			_redo[k] = true
			continue
		if snap.is_empty():
			snap = _draw_masks().duplicate()
		_in_flight[k] = WorkerThreadPool.add_task(_job.bind(k, snap, now), false, "chunk")
		started += 1

	_mutex.lock()
	var done := _results
	_results = []
	_mutex.unlock()
	for r in done:
		var k: int = r[0]
		WorkerThreadPool.wait_for_task_completion(_in_flight[k])
		_in_flight.erase(k)
		_apply_terrain(k, r[1])
		build_usec.append(r[2])
		latency_usec.append(Time.get_ticks_usec() - r[3])
		if _redo.has(k):
			_redo.erase(k)
			world.dirty_chunks[k] = true

	var wd := 0
	for k in world.dirty_water_chunks.keys():
		if wd >= _water_per_frame:
			break
		world.dirty_water_chunks.erase(k)
		_apply_water(k)
		wd += 1


func busy_chunks() -> int:
	return _in_flight.size() + world.dirty_chunks.size()
