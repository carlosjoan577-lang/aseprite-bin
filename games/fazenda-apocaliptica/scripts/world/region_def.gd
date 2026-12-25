class_name RegionDef
extends Resource
## A named area of the map (data). Regions with a scene are streamed in and out by RegionManager;
## the farm itself has no scene (it is always loaded).

@export var id: StringName = &""
@export var display_name: String = ""
@export var scene: PackedScene
@export var center: Vector3 = Vector3.ZERO
@export var size: Vector2 = Vector2(100, 100)  ## x, z extent of the area (map and "which region am I in")
@export var load_radius: float = 130.0  ## distance from the centre at which it loads
@export var unload_radius: float = 170.0  ## and unloads (hysteresis)
@export_range(0, 3) var danger: int = 0
@export_multiline var blurb: String = ""
@export var poi_names: PackedStringArray = PackedStringArray()
@export var poi_positions: PackedVector3Array = PackedVector3Array()  ## world coordinates


func contains(pos: Vector3) -> bool:
	return absf(pos.x - center.x) <= size.x * 0.5 and absf(pos.z - center.z) <= size.y * 0.5


func rect() -> Rect2:
	return Rect2(center.x - size.x * 0.5, center.z - size.y * 0.5, size.x, size.y)


func distance_to(pos: Vector3) -> float:
	return Vector2(pos.x - center.x, pos.z - center.z).length()
