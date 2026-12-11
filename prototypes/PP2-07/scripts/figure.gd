# A unit's figure built from simple shapes by code and moved by computed motion:
# every joint angle is a function of time, no animation is drawn by hand.
# §18.2: soldier units, workers and mutants. The figure is built at height 1 and the
# root is scaled to the drawn height h(n) (§18.2) times the drawn height of a level (§3.2),
# so the head, the torso symbol and the equipment grow with the figure.
# The figure faces +Z.
class_name Figure
extends Node3D

enum Kind { SOLDIER, WORKER, MUTANT }

const MODES := ["idle", "walk", "fight", "die", "duck", "climb", "swim", "dig", "build", "carry"]
const WORKER_MODES := ["idle", "walk", "dig", "build", "carry", "climb", "swim", "die", "duck"]
const SOLDIER_MODES := ["idle", "walk", "fight", "die", "duck", "climb", "swim"]

var kind: int = Kind.SOLDIER
var m := 0   # Melee soldiers
var g := 0   # Magic soldiers
var r := 0   # Ranged soldiers
var player_colour := Color.BLUE
var mode := "idle"           # the figure's own mode
var override_mode := ""      # set by the showcase for all figures; "" keeps the own mode
var phase := 0.0             # time offset of this figure's motion, seconds
var walk_speed_factor := 1.0 # 1 = normal speed; lower while ducking (§5.5)
var height_cells := 1.0      # drawn height in cells

# joints
var body: Node3D
var hips: Node3D
var torso: Node3D
var neck: Node3D
var sh_l: Node3D
var sh_r: Node3D
var el_l: Node3D
var el_r: Node3D
var hand_l: Node3D
var hand_r: Node3D
var hip_l: Node3D
var hip_r: Node3D
var kn_l: Node3D
var kn_r: Node3D

# equipment
var whip: Array = []        # pivots of whip segments
var whip_seg_meshes: Array = []
var bow: Node3D
var nocked_arrow: Node3D
var staff: Node3D
var staff_orb: Node3D
var float_orb: Node3D
var pick: Node3D
var hammer: Node3D
var load_block: Node3D
var work_block: Node3D
var ladder: Node3D
var ladder_rungs: Node3D
var projectile: MeshInstance3D
var dirt: Array = []

var _attacks: Array = []    # "melee", "magic", "ranged" in the order of strikes
var _broad := 1.0
var _p: Dictionary = {}     # body proportions from look.cfg


func _b(key: String) -> float:
	return Params.lf("body", key)


func setup_soldier(melee: int, magic: int, ranged: int, colour: Color) -> Figure:
	kind = Kind.SOLDIER
	m = melee
	g = magic
	r = ranged
	player_colour = colour
	_build()
	return self


func setup_worker(colour: Color) -> Figure:
	kind = Kind.WORKER
	player_colour = colour
	_build()
	return self


func setup_mutant(soldiers: int) -> Figure:
	kind = Kind.MUTANT
	m = soldiers
	_build()
	return self


func soldiers() -> int:
	return m + g + r


# Drawn height in levels: h(n) for soldier units (§18.2); a worker is drawn as a
# 1-soldier figure (question PP2-07-Q2); a mutant at twice the 6-soldier height.
func height_levels() -> float:
	match kind:
		Kind.MUTANT:
			return Params.rule("figure.mutant.height_factor") * Params.rule("figure.largest.height")
		Kind.WORKER:
			return Params.figure_height(1)
	return Params.figure_height(soldiers())


