class_name WaterSource
extends Interactable
## Well / tap: refills the watering can (the Player's `water` charges). Needs the can in the inventory.

const TOOL_CAN: StringName = &"watering_can"

@export var prompt_text: String = "Encher regador"
@export var size: Vector3 = Vector3(1.2, 1.0, 1.2)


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


func _state_block_reason(actor: Node3D) -> String:
	var inv: Inventory = actor.get("inventory") as Inventory
	if inv == null or not inv.has(TOOL_CAN):
		return tr("Precisa de um regador")
	if int(actor.get("water")) >= Player.WATER_MAX:
		return tr("O regador já está cheio")
	return ""


func _perform(actor: Node3D) -> InteractResult:
	actor.set("water", Player.WATER_MAX)
	Sfx.play("water", -2.0)
	return InteractResult.ok(tr("Regador cheio"))
