extends Node
## Scripted "bot" playthrough for Movie Maker (runtime-loaded by playthrough.gd so autoloads exist at compile time). It drives the real game: walking through input actions, aiming by
## look(), interacting/attacking through InputEventAction. Segments: day | night (user arg after "--").
##   xvfb-run -a godot --path . --rendering-driver opengl3 --resolution 960x540 --write-movie out/m.avi \
##     --fixed-fps 30 --quit-after N -s res://tests/visual/playthrough.gd -- night

var _main: Node3D
var _player: Player
var _world: Node3D
var _cycle: DayCycle
var _mgr: BuildManager
var _start_scene: Node


func _ready() -> void:
	if OS.get_cmdline_user_args().has("persist"):
		_start_scene = (load("res://scenes/bootstrap/start.tscn") as PackedScene).instantiate()
		get_tree().root.add_child.call_deferred(_start_scene)
		_persist.call_deferred()
		return
	_main = (load("res://scenes/bootstrap/main.tscn") as PackedScene).instantiate() as Node3D
	get_tree().root.add_child.call_deferred(_main)
	_run.call_deferred()


func _run() -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	_player = _main.get("player") as Player
	_world = _main.get("world") as Node3D
	_cycle = _world.get_node("DayCycle") as DayCycle
	_mgr = _world.get_node("BuildManager") as BuildManager
	var args := OS.get_cmdline_user_args()
	if args.has("night"):
		await _night()
	else:
		await _day()
	get_tree().quit()


# ------------------------------------------------------------------ bot primitives

func _frames(n: int) -> void:
	for i in n:
		await get_tree().process_frame


func _press(a: StringName) -> void:
	var ev := InputEventAction.new()
	ev.action = a
	ev.pressed = true
	Input.parse_input_event(ev)


func _give(id: String, n: int) -> void:
	_player.inventory.add(load("res://resources/items/%s.tres" % id) as ItemDef, n)


func _aim(point: Vector3, k: float = 0.18) -> float:
	var from: Vector3 = _player.camera.global_position
	var d: Vector3 = point - from
	var yaw: float = atan2(-d.x, -d.z)
	var dyaw: float = wrapf(yaw - _player.rotation.y, -PI, PI)
	var pitch: float = atan2(d.y, Vector2(d.x, d.z).length())
	var dpitch: float = pitch - _player.pitch()
	_player.look(Vector2(-clampf(dyaw * k, -0.12, 0.12), -clampf(dpitch * k, -0.08, 0.08)))
	return absf(dyaw) + absf(dpitch)


func _aim_until(point: Vector3, max_frames: int = 90) -> void:
	for i in max_frames:
		if _aim(point) < 0.02:
			break
		await get_tree().process_frame


func _walk_to(target: Vector3, stop: float = 1.4, sprint: bool = false, timeout: int = 600) -> void:
	for i in timeout:
		var flat: Vector3 = target - _player.global_position
		flat.y = 0.0
		if flat.length() < stop:
			break
		_aim(Vector3(target.x, _player.camera.global_position.y - 0.25, target.z), 0.25)
		Input.action_press(&"move_forward")
		if sprint:
			Input.action_press(&"sprint")
		await get_tree().process_frame
	Input.action_release(&"move_forward")
	Input.action_release(&"sprint")


func _collect_nearest(count: int) -> void:
	for n in count:
		var best: Collectible = null
		var best_d: float = INF
		for c in get_tree().get_nodes_in_group(&"interactable"):
			var col := c as Collectible
			if col != null and col.is_inside_tree() and col.visible:
				var d: float = col.global_position.distance_to(_player.global_position)
				if d < best_d and col.global_position.z > 8.0:
					best_d = d
					best = col
		if best == null:
			return
		var p: Vector3 = best.global_position + Vector3(0, 0.15, 0)
		await _walk_to(p, 1.5)
		await _aim_until(p)
		await _frames(8)
		_press(&"interact")
		await _frames(24)


func _creature() -> Errante:
	for c in get_tree().get_nodes_in_group(&"creature"):
		var e := c as Errante
		if e != null and e.state != Errante.State.DEFEATED:
			return e
	return null


