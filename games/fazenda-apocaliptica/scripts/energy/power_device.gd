class_name PowerDevice
extends PlacedStructure
## A placed part that takes part in the power grid. The grid decides; devices only present the result.

@export var socket_height: float = 1.0  ## where cables attach, above the origin

var powered: bool = false
var overloaded: bool = false


func socket_position() -> Vector3:
	return global_position + Vector3(0.0, socket_height, 0.0)


func grid_kind() -> PowerGrid.Kind:
	return PowerGrid.Kind.CONSUMER


func grid_watts() -> float:
	return 0.0


func grid_active() -> bool:
	return true


## Called by the manager after every solve.
func apply_power(is_powered: bool, info: Dictionary) -> void:
	powered = is_powered
	overloaded = info.get("overload", false)
	_present()


func _present() -> void:
	pass
