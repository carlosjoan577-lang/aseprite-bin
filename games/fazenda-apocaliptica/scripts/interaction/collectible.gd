class_name Collectible
extends Interactable
## World pickup. On success it hands the item to the actor (`receive_item`) and removes itself.
## Storage lives in the actor; the full inventory arrives in V001.3.

signal collected(item: ItemDef, amount: int)

@export var item: ItemDef
@export_range(1, 999) var amount: int = 1
@export var pickup_size: Vector3 = Vector3(0.5, 0.35, 0.5)

var _collected: bool = false
var _body: StaticBody3D


func _ready() -> void:
	super._ready()
	var body := StaticBody3D.new()
	_body = body
	body.collision_layer = LAYER_INTERACTABLE
	body.collision_mask = 0
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = pickup_size
	cs.shape = box
	cs.position.y = pickup_size.y * 0.5
	body.add_child(cs)
	add_child(body)


func get_prompt(_actor: Node3D) -> String:
	if item == null:
		return ""
	return tr("Coletar %s") % _label()


func interaction_point() -> Vector3:
	return global_position + Vector3(0.0, pickup_size.y * 0.5, 0.0)


func _state_block_reason(actor: Node3D) -> String:
	if item == null or _collected:
		return tr("Nada para coletar")
	if not actor.has_method(&"receive_item"):
		return tr("Não é possível carregar")
	if actor.has_method(&"can_receive") and not actor.call(&"can_receive", item, 1):
		return tr("Inventário cheio")
	return ""


func _perform(actor: Node3D) -> InteractResult:
	var accepted: int = int(actor.call(&"receive_item", item, amount))
	if accepted <= 0:
		return InteractResult.fail(tr("Inventário cheio"))
	if accepted < amount:  # partial pickup: the remainder stays in the world
		var taken: String = "%s x%d" % [item.display_name, accepted]
		amount -= accepted
		return InteractResult.ok(tr("Coletado: %s (o resto não coube)") % taken)
	var msg: String = tr("Coletado: %s") % _label()
	set_collected(true)
	collected.emit(item, amount)
	return InteractResult.ok(msg)


func is_collected() -> bool:
	return _collected


## Collected pickups stay in the tree, hidden and inert, so a loaded save can bring them back.
func set_collected(value: bool) -> void:
	_collected = value
	visible = not value
	if _body != null:
		_body.collision_layer = 0 if value else LAYER_INTERACTABLE
	if value:
		remove_from_group(&"interactable")
	else:
		add_to_group(&"interactable")


func _label() -> String:
	return item.display_name if amount == 1 else "%s x%d" % [item.display_name, amount]
