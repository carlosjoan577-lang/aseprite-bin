class_name Errante
extends CharacterBody3D
## The prototype creature (family "Errantes"). No navigation mesh: steering + wall sliding, which is enough for
## the farm yard (see docs/DECISIONS.md D-027). It cannot open doors, avoids the light of lit lamps, hears
## noises, sees with a field of view and line of sight, and gives up when it cannot reach its target.

enum State { INACTIVE, PATROL, INVESTIGATE, CHASE, SEARCH, RETREAT, RETURN, STAGGER, DEFEATED }

signal state_changed(new_state: State)
signal attack_windup_started

const STRUCTURE_DAMAGE_FACTOR: float = 1.5
signal attacked_player(damage: float)
signal defeated

const WORLD_MASK: int = 1

@export var config: CreatureConfig

var state: State = State.INACTIVE
var health: float = 0.0
var patrol_points: Array[Vector3] = []
var attacking: bool = false  ## true during the windup telegraph

var _goal: Vector3 = Vector3.ZERO
var _last_seen: Vector3 = Vector3.ZERO
var _patrol_index: int = 0
var _state_time: float = 0.0
var _perceive_timer: float = 0.0
var _lose_timer: float = 0.0
var _attack_timer: float = 0.0
var _cooldown: float = 0.0
var _retreat_dir: Vector3 = Vector3.ZERO
var _after_stagger: State = State.CHASE
var _dismissed: bool = false
var _stuck_timer: float = 0.0
var _stuck_ref: Vector3 = Vector3.ZERO
var _wish: Vector3 = Vector3.ZERO
var _gravity: float = float(ProjectSettings.get_setting("physics/3d/default_gravity", 9.8))
var _eyes_mat: StandardMaterial3D
var _defeat_timer: float = 0.0

@onready var _eyes: MeshInstance3D = $Model/Eyes


func _ready() -> void:
	if config == null:
		config = CreatureConfig.new()
	health = config.max_health
	add_to_group(&"creature")
	add_to_group(&"noise_listeners")
	_eyes_mat = StandardMaterial3D.new()
	_eyes_mat.emission_enabled = true
	_eyes.material_override = _eyes_mat
	_paint_eyes()


## Starts the night behaviour at `spawn`, patrolling through `points`.
func activate(spawn: Vector3, points: Array[Vector3]) -> void:
	global_position = spawn
	patrol_points = points
	_patrol_index = 0
	health = config.max_health
	_dismissed = false
	_stuck_ref = spawn
	if points.is_empty():
		_set_state(State.SEARCH)
	else:
		_goal = points[0]
		_set_state(State.PATROL)


## Dawn: leave. It retreats and removes itself once far from the player or after a while.
func dismiss() -> void:
	if state == State.DEFEATED or state == State.INACTIVE:
		return
	_dismissed = true
	var away: Vector3 = global_position - _home_center()
	away.y = 0.0
	_retreat_dir = away.normalized() if away.length() > 0.1 else Vector3.BACK
	_set_state(State.RETREAT)


func hear_noise(source: Vector3, radius: float) -> void:
	if _dismissed or state not in [State.PATROL, State.RETURN, State.SEARCH, State.INVESTIGATE]:
		return
	if Perception.hears(global_position, source, radius):
		_goal = source
		_set_state(State.INVESTIGATE)


func take_hit(damage: float, from_position: Vector3) -> void:
	if state == State.DEFEATED or state == State.INACTIVE or damage <= 0.0:
		return
	health = maxf(health - damage, 0.0)
	attacking = false
	if health <= 0.0:
		_defeat()
		return
	var kick: Vector3 = global_position - from_position
	kick.y = 0.0
	velocity = kick.normalized() * 4.0
	_after_stagger = State.RETREAT if health <= config.max_health * config.flee_health_ratio else State.CHASE
	if _after_stagger == State.RETREAT:
		_retreat_dir = kick.normalized()
	_set_state(State.STAGGER)


func _weather_sight() -> float:
	var w := get_tree().get_first_node_in_group(&"weather") as WeatherSystem
	return w.model.sight_factor() if w != null else 1.0


## True when `pos` is inside the light of any lit lamp (creatures keep out of it).
static func lit_at(tree: SceneTree, pos: Vector3, radius: float) -> bool:
	for n in tree.get_nodes_in_group(&"lamp"):
		var lamp := n as Lamp
		if lamp != null and lamp.is_lit() and Vector2(lamp.global_position.x - pos.x, lamp.global_position.z - pos.z).length() < maxf(radius, lamp.light_radius):
			return true
	return false


func _physics_process(delta: float) -> void:
	if state == State.INACTIVE:
		return
	if state == State.DEFEATED:
		_defeat_timer -= delta
		if _defeat_timer <= 0.0:
			queue_free()
		return
	_state_time += delta
	_cooldown = maxf(_cooldown - delta, 0.0)
	_perceive_timer -= delta
	if _perceive_timer <= 0.0:
		_perceive_timer = config.perception_interval
		_perceive()
	_wish = Vector3.ZERO
	match state:
		State.PATROL: _do_patrol()
		State.INVESTIGATE: _do_investigate()
		State.CHASE: _do_chase(delta)
		State.SEARCH: _do_search()
		State.RETREAT: _do_retreat()
		State.RETURN: _do_return()
		State.STAGGER: _do_stagger()
	_apply_motion(delta)


