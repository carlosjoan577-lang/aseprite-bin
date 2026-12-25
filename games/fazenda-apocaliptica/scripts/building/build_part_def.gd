class_name BuildPartDef
extends Resource
## A placeable part: scene, footprint (for validation and the preview), material cost.

@export var id: StringName = &""
@export var display_name: String = ""
@export var scene: PackedScene
## Footprint box (x, height, z) with the origin at the bottom centre.
@export var size: Vector3 = Vector3.ONE
@export var cost: Array[ItemStack] = []
@export var can_rotate: bool = true


func cost_text() -> String:
	var parts: PackedStringArray = []
	for s in cost:
		parts.append("%s x%d" % [s.item.display_name, s.count])
	return ", ".join(parts)
