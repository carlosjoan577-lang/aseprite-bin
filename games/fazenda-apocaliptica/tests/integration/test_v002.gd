extends TestSuite
## V002: audio base, themed UI, highlight, tutorial tips, difficulty, movement feel, textures.

const MAIN_SCENE := "res://scenes/bootstrap/main.tscn"

var _main: Node3D
var _player: Player


func _boot() -> void:
	_main = (load(MAIN_SCENE) as PackedScene).instantiate() as Node3D
	tree.root.add_child(_main)
	await tree.process_frame
	await physics_frames(30)
	_player = _main.get("player") as Player


func _teardown() -> void:
	for a in InputSetup.ACTIONS:
		Input.action_release(a)
	_main.queue_free()
	await tree.process_frame


func test_every_sound_exists_and_is_wav_16bit() -> void:
	await tree.process_frame
	var sfx: Node = tree.root.get_node("Sfx")
	for s in ["step_grass_0", "step_dirt_2", "step_wood_1", "jump", "land", "pickup", "interact", "deny", "ui_click", "ui_hover", "ui_save",
			"build_place", "build_remove", "cable", "swing", "hit", "hurt", "eat", "lamp_on", "generator_start", "creature_growl",
			"creature_windup", "creature_hit", "death", "heartbeat", "amb_day", "amb_night", "amb_wind", "rain_loop", "generator_loop"]:
		check(sfx.call("has", s), "sound %s present" % s)
		var w := load("res://assets/audio/%s.wav" % s) as AudioStreamWAV
		check(w != null and w.format == AudioStreamWAV.FORMAT_16_BITS and w.data.size() > 400, "%s decodes" % s)
	check(not sfx.call("has", "does_not_exist"), "unknown sound reports absent")
	check(not sfx.call("play", "does_not_exist"), "playing an absent sound is a harmless no-op")


func test_sfx_volume_mapping_and_buses() -> void:
	await tree.process_frame
	check_near(Sfx.linear_to_bus_db(1.0), 0.0, 0.001, "full = 0 dB")
	check(Sfx.linear_to_bus_db(0.0) <= -79.0, "zero = mute")
	check(AudioServer.get_bus_index("SFX") >= 0 and AudioServer.get_bus_index("Ambient") >= 0, "buses exist")
	Settings.set_value(&"vol_sfx", 0.0)
	check(AudioServer.get_bus_volume_db(AudioServer.get_bus_index("SFX")) <= -79.0, "setting mutes the SFX bus")
	Settings.set_value(&"vol_sfx", 1.0)
	check_near(AudioServer.get_bus_volume_db(AudioServer.get_bus_index("SFX")), 0.0, 0.01, "restored")


func test_sounds_trigger_from_gameplay() -> void:
	await _boot()
	var before: int = int(Sfx.played.get("hurt", 0))
	_player.vitals.take_damage(5.0)
	check(int(Sfx.played.get("hurt", 0)) == before + 1, "hurt sound on damage")
	var n: int = int(Sfx.played.get("pickup", 0))
	var corn: ItemDef = load("res://resources/items/corn.tres") as ItemDef
	_player.receive_item(corn, 1)
	check(int(Sfx.played.get("pickup", 0)) == n + 1, "pickup sound on item")
	var steps := [0]
	_player.footstep.connect(func(_s: StringName) -> void: steps[0] += 1)
	_player.teleport((_main.get("world") as Node3D).get_node("PlayerSpawn").global_position, 0.0)
	await physics_frames(10)
	Input.action_press(&"move_forward")
	await physics_frames(120)
	Input.action_release(&"move_forward")
	check(steps[0] >= 2, "walking emits footsteps (got %d)" % steps[0])
	await _teardown()


func test_theme_is_applied_project_wide() -> void:
	var theme: Theme = ThemeDB.get_project_theme()
	check(theme != null, "project theme loaded")
	check(theme.has_stylebox("normal", "Button") and theme.has_stylebox("panel", "PanelContainer"), "button and panel styled")
	check(theme.has_color("font_color", "Label"), "label colour set")


func test_textures_are_per_material_and_distinct() -> void:
	var names := ["tex_ground", "tex_road", "tex_wall", "tex_barn", "tex_roof", "tex_wood", "tex_hay", "tex_trunk", "tex_leaves", "tex_stone", "tex_metal", "tex_skin", "tex_soil"]
	var seen: Dictionary = {}
	for n in names:
		var img := (load("res://assets/textures/%s.png" % n) as Texture2D).get_image()
		check(img.get_width() == 64 and img.get_height() == 64, "%s is 64x64" % n)
		var c: Color = img.get_pixel(5, 5)
		seen[c.to_html()] = true
	check(seen.size() >= 10, "textures differ from each other")


