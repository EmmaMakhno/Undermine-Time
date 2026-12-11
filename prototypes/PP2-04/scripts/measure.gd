## Timing without a window (godot --headless ... -- --measure --out=<file>): generation, the
## build of all chunks, and the rebuild of the chunks that one dug cube changes (RT-05:
## "rebuild the drawn ground as cubes change"). Single-threaded unless stated.
class_name Measure
extends RefCounted


static func run(main: Node, args: PackedStringArray) -> void:
	var out_path := ""
	var digs := 400
	for a in args:
		if a.begins_with("--out="):
			out_path = a.substr(6)
		if a.begins_with("--digs="):
			digs = int(a.substr(7))
	var lines := PackedStringArray()
	lines.append("PP2-04 measurement without a window, " + Time.get_datetime_string_from_system(true) + " UTC")
	lines.append("Godot " + Engine.get_version_info().get("string", "?") + "; processor " + OS.get_processor_name() + "; " + str(OS.get_processor_count()) + " logical processors")
	var rss0 := _rss_kib()

	var t0 := Time.get_ticks_usec()
	var world := World.new()
	world.generate()
	var gen_ms := (Time.get_ticks_usec() - t0) / 1000.0
	var exc := Excavators.new(world)
	t0 = Time.get_ticks_usec()
	exc.pre_run(int(Cfg.p("excavation", "pre_steps")), int(Cfg.rule("sight.worker.radius")))
	world.update_sight(exc.player_observers(), int(Cfg.rule("sight.worker.radius")))
	var pre_ms := (Time.get_ticks_usec() - t0) / 1000.0
	lines.append("Map: %d x %d cells, %d levels, %d cubes; chunks of %d x %d cells: %d" % [world.n, world.n,
		world.levels, world.nn * world.levels, world.cs, world.cs, world.nch * world.nch])
	lines.append("Generation (materials on worker threads): %.0f ms" % gen_ms)
	lines.append("Scripted excavation before the first frame, %d cubes, and sight: %.0f ms" % [world.dug_count, pre_ms])

	# Sight search (§10.6) for the player's excavators after the scripted excavation, repeated
	# on this thread; in the program it runs on a worker thread (review round 2, difference 1).
	var sight_per := PackedInt64Array()
	var in_sight := 0
	var r0 := int(Cfg.rule("sight.worker.radius"))
	for k in int(Cfg.p("measure", "sight_repeats")):
		var t1 := Time.get_ticks_usec()
		in_sight = world.compute_sight(world.masks, exc.player_observers(), r0).size()
		sight_per.append(Time.get_ticks_usec() - t1)
	lines.append("Sight search, one thread, %d cubes in sight: %s" % [in_sight, Bench._usec_stats(sight_per)])

	# Every chunk, one after another on this thread.
	var per := PackedInt64Array()
	var tris := 0
	var meshes := []
	t0 = Time.get_ticks_usec()
	for k in world.nch * world.nch:
		var t1 := Time.get_ticks_usec()
		var m := ChunkMesher.new()
		m.build(world.masks, world.n, world.levels, world.lmin, world.h,
			(k % world.nch) * world.cs, (k / world.nch) * world.cs, world.cs)
		var arr := m.arrays()
		per.append(Time.get_ticks_usec() - t1)
		if not arr.is_empty():
			tris += arr[Mesh.ARRAY_INDEX].size() / 3
			var mesh := ArrayMesh.new()
			mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arr)
			meshes.append(mesh)
	var all_ms := (Time.get_ticks_usec() - t0) / 1000.0
	lines.append("All chunks on one thread: %.0f ms; per chunk: %s" % [all_ms, Bench._usec_stats(per)])
	lines.append("Ground triangles: %d" % tris)

	# Every chunk on all worker threads, as at start-up.
	var tv := TerrainView.new()
	tv.world = world
	t0 = Time.get_ticks_usec()
	var snap := world.masks.duplicate()
	var outarr := []
	outarr.resize(world.nch * world.nch)
	var gid := WorkerThreadPool.add_group_task(tv._build_into.bind(snap, outarr), world.nch * world.nch, -1, true, "m")
	WorkerThreadPool.wait_for_group_task_completion(gid)
	lines.append("All chunks on worker threads: %.0f ms" % ((Time.get_ticks_usec() - t0) / 1000.0))
	tv.free()

	# One dug cube, then the chunks it changes, rebuilt on this thread.
	var rng := RandomNumberGenerator.new()
	rng.seed = 7
	var per_chunk := PackedInt64Array()
	var per_cube := PackedInt64Array()
	var chunks_per_cube := PackedInt64Array()
	var kinds := {"surface": 0, "underground": 0}
	var made := 0
	while made < digs:
		var x := rng.randi_range(8, world.n - 9)
		var z := rng.randi_range(8, world.n - 9)
		var top := world.top_index(x, z)
		var c := top
		var kind := "surface"
		if made % 2 == 1:
			c = rng.randi_range(maxi(0, top - 6), top - 2)
			kind = "underground"
			if c < 0 or not world.is_solid(x, z, c):
				continue
		world.dirty_chunks.clear()
		if not world.excavate(x, z, c):
			continue
		made += 1
		kinds[kind] += 1
		var sum := 0
		for k in world.dirty_chunks:
			var t1 := Time.get_ticks_usec()
			var m := ChunkMesher.new()
			m.build(world.masks, world.n, world.levels, world.lmin, world.h,
				(k % world.nch) * world.cs, (k / world.nch) * world.cs, world.cs)
			var arr := m.arrays()
			var mesh := ArrayMesh.new()
			if not arr.is_empty():
				mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arr)
			var dt := Time.get_ticks_usec() - t1
			per_chunk.append(dt)
			sum += dt
		per_cube.append(sum)
		chunks_per_cube.append(world.dirty_chunks.size())
	var cmax := 0
	var csum := 0
	for v in chunks_per_cube:
		cmax = maxi(cmax, v)
		csum += v
	lines.append("Dug cubes: %d (%d top cubes of a column, %d cubes under the ground surface)" % [made, kinds["surface"], kinds["underground"]])
	lines.append("Chunks changed per dug cube: mean %.2f, most %d" % [float(csum) / made, cmax])
	lines.append("Rebuild of one changed chunk (mesh arrays and ArrayMesh): " + Bench._usec_stats(per_chunk))
	lines.append("Rebuild of all chunks one dug cube changes: " + Bench._usec_stats(per_cube))

	lines.append("Memory used by Godot objects (static): %.1f MiB" % (OS.get_static_memory_usage() / 1048576.0))
	var rss1 := _rss_kib()
	if rss1 > 0:
		lines.append("Resident memory of the process: %.1f MiB (%.1f MiB before generation)" % [rss1 / 1024.0, rss0 / 1024.0])
	meshes.clear()
	var text := "\n".join(lines) + "\n"
	print(text)
	if out_path != "":
		var f := FileAccess.open(out_path, FileAccess.WRITE)
		f.store_string(text)
		f.close()
	main.get_tree().quit()


static func _rss_kib() -> int:
	var f := FileAccess.open("/proc/self/status", FileAccess.READ)
	if f == null:
		return -1
	while not f.eof_reached():
		var line := f.get_line()
		if line.begins_with("VmRSS:"):
			return int(line.split(":")[1].strip_edges().split(" ")[0])
	return -1
