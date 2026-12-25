extends TestSuite
## Interaction contract, doors, pickups and HUD prompt on the real farm world (scenes/world/farm.tscn).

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
	for a in InputSetup.ACTIONS:
		Input.action_release(a)
	_main.queue_free()
	await tree.process_frame


func _world() -> Node3D:
	return _main.get("world") as Node3D


func _marker(n: String) -> Vector3:
	return (_world().get_node(n) as Marker3D).global_position


func _stand_at(marker_name: String, pitch_down: float = 0.0, yaw: float = 0.0) -> void:
	_player.teleport(_marker(marker_name), yaw)
	if pitch_down != 0.0:
		_player.look(Vector2(0.0, pitch_down))
	await physics_frames(12)


func _door(path: String) -> Door:
	return _world().get_node(path) as Door


func _press_interact() -> void:
	var ev := InputEventAction.new()
	ev.action = &"interact"
	ev.pressed = true
	Input.parse_input_event(ev)
	await physics_frames(2)


func test_farm_world_structure_and_unique_ids() -> void:
	await _boot()
	var w := _world()
	for m in ["PlayerSpawn", "HouseDoorApproach", "HouseBackInside", "HouseCenter", "BarnLeftApproach", "BarnRightApproach", "Log01Approach", "Scrap01Approach"]:
		check(w.get_node_or_null(m) is Marker3D, "marker %s exists" % m)
	var ids := {}
	var count := 0
	var empty_items := 0
	for n in tree.get_nodes_in_group(&"interactable"):
		var it := n as Interactable
		count += 1
		check(it.object_id != &"", "%s has an object_id" % it.name)
		check(not ids.has(it.object_id), "object_id %s is unique" % it.object_id)
		ids[it.object_id] = true
		if it is Collectible and (it as Collectible).item == null:
			empty_items += 1
	check(count >= 20, "farm has interactables (%d)" % count)
	check(empty_items == 0, "every pickup has an item")
	check(w.get_node("Forest").get_child_count() >= 80, "forest has trees")
	await _teardown()


func test_contract_rejects_missing_actor_and_distance() -> void:
	await _boot()
	var d := _door("House/DoorFront")
	check(not d.interact(null).success, "null actor rejected")
	check(d.get_block_reason(null) != "", "null actor has a reason")
	var far := d.interact(_player)  # player is at the gate, far from the house
	check(not far.success and far.message == "Longe demais", "distance rejected (msg=%s)" % far.message)
	check(d.state == Door.State.CLOSED, "door untouched after rejected interaction")
	await _teardown()


func test_focus_prompt_and_open_by_action() -> void:
	await _boot()
	await _stand_at("HouseDoorApproach")
	check(_inter.focus == _door("House/DoorFront"), "front door focused")
	check(_inter.prompt() == "Abrir porta", "prompt Abrir (got '%s')" % _inter.prompt())
	await _press_interact()
	check(_door("House/DoorFront").state == Door.State.OPENING, "door opening after action")
	await physics_frames(50)
	var d := _door("House/DoorFront")
	check(d.state == Door.State.OPEN, "door open")
	check(_inter.prompt() == "Fechar porta", "prompt Fechar (got '%s')" % _inter.prompt())
	await _teardown()


func test_closed_door_blocks_and_open_door_lets_player_through() -> void:
	await _boot()
	await _stand_at("HouseDoorApproach")
	var start_z := _player.global_position.z
	Input.action_press(&"move_forward")
	await physics_frames(120)
	Input.action_release(&"move_forward")
	check(_player.global_position.z > -0.8, "closed door stops the player (z=%.2f)" % _player.global_position.z)
	check(_player.global_position.y < 0.4, "player did not climb onto the floor slab ledge through the wall (y=%.2f)" % _player.global_position.y)
	# open it and walk in
	await _stand_at("HouseDoorApproach")
	_inter.try_interact()
	await physics_frames(50)
	Input.action_press(&"move_forward")
	await physics_frames(150)
	Input.action_release(&"move_forward")
	check(_player.global_position.z < -2.0, "walked inside through the open door (z=%.2f)" % _player.global_position.z)
	check(absf(_player.global_position.y - 0.36) < 0.04, "standing on the house floor (y=%.3f)" % _player.global_position.y)
	check(start_z > 0.0, "started outside")
	await _teardown()


