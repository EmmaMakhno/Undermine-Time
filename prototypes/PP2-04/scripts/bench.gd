## Benchmark of risk RT-05 (PLAN.md Part 1.3): the camera flies a fixed route for 60 s at
## 1920 x 1080 through every view while the excavators dig and water flows. The result file
## holds mean, 1% low and lowest frames per second, the same per part of the route, chunk
## rebuild times, and the processor, graphics card, memory and operating system as the
## program reads them (PLAN.md Part 0 item 12).
##
## Definitions: mean = frames / seconds; 1% low = 1 / (mean of the slowest 1% of frame times);
## lowest = 1 / (longest frame time). Vertical sync is off and the frame rate is not capped.
class_name Bench
extends RefCounted

# Route: start time in s, camera target, turn, tilt, distance, view at that time.
const ROUTE := [
	[0.0, Vector3(256, 0, 256), -0.6, 1.12, 610.0, "surface"],
	[8.0, Vector3(140, 0, 150), -0.5, 0.95, 110.0, "surface"],
	[14.0, Vector3(215, 0, 195), -0.5, 1.0, 95.0, "cut-3"],
	[22.0, Vector3(295, 0, 258), -0.4, 1.1, 85.0, "cut-3"],
	[28.0, Vector3(285, 0, 250), -0.2, 1.0, 110.0, "only"],
	[32.0, Vector3(230, 0, 210), 0.2, 1.05, 180.0, "all"],
	[36.0, Vector3(170, 0, 170), 0.5, 1.0, 200.0, "multi"],
	[42.0, Vector3(150, 0, 215), 0.4, 0.7, 75.0, "insight"],
	[48.0, Vector3(135, 0, 125), 0.2, 0.9, 60.0, "cut+3"],
	[54.0, Vector3(256, 0, 256), -0.6, 1.0, 480.0, "graded"],
	[60.0, Vector3(256, 0, 256), -0.6, 1.0, 480.0, "end"],
]

var main: Node
var seconds := 60.0
var warmup := 3.0
var t0_us := 0
var last_us := 0
var frames := PackedInt64Array()   # frame times in microseconds
var frame_part := PackedInt32Array()
var part := -1
var dug_at_start := 0
var builds_at_start := 0
var water_at_start := 0
var sight_at_start := 0
var sight_work_at_start := 0
var draw_calls := PackedInt64Array()
var primitives := PackedInt64Array()
var done := false
var started := false
var out_path := ""
var window_note := ""


func _init(m: Node) -> void:
	main = m
	seconds = float(Cfg.p("bench", "seconds"))
	warmup = float(Cfg.p("bench", "warmup_seconds"))
	var w := int(Cfg.p("bench", "width"))
	var h := int(Cfg.p("bench", "height"))
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	Engine.max_fps = 0
	var screen := DisplayServer.screen_get_size()
	if screen == Vector2i(w, h):
		DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_FULLSCREEN)
		window_note = "full screen on a %d x %d screen" % [screen.x, screen.y]
	else:
		DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED)
		DisplayServer.window_set_flag(DisplayServer.WINDOW_FLAG_BORDERLESS, true)
		DisplayServer.window_set_size(Vector2i(w, h))
		DisplayServer.window_set_position((screen - Vector2i(w, h)) / 2)
		window_note = "borderless window of %d x %d on a %d x %d screen" % [w, h, screen.x, screen.y]
	main.rig.scripted = true
	main._help.visible = false
	t0_us = Time.get_ticks_usec()
	last_us = t0_us
	_view("surface")


