## Strategy camera: a point on the map, a turn angle, a tilt and a distance.
## Keys: W A S D or arrows move, Q E turn, R F tilt, mouse wheel or Page Up / Page Down zoom,
## middle mouse button drag turns and tilts, right mouse button drag moves.
class_name CameraRig
extends Node3D

var cam: Camera3D
var target := Vector3.ZERO
var yaw := 0.0
var pitch := 0.9
var dist := 150.0
var scripted := false        # the benchmark moves the camera
var follow: Node3D = null    # an excavator the camera follows (key Tab)
var map_n := 512

var _pan_speed := 1.2
var _rot_speed := 1.6
var _zoom_step := 1.15
var _min_d := 8.0
var _max_d := 900.0


func _ready() -> void:
	cam = Camera3D.new()
	cam.fov = 50.0
	cam.near = 0.3
	cam.far = 4000.0
	add_child(cam)
	_pan_speed = float(Cfg.p("camera", "pan_speed"))
	_rot_speed = float(Cfg.p("camera", "rotate_speed"))
	_zoom_step = float(Cfg.p("camera", "zoom_step"))
	_min_d = float(Cfg.p("camera", "min_distance"))
	_max_d = float(Cfg.p("camera", "max_distance"))
	target = Cfg.p("camera", "start_target")
	dist = float(Cfg.p("camera", "start_distance"))
	yaw = float(Cfg.p("camera", "start_yaw"))
	pitch = float(Cfg.p("camera", "start_pitch"))
	apply()


func set_view(t: Vector3, y: float, p: float, d: float) -> void:
	target = t
	yaw = y
	pitch = p
	dist = d
	apply()


func apply() -> void:
	pitch = clampf(pitch, 0.15, 1.5)
	dist = clampf(dist, _min_d, _max_d)
	target.x = clampf(target.x, -50.0, map_n + 50.0)
	target.z = clampf(target.z, -50.0, map_n + 50.0)
	var dir := Vector3(cos(pitch) * sin(yaw), sin(pitch), cos(pitch) * cos(yaw))
	cam.position = target + dir * dist
	cam.look_at(target, Vector3.UP)


func _process(delta: float) -> void:
	if scripted:
		return
	if follow != null:
		target = follow.position
	var mv := Vector2.ZERO
	if Input.is_physical_key_pressed(KEY_W) or Input.is_physical_key_pressed(KEY_UP):
		mv.y -= 1.0
	if Input.is_physical_key_pressed(KEY_S) or Input.is_physical_key_pressed(KEY_DOWN):
		mv.y += 1.0
	if Input.is_physical_key_pressed(KEY_A) or Input.is_physical_key_pressed(KEY_LEFT):
		mv.x -= 1.0
	if Input.is_physical_key_pressed(KEY_D) or Input.is_physical_key_pressed(KEY_RIGHT):
		mv.x += 1.0
	if mv != Vector2.ZERO:
		follow = null
		_pan(mv.normalized() * _pan_speed * dist * 0.6 * delta)
	if Input.is_physical_key_pressed(KEY_Q):
		yaw += _rot_speed * delta
	if Input.is_physical_key_pressed(KEY_E):
		yaw -= _rot_speed * delta
	if Input.is_physical_key_pressed(KEY_R):
		pitch += _rot_speed * 0.6 * delta
	if Input.is_physical_key_pressed(KEY_F):
		pitch -= _rot_speed * 0.6 * delta
	if Input.is_physical_key_pressed(KEY_PAGEUP):
		dist /= pow(_zoom_step, delta * 6.0)
	if Input.is_physical_key_pressed(KEY_PAGEDOWN):
		dist *= pow(_zoom_step, delta * 6.0)
	apply()


## Moves the target along the ground; mv.x to the right of the screen, mv.y toward the viewer.
func _pan(mv: Vector2) -> void:
	var right := Vector3(cos(yaw), 0.0, -sin(yaw))
	var back := Vector3(sin(yaw), 0.0, cos(yaw))
	target += right * mv.x + back * mv.y


func _unhandled_input(event: InputEvent) -> void:
	if scripted:
		return
	if event is InputEventMouseButton and event.pressed:
		if event.button_index == MOUSE_BUTTON_WHEEL_UP:
			dist /= _zoom_step
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			dist *= _zoom_step
	elif event is InputEventMouseMotion:
		if event.button_mask & MOUSE_BUTTON_MASK_MIDDLE:
			yaw -= event.relative.x * 0.006
			pitch += event.relative.y * 0.004
		elif event.button_mask & MOUSE_BUTTON_MASK_RIGHT:
			follow = null
			var k := dist / maxf(1.0, get_viewport().get_visible_rect().size.y) * 1.2
			_pan(Vector2(-event.relative.x, -event.relative.y) * k)
	apply()


## The ray under a screen point: origin and direction.
func ray(screen: Vector2) -> Array:
	return [cam.project_ray_origin(screen), cam.project_ray_normal(screen)]
