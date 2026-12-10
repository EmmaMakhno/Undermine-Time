## Reads rules.cfg (values copied from spec/params.toml) and proto.cfg (values of this prototype only).
## Copied from prototypes/PP2-04/scripts/config.gd (task PP2-04).
class_name Cfg
extends RefCounted

static var rules := ConfigFile.new()
static var proto := ConfigFile.new()
static var loaded := false


static func load_all() -> void:
	if loaded:
		return
	var err := rules.load("res://rules.cfg")
	assert(err == OK, "cannot read rules.cfg")
	err = proto.load("res://proto.cfg")
	assert(err == OK, "cannot read proto.cfg")
	loaded = true


## A rule value from spec/params.toml, by its key there, for example "terrain.level.min".
static func rule(key: String) -> Variant:
	load_all()
	assert(rules.has_section_key(key, "value"), "rules.cfg lacks " + key)
	return rules.get_value(key, "value")


## An integer rule value.
static func ri(key: String) -> int:
	return int(rule(key))


## A value of the prototype from proto.cfg.
static func p(section: String, key: String) -> Variant:
	load_all()
	assert(proto.has_section_key(section, key), "proto.cfg lacks " + section + "/" + key)
	return proto.get_value(section, key)