func _build() -> void:
	height_cells = height_levels() * Params.level_height()
	scale = Vector3.ONE * height_cells
	var n := maxi(1, soldiers())
	if kind == Kind.SOLDIER:
		_broad = 1.0 + _b("melee_broad") * float(m) / float(n) - _b("ranged_narrow") * float(r) / float(n)
		for t in ["melee", "magic", "ranged"]:
			if (t == "melee" and m > 0) or (t == "magic" and g > 0) or (t == "ranged" and r > 0):
				_attacks.append(t)
	elif kind == Kind.MUTANT:
		_broad = 1.0 + _b("mutant_broad")
	else:
		_broad = 1.0 - _b("worker_narrow")

	var skin := Params.lc("colours", "skin")
	var sleeve := player_colour
	var tunic := Params.lc("colours", "torso")
	var dark := Params.lc("colours", "boots")
	if kind == Kind.WORKER:
		tunic = Params.lc("colours", "worker_tunic")
	if kind == Kind.MUTANT:
		skin = Params.lc("colours", "mutant_skin")
		sleeve = skin
		tunic = skin
		dark = skin

	var foot_h := _b("foot_height")
	var shin := _b("shin")
	var thigh := _b("thigh")
	var hip_y := foot_h + shin + thigh
	var torso_h := _b("torso_height")
	var torso_w := _b("torso_width") * _broad
	var torso_d := _b("torso_depth") * lerpf(1.0, _broad, 0.5)
	var limb := _b("limb_radius") * lerpf(1.0, _broad, 0.7)
	var head_frac := Params.rule("figure.head.height_fraction")
	var head_r := head_frac * 0.5
	var neck_h := 1.0 - head_frac - hip_y - torso_h

	body = Node3D.new()
	add_child(body)
	hips = Node3D.new()
	hips.position.y = hip_y
	body.add_child(hips)
	Mats.mesh_instance(Mats.box(Vector3(torso_w * _b("pelvis_width"), _b("pelvis_height"), torso_d)), Mats.cel(dark if kind != Kind.MUTANT else skin), hips)

	torso = Node3D.new()
	hips.add_child(torso)
	var torso_mesh := Mats.box(Vector3(torso_w, torso_h, torso_d))
	Mats.mesh_instance(torso_mesh, Mats.cel(tunic), torso, Vector3(0, torso_h * 0.5, 0))
	# shoulders rounded
	var shoulder_r := limb * _b("shoulder_scale")
	for side in [-1.0, 1.0]:
		Mats.mesh_instance(Mats.sphere(shoulder_r), Mats.cel(sleeve), torso,
				Vector3(side * (torso_w * 0.5), torso_h - shoulder_r * 0.6, 0))

	# torso symbol, front and back (§18.2); workers and mutants carry none
	if kind == Kind.SOLDIER:
		var size := minf(torso_w, torso_h) * _b("symbol_fill")
		var sm := TypeSymbol.mesh(m, g, r, size, _b("symbol_outline"), Params.lc("colours", "outline"))
		var front := Mats.mesh_instance(sm, Mats.flat(), torso, Vector3(0, torso_h * 0.5, torso_d * 0.5 + _b("symbol_gap")))
		front.name = "SymbolFront"
		var back := Mats.mesh_instance(sm, Mats.flat(), torso, Vector3(0, torso_h * 0.5, -torso_d * 0.5 - _b("symbol_gap")))
		back.rotation.y = PI
		back.name = "SymbolBack"
		if m > 0:
			# heavy shoulder plates for the broad Melee silhouette (§18.2)
			for side in [-1.0, 1.0]:
				var plate := Mats.mesh_instance(Mats.sphere(shoulder_r * _b("plate_scale"), 6, 10),
						Mats.cel(Params.lc("colours", "metal")), torso,
						Vector3(side * (torso_w * 0.5 + shoulder_r * 0.2), torso_h - shoulder_r * 0.2, 0))
				plate.scale = Vector3(1.0, _b("plate_flatten"), 1.0)

	# neck and head
	neck = Node3D.new()
	neck.position.y = torso_h
	torso.add_child(neck)
	Mats.mesh_instance(Mats.cylinder(limb, limb, neck_h + head_r * 0.4), Mats.cel(skin), neck, Vector3(0, neck_h * 0.5, 0))
	var head := Mats.mesh_instance(Mats.sphere(head_r, 10, 16), Mats.cel(skin), neck, Vector3(0, neck_h + head_r, 0))
	head.name = "Head"
	if kind != Kind.MUTANT:
		var eye_c := Params.lc("colours", "outline")
		for side in [-1.0, 1.0]:
			Mats.mesh_instance(Mats.sphere(head_r * _b("eye_size"), 4, 6), Mats.cel(eye_c, false), neck,
					Vector3(side * head_r * 0.38, neck_h + head_r * 1.1, head_r * 0.88))
	_build_headgear(neck_h, head_r)

	# arms: player-coloured sleeves (§18.2), skin hands
	var ua := _b("upper_arm")
	var la := _b("lower_arm")
	var arm_x := torso_w * 0.5 + limb * 0.9
	var sh_y := torso_h - shoulder_r * 0.6
	var arms := []
	for side in [-1.0, 1.0]:
		var sh := Node3D.new()
		sh.position = Vector3(side * arm_x, sh_y, 0)
		torso.add_child(sh)
		Mats.mesh_instance(Mats.capsule(limb, ua + limb), Mats.cel(sleeve), sh, Vector3(0, -ua * 0.5, 0))
		var el := Node3D.new()
		el.position.y = -ua
		sh.add_child(el)
		Mats.mesh_instance(Mats.capsule(limb * _b("forearm_taper"), la + limb), Mats.cel(sleeve), el, Vector3(0, -la * 0.5, 0))
		var hd := Node3D.new()
		hd.position.y = -la
		el.add_child(hd)
		Mats.mesh_instance(Mats.sphere(limb * _b("hand_scale")), Mats.cel(skin), hd)
		arms.append([sh, el, hd])
	sh_l = arms[0][0]; el_l = arms[0][1]; hand_l = arms[0][2]
	sh_r = arms[1][0]; el_r = arms[1][1]; hand_r = arms[1][2]

	# legs: player-coloured sleeves, dark boots
	var legs := []
	for side in [-1.0, 1.0]:
		var hp := Node3D.new()
		hp.position = Vector3(side * torso_w * _b("leg_spread"), 0, 0)
		hips.add_child(hp)
		Mats.mesh_instance(Mats.capsule(limb * _b("thigh_scale"), thigh + limb), Mats.cel(sleeve), hp, Vector3(0, -thigh * 0.5, 0))
		var kn := Node3D.new()
		kn.position.y = -thigh
		hp.add_child(kn)
		Mats.mesh_instance(Mats.capsule(limb, shin + limb), Mats.cel(sleeve), kn, Vector3(0, -shin * 0.5, 0))
		Mats.mesh_instance(Mats.box(Vector3(limb * 2.2, foot_h, _b("foot_length"))), Mats.cel(dark), kn,
				Vector3(0, -shin - foot_h * 0.5, _b("foot_length") * 0.25))
		legs.append([hp, kn])
	hip_l = legs[0][0]; kn_l = legs[0][1]
	hip_r = legs[1][0]; kn_r = legs[1][1]

	if kind == Kind.MUTANT:
		_build_mutant_lumps(torso_w, torso_h, torso_d, limb)
	_build_equipment(torso_w, torso_h, torso_d)
	_build_props()


