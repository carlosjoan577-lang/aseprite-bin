class_name DayCycle
extends Node
## World clock and lighting. Integrates simulated time (GameClock) into an hour of day, emits phase changes
## and drives the sun/moon light, sky, ambient and fog of the world it lives in.
## One simulated minute of game time = day_length / 1440 simulated seconds.

signal phase_changed(phase: DayClock.Phase)
signal day_started(day: int)  ## fires at dawn start; the number of the new day (1-based)

@export var day_length: float = 1440.0  ## simulated seconds for 24 game hours
@export var start_hour: float = 17.0

var elapsed: float = 0.0
var phase: DayClock.Phase = DayClock.Phase.DAY

var _sun: DirectionalLight3D
var _env: Environment
var _sky: ProceduralSkyMaterial
var _last_visual_hour: float = -1.0
var _w_light: float = 1.0  ## weather: multiplier on direct light (clouds)
var _w_fog: float = 0.0  ## weather: 0..1 extra fog


func _ready() -> void:
	add_to_group(&"day_cycle")
	var world: Node = get_parent()
	_sun = world.get_node_or_null("Sun") as DirectionalLight3D
	var we := world.get_node_or_null("WorldEnvironment") as WorldEnvironment
	if we != null and we.environment != null:
		_env = we.environment.duplicate() as Environment
		we.environment = _env
		if _env.sky != null and _env.sky.sky_material is ProceduralSkyMaterial:
			_env.sky = _env.sky.duplicate() as Sky
			_sky = (_env.sky.sky_material as ProceduralSkyMaterial).duplicate() as ProceduralSkyMaterial
			_env.sky.sky_material = _sky
	phase = DayClock.phase_for(hour())
	_apply_visuals()
	GameClock.ticked.connect(advance)


func hour() -> float:
	return DayClock.hour_at(elapsed, day_length, start_hour)


## 1-based day number.
func day() -> int:
	return DayClock.days_elapsed(elapsed, day_length, start_hour) + 1


func is_night() -> bool:
	return phase == DayClock.Phase.NIGHT


func advance(sim_delta: float) -> void:
	if not is_finite(sim_delta) or sim_delta <= 0.0:
		return
	var before_day: int = day()
	var before_phase: DayClock.Phase = phase
	elapsed += sim_delta
	_after_change(before_phase, before_day)


## Restores saved elapsed time without emitting phase signals (the director restores its own state).
func restore_elapsed(value: float) -> void:
	if not is_finite(value) or value < 0.0:
		return
	elapsed = value
	phase = DayClock.phase_for(hour())
	_apply_visuals()


## Jumps to an hour of the current or next day (never backwards in total time).
func set_hour(target: float) -> void:
	var h: float = hour()
	var forward: float = fposmod(target - h, 24.0)
	var before_day: int = day()
	var before_phase: DayClock.Phase = phase
	elapsed += forward / 24.0 * day_length
	_after_change(before_phase, before_day)


func _after_change(before_phase: DayClock.Phase, _before_day: int) -> void:
	var now: DayClock.Phase = DayClock.phase_for(hour())
	phase = now
	if absf(hour() - _last_visual_hour) > 0.02 or now != before_phase:
		_apply_visuals()
	if now != before_phase:
		if now == DayClock.Phase.DAWN:
			day_started.emit(day())
		phase_changed.emit(now)


## Weather input: `light` multiplies the sun, `fog` (0..1) thickens the fog. Cheap enough to call every tick.
func apply_weather(light: float, fog: float) -> void:
	if is_equal_approx(light, _w_light) and is_equal_approx(fog, _w_fog):
		return
	_w_light = clampf(light, 0.0, 1.0)
	_w_fog = clampf(fog, 0.0, 1.0)
	_apply_visuals()


func _apply_visuals() -> void:
	var h: float = hour()
	_last_visual_hour = h
	var light: float = DayClock.daylight(h)
	var sun_elev: float = clampf(sin((fposmod(h - 6.0, 24.0)) / 12.0 * PI), 0.0, 1.0)
	var warm: float = (1.0 - sun_elev) * light  # low sun
	if _sun != null:
		_sun.rotation_degrees = Vector3(-(8.0 + 62.0 * sun_elev) if light > 0.0 else -50.0, -35.0, 0.0)
		var day_col: Color = Color(1.0, 0.93, 0.78).lerp(Color(1.0, 0.55, 0.3), warm)
		_sun.light_color = Color(0.45, 0.55, 0.95).lerp(day_col, light)
		_sun.light_energy = lerpf(0.22, 1.25, light) * lerpf(1.0, _w_light, light)
	if _env != null:
		_env.ambient_light_color = Color(0.22, 0.27, 0.45).lerp(Color(0.62, 0.62, 0.66), light)
		_env.ambient_light_energy = lerpf(0.55, 0.85, light)
		_env.fog_light_color = Color(0.05, 0.07, 0.13).lerp(Color(0.72, 0.62, 0.55).lerp(Color(0.8, 0.48, 0.35), warm), light)
		_env.fog_density = lerpf(0.011, 0.004, light) + _w_fog * 0.035
		_env.ambient_light_energy *= lerpf(1.0, 0.8, 1.0 - _w_light)
	if _sky != null:
		var top_day: Color = Color(0.28, 0.5, 0.85).lerp(Color(0.25, 0.28, 0.5), warm)
		var hor_day: Color = Color(0.78, 0.84, 0.9).lerp(Color(0.95, 0.55, 0.3), warm)
		_sky.sky_top_color = Color(0.015, 0.02, 0.07).lerp(top_day, light)
		_sky.sky_horizon_color = Color(0.06, 0.08, 0.15).lerp(hor_day, light)
		_sky.ground_horizon_color = _sky.sky_horizon_color
		_sky.ground_bottom_color = Color(0.02, 0.02, 0.03).lerp(Color(0.2, 0.17, 0.14), light)
