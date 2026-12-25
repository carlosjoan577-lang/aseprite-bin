class_name PowerSwitch
extends PowerDevice
## In-line switch: conducts only while closed.

var closed: bool = false

@onready var _lever: MeshInstance3D = $Lever


func grid_kind() -> PowerGrid.Kind:
	return PowerGrid.Kind.SWITCH


func grid_active() -> bool:
	return closed


func set_closed(value: bool) -> void:
	closed = value
	_present()


func get_state() -> Dictionary:
	return {"closed": closed}


func set_state(state: Dictionary) -> void:
	set_closed(bool(state.get("closed", false)))


func _present() -> void:
	if _lever == null:
		return
	_lever.rotation.x = deg_to_rad(-35.0) if closed else deg_to_rad(35.0)
