class_name PlacedStructure
extends StaticBody3D
## Root of every placed part. Layers: 1 (world, blocks the player) + 5 (buildable, found by the build ray).

var part: BuildPartDef
var manager: BuildManager


func _ready() -> void:
	add_to_group(&"placed")


## Device-specific state for saving (override).
func get_state() -> Dictionary:
	return {}


func set_state(_state: Dictionary) -> void:
	pass
