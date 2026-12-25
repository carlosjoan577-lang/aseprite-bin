extends TestSuite
## Boots the real Main scene and drives the player through the actual input actions.
## Positions come from the Marker3D nodes of scenes/world/test_area.tscn.

const MAIN_SCENE := "res://scenes/bootstrap/main.tscn"

var _main: Node3D


func _boot() -> Player:
	_main = (load(MAIN_SCENE) as PackedScene).instantiate() as Node3D
	_main.set("world_scene", load("res://scenes/world/test_area.tscn"))
	tree.root.add_child(_main)
	await tree.process_frame
	await physics_frames(60)  # settle on the ground
	return _main.get("player") as Player


func _release_all() -> void:
	for a in InputSetup.ACTIONS:
		Input.action_release(a)


func _teardown() -> void:
	_release_all()
	_main.queue_free()
	await tree.process_frame


func _marker(name: String) -> Marker3D:
	return (_main.get("world") as Node3D).get_node(name) as Marker3D


func test_main_scene_boots_with_player_and_camera() -> void:
	var p := await _boot()
	check(p != null, "player spawned")
	check(p.is_in_group(&"player"), "player in group")
	check(p.camera.current, "player camera is current")
	check(_main.get("world") != null, "world loaded")
	check(Settings.fov == p.camera.fov, "camera uses Settings.fov")
	await _teardown()


func test_player_settles_on_the_ground() -> void:
	var p := await _boot()
	check(p.is_on_floor(), "on floor after settling")
	check(absf(p.global_position.y) < 0.03, "feet at y=0 (got %.3f)" % p.global_position.y)
	await _teardown()


func test_walk_forward_moves_towards_minus_z_at_walk_speed() -> void:
	var p := await _boot()
	var start := p.global_position
	Input.action_press(&"move_forward")
	await physics_frames(60)
	var speed := Vector2(p.velocity.x, p.velocity.z).length()
	Input.action_release(&"move_forward")
	check(p.global_position.z < start.z - 2.5, "moved forward (dz=%.2f)" % (p.global_position.z - start.z))
	check_near(absf(p.global_position.x - start.x), 0.0, 0.01, "no sideways drift")
	check_near(speed, p.config.walk_speed, 0.1, "reaches walk speed")
	check(not p.is_sprinting, "not sprinting")
	await _teardown()


func test_deceleration_stops_the_player() -> void:
	var p := await _boot()
	Input.action_press(&"move_forward")
	await physics_frames(40)
	Input.action_release(&"move_forward")
	await physics_frames(30)
	check(Vector2(p.velocity.x, p.velocity.z).length() < 0.05, "stopped after release")
	await _teardown()


func test_sprint_is_faster_than_walk_and_only_forward() -> void:
	var p := await _boot()
	Input.action_press(&"move_forward")
	Input.action_press(&"sprint")
	await physics_frames(60)
	var sprint_speed := Vector2(p.velocity.x, p.velocity.z).length()
	check(p.is_sprinting, "is_sprinting while holding sprint+forward")
	check_near(sprint_speed, p.config.sprint_speed, 0.1, "reaches sprint speed")
	Input.action_release(&"move_forward")
	Input.action_press(&"move_back")
	await physics_frames(60)
	check(not p.is_sprinting, "no sprint when moving backwards")
	check_near(Vector2(p.velocity.x, p.velocity.z).length(), p.config.walk_speed, 0.1, "backwards limited to walk speed")
	await _teardown()


func test_diagonal_is_not_faster() -> void:
	var p := await _boot()
	Input.action_press(&"move_forward")
	Input.action_press(&"move_right")
	await physics_frames(60)
	check_near(Vector2(p.velocity.x, p.velocity.z).length(), p.config.walk_speed, 0.1, "diagonal speed equals walk speed")
	await _teardown()


func test_wall_blocks_the_player() -> void:
	var p := await _boot()
	p.teleport(Vector3(0, 0.05, -2.0), 0.0)
	await physics_frames(5)
	Input.action_press(&"move_forward")
	await physics_frames(150)
	# wall front face at z=-5.8, capsule radius 0.35 => stops near z=-5.45
	check(p.global_position.z > -5.5, "stopped by the wall (z=%.3f)" % p.global_position.z)
	check(p.global_position.z < -5.2, "reached the wall (z=%.3f)" % p.global_position.z)
	await _teardown()


func test_jump_leaves_ground_and_lands_again() -> void:
	var p := await _boot()
	Input.action_press(&"jump")
	await physics_frames(2)
	Input.action_release(&"jump")
	var apex: float = 0.0
	for i in 120:
		await tree.physics_frame
		apex = maxf(apex, p.global_position.y)
	check(apex > 0.9 and apex < 1.5, "jump apex plausible (%.2f m)" % apex)
	check(p.is_on_floor(), "landed")
	check(absf(p.global_position.y) < 0.03, "back at ground level")
	await _teardown()