func _perceive() -> void:
	if state in [State.STAGGER, State.RETREAT, State.DEFEATED, State.INACTIVE] or _dismissed:
		return
	var player := get_tree().get_first_node_in_group(&"player") as Player
	var sees: bool = false
	if player != null and not player.vitals.dead:
		var eye: Vector3 = global_position + Vector3(0.0, 1.7, 0.0)
		var chest: Vector3 = player.global_position + Vector3(0.0, 1.2, 0.0)
		var near: bool = Vector2(global_position.x - player.global_position.x, global_position.z - player.global_position.z).length() <= config.sense_radius
		var in_view: bool = near or Perception.in_view(eye, -global_basis.z, chest, config.sight_range * _weather_sight(), config.sight_fov_deg)
		sees = in_view and not _line_blocked(eye, chest)
		if sees:
			_last_seen = player.global_position
	if sees:
		_lose_timer = 0.0
		if state != State.CHASE:
			_set_state(State.CHASE)
	elif state == State.CHASE:
		_lose_timer += config.perception_interval
		if _lose_timer >= config.lose_interest_time:
			_goal = _last_seen
			_set_state(State.INVESTIGATE)


func _line_blocked(from: Vector3, to: Vector3) -> bool:
	var q := PhysicsRayQueryParameters3D.create(from, to, WORLD_MASK)
	q.exclude = [get_rid()]
	return not get_world_3d().direct_space_state.intersect_ray(q).is_empty()


func _do_patrol() -> void:
	if patrol_points.is_empty():
		return
	if _flat_dist(_goal) < 1.5:
		_patrol_index = (_patrol_index + 1) % patrol_points.size()
		_goal = patrol_points[_patrol_index]
	_steer_to(_goal, config.patrol_speed)


func _do_investigate() -> void:
	if _flat_dist(_goal) < 1.5:
		_set_state(State.SEARCH)
		return
	_steer_to(_goal, config.patrol_speed * 1.5)


func _do_chase(_delta: float) -> void:
	var player := get_tree().get_first_node_in_group(&"player") as Player
	if player == null or player.vitals.dead:
		_set_state(State.RETURN)
		return
	var dist: float = _flat_dist(player.global_position)
	if attacking:
		_attack_timer -= _delta
		if _attack_timer <= 0.0:
			attacking = false
			_cooldown = config.attack_cooldown
			_paint_eyes()
			var wall: PlacedStructure = _blocking_structure(player)
			if wall != null and _flat_dist(player.global_position) > config.attack_range:
				Sfx.play_at("creature_hit", wall.global_position, 0.0)
				wall.take_damage(config.attack_damage * STRUCTURE_DAMAGE_FACTOR)
				return
			if _flat_dist(player.global_position) <= config.attack_range * 1.4 and not _line_blocked(global_position + Vector3.UP * 1.2, player.global_position + Vector3.UP * 1.0):
				Sfx.play_at("creature_hit", player.global_position, 0.0)
				player.vitals.take_damage(config.attack_damage * Difficulty.value("creature_damage"))
				attacked_player.emit(config.attack_damage)
		return
	var blocker: PlacedStructure = _blocking_structure(player) if _cooldown <= 0.0 else null
	if (dist <= config.attack_range or blocker != null) and _cooldown <= 0.0:
		attacking = true
		_attack_timer = config.attack_windup
		_face(player.global_position)
		_paint_eyes()
		Sfx.play_at("creature_windup", global_position + Vector3.UP * 1.5, 0.0)
		attack_windup_started.emit()
		return
	if dist > config.attack_range * 0.7:
		_steer_to(player.global_position, config.chase_speed)
	else:
		_face(player.global_position)


## A placed structure between this creature and the player within striking distance (null when none).
func _blocking_structure(player: Node3D) -> PlacedStructure:
	var from: Vector3 = global_position + Vector3.UP * 1.0
	var to: Vector3 = from + (player.global_position + Vector3.UP * 1.0 - from).normalized() * config.attack_range * 1.1
	var q := PhysicsRayQueryParameters3D.create(from, to, WORLD_MASK)
	q.exclude = [get_rid()]
	var hit: Dictionary = get_world_3d().direct_space_state.intersect_ray(q)
	if hit.is_empty():
		return null
	var n: Node = hit["collider"] as Node
	while n != null:
		if n is PlacedStructure:
			return n as PlacedStructure
		n = n.get_parent()
	return null


func _do_search() -> void:
	if _state_time >= config.search_time:
		_set_state(State.RETURN)


func _do_retreat() -> void:
	_wish = _retreat_dir * config.chase_speed * 0.8
	if _dismissed:
		var player := get_tree().get_first_node_in_group(&"player") as Node3D
		var far: bool = player == null or _flat_dist(player.global_position) > 45.0
		if far or _state_time > 25.0:
			_set_state(State.INACTIVE)
			queue_free()
		return
	if _state_time >= config.retreat_time:
		_set_state(State.RETURN)


