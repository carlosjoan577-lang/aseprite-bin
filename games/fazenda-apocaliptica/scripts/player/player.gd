class_name Player
extends CharacterBody3D
## First-person controller: acceleration-based movement, gravity, jump, sprint, mouse/gamepad look.
## Capsule 1.8 m tall; the camera sits on a Head pivot (yaw on the body, pitch on the head).

const STEP_PROBE: float = 0.12  ## m, minimum forward probe when stepping up

signal fell_out_of_world
signal item_received(item: ItemDef, amount: int)
signal footstep(surface: StringName)
signal landed(speed: float)
signal water_changed(charges: int)

const WATER_MAX: int = 6  ## watering-can charges
const COYOTE_TIME: float = 0.12
const JUMP_BUFFER: float = 0.12
const STEP_STRIDE: float = 2.1  ## metres between footsteps

@export var config: PlayerConfig

var input_enabled: bool = true
var is_sprinting: bool = false
var inventory: Inventory
var water: int = WATER_MAX:  ## charges left in the watering can (refilled at a WaterSource)
	set(value):
		water = clampi(value, 0, WATER_MAX)
		water_changed.emit(water)

var _pitch: float = 0.0
var _coyote: float = 0.0
var _buffer: float = 0.0
var _stride: float = 0.0
var _bob_phase: float = 0.0
var _was_on_floor: bool = true
var _last_fall_speed: float = 0.0
var _kick: float = 0.0
var _gravity: float = float(ProjectSettings.get_setting("physics/3d/default_gravity", 9.8))

@onready var head: Node3D = $Head
@onready var camera: Camera3D = $Head/Camera3D
@onready var vitals: PlayerVitals = $Vitals


func _ready() -> void:
	if config == null:
		config = PlayerConfig.new()
	head.position.y = config.eye_height
	inventory = Inventory.new(config.inventory_slots)
	_apply_settings()
	Settings.changed.connect(_on_settings_changed)
	vitals.damaged.connect(func(_a: float) -> void: Sfx.play("hurt", -2.0))
	vitals.died.connect(func() -> void: Sfx.play("death"))
	item_received.connect(func(_i: ItemDef, _n: int) -> void: Sfx.play("pickup", -4.0))


func _unhandled_input(event: InputEvent) -> void:
	if not input_enabled:
		return
	var motion := event as InputEventMouseMotion
	if motion != null and Input.mouse_mode == Input.MOUSE_MODE_CAPTURED:
		look(motion.relative * Settings.mouse_sensitivity())


## Applies a look rotation in radians (x = yaw to the right, y = pitch down). Pitch is clamped.
func look(delta_rad: Vector2) -> void:
	rotate_y(-delta_rad.x)
	var sign_y: float = -1.0 if Settings.invert_y else 1.0
	var limit: float = deg_to_rad(config.pitch_limit_deg)
	_pitch = clampf(_pitch - delta_rad.y * sign_y, -limit, limit)
	head.rotation.x = _pitch


func set_pitch(value: float) -> void:
	if is_finite(value):
		var limit: float = deg_to_rad(config.pitch_limit_deg)
		_pitch = clampf(value, -limit, limit)
		head.rotation.x = _pitch


func pitch() -> float:
	return _pitch


## Receives an item from the world (Collectible). Returns how many units were accepted.
func receive_item(item: ItemDef, amount: int) -> int:
	var accepted: int = amount - inventory.add(item, amount)
	if accepted > 0:
		item_received.emit(item, accepted)
	return accepted


func can_receive(item: ItemDef, amount: int = 1) -> bool:
	return inventory.can_add(item, amount)


func carried_count(item_id: StringName) -> int:
	return inventory.count(item_id)


## Uses the item in an inventory slot (food, medicine). The item is removed only when the effect applies.
func use_inventory_slot(slot: int) -> InteractResult:
	var item: ItemDef = inventory.get_item(slot)
	if item == null:
		return InteractResult.fail(tr("Espaço vazio"))
	if not item.is_consumable():
		return InteractResult.fail(tr("%s não pode ser usado") % item.display_name)
	if not vitals.can_consume(item):
		return InteractResult.fail(tr("Não precisa agora"))
	inventory.remove_from_slot(slot, 1)
	vitals.consume(item)
	return InteractResult.ok(tr("Usou: %s") % item.display_name)


## Teleports the player (also clears velocity) and sets the yaw.
func teleport(target: Vector3, yaw: float = 0.0) -> void:
	global_position = target
	rotation = Vector3(0.0, yaw, 0.0)
	velocity = Vector3.ZERO
	_pitch = 0.0
	head.rotation.x = 0.0


