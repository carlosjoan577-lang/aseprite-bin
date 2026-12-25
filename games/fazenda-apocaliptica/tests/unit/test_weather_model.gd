extends TestSuite
## WeatherModel: deterministic schedule and smoothing, no scenes.


func test_schedule_is_deterministic_and_seed_dependent() -> void:
	var a := WeatherModel.new(5)
	var b := WeatherModel.new(5)
	var c := WeatherModel.new(99)
	var same := true
	var differs := false
	for block in 80:
		if a.type_for_block(block) != b.type_for_block(block):
			same = false
		if a.type_for_block(block) != c.type_for_block(block):
			differs = true
	check(same, "same seed -> same schedule")
	check(differs, "another seed -> another schedule")
	check(a.type_for_block(0) == WeatherModel.Type.CLEAR, "starts clear")
	check(a.type_for_block(-4) == a.type_for_block(0), "negative blocks clamp")
	check(a.type_at_hour(5.9) == a.type_for_block(0) and a.type_at_hour(6.1) == a.type_for_block(1), "6 h blocks")


func test_schedule_obeys_the_transition_table_and_visits_every_type() -> void:
	var m := WeatherModel.new(3)
	var seen := {}
	var legal := true
	var prev: int = m.type_for_block(0)
	for block in range(1, 600):
		var t: int = m.type_for_block(block)
		seen[t] = true
		if (WeatherModel.TRANSITIONS[prev] as Array)[t] == 0:
			legal = false
		prev = t
	check(legal, "never takes a zero-weight transition (clear never jumps straight to a storm)")
	check(seen.size() == 5, "all five types occur over 600 blocks (%d)" % seen.size())


func test_smoothing_converges_without_overshoot_and_is_step_independent() -> void:
	var a := WeatherModel.new()
	var b := WeatherModel.new()
	for i in 600:
		a.step(WeatherModel.Type.STORM, 1.0)
	b.step(WeatherModel.Type.STORM, 600.0)
	check_near(a.rain, b.rain, 0.0001, "1 s steps equal one 600 s step")
	check(a.rain > 0.99 and a.rain <= 1.0 and a.cloud <= 1.0, "converges to the storm target without overshoot")
	var mid := WeatherModel.new()
	mid.step(WeatherModel.Type.RAIN, 10.0)
	check(mid.rain > 0.0 and mid.rain < 0.6, "ten seconds in it is mid-fade (%.2f)" % mid.rain)
	mid.step(WeatherModel.Type.RAIN, NAN)
	mid.step(WeatherModel.Type.RAIN, -5.0)
	check(is_finite(mid.rain), "bad deltas ignored")


func test_derived_factors_stay_in_range_and_order_correctly() -> void:
	var clear := WeatherModel.new()
	clear.snap(WeatherModel.Type.CLEAR)
	var fog := WeatherModel.new()
	fog.snap(WeatherModel.Type.FOG)
	var storm := WeatherModel.new()
	storm.snap(WeatherModel.Type.STORM)
	check(clear.sight_factor() == 1.0 and fog.sight_factor() < 0.6 and storm.sight_factor() < 0.8, "sight shortens in fog and storm")
	check(storm.light_factor() < clear.light_factor() and storm.light_factor() >= 0.3, "storm is darker, never black")
	check(clear.plot_moisture_rate() == 0.0 and storm.plot_moisture_rate() > 0.0, "only rain waters")
	for t in WeatherModel.Type.values():
		var m := WeatherModel.new()
		m.snap(t)
		check(m.sight_factor() >= 0.3 and m.sight_factor() <= 1.0, "sight in range for %s" % WeatherModel.type_name(t))
		check(WeatherModel.NAMES.has(t) and WeatherModel.TARGETS.has(t) and WeatherModel.TRANSITIONS.has(t), "tables complete for %d" % t)


func test_forced_type_overrides_the_schedule() -> void:
	var m := WeatherModel.new(5)
	m.forced = WeatherModel.Type.FOG
	check(m.type_for_block(0) == WeatherModel.Type.FOG and m.type_at_hour(500.0) == WeatherModel.Type.FOG, "forced applies everywhere")
