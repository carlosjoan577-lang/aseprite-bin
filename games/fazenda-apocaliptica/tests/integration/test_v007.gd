extends TestSuite
## V007 Clima: world integration (light, fog, audio, plots, creatures, lightning, HUD, save).

const MAIN_SCENE := "res://scenes/bootstrap/main.tscn"
const T := WeatherModel.Type

var _main: Node3D
var _player: Player
var _wx: WeatherSystem
var _cycle: DayCycle


func _boot() -> void:
	_main = (load(MAIN_SCENE) as PackedScene).instantiate() as Node3D
	tree.root.add_child(_main)
	await tree.process_frame
	await physics_frames(20)
	_player = _main.get("player") as Player
	var world := _main.get("world") as Node3D
	_wx = world.get_node("Weather") as WeatherSystem
	_cycle = world.get_node("DayCycle") as DayCycle


func _teardown() -> void:
	tree.paused = false
	for a in InputSetup.ACTIONS:
		Input.action_release(a)
	_main.queue_free()
	await tree.process_frame


func test_fog_and_clouds_change_the_environment() -> void:
	await _boot()
	_cycle.set_hour(12.0)
	_wx.force(T.CLEAR, true)
	var env := (_main.get("world").get_node("WorldEnvironment") as WorldEnvironment).environment
	var sun := _main.get("world").get_node("Sun") as DirectionalLight3D
	var fog_clear: float = env.fog_density
	var sun_clear: float = sun.light_energy
	_wx.force(T.FOG, true)
	check(env.fog_density > fog_clear + 0.02, "fog thickens (%.3f -> %.3f)" % [fog_clear, env.fog_density])
	_wx.force(T.STORM, true)
	check(sun.light_energy < sun_clear * 0.7, "storm clouds dim the sun (%.2f -> %.2f)" % [sun_clear, sun.light_energy])
	_wx.force(T.CLEAR, true)
	check_near(sun.light_energy, sun_clear, 0.01, "clear weather restores it")
	await _teardown()


func test_rain_particles_audio_and_hud_label() -> void:
	await _boot()
	var rain := _wx.get_node("RainFall") as CPUParticles3D
	_wx.force(T.CLEAR, true)
	await physics_frames(3)
	check(not rain.emitting, "no rain when clear")
	_wx.force(T.RAIN, true)
	await physics_frames(3)
	check(rain.emitting and rain.amount > 100, "rain falls (%d drops)" % rain.amount)
	check(_wx.is_raining() and _wx.label() == "Chuva", "label")
	var ambient := _main.get("world").get_node("Ambient") as AmbientAudio
	check(ambient.weather_rain > 0.5 and ambient.weather_wind > 0.4, "rain and wind audio follow the weather")
	check(absf(rain.global_position.x - _player.global_position.x) < 0.5 and rain.global_position.y > _player.global_position.y + 10.0, "rain follows the player")
	await physics_frames(5)
	var hud := _main.get_node("Hud")
	check(String(hud.get("_clock_label").text).ends_with("Chuva"), "clock shows the weather (%s)" % hud.get("_clock_label").text)
	await _teardown()


func test_rain_waters_exposed_plots_but_not_sheltered_ones() -> void:
	await _boot()
	var plots: Array = []
	for n in tree.get_nodes_in_group(&"interactable"):
		if n is FarmPlot:
			plots.append(n)
	check(plots.size() >= 9, "garden plots exist")
	var open: FarmPlot = plots[0]
	var covered: FarmPlot = plots[1]
	for p: FarmPlot in [open, covered]:
		p.state = FarmPlot.State.TILLED
		p.moisture = 0.0
	var roof := StaticBody3D.new()
	var shape := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(1.0, 0.2, 1.0)
	shape.shape = box
	roof.add_child(shape)
	roof.collision_layer = 1
	tree.root.add_child(roof)
	roof.global_position = covered.global_position + Vector3(0, 2.5, 0)
	await physics_frames(3)
	_wx.force(T.STORM, true)
	GameClock.ticked.emit(60.0)
	check(open.moisture > 0.1, "exposed plot got wet (%.2f)" % open.moisture)
	check(covered.moisture < 0.001, "roofed plot stayed dry (%.4f)" % covered.moisture)
	_wx.force(T.CLEAR, true)
	var wet: float = open.moisture
	GameClock.ticked.emit(1.0)
	check(open.moisture <= wet, "no rain, no extra water")
	roof.queue_free()
	await _teardown()


