extends TestSuite
## V001.3 on the real farm: pockets, hunger, stamina, the garden loop, inventory menu, death.

const MAIN_SCENE := "res://scenes/bootstrap/main.tscn"

var _main: Node3D
var _player: Player
var _inter: PlayerInteractor


func _boot() -> void:
	_main = (load(MAIN_SCENE) as PackedScene).instantiate() as Node3D
	tree.root.add_child(_main)
	await tree.process_frame
	await physics_frames(30)
	_player = _main.get("player") as Player
	_inter = _player.get_node("Interactor") as PlayerInteractor


func _teardown() -> void:
	tree.paused = false
	for a in InputSetup.ACTIONS:
		Input.action_release(a)
	_main.queue_free()
	await tree.process_frame


func _world() -> Node3D:
	return _main.get("world") as Node3D


func _item(id: String) -> ItemDef:
	return load("res://resources/items/%s.tres" % id) as ItemDef


func _marker(n: String) -> Vector3:
	return (_world().get_node(n) as Marker3D).global_position


func _plot(i: int) -> FarmPlot:
	return _world().get_node("Garden/Plot%02d" % i) as FarmPlot


func test_player_has_inventory_and_vitals() -> void:
	await _boot()
	check(_player.inventory != null and _player.inventory.slot_count() == _player.config.inventory_slots, "inventory sized by config")
	check(_player.vitals != null and _player.vitals.health == 100.0, "vitals present")
	await _teardown()


func test_world_contains_everything_needed_for_the_loop() -> void:
	await _boot()
	var found := {}
	for n in tree.get_nodes_in_group(&"interactable"):
		if n is Collectible:
			found[(n as Collectible).item.id] = true
	for id in [&"hoe", &"watering_can", &"corn_seed", &"ration", &"wood_log", &"stone", &"scrap_metal"]:
		check(found.has(id), "farm has a %s pickup" % id)
	check(_plot(1) != null and _plot(4) != null, "garden plots exist")
	await _teardown()


func test_hunger_over_time_and_eating() -> void:
	await _boot()
	GameClock.advance(1200.0)  # 20 simulated minutes
	check(_player.vitals.food < 60.0 and _player.vitals.food > 40.0, "food fell about 48 (food=%.1f)" % _player.vitals.food)
	_player.inventory.add(_item("ration"), 2)
	var slot := -1
	for i in _player.inventory.slot_count():
		if _player.inventory.get_item(i) != null:
			slot = i
	var before := _player.vitals.food
	var res := _player.use_inventory_slot(slot)
	check(res.success, "ration eaten (msg=%s)" % res.message)
	check_near(_player.vitals.food, minf(before + 35.0, 100.0), 0.01, "food +35")
	check(_player.inventory.count(&"ration") == 1, "one ration consumed")
	_player.vitals.food = 100.0
	var again := _player.use_inventory_slot(slot)
	check(not again.success and _player.inventory.count(&"ration") == 1, "refused at full food and the item is kept")
	check(not _player.use_inventory_slot(0 if slot != 0 else 1).success, "empty slot refused")
	await _teardown()


func test_exhausted_player_loses_sprint_speed() -> void:
	await _boot()
	_player.teleport(Vector3(-45.0, 0.05, 30.0), -PI / 2.0)  # along the road: 90 m of free ground ahead
	Input.action_press(&"move_forward")
	Input.action_press(&"sprint")
	await physics_frames(60)
	check_near(Vector2(_player.velocity.x, _player.velocity.z).length(), _player.config.sprint_speed, 0.15, "sprinting at full stamina")
	await physics_frames(300)
	check(_player.vitals.exhausted, "exhausted after ~6 s of sprinting (stamina=%.1f)" % _player.vitals.stamina)
	check(not _player.is_sprinting, "no longer sprinting")
	check_near(Vector2(_player.velocity.x, _player.velocity.z).length(), _player.config.walk_speed, 0.15, "slowed to walk speed")
	await _teardown()


func test_jump_needs_stamina() -> void:
	await _boot()
	_player.vitals.stamina = 3.0
	Input.action_press(&"jump")
	await physics_frames(3)
	Input.action_release(&"jump")
	check(_player.global_position.y < 0.05, "no jump with 3 stamina (y=%.2f)" % _player.global_position.y)
	_player.vitals.stamina = 100.0
	Input.action_press(&"jump")
	await physics_frames(10)
	Input.action_release(&"jump")
	check(_player.global_position.y > 0.1, "jumps with stamina (y=%.2f)" % _player.global_position.y)
	check(_player.vitals.stamina < 100.0, "jump spent stamina")
	await _teardown()


