extends TestSuite
## V005 Energia: battery, breaker trip/reset, panel report, generator wear, floodlight, persistence.

const MAIN_SCENE := "res://scenes/bootstrap/main.tscn"
const SITE := Vector3(15.0, 0.0, 18.0)

var _main: Node3D
var _player: Player
var _mgr: BuildManager


func _boot() -> void:
	_main = (load(MAIN_SCENE) as PackedScene).instantiate() as Node3D
	tree.root.add_child(_main)
	await tree.process_frame
	await physics_frames(30)
	_player = _main.get("player") as Player
	_mgr = (_main.get("world") as Node3D).get_node("BuildManager") as BuildManager
	_player.teleport(SITE + Vector3(0.0, 0.05, 3.0), 0.0)
	await physics_frames(5)
	for id in ["plank", "scrap_metal"]:
		_player.inventory.add(load("res://resources/items/%s.tres" % id) as ItemDef, 40)


func _teardown() -> void:
	tree.paused = false
	for a in InputSetup.ACTIONS:
		Input.action_release(a)
	_main.queue_free()
	await tree.process_frame


func _place(id: String, x: float, z: float) -> PlacedStructure:
	var r := _mgr.place(_mgr.catalog.find(StringName(id)), Transform3D(Basis(), Vector3(x, 0.0, z)), _player)
	check(r.success, "placed %s (msg=%s)" % [id, r.message])
	return r.payload as PlacedStructure


func _wire(a: PlacedStructure, b: PlacedStructure) -> void:
	check(_mgr.toggle_cable(a as PowerDevice, b as PowerDevice, _player).success, "cable %s-%s" % [a.name, b.name])


func _fuelled_generator(x: float, z: float) -> Generator:
	var g := _place("generator", x, z) as Generator
	g.fuel = g.fuel_capacity
	g.start()
	return g


func test_new_parts_exist() -> void:
	var cat := load("res://resources/build/catalog.tres") as BuildCatalog
	for id in ["battery", "circuit_breaker", "floodlight", "power_panel"]:
		var p := cat.find(StringName(id))
		check(p != null and p.scene != null, "%s in the catalog" % id)
		var inst := p.scene.instantiate()
		check(inst is PowerDevice, "%s is a power device" % id)
		inst.free()


func test_battery_stores_surplus_and_keeps_the_light_on_after_the_generator_stops() -> void:
	await _boot()
	var gen := _fuelled_generator(SITE.x, SITE.z)
	var bat := _place("battery", SITE.x + 2.0, SITE.z) as Battery
	var lamp := _place("lamp_post", SITE.x + 4.0, SITE.z) as Lamp
	_wire(gen, bat)
	_wire(bat, lamp)
	check(lamp.powered, "lamp lit by the generator")
	GameClock.ticked.emit(60.0)
	check(bat.charge_ratio() > 0.0, "battery charged (%.2f)" % bat.charge_ratio())
	gen.stop()
	_mgr.refresh()
	check(lamp.powered and lamp.is_lit(), "lamp still lit from the battery")
	var before := bat.charge_ws()
	GameClock.ticked.emit(30.0)
	check(bat.charge_ws() < before, "battery discharging")
	# drain it completely
	for i in 400:
		GameClock.ticked.emit(30.0)
		if not lamp.powered:
			break
	check(not lamp.powered and bat.charge_ws() == 0.0, "lamp goes dark when the battery is empty")
	await _teardown()


func test_breaker_trips_on_overload_and_resets() -> void:
	await _boot()
	var gen := _fuelled_generator(SITE.x - 3.0, SITE.z - 1.0)
	var br := _place("circuit_breaker", SITE.x - 1.5, SITE.z - 1.0) as CircuitBreaker
	_wire(gen, br)
	var lamps: Array = []
	for i in 6:  # 6 x 25 W = 150 W > 100 W
		var l := _place("lamp_post", SITE.x - 2.0 + float(i) * 1.0, SITE.z + 1.2) as Lamp
		lamps.append(l)
		if i == 0:
			_wire(br, l)
		else:
			_wire(lamps[i - 1], l)
	check(br.tripped, "breaker tripped by the overload")
	check(not (lamps[0] as Lamp).powered, "downstream is dark")
	check(gen.running, "generator keeps running")
	# fix the cause: remove lamps until it fits, then reset
	for i in range(5, 2, -1):
		check(_mgr.remove(lamps[i], _player).success, "removed lamp %d" % i)
	check(br.tripped, "still tripped until reset")
	var toggle := br.get_node("Toggle") as DeviceInteractable
	_player.teleport(br.global_position + Vector3(0, 0.05, 1.5), 0.0)
	check(toggle.get_prompt(_player).begins_with("Rearmar"), "prompt offers a reset")
	check(toggle.interact(_player).success and not br.tripped, "reset")
	check((lamps[0] as Lamp).powered and (lamps[2] as Lamp).powered, "power restored after the reset")
	await _teardown()


