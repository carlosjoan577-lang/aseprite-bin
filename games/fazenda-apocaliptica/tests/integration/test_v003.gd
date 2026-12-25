extends TestSuite
## V003 Agricultura: crops, nutrients, water, withering, storage, calendar, persistence.

const MAIN_SCENE := "res://scenes/bootstrap/main.tscn"

var _main: Node3D
var _player: Player


func _boot() -> void:
	_main = (load(MAIN_SCENE) as PackedScene).instantiate() as Node3D
	tree.root.add_child(_main)
	await tree.process_frame
	await physics_frames(30)
	_player = _main.get("player") as Player
	_player.inventory.add(_item("hoe"), 1)
	_player.inventory.add(_item("watering_can"), 1)


func _teardown() -> void:
	for a in InputSetup.ACTIONS:
		Input.action_release(a)
	_main.queue_free()
	await tree.process_frame


func _item(id: String) -> ItemDef:
	return load("res://resources/items/%s.tres" % id) as ItemDef


func _world() -> Node3D:
	return _main.get("world") as Node3D


func _plot(i: int) -> FarmPlot:
	return _world().get_node("Garden/Plot%02d" % i) as FarmPlot


func _near(plot: FarmPlot) -> void:
	_player.teleport(plot.global_position + Vector3(0, 0, -1.3), 0.0)


func test_crop_book_data_is_consistent() -> void:
	var book := load("res://resources/crops/crop_book.tres") as CropBook
	check(book.crops.size() == 4, "four crops")
	var ids := {}
	for c in book.crops:
		check(c.seed_item != null and c.yield_item != null, "%s has items" % c.id)
		check(c.total_growth_time() > 0.0 and c.moisture_drain > 0.0, "%s has timings" % c.id)
		check(c.nutrient_use > 0.0 and c.nutrient_use < 1.0 and c.wither_after > 0.0, "%s has soil data" % c.id)
		check(book.for_seed(c.seed_item.id) == c and book.by_id(c.id) == c, "%s lookups" % c.id)
		ids[c.id] = true
	check(ids.size() == 4, "ids unique")
	check(book.by_id(&"nope") == null, "unknown crop is null")


func test_nutrients_change_growth_speed_and_harvest_depletes() -> void:
	var crop := (load("res://resources/crops/corn.tres") as CropDef).duplicate() as CropDef
	crop.wither_after = 1.0e9
	var rich := FarmPlot.new()
	rich.crop = crop
	rich.object_id = &"t.rich"
	var poor := FarmPlot.new()
	poor.crop = crop
	poor.object_id = &"t.poor"
	tree.root.add_child(rich)
	tree.root.add_child(poor)
	await tree.process_frame
	for p in [rich, poor]:
		(p as FarmPlot).state = FarmPlot.State.PLANTED
		(p as FarmPlot).moisture = 1.0
	rich.nutrients = 1.0
	poor.nutrients = 0.0
	rich.simulate(60.0)
	poor.simulate(60.0)
	check_near(rich.growth, 60.0 * FarmPlot.MAX_GROWTH_RATE, 0.01, "rich soil grows at the max rate")
	check_near(poor.growth, 60.0 * FarmPlot.MIN_GROWTH_RATE, 0.01, "poor soil grows at the min rate")
	rich.queue_free()
	poor.queue_free()


func test_harvest_consumes_nutrients_and_fallow_restores_them() -> void:
	await _boot()
	var plot := _plot(1)
	plot.crop = load("res://resources/crops/corn.tres") as CropDef
	plot.state = FarmPlot.State.PLANTED
	plot.growth = plot.crop.total_growth_time()
	plot.nutrients = 0.8
	_near(plot)
	var r := plot.interact(_player)
	check(r.success and plot.state == FarmPlot.State.TILLED, "harvested")
	check_near(plot.nutrients, 0.8 - plot.crop.nutrient_use, 0.001, "nutrients spent")
	var before := plot.nutrients
	plot.simulate(1800.0)
	check_near(plot.nutrients, before + 1800.0 * FarmPlot.FALLOW_REGEN, 0.001, "fallow regenerates")
	plot.simulate(1.0e7)
	check(plot.nutrients == 1.0, "capped at 1")
	await _teardown()


func test_compost_restores_nutrients_before_planting() -> void:
	await _boot()
	var plot := _plot(2)
	plot.state = FarmPlot.State.TILLED
	plot.nutrients = 0.1
	_player.inventory.add(_item("compost"), 2)
	_player.inventory.add(_item("corn_seed"), 1)
	_near(plot)
	check(plot.get_prompt(_player) == "Adubar solo", "prompt asks for compost first")
	check(plot.interact(_player).success, "fertilised")
	check_near(plot.nutrients, 0.1 + FarmPlot.COMPOST_NUTRIENTS, 0.001, "nutrients up")
	check(_player.inventory.count(&"compost") == 1, "one compost used")
	check(plot.get_prompt(_player) == "Plantar Milho", "now offers planting (%s)" % plot.get_prompt(_player))
	await _teardown()


