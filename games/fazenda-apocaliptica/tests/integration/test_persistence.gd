extends TestSuite
## V001.6 on the real farm: full-state roundtrip, rejection of bad data without side effects, autosave,
## title flow, and stability (several days, repeated save/load).

const MAIN_SCENE := "res://scenes/bootstrap/main.tscn"
const START_SCENE := "res://scenes/bootstrap/start.tscn"
const DIR := "user://test_saves_int"

var _main: Main
var _world: Node3D
var _player: Player
var _cycle: DayCycle
var _mgr: BuildManager


func _wipe() -> void:
	SaveFile.directory = DIR
	var d := DirAccess.open(DIR)
	if d != null:
		for f in d.get_files():
			DirAccess.remove_absolute("%s/%s" % [DIR, f])


func _boot() -> void:
	_wipe()
	_main = (load(MAIN_SCENE) as PackedScene).instantiate() as Main
	tree.root.add_child(_main)
	await tree.process_frame
	await physics_frames(20)
	_world = _main.world
	_player = _main.player
	_cycle = _world.get_node("DayCycle") as DayCycle
	_mgr = _world.get_node("BuildManager") as BuildManager
	_player.teleport(Vector3(15.0, 0.05, 25.0), 0.0)
	await physics_frames(3)


func _teardown() -> void:
	tree.paused = false
	_main.queue_free()
	await tree.process_frame
	_wipe()
	SaveFile.directory = "user://saves"


func _canon(d: Dictionary) -> String:
	return JSON.stringify(d, "", true)


func _give(id: String, n: int) -> void:
	_player.inventory.add(load("res://resources/items/%s.tres" % id) as ItemDef, n)


## Puts the world into an interesting, non-default state: items, vitals, plot, door, lit lamp, creature.
func _make_state() -> void:
	_give("plank", 12)
	_give("scrap_metal", 12)
	_give("fuel_can", 2)
	_give("hoe", 1)
	_give("watering_can", 1)
	_give("corn_seed", 3)
	for c in _world.find_children("*", "Collectible", true, false):
		var col := c as Collectible
		if String(col.object_id).contains("log"):
			col.set_collected(true)
			break
	var plot: FarmPlot = null
	for n in tree.get_nodes_in_group(&"interactable"):
		if n is FarmPlot:
			plot = n
			break
	plot.state = FarmPlot.State.PLANTED
	plot.growth = 55.5
	plot.moisture = 0.75
	var door: Door = _world.find_children("*", "Door", true, false)[0]
	door.set_open_instant(true)
	var gen := _mgr.place(_mgr.catalog.find(&"generator"), Transform3D(Basis(), Vector3(17, 0, 23)), _player).payload as Generator
	var lamp := _mgr.place(_mgr.catalog.find(&"lamp_post"), Transform3D(Basis(Vector3.UP, 0.5), Vector3(13, 0, 23)), _player).payload as Lamp
	_mgr.toggle_cable(gen, lamp, _player)
	gen.refuel(13.0)
	gen.start()
	_mgr.refresh()
	_player.vitals.take_damage(30.0)
	_player.vitals.food = 61.0
	_player.vitals.stamina = 44.0
	_player.teleport(Vector3(14.0, 0.05, 24.0), 1.2)
	_player.set_pitch(-0.3)
	_cycle.set_hour(20.7)  # night: the director sends a creature


func _scramble() -> void:
	_player.teleport(Vector3(-5.0, 0.05, 30.0), 0.0)
	_player.vitals.health = 5.0
	_player.inventory.remove(&"plank", 12)
	_mgr.clear_all()
	_cycle.set_hour(12.0)
	for c in _world.find_children("*", "Collectible", true, false):
		(c as Collectible).set_collected(true)
	for c in _world.find_children("*", "Door", true, false):
		(c as Door).set_open_instant(false)
	for n in tree.get_nodes_in_group(&"interactable"):
		if n is FarmPlot:
			(n as FarmPlot).state = FarmPlot.State.WILD


func test_full_roundtrip_through_the_disk() -> void:
	await _boot()
	_make_state()
	await physics_frames(30)
	var director := _world.get_node("NightDirector") as NightDirector
	check(director.alive_count() == 1 and _mgr.structures.size() == 2, "setup: a creature and two structures")
	var before: Dictionary = GameState.capture(_main)
	check(_main.save_game("slot1") == "", "saved")
	_scramble()
	check(_canon(GameState.capture(_main)) != _canon(before), "the scramble really changed the world")
	check(_main.load_game("slot1") == "", "loaded")
	var after: Dictionary = GameState.capture(_main)
	check(_canon(before) == _canon(after), "state after load equals state before save")
	var lamp: Lamp = null
	for id in _mgr.structures:
		if _mgr.structures[id] is Lamp:
			lamp = _mgr.structures[id]
	check(lamp != null and lamp.is_lit(), "the lamp is lit again")
	check(_player.inventory.count(&"fuel_can") == 2 and _player.inventory.count(&"plank") == 11 and _player.inventory.count(&"corn_seed") == 3, "inventory restored")
	check(_cycle.is_night() and director.night_active and director.alive_count() == 1, "night and creature restored")
	check_near(_player.vitals.health, before["player"]["health"], 0.001, "health")
	var door: Door = _world.find_children("*", "Door", true, false)[0]
	check(door.is_open(), "door open")
	var logs_back := 0
	for c in _world.find_children("*", "Collectible", true, false):
		if not (c as Collectible).is_collected():
			logs_back += 1
	check(logs_back > 0, "pickups that were present are back")
	await physics_frames(30)
	check(not _player.vitals.dead, "the game keeps running after a load")
	await _teardown()