func _do_return() -> void:
	if patrol_points.is_empty():
		return
	var best: int = 0
	for i in patrol_points.size():
		if _flat_dist(patrol_points[i]) < _flat_dist(patrol_points[best]):
			best = i
	_patrol_index = best
	_goal = patrol_points[best]
	_set_state(State.PATROL)


func _do_stagger() -> void:
	velocity.x = move_toward(velocity.x, 0.0, 12.0 * get_physics_process_delta_time())
	velocity.z = move_toward(velocity.z, 0.0, 12.0 * get_physics_process_delta_time())
	if _state_time >= config.stagger_time:
		_set_state(_after_stagger)


func _steer_to(point: Vector3, speed: float) -> void:
	var dir: Vector3 = point - global_position
	dir.y = 0.0
	if dir.length() < 0.05:
		return
	_wish = dir.normalized() * speed


func _apply_motion(delta: float) -> void:
	# Light: never step into the light of a lit lamp; being caught inside it makes the creature back off.
	if state not in [State.RETREAT, State.STAGGER]:
		if lit_at(get_tree(), global_position, config.light_avoid_radius):
			_retreat_dir = _away_from_light()
			_set_state(State.RETREAT)
			_wish = Vector3.ZERO
		elif _wish != Vector3.ZERO and lit_at(get_tree(), global_position + _wish.normalized() * 0.8, config.light_avoid_radius):
			_retreat_dir = _away_from_light()
			_wish = Vector3.ZERO
			_set_state(State.RETREAT)
	if state != State.STAGGER:
		velocity.x = _wish.x
		velocity.z = _wish.z
	velocity.y = 0.0 if is_on_floor() else velocity.y - _gravity * delta
	move_and_slide()
	if _wish.length() > 0.1:
		_face(global_position + _wish)
		_check_stuck(delta)
	else:
		_stuck_timer = 0.0
		_stuck_ref = global_position


func _check_stuck(delta: float) -> void:
	if global_position.distance_to(_stuck_ref) > 0.3:
		_stuck_ref = global_position
		_stuck_timer = 0.0
		return
	_stuck_timer += delta
	if _stuck_timer >= config.stuck_time:
		_stuck_timer = 0.0
		_stuck_ref = global_position
		match state:
			State.CHASE, State.INVESTIGATE:
				_set_state(State.SEARCH)
			State.PATROL:
				_patrol_index = (_patrol_index + 1) % maxi(patrol_points.size(), 1)
				_goal = patrol_points[_patrol_index] if not patrol_points.is_empty() else _goal


func _away_from_light() -> Vector3:
	var best: Lamp = null
	var best_d: float = INF
	for n in get_tree().get_nodes_in_group(&"lamp"):
		var l := n as Lamp
		if l != null and l.is_lit():
			var d: float = _flat_dist(l.global_position)
			if d < best_d:
				best_d = d
				best = l
	if best == null:
		return Vector3.BACK
	var away: Vector3 = global_position - best.global_position
	away.y = 0.0
	return away.normalized() if away.length() > 0.01 else Vector3.BACK


func _defeat() -> void:
	_set_state(State.DEFEATED)
	_defeat_timer = 2.0
	collision_layer = 0
	_model_fall()
	defeated.emit()


func _model_fall() -> void:
	var tw := create_tween()
	tw.tween_property($Model, "rotation:x", -PI / 2.0, 0.6)


func _set_state(s: State) -> void:
	if s == state:
		return
	state = s
	_state_time = 0.0
	_stuck_timer = 0.0
	if s != State.CHASE:
		attacking = false
	if s == State.CHASE:
		_lose_timer = 0.0
	_paint_eyes()
	if s == State.CHASE:
		Sfx.play_at("creature_growl", global_position + Vector3.UP * 1.5, 2.0)
	state_changed.emit(s)


func _paint_eyes() -> void:
	if _eyes_mat == null:
		return
	var c := Color(0.35, 0.35, 0.3)
	match state:
		State.PATROL, State.RETURN: c = Color(0.9, 0.75, 0.2)
		State.INVESTIGATE, State.SEARCH: c = Color(1.0, 0.55, 0.1)
		State.CHASE: c = Color(1.0, 0.1, 0.05)
	if attacking:
		c = Color(1.0, 1.0, 1.0)
	_eyes_mat.albedo_color = c
	_eyes_mat.emission = c
	_eyes_mat.emission_energy_multiplier = 4.0 if attacking else 2.0


func _face(point: Vector3) -> void:
	var d: Vector3 = point - global_position
	d.y = 0.0
	if d.length() > 0.01:
		rotation.y = lerp_angle(rotation.y, atan2(-d.x, -d.z), 0.25)


func _flat_dist(p: Vector3) -> float:
	return Vector2(p.x - global_position.x, p.z - global_position.z).length()


func _home_center() -> Vector3:
	var player := get_tree().get_first_node_in_group(&"player") as Node3D
	return player.global_position if player != null else Vector3.ZERO
