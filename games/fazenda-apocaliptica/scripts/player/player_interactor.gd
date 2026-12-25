class_name PlayerInteractor
extends Node
## Casts a ray from the camera (layer 3 only), tracks the focused Interactable and executes it on the
## `interact` action. Distance and state are validated by the Interactable itself.

signal focus_changed(target: Interactable)
signal interacted(target: Interactable, result: InteractResult)

@export var reach: float = 2.6

var focus: Interactable
var _player: Player
var _ray: RayCast3D


func _ready() -> void:
	_player = get_parent() as Player
	_ray = RayCast3D.new()
	_ray.target_position = Vector3(0.0, 0.0, -reach)
	_ray.collision_mask = Interactable.LAYER_INTERACTABLE
	_ray.collide_with_areas = false
	_ray.exclude_parent = true
	_player.get_node("Head/Camera3D").add_child(_ray)


func _physics_process(_delta: float) -> void:
	var next: Interactable = null
	if _player.input_enabled:
		_ray.force_raycast_update()
		if _ray.is_colliding():
			next = _owner_interactable(_ray.get_collider() as Node)
	if next != focus:
		if focus != null and is_instance_valid(focus):
			focus.set_highlight(false)
		focus = next
		if focus != null:
			focus.set_highlight(true)
		focus_changed.emit(focus)


func _unhandled_input(event: InputEvent) -> void:
	if _player.input_enabled and event.is_action_pressed(&"interact"):
		try_interact()


## Executes the focused interactable. Returns null when nothing is focused.
func try_interact() -> InteractResult:
	if focus == null or not is_instance_valid(focus):
		return null
	var target: Interactable = focus
	var result: InteractResult = target.interact(_player)
	interacted.emit(target, result)
	if not result.success:
		Sfx.play("deny", -6.0)
	elif not (target is Collectible):
		Sfx.play("interact", -4.0)
	return result


## Prompt text for the HUD: the action, or the block reason, or empty without focus.
func prompt() -> String:
	if focus == null or not is_instance_valid(focus):
		return ""
	var reason: String = focus.get_block_reason(_player)
	return focus.get_prompt(_player) if reason.is_empty() else reason


func prompt_is_blocked() -> bool:
	return focus != null and is_instance_valid(focus) and not focus.get_block_reason(_player).is_empty()


func _owner_interactable(node: Node) -> Interactable:
	while node != null:
		if node is Interactable:
			return node as Interactable
		node = node.get_parent()
	return null