func _physics_process(delta: float) -> void:
	var move_input := Vector2.ZERO
	var jump_pressed := false
	var wants_sprint := false
	if input_enabled:
		move_input = Input.get_vector(&"move_left", &"move_right", &"move_forward", &"move_back")
		jump_pressed = Input.is_action_just_pressed(&"jump")
		wants_sprint = Input.is_action_pressed(&"sprint") and vitals.can_sprint()
		var stick := Input.get_vector(&"look_left", &"look_right", &"look_up", &"look_down")
		if stick != Vector2.ZERO:
			look(stick * Settings.gamepad_sensitivity * delta)

	is_sprinting = wants_sprint and move_input.y < -0.1
	vitals.tick_stamina(delta, is_sprinting)
	var top_speed: float = config.sprint_speed if is_sprinting else config.walk_speed
	var wish: Vector3 = global_transform.basis * Vector3(move_input.x, 0.0, move_input.y) * top_speed

	var on_floor: bool = is_on_floor()
	var accel: float = config.acceleration if move_input != Vector2.ZERO else config.deceleration
	if not on_floor:
		accel *= config.air_control
	var horizontal := Vector3(velocity.x, 0.0, velocity.z).move_toward(wish, accel * delta)
	velocity.x = horizontal.x
	velocity.z = horizontal.z

	_coyote = COYOTE_TIME if on_floor else maxf(_coyote - delta, 0.0)
	_buffer = JUMP_BUFFER if jump_pressed else maxf(_buffer - delta, 0.0)
	if on_floor:
		velocity.y = maxf(velocity.y, 0.0)
	else:
		velocity.y -= _gravity * delta
	if _buffer > 0.0 and _coyote > 0.0 and vitals.try_spend_stamina(vitals.config.jump_cost):
		velocity.y = config.jump_velocity
		_buffer = 0.0
		_coyote = 0.0
		on_floor = false
		Sfx.play("jump", -6.0)

	if on_floor:
		_try_step_up(delta)
	var fall_speed: float = -velocity.y
	move_and_slide()
	_after_move(delta, fall_speed, move_input)

	if global_position.y < config.fall_limit_y:
		fell_out_of_world.emit()


## CharacterBody3D has no stair support, so when the horizontal motion this tick is blocked by a low
## vertical face (riser <= config.step_height) the body is lifted onto the tread: up, forward, down.
func _try_step_up(delta: float) -> void:
	var motion := Vector3(velocity.x, 0.0, velocity.z) * delta
	if motion.length_squared() < 1.0e-8:
		return
	var hit := KinematicCollision3D.new()
	if not test_move(global_transform, motion, hit):
		return
	if hit.get_normal().y > 0.75:
		return  # walkable slope: floor handling already deals with it
	var rise := Vector3.UP * config.step_height
	if test_move(global_transform, rise):
		return  # ceiling
	var raised := global_transform.translated(rise)
	# The capsule must travel past the tread edge to rest on flat ground instead of the edge corner,
	# so the forward probe is longer than this tick's motion (a one-off advance of a few centimetres).
	var forward: Vector3 = motion.normalized() * maxf(motion.length(), STEP_PROBE)
	if test_move(raised, forward):
		return  # still blocked: a wall, not a step
	var landing := KinematicCollision3D.new()
	if not test_move(raised.translated(forward), -rise, landing):
		return  # no tread under the raised position
	if landing.get_normal().y < cos(floor_max_angle):
		return
	global_position += forward + rise + landing.get_travel()


## Footsteps by distance walked, landing impact, head bob and the sprint field-of-view kick.
func _after_move(delta: float, fall_speed: float, move_input: Vector2) -> void:
	var floor_now: bool = is_on_floor()
	if floor_now and not _was_on_floor and fall_speed > 3.0:
		landed.emit(fall_speed)
		Sfx.play("land", clampf(-12.0 + fall_speed, -10.0, 0.0))
	_was_on_floor = floor_now
	var speed: float = Vector2(velocity.x, velocity.z).length()
	if floor_now and speed > 0.5 and move_input != Vector2.ZERO:
		_stride += speed * delta
		if _stride >= STEP_STRIDE:
			_stride = 0.0
			var surface: StringName = _surface()
			footstep.emit(surface)
			Sfx.play("step_" + String(surface), -8.0 if not is_sprinting else -4.0, 3)
		_bob_phase += speed * delta * 2.6
	else:
		_stride = minf(_stride, STEP_STRIDE * 0.5)
		_bob_phase = lerpf(_bob_phase, roundf(_bob_phase / PI) * PI, minf(delta * 8.0, 1.0))
	var bob: float = 0.0
	if Settings.head_bob and floor_now:
		bob = sin(_bob_phase) * 0.035 * clampf(speed / config.walk_speed, 0.0, 1.5)
	camera.position.y = lerpf(camera.position.y, bob, minf(delta * 14.0, 1.0))
	var target_kick: float = 4.0 if is_sprinting and speed > 1.0 else 0.0
	_kick = lerpf(_kick, target_kick, minf(delta * 6.0, 1.0))
	camera.fov = Settings.fov + _kick


## Surface under the feet: placed wooden structures and raised floors sound like wood, the road like dirt.
func _surface() -> StringName:
	var q := PhysicsRayQueryParameters3D.create(global_position + Vector3.UP * 0.2, global_position + Vector3.DOWN * 0.6, 1 | 16)
	q.exclude = [get_rid()]
	var hit: Dictionary = get_world_3d().direct_space_state.intersect_ray(q)
	if hit.is_empty():
		return &"grass"
	var col: Object = hit["collider"]
	if col is PlacedStructure or global_position.y > 0.12:
		return &"wood"
	return &"dirt" if absf(global_position.x) < 2.2 and global_position.z > 0.0 else &"grass"


func _on_settings_changed(_key: StringName) -> void:
	_apply_settings()


func _apply_settings() -> void:
	camera.fov = Settings.fov
