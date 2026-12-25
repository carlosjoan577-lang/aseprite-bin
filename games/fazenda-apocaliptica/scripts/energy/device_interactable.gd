class_name DeviceInteractable
extends Interactable
## Interaction handle on a power device (child node with its own layer-3 collider).

@export var box_size: Vector3 = Vector3(0.5, 0.5, 0.5)
@export var box_offset: Vector3 = Vector3.ZERO


func _ready() -> void:
	super._ready()
	var dev := device()
	if dev != null and object_id == &"":
		object_id = StringName("%s.%s" % [dev.name, name])
	var body := StaticBody3D.new()
	body.collision_layer = LAYER_INTERACTABLE
	body.collision_mask = 0
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = box_size
	cs.shape = box
	cs.position = box_offset
	body.add_child(cs)
	add_child(body)


func highlight_root() -> Node:
	return get_parent()


func device() -> PowerDevice:
	return get_parent() as PowerDevice


func interaction_point() -> Vector3:
	return global_transform * box_offset