func _build_headgear(neck_h: float, head_r: float) -> void:
	var top := neck_h + head_r * 2.0
	if kind == Kind.WORKER:
		# a flat cap with a brim: workers are visibly distinct from soldiers (§18.2)
		var cap_c := Params.lc("colours", "worker_cap")
		Mats.mesh_instance(Mats.cylinder(head_r * 1.02, head_r * 1.05, head_r * 0.45), Mats.cel(cap_c), neck,
				Vector3(0, top - head_r * 0.3, 0))
		Mats.mesh_instance(Mats.box(Vector3(head_r * 1.6, head_r * 0.08, head_r * 0.9)), Mats.cel(cap_c), neck,
				Vector3(0, top - head_r * 0.5, head_r * 0.85))
	elif kind == Kind.SOLDIER and g > 0:
		# Magic: a distinctive pointed headpiece (§18.2)
		var hat_c := Params.lc("colours", "hat")
		Mats.mesh_instance(Mats.cylinder(head_r * 1.7, head_r * 1.7, head_r * 0.08, 16), Mats.cel(hat_c), neck,
				Vector3(0, top - head_r * 0.55, 0))
		var cone := Mats.mesh_instance(Mats.cylinder(0.0, head_r * 1.0, _b("hat_height"), 12), Mats.cel(hat_c), neck,
				Vector3(0, top - head_r * 0.55 + _b("hat_height") * 0.5, 0))
		cone.rotation.x = -_b("hat_tilt")
	elif kind == Kind.SOLDIER and m > 0:
		# Melee: a rounded helmet
		var helm := Mats.mesh_instance(Mats.sphere(head_r * 1.08, 6, 14), Mats.cel(Params.lc("colours", "metal")), neck,
				Vector3(0, neck_h + head_r * 1.55, -head_r * 0.12))
		helm.scale = Vector3(1, 0.5, 1)
	elif kind == Kind.SOLDIER and r > 0:
		# Ranged: a hood
		var hood := Mats.mesh_instance(Mats.sphere(head_r * 1.1, 6, 14), Mats.cel(Params.lc("colours", "hood")), neck,
				Vector3(0, neck_h + head_r * 1.1, -head_r * 0.25))
		hood.scale = Vector3(1, 0.95, 1)


func _build_mutant_lumps(torso_w: float, torso_h: float, torso_d: float, limb: float) -> void:
	# §18.2: deformed, bristling with veins and lumps; positions from a fixed seed
	var rng := RandomNumberGenerator.new()
	rng.seed = int(Params.lf("mutant", "seed"))
	var skin := Params.lc("colours", "mutant_skin")
	var vein := Params.lc("colours", "mutant_vein")
	var lumps := int(Params.lf("mutant", "lumps"))
	for i in lumps:
		var p := Vector3(rng.randf_range(-0.5, 0.5) * torso_w, rng.randf_range(0.1, 0.95) * torso_h,
				(1.0 if rng.randf() < 0.6 else -1.0) * torso_d * 0.45)
		Mats.mesh_instance(Mats.sphere(limb * rng.randf_range(0.5, 1.3), 5, 8), Mats.cel(skin.darkened(rng.randf_range(0.0, 0.15))), torso, p)
	for i in int(Params.lf("mutant", "veins")):
		var v := Mats.mesh_instance(Mats.cylinder(limb * 0.12, limb * 0.12, torso_h * rng.randf_range(0.3, 0.6), 5),
				Mats.cel(vein, false), torso,
				Vector3(rng.randf_range(-0.45, 0.45) * torso_w, rng.randf_range(0.3, 0.7) * torso_h, torso_d * 0.51))
		v.rotation.z = rng.randf_range(-0.7, 0.7)
	# one shoulder larger than the other, hunched
	var big := Mats.mesh_instance(Mats.sphere(limb * 2.2, 6, 10), Mats.cel(skin), torso, Vector3(torso_w * 0.45, torso_h * 0.92, -torso_d * 0.1))
	big.name = "Hump"