func test_garden_loop_end_to_end_through_the_interactor() -> void:
	await _boot()
	var plot := _plot(1)
	var inv := _player.inventory
	_player.teleport(_marker("GardenApproach"), PI)
	_player.look(Vector2(0.0, 0.98))
	await physics_frames(12)
	check(_inter.focus == plot, "plot focused (focus=%s)" % _inter.focus)
	check(_inter.prompt() == "Precisa de uma enxada", "needs a hoe first (got '%s')" % _inter.prompt())
	check(not _inter.try_interact().success and plot.state == FarmPlot.State.WILD, "till refused without hoe")
	inv.add(_item("hoe"), 1)
	check(_inter.prompt() == "Preparar solo", "prompt till (got '%s')" % _inter.prompt())
	check(_inter.try_interact().success and plot.state == FarmPlot.State.TILLED, "tilled")
	check(_inter.prompt() == "Precisa de sementes", "needs seed (got '%s')" % _inter.prompt())
	inv.add(_item("corn_seed"), 2)
	check(_inter.try_interact().success and plot.state == FarmPlot.State.PLANTED, "planted")
	check(inv.count(&"corn_seed") == 1, "one seed consumed")
	check(_inter.prompt() == "Precisa de um regador", "needs a can (got '%s')" % _inter.prompt())
	inv.add(_item("watering_can"), 1)
	check(_inter.try_interact().success and plot.moisture == 1.0, "watered")
	check(_inter.prompt().begins_with("Crescendo"), "growing, interaction blocked (got '%s')" % _inter.prompt())
	check(not _inter.try_interact().success, "cannot water a wet plot")
	GameClock.advance(130.0)
	check(not plot.is_ripe() and plot.stage() >= 1, "after 130 s still growing, stage %d" % plot.stage())
	check(_inter.prompt() == "Regar", "dry again, asks for water (got '%s')" % _inter.prompt())
	check(_inter.try_interact().success, "watered again")
	GameClock.advance(60.0)
	check(plot.is_ripe(), "ripe after enough wet time (growth=%.1f)" % plot.growth)
	check(_inter.prompt() == "Colher Milho", "harvest prompt (got '%s')" % _inter.prompt())
	check(_inter.try_interact().success, "harvested")
	check(inv.count(&"corn") == 3 and inv.count(&"corn_seed") == 2, "3 corn and 1 seed back (corn=%d seeds=%d)" % [inv.count(&"corn"), inv.count(&"corn_seed")])
	check(plot.state == FarmPlot.State.TILLED and plot.growth == 0.0, "plot is ready for replanting")
	await _teardown()


func test_full_inventory_blocks_pickup_and_harvest() -> void:
	await _boot()
	var inv := _player.inventory
	var stone := _item("stone")
	inv.add(stone, stone.stack_size * inv.slot_count())
	check(inv.free_space_for(stone) == 0, "inventory is full")
	var log_node := _world().get_node("Pickups/Log01") as Collectible
	_player.teleport(log_node.global_position + Vector3(0, 0, 1.5), 0.0)
	_player.look(Vector2(0.0, 0.9))
	await physics_frames(12)
	check(_inter.prompt() == "Inventário cheio", "pickup blocked (got '%s')" % _inter.prompt())
	check(not log_node.interact(_player).success and is_instance_valid(log_node), "log stays in the world")
	var plot := _plot(2)
	plot.crop = load("res://resources/crops/corn.tres") as CropDef
	plot.state = FarmPlot.State.PLANTED
	plot.growth = plot.crop.total_growth_time()
	_player.teleport(plot.global_position + Vector3(0, 0, -1.2), 0.0)
	check(plot.get_block_reason(_player) == "Inventário cheio", "harvest blocked while full")
	check(plot.is_ripe(), "crop stays ripe, nothing lost")
	await _teardown()