func _time_lapse(to_hour: float, step_sim: float = 4.0) -> void:
	while true:
		var left: float = fposmod(to_hour - _cycle.hour(), 24.0)
		if left < 0.05 or left > 23.0:
			break
		get_node("/root/GameClock").call("advance", minf(step_sim, left / 24.0 * _cycle.day_length))
		await get_tree().process_frame


# ------------------------------------------------------------------ segments

func _day() -> void:
	_player.teleport(Vector3(0.0, 0.05, 28.0), 0.0)
	await _frames(40)
	# 1. gather
	await _collect_nearest(4)
	# 2. garden with a starter kit
	_give("hoe", 1)
	_give("watering_can", 1)
	_give("corn_seed", 3)
	var garden: Vector3 = (_world.get_node("GardenApproach") as Marker3D).global_position
	await _walk_to(garden, 0.7)
	_player.teleport(garden, PI)
	_player.look(Vector2(0.0, 0.98))
	await _frames(20)
	for i in 3:
		_press(&"interact")  # till, plant, water
		await _frames(20)
	var clock := get_node("/root/GameClock")
	clock.ticked.disconnect(_cycle.advance)  # recording only: the crop time-skip must not also eat the afternoon
	clock.call("advance", 160.0)
	clock.ticked.connect(_cycle.advance)
	await _frames(10)
	# 3. build a lit corner
	_give("plank", 12)
	_give("scrap_metal", 12)
	_give("fuel_can", 1)
	_player.teleport(Vector3(14.0, 0.05, 27.0), 0.0)
	_player.look(Vector2(0.0, 0.0))
	await _frames(15)
	_press(&"build_mode")
	await _frames(20)
	for i in 20:
		_player.look(Vector2(0.0, 0.03))  # tilt down to the ground
		await get_tree().process_frame
	await _frames(40)  # platform ghost, green
	_press(&"build_confirm")
	await _frames(30)
	_player.teleport(Vector3(14.0, 0.05, 29.0), 0.0)
	await _frames(10)
	_press(&"build_next")  # wall ghost
	await _frames(25)
	_press(&"build_rotate")
	await _frames(25)
	_press(&"build_confirm")
	await _frames(30)
	_player.teleport(Vector3(14.0, 0.05, 27.0), 0.0)
	await _frames(5)
	var gen := _mgr.place(_mgr.catalog.find(&"generator"), Transform3D(Basis(Vector3.UP, 0.0), Vector3(17.0, 0.0, 23.0)), _player).payload as Generator
	var l1 := _mgr.place(_mgr.catalog.find(&"lamp_post"), Transform3D(Basis(), Vector3(13.0, 0.0, 21.5)), _player).payload as Lamp
	var l2 := _mgr.place(_mgr.catalog.find(&"lamp_post"), Transform3D(Basis(), Vector3(21.0, 0.0, 21.5)), _player).payload as Lamp
	await _frames(40)
	_mgr.toggle_cable(gen, l1, _player)
	_mgr.toggle_cable(gen, l2, _player)
	await _frames(40)
	_press(&"build_cancel")
	await _frames(20)
	# 4. refuel and start through the interaction prompts
	_player.teleport(Vector3(17.0, 0.05, 25.0), 0.0)
	await _frames(10)
	await _aim_until(gen.global_position + Vector3(0.3, 1.0, 0.0))
	await _frames(15)
	_press(&"interact")  # fuel port
	await _frames(30)
	await _aim_until(gen.global_position + Vector3(0.0, 0.5, 0.36))
	await _frames(15)
	_press(&"interact")  # start
	await _frames(45)
	# 5. dusk timelapse with the lights on
	_player.teleport(Vector3(17.0, 0.05, 27.0), 0.0)
	_player.look(Vector2(0.0, -0.1))
	await _time_lapse(20.4, 5.0)
	await _frames(40)
	_press(&"inventory")
	await _frames(60)


