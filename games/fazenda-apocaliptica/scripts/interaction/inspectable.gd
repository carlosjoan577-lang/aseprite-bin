class_name Inspectable
extends Interactable
## Examinable object (notes, signs, mailbox). Shows its text; narrative content is data, not code.

@export var prompt_text: String = "Examinar"
@export_multiline var text: String = ""
@export var size: Vector3 = Vector3(0.6, 0.6, 0.6)  ## interaction collider, centered on the node origin + size.y/2


func _ready() -> void:
	super._ready()
	var body := StaticBody3D.new()
	body.collision_layer = LAYER_INTERACTABLE
	body.collision_mask = 0
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = size
	cs.shape = box
	cs.position.y = size.y * 0.5
	body.add_child(cs)
	add_child(body)


func get_prompt(_actor: Node3D) -> String:
	return tr(prompt_text)


func interaction_point() -> Vector3:
	return global_position + Vector3(0.0, size.y * 0.5, 0.0)


func _perform(_actor: Node3D) -> InteractResult:
	return InteractResult.ok(tr(text))
