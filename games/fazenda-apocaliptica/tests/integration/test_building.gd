extends TestSuite
## V001.4 on the real farm: placement rules, removal, cables, generator/fuel/lamps, saving, build mode input.

const MAIN_SCENE := "res://scenes/bootstrap/main.tscn"
const SITE := Vector3(15.0, 0.0, 18.0)  # open ground inside the build zone

var _main: Node3D
var _player: Player
var _mgr: BuildManager
var _builder: BuildController


func _boot() -> void:
	_main = (load(MAIN_SCENE) as PackedScene).instantiate() as Node3D
	tree.root.add_child(_main)
	await tree.process_frame
	await physics_frames(30)
	_player = _main.get("player") as Player
	_mgr = (_main.get("world") as Node3D).get_node("BuildManager") as BuildManager
	_builder = _player.get_node("Builder") as BuildController
	_player.teleport(SITE + Vector3(0.0, 0.05, 3.0), 0.0)
	await physics_frames(5)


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


func _at(x: float, z: float, yaw: float = 0.0) -> Transform3D:
	return Transform3D(Basis(Vector3.UP, yaw), Vector3(x, 0.0, z))


func _place(id: String, x: float, z: float) -> PlacedStructure:
	var r := _mgr.place(_part(id), _at(x, z), _player)
	check(r.success, "placed %s at (%.1f, %.1f) (msg=%s)" % [id, x, z, r.message])
	return r.payload as PlacedStructure


func _stock_everything() -> void:
	_give("plank", 60)
	_give("scrap_metal", 60)


func test_catalog_is_consistent() -> void:
	await _boot()
	check(_mgr.catalog.parts.size() == 5, "five parts")
	for p in _mgr.catalog.parts:
		check(p.scene != null and p.size.x > 0.0 and p.size.y > 0.0 and p.size.z > 0.0, "%s has scene and size" % p.id)
		check(not p.cost.is_empty(), "%s has a cost" % p.id)
		var inst := p.scene.instantiate()
		check(inst is PlacedStructure, "%s scene root is a PlacedStructure" % p.id)
		inst.free()
	await _teardown()


func test_placement_consumes_materials_and_assigns_unique_ids() -> void:
	await _boot()
	_give("plank", 10)
	var a := _place("wooden_platform", SITE.x, SITE.z)
	check(_player.inventory.count(&"plank") == 6, "4 planks spent")
	var b := _place("wooden_platform", SITE.x + 3.0, SITE.z)
	check(a != null and b != null and a.name != b.name, "distinct ids (%s, %s)" % [a.name, b.name])
	check(_mgr.structures.size() == 2, "two structures registered")
	check(absf(a.global_position.y) < 0.001, "sits on the ground")
	await _teardown()


func test_placement_rules_report_the_reason() -> void:
	await _boot()
	var part := _part("wooden_platform")
	var r := _mgr.place(part, _at(SITE.x, SITE.z), _player)
	check(not r.success and r.message.begins_with("Faltam materiais: Tábua 0/4"), "no materials (msg=%s)" % r.message)
	_give("plank", 20)
	var far := _mgr.place(part, _at(SITE.x + 20.0, SITE.z), _player)
	check(far.message == "Longe demais", "too far (msg=%s)" % far.message)
	_player.teleport(Vector3(45.0, 0.05, 20.0), 0.0)
	await physics_frames(3)
	var outside := _mgr.place(part, _at(45.0, 17.5), _player)
	check(outside.message == "Fora da área de construção", "outside the build zone (msg=%s)" % outside.message)
	_player.teleport(SITE + Vector3(0.0, 0.05, 3.0), 0.0)
	await physics_frames(3)
	check(_mgr.place(part, _at(SITE.x, SITE.z), _player).success, "valid placement ok")
	var overlap := _mgr.place(part, _at(SITE.x + 0.5, SITE.z), _player)
	check(overlap.message == "Bloqueado por outro objeto", "overlap refused (msg=%s)" % overlap.message)
	var on_player := _mgr.place(part, Transform3D(Basis(), Vector3(SITE.x, 0.0, SITE.z + 3.0)), _player)
	check(on_player.message == "Bloqueado por outro objeto", "cannot build on the player (msg=%s)" % on_player.message)
	check(_player.inventory.count(&"plank") == 16 and _mgr.structures.size() == 1, "failed attempts cost nothing")
	var bad := _mgr.place(part, Transform3D(Basis(), Vector3(NAN, 0, 0)), _player)
	check(not bad.success, "non-finite transform refused")
	await _teardown()


