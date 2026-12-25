class_name CircuitBreaker
extends PowerDevice
## In-line protection: conducts while closed and not tripped. When its part of the grid overloads it trips
## (opens) by itself and stays open until the player resets it, so one reset after fixing the cause restores power.

var closed: bool = true
var tripped: bool = false

@onready var _lever: MeshInstance3D = get_node_or_null("Lever") as MeshInstance3D


func grid_kind() -> PowerGrid.Kind:
	return PowerGrid.Kind.SWITCH


func grid_active() -> bool:
	return closed and not tripped


func trip() -> void:
	tripped = true
	_present()
	if is_inside_tree():
		Sfx.play_at("deny", global_position + Vector3.UP, -2.0)


## Reset after a trip, or plain on/off otherwise.
func toggle() -> String:
	if tripped:
		tripped = false
		closed = true
		_present()
		return "Disjuntor rearmado"
	closed = not closed
	_present()
	return "Disjuntor ligado" if closed else "Disjuntor desligado"


func get_state() -> Dictionary:
	return {"closed": closed, "tripped": tripped}


func set_state(state: Dictionary) -> void:
	closed = bool(state.get("closed", true))
	tripped = bool(state.get("tripped", false))
	_present()


func _present() -> void:
	if _lever == null:
		return
	_lever.rotation.x = deg_to_rad(35.0) if grid_active() else deg_to_rad(-35.0)