func test_walkable_ramp_is_climbed_and_steep_slope_is_not() -> void:
	var p := await _boot()
	var ramp := _marker("RampStart")
	p.teleport(ramp.global_position, 0.0)
	await physics_frames(5)
	Input.action_press(&"move_forward")
	await physics_frames(70)
	check(p.global_position.y > 0.6, "climbed the 25 deg ramp (y=%.2f)" % p.global_position.y)
	check(p.is_on_floor(), "standing on the ramp")
	Input.action_release(&"move_forward")
	# Steep slope (55 deg) at x=-14: floor angle exceeds floor_max_angle => cannot stand/climb on it
	p.teleport(Vector3(-14.0, 0.05, -2.0), 0.0)
	await physics_frames(5)
	Input.action_press(&"move_forward")
	await physics_frames(90)
	check(p.global_position.y < 0.5, "did not climb the 55 deg slope (y=%.2f)" % p.global_position.y)
	await _teardown()


func test_jump_onto_platform() -> void:
	var p := await _boot()
	p.teleport(_marker("PlatformApproach").global_position, 0.0)
	await physics_frames(5)
	Input.action_press(&"move_forward")
	var jumped: bool = false
	var landed_on_top: bool = false
	for i in 200:
		await tree.physics_frame
		Input.action_release(&"jump")
		if not jumped and p.is_on_floor() and p.global_position.z < 2.7:
			Input.action_press(&"jump")
			jumped = true
		elif jumped and p.is_on_floor() and p.global_position.y > 0.5:
			landed_on_top = true
			break
	Input.action_release(&"move_forward")
	await physics_frames(20)
	check(jumped, "jump triggered")
	check(landed_on_top, "landed on top of the platform")
	check_near(p.global_position.y, 0.9, 0.05, "standing on the 0.9 m platform")
	await _teardown()


func test_look_pitch_is_clamped_and_yaw_wraps() -> void:
	var p := await _boot()
	p.look(Vector2(0.0, 100.0))
	check_near(p.pitch(), -deg_to_rad(p.config.pitch_limit_deg), 0.0001, "pitch clamped at limit (looking down)")
	p.look(Vector2(0.0, -200.0))
	check_near(p.pitch(), deg_to_rad(p.config.pitch_limit_deg), 0.0001, "pitch clamped at limit (looking up)")
	var yaw_before := p.rotation.y
	p.look(Vector2(0.5, 0.0))
	check_near(p.rotation.y, yaw_before - 0.5, 0.0001, "positive x turns right (yaw decreases)")
	check_near(p.camera.global_transform.basis.get_euler().x, deg_to_rad(p.config.pitch_limit_deg), 0.01, "camera pitch follows")
	await _teardown()


func test_invert_y_flips_pitch_direction() -> void:
	var p := await _boot()
	Settings.set_value(&"invert_y", false, false)
	p.look(Vector2(0.0, 0.2))
	var normal := p.pitch()
	p.teleport(p.global_position)
	Settings.set_value(&"invert_y", true, false)
	p.look(Vector2(0.0, 0.2))
	var inverted := p.pitch()
	Settings.set_value(&"invert_y", false, false)
	check(normal < 0.0 and inverted > 0.0, "invert flips sign (normal=%.2f inverted=%.2f)" % [normal, inverted])
	await _teardown()


func test_falling_out_of_the_world_respawns() -> void:
	var p := await _boot()
	p.teleport(Vector3(0, -100, 0))
	await physics_frames(5)
	var spawn := _marker("PlayerSpawn").global_position
	check(p.global_position.distance_to(spawn) < 0.5, "back at spawn (%s)" % p.global_position)
	await _teardown()


func test_input_disabled_blocks_movement() -> void:
	var p := await _boot()
	p.input_enabled = false
	var start := p.global_position
	Input.action_press(&"move_forward")
	await physics_frames(30)
	check(p.global_position.distance_to(start) < 0.01, "no movement while input disabled")
	await _teardown()


func test_stairs_are_climbed_automatically() -> void:
	var p := await _boot()
	p.teleport(_marker("StairsStart").global_position, 0.0)
	Input.action_press(&"move_forward")
	for i in 150:
		await physics_frames(1)
		if p.global_position.y > 1.0 and p.is_on_floor():
			break  # the landing is only 2 m deep
	Input.action_release(&"move_forward")
	await physics_frames(20)
	check(p.is_on_floor(), "on floor at the top")
	check_near(p.global_position.y, 1.08, 0.03, "reached the landing at 1.08 m (y=%.3f)" % p.global_position.y)
	check(p.global_position.z < -12.2, "advanced past the first step (z=%.2f)" % p.global_position.z)
	await _teardown()


func test_ledge_higher_than_step_height_still_blocks() -> void:
	var p := await _boot()
	p.teleport(_marker("PlatformApproach").global_position, 0.0)
	Input.action_press(&"move_forward")
	await physics_frames(150)
	Input.action_release(&"move_forward")
	check(p.global_position.y < 0.05, "did not climb the 0.9 m platform (y=%.3f)" % p.global_position.y)
	check(p.global_position.z > 0.5, "stopped at the platform face (z=%.2f)" % p.global_position.z)
	await _teardown()


func test_step_up_disabled_when_step_height_zero() -> void:
	var p := await _boot()
	p.config = p.config.duplicate() as PlayerConfig  # the .tres is a shared cached resource
	p.config.step_height = 0.0
	p.teleport(_marker("StairsStart").global_position, 0.0)
	Input.action_press(&"move_forward")
	await physics_frames(150)
	Input.action_release(&"move_forward")
	check(p.global_position.y < 0.05, "no climbing without step height (y=%.3f)" % p.global_position.y)
	await _teardown()
