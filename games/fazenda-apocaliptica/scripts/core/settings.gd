extends Node
## Autoload "Settings": user preferences, validated and persisted in a versioned ConfigFile.
## Lifecycle: loaded once at startup (_ready), saved on every successful set_value().

signal changed(key: StringName)

const FILE_VERSION := 1
const BASE_MOUSE_RAD_PER_PX := 0.0022

## key -> [default, min, max]; booleans use [default].
const DEFS: Dictionary = {
	&"sensitivity_scale": [1.0, 0.1, 3.0],
	&"gamepad_sensitivity": [2.6, 0.5, 8.0],
	&"fov": [75.0, 50.0, 110.0],
	&"invert_y": [false],
	&"head_bob": [true],
	&"vol_master": [0.9, 0.0, 1.0],
	&"vol_sfx": [1.0, 0.0, 1.0],
	&"vol_ambient": [0.8, 0.0, 1.0],
	&"difficulty": [1.0, 0.0, 2.0],  ## 0 easy, 1 normal, 2 hard
}

var path: String = "user://settings.cfg"
var sensitivity_scale: float = 1.0
var gamepad_sensitivity: float = 2.6  ## radians per second at full stick deflection
var fov: float = 75.0
var invert_y: bool = false
var head_bob: bool = true
var vol_master: float = 0.9
var vol_sfx: float = 1.0
var vol_ambient: float = 0.8
var difficulty: float = 1.0


func _ready() -> void:
	InputSetup.register_defaults()
	load_from_disk()


## Radians of rotation per pixel of mouse movement.
func mouse_sensitivity() -> float:
	return BASE_MOUSE_RAD_PER_PX * sensitivity_scale


## Returns true if the value was accepted (type ok, finite, clamped to range).
func set_value(key: StringName, value: Variant, persist: bool = true) -> bool:
	if not DEFS.has(key):
		return false
	var def: Array = DEFS[key]
	var clean: Variant
	if def[0] is bool:
		if typeof(value) != TYPE_BOOL:
			return false
		clean = value
	else:
		if typeof(value) != TYPE_FLOAT and typeof(value) != TYPE_INT:
			return false
		var f: float = float(value)
		if is_nan(f) or is_inf(f):
			return false
		clean = clampf(f, float(def[1]), float(def[2]))
	set(key, clean)
	changed.emit(key)
	if persist:
		save_to_disk()
	return true


func reset_defaults() -> void:
	for key: StringName in DEFS.keys():
		set_value(key, DEFS[key][0], false)
	save_to_disk()


func save_to_disk() -> Error:
	var cfg := ConfigFile.new()
	cfg.set_value("meta", "version", FILE_VERSION)
	for key: StringName in DEFS.keys():
		cfg.set_value("settings", String(key), get(key))
	return cfg.save(path)


## Missing file, parse error, unknown version or invalid values all fall back to defaults.
func load_from_disk() -> Error:
	for key: StringName in DEFS.keys():
		set(key, DEFS[key][0])
	var cfg := ConfigFile.new()
	var err := cfg.load(path)
	if err != OK:
		return err
	if int(cfg.get_value("meta", "version", -1)) != FILE_VERSION:
		return ERR_FILE_UNRECOGNIZED
	for key: StringName in DEFS.keys():
		if cfg.has_section_key("settings", String(key)):
			set_value(key, cfg.get_value("settings", String(key)), false)
	return OK