func test_collected_pickup_comes_back_after_loading_an_earlier_save() -> void:
	await _boot()
	var col: Collectible = null
	for c in _world.find_children("*", "Collectible", true, false):
		col = c
		break
	check(_main.save_game("slot1") == "", "saved with the pickup in the world")
	col.set_collected(true)
	check(not col.visible and not col.is_in_group(&"interactable"), "collected: hidden and inert")
	check(_main.load_game("slot1") == "", "loaded")
	check(col.visible and col.is_in_group(&"interactable") and not col.is_collected(), "pickup is back and interactable")
	await _teardown()


func test_bad_saves_are_rejected_and_change_nothing() -> void:
	await _boot()
	_make_state()
	var before: String = _canon(GameState.capture(_main))
	var good: Dictionary = GameState.capture(_main)
	var variants := {}
	var v: Dictionary
	v = good.duplicate(true); v["v"] = 7; variants["state version"] = v
	v = good.duplicate(true); v["player"]["inventory"][0] = ["../../project", 1]; variants["path traversal item"] = v
	v = good.duplicate(true); v["player"]["inventory"][0] = ["no_such_item", 1]; variants["unknown item"] = v
	v = good.duplicate(true); v["player"]["inventory"][0] = ["plank", 9999]; variants["stack too large"] = v
	v = good.duplicate(true); v["player"]["inventory"][0] = ["plank", 0]; variants["zero count"] = v
	v = good.duplicate(true); v["player"]["inventory"][0] = ["plank", 1.5]; variants["fractional count"] = v
	v = good.duplicate(true); (v["player"]["inventory"] as Array).append(null); variants["too many slots"] = v
	v = good.duplicate(true); v["player"]["health"] = -4.0; variants["negative health"] = v
	v = good.duplicate(true); v["player"]["health"] = 1.0e9; variants["huge health"] = v
	v = good.duplicate(true); v["player"]["pos"] = [NAN, 0.0, 0.0]; variants["NaN position"] = v
	v = good.duplicate(true); v["player"]["pos"] = [9999.0, 0.0, 0.0]; variants["far position"] = v
	v = good.duplicate(true); v["player"]["pos"] = [1.0, 2.0]; variants["short position"] = v
	v = good.duplicate(true); v["player"]["yaw"] = "left"; variants["yaw as string"] = v
	v = good.duplicate(true); v["clock"]["elapsed"] = -1.0; variants["negative time"] = v
	v = good.duplicate(true); v["clock"]["sim"] = INF; variants["infinite time"] = v
	v = good.duplicate(true); v["plots"]["no.such.plot"] = {}; variants["unknown plot"] = v
	v = good.duplicate(true); v["plots"][v["plots"].keys()[0]]["growth"] = NAN; variants["NaN growth"] = v
	v = good.duplicate(true); v["collectibles"]["ghost"] = 1; variants["unknown pickup"] = v
	v = good.duplicate(true); v["collectibles"][v["collectibles"].keys()[0]] = 0; variants["pickup amount 0"] = v
	v = good.duplicate(true); v["doors"]["ghost"] = true; variants["unknown door"] = v
	v = good.duplicate(true); v["doors"][v["doors"].keys()[0]] = "open"; variants["door as string"] = v
	v = good.duplicate(true); v["build"]["structures"][0]["part"] = "nuke"; variants["unknown part"] = v
	v = good.duplicate(true); v["build"]["cables"].append(["x", "y"]); variants["cable to nowhere"] = v
	v = good.duplicate(true); v["night"]["creatures"] = [{"pos": [0, 0, 0], "yaw": 0.0, "health": 9999.0}]; variants["immortal creature"] = v
	v = good.duplicate(true); v["night"]["creatures"] = []; for i in 20: v["night"]["creatures"].append({"pos": [0, 0, 0], "yaw": 0.0, "health": 10.0})
	variants["creature flood"] = v
	v = good.duplicate(true); v.erase("night"); variants["missing section"] = v
	v = good.duplicate(true); v["plots"] = []; variants["wrong section type"] = v
	for label: String in variants:
		var err: String = GameState.apply(_main, variants[label])
		check(err != "", "%s is refused" % label)
		check(_canon(GameState.capture(_main)) == before, "%s left the world untouched" % label)
	await _teardown()


