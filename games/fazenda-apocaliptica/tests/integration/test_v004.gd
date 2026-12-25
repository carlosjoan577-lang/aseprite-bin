extends TestSuite
## V004 Construção: new parts, snapping, durability, repair, creature vs wall, workbench, chest, scale.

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
	_give("plank", 80)
	_give("scrap_metal", 30)


func _teardown() -> void:
	tree.paused = false
	for a in InputSetup.ACTIONS:
		Input.action_release(a)
	_main.queue_free()
	await tree.process_frame


func _part(id: String) -> BuildPartDef:
	return _mgr.catalog.find(StringName(id))


func _give(id: String, n: int) -> void:
	_player.inventory.add(load("res://resources/items/%s.tres" % id) as ItemDef, n)


func _place(id: String, x: float, z: float, y: float = 0.0, yaw: float = 0.0) -> PlacedStructure:
	var r := _mgr.place(_part(id), Transform3D(Basis(Vector3.UP, yaw), Vector3(x, y, z)), _player)
	check(r.success, "placed %s (msg=%s)" % [id, r.message])
	return r.payload as PlacedStructure


func test_catalog_has_the_new_parts_with_valid_data() -> void:
	var cat := load("res://resources/build/catalog.tres") as BuildCatalog
	for id in ["wooden_platform", "wooden_wall", "wooden_doorway", "wooden_window", "wooden_roof", "wooden_stairs", "wooden_fence", "storage_chest", "workbench"]:
		var p := cat.find(StringName(id))
		check(p != null, "%s in the catalog" % id)
		if p == null:
			continue
		check(p.scene != null and p.durability > 0.0 and not p.cost.is_empty(), "%s has scene, durability and cost" % id)
		var inst := p.scene.instantiate()
		check(inst is PlacedStructure, "%s root is a PlacedStructure" % id)
		inst.free()
	check(cat.find(&"wooden_platform").snap_grid == Vector2(2, 2) and cat.find(&"wooden_wall").snap_edge, "snap data set")


func test_snap_grid_aligns_floors_to_the_neighbour() -> void:
	var cat := load("res://resources/build/catalog.tres") as BuildCatalog
	var floor_part := cat.find(&"wooden_platform")
	var neighbour := {"part": floor_part, "xf": Transform3D(Basis(Vector3.UP, 0.0), Vector3(10, 0, 10))}
	var raw := Transform3D(Basis(Vector3.UP, 0.0), Vector3(11.7, 0, 10.3))
	var snapped := BuildSnap.snap(floor_part, raw, [neighbour])
	check(snapped.origin.is_equal_approx(Vector3(12, 0, 10)), "snaps to the neighbouring cell (%s)" % snapped.origin)
	var rotated := {"part": floor_part, "xf": Transform3D(Basis(Vector3.UP, PI * 0.5), Vector3(10, 0, 10))}
	var s2 := BuildSnap.snap(floor_part, Transform3D(Basis(), Vector3(10.3, 0, 11.8)), [rotated])
	check(s2.basis.is_equal_approx(rotated["xf"].basis), "adopts the neighbour's rotation")
	var far := BuildSnap.snap(floor_part, Transform3D(Basis(), Vector3(30, 0, 30)), [neighbour])
	check(far.origin == Vector3(30, 0, 30), "far away stays free")
	var on_itself := BuildSnap.snap(floor_part, Transform3D(Basis(), Vector3(10.2, 0, 9.9)), [neighbour])
	check(on_itself.origin == Vector3(10.2, 0, 9.9), "aiming at the neighbour's own cell does not snap")
	check(BuildSnap.snap(null, raw, [neighbour]) == raw, "null part is harmless")


func test_snap_edge_puts_walls_on_the_platform_rim() -> void:
	var cat := load("res://resources/build/catalog.tres") as BuildCatalog
	var floor_part := cat.find(&"wooden_platform")
	var wall := cat.find(&"wooden_wall")
	var n := {"part": floor_part, "xf": Transform3D(Basis(), Vector3(0, 0, 0))}
	var north := BuildSnap.snap(wall, Transform3D(Basis(), Vector3(0.2, 0.2, 0.7)), [n])
	check(north.origin.is_equal_approx(Vector3(0, 0.2, 1)), "wall on the +z edge, on top of the floor (%s)" % north.origin)
	check(north.basis.is_equal_approx(Basis()), "long axis along x there")
	var east := BuildSnap.snap(wall, Transform3D(Basis(), Vector3(0.8, 0.2, -0.1)), [n])
	check(east.origin.is_equal_approx(Vector3(1, 0.2, 0)), "wall on the +x edge")
	check(east.basis.is_equal_approx(Basis(Vector3.UP, PI * 0.5)), "turned 90 degrees")
	var none := BuildSnap.snap(wall, Transform3D(Basis(), Vector3(5, 0, 5)), [n])
	check(none.origin == Vector3(5, 0, 5), "no edge in range, unchanged")


