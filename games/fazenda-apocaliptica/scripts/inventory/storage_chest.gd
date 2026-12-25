class_name StorageChest
extends Interactable
## Storage container with its own inventory. Interacting opens the StorageMenu (group "storage_menu").

signal opened

@export var slots: int = 24
@export var size: Vector3 = Vector3(1.1, 0.8, 0.7)
@export var title: String = "Baú"

var inventory: Inventory


func _ready() -> void:
	super._ready()
	inventory = Inventory.new(slots)
	var body := StaticBody3D.new()
	body.collision_layer = LAYER_INTERACTABLE | 1
	body.collision_mask = 0
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = size
	cs.shape = box
	cs.position.y = size.y * 0.5
	body.add_child(cs)
	add_child(body)


func get_prompt(_actor: Node3D) -> String:
	return tr("Abrir %s") % tr(title)


func interaction_point() -> Vector3:
	return global_position + Vector3(0.0, size.y * 0.5, 0.0)


func _perform(actor: Node3D) -> InteractResult:
	opened.emit()
	var menu: Node = get_tree().get_first_node_in_group(&"storage_menu")
	if menu != null:
		menu.call(&"open", self, actor)
	return InteractResult.ok()


func to_array() -> Array:
	var out: Array = []
	var snap: Array = inventory.snapshot()
	for i in snap[0].size():
		var it: ItemDef = snap[0][i]
		out.append(null if it == null else [String(it.id), int(snap[1][i])])
	return out


func load_array(arr: Array) -> void:
	var items: Array = []
	var counts: Array = []
	for slot: Variant in arr:
		items.append(null if slot == null else load("res://resources/items/%s.tres" % slot[0]))
		counts.append(0 if slot == null else int(slot[1]))
	inventory.restore([items, counts])