func test_plant_picks_the_crop_from_the_seeds_carried() -> void:
	await _boot()
	var plot := _plot(3)
	plot.state = FarmPlot.State.TILLED
	_near(plot)
	check(plot.get_block_reason(_player) == "Precisa de sementes", "no seeds, no planting")
	_player.inventory.add(_item("tomato_seed"), 1)
	check(plot.get_prompt(_player) == "Plantar Tomate", "tomato offered")
	check(plot.interact(_player).success and plot.crop.id == &"tomato", "tomato planted")
	check(not _player.inventory.has(&"tomato_seed"), "seed consumed")
	await _teardown()


func test_watering_needs_charges_and_the_well_refills() -> void:
	await _boot()
	var plot := _plot(4)
	plot.crop = load("res://resources/crops/corn.tres") as CropDef
	plot.state = FarmPlot.State.PLANTED
	plot.moisture = 0.0
	_near(plot)
	_player.water = 0
	check(plot.get_block_reason(_player) == "Regador vazio: encha no poço", "empty can blocks watering")
	var well := _world().get_node("Props/Well") as WaterSource
	_player.teleport(well.global_position + Vector3(0, 0, -1.5), 0.0)
	check(well.interact(_player).success and _player.water == Player.WATER_MAX, "well refills")
	check(not well.interact(_player).success, "full can refuses")
	_near(plot)
	check(plot.interact(_player).success and plot.moisture == 1.0, "watered")
	check(_player.water == Player.WATER_MAX - 1, "one charge spent")
	_player.inventory.remove(&"watering_can", 1)
	_player.teleport(well.global_position + Vector3(0, 0, -1.5), 0.0)
	check(not well.interact(_player).success, "well needs the can")
	await _teardown()


func test_drought_withers_the_plant_and_the_hoe_clears_it() -> void:
	await _boot()
	var plot := _plot(5)
	plot.crop = load("res://resources/crops/corn.tres") as CropDef
	plot.state = FarmPlot.State.PLANTED
	plot.moisture = 0.0
	plot.simulate(plot.crop.wither_after - 1.0)
	check(plot.state == FarmPlot.State.PLANTED, "still alive just before the limit")
	plot.moisture = 0.5
	plot.simulate(10.0)
	check_near(plot.dry_time, 0.0, 0.001, "water resets the drought counter")
	plot.moisture = 0.0
	plot.simulate(plot.crop.wither_after + 1.0)
	check(plot.state == FarmPlot.State.WITHERED, "withered after the drought")
	_near(plot)
	check(plot.get_prompt(_player) == "Limpar planta seca", "prompt")
	_player.inventory.remove(&"hoe", 1)
	check(not plot.get_block_reason(_player).is_empty(), "needs the hoe")
	_player.inventory.add(_item("hoe"), 1)
	check(plot.interact(_player).success and plot.state == FarmPlot.State.TILLED, "cleared back to tilled")
	await _teardown()


func test_ripe_crops_do_not_wither() -> void:
	await _boot()
	var plot := _plot(6)
	plot.crop = load("res://resources/crops/corn.tres") as CropDef
	plot.state = FarmPlot.State.PLANTED
	plot.growth = plot.crop.total_growth_time()
	plot.moisture = 0.0
	plot.simulate(1.0e6)
	check(plot.state == FarmPlot.State.PLANTED and plot.is_ripe(), "ripe crop waits")
	await _teardown()


func test_plot_state_roundtrip_and_v1_compatibility() -> void:
	await _boot()
	var plot := _plot(7)
	plot.crop = load("res://resources/crops/wheat.tres") as CropDef
	plot.state = FarmPlot.State.WITHERED
	plot.nutrients = 0.33
	plot.dry_time = 99.0
	var d := plot.to_dict()
	var other := _plot(8)
	check(other.from_dict(d), "loads v2")
	check(other.state == FarmPlot.State.WITHERED and other.crop.id == &"wheat", "state and crop restored")
	check_near(other.nutrients, 0.33, 0.0001, "nutrients restored")
	check(other.can_load({"v": 1, "state": 1, "growth": 0.0, "moisture": 0.0}), "old v1 data still loads")
	var bad := d.duplicate()
	bad["crop"] = "../evil"
	check(not other.can_load(bad), "unknown crop rejected")
	bad = d.duplicate()
	bad["nutrients"] = -1.0
	check(not other.can_load(bad), "negative nutrients rejected")
	bad = d.duplicate()
	bad["state"] = 9
	check(not other.can_load(bad), "state out of range rejected")
	await _teardown()