func test_rotation_changes_the_footprint() -> void:
	await _boot()
	_give("plank", 20)
	_place("wooden_wall", SITE.x, SITE.z)  # 2.0 wide along x, 0.2 deep
	var side := _mgr.place(_part("wooden_wall"), _at(SITE.x + 1.2, SITE.z + 0.9, PI / 2.0), _player)
	check(side.success, "a rotated wall fits beside it (msg=%s)" % side.message)
	var clash := _mgr.place(_part("wooden_wall"), _at(SITE.x + 0.9, SITE.z, PI / 2.0), _player)
	check(not clash.success, "rotated wall crossing the first one is refused")
	await _teardown()


func test_stacking_on_a_platform_and_remove_with_refund() -> void:
	await _boot()
	_stock_everything()
	var plat := _place("wooden_platform", SITE.x, SITE.z)
	var planks := _player.inventory.count(&"plank")
	var r := _mgr.remove(plat, _player)
	check(r.success and _player.inventory.count(&"plank") == planks + 4, "full refund of materials (msg=%s)" % r.message)
	check(_mgr.structures.is_empty(), "structure gone")
	check(not _mgr.remove(plat, _player).success, "removing twice is refused")
	await _teardown()


func test_remove_blocked_when_refund_does_not_fit() -> void:
	await _boot()
	_stock_everything()
	var plat := _place("wooden_platform", SITE.x, SITE.z)
	var plank := load("res://resources/items/plank.tres") as ItemDef
	_player.inventory.add(plank, _player.inventory.free_space_for(plank))  # top up partial stacks: no room for the refund
	var stone := load("res://resources/items/stone.tres") as ItemDef
	_player.inventory.add(stone, _player.inventory.free_space_for(stone))
	var r := _mgr.remove(plat, _player)
	check(not r.success and r.message == "Inventário cheio", "refused with a full inventory (msg=%s)" % r.message)
	check(is_instance_valid(plat) and _mgr.structures.size() == 1, "nothing lost")
	await _teardown()


func _power_set() -> Dictionary:
	var gen := _place("generator", SITE.x, SITE.z) as Generator
	var lamp := _place("lamp_post", SITE.x + 3.0, SITE.z) as Lamp
	var sw := _place("power_switch", SITE.x + 1.5, SITE.z + 2.0) as PowerSwitch
	return {"gen": gen, "lamp": lamp, "sw": sw}


func test_power_chain_generator_switch_lamp_with_fuel() -> void:
	await _boot()
	_stock_everything()
	var p := _power_set()
	var gen: Generator = p["gen"]
	var lamp: Lamp = p["lamp"]
	var sw: PowerSwitch = p["sw"]
	check(_mgr.toggle_cable(gen, sw, _player).success, "cable gen-switch")
	check(_mgr.toggle_cable(sw, lamp, _player).success, "cable switch-lamp")
	check(not lamp.is_lit(), "lamp dark: nothing running")
	check(gen.start() == "Sem combustível" and not gen.running, "no fuel, no start")
	gen.refuel(10.0)
	check(gen.start() == "" and gen.running, "starts with fuel")
	_mgr.refresh()
	check(not lamp.is_lit(), "switch still open: lamp dark")
	sw.set_closed(true)
	_mgr.refresh()
	check(lamp.is_lit() and lamp.powered, "switch closed: lamp lit")
	sw.set_closed(false)
	_mgr.refresh()
	check(not lamp.is_lit(), "switch opened: dark again")
	sw.set_closed(true)
	gen.stop()
	_mgr.refresh()
	check(not lamp.is_lit(), "generator stopped: dark (no stale light)")
	await _teardown()