func test_fog_shortens_creature_sight() -> void:
	await _boot()
	_wx.force(T.CLEAR, true)
	check(_wx.model.sight_factor() == 1.0, "full sight when clear")
	_wx.force(T.FOG, true)
	check(_wx.model.sight_factor() < 0.5, "fog cuts sight (%.2f)" % _wx.model.sight_factor())
	var e := load("res://scenes/creatures/errante.tscn").instantiate() as Errante
	tree.root.add_child(e)
	check(absf(e.call("_weather_sight") - _wx.model.sight_factor()) < 0.0001, "creatures read the weather factor")
	e.queue_free()
	await _teardown()


func test_storm_throws_lightning_with_delayed_thunder() -> void:
	await _boot()
	_wx.force(T.STORM, true)
	var seen: Array = []
	_wx.lightning.connect(func(d: float) -> void: seen.append(d))
	for i in 200:
		_wx._process(0.5)
	check(seen.size() >= 4, "several strikes in 100 s of storm (%d)" % seen.size())
	check(seen.all(func(d): return d >= 80.0 and d <= 900.0), "distances in range")
	check(_wx.strikes == seen.size(), "strike counter")
	var flash := _wx.get_node("LightningFlash") as DirectionalLight3D
	_wx._strike(100.0)
	check(flash.light_energy == 0.0 or _wx._flash_time > 0.0, "flash armed")
	_wx._process(0.1)
	check(flash.light_energy > 0.5, "flash lights the world (%.2f)" % flash.light_energy)
	_wx.force(T.CLEAR, true)
	var before: int = _wx.strikes
	for i in 100:
		_wx._process(0.5)
	check(_wx.strikes == before, "no lightning when it is not a storm")
	await _teardown()


func test_schedule_advances_with_the_clock_and_emits_changes() -> void:
	await _boot()
	var changes: Array = []
	_wx.weather_changed.connect(func(t: int) -> void: changes.append(t))
	var start_type: int = _wx.current
	var guard: int = 0
	while changes.is_empty() and guard < 40:
		_cycle.advance(3600.0)
		GameClock.ticked.emit(3600.0)
		guard += 1
	check(not changes.is_empty(), "weather changed as hours passed")
	check(_wx.current == _wx.model.type_at_hour(_wx.total_hours()), "current matches the schedule")
	check(_wx.model.rain >= 0.0 and _wx.model.rain <= 1.0, "rain stays in range")
	check(start_type != _wx.current or changes.size() > 1, "a real change happened")
	await _teardown()


func test_weather_seed_survives_save_and_bad_saves_are_rejected() -> void:
	await _boot()
	_wx.seed_value = 4242
	_wx.restore(_wx.to_dict())
	var before := _wx.model.type_for_block(9)
	check(_main.call("save_game", "v007_weather") == "", "saved")
	_wx.restore({"seed": 1})
	var lr: Variant = _main.call("load_game", "v007_weather")
	check(lr == "", "loaded (%s)" % lr)
	check(_wx.seed_value == 4242 and _wx.model.type_for_block(9) == before, "same seed, same schedule after loading")
	check(WeatherSystem.valid_dict({"seed": 3}) and not WeatherSystem.valid_dict({"seed": "x"}) and not WeatherSystem.valid_dict({"seed": 5000000000}) and WeatherSystem.valid_dict({"seed": 7.0}) and not WeatherSystem.valid_dict({"seed": 7.5}) and not WeatherSystem.valid_dict(null), "seed validation")
	var d := GameState.capture(_main)
	d["weather"] = {"seed": "boom"}
	check(GameState.validate(_main, d) != "", "GameState refuses a bad weather block")
	await _teardown()