func _build_equipment(torso_w: float, torso_h: float, torso_d: float) -> void:
	var leather := Params.lc("colours", "leather")
	var wood := Params.lc("colours", "wood")
	if kind == Kind.SOLDIER and m > 0:
		# Melee: a long whip in the right hand (§18.2)
		Mats.mesh_instance(Mats.cylinder(_b("whip_handle_r"), _b("whip_handle_r"), _b("whip_handle_len")), Mats.cel(Params.lc("colours", "boots")), hand_r, Vector3(0, 0, 0))
		var segs := int(_b("whip_segments"))
		var parent: Node3D = hand_r
		for i in segs:
			var pv := Node3D.new()
			parent.add_child(pv)
			if i == 0:
				pv.position.y = -_b("whip_handle_len") * 0.5
			var rad := _b("whip_radius") * lerpf(1.0, 0.4, float(i) / float(segs))
			var mi := Mats.mesh_instance(Mats.cylinder(rad, rad, 1.0, 6), Mats.cel(leather, false), pv)
			whip.append(pv)
			whip_seg_meshes.append(mi)
			parent = pv
	if kind == Kind.SOLDIER and r > 0:
		# Ranged: a visible bow in the left hand and a quiver on the back (§18.2)
		bow = Node3D.new()
		hand_l.add_child(bow)
		var arc := _b("bow_half_angle")
		var radius := _b("bow_radius")
		var pieces := 8
		for i in pieces:
			var a0 := -arc + 2.0 * arc * float(i) / float(pieces)
			var a1 := -arc + 2.0 * arc * float(i + 1) / float(pieces)
			var p0 := Vector3(0, -radius * cos(a0) + radius, radius * sin(a0))
			var p1 := Vector3(0, -radius * cos(a1) + radius, radius * sin(a1))
			var seg := Mats.mesh_instance(Mats.cylinder(_b("bow_thickness"), _b("bow_thickness"), p0.distance_to(p1) * 1.05, 6), Mats.cel(wood), bow, (p0 + p1) * 0.5)
			seg.basis = Basis.looking_at(p1 - p0, Vector3.RIGHT) * Basis(Vector3.RIGHT, PI * 0.5)
		var string_len := 2.0 * radius * sin(arc)
		var y_end := -radius * cos(arc) + radius
		Mats.mesh_instance(Mats.cylinder(_b("bow_string"), _b("bow_string"), string_len, 4), Mats.cel(Params.lc("colours", "string"), false), bow, Vector3(0, y_end, 0)).rotation.x = PI * 0.5
		nocked_arrow = _arrow_mesh()
		bow.add_child(nocked_arrow)
		nocked_arrow.visible = false
		var quiver := Node3D.new()
		quiver.position = Vector3(torso_w * 0.2, torso_h * 0.6, -torso_d * 0.5 - _b("quiver_r"))
		quiver.rotation.z = -0.35
		torso.add_child(quiver)
		Mats.mesh_instance(Mats.cylinder(_b("quiver_r"), _b("quiver_r") * 0.8, _b("quiver_len")), Mats.cel(leather), quiver)
		for i in 3:
			Mats.mesh_instance(Mats.cylinder(_b("bow_string") * 1.5, _b("bow_string") * 1.5, _b("quiver_len") * 0.4, 4), Mats.cel(Params.lc("colours", "fletching"), false), quiver,
					Vector3((float(i) - 1.0) * _b("quiver_r") * 0.5, _b("quiver_len") * 0.6, 0))
	if kind == Kind.SOLDIER and g > 0:
		var energy := Params.lc("colours", "energy")
		if m == 0:
			# Magic: a staff with a glowing head in the right hand (§18.2)
			staff = Node3D.new()
			hand_r.add_child(staff)
			Mats.mesh_instance(Mats.cylinder(_b("staff_r"), _b("staff_r"), _b("staff_len")), Mats.cel(wood), staff).rotation.x = PI * 0.5
			staff_orb = Mats.mesh_instance(Mats.sphere(_b("orb_r")), Mats.cel(energy, false, Params.lf("shading", "energy_glow")), staff, Vector3(0, 0, _b("staff_len") * 0.5))
		else:
			# the right hand holds the whip: the energy floats over the left shoulder
			float_orb = Mats.mesh_instance(Mats.sphere(_b("orb_r")), Mats.cel(energy, false, Params.lf("shading", "energy_glow")), torso,
					Vector3(-torso_w * 0.75, torso_h * 1.25, 0))
	if kind == Kind.WORKER:
		pick = _tool_mesh(Params.lc("colours", "metal"), true)
		hand_r.add_child(pick)
		hammer = _tool_mesh(Params.lc("colours", "metal"), false)
		hand_r.add_child(hammer)
		load_block = Mats.mesh_instance(Mats.box(Vector3.ONE * _b("load_size")), Mats.cel(Color.from_hsv(0, 0, Params.ground_lightness(0))), body,
				Vector3(0, _b("load_height"), _b("load_forward")))


func _tool_mesh(head_c: Color, is_pick: bool) -> Node3D:
	var t := Node3D.new()
	var handle := _b("tool_handle")
	Mats.mesh_instance(Mats.cylinder(_b("staff_r"), _b("staff_r"), handle), Mats.cel(Params.lc("colours", "wood")), t, Vector3(0, -handle * 0.4, 0))
	if is_pick:
		var head := Mats.mesh_instance(Mats.cylinder(0.0, _b("staff_r") * 2.0, _b("pick_head")), Mats.cel(head_c), t, Vector3(0, -handle * 0.9, _b("pick_head") * 0.5))
		head.rotation.x = PI * 0.5
		var back := Mats.mesh_instance(Mats.cylinder(0.0, _b("staff_r") * 2.0, _b("pick_head") * 0.6), Mats.cel(head_c), t, Vector3(0, -handle * 0.9, -_b("pick_head") * 0.3))
		back.rotation.x = -PI * 0.5
	else:
		Mats.mesh_instance(Mats.box(Vector3(_b("staff_r") * 3.0, _b("staff_r") * 3.0, _b("pick_head") * 0.6)), Mats.cel(head_c), t, Vector3(0, -handle * 0.9, 0))
	return t


func _arrow_mesh() -> Node3D:
	var a := Node3D.new()
	var len := _b("arrow_len")
	Mats.mesh_instance(Mats.cylinder(_b("bow_string") * 1.6, _b("bow_string") * 1.6, len, 4), Mats.cel(Params.lc("colours", "wood"), false), a, Vector3(0, 0, len * 0.5)).rotation.x = PI * 0.5
	Mats.mesh_instance(Mats.cylinder(0.0, _b("bow_string") * 5.0, len * 0.12, 6), Mats.cel(Params.lc("colours", "metal"), false), a, Vector3(0, 0, len)).rotation.x = PI * 0.5
	return a


