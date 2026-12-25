extends TestSuite
## V006 Regiões: region data, streaming, discovery, persistence of region pickups, compass and map.

const MAIN_SCENE := "res://scenes/bootstrap/main.tscn"

var _main: Node3D
var _player: Player
var _rm: RegionManager


func _boot() -> void:
	_main = (load(MAIN_SCENE) as PackedScene).instantiate() as Node3D
	tree.root.add_child(_main)
	await tree.process_frame
	await physics_frames(30)
	_player = _main.get("player") as Player
	_rm = (_main.get("world") as Node3D).get_node("Regions") as RegionManager


func _teardown() -> void:
	tree.paused = false
	for a in InputSetup.ACTIONS:
		Input.action_release(a)
	_main.queue_free()
	await tree.process_frame


func _go(pos: Vector3) -> void:
	_player.teleport(pos, 0.0)
	_rm.update_now()
	await physics_frames(8)


func test_compass_maths() -> void:
	check_near(Compass.heading_deg(0.0), 0.0, 0.001, "yaw 0 faces north")
	check_near(Compass.heading_deg(-PI * 0.5), 90.0, 0.001, "turning right faces east")
	check_near(Compass.heading_deg(PI * 0.5), 270.0, 0.001, "turning left faces west")
	check(Compass.cardinal(0.0) == "N" and Compass.cardinal(90.0) == "L" and Compass.cardinal(180.0) == "S" and Compass.cardinal(270.0) == "O", "cardinals (pt-BR)")
	check(Compass.cardinal(359.0) == "N" and Compass.cardinal(44.0) == "NE", "wraps and rounds")
	check_near(Compass.bearing_deg(Vector3.ZERO, Vector3(10, 0, 0)), 90.0, 0.001, "east is 90")
	check_near(Compass.bearing_deg(Vector3.ZERO, Vector3(0, 0, -10)), 0.0, 0.001, "-Z is north")
	check_near(Compass.bearing_deg(Vector3.ZERO, Vector3(0, 0, 10)), 180.0, 0.001, "+Z is south")
	check_near(Compass.delta_deg(350.0, 10.0), 20.0, 0.001, "shortest turn across north")
	check_near(Compass.delta_deg(10.0, 350.0), -20.0, 0.001, "and back")


func test_region_data_is_consistent() -> void:
	var book := load("res://resources/world/regions.tres") as RegionBook
	check(book != null and book.regions.size() == 4, "four regions")
	var ids := {}
	var pickup_ids := {}
	for r in book.regions:
		check(not ids.has(r.id) and r.id != &"" and r.display_name != "", "%s id and name" % r.id)
		ids[r.id] = true
		check(r.poi_names.size() == r.poi_positions.size() and r.poi_names.size() >= 3, "%s has matching POIs" % r.id)
		for i in r.poi_positions.size():
			check(r.contains(r.poi_positions[i]), "%s POI '%s' lies inside its region" % [r.id, r.poi_names[i]])
		if r.scene != null:
			check(r.unload_radius > r.load_radius, "%s hysteresis" % r.id)
			var inst := r.scene.instantiate() as Node3D
			tree.root.add_child(inst)
			check(inst.find_children("*", "Collectible", true, false).size() >= 8, "%s has loot" % r.id)
			for c in inst.find_children("*", "Collectible", true, false):
				var oid := String((c as Collectible).object_id)
				check(not pickup_ids.has(oid) and oid.begins_with(String(r.id) + "."), "pickup id %s unique and prefixed" % oid)
				pickup_ids[oid] = true
			check(inst.find_children("*", "Inspectable", true, false).size() >= 2, "%s has notes" % r.id)
			inst.queue_free()
	await tree.process_frame
	check(book.find(&"village").danger == 1 and book.find(&"nope") == null, "lookup")
	check(book.region_at(Vector3(0, 0, 20)).id == &"farm", "spawn is in the farm")
	check(book.region_at(Vector3(190, 0, 30)).id == &"village", "village centre")
	check(book.region_at(Vector3(90, 0, 150)) == null, "open wilds belong to no region")


func test_streaming_loads_and_unloads_with_distance() -> void:
	await _boot()
	check(_rm.current != null and _rm.current.id == &"farm", "starts in the farm")
	check(_rm.loaded.is_empty(), "nothing streamed at the farm")
	var world := _main.get("world") as Node3D
	var nodes_before := world.get_child_count()
	var t0 := Time.get_ticks_msec()
	await _go(Vector3(95, 0.05, 30))
	check(_rm.is_loaded(&"village"), "village loaded when approaching")
	check(Time.get_ticks_msec() - t0 < 3000, "loaded fast enough (%d ms)" % (Time.get_ticks_msec() - t0))
	check(world.get_child_count() == nodes_before + 1, "exactly one region node added")
	await _go(Vector3(190, 0.05, 30))
	check(_rm.current.id == &"village", "inside the village")
	check(_player.is_on_floor() and absf(_player.global_position.y) < 0.2, "standing on the village ground (y=%.2f)" % _player.global_position.y)
	await _go(Vector3(0, 0.05, 26))
	check(not _rm.is_loaded(&"village"), "village unloaded after leaving")
	check(world.get_child_count() == nodes_before, "node count back to normal")
	await _go(Vector3(-95, 0.05, 30))
	check(_rm.is_loaded(&"depot") and not _rm.is_loaded(&"village"), "depot streams in on the other side")
	await _go(Vector3(0, 0.05, -95))
	check(_rm.is_loaded(&"marsh"), "marsh streams in from the north")
	await _teardown()


