class_name Battery
extends PowerDevice
## Energy store. Charges from surplus and discharges into a deficit (the grid decides, see PowerGrid).
## The stored energy lives in the grid (single source of truth); this node presents it and saves it.

@export var rate_watts: float = 150.0  ## max charge / discharge power
@export var capacity_ws: float = 18000.0  ## watt-seconds (150 W for 2 minutes of simulated time)

@onready var _led: MeshInstance3D = get_node_or_null("Led") as MeshInstance3D
var _led_mat: StandardMaterial3D


func grid_kind() -> PowerGrid.Kind:
	return PowerGrid.Kind.BATTERY


func grid_watts() -> float:
	return rate_watts


func charge_ws() -> float:
	return manager.grid.battery_charge(name) if manager != null else 0.0


func charge_ratio() -> float:
	return clampf(charge_ws() / maxf(capacity_ws, 0.001), 0.0, 1.0)


func get_state() -> Dictionary:
	return {"charge": charge_ws()}


func set_state(state: Dictionary) -> void:
	if manager != null:
		manager.grid.set_battery(name, capacity_ws, float(state.get("charge", 0.0)))
	_present()


func apply_power(is_powered: bool, info: Dictionary) -> void:
	super.apply_power(is_powered, info)


func _present() -> void:
	if _led == null:
		return
	if _led_mat == null:
		_led_mat = StandardMaterial3D.new()
		_led_mat.emission_enabled = true
		_led.material_override = _led_mat
	var r: float = charge_ratio()
	var c := Color(0.9, 0.15, 0.1).lerp(Color(0.2, 0.9, 0.3), r)
	_led_mat.albedo_color = c
	_led_mat.emission = c
	_led_mat.emission_energy_multiplier = 0.4 + r