func _build_props() -> void:
	# projectile of ranged and magic strikes, and the lash target point
	projectile = MeshInstance3D.new()
	add_child(projectile)
	projectile.visible = false
	# dirt thrown by digging
	if kind == Kind.WORKER:
		var dirt_c := Color.from_hsv(0, 0, Params.ground_lightness(0) * 0.8)
		for i in int(Params.lf("anim", "dirt_pieces")):
			var d := Mats.mesh_instance(Mats.box(Vector3.ONE * _b("dirt_size")), Mats.cel(dirt_c, false), self)
			d.visible = false
			dirt.append(d)
		work_block = Mats.mesh_instance(Mats.box(Vector3(0.35, 0.18, 0.25)), Mats.cel(Params.lc("colours", "stone")), self, Vector3(0, 0.09, 0.42))
	# ladder for the climb movement (a prop: §5.6 ladders are converted siege brutes)
	ladder = Node3D.new()
	ladder.position = Vector3(0, 0, _b("ladder_gap"))
	add_child(ladder)
	ladder_rungs = Node3D.new()
	ladder.add_child(ladder_rungs)
	var wood := Mats.cel(Params.lc("colours", "wood"))
	var lh := _b("ladder_height")
	for side in [-1.0, 1.0]:
		Mats.mesh_instance(Mats.box(Vector3(0.04, lh, 0.04)), wood, ladder, Vector3(side * _b("ladder_width") * 0.5, lh * 0.5, 0))
	var step := _b("ladder_rung_step")
	var count := int(lh / step) + 2
	for i in count:
		Mats.mesh_instance(Mats.box(Vector3(_b("ladder_width"), 0.03, 0.03)), wood, ladder_rungs, Vector3(0, float(i) * step, 0))
	ladder.visible = false


func current_mode() -> String:
	var md := mode if override_mode == "" else override_mode
	var allowed: Array = SOLDIER_MODES
	if kind == Kind.WORKER:
		allowed = WORKER_MODES
	elif kind == Kind.MUTANT:
		allowed = ["idle", "walk", "die"]
	if not allowed.has(md):
		return "idle"
	return md


# ---------------------------------------------------------------- motion

func _reset_pose() -> void:
	for n in [body, hips, torso, neck, sh_l, sh_r, el_l, el_r, hand_l, hand_r, hip_l, hip_r, kn_l, kn_r]:
		n.rotation = Vector3.ZERO
	body.position = Vector3.ZERO
	hips.position.y = _b("foot_height") + _b("shin") + _b("thigh")
	# arms hang slightly away from the body, wider for broad figures
	sh_l.rotation.z = -_b("arm_out") * _broad
	sh_r.rotation.z = _b("arm_out") * _broad
	projectile.visible = false
	ladder.visible = false
	if nocked_arrow:
		nocked_arrow.visible = false
	if bow:
		# the bow is held upright in front of the body
		el_l.rotation.x = -_b("bow_rest_elbow")
	if staff:
		el_r.rotation.x = -_b("staff_rest_elbow")
		staff_orb.scale = Vector3.ONE
	if pick:
		pick.visible = false
		hammer.visible = false
		load_block.visible = false
		work_block.visible = false
		for d in dirt:
			d.visible = false
	for i in whip.size():
		var pv: Node3D = whip[i]
		pv.rotation = Vector3.ZERO
	if float_orb:
		float_orb.scale = Vector3.ONE


# Sets the pose for time t (seconds). Called every frame by the showcase.
func pose(t: float) -> void:
	var tt := t + phase
	_reset_pose()
	var md := current_mode()
	match md:
		"idle":
			_idle(tt)
		"walk":
			_walk(tt, 1.0)
		"fight":
			_fight(tt)
		"die":
			_die(tt)
		"duck":
			_duck(tt)
		"climb":
			_climb(tt)
		"swim":
			_swim(tt)
		"dig":
			_dig(tt)
		"build":
			_build_motion(tt)
		"carry":
			_carry(tt)
	if md != "fight":
		_whip_rest(tt)
	if pick and md == "idle":
		pick.visible = true


func _idle(t: float) -> void:
	var w := sin(t * TAU / Params.lf("anim", "idle_period"))
	torso.rotation.x = w * Params.lf("anim", "idle_breath")
	sh_l.rotation.x = -w * Params.lf("anim", "idle_breath")
	sh_r.rotation.x = w * Params.lf("anim", "idle_breath")
	if kind == Kind.MUTANT:
		torso.rotation.x = Params.lf("mutant", "hunch") + w * Params.lf("anim", "idle_breath") * 3.0
		neck.rotation.z = Params.lf("mutant", "head_tilt")


# Walk cycle. The stride follows from the leg length; the cycle time from the stride and
# the speed of units (unit.move.speed, §10.2), so the feet do not slide.
func _walk_cycle_time() -> float:
	var leg := _b("thigh") + _b("shin")
	var stride := 2.0 * leg * sin(Params.lf("anim", "walk_swing")) * height_cells
	return 2.0 * stride / (Params.rule("unit.move.speed") * walk_speed_factor)


func _walk(t: float, amount: float) -> void:
	var p := t / _walk_cycle_time() * TAU
	var swing := Params.lf("anim", "walk_swing") * amount
	hip_l.rotation.x = -sin(p) * swing
	hip_r.rotation.x = sin(p) * swing
	kn_l.rotation.x = maxf(0.0, sin(p + PI * 0.5)) * Params.lf("anim", "walk_knee") * amount
	kn_r.rotation.x = maxf(0.0, sin(p - PI * 0.5)) * Params.lf("anim", "walk_knee") * amount
	if not bow:
		sh_l.rotation.x = sin(p) * Params.lf("anim", "walk_arm") * amount
	sh_r.rotation.x = -sin(p) * Params.lf("anim", "walk_arm") * amount
	el_r.rotation.x = minf(el_r.rotation.x, -Params.lf("anim", "walk_elbow"))
	body.position.y = absf(cos(p)) * Params.lf("anim", "walk_bob") * amount
	torso.rotation.x = Params.lf("anim", "walk_lean")
	torso.rotation.y = sin(p) * Params.lf("anim", "walk_twist")