func test_fuel_burn_is_exact_and_dry_generator_blacks_out() -> void:
	await _boot()
	_stock_everything()
	var p := _power_set()
	var gen: Generator = p["gen"]
	var lamp: Lamp = p["lamp"]
	var sw: PowerSwitch = p["sw"]
	_mgr.toggle_cable(gen, lamp, _player)
	gen.refuel(10.0)
	gen.start()
	_mgr.refresh()
	check(lamp.is_lit(), "lit")
	var rate := gen.burn_idle + gen.burn_per_watt * 25.0
	GameClock.advance(100.0)
	check_near(gen.fuel, 10.0 - rate * 100.0, 0.02, "burn matches rate x time with a 25 W load (fuel=%.3f)" % gen.fuel)
	GameClock.advance(100000.0)
	check(gen.fuel == 0.0 and not gen.running, "ran dry and stopped")
	check(not lamp.is_lit(), "lamp dark after the generator died")
	await _teardown()


func test_overload_blacks_out_and_removing_a_lamp_restores() -> void:
	await _boot()
	_stock_everything()
	var gen := _place("generator", SITE.x, SITE.z) as Generator
	gen.refuel(20.0)
	gen.start()
	var lamps: Array[Lamp] = []
	for i in 5:
		var l := _place("lamp_post", SITE.x - 4.5 + 2.25 * i, SITE.z + 4.0) as Lamp
		lamps.append(l)
		var cable := _mgr.toggle_cable(gen, l, _player)
		check(cable.success, "cable %d (msg=%s)" % [i, cable.message])
	check(gen.overloaded or lamps[0].overloaded, "125 W on 100 W overloads")
	for l in lamps:
		check(not l.is_lit(), "all dark under overload")
	_mgr.remove(lamps[4], _player)
	check(lamps[0].is_lit() and lamps[3].is_lit(), "four lamps (100 W) light up again")
	await _teardown()


func test_cable_rules_cost_length_cycles_and_refund() -> void:
	await _boot()
	_stock_everything()
	var gen := _place("generator", SITE.x, SITE.z) as Generator
	var l1 := _place("lamp_post", SITE.x + 3.0, SITE.z) as Lamp
	var l2 := _place("lamp_post", SITE.x - 3.0, SITE.z) as Lamp
	var scrap := _player.inventory.count(&"scrap_metal")
	check(_mgr.toggle_cable(gen, l1, _player).success, "first cable")
	check(_player.inventory.count(&"scrap_metal") == scrap - 1, "a cable costs 1 scrap")
	check(_mgr.toggle_cable(gen, l2, _player).success, "second cable")
	var loop := _mgr.toggle_cable(l1, l2, _player)
	check(not loop.success and loop.message == "Isso fecharia um laço na rede", "cycle refused (msg=%s)" % loop.message)
	var back := _mgr.toggle_cable(gen, l1, _player)
	check(back.success and back.message == "Cabo removido", "toggling an existing cable removes it")
	check(_player.inventory.count(&"scrap_metal") == scrap - 1, "removing refunded the scrap")
	_mgr.cable_max_length = 4.0  # shorten the reach instead of building far away
	var l3 := _place("lamp_post", SITE.x + 4.5, SITE.z + 3.0) as Lamp
	var r := _mgr.toggle_cable(gen, l3, _player)
	check(not r.success and r.message.begins_with("Cabo curto demais"), "too long (msg=%s)" % r.message)
	_mgr.cable_max_length = 10.0
	var broke := _player.inventory.count(&"scrap_metal")
	_player.inventory.remove(&"scrap_metal", broke)
	var nomat := _mgr.toggle_cable(gen, l1, _player)
	check(not nomat.success and nomat.message.begins_with("Faltam materiais"), "no scrap, no cable (msg=%s)" % nomat.message)
	await _teardown()