func process() -> void:
	if done:
		return
	var now := Time.get_ticks_usec()
	var t := (now - t0_us) / 1e6 - warmup
	if t >= 0.0:
		if not started:
			started = true
			dug_at_start = main.world.dug_count
			builds_at_start = main.terrain.build_usec.size()
			water_at_start = main.water_usec.size()
			sight_at_start = main.sight_usec.size()
			sight_work_at_start = main.sight_work_usec.size()
		else:
			frames.append(now - last_us)
			frame_part.append(part)
			draw_calls.append(int(Performance.get_monitor(Performance.RENDER_TOTAL_DRAW_CALLS_IN_FRAME)))
			primitives.append(int(Performance.get_monitor(Performance.RENDER_TOTAL_PRIMITIVES_IN_FRAME)))
	last_us = now
	var tt := clampf(t, 0.0, seconds)
	# Camera along the route, eased between points.
	var k := 0
	while k + 1 < ROUTE.size() - 1 and tt >= ROUTE[k + 1][0]:
		k += 1
	if k != part:
		part = k
		_view(ROUTE[k][5])
	var a: Array = ROUTE[k]
	var b: Array = ROUTE[k + 1]
	var f := smoothstep(0.0, 1.0, (tt - a[0]) / (b[0] - a[0]))
	main.rig.set_view(a[1].lerp(b[1], f), lerpf(a[2], b[2], f), lerpf(a[3], b[3], f),
		lerpf(a[4], b[4], f))
	if t >= seconds:
		done = true
		_finish()


func _view(name: String) -> void:
	var v: Views = main.views
	match name:
		"surface":
			v.see = 0
			v.style = Views.STYLE_FADED
			v.set_surface()
		"cut-3":
			v.style = Views.STYLE_FADED
			v.set_cut(-3)
		"only":
			v.style = Views.STYLE_ONLY
			v.apply()
		"all":
			v.style = Views.STYLE_ALL
			v.apply()
		"multi":
			v.style = Views.STYLE_FADED
			var lv: Array[int] = [-2, -3, -4]
			v.set_multi(lv)
		"insight":
			v.see = 1
			v.set_surface()
		"cut+3":
			v.see = 0
			v.set_cut(3)
		"graded":
			v.see = 0
			v.set_surface()


static func _stats(us: PackedInt64Array) -> Dictionary:
	if us.is_empty():
		return {"n": 0, "mean": 0.0, "low1": 0.0, "lowest": 0.0, "mean_ms": 0.0, "max_ms": 0.0}
	var sorted := us.duplicate()
	sorted.sort()
	var total := 0
	for v in us:
		total += v
	var k := maxi(1, int(ceil(us.size() * 0.01)))
	var slow := 0
	for i in range(sorted.size() - k, sorted.size()):
		slow += sorted[i]
	return {
		"n": us.size(),
		"mean": us.size() / (total / 1e6),
		"low1": 1e6 / (float(slow) / k),
		"lowest": 1e6 / float(sorted[-1]),
		"mean_ms": total / 1000.0 / us.size(),
		"max_ms": sorted[-1] / 1000.0,
	}


static func _usec_stats(us: PackedInt64Array) -> String:
	if us.is_empty():
		return "none"
	var sorted := us.duplicate()
	sorted.sort()
	var total := 0
	for v in us:
		total += v
	var p95 := sorted[mini(sorted.size() - 1, int(sorted.size() * 0.95))]
	return "%d, mean %.2f ms, median %.2f ms, 95th percentile %.2f ms, longest %.2f ms" % [
		us.size(), total / 1000.0 / us.size(), sorted[sorted.size() / 2] / 1000.0,
		p95 / 1000.0, sorted[-1] / 1000.0]