func _strike_phase(t: float) -> Array:
	# §10.2: each attack is a row of strikes; a strike lasts t_strike and the next starts
	# t_hit after the start of the one before. The hit lands when the strike ends.
	var t_hit := Params.rule("soldier.hit.interval")
	var t_strike := Params.rule("soldier.strike.time")
	var k := int(floor(t / t_hit))
	var into := t - float(k) * t_hit
	var s := into / t_strike   # 0..1 during the strike, >1 after the hit
	return [k, s, (into - t_strike) / (t_hit - t_strike)]


func _range_norm() -> float:
	# §10.2: R_attack(n) = 4.6 + 0.4 n cells, in units of the figure's height
	var n := float(maxi(1, soldiers()))
	return (Params.rule("unit.range.base") + Params.rule("unit.range.per_soldier") * n) / height_cells


func _fight(t: float) -> void:
	var sp := _strike_phase(t)
	var k: int = sp[0]
	var s: float = sp[1]
	var after: float = sp[2]
	_idle(t)
	if _attacks.is_empty():
		return
	# a unit of several types shows its attacks one strike after the other
	var attack: String = _attacks[k % _attacks.size()]
	# stance: feet apart, slight crouch
	hip_l.rotation.x = -Params.lf("anim", "stance")
	hip_r.rotation.x = Params.lf("anim", "stance")
	kn_r.rotation.x = Params.lf("anim", "stance")
	match attack:
		"melee":
			_lash(s, after)
		"ranged":
			_shoot(s, after)
		"magic":
			_cast(s, after)
	if attack != "melee":
		_whip_rest(t)


func _smooth(x: float) -> float:
	x = clampf(x, 0.0, 1.0)
	return x * x * (3.0 - 2.0 * x)


func _lash(s: float, after: float) -> void:
	var wind := Params.lf("anim", "lash_windup")
	var up := Params.lf("anim", "lash_arm_up")
	var down := Params.lf("anim", "lash_arm_down")
	var f := 0.0
	if s < wind:
		f = lerpf(0.0, up, _smooth(s / wind))
	elif s <= 1.0:
		f = lerpf(up, down, _smooth((s - wind) / (1.0 - wind)))
	else:
		f = lerpf(down, 0.0, _smooth(after))
	sh_r.rotation.x = -f
	sh_r.rotation.z = 0.0
	torso.rotation.y = -0.25 * sin(clampf(s, 0, 1) * PI)
	# the whip extends to the target at the moment of the hit (§10.2: Melee whips reach
	# as far as the other types' weapons), then falls back
	var segs := whip.size()
	var reach := 0.0
	if s > wind and s <= 1.0:
		reach = _smooth((s - wind) / (1.0 - wind))
	elif s > 1.0:
		reach = 1.0 - _smooth(after * 2.0)
	var rest_len := _b("whip_length") / float(segs)
	# straight from hand to target: the arm points at `down`, the target is level with
	# the hand at range distance
	var full_len := _range_norm() / float(segs)
	var seg_len := lerpf(rest_len, full_len, reach)
	for i in segs:
		var pv: Node3D = whip[i]
		var mi: MeshInstance3D = whip_seg_meshes[i]
		mi.scale = Vector3(1, seg_len, 1)
		mi.position = Vector3(0, -seg_len * 0.5, 0)
		if i > 0:
			pv.position = Vector3(0, -seg_len, 0)
		var lag := clampf((s - wind) / (1.0 - wind) - float(i) * Params.lf("anim", "lash_lag"), 0.0, 1.0)
		var bend := 0.0
		if s < wind:
			bend = Params.lf("anim", "lash_trail") * _smooth(s / wind)
		elif s <= 1.0:
			bend = Params.lf("anim", "lash_trail") * (1.0 - _smooth(lag * 1.3))
		else:
			bend = Params.lf("anim", "whip_curl") * _smooth(after * 2.0)
		pv.rotation.x = bend if i > 0 else bend + (PI * 0.5 - down) * reach * 0.0
	# point the whip at the target: the first segment turns from the arm's direction
	# to horizontal
	if segs > 0:
		var first: Node3D = whip[0]
		first.rotation.x += -(PI * 0.5 - down) * reach


func _whip_rest(t: float) -> void:
	if whip.is_empty():
		return
	var segs := whip.size()
	var seg_len := _b("whip_length") / float(segs)
	for i in segs:
		var pv: Node3D = whip[i]
		var mi: MeshInstance3D = whip_seg_meshes[i]
		mi.scale = Vector3(1, seg_len, 1)
		mi.position = Vector3(0, -seg_len * 0.5, 0)
		if i > 0:
			pv.position = Vector3(0, -seg_len, 0)
		# the whip hangs coiled in a loop at the hand, swaying a little
		var curl := 0.0 if i == 0 else Params.lf("anim", "whip_curl")
		pv.rotation.x = curl + sin(t * 2.0 + float(i)) * 0.03


