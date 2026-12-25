extends TestSuite


func test_default_resource_loads_with_sane_values() -> void:
	var cfg := load("res://resources/characters/player_default.tres") as PlayerConfig
	check(cfg != null, "player_default.tres loads as PlayerConfig")
	if cfg == null:
		return
	check(cfg.walk_speed > 0.0, "walk_speed positive")
	check(cfg.sprint_speed > cfg.walk_speed, "sprint faster than walk")
	check(cfg.acceleration > 0.0 and cfg.deceleration > 0.0, "accelerations positive")
	check(cfg.jump_velocity > 0.0, "jump positive")
	check(cfg.eye_height > 1.0 and cfg.eye_height < 1.8, "eye height inside the 1.8 m capsule")
	check(cfg.pitch_limit_deg < 90.0, "pitch limit below 90 degrees")
	check(cfg.fall_limit_y < 0.0, "fall limit below the ground")


func test_input_actions_are_registered() -> void:
	InputSetup.register_defaults()
	for action in InputSetup.ACTIONS:
		check(InputMap.has_action(action), "action %s exists" % action)
		check(not InputMap.action_get_events(action).is_empty(), "action %s has bindings" % action)
