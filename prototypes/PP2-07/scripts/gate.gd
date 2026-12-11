# A gate's opening and closing (§5.5): it closes in gate.close.time and opens in a third
# of that; it cannot close while a unit is inside the opening, and closing resumes once
# the opening is clear.
class_name Gate
extends Node3D

var rated := 1
var opening_height := 1.0
var leaves: Array = []
var sides: Array = []
var amount := 1.0          # 0 closed, 1 open
var want_open := true
var watched: Array = []    # figures that can stand in the opening


func toggle() -> void:
	want_open = not want_open


func is_open() -> bool:
	return amount >= 1.0


func blocked() -> bool:
	var depth := Params.rule("gate.passage.depth")
	for f in watched:
		var fig: Node3D = f
		var local := to_local(fig.global_position)
		if absf(local.z) < depth * 0.5 + Params.lf("structure", "gate_clear") and absf(local.x) < Params.lf("structure", "gate_opening_width"):
			return true
	return false


func step(dt: float) -> void:
	var t_close := Params.rule("gate.close.time")
	var t_open := t_close / Params.rule("gate.open.time_divisor")
	if want_open:
		amount = minf(1.0, amount + dt / t_open)
	elif not blocked():
		amount = maxf(0.0, amount - dt / t_close)
	for i in leaves.size():
		var leaf: Node3D = leaves[i]
		leaf.rotation.y = sides[i] * amount * PI * 0.5 * -1.0