func _shoot(s: float, after: float) -> void:
	# aim: the bow arm points at the target; the right hand draws the string
	var aim := _smooth(minf(s / Params.lf("anim", "shoot_aim"), 1.0))
	if s > 1.0:
		aim = 1.0 - _smooth(after)
	sh_l.rotation.x = -PI * 0.5 * aim
	sh_l.rotation.z = 0.0
	el_l.rotation.x = -_b("bow_rest_elbow") * (1.0 - aim)
	var release := Params.lf("anim", "shoot_release")
	var draw := _smooth(clampf(s / release, 0.0, 1.0))
	if s >= release:
		draw = 0.0
	sh_r.rotation.x = -PI * 0.5 * aim
	sh_r.rotation.y = 0.0
	sh_r.rotation.z = Params.lf("anim", "shoot_cross") * aim
	el_r.rotation.x = -Params.lf("anim", "shoot_elbow") * draw
	torso.rotation.y = Params.lf("anim", "shoot_turn") * aim
	nocked_arrow.visible = s < release and aim > 0.5
	if nocked_arrow.visible:
		nocked_arrow.position = Vector3(0, _b("bow_radius") * 0.3 + draw * 0.0, -_b("arrow_len") * 0.6)
		nocked_arrow.rotation = Vector3(PI * 0.5, 0, 0)
	# the arrow touches the target in the tick in which the strike ends (§10.2)
	if s >= release and s <= 1.0:
		var u := (s - release) / (1.0 - release)
		_show_projectile(_arrow_mesh_static(), u, _b("hand_height_fight"), 0.0)


var _arrow_flying: Mesh = null
var _blast: Mesh = null


func _arrow_mesh_static() -> Mesh:
	if _arrow_flying == null:
		_arrow_flying = Mats.cylinder(_b("bow_string") * 2.0, _b("bow_string") * 2.0, _b("arrow_len"), 4)
	return _arrow_flying


func _show_projectile(mesh: Mesh, u: float, y: float, glow: float) -> void:
	projectile.mesh = mesh
	if glow > 0.0:
		projectile.material_override = Mats.cel(Params.lc("colours", "energy"), false, glow)
		projectile.rotation = Vector3.ZERO
	else:
		projectile.material_override = Mats.cel(Params.lc("colours", "wood"), false)
		projectile.rotation = Vector3(PI * 0.5, 0, 0)
	projectile.visible = true
	var start := _b("projectile_start")
	projectile.position = Vector3(0, y, lerpf(start, _range_norm(), u))


func _cast(s: float, after: float) -> void:
	var gather := Params.lf("anim", "cast_gather")
	var orb: Node3D = staff_orb if staff_orb else float_orb
	var up := Params.lf("anim", "cast_arm_up")
	if staff:
		var f := 0.0
		if s < gather:
			f = up * _smooth(s / gather)
		elif s <= 1.0:
			f = lerpf(up, PI * 0.5, _smooth((s - gather) / (1.0 - gather) * 3.0))
		else:
			f = lerpf(PI * 0.5, 0.0, _smooth(after))
		sh_r.rotation.x = -f
		sh_r.rotation.z = 0.0
		el_r.rotation.x = -_b("staff_rest_elbow") * (1.0 - _smooth(minf(s, 1.0) * 2.0))
	else:
		# the energy over the shoulder is thrown with the left hand
		var f2 := PI * 0.5 * _smooth(minf(s / gather, 1.0))
		if s > 1.0:
			f2 = PI * 0.5 * (1.0 - _smooth(after))
		sh_l.rotation.x = -f2
		sh_l.rotation.z = 0.0
	# the blast forms, is thrown, and hits when the strike ends (§10.2)
	if orb:
		var grow := 1.0 + Params.lf("anim", "cast_orb_grow") * _smooth(minf(s / gather, 1.0))
		if s > gather:
			grow = 1.0
		orb.scale = Vector3.ONE * grow
	if s >= gather and s <= 1.0:
		var u := (s - gather) / (1.0 - gather)
		if _blast == null:
			_blast = Mats.sphere(_b("orb_r") * Params.lf("anim", "blast_scale"))
		_show_projectile(_blast, u, _b("hand_height_fight"), Params.lf("shading", "energy_glow"))


func _die(t: float) -> void:
	var cycle := Params.lf("anim", "die_cycle")
	var into := fmod(t, cycle)
	var fall := _smooth(into / Params.lf("anim", "die_fall"))
	# knees buckle, then the figure falls backwards
	kn_l.rotation.x = fall * 0.9
	kn_r.rotation.x = fall * 0.6
	hip_l.rotation.x = -fall * 0.5
	hip_r.rotation.x = -fall * 0.3
	body.rotation.x = -fall * PI * 0.47
	body.position.z = -fall * 0.15
	body.position.y = -fall * 0.08
	sh_l.rotation.x = -fall * 2.4
	sh_r.rotation.x = -fall * 2.0
	if into > cycle - Params.lf("anim", "die_rise"):
		# stand up again so the motion can be watched in a loop
		var back := _smooth((into - (cycle - Params.lf("anim", "die_rise"))) / Params.lf("anim", "die_rise"))
		body.rotation.x *= 1.0 - back
		body.position *= 1.0 - back


func _duck(t: float) -> void:
	# §5.5: an interim-sized unit ducks under a gate of its height and passes slowly
	var slow := walk_speed_factor
	walk_speed_factor = slow * exp(-1.0) if slow >= 1.0 else slow
	_walk(t, 0.6)
	walk_speed_factor = slow
	var bend := Params.lf("anim", "duck_knee")
	hip_l.rotation.x -= bend
	hip_r.rotation.x -= bend
	kn_l.rotation.x += bend * 1.6
	kn_r.rotation.x += bend * 1.6
	torso.rotation.x = Params.lf("anim", "duck_torso")
	neck.rotation.x = -Params.lf("anim", "duck_torso") * 0.6
	var leg := _b("thigh") + _b("shin")
	body.position.y -= leg * (1.0 - cos(bend)) + _b("thigh") * (1.0 - cos(bend)) * 0.6


