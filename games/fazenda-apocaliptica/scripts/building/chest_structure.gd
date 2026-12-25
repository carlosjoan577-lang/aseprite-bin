class_name ChestStructure
extends PlacedStructure
## Placeable storage chest: a StorageChest interactable child, contents saved in the structure state.

var chest: StorageChest


func _ready() -> void:
	super._ready()
	chest = StorageChest.new()
	chest.name = "Chest"
	chest.slots = 20
	chest.object_id = &""
	add_child(chest)


func get_state() -> Dictionary:
	return {"items": chest.to_array()} if chest != null else {}


func set_state(state: Dictionary) -> void:
	if chest != null and state.get("items") is Array and (state["items"] as Array).size() == chest.slots:
		chest.load_array(state["items"])
