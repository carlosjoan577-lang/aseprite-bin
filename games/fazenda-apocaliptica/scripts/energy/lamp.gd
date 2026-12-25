class_name Lamp
extends PowerDevice
## Consumer. The light follows the grid's verdict only: no power, no light.

@export var demand_watts: float = 25.0
@export var light_radius: float = 0.0  ## creature-repelling radius (0 = the creature default)

@onready var _light: OmniLight3D = $Light
@onready var _bulb: MeshInstance3D = $Bulb
var _bulb_mat: StandardMaterial3D


func _ready() -> void:
	super._ready()
	add_to_group(&"lamp")
	_bulb_mat = StandardMaterial3D.new()
	_bulb.material_override = _bulb_mat
	_present()


func grid_watts() -> float:
	return demand_watts


func is_lit() -> bool:
	return _light.visible


func _present() -> void:
	if _light == null or _bulb_mat == null:
		return
	if powered and not _light.visible and is_inside_tree():
		Sfx.play_at("lamp_on", global_position + Vector3.UP * 2.0, -4.0)
	_light.visible = powered
	_bulb_mat.emission_enabled = powered
	_bulb_mat.emission = Color(1.0, 0.75, 0.35)
	_bulb_mat.emission_energy_multiplier = 3.0
	_bulb_mat.albedo_color = Color(1.0, 0.85, 0.55) if powered else Color(0.3, 0.28, 0.25)
