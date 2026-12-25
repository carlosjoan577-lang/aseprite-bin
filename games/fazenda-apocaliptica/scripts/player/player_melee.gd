class_name PlayerMelee
extends Node
## Basic defense: a short club swing. Costs stamina, makes noise (creatures hear it), has a cooldown and a
## short reach in front of the camera. Hits the first creature inside a cone with a clear line of sight.

signal swung(hit: bool)

const REACH: float = 2.4
const CONE_DEG: float = 40.0
const DAMAGE: float = 25.0
const COOLDOWN: float = 0.75
const STAMINA_COST: float = 10.0
const NOISE_RADIUS: float = 14.0

var cooldown_left: float = 0.0

var _player: Player
var _club: MeshInstance3D


func _ready() -> void:
	_player = get_parent() as Player
	_build_viewmodel()


func _process(delta: float) -> void:
	cooldown_left = maxf(cooldown_left - delta, 0.0)


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed(&"attack") and can_swing():
		swing()


func can_swing() -> bool:
	if _player == null or not _player.input_enabled or get_tree().paused or _player.vitals.dead:
		return false
	var builder := _player.get_node_or_null("Builder") as BuildController
	if builder != null and builder.active:
		return false
	return cooldown_left <= 0.0


## Performs one swing. Returns true when it connected with a creature.
func swing() -> bool:
	if not _player.vitals.try_spend_stamina(STAMINA_COST):
		return false
	cooldown_left = COOLDOWN
	SoundEvent.make(get_tree(), _player.global_position, NOISE_RADIUS)
	var target: Errante = find_target()
	var hit: bool = target != null
	Sfx.play("swing", -6.0)
	if hit:
		Sfx.play_at("hit", target.global_position + Vector3.UP, 0.0)
	if hit:
		target.take_hit(DAMAGE, _player.global_position)
	_animate()
	swung.emit(hit)
	return hit


func find_target() -> Errante:
	var cam: Camera3D = _player.camera
	var origin: Vector3 = cam.global_position
	var fwd: Vector3 = -cam.global_basis.z
	var best: Errante = null
	var best_d: float = INF
	for n in get_tree().get_nodes_in_group(&"creature"):
		var c := n as Errante
		if c == null or c.state == Errante.State.DEFEATED or c.state == Errante.State.INACTIVE:
			continue
		var chest: Vector3 = c.global_position + Vector3(0.0, 1.1, 0.0)
		var to: Vector3 = chest - origin
		var d: float = to.length()
		if d > REACH + 0.4 or d < 0.01 or fwd.angle_to(to) > deg_to_rad(CONE_DEG):
			continue
		var q := PhysicsRayQueryParameters3D.create(origin, chest, 1)
		if not _player.get_world_3d().direct_space_state.intersect_ray(q).is_empty():
			continue
		if d < best_d:
			best_d = d
			best = c
	return best


func _build_viewmodel() -> void:
	_club = MeshInstance3D.new()
	var m := BoxMesh.new()
	m.size = Vector3(0.09, 0.09, 0.7)
	_club.mesh = m
	var mat := StandardMaterial3D.new()
	mat.albedo_color = Color(0.42, 0.28, 0.16)
	_club.material_override = mat
	_club.position = Vector3(0.32, -0.28, -0.55)
	_club.rotation_degrees = Vector3(-25.0, 10.0, 0.0)
	_player.get_node("Head/Camera3D").add_child.call_deferred(_club)


func _animate() -> void:
	if _club == null or not _club.is_inside_tree():
		return
	var rest := Vector3(-25.0, 10.0, 0.0)
	var tw := create_tween()
	tw.tween_property(_club, "rotation_degrees", Vector3(-95.0, -20.0, 0.0), 0.1)
	tw.tween_property(_club, "rotation_degrees", rest, 0.25)
