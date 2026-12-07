# Loads one scene, draws it, and saves the picture of the main viewport as a PNG file.
#
# Run through tools/picture/render.sh. Direct use:
#   godot --path <project dir> --script <this file> -- <scene> <output.png> [frames]
#
# <scene> is a res:// path or a file path inside the project.
# Exit code 0: the PNG file was written. Exit code 1: it was not; the reason is printed.
extends SceneTree


func _initialize() -> void:
	_run.call_deferred()


func _run() -> void:
	var args := OS.get_cmdline_user_args()
	if args.size() < 2:
		_fail("usage: -- <scene> <output.png> [frames]")
		return
	var scene_path := args[0]
	var out_path := args[1]
	var frames := 4
	if args.size() >= 3:
		frames = maxi(1, int(args[2]))

	print("capture: display driver = ", DisplayServer.get_name(),
		", rendering method = ", RenderingServer.get_current_rendering_method(),
		", video adapter = ", RenderingServer.get_video_adapter_name())

	var packed := load(scene_path) as PackedScene
	if packed == null:
		_fail("cannot load scene: " + scene_path)
		return
	root.add_child(packed.instantiate())

	# The first frames after loading can be empty; draw several before reading the picture.
	for i in frames:
		await process_frame
	# The headless display driver never emits frame_post_draw, so waiting for it there
	# would never end.
	if DisplayServer.get_name() != "headless":
		await RenderingServer.frame_post_draw

	var texture := root.get_texture()
	var image: Image = null
	if texture != null:
		image = texture.get_image()
	if image == null or image.is_empty():
		_fail("the viewport returned no image (display driver " + DisplayServer.get_name() + ")")
		return

	var err := image.save_png(out_path)
	if err != OK:
		_fail("save_png failed with error %d for %s" % [err, out_path])
		return
	print("capture: wrote %s (%d x %d)" % [out_path, image.get_width(), image.get_height()])
	quit(0)


func _fail(message: String) -> void:
	printerr("capture: ERROR: ", message)
	quit(1)
