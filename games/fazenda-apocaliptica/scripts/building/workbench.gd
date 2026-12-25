class_name Workbench
extends PlacedStructure
## Crafting station: recipes with station = "workbench" are available while the player is within REACH.

const STATION: StringName = &"workbench"
const REACH: float = 3.5


func _ready() -> void:
	super._ready()
	add_to_group(&"workbench")


## Station id available at `pos` (empty when no workbench is in reach).
static func station_near(tree: SceneTree, pos: Vector3) -> StringName:
	for n in tree.get_nodes_in_group(&"workbench"):
		if (n as Node3D).global_position.distance_to(pos) <= REACH:
			return STATION
	return &""
