## The view state of GDD §18.5: surface view, level views cut at one level, several levels at
## once, and the three styles of a level view. The hold logic follows
## prototypes/PP2-04/scripts/views.gd (task PP2-04).
class_name ViewState
extends RefCounted

const STYLE_FADED := 0     # cut with faded depth (default)
const STYLE_ONLY := 1      # cut level only
const STYLE_ALL := 2       # all levels
const STYLE_NAMES := ["cut with faded depth", "cut level only", "all levels"]

var cut := 0                 # level of the cut; 0: surface view
var multi: Array = []        # levels shown together; empty: not in that mode
var style := STYLE_FADED
var changed := true

var _hold_time := 1.0
var _held_since := -1.0
var _held_set: Array = []


func _init() -> void:
	_hold_time = float(Cfg.rule("ui.level_view.hold_time"))


func set_surface() -> void:
	cut = 0
	multi.clear()
	changed = true


func set_cut(level: int) -> void:
	cut = level
	multi.clear()
	changed = true


func set_multi(levels: Array) -> void:
	multi = levels.duplicate()
	multi.sort()
	cut = 0
	changed = true


func cycle_style() -> void:
	style = (style + 1) % 3
	changed = true


## A single number key acts at once (§18.5): 1 to 7 cut at -1 to -7, with U held at +1 to +7.
func number_key(k: int, u_held: bool) -> void:
	if k == 0:
		set_surface()
	else:
		set_cut(k if u_held else -k)


## Two or more number keys held together for ui.level_view.hold_time show those levels together.
func process(now: float, held_keys: Array, u_held: bool) -> void:
	var held: Array = []
	for k in held_keys:
		held.append(k if u_held else -k)
	held.sort()
	if held.size() >= 2:
		if held != _held_set:
			_held_set = held
			_held_since = now
		elif now - _held_since >= _hold_time and multi != held:
			set_multi(held)
	else:
		_held_set.clear()
		_held_since = -1.0


func is_level_view() -> bool:
	return cut != 0 or not multi.is_empty()


## The level that clicks and the next tunnel point use (§18.5: digging orders apply to cells of
## the cut level). With several levels shown, the deepest of them (prototype choice).
func work_level() -> int:
	if not multi.is_empty():
		return multi[0]
	return cut


func describe() -> String:
	var s := ""
	if not multi.is_empty():
		s = "levels %s together" % ", ".join(PackedStringArray(multi.map(func(v): return "%+d" % v)))
	elif cut != 0:
		s = "level view, cut at %+d" % cut
	else:
		return "surface view"
	return s + " (" + STYLE_NAMES[style] + ")"