func test_house_of_new_parts_can_be_built_and_walked_into() -> void:
	await _boot()
	var base := _place("wooden_platform", SITE.x, SITE.z)
	_place("wooden_platform", SITE.x + 2.0, SITE.z)
	_place("wooden_doorway", SITE.x, SITE.z + 1.0, 0.2)
	_place("wooden_window", SITE.x, SITE.z - 1.0, 0.2)
	_place("wooden_fence", SITE.x + 4.0, SITE.z + 1.0, 0.2)
	_place("wooden_roof", SITE.x, SITE.z, 2.6)
	check(_mgr.structures.size() == 6, "six structures")
	await physics_frames(3)
	# walk through the doorway opening: from outside (+z) to inside along x = SITE.x
	_player.teleport(Vector3(SITE.x, 0.25, SITE.z + 2.6), 0.0)
	await physics_frames(5)
	Input.action_press(&"move_forward")
	await physics_frames(90)
	Input.action_release(&"move_forward")
	check(_player.global_position.z < SITE.z + 0.6, "walked through the doorway (z=%.2f)" % _player.global_position.z)
	check(base.health == base.part.durability, "fresh structure at full health")
	await _teardown()


func test_walls_block_but_window_and_door_have_openings() -> void:
	await _boot()
	var door := _place("wooden_doorway", SITE.x - 3.0, SITE.z, 0.0, 0.0)
	var win := _place("wooden_window", SITE.x, SITE.z, 0.0, 0.0)
	var wall := _place("wooden_wall", SITE.x + 3.0, SITE.z, 0.0, 0.0)
	await physics_frames(3)
	var space := (_main.get("world") as Node3D).get_world_3d().direct_space_state
	for case in [[door, 1.2, false], [door, 2.2, true], [win, 1.3, false], [win, 0.4, true], [wall, 1.2, true]]:
		var st: Node3D = case[0]
		var q := PhysicsRayQueryParameters3D.create(st.global_position + Vector3(0, case[1], 3), st.global_position + Vector3(0, case[1], -3), 1)
		var hit := not space.intersect_ray(q).is_empty()
		check(hit == case[2], "%s at height %.1f %s" % [st.part.id, case[1], "blocked" if case[2] else "open"])
	await _teardown()


func test_stairs_are_climbable_by_the_player() -> void:
	await _boot()
	var stairs := _place("wooden_stairs", SITE.x, SITE.z, 0.0, PI)
	await physics_frames(3)
	check(stairs != null, "stairs built")
	_player.teleport(Vector3(SITE.x, 0.1, SITE.z + 2.6), 0.0)
	await physics_frames(10)
	Input.action_press(&"move_forward")
	var top := 0.0
	for k in 120:
		await physics_frames(1)
		top = maxf(top, _player.global_position.y)
	Input.action_release(&"move_forward")
	check(top > 1.0, "climbed to the top of the stairs (max y=%.2f)" % top)
	await _teardown()


func test_damage_repair_and_destruction() -> void:
	await _boot()
	var wall := _place("wooden_wall", SITE.x, SITE.z)
	var hp: float = wall.part.durability
	check(not wall.take_damage(hp * 0.5), "half damage does not destroy")
	check_near(wall.health_ratio(), 0.5, 0.001, "ratio")
	check(not wall.take_damage(-5.0) and not wall.take_damage(NAN), "bad damage ignored")
	_player.teleport(Vector3(SITE.x, 0.05, SITE.z + 3.0), 0.0)
	_player.inventory.remove(&"repair_kit", 99)
	var planks_before := _player.inventory.count(&"plank")
	var r := _mgr.repair(wall, _player)
	check(r.success and _player.inventory.count(&"plank") == planks_before - 1, "plank repair spends one plank")
	check_near(wall.health, hp * 0.5 + hp * BuildManager.PLANK_REPAIR_FRACTION, 0.01, "plank repairs 40%")
	_give("repair_kit", 1)
	check(_mgr.repair(wall, _player).success and wall.health == hp, "kit repairs fully")
	check(not _mgr.repair(wall, _player).success, "no repair needed at full health")
	var id := wall.name
	check(wall.take_damage(hp), "lethal damage reports destruction")
	await tree.process_frame
	check(not _mgr.structures.has(id), "destroyed structure left the manager")
	check(not _mgr.repair(null, _player).success, "repair null is safe")
	await _teardown()


