extends TestSuite

const TMP := "user://test_settings.cfg"


func _fresh() -> Node:
	var s: Node = (load("res://scripts/core/settings.gd") as GDScript).new()
	s.path = TMP
	return s


func test_defaults_are_inside_their_ranges() -> void:
	var s := _fresh()
	for key: StringName in s.DEFS.keys():
		var def: Array = s.DEFS[key]
		if def[0] is bool:
			continue
		check(float(def[0]) >= float(def[1]) and float(def[0]) <= float(def[2]), "default of %s in range" % key)
	s.free()


func test_set_value_clamps_and_rejects_invalid() -> void:
	var s := _fresh()
	check(s.set_value(&"fov", 500.0, false), "fov accepted")
	check_near(s.fov, 110.0, 0.001, "fov clamped to max")
	check(s.set_value(&"fov", -5, false), "int accepted")
	check_near(s.fov, 50.0, 0.001, "fov clamped to min")
	check(not s.set_value(&"fov", NAN, false), "NaN rejected")
	check(not s.set_value(&"fov", INF, false), "INF rejected")
	check(not s.set_value(&"fov", "90", false), "string rejected")
	check(not s.set_value(&"invert_y", 1, false), "bool key rejects int")
	check(not s.set_value(&"unknown_key", 1.0, false), "unknown key rejected")
	check_near(s.fov, 50.0, 0.001, "rejected values do not change state")
	s.free()


func test_save_load_roundtrip() -> void:
	var s := _fresh()
	s.set_value(&"sensitivity_scale", 2.0, false)
	s.set_value(&"fov", 90.0, false)
	s.set_value(&"invert_y", true, false)
	check(s.save_to_disk() == OK, "save ok")
	var t := _fresh()
	check(t.load_from_disk() == OK, "load ok")
	check_near(t.sensitivity_scale, 2.0, 0.0001, "sensitivity restored")
	check_near(t.fov, 90.0, 0.0001, "fov restored")
	check(t.invert_y, "invert_y restored")
	s.free()
	t.free()


func test_corrupt_or_missing_file_falls_back_to_defaults() -> void:
	var f := FileAccess.open(TMP, FileAccess.WRITE)
	f.store_string("this is [not a valid = config\n")
	f.close()
	var s := _fresh()
	s.fov = 99.0
	check(s.load_from_disk() != OK, "corrupt file reports an error")
	check_near(s.fov, 75.0, 0.0001, "defaults restored after corrupt file")
	DirAccess.remove_absolute(ProjectSettings.globalize_path(TMP))
	check(s.load_from_disk() != OK, "missing file reports an error")
	check_near(s.fov, 75.0, 0.0001, "defaults after missing file")
	s.free()


func test_out_of_range_values_in_file_are_clamped() -> void:
	var cfg := ConfigFile.new()
	cfg.set_value("meta", "version", 1)
	cfg.set_value("settings", "fov", 9999.0)
	cfg.set_value("settings", "sensitivity_scale", "abc")
	cfg.save(TMP)
	var s := _fresh()
	check(s.load_from_disk() == OK, "load ok")
	check_near(s.fov, 110.0, 0.001, "huge fov clamped")
	check_near(s.sensitivity_scale, 1.0, 0.001, "wrong-typed value ignored")
	DirAccess.remove_absolute(ProjectSettings.globalize_path(TMP))
	s.free()


func test_unknown_file_version_is_ignored() -> void:
	var cfg := ConfigFile.new()
	cfg.set_value("meta", "version", 99)
	cfg.set_value("settings", "fov", 100.0)
	cfg.save(TMP)
	var s := _fresh()
	check(s.load_from_disk() == ERR_FILE_UNRECOGNIZED, "future version rejected")
	check_near(s.fov, 75.0, 0.0001, "defaults kept")
	DirAccess.remove_absolute(ProjectSettings.globalize_path(TMP))
	s.free()