func test_main_save_load_api_errors() -> void:
	await _boot()
	check(_main.load_game("slot1") != "", "nothing to load yet")
	check(_main.save_game("../x") != "", "invalid slot refused")
	check(_main.save_game("slot1") == "" and _main.load_game("slot1") == "", "save then load")
	check(_main.save_game("slot1") == "", "second save keeps the first as a backup")
	var f := FileAccess.open(SaveFile.path_for("slot1"), FileAccess.WRITE)
	f.store_string("corrupted")
	f.close()
	var before: String = _canon(GameState.capture(_main))
	var err: String = _main.load_game("slot1")
	check(err == "" , "the backup of the previous save is used when the main file is corrupt")
	DirAccess.remove_absolute(SaveFile.path_for("slot1") + ".bak")
	err = _main.load_game("slot1")
	check(err != "" and _canon(GameState.capture(_main)) == before, "corrupt save with no backup: error, world untouched (%s)" % err)
	_player.vitals.dead = true
	check(_main.save_game("slot2") != "", "cannot save while dead")
	_player.vitals.dead = false
	await _teardown()


func test_autosave_at_dawn() -> void:
	await _boot()
	check(not SaveFile.exists("auto"), "no autosave yet")
	_cycle.set_hour(5.5)
	var r: Dictionary = SaveFile.read("auto")
	check(r["ok"] and int(r["meta"]["day"]) == 2, "dawn wrote the autosave (day %s)" % str(r.get("meta", {}).get("day")))
	check(GameState.validate(_main, r["state"]) == "", "and it is a valid state")
	await _teardown()


func test_title_flow_continue_and_back() -> void:
	_wipe()
	var start := (load(START_SCENE) as PackedScene).instantiate()
	tree.root.add_child(start)
	await tree.process_frame
	var title: TitleMenu = start.title
	check(title.visible and title._continue_button.disabled, "title shows; Continue disabled without saves")
	check(start.game == null, "no game running behind the title")
	# make a save from a throwaway game
	start.begin("")
	await physics_frames(20)
	check(start.game != null and not title.visible, "New game starts")
	var g: Main = start.game
	g.player.teleport(Vector3(10.0, 0.05, 30.0), 0.7)
	check(g.save_game("slot1") == "", "saved")
	start.back_to_title()
	await physics_frames(3)
	check(start.game == null and title.visible and not title._continue_button.disabled, "back to title; Continue enabled")
	check(title._continue_button.text.begins_with("Continuar  (Dia 1"), "Continue shows the save (%s)" % title._continue_button.text)
	start.begin("slot1")
	await physics_frames(20)
	check(start.game != null and start.game.player.global_position.distance_to(Vector3(10.0, 0.05, 30.0)) < 0.5, "Continue loaded the saved position")
	start.queue_free()
	await tree.process_frame
	_wipe()
	SaveFile.directory = "user://saves"


# ---------------------------------------------------------------- stability

func test_repeated_save_load_is_stable_and_does_not_leak() -> void:
	await _boot()
	_make_state()
	await physics_frames(10)
	var ref: String = _canon(GameState.capture(_main))
	_main.save_game("slot1")
	var nodes0: float = Performance.get_monitor(Performance.OBJECT_NODE_COUNT)
	for i in 25:
		check(_main.load_game("slot1") == "", "load %d" % i)
		if i % 5 == 0:
			await tree.process_frame
	check(_canon(GameState.capture(_main)) == ref, "state identical after 25 loads")
	await physics_frames(10)
	var nodes1: float = Performance.get_monitor(Performance.OBJECT_NODE_COUNT)
	check(nodes1 <= nodes0 + 4.0, "node count stable (%d -> %d)" % [nodes0, nodes1])
	await _teardown()


func test_five_days_run_without_leaks_or_errors() -> void:
	await _boot()
	var director := _world.get_node("NightDirector") as NightDirector
	var nodes0: float = Performance.get_monitor(Performance.OBJECT_NODE_COUNT)
	var max_creatures: int = 0
	var nights: Array[int] = [0]
	director.night_started.connect(func(_n: int) -> void: nights[0] += 1)
	_player.teleport(Vector3(0.0, 0.05, 26.0), 0.0)
	for step in int(5.0 * _cycle.day_length / 60.0):  # 60 simulated seconds per step = 1 game hour
		GameClock.advance(60.0)
		await physics_frames(20)
		_player.vitals.health = _player.vitals.config.max_health  # nobody is playing: keep the bot alive
		_player.vitals.food = _player.vitals.config.max_food
		max_creatures = maxi(max_creatures, director.creatures.size())
		check(is_finite(_player.global_position.x) and not _player.vitals.dead, "player fine at step %d" % step) if step % 24 == 0 else null
	check(nights[0] >= 4, "a night event per night (%d)" % nights[0])
	check(max_creatures <= 3 and max_creatures >= 1, "creature count within limits (max %d)" % max_creatures)
	_cycle.set_hour(12.0)
	await physics_frames(1800)
	check(tree.get_nodes_in_group(&"creature").is_empty(), "no creatures linger at midday")
	var nodes1: float = Performance.get_monitor(Performance.OBJECT_NODE_COUNT)
	check(nodes1 <= nodes0 + 6.0, "node count stable after 5 days (%d -> %d)" % [nodes0, nodes1])
	check(_cycle.day() >= 6, "five days passed (day %d)" % _cycle.day())
	await _teardown()
