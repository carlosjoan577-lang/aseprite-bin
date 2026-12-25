class_name WeatherSystem
extends Node3D
## Weather in the world: advances the WeatherModel with the game clock, dims light and thickens fog through the
## DayCycle, drives rain particles around the player, wind and rain audio, lightning with delayed thunder,
## waters exposed crop plots, and shortens creature sight. Saved as its seed only (the schedule is deterministic).

signal weather_changed(type: int)
signal lightning(distance: float)

const RAIN_RADIUS: float = 14.0
const RAIN_HEIGHT: float = 14.0
const MAX_RAIN_DROPS: int = 900
const SHELTER_RAY: float = 8.0

@export var seed_value: int = 7

var model: WeatherModel
var current: int = WeatherModel.Type.CLEAR
var strikes: int = 0  ## lightning strikes so far (stats, tests)

var _cycle: DayCycle
var _ambient: AmbientAudio
var _rain: CPUParticles3D
var _flash: DirectionalLight3D
var _flash_time: float = 0.0
var _next_strike: float = 6.0
var _rng := RandomNumberGenerator.new()
var _pending_thunder: Array[float] = []
var _sync_timer: float = 0.0


func _ready() -> void:
	add_to_group(&"weather")
	model = WeatherModel.new(seed_value)
	_rng.seed = seed_value
	var world: Node = get_parent()
	_cycle = world.get_node_or_null("DayCycle") as DayCycle
	_ambient = world.get_node_or_null("Ambient") as AmbientAudio
	_build_rain()
	_build_flash()
	current = _scheduled_type()
	model.snap(current)
	_apply()
	GameClock.ticked.connect(_on_clock)


func total_hours() -> float:
	if _cycle == null:
		return 0.0
	return _cycle.elapsed / _cycle.day_length * 24.0 + _cycle.start_hour


func _scheduled_type() -> int:
	return model.type_at_hour(total_hours())


func is_raining() -> bool:
	return model.rain > 0.15


func label() -> String:
	return WeatherModel.type_name(current)


## Forces a weather type (debug, tests); pass -1 to go back to the schedule.
func force(type: int, instant: bool = false) -> void:
	model.forced = type
	_update_type()
	if instant:
		model.snap(current)
		_apply()


func _update_type() -> void:
	var t: int = model.forced if model.forced >= 0 else _scheduled_type()
	if t != current:
		current = t
		weather_changed.emit(t)


func _on_clock(sim_delta: float) -> void:
	_update_type()
	model.step(current, sim_delta)
	_water_plots(sim_delta)
	_apply()


func _process(delta: float) -> void:
	var player := get_tree().get_first_node_in_group(&"player") as Node3D
	if player != null:
		_rain.global_position = player.global_position + Vector3(0.0, RAIN_HEIGHT, 0.0)
	_rain.emitting = model.rain > 0.05
	_rain.amount = clampi(int(MAX_RAIN_DROPS * model.rain), 8, MAX_RAIN_DROPS)
	if current == WeatherModel.Type.STORM and model.rain > 0.5:
		_next_strike -= delta
		if _next_strike <= 0.0:
			_next_strike = _rng.randf_range(5.0, 16.0)
			_strike(_rng.randf_range(80.0, 900.0))
	if _flash_time > 0.0:
		_flash_time -= delta
		_flash.light_energy = maxf(_flash_time, 0.0) * 6.0
	for i in range(_pending_thunder.size() - 1, -1, -1):
		_pending_thunder[i] -= delta
		if _pending_thunder[i] <= 0.0:
			_pending_thunder.remove_at(i)
			Sfx.play("thunder", -4.0)


## One lightning strike `distance` metres away: instant flash, thunder after the speed-of-sound delay
## (scaled down so the wait stays playable).
func _strike(distance: float) -> void:
	strikes += 1
	_flash_time = 0.35
	_pending_thunder.append(distance / 343.0 * 2.0)
	lightning.emit(distance)


func _apply() -> void:
	if _cycle != null:
		_cycle.apply_weather(model.light_factor(), model.fog)
	if _ambient != null:
		_ambient.weather_rain = model.rain
		_ambient.weather_wind = model.wind


func _water_plots(sim_delta: float) -> void:
	var rate: float = model.plot_moisture_rate()
	if rate <= 0.0:
		return
	var space: PhysicsDirectSpaceState3D = get_world_3d().direct_space_state
	for n in get_tree().get_nodes_in_group(&"interactable"):
		var plot := n as FarmPlot
		if plot == null or plot.state == FarmPlot.State.WILD or not plot.is_inside_tree():
			continue
		if is_sheltered(space, plot.global_position + Vector3(0, 0.3, 0)):
			continue
		plot.moisture = minf(plot.moisture + rate * sim_delta, 1.0)
		plot.notify_rained_on()


## True when something solid (roof, ceiling) is within SHELTER_RAY metres above `pos`.
static func is_sheltered(space: PhysicsDirectSpaceState3D, pos: Vector3) -> bool:
	var q := PhysicsRayQueryParameters3D.create(pos, pos + Vector3(0, SHELTER_RAY, 0))
	q.collision_mask = 1
	return not space.intersect_ray(q).is_empty()


func _build_rain() -> void:
	_rain = CPUParticles3D.new()
	_rain.name = "RainFall"
	_rain.amount = 8
	_rain.lifetime = 1.0
	_rain.emission_shape = CPUParticles3D.EMISSION_SHAPE_BOX
	_rain.emission_box_extents = Vector3(RAIN_RADIUS, 0.2, RAIN_RADIUS)
	_rain.direction = Vector3(0.15, -1.0, 0.05)
	_rain.spread = 3.0
	_rain.initial_velocity_min = 13.0
	_rain.initial_velocity_max = 16.0
	_rain.gravity = Vector3(0, -9.8, 0)
	_rain.local_coords = false
	var mesh := BoxMesh.new()
	mesh.size = Vector3(0.015, 0.45, 0.015)
	var mat := StandardMaterial3D.new()
	mat.albedo_color = Color(0.75, 0.82, 0.95, 0.55)
	mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	mesh.material = mat
	_rain.mesh = mesh
	_rain.emitting = false
	add_child(_rain)


func _build_flash() -> void:
	_flash = DirectionalLight3D.new()
	_flash.name = "LightningFlash"
	_flash.light_color = Color(0.8, 0.85, 1.0)
	_flash.light_energy = 0.0
	_flash.rotation_degrees = Vector3(-70, 20, 0)
	_flash.shadow_enabled = false
	add_child(_flash)


func to_dict() -> Dictionary:
	return {"seed": seed_value}


static func valid_dict(d: Variant) -> bool:
	if not d is Dictionary or not (d.get("seed") is int or d.get("seed") is float):  # JSON gives floats
		return false
	var s: float = float(d["seed"])
	return is_finite(s) and absf(s) < 1000000000.0 and s == floorf(s)


func restore(d: Dictionary) -> void:
	seed_value = int(d["seed"])
	model = WeatherModel.new(seed_value)
	model.forced = -1
	_rng.seed = seed_value
	current = _scheduled_type()
	model.snap(current)
	_apply()