func test_removing_a_device_drops_its_cables_and_refunds_them() -> void:
	await _boot()
	_stock_everything()
	var gen := _place("generator", SITE.x, SITE.z) as Generator
	var lamp := _place("lamp_post", SITE.x + 3.0, SITE.z) as Lamp
	_mgr.toggle_cable(gen, lamp, _player)
	var scrap := _player.inventory.count(&"scrap_metal")
	check(_mgr.remove(lamp, _player).success, "lamp removed")
	check(_player.inventory.count(&"scrap_metal") == scrap + 1 + 1, "refund: lamp part (1) + the cable (1)")
	check(_mgr.grid.degree(gen.name) == 0, "no dangling connection")
	await _teardown()


func test_interaction_handles_toggle_refuel_and_switch() -> void:
	await _boot()
	_stock_everything()
	var gen := _place("generator", SITE.x, SITE.z) as Generator
	var toggle := gen.get_node("Toggle") as GeneratorToggle
	var port := gen.get_node("FuelPort") as FuelPort
	_player.teleport(Vector3(SITE.x, 0.05, SITE.z + 1.8), 0.0)
	await physics_frames(5)
	check(not toggle.interact(_player).success and toggle.get_block_reason(_player) == "Sem combustível", "cannot start empty")
	check(port.get_block_reason(_player) == "Precisa de um galão de combustível", "needs a fuel can")
	_give("fuel_can", 3)
	check(port.interact(_player).success and absf(gen.fuel - 10.0) < 0.001, "one can = 10 L")
	check(port.interact(_player).success and absf(gen.fuel - 20.0) < 0.001, "second can fills the tank")
	check(port.get_block_reason(_player) == "Tanque cheio demais para um galão" and _player.inventory.count(&"fuel_can") == 1, "full tank refuses and keeps the can")
	check(toggle.interact(_player).success and gen.running, "started through the interactable")
	check(toggle.get_prompt(_player) == "Desligar gerador", "prompt follows state")
	check(toggle.interact(_player).success and not gen.running, "stopped")
	await _teardown()


func test_save_and_restore_roundtrip_and_rejection() -> void:
	await _boot()
	_stock_everything()
	var p := _power_set()
	var gen: Generator = p["gen"]
	var lamp: Lamp = p["lamp"]
	var sw: PowerSwitch = p["sw"]
	_mgr.toggle_cable(gen, sw, _player)
	_mgr.toggle_cable(sw, lamp, _player)
	gen.refuel(12.0)
	gen.start()
	sw.set_closed(true)
	_mgr.refresh()
	var data := _mgr.serialize()
	_mgr.clear_all()
	check(_mgr.structures.is_empty(), "cleared")
	check(_mgr.restore(data), "restore accepted")
	check(_mgr.structures.size() == 3, "three structures back")
	var gen2 := _mgr.structures[gen.name] as Generator
	var lamp2 := _mgr.structures[lamp.name] as Lamp
	check(absf(gen2.fuel - 12.0) < 0.001 and gen2.running, "generator state restored")
	check(_mgr.grid.edges().size() == 2, "cables restored")
	check(lamp2.is_lit(), "lamp lit again after restore")
	var before := _mgr.structures.size()
	var bad := data.duplicate(true)
	bad["structures"][0]["part"] = "no_such_part"
	check(not _mgr.restore(bad) and _mgr.structures.size() == before, "unknown part rejected, world untouched")
	var loopy := data.duplicate(true)
	loopy["cables"].append([String(lamp.name), String(gen.name)])
	check(not _mgr.restore(loopy), "cable that would create a cycle rejected")
	check(not _mgr.restore({"v": 99, "structures": [], "cables": []}), "unknown version rejected")
	var nan_pos := data.duplicate(true)
	nan_pos["structures"][0]["pos"] = [NAN, 0.0, 0.0]
	check(not _mgr.restore(nan_pos), "non-finite position rejected")
	await _teardown()