func test_new_recipes_craft() -> void:
	await _boot()
	var book := load("res://resources/recipes/recipe_book.tres") as RecipeBook
	var inv := _player.inventory
	inv.add(_item("wheat"), 3)
	inv.add(_item("wood_log"), 1)
	inv.add(_item("corn"), 4)
	inv.add(_item("tomato"), 2)
	var made := {}
	for r in book.recipes:
		if r.id in [&"bread", &"compost", &"salad"]:
			check(Crafting.can_craft(inv, r), "%s craftable" % r.id)
			check(Crafting.craft(inv, r).success, "%s crafted" % r.id)
			made[r.id] = true
	check(made.size() == 3, "all three recipes exist")
	check(inv.count(&"bread") == 1 and inv.count(&"compost") == 1 and inv.count(&"salad") == 1, "outputs received")
	await _teardown()


func test_storage_chest_transfer_and_persistence() -> void:
	await _boot()
	var chest := _world().get_node("Props/BarnChest") as StorageChest
	var inv := _player.inventory
	inv.add(_item("stone"), 5)
	var slot := -1
	for i in inv.slot_count():
		if inv.get_item(i) != null and inv.get_item(i).id == &"stone":
			slot = i
	check(slot >= 0, "found stones")
	check(StorageMenu.transfer(inv, slot, chest.inventory) == 5, "moved all stones in")
	check(chest.inventory.count(&"stone") == 5, "chest holds them")
	check(StorageMenu.transfer(inv, slot, chest.inventory) == 0, "empty slot moves nothing")
	_player.teleport(chest.global_position + Vector3(0, 0, -1.4), 0.0)
	check(chest.interact(_player).success, "opens")
	var menu := tree.get_first_node_in_group(&"storage_menu") as StorageMenu
	check(menu != null and menu.open_flag and tree.paused, "menu open and game paused")
	menu.close()
	check(not tree.paused, "closed")
	check(_main.call("save_game", "v003_chest") == "", "saved")
	chest.inventory.remove(&"stone", 5)
	check(_main.call("load_game", "v003_chest") == "", "loaded")
	check(chest.inventory.count(&"stone") == 5, "chest contents restored")
	check(_player.water == Player.WATER_MAX, "water restored")
	await _teardown()


func test_full_chest_refuses_without_loss() -> void:
	var small := Inventory.new(1)
	var big := Inventory.new(4)
	big.add(_item("stone"), 3)
	small.add(_item("plank"), 1)
	check(StorageMenu.transfer(big, 0, small) == 0, "no room: nothing moves")
	check(big.count(&"stone") == 3 and small.count(&"plank") == 1, "no item lost")


func test_bad_chest_and_water_saves_are_rejected() -> void:
	await _boot()
	check(_main.call("save_game", "v003_bad") == "", "saved")
	var d: Dictionary = GameState.capture(_main)
	var bad := d.duplicate(true)
	bad["chests"]["farm.nowhere"] = []
	check(GameState.validate(_main, bad) != "", "unknown chest rejected")
	bad = d.duplicate(true)
	(bad["chests"] as Dictionary)["farm.barn.chest"] = [["../x", 1]]
	check(GameState.validate(_main, bad) != "", "bad chest item rejected")
	bad = d.duplicate(true)
	bad["player"]["water"] = 99
	check(GameState.validate(_main, bad) != "", "water out of range rejected")
	check(GameState.validate(_main, d) == "", "original still valid")
	await _teardown()


func test_calendar_math() -> void:
	check(Calendar.weekday_name(1) == "Segunda" and Calendar.weekday_name(7) == "Domingo" and Calendar.weekday_name(8) == "Segunda", "weekdays wrap")
	check(Calendar.week_of_month(1) == 1 and Calendar.week_of_month(8) == 2 and Calendar.week_of_month(29) == 1, "weeks wrap per month")
	check(Calendar.month_of_year(1) == 1 and Calendar.month_of_year(29) == 2 and Calendar.month_of_year(113) == 1, "months wrap per year")
	check(Calendar.year_of(112) == 1 and Calendar.year_of(113) == 2, "years")
	check(Calendar.label(3) == "Dia 3 (Quarta)", "label")


func test_hud_shows_water_only_with_the_can() -> void:
	await _boot()
	var hud := _main.get_node("Hud")
	await physics_frames(10)
	await tree.process_frame
	await tree.process_frame
	var bar: Control = hud.get("_bars")["water"]
	check(bar.visible, "visible with the can")
	_player.inventory.remove(&"watering_can", 1)
	await physics_frames(10)
	await tree.process_frame
	await tree.process_frame
	check(not bar.visible, "hidden without the can")
	await _teardown()