func test_entering_a_region_and_discovering_pois() -> void:
	await _boot()
	var entered: Array = []
	var found: Array = []
	_rm.region_entered.connect(func(d: RegionDef) -> void: entered.append(d.id))
	_rm.poi_discovered.connect(func(_r: RegionDef, n: String) -> void: found.append(n))
	await _go(Vector3(190, 0.05, 30))
	check(entered == [&"village"], "region_entered fired once (%s)" % [entered])
	check("Praça do poço" in found, "central POI discovered on arrival (%s)" % [found])
	var count := found.size()
	_rm.update_now()
	check(found.size() == count, "a POI is only discovered once")
	check(_rm.visited.has("village"), "visited recorded")
	await _go(Vector3(190 + 45, 0.05, 30 - 18))
	check("Igreja" in found, "church discovered when near")
	var d := _rm.to_dict()
	check(RegionManager.valid_dict(d) and d["discovered"].size() == _rm.discovered.size() and d["discovered"].size() > found.size(), "serialised (farm POIs included)")
	await _teardown()


func test_region_pickups_persist_across_unload_and_save() -> void:
	await _boot()
	await _go(Vector3(190, 0.05, 30))
	var village := _rm.loaded[&"village"] as Node3D
	var target: Collectible = village.find_children("*", "Collectible", true, false)[0]
	var oid := String(target.object_id)
	check(RegionManager.region_of(target) == &"village", "pickup knows its region")
	_player.teleport(target.global_position + Vector3(0, 0.05, 1.2), PI)
	await physics_frames(5)
	check(target.interact(_player).success and target.is_collected(), "took the pickup")
	await _go(Vector3(0, 0.05, 26))
	check(not _rm.is_loaded(&"village") and _rm.collected.has(oid), "unloading remembered it")
	await _go(Vector3(190, 0.05, 30))
	var again: Collectible = null
	for c in (_rm.loaded[&"village"] as Node3D).find_children("*", "Collectible", true, false):
		if String((c as Collectible).object_id) == oid:
			again = c
	check(again != null and again.is_collected(), "still taken after the region streams back in")
	# save while the village is unloaded, take the state away, load it back
	await _go(Vector3(0, 0.05, 26))
	check(_main.call("save_game", "v006_regions") == "", "saved with the village unloaded")
	_rm.collected.clear()
	_rm.discovered.clear()
	check(_main.call("load_game", "v006_regions") == "", "loaded")
	check(_rm.collected.has(oid), "collected pickup restored from the save")
	await _go(Vector3(190, 0.05, 30))
	for c in (_rm.loaded[&"village"] as Node3D).find_children("*", "Collectible", true, false):
		if String((c as Collectible).object_id) == oid:
			check((c as Collectible).is_collected(), "and applied when the region loads")
	await _teardown()


func test_bad_region_saves_are_rejected() -> void:
	check(RegionManager.valid_dict({"collected": [], "discovered": []}), "minimal dict valid")
	check(not RegionManager.valid_dict({"collected": ["../x"], "discovered": []}), "path traversal id rejected")
	check(not RegionManager.valid_dict({"collected": [1], "discovered": []}), "non string rejected")
	check(not RegionManager.valid_dict({"collected": "a", "discovered": []}), "wrong container rejected")
	check(not RegionManager.valid_dict({"collected": [], "discovered": [], "visited": 3}), "visited type checked")
	var many: Array = []
	for i in 600:
		many.append("d%d" % i)
	check(not RegionManager.valid_dict({"collected": [], "discovered": many}), "too many entries rejected")
	await _boot()
	var d := GameState.capture(_main)
	var bad := d.duplicate(true)
	bad["regions"] = {"collected": [42], "discovered": []}
	check(GameState.validate(_main, bad) != "", "GameState refuses bad regions")
	check(GameState.validate(_main, d) == "", "good capture accepted")
	await _teardown()


func test_map_opens_pauses_and_projects_correctly() -> void:
	await _boot()
	var nav := _main.get("nav") as NavHud
	check(nav != null, "nav hud exists")
	nav.set_map_open(true)
	check(nav.map_open and tree.paused, "map open pauses")
	nav.set_map_open(false)
	check(not nav.map_open and not tree.paused, "closed")
	var book := _rm.book
	var bounds := NavHud.map_bounds(book)
	for r in book.regions:
		check(bounds.encloses(r.rect()), "%s inside the map bounds" % r.id)
	var view := Rect2(Vector2(60, 70), Vector2(800, 500))
	var p := NavHud.world_to_map(Vector3(0, 0, 0), bounds, view)
	check(view.has_point(p), "world origin lands on the map view")
	var north := NavHud.world_to_map(Vector3(0, 0, -100), bounds, view)
	var south := NavHud.world_to_map(Vector3(0, 0, 100), bounds, view)
	check(north.y < south.y, "north (-Z) is above south")
	var east := NavHud.world_to_map(Vector3(100, 0, 0), bounds, view)
	var west := NavHud.world_to_map(Vector3(-100, 0, 0), bounds, view)
	check(east.x > west.x, "east is to the right")
	await _teardown()


func test_banner_and_toast_texts() -> void:
	await _boot()
	var nav := _main.get("nav") as NavHud
	await _go(Vector3(-190, 0.05, 30))
	check(nav.get("_banner").text == "Depósito Industrial", "banner shows the region name (%s)" % nav.get("_banner").text)
	check(nav.get("_poi_toast").text.begins_with("Descoberto"), "POI toast shown")
	await _teardown()
