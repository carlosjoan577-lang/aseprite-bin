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
@export var durability: float = 100.0
## Cell size (x, z) for snapping to neighbours of the same family (floors, roofs). ZERO = no grid snapping.
@export var snap_grid: Vector2 = Vector2.ZERO
## Snaps to the edge midpoints of grid parts (walls, doorways, windows, fences).
@export var snap_edge: bool = false


func cost_text() -> String:
	var parts: PackedStringArray = []
	for s in cost:
		parts.append("%s x%d" % [s.item.display_name, s.count])
	return ", ".join(parts)
