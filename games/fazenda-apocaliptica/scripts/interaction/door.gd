class_name Door
extends Interactable
## Hinged door. The node origin is the hinge; the leaf extends along local +X (or -X with `mirror`).
## Positive swing_degrees opens towards local -Z. The leaf is an AnimatableBody3D on layers 1+3, so it
## blocks the player when closed and is also what the interaction ray hits.
## Closing is refused while the player stands inside the leaf's closed volume.

signal state_changed(is_open: bool)

enum State { CLOSED, OPENING, OPEN, CLOSING }

@export var leaf_width: float = 1.0
@export var leaf_height: float = 2.0
@export var leaf_thickness: float = 0.08
@export var swing_degrees: float = 100.0
@export var mirror: bool = false
@export var locked: bool = false
@export var locked_text: String = "Trancada."
@export var open_time: float = 0.5
@export var leaf_tint: Color = Color(0.5, 0.33, 0.2)

var state: State = State.CLOSED
var _leaf: AnimatableBody3D
var _proxy: StaticBody3D
var _tween: Tween


func _ready() -> void:
	super._ready()
	_build_leaf()
	_build_doorway_proxy()


func is_open() -> bool:
	return state == State.OPEN or state == State.OPENING


func set_locked(value: bool) -> void:
	locked = value


func get_prompt(_actor: Node3D) -> String:
	return tr("Fechar porta") if is_open() else tr("Abrir porta")


func interaction_point() -> Vector3:
	return global_transform * Vector3(_dir() * leaf_width * 0.5, leaf_height * 0.5, 0.0)


func _state_block_reason(actor: Node3D) -> String:
	if state == State.OPENING or state == State.CLOSING:
		return tr("A porta está em movimento")
	if state == State.CLOSED and locked:
		return tr(locked_text)
	if state == State.OPEN and _closed_volume_has_body(actor):
		return tr("Algo bloqueia a porta")
	return ""


func _perform(_actor: Node3D) -> InteractResult:
	if state == State.CLOSED:
		_swing(_open_angle(), State.OPENING, State.OPEN)
	else:
		_swing(0.0, State.CLOSING, State.CLOSED)
	return InteractResult.ok()


## Persistence: snaps the leaf open/closed with no animation.
func set_open_instant(open: bool) -> void:
	if _tween != null and _tween.is_valid():
		_tween.kill()
	_leaf.rotation.y = _open_angle() if open else 0.0
	state = State.OPEN if open else State.CLOSED


func _dir() -> float:
	return -1.0 if mirror else 1.0


func _open_angle() -> float:
	return deg_to_rad(swing_degrees) * _dir()


func _swing(target_angle: float, moving: State, done: State) -> void:
	state = moving
	if _tween != null and _tween.is_valid():
		_tween.kill()
	_tween = create_tween()
	_tween.set_process_mode(Tween.TWEEN_PROCESS_PHYSICS)
	_tween.set_trans(Tween.TRANS_SINE)
	_tween.tween_property(_leaf, "rotation:y", target_angle, open_time)
	_tween.finished.connect(func() -> void:
		state = done
		state_changed.emit(is_open()))


## True if the player (layer 2) overlaps the leaf's closed volume.
func _closed_volume_has_body(_actor: Node3D) -> bool:
	if not is_inside_tree():
		return false
	var box := BoxShape3D.new()
	box.size = Vector3(leaf_width, leaf_height, leaf_thickness + 0.3)
	var q := PhysicsShapeQueryParameters3D.new()
	q.shape = box
	q.collision_mask = 2
	q.transform = global_transform * Transform3D(Basis(), Vector3(_dir() * leaf_width * 0.5, leaf_height * 0.5, 0.0))
	return not get_world_3d().direct_space_state.intersect_shape(q, 1).is_empty()


## Interaction-only volume over the closed leaf position (layer 3, no physical collision). Keeps the
## door targetable while it is open, when the swung leaf is edge-on to the player.
func _build_doorway_proxy() -> void:
	_proxy = StaticBody3D.new()
	_proxy.name = "DoorwayProxy"
	_proxy.collision_layer = LAYER_INTERACTABLE
	_proxy.collision_mask = 0
	var shape := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(leaf_width, leaf_height, 0.3)
	shape.shape = box
	shape.position = Vector3(_dir() * leaf_width * 0.5, leaf_height * 0.5, 0.0)
	_proxy.add_child(shape)
	add_child(_proxy)


func _build_leaf() -> void:
	_leaf = AnimatableBody3D.new()
	_leaf.name = "Leaf"
	_leaf.collision_layer = 1 | LAYER_INTERACTABLE
	_leaf.collision_mask = 0
	_leaf.sync_to_physics = true
	add_child(_leaf)
	var offset := Vector3(_dir() * leaf_width * 0.5, leaf_height * 0.5, 0.0)
	var shape := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(leaf_width, leaf_height, leaf_thickness)
	shape.shape = box
	shape.position = offset
	_leaf.add_child(shape)
	var mesh := MeshInstance3D.new()
	var bm := BoxMesh.new()
	bm.size = box.size
	mesh.mesh = bm
	mesh.position = offset
	var mat := StandardMaterial3D.new()
	mat.albedo_color = leaf_tint
	mat.albedo_texture = preload("res://assets/textures/placeholder_grid.png")
	mat.uv1_triplanar = true
	mat.texture_filter = BaseMaterial3D.TEXTURE_FILTER_NEAREST_WITH_MIPMAPS
	mesh.material_override = mat
	_leaf.add_child(mesh)
	# Knob so the opening side reads at a glance.
	var knob := MeshInstance3D.new()
	var sm := SphereMesh.new()
	sm.radius = 0.04
	sm.height = 0.08
	sm.radial_segments = 6
	sm.rings = 3
	knob.mesh = sm
	knob.position = offset + Vector3(_dir() * (leaf_width * 0.5 - 0.1), -0.05, leaf_thickness * 0.5 + 0.03)
	var knob_mat := StandardMaterial3D.new()
	knob_mat.albedo_color = Color(0.75, 0.62, 0.3)
	knob.material_override = knob_mat
	_leaf.add_child(knob)
