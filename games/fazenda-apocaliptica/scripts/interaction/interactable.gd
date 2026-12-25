class_name Interactable
extends Node3D
## Common interaction contract (SISTEMAS_E_REGRAS §2): eligibility, prompt text, execution.
## Subclasses override get_prompt(), _state_block_reason() and _perform().
## The collision body that the interaction ray hits must be on physics layer 3 ("interactable");
## the ray result is mapped back to this node by walking up the parents.

const LAYER_INTERACTABLE: int = 4  ## bit value of layer 3

## Stable ID, unique per world. Used by persistence from V001.6 on.
@export var object_id: StringName = &""
## Maximum distance from the actor's eyes to interaction_point() at the moment of execution.
@export var max_distance: float = 3.2


func _ready() -> void:
	add_to_group(&"interactable")


## Action text shown to the player, e.g. "Abrir porta".
func get_prompt(_actor: Node3D) -> String:
	return ""


## Empty string when the interaction is allowed, otherwise the reason (shown to the player).
func get_block_reason(actor: Node3D) -> String:
	if actor == null or not is_instance_valid(actor):
		return tr("Sem ator")
	if _origin_of(actor).distance_to(interaction_point()) > max_distance:
		return tr("Longe demais")
	return _state_block_reason(actor)


func can_interact(actor: Node3D) -> bool:
	return get_block_reason(actor).is_empty()


## Validates and executes. Never acts when the contract says no (distance, state, requirement).
func interact(actor: Node3D) -> InteractResult:
	var reason: String = get_block_reason(actor)
	if not reason.is_empty():
		return InteractResult.fail(reason)
	return _perform(actor)


## World position used for the distance check (override when the origin is not the interaction spot).
func interaction_point() -> Vector3:
	return global_position


func _state_block_reason(_actor: Node3D) -> String:
	return ""


func _perform(_actor: Node3D) -> InteractResult:
	return InteractResult.ok()


func _origin_of(actor: Node3D) -> Vector3:
	var cam: Variant = actor.get("camera")
	if cam is Node3D:
		return (cam as Node3D).global_position
	return actor.global_position
