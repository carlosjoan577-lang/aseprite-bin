extends TestSuite
## PlayerVitals rules driven through GameClock.advance (simulated time) and tick_stamina (real time).

var _v: PlayerVitals


func _make() -> PlayerVitals:
	_v = PlayerVitals.new()
	_v.config = VitalsConfig.new()
	tree.root.add_child(_v)
	await tree.process_frame
	_v.revive(1.0, 1.0)  # the real clock ticked during the frame: start from a known state
	return _v


func _drop() -> void:
	_v.queue_free()


func test_starts_full() -> void:
	var v := await _make()
	check_near(v.health, 100.0, 0.001, "health")
	check_near(v.stamina, 100.0, 0.001, "stamina")
	check_near(v.food, 100.0, 0.001, "food")
	_drop()


func test_food_drains_with_simulated_time_and_big_steps_equal_small_steps() -> void:
	var v := await _make()
	GameClock.advance(600.0)
	var one_big := v.food
	check_near(one_big, 100.0 - 0.04 * 600.0, 0.01, "600 s drains 24")
	v.revive(1.0, 1.0)
	for i in 600:
		GameClock.advance(1.0)
	check_near(v.food, one_big, 0.01, "600 x 1 s equals one 600 s tick")
	_drop()


func test_starvation_damage_is_exact_regardless_of_tick_size() -> void:
	var v := await _make()
	v.food = 0.0
	GameClock.advance(40.0)
	check_near(v.health, 100.0 - 0.5 * 40.0, 0.01, "40 s starving costs 20 health")
	check(v.food_state() == &"starving", "starving state")
	_drop()


func test_partial_starvation_inside_one_tick() -> void:
	var v := await _make()
	v.food = 4.0  # lasts exactly 100 s
	GameClock.advance(140.0)
	check_near(v.food, 0.0, 0.001, "food empty")
	check_near(v.health, 100.0 - 0.5 * 40.0, 0.5, "only the 40 s after running out hurt (health=%.2f)" % v.health)
	_drop()


func test_health_regenerates_only_when_fed_enough() -> void:
	var v := await _make()
	v.health = 50.0
	GameClock.advance(20.0)
	check_near(v.health, 60.0, 0.01, "regen 0.5/s while food >= 50%")
	v.food = 30.0
	v.health = 50.0
	GameClock.advance(10.0)
	check_near(v.health, 50.0, 0.001, "no regen below 50% food")
	_drop()


func test_food_state_signals_fire_once_per_change() -> void:
	var v := await _make()
	var states: Array[StringName] = []
	v.food_state_changed.connect(func(s: StringName) -> void: states.append(s))
	v.food = 30.0
	GameClock.advance(200.0)  # 30 - 8 = 22% -> hungry
	GameClock.advance(10.0)
	check(states == [&"hungry"], "hungry once (got %s)" % [states])
	GameClock.advance(1000.0)
	check(states == [&"hungry", &"starving"], "then starving once (got %s)" % [states])
	_drop()


func test_death_signal_once_and_revive() -> void:
	var v := await _make()
	var deaths: Array[int] = [0]
	v.died.connect(func() -> void: deaths[0] += 1)
	v.take_damage(60.0)
	check(not v.dead and absf(v.health - 40.0) < 0.001, "alive at 40")
	v.take_damage(500.0)
	v.take_damage(5.0)
	check(v.dead and deaths[0] == 1, "dead exactly once")
	GameClock.advance(50.0)
	check(v.health == 0.0, "dead player does not tick")
	v.revive(0.5, 0.5)
	check(not v.dead and absf(v.health - 50.0) < 0.001 and absf(v.food - 50.0) < 0.001, "revived at half")
	v.take_damage(-5.0)
	check(absf(v.health - 50.0) < 0.001, "negative damage ignored")
	_drop()


func test_stamina_sprint_drain_exhaustion_and_recovery() -> void:
	var v := await _make()
	check(v.can_sprint(), "can sprint at full")
	for i in 60:
		v.tick_stamina(1.0 / 60.0, true)
	check_near(v.stamina, 82.0, 0.1, "1 s of sprint costs 18")
	for i in 400:
		v.tick_stamina(1.0 / 60.0, true)
	check(v.stamina == 0.0 and v.exhausted, "exhausted at zero")
	check(not v.can_sprint(), "cannot sprint while exhausted")
	for i in 70:
		v.tick_stamina(1.0 / 60.0, false)
	check(v.stamina < 20.0, "regen waits for the delay (stamina=%.1f)" % v.stamina)
	for i in 120:
		v.tick_stamina(1.0 / 60.0, false)
	check(v.stamina >= 25.0 and not v.exhausted and v.can_sprint(), "recovered above 25%% (stamina=%.1f)" % v.stamina)
	_drop()


func test_jump_cost() -> void:
	var v := await _make()
	check(v.try_spend_stamina(8.0), "jump spends 8")
	check_near(v.stamina, 92.0, 0.001, "92 left")
	v.stamina = 5.0
	check(not v.try_spend_stamina(8.0), "refused with too little stamina")
	check_near(v.stamina, 5.0, 0.001, "nothing spent on refusal")
	_drop()


func test_consume_clamps_and_refuses_when_useless() -> void:
	var v := await _make()
	var food := ItemDef.new()
	food.id = &"x"
	food.food_value = 30.0
	food.health_value = 10.0
	check(not v.can_consume(food), "nothing to gain at full stats")
	v.food = 80.0
	check(v.consume(food), "consumed")
	check_near(v.food, 100.0, 0.001, "food clamped to max")
	var tool_item := ItemDef.new()
	check(not v.consume(tool_item) and not v.consume(null), "non-consumables refused")
	_drop()