func test_build_mode_by_real_input_preview_and_confirm() -> void:
	await _boot()
	_stock_everything()
	_player.teleport(Vector3(SITE.x, 0.05, SITE.z + 3.0), 0.0)
	_player.look(Vector2(0.0, 0.6))
	await physics_frames(3)
	var press := func(action: StringName) -> void:
		var ev := InputEventAction.new()
		ev.action = action
		ev.pressed = true
		Input.parse_input_event(ev)
	press.call(&"build_mode")
	await physics_frames(3)
	check(_builder.active, "B enters build mode")
	check(_builder.tool_name() == "Plataforma de tábuas", "first tool is the platform (%s)" % _builder.tool_name())
	await physics_frames(2)
	check(_builder.status_text().contains("pronto"), "preview valid on open ground (%s)" % _builder.status_text())
	press.call(&"build_rotate")
	await physics_frames(1)
	check(_builder.yaw_steps == 1, "R rotates")
	var before := _mgr.structures.size()
	press.call(&"build_confirm")
	await physics_frames(3)
	check(_mgr.structures.size() == before + 1, "left click placed the part")
	press.call(&"build_confirm")
	await physics_frames(3)
	check(_mgr.structures.size() == before + 2, "the second click stacks a part on top of the first")
	var top: PlacedStructure = null
	for id: StringName in _mgr.structures:
		if (_mgr.structures[id] as PlacedStructure).global_position.y > 0.1:
			top = _mgr.structures[id]
	check(top != null and absf(top.global_position.y - 0.2) < 0.01, "stacked part rests on the platform top (y=0.2)")
	press.call(&"build_next")
	await physics_frames(1)
	check(_builder.tool_name() == "Parede de tábuas", "wheel/F selects the next tool")
	press.call(&"build_prev")
	press.call(&"build_prev")
	await physics_frames(1)
	check(_builder.tool_kind() == BuildController.KIND_REMOVE, "previous wraps around to Remove")
	_player.look(Vector2(0.0, -0.6))  # level the camera back
	press.call(&"build_cancel")
	await physics_frames(3)
	check(not _builder.active, "right click leaves build mode")
	await _teardown()


func test_cable_and_remove_tools_through_the_controller() -> void:
	await _boot()
	_stock_everything()
	var gen := _place("generator", SITE.x, SITE.z) as Generator
	var lamp := _place("lamp_post", SITE.x + 3.0, SITE.z) as Lamp
	_builder.set_active(true)
	_builder.select_tool(5)  # parts 0..4, then cable
	check(_builder.tool_kind() == BuildController.KIND_CABLE, "cable tool")
	_player.teleport(Vector3(SITE.x + 1.5, 0.05, SITE.z + 4.0), 0.0)
	# aim at the generator body, then at the lamp
	_aim_at(gen.global_position + Vector3(0, 0.5, 0))
	await physics_frames(2)
	check(_builder.confirm().success, "first point picked")
	_aim_at(lamp.global_position + Vector3(0, 1.0, 0))
	await physics_frames(2)
	var r := _builder.confirm()
	check(r.success and r.message == "Cabo ligado", "cable made (msg=%s)" % r.message)
	check(_mgr.grid.is_connected_pair(gen.name, lamp.name), "grid knows the cable")
	_builder.select_tool(6)
	check(_builder.tool_kind() == BuildController.KIND_REMOVE, "remove tool")
	_aim_at(lamp.global_position + Vector3(0, 1.0, 0))
	await physics_frames(2)
	check(_builder.confirm().success and not _mgr.structures.has(lamp.name), "lamp removed through the tool")
	await _teardown()


func _aim_at(target: Vector3) -> void:
	var from: Vector3 = _player.camera.global_position
	var d := target - from
	_player.teleport(_player.global_position, atan2(-d.x, -d.z))
	_player.look(Vector2(0.0, -atan2(d.y, Vector2(d.x, d.z).length())))