func _climb(t: float) -> void:
	ladder.visible = true
	var period := Params.lf("anim", "climb_period")
	var p := t / period * TAU
	var step := _b("ladder_rung_step")
	# the rungs move down past the figure: one cycle climbs two rungs
	ladder_rungs.position.y = -fmod(t / period * 2.0 * step, 2.0 * step)
	var a := sin(p)
	sh_l.rotation.x = -(2.5 + 0.35 * a)
	sh_r.rotation.x = -(2.5 - 0.35 * a)
	sh_l.rotation.z = 0.15
	sh_r.rotation.z = -0.15
	el_l.rotation.x = -0.5 - 0.4 * maxf(0.0, -a)
	el_r.rotation.x = -0.5 - 0.4 * maxf(0.0, a)
	hip_l.rotation.x = -(0.5 + 0.5 * maxf(0.0, a))
	hip_r.rotation.x = -(0.5 + 0.5 * maxf(0.0, -a))
	kn_l.rotation.x = 0.8 + 0.6 * maxf(0.0, a)
	kn_r.rotation.x = 0.8 + 0.6 * maxf(0.0, -a)
	body.position.z = Params.lf("anim", "climb_lean")
	body.position.y = 0.12


func _swim(t: float) -> void:
	# §7.3, §7.6: a unit in a cell full of water floats; the body lies along the surface
	var p := t / Params.lf("anim", "swim_period") * TAU
	body.rotation.x = Params.lf("anim", "swim_pitch")
	body.position.y = Params.lf("anim", "swim_depth")
	sh_l.rotation.x = -p
	sh_r.rotation.x = -p - PI
	sh_l.rotation.z = -0.2
	sh_r.rotation.z = 0.2
	hip_l.rotation.x = sin(p * 2.0) * 0.3
	hip_r.rotation.x = -sin(p * 2.0) * 0.3
	neck.rotation.x = -0.9


func _dig(t: float) -> void:
	pick.visible = true
	var period := Params.lf("anim", "dig_period")
	var s := fmod(t, period) / period
	var raise := Params.lf("anim", "dig_raise")
	var strike := Params.lf("anim", "dig_strike")
	var f := 0.0
	var bend := 0.0
	if s < raise:
		f = lerpf(0.6, 2.8, _smooth(s / raise))
		bend = lerpf(0.35, -0.1, _smooth(s / raise))
	elif s < strike:
		var u := _smooth((s - raise) / (strike - raise))
		f = lerpf(2.8, 0.75, u)
		bend = lerpf(-0.1, 0.45, u)
	else:
		var u2 := _smooth((s - strike) / (1.0 - strike))
		f = lerpf(0.75, 0.6, u2)
		bend = lerpf(0.45, 0.35, u2)
	torso.rotation.x = bend
	for sh in [sh_l, sh_r]:
		sh.rotation.x = -f
	sh_l.rotation.z = 0.25
	sh_r.rotation.z = -0.25
	el_l.rotation.x = -0.2
	el_r.rotation.x = -0.2
	pick.rotation.x = -0.9
	hip_l.rotation.x = -0.35
	kn_l.rotation.x = 0.5
	hip_r.rotation.x = 0.25
	kn_r.rotation.x = 0.2
	body.position.y = -0.03
	# dirt flies from the point of impact
	var since := (s - strike) * period
	var fly := Params.lf("anim", "dirt_time")
	for i in dirt.size():
		var d: MeshInstance3D = dirt[i]
		if since >= 0.0 and since < fly:
			var ang := float(i) / float(dirt.size()) * TAU
			var v := Vector3(cos(ang) * 0.5, 1.6 + 0.3 * sin(ang * 3.0), 0.4 + sin(ang) * 0.5)
			d.visible = true
			d.position = Vector3(0, 0.02, _b("dig_reach")) + v * since + Vector3(0, -0.5 * 6.0 * since * since, 0)
		else:
			d.visible = false


func _build_motion(t: float) -> void:
	hammer.visible = true
	work_block.visible = true
	var period := Params.lf("anim", "build_period")
	var s := fmod(t, period) / period
	var f := lerpf(2.3, 0.9, _smooth(s * 2.0)) if s < 0.5 else lerpf(0.9, 2.3, _smooth((s - 0.5) * 2.0))
	# kneel on one knee before the block
	hip_l.rotation.x = -1.4
	kn_l.rotation.x = 1.5
	hip_r.rotation.x = 0.1
	kn_r.rotation.x = 1.6
	body.position.y = -_b("shin") * 0.9
	torso.rotation.x = 0.35
	sh_r.rotation.x = -f
	el_r.rotation.x = -0.6
	hammer.rotation.x = -1.2
	sh_l.rotation.x = -0.8
	el_l.rotation.x = -0.6


func _carry(t: float) -> void:
	_walk(t, 0.8)
	load_block.visible = true
	for sh in [sh_l, sh_r]:
		sh.rotation.x = -Params.lf("anim", "carry_arm")
	sh_l.rotation.z = 0.15
	sh_r.rotation.z = -0.15
	el_l.rotation.x = -Params.lf("anim", "carry_elbow")
	el_r.rotation.x = -Params.lf("anim", "carry_elbow")
	torso.rotation.x = -0.08
	load_block.position.y = _b("load_height") + body.position.y