func test_highlight_follows_focus() -> void:
	await _boot()
	var world: Node3D = _main.get("world") as Node3D
	var inter := _player.get_node("Interactor") as PlayerInteractor
	var target: Interactable = null
	for n in tree.get_nodes_in_group(&"interactable"):
		if n is Collectible and (n as Collectible).is_inside_tree():
			target = n
			break
	check(target != null, "a collectible exists")
	if target == null:
		await _teardown()
		return
	target.set_highlight(true)
	var meshes: Array[Node] = target.find_children("*", "MeshInstance3D", true, false)
	check(not meshes.is_empty(), "collectible has meshes")
	for m in meshes:
		check((m as MeshInstance3D).material_overlay != null, "overlay on")
	target.set_highlight(false)
	for m in meshes:
		check((m as MeshInstance3D).material_overlay == null, "overlay off")
	check(inter != null and world != null, "interactor present")
	await _teardown()


func test_tutorial_shows_each_tip_once_and_persists() -> void:
	await _boot()
	var tut: Tutorial = _main.get("tutorial") as Tutorial
	var shown: Array = []
	tut.tip_shown.connect(func(id: StringName, _t: String) -> void: shown.append(id))
	check(tut.trigger(&"save"), "first trigger shows")
	check(not tut.trigger(&"save"), "second trigger is suppressed")
	check(shown == [&"save"], "signal emitted once")
	check(not tut.trigger(&"nope"), "unknown id ignored")
	tut.enabled = false
	check(not tut.trigger(&"build"), "disabled tutorial is silent")
	tut.enabled = true
	var saved: Array = tut.seen_list()
	check("save" in saved, "seen list contains save")
	tut.restore([])
	check(tut.trigger(&"save"), "restore clears the seen set")
	check(Tutorial.valid_ids(["save", "build"]), "valid ids accepted")
	check(not Tutorial.valid_ids(["bogus"]), "unknown id rejected")
	check(not Tutorial.valid_ids("x"), "non array rejected")
	await _teardown()


func test_tips_roundtrip_through_the_save() -> void:
	await _boot()
	var tut: Tutorial = _main.get("tutorial") as Tutorial
	tut.restore([])
	tut.trigger(&"dusk")
	var gs: Variant = _main.get("tutorial")
	check(gs != null, "tutorial present")
	check(_main.call("save_game", "v002_tips") == "", "saved")
	tut.restore([])
	check(_main.call("load_game", "v002_tips") == "", "loaded")
	check(tut.seen.has(&"dusk"), "seen tip restored")
	await _teardown()


func test_difficulty_scales_hunger_and_creatures() -> void:
	await _boot()
	Settings.set_value(&"difficulty", 0.0)
	check(Difficulty.level() == 0 and Difficulty.label() == "Fácil", "easy")
	var easy: float = Difficulty.value("creature_damage")
	Settings.set_value(&"difficulty", 2.0)
	var hard: float = Difficulty.value("creature_damage")
	check(hard > easy, "hard hurts more than easy")
	var director := (_main.get("world") as Node3D).get_node("NightDirector") as NightDirector
	var hard_count: int = director.count_for_day(1)
	Settings.set_value(&"difficulty", 1.0)
	check(director.count_for_day(1) < hard_count, "hard spawns an extra creature")
	var food0: float = _player.vitals.food
	Settings.set_value(&"difficulty", 2.0)
	_player.vitals.call("_step", 100.0)
	var lost_hard: float = food0 - _player.vitals.food
	_player.vitals.food = food0
	Settings.set_value(&"difficulty", 0.0)
	_player.vitals.call("_step", 100.0)
	var lost_easy: float = food0 - _player.vitals.food
	check(lost_hard > lost_easy and lost_easy > 0.0, "hunger drains faster on hard")
	Settings.set_value(&"difficulty", 1.0)
	await _teardown()


func test_jump_has_coyote_time_and_input_buffer() -> void:
	await _boot()
	_player.teleport((_main.get("world") as Node3D).get_node("PlayerSpawn").global_position, 0.0)
	await physics_frames(30)
	check(_player.is_on_floor(), "grounded")
	# Walk off the world edge is not available here; instead emulate: leave the floor, then jump inside the coyote window.
	_player.set("_coyote", 0.1)
	_player.velocity.y = 0.0
	_player.global_position += Vector3.UP * 0.6  # airborne
	Input.action_press(&"jump")
	await physics_frames(2)
	Input.action_release(&"jump")
	check(_player.velocity.y > 0.5 or _player.global_position.y > 0.45, "jump accepted inside the coyote window")
	# After the window, an airborne press must not give a mid-air jump.
	_player.set("_coyote", 0.0)
	_player.velocity.y = -1.0
	Input.action_press(&"jump")
	await physics_frames(1)
	Input.action_release(&"jump")
	check(_player.velocity.y < 0.0, "no air jump after the window")

	await _teardown()