func test_door_refuses_to_close_on_the_player() -> void:
	await _boot()
	var d := _door("House/DoorFront")
	await _stand_at("HouseDoorApproach")
	_inter.try_interact()
	await physics_frames(50)
	_player.teleport(Vector3(0.0, 0.4, -1.0), 0.0)  # standing in the doorway
	await physics_frames(10)
	var r := d.interact(_player)
	check(not r.success and r.message == "Algo bloqueia a porta", "cannot close on the player (msg=%s)" % r.message)
	check(d.state == Door.State.OPEN, "door stays open")
	_player.teleport(_marker("HouseDoorApproach"), 0.0)
	await physics_frames(10)
	check(d.interact(_player).success, "closes once the doorway is clear")
	await physics_frames(50)
	check(d.state == Door.State.CLOSED, "door closed")
	await _teardown()


func test_locked_door_refuses_until_unlocked() -> void:
	await _boot()
	var d := _door("House/DoorBack")
	_player.teleport(_marker("HouseBackInside"), 0.0)
	await physics_frames(10)
	var r := d.interact(_player)
	check(not r.success and r.message == "Trancada por dentro.", "locked message (msg=%s)" % r.message)
	check(d.state == Door.State.CLOSED, "stays closed")
	d.set_locked(false)
	check(d.interact(_player).success, "opens when unlocked")
	await _teardown()


func test_barn_double_doors_open_independently() -> void:
	await _boot()
	await _stand_at("BarnLeftApproach")
	check(_inter.focus == _door("Barn/DoorLeft"), "left leaf focused")
	_inter.try_interact()
	await physics_frames(50)
	check(_door("Barn/DoorLeft").is_open(), "left leaf open")
	check(not _door("Barn/DoorRight").is_open(), "right leaf still closed")
	await _stand_at("BarnRightApproach")
	check(_inter.focus == _door("Barn/DoorRight"), "right leaf focused")
	_inter.try_interact()
	await physics_frames(50)
	check(_door("Barn/DoorRight").is_open(), "right leaf open")
	await _teardown()


func test_collect_item_updates_pocket_and_removes_node() -> void:
	await _boot()
	await _stand_at("Log01Approach", 0.9)
	var log_node := _world().get_node("Pickups/Log01") as Collectible
	check(_inter.focus == log_node, "log focused (focus=%s)" % _inter.focus)
	check(_inter.prompt() == "Coletar Lenha", "prompt (got '%s')" % _inter.prompt())
	var res := _inter.try_interact()
	check(res != null and res.success, "collect succeeded")
	check(_player.carried_count(&"wood_log") == 1, "pocket has 1 log")
	await physics_frames(3)
	check(log_node.is_collected() and not log_node.visible and not log_node.is_in_group(&"interactable"), "log is gone from the world (hidden and inert, kept for saves)")
	check(_inter.focus == null, "focus cleared")
	await _teardown()


func test_stack_amount_and_no_double_collect() -> void:
	await _boot()
	await _stand_at("Scrap01Approach", 0.9)
	var scrap := _world().get_node("Pickups/Scrap01") as Collectible
	check(scrap.amount == 2, "scrap stack of 2")
	check(scrap.interact(_player).success, "first collect ok")
	check(_player.carried_count(&"scrap_metal") == 2, "2 scrap in pocket")
	var again := scrap.interact(_player)
	check(not again.success, "second collect refused")
	check(_player.carried_count(&"scrap_metal") == 2, "no duplication")
	await _teardown()


func test_collect_refused_for_actor_that_cannot_carry() -> void:
	await _boot()
	var log_node := _world().get_node("Pickups/Log01") as Collectible
	var stranger := Node3D.new()
	_world().add_child(stranger)
	stranger.global_position = log_node.global_position + Vector3(0.5, 1.0, 0.0)
	var r := log_node.interact(stranger)
	check(not r.success, "actor without receive_item refused (msg=%s)" % r.message)
	check(is_instance_valid(log_node) and not log_node.is_queued_for_deletion(), "pickup remains")
	stranger.queue_free()
	await _teardown()


func test_focus_clears_when_looking_away_and_input_disabled() -> void:
	await _boot()
	await _stand_at("HouseDoorApproach")
	check(_inter.focus != null, "focused first")
	_player.look(Vector2(PI, 0.0))
	await physics_frames(5)
	check(_inter.focus == null, "no focus when facing away")
	check(_inter.try_interact() == null, "nothing to interact with")
	_player.look(Vector2(-PI, 0.0))
	await physics_frames(5)
	check(_inter.focus != null, "focus restored")
	_player.input_enabled = false
	await physics_frames(5)
	check(_inter.focus == null, "focus dropped while input is disabled")
	await _teardown()


func test_inspectable_returns_text() -> void:
	await _boot()
	var sign_node := _world().get_node("Props/GateSign") as Inspectable
	_player.teleport(sign_node.global_position + Vector3(0.0, -1.2, 2.0), 0.0)
	await physics_frames(10)
	var r := sign_node.interact(_player)
	check(r.success and r.message.contains("FAZENDA"), "sign text returned (msg=%s)" % r.message)
	await _teardown()