func _night() -> void:
	_give("plank", 12)
	_give("scrap_metal", 12)
	_give("fuel_can", 1)
	_player.teleport(Vector3(17.0, 0.05, 27.0), 0.0)
	await _frames(10)
	var gen := _mgr.place(_mgr.catalog.find(&"generator"), Transform3D(Basis(), Vector3(17.0, 0.0, 23.0)), _player).payload as Generator
	var l1 := _mgr.place(_mgr.catalog.find(&"lamp_post"), Transform3D(Basis(), Vector3(13.0, 0.0, 21.5)), _player).payload as Lamp
	var l2 := _mgr.place(_mgr.catalog.find(&"lamp_post"), Transform3D(Basis(), Vector3(21.0, 0.0, 21.5)), _player).payload as Lamp
	_mgr.toggle_cable(gen, l1, _player)
	_mgr.toggle_cable(gen, l2, _player)
	gen.refuel(20.0)
	gen.start()
	_mgr.refresh()
	_cycle.set_hour(19.2)
	await _frames(20)
	await _time_lapse(20.3, 4.0)  # nightfall: the director sends the creature
	_player.teleport(Vector3(17.0, 0.05, 25.5), PI)  # face +z, toward the spawn side
	await _frames(20)
	# watch it come: it stops at the edge of the light
	var c: Errante = _creature()
	for i in 600:
		c = _creature()
		if c == null:
			break
		await _aim_until(c.global_position + Vector3(0, 1.4, 0), 6)
		if c.state == Errante.State.CHASE and c.global_position.distance_to(_player.global_position) < 15.0:
			break
		await get_tree().process_frame
	await _frames(150)
	# step out of the light and fight
	await _aim_until(_creature().global_position + Vector3(0, 1.2, 0), 30)
	for i in 900:
		c = _creature()
		if c == null:
			break
		var chest: Vector3 = c.global_position + Vector3(0, 1.1, 0)
		_aim(chest, 0.3)
		var flat: Vector3 = c.global_position - _player.global_position
		flat.y = 0.0
		if flat.length() > 1.9:
			Input.action_press(&"move_forward")
		else:
			Input.action_release(&"move_forward")
			var melee := _player.get_node("Melee") as PlayerMelee
			if melee.can_swing():
				_press(&"attack")
		await get_tree().process_frame
	Input.action_release(&"move_forward")
	await _frames(60)
	await _time_lapse(5.6, 6.0)
	await _frames(90)


func _click(button: Button) -> void:
	button.pressed.emit()


func _persist() -> void:
	SaveFile.delete("slot1")
	SaveFile.delete("auto")
	await _frames(60)
	var title: TitleMenu = _start_scene.title
	await _frames(40)
	title._show_settings(true)  # show the settings page for a moment
	await _frames(60)
	title._show_settings(false)
	await _frames(20)
	_click(title._main_box.get_child(1) as Button)  # New game
	await _frames(40)
	var game: Main = _start_scene.game
	_main = game
	_player = game.player
	_world = game.world
	_cycle = _world.get_node("DayCycle") as DayCycle
	_mgr = _world.get_node("BuildManager") as BuildManager
	await _frames(30)
	await _collect_nearest(2)
	_give("plank", 6)
	var saved_pos: Vector3 = _player.global_position
	_press(&"quick_save")  # F5
	await _frames(30)
	# change the world after saving: wander off, collect more, hurt the player, let time pass
	await _collect_nearest(2)
	await _walk_to(saved_pos + Vector3(8.0, 0.0, -6.0), 1.0, true)
	_player.vitals.take_damage(35.0)
	_player.inventory.remove(&"plank", 6)
	await _time_lapse(18.5, 8.0)
	await _frames(60)
	_press(&"quick_load")  # F9: back to the saved moment
	await _frames(90)
	# pause menu with save/load buttons
	_press(&"pause")
	await _frames(70)
	_press(&"pause")
	await _frames(20)
	# back to the title and continue from the save
	_press(&"pause")
	await _frames(10)
	game.pause_menu.title_requested.emit()  # the "Voltar ao título" button
	await _frames(60)
	_click(title._continue_button)
	await _frames(90)
	get_tree().quit()
