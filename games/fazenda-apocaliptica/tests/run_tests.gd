extends SceneTree
## Headless runner. Usage:
##   godot --headless --path . -s res://tests/run_tests.gd
## Exit code: 0 all passed, 1 failures.

const SUITES: Array[String] = [
	"res://tests/unit/test_settings.gd",
	"res://tests/unit/test_player_config.gd",
	"res://tests/unit/test_inventory.gd",
	"res://tests/unit/test_vitals.gd",
	"res://tests/unit/test_farm_plot.gd",
	"res://tests/unit/test_power_grid.gd",
	"res://tests/unit/test_battery_grid.gd",
	"res://tests/unit/test_weather_model.gd",
	"res://tests/unit/test_day_clock.gd",
	"res://tests/unit/test_save_file.gd",
	"res://tests/integration/test_player_movement.gd",
	"res://tests/integration/test_interaction.gd",
	"res://tests/integration/test_survival.gd",
	"res://tests/integration/test_building.gd",
	"res://tests/integration/test_night.gd",
	"res://tests/integration/test_persistence.gd",
	"res://tests/integration/test_v002.gd",
	"res://tests/integration/test_v003.gd",
	"res://tests/integration/test_v004.gd",
	"res://tests/integration/test_v005.gd",
	"res://tests/integration/test_v006.gd",
	"res://tests/integration/test_v007.gd",
]


func _initialize() -> void:
	_run()


func _run() -> void:
	var total_tests: int = 0
	var total_checks: int = 0
	var failed: int = 0
	var only: String = ""
	var args := OS.get_cmdline_user_args()
	if args.size() > 0:
		only = args[0]
	for path in SUITES:
		if only != "" and not path.contains(only):
			continue
		var suite: TestSuite = (load(path) as GDScript).new()
		suite.tree = self
		for m: Dictionary in suite.get_method_list():
			var method_name: String = m["name"]
			if not method_name.begins_with("test_"):
				continue
			total_tests += 1
			var before: int = suite.failures.size()
			await suite.call(method_name)
			await _reap_leaks(path.get_file(), method_name)
			var ok: bool = suite.failures.size() == before
			print("%s %s :: %s" % ["PASS" if ok else "FAIL", path.get_file(), method_name])
			if not ok:
				failed += 1
				for i in range(before, suite.failures.size()):
					print("      - ", suite.failures[i])
		total_checks += suite.assertions
	print("RESULT tests=%d checks=%d failed=%d" % [total_tests, total_checks, failed])
	quit(1 if failed > 0 else 0)


## A test that aborts on a script error never reaches its teardown; its world would then contaminate the next test
## (group lookups like "player" find the stale one). Free any leftover, and report it so the culprit gets fixed.
func _reap_leaks(file: String, method_name: String) -> void:
	var leaked: Array[Node] = []
	for n in get_nodes_in_group(&"player"):
		leaked.append(n)
	if leaked.is_empty():
		return
	print("LEAK %s :: %s left %d player(s) in the tree" % [file, method_name, leaked.size()])
	for n in leaked:
		var top: Node = n
		while top.get_parent() != null and top.get_parent() != root:
			top = top.get_parent()
		top.queue_free()
	paused = false
	await process_frame