func test_partial_pickup_leaves_the_remainder() -> void:
	await _boot()
	var inv := _player.inventory
	var scrap := _item("scrap_metal")
	inv.add(scrap, scrap.stack_size * (inv.slot_count() - 1) + scrap.stack_size - 1)  # room for exactly 1
	var node := _world().get_node("Pickups/Scrap03") as Collectible  # amount 3
	_player.teleport(node.global_position + Vector3(0, 0, 1.2), 0.0)
	var res := node.interact(_player)
	check(res.success, "partial pickup succeeds (msg=%s)" % res.message)
	check(inv.free_space_for(scrap) == 0 and node.amount == 2 and is_instance_valid(node) and not node.is_queued_for_deletion(), "2 stay in the world")
	await _teardown()


func test_inventory_menu_move_split_use_and_craft() -> void:
	await _boot()
	var menu := _main.get_node("InventoryMenu") as InventoryMenu
	var inv := _player.inventory
	inv.add(_item("ration"), 4)
	inv.add(_item("wood_log"), 3)
	inv.add(_item("corn"), 1)
	var ev := InputEventAction.new()
	ev.action = &"inventory"
	ev.pressed = true
	Input.parse_input_event(ev)
	await physics_frames(3)
	check(menu.visible and tree.paused, "Tab opens the menu and pauses")
	check(not _player.input_enabled, "player input disabled while open")
	check(menu.slot_buttons.size() == inv.slot_count(), "one button per slot")
	check(menu.slot_buttons[0].text.contains("Lata") and menu.slot_buttons[0].text.contains("x4"), "slot 0 shows ration x4 (%s)" % menu.slot_buttons[0].text)
	# split 4 -> 2 + 2
	menu.slot_buttons[0].pressed.emit()
	check(not menu.split_button.disabled and not menu.use_button.disabled, "split and use enabled for rations")
	menu.split_button.pressed.emit()
	check(inv.get_count(0) == 2 and inv.count(&"ration") == 4, "split kept the total")
	# slot 0 is still selected after the split: clicking slot 10 (empty) moves the stack there
	menu.slot_buttons[10].pressed.emit()
	check(inv.get_item(10) != null and inv.get_item(0) == null, "moved to slot 10")
	# use: food is full, refused and kept
	_player.vitals.food = 100.0
	menu.slot_buttons[10].pressed.emit()
	menu.use_button.pressed.emit()
	check(inv.count(&"ration") == 4, "not wasted at full food")
	_player.vitals.food = 10.0
	menu.use_button.pressed.emit()
	check(inv.count(&"ration") == 3 and _player.vitals.food > 40.0, "ration used when hungry (food=%.1f)" % _player.vitals.food)
	# craft: roasted corn needs corn + log; plank needs log
	var roasted_idx := -1
	for i in menu.recipe_buttons.size():
		if menu.recipe_buttons[i].text.begins_with("Milho assado"):
			roasted_idx = i
	check(roasted_idx >= 0 and not menu.recipe_buttons[roasted_idx].disabled, "roasted corn craftable")
	menu.recipe_buttons[roasted_idx].pressed.emit()
	check(inv.count(&"roasted_corn") == 1 and inv.count(&"corn") == 0 and inv.count(&"wood_log") == 2, "crafted: corn and a log consumed")
	check(menu.recipe_buttons[roasted_idx].disabled, "button disables when ingredients are gone")
	# Esc closes the inventory first, not the pause menu
	var esc := InputEventAction.new()
	esc.action = &"pause"
	esc.pressed = true
	Input.parse_input_event(esc)
	await physics_frames(3)
	check(not menu.visible and not tree.paused and _player.input_enabled, "Esc closed the inventory and resumed")
	check(not (_main.get("pause_menu") as PauseMenu).visible, "pause menu stayed closed")
	await _teardown()


func test_death_respawns_with_half_vitals_and_keeps_inventory() -> void:
	await _boot()
	_player.inventory.add(_item("stone"), 5)
	_player.teleport(Vector3(20, 0.05, 20), 0.0)
	_player.vitals.take_damage(1000.0)
	await physics_frames(3)
	check(not _player.vitals.dead, "revived")
	check_near(_player.vitals.health, 50.0, 0.01, "half health")
	check_near(_player.vitals.food, 50.0, 0.01, "half food")
	check(_player.global_position.distance_to(_marker("PlayerSpawn")) < 0.5, "back at the spawn")
	check(_player.inventory.count(&"stone") == 5, "inventory kept")
	await _teardown()