func test_health_survives_save_and_load_and_bad_hp_is_rejected() -> void:
	await _boot()
	var wall := _place("wooden_wall", SITE.x, SITE.z)
	wall.take_damage(30.0)
	var data := _mgr.serialize()
	check(_mgr.validate(data), "valid")
	wall.repair(1000.0)
	check(_mgr.restore(data), "restored")
	var back := _mgr.structures.values()[0] as PlacedStructure
	check_near(back.health, back.part.durability - 30.0, 0.01, "damage persisted")
	var bad := data.duplicate(true)
	bad["structures"][0]["hp"] = -4.0
	check(not _mgr.validate(bad), "negative hp rejected")
	bad["structures"][0]["hp"] = "x"
	check(not _mgr.validate(bad), "non numeric hp rejected")
	await _teardown()


func test_creature_breaks_a_wall_between_it_and_the_player() -> void:
	await _boot()
	var wall := _place("wooden_wall", SITE.x, SITE.z + 0.0, 0.0, 0.0)
	await physics_frames(3)
	var errante := (load("res://scenes/creatures/errante.tscn") as PackedScene).instantiate() as Errante
	(_main.get("world") as Node3D).add_child(errante)
	errante.global_position = Vector3(SITE.x, 0.05, SITE.z + 1.6)
	_player.teleport(Vector3(SITE.x, 0.05, SITE.z - 1.6), 0.0)
	await physics_frames(5)
	errante.call("_set_state", Errante.State.CHASE)
	var before := wall.health
	for i in 600:
		await physics_frames(1)
		if wall.health < before or not is_instance_valid(wall):
			break
	check(not is_instance_valid(wall) or wall.health < before, "the creature damaged the wall")
	check(_player.vitals.health == _player.vitals.config.max_health, "player untouched behind the wall")
	await _teardown()


func test_workbench_unlocks_station_recipes() -> void:
	await _boot()
	var book := load("res://resources/recipes/recipe_book.tres") as RecipeBook
	var kit: RecipeDef
	for r in book.recipes:
		if r.id == &"repair_kit":
			kit = r
	check(kit != null and kit.station == &"workbench", "repair kit needs the workbench")
	check(Crafting.block_reason(_player.inventory, kit, &"") != "", "blocked without a station")
	check(Workbench.station_near(tree, _player.global_position) == &"", "no bench nearby")
	var bench := _place("workbench", SITE.x, SITE.z)
	_player.teleport(bench.global_position + Vector3(0, 0.05, 2.0), 0.0)
	check(Workbench.station_near(tree, _player.global_position) == Workbench.STATION, "bench in reach")
	check(Crafting.craft(_player.inventory, kit, Workbench.STATION).success, "crafted at the bench")
	check(_player.inventory.count(&"repair_kit") == 1, "kit received")
	_player.teleport(bench.global_position + Vector3(10, 0.05, 0), 0.0)
	check(Workbench.station_near(tree, _player.global_position) == &"", "out of reach again")
	await _teardown()


func test_placed_chest_keeps_items_through_save_and_load() -> void:
	await _boot()
	var st := _place("storage_chest", SITE.x, SITE.z) as ChestStructure
	st.chest.inventory.add(load("res://resources/items/stone.tres") as ItemDef, 7)
	check(_main.call("save_game", "v004_chest") == "", "saved")
	st.chest.inventory.remove(&"stone", 7)
	check(_main.call("load_game", "v004_chest") == "", "loaded")
	var back := _mgr.structures.values()[0] as ChestStructure
	check(back.chest.inventory.count(&"stone") == 7, "contents restored")
	await _teardown()


func test_hundreds_of_structures_stay_fast_and_savable() -> void:
	await _boot()
	var part := _part("wooden_platform")
	var t0 := Time.get_ticks_msec()
	for i in 300:
		var xf := Transform3D(Basis(), Vector3(-25.0 + (i % 25) * 2.0, 0.0, 6.0 + (i / 25) * 2.0))
		_mgr._spawn(part, xf, StringName("build_%04d" % (1000 + i)))
	_mgr.refresh()
	var spawn_ms := Time.get_ticks_msec() - t0
	check(_mgr.structures.size() == 300, "300 structures")
	check(spawn_ms < 4000, "spawned in %d ms" % spawn_ms)
	var t1 := Time.get_ticks_msec()
	var data := _mgr.serialize()
	var ser_ms := Time.get_ticks_msec() - t1
	check(ser_ms < 500, "serialized in %d ms" % ser_ms)
	t1 = Time.get_ticks_msec()
	check(_mgr.validate(data), "valid")
	var val_ms := Time.get_ticks_msec() - t1
	check(val_ms < 4000, "validated in %d ms" % val_ms)
	t1 = Time.get_ticks_msec()
	check(_mgr.neighbours_near(Vector3(0, 0, 10)).size() > 0, "neighbour query works")
	check(Time.get_ticks_msec() - t1 < 50, "neighbour query is cheap")
	await _teardown()
