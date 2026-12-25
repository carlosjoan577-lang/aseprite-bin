class_name Generator
extends PowerDevice
## Fuel-burning source. Burn rate = idle + per_watt * load, integrated in simulated time (exact for long ticks).

signal fuel_changed

@export var output_watts: float = 100.0
@export var fuel_capacity: float = 20.0  ## L
@export var burn_idle: float = 0.004  ## L/s while running
@export var burn_per_watt: float = 0.0002  ## L/s per W of load

var fuel: float = 0.0
var running: bool = false
var last_load: float = 0.0

@onready var _body: MeshInstance3D = $Body


func grid_kind() -> PowerGrid.Kind:
	return PowerGrid.Kind.SOURCE


func grid_watts() -> float:
	return output_watts * output_factor()


## A damaged generator (under half integrity) loses output: 50% at the threshold, down to 25% when nearly broken.
func output_factor() -> float:
	var r: float = health_ratio()
	return 1.0 if r >= 0.5 else 0.25 + 0.5 * r


func grid_active() -> bool:
	return running and fuel > 0.0


func start() -> String:
	if running:
		return ""
	if fuel <= 0.0:
		return "Sem combustível"
	running = true
	if is_inside_tree():
		Sfx.play_at("generator_start", global_position, 0.0)
	_present()
	return ""


func stop() -> void:
	running = false
	last_load = 0.0
	_present()


## Adds fuel (litres). Returns how many litres were accepted.
func refuel(liters: float) -> float:
	var taken: float = clampf(liters, 0.0, fuel_capacity - fuel)
	fuel += taken
	if taken > 0.0:
		fuel_changed.emit()
	return taken


## Burns fuel for `sim_delta` seconds under `load_w`. Returns true if the generator ran dry (stopped) in this tick.
func simulate(sim_delta: float, load_w: float) -> bool:
	if not running or sim_delta <= 0.0:
		return false
	last_load = load_w
	var rate: float = burn_idle + burn_per_watt * load_w
	var run_time: float = minf(sim_delta, fuel / rate)
	fuel = maxf(fuel - rate * run_time, 0.0)
	fuel_changed.emit()
	if fuel <= 0.0 or run_time < sim_delta:
		fuel = 0.0
		running = false
		last_load = 0.0
		_present()
		return true
	return false


func get_state() -> Dictionary:
	return {"fuel": fuel, "running": running}


func set_state(state: Dictionary) -> void:
	fuel = clampf(float(state.get("fuel", 0.0)), 0.0, fuel_capacity)
	running = bool(state.get("running", false)) and fuel > 0.0
	_present()


func _present() -> void:
	if _body == null:
		return
	var mat := _body.material_override as StandardMaterial3D
	if mat == null:
		mat = StandardMaterial3D.new()
		_body.material_override = mat
	if mat.albedo_texture == null:
		mat.albedo_texture = load("res://assets/textures/tex_metal.png")
		mat.texture_filter = BaseMaterial3D.TEXTURE_FILTER_NEAREST
	mat.albedo_color = Color(1.0, 0.45, 0.38) if running else Color(0.8, 0.75, 0.72)
	if is_inside_tree():
		Sfx.attach_loop(self, "gen", "generator_loop", running, -4.0)