func test_breaker_manual_toggle_and_state_roundtrip() -> void:
	await _boot()
	var br := _place("circuit_breaker", SITE.x, SITE.z) as CircuitBreaker
	check(br.toggle() == "Disjuntor desligado" and not br.grid_active(), "manual off")
	br.trip()
	var data := _mgr.serialize()
	check(_mgr.validate(data) and _mgr.restore(data), "saved and restored")
	var back := _mgr.structures.values()[0] as CircuitBreaker
	check(back.tripped and not back.closed, "breaker state restored")
	await _teardown()


func test_power_report_and_panel_text() -> void:
	await _boot()
	var gen := _fuelled_generator(SITE.x - 2.0, SITE.z)
	var bat := _place("battery", SITE.x, SITE.z) as Battery
	var lamp := _place("floodlight", SITE.x + 2.0, SITE.z) as Lamp
	var panel := _place("power_panel", SITE.x + 3.5, SITE.z - 1.0)
	_wire(gen, bat)
	_wire(bat, lamp)
	_wire(lamp, panel)
	var rep := PowerReport.build(_mgr, panel.name)
	check(rep["devices"] == 4 and rep["generators"].size() == 1 and rep["batteries"].size() == 1, "report sees the whole network")
	check_near(rep["supply"], 100.0, 0.001, "supply 100 W")
	check_near(rep["demand"], 60.0, 0.001, "floodlight demands 60 W; the panel draws nothing")
	check(not rep["overload"], "no overload")
	var text := PowerPanelMenu.text_for(rep)
	check(text.contains("Gerador: ligado") and text.contains("Bateria:") and text.contains("Oferta 100 W"), "panel text")
	_player.teleport(panel.global_position + Vector3(0, 0.05, 1.5), 0.0)
	var open := panel.get_node("Open") as DeviceInteractable
	check(open.interact(_player).success, "opens the panel")
	var menu := tree.get_first_node_in_group(&"power_panel_menu") as PowerPanelMenu
	check(menu.open_flag and tree.paused, "panel open and game paused")
	menu.close()
	check(not tree.paused, "closed")
	await _teardown()


func test_damaged_generator_loses_output() -> void:
	await _boot()
	var gen := _fuelled_generator(SITE.x, SITE.z)
	check_near(gen.grid_watts(), 100.0, 0.001, "full output when healthy")
	gen.take_damage(gen.part.durability * 0.6)
	check(gen.grid_watts() < 100.0 and gen.grid_watts() >= 25.0, "reduced output when damaged (%.1f W)" % gen.grid_watts())
	var lamp := _place("lamp_post", SITE.x + 2.0, SITE.z) as Lamp
	_wire(gen, lamp)
	check_near(_mgr.grid.info(lamp.name)["supply"], gen.grid_watts(), 0.01, "the grid uses the reduced output")
	await _teardown()


func test_floodlight_repels_creatures_over_a_larger_radius() -> void:
	await _boot()
	var gen := _fuelled_generator(SITE.x, SITE.z)
	var small := _place("lamp_post", SITE.x + 2.0, SITE.z) as Lamp
	var flood := _place("floodlight", SITE.x + 4.0, SITE.z) as Lamp
	_wire(gen, small)
	_wire(small, flood)
	check(small.is_lit() and flood.is_lit(), "both lit")
	var probe := Vector3(SITE.x + 4.0 + 12.0, 0.0, SITE.z)
	check(Errante.lit_at(tree, probe, 6.0), "12 m from the floodlight counts as lit")
	_mgr.remove(flood, _player)
	check(not Errante.lit_at(tree, probe, 6.0), "without it the same spot is dark")
	await _teardown()


func test_battery_charge_survives_save_and_load() -> void:
	await _boot()
	var gen := _fuelled_generator(SITE.x, SITE.z)
	var bat := _place("battery", SITE.x + 2.0, SITE.z) as Battery
	_wire(gen, bat)
	GameClock.ticked.emit(40.0)
	var charge := bat.charge_ws()
	check(charge > 0.0, "charged")
	check(_main.call("save_game", "v005_batt") == "", "saved")
	GameClock.ticked.emit(60.0)
	check(_main.call("load_game", "v005_batt") == "", "loaded")
	var back := (_main.get("world") as Node3D).get_node("BuildManager").structures.values().filter(func(s): return s is Battery)[0] as Battery
	check_near(back.charge_ws(), charge, 0.5, "charge restored")
	await _teardown()