func _finish() -> void:
	var ft := frames
	var fp := frame_part
	var all := _stats(ft)
	var lines := PackedStringArray()
	lines.append("Undermine Time, prototype PP2-04, benchmark of risk RT-05")
	lines.append("Date (UTC): " + Time.get_datetime_string_from_system(true))
	lines.append("")
	lines.append("RESULT")
	lines.append("Frames per second, mean: %.1f" % all["mean"])
	lines.append("Frames per second, 1%% low: %.1f" % all["low1"])
	lines.append("Frames per second, lowest: %.1f" % all["lowest"])
	lines.append("Threshold of RT-05: 60 frames per second at 1920 x 1080. Mean %s, 1%% low %s." % [
		"reaches it" if all["mean"] >= 60.0 else "below it",
		"reaches it" if all["low1"] >= 60.0 else "below it"])
	lines.append("Frames: %d in %.1f s; mean frame time %.2f ms; longest %.2f ms" % [
		all["n"], seconds, all["mean_ms"], all["max_ms"]])
	var vp: Vector2 = main.get_viewport().get_visible_rect().size
	lines.append("Drawn size: %d x %d pixels (%s)" % [int(vp.x), int(vp.y), window_note])
	lines.append("")
	lines.append("PARTS OF THE ROUTE (start s, view, frames, mean, 1% low, lowest frames per second)")
	for k in ROUTE.size() - 1:
		var sub := PackedInt64Array()
		for i in ft.size():
			if fp[i] == k:
				sub.append(ft[i])
		var s := _stats(sub)
		lines.append("%5.1f  %-8s %6d  %7.1f  %7.1f  %7.1f" % [ROUTE[k][0], ROUTE[k][5], s["n"],
			s["mean"], s["low1"], s["lowest"]])
	lines.append("")
	lines.append("WORK DURING THE RUN")
	var t: TerrainView = main.terrain
	lines.append("Cubes excavated: %d (%.1f per second)" % [main.world.dug_count - dug_at_start,
		(main.world.dug_count - dug_at_start) / seconds])
	lines.append("Chunk rebuilds on worker threads (time per chunk): " + _usec_stats(t.build_usec.slice(builds_at_start)))
	lines.append("Time from a change to the rebuilt chunk on screen: " + _usec_stats(t.latency_usec.slice(builds_at_start)))
	lines.append("Water updates on a worker thread: " + _usec_stats(main.water_usec.slice(water_at_start)))
	lines.append("Sight searches on a worker thread: " + _usec_stats(main.sight_work_usec.slice(sight_work_at_start)))
	lines.append("Sight updates applied on the main thread: " + _usec_stats(main.sight_usec.slice(sight_at_start)))
	lines.append("Ground triangles at the end: %d; chunks: %d of %d x %d cells" % [t.triangles,
		main.world.nch * main.world.nch, main.world.cs, main.world.cs])
	var dc_total := 0
	var dc_max := 0
	for d in draw_calls:
		dc_total += d
		dc_max = maxi(dc_max, d)
	var pr_max := 0
	for p in primitives:
		pr_max = maxi(pr_max, p)
	lines.append("Draw calls per frame: mean %.0f, most %d; primitives per frame, most %d" % [
		float(dc_total) / maxi(1, draw_calls.size()), dc_max, pr_max])
	lines.append("Video memory used by Godot: %.1f MiB" % (Performance.get_monitor(Performance.RENDER_VIDEO_MEM_USED) / 1048576.0))
	lines.append("Memory used by Godot objects (static): %.1f MiB" % (OS.get_static_memory_usage() / 1048576.0))
	var rss := Measure._rss_kib()
	if rss > 0:
		lines.append("Resident memory of the process: %.1f MiB" % (rss / 1024.0))
	lines.append("Start-up: generation %.0f ms, first excavation and sight %.0f ms, all %d chunks built in %.0f ms" % [
		main.startup["generate_ms"], main.startup["pre_excavation_ms"], main.startup["chunks"],
		main.startup["build_all_ms"]])
	lines.append("")
	lines.append("MACHINE (read by the program)")
	lines.append_array(SysInfo.lines())
	var text := "\n".join(lines) + "\n"
	out_path = _write(text)
	print(text)
	print("Result file: ", out_path)
	var wait := 0.0 if OS.get_cmdline_user_args().has("--quit") else 15.0
	main.show_note("Benchmark finished.\nResult file:\n" + out_path + "\n\nThe program closes in %d s." % int(wait))
	await main.get_tree().create_timer(wait).timeout
	main.get_tree().quit()


func _write(text: String) -> String:
	var name := "terrain-view-bench-%s.txt" % Time.get_datetime_string_from_system(true).replace(":", "").replace("-", "").replace("T", "-")
	var candidates := PackedStringArray()
	for a in OS.get_cmdline_user_args():
		if a.begins_with("--bench-out="):
			candidates.append(a.substr(12))
	if OS.has_feature("template"):
		candidates.append(OS.get_executable_path().get_base_dir().path_join(name))
	candidates.append(ProjectSettings.globalize_path("user://").path_join(name))
	for path in candidates:
		var f := FileAccess.open(path, FileAccess.WRITE)
		if f != null:
			f.store_string(text)
			f.close()
			return path
	return "(could not write a result file)"
