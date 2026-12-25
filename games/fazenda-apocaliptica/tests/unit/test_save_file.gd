extends TestSuite
## SaveFile: envelope, checksum, atomic write, backup fallback, slot names, corruption handling.

const DIR := "user://test_saves_unit"


func _start() -> void:
	SaveFile.directory = DIR
	_wipe()


func _wipe() -> void:
	var d := DirAccess.open(DIR)
	if d != null:
		for f in d.get_files():
			DirAccess.remove_absolute("%s/%s" % [DIR, f])


func _finish() -> void:
	_wipe()
	SaveFile.directory = "user://saves"


func _corrupt(slot: String, text: String) -> void:
	var f := FileAccess.open(SaveFile.path_for(slot), FileAccess.WRITE)
	f.store_string(text)
	f.close()


func test_roundtrip_keeps_values_and_types() -> void:
	_start()
	var state := {"a": 1, "b": 2.5, "c": [1, 2, 3], "d": {"x": "ã é ü", "y": null}, "big": 123456789.125}
	check(SaveFile.write("slot1", state, {"day": 3, "hour": 7.5}) == "", "write ok")
	var r: Dictionary = SaveFile.read("slot1")
	check(r["ok"] and not r["used_backup"], "read ok")
	var s: Dictionary = r["state"]
	check(int(s["a"]) == 1 and s["b"] == 2.5 and (s["c"] as Array).size() == 3 and s["d"]["x"] == "ã é ü" and s["big"] == 123456789.125, "values survive")
	check(int(r["meta"]["day"]) == 3 and r["meta"]["hour"] == 7.5 and int(r["meta"]["saved_at"]) > 1000000, "meta kept")
	check(not FileAccess.file_exists(SaveFile.path_for("slot1") + ".tmp"), "no temp file left behind")
	_finish()


func test_slot_names_are_validated() -> void:
	_start()
	for bad in ["", "../evil", "a/b", "UPPER", "with space", "x".repeat(25), "a.b", "slot1\n"]:
		check(not SaveFile.valid_slot(bad), "rejected: '%s'" % bad.replace("\n", "\\n"))
		check(SaveFile.write(bad, {}) != "", "write refuses '%s'" % bad.replace("\n", "\\n"))
		check(not SaveFile.read(bad)["ok"], "read refuses '%s'" % bad.replace("\n", "\\n"))
	for good in ["slot1", "auto", "a_b_9", "x".repeat(24)]:
		check(SaveFile.valid_slot(good), "accepted: %s" % good)
	_finish()


func test_missing_and_corrupt_files_are_reported_not_loaded() -> void:
	_start()
	check(not SaveFile.read("slot1")["ok"] and not SaveFile.exists("slot1"), "nothing saved yet")
	SaveFile.write("slot1", {"k": 1})
	var good_text: String = FileAccess.get_file_as_string(SaveFile.path_for("slot1"))
	SaveFile.delete("slot1")
	var cases := {
		"garbage": "this is not json",
		"empty": "",
		"truncated": good_text.substr(0, good_text.length() / 2),
		"not an object": "[1, 2, 3]",
		"wrong magic": good_text.replace(SaveFile.MAGIC, "OTHER_GAME"),
		"future version": good_text.replace('"version":1', '"version":99'),
		"tampered payload": good_text.replace('\\"k\\":1', '\\"k\\":2'),
		"tampered checksum": good_text.replace('"checksum":"', '"checksum":"0'),
	}
	for label: String in cases:
		_corrupt("slot1", cases[label])
		var r: Dictionary = SaveFile.read("slot1")
		check(not r["ok"] and String(r["error"]) != "", "%s is refused (%s)" % [label, r.get("error", "")])
	check(cases["tampered payload"] != good_text, "the tamper test really changed the file")
	_finish()


func test_backup_is_used_when_the_main_file_is_corrupt() -> void:
	_start()
	SaveFile.write("slot1", {"gen": "first"})
	SaveFile.write("slot1", {"gen": "second"})
	check(SaveFile.read("slot1")["state"]["gen"] == "second", "latest write wins")
	_corrupt("slot1", "{ broken")
	var r: Dictionary = SaveFile.read("slot1")
	check(r["ok"] and r["used_backup"] and r["state"]["gen"] == "first", "falls back to the previous save")
	check(SaveFile.exists("slot1"), "exists with a backup")
	SaveFile.delete("slot1")
	check(not SaveFile.exists("slot1"), "delete removes main and backup")
	_finish()


func test_latest_slot() -> void:
	_start()
	check(SaveFile.latest_slot() == "", "no saves: empty")
	SaveFile.write("slot1", {"a": 1})
	check(SaveFile.latest_slot() == "slot1", "single save found")
	_corrupt("slot1", "junk")
	DirAccess.remove_absolute(SaveFile.path_for("slot1") + ".bak")
	check(SaveFile.latest_slot() == "", "an unreadable save is not offered")
	_finish()
