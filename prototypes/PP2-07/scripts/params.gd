# Reads rule values from params.toml (a copy of spec/params.toml, made by prepare.sh)
# and the values of this prototype alone from look.cfg.
# Rule values (CLAUDE.md rule 5): every number of a rule comes from params.toml.
class_name Params
extends RefCounted

static var _rules: Dictionary = {}
static var _look: ConfigFile = null
static var loaded_from: String = ""


static func load_all() -> void:
	if _look != null:
		return
	_look = ConfigFile.new()
	var err := _look.load("res://look.cfg")
	if err != OK:
		push_error("look.cfg not readable: %d" % err)
	for path in ["res://params.toml", ProjectSettings.globalize_path("res://") + "../../spec/params.toml"]:
		if FileAccess.file_exists(path):
			_parse_toml(FileAccess.get_file_as_string(path))
			loaded_from = path
			break
	if _rules.is_empty():
		push_error("params.toml not found; run prepare.sh")


# Minimal reader for the format of spec/params.toml: a table header [a.b.c] followed by
# `value = "<number>"`. Other keys are ignored.
static func _parse_toml(text: String) -> void:
	var section := ""
	for raw in text.split("\n"):
		var line := raw.strip_edges()
		if line.begins_with("[") and line.ends_with("]"):
			section = line.substr(1, line.length() - 2)
		elif line.begins_with("value") and section != "":
			var parts := line.split("=", true, 1)
			if parts.size() == 2:
				_rules[section] = parts[1].strip_edges().trim_prefix("\"").trim_suffix("\"")


# A rule value from spec/params.toml, by its key, for example "figure.single.height".
static func rule(key: String) -> float:
	load_all()
	if not _rules.has(key):
		push_error("rule value missing in params.toml: " + key)
		return 0.0
	return float(_rules[key])


# A value of this prototype alone, from look.cfg.
static func look(section: String, key: String) -> Variant:
	load_all()
	if not _look.has_section_key(section, key):
		push_error("look.cfg has no %s/%s" % [section, key])
		return 0.0
	return _look.get_value(section, key)


static func lf(section: String, key: String) -> float:
	return float(look(section, key))


static func lc(section: String, key: String) -> Color:
	return look(section, key) as Color


# Drawn height of one level, in cells (§3.2, terrain.level.height_fraction).
static func level_height() -> float:
	return rule("terrain.level.height_fraction")


# Drawn height h(n) of a unit of n soldiers, in levels (§18.2).
# h(1) and h(6) are given; h(2) = h(1) / (1 - head fraction); from 2 soldiers on, the
# percentage jump falls by the same step d at each size and ends at the smallest jump
# for 5 to 6 soldiers. d follows from h(6) and is found by bisection.
static func figure_height(n: int) -> float:
	var h1 := rule("figure.single.height")
	var head := rule("figure.head.height_fraction")
	var h6 := rule("figure.largest.height")
	var j_last := rule("figure.size.smallest_jump_percent")
	var h2 := h1 / (1.0 - head)
	if n <= 1:
		return h1
	if n == 2:
		return h2
	var lo := 0.0
	var hi := 100.0
	for i in 60:
		var mid := (lo + hi) * 0.5
		if _h_from_step(h2, j_last, mid, 6) < h6:
			lo = mid
		else:
			hi = mid
	return _h_from_step(h2, j_last, (lo + hi) * 0.5, n)


static func _h_from_step(h2: float, j_last: float, d: float, n: int) -> float:
	var h := h2
	for k in range(3, n + 1):
		h *= 1.0 + (j_last + float(6 - k) * d) / 100.0
	return h


# Drawn height D(G) of an opening of rated height G, in levels (§18.2).
static func opening_height(g: int) -> float:
	return rule("opening.draw.height_base") + rule("opening.draw.height_per_level") * float(g)


# Lightness of the ground at level z (§18.4): darkest at the lowest level, lightest at the
# highest, in even steps; neither end is pure black or white.
static func ground_lightness(z: int) -> float:
	var zmin := rule("terrain.level.min")
	var zmax := rule("terrain.level.max")
	var lo := lf("ground", "lightness_lowest")
	var hi := lf("ground", "lightness_highest")
	return lo + (float(z) - zmin) / (zmax - zmin) * (hi - lo)
