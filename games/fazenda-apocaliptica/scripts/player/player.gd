class_name Player
extends CharacterBody3D
## First-person controller: acceleration-based movement, gravity, jump, sprint, mouse/gamepad look.
## Capsule 1.8 m tall; the camera sits on a Head pivot (yaw on the body, pitch on the head).

signal fell_out_of_world

@export var config: PlayerConfig

var input_enabled: bool = true
var is_sprinting: bool = false

var _pitch: float = 0.0
var _gravity: float = float(ProjectSettings.get_setting("physics/3d/default_gravity", 9.8))

@onready var head: Node3D = $Head
@onready var camera: Camera3D = $Head/Camera3D


func _ready() -> void:
	if config == null:
		config = PlayerConfig.new()
	head.position.y = config.eye_height
	_apply_settings()
	Settings.changed.connect(_on_settings_changed)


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


func pitch() -> float:
	return _pitch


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
		wants_sprint = Input.is_action_pressed(&"sprint")
		var stick := Input.get_vector(&"look_left", &"look_right", &"look_up", &"look_down")
		if stick != Vector2.ZERO:
			look(stick * Settings.gamepad_sensitivity * delta)

	is_sprinting = wants_sprint and move_input.y < -0.1
	var top_speed: float = config.sprint_speed if is_sprinting else config.walk_speed
	var wish: Vector3 = global_transform.basis * Vector3(move_input.x, 0.0, move_input.y) * top_speed

	var on_floor: bool = is_on_floor()
	var accel: float = config.acceleration if move_input != Vector2.ZERO else config.deceleration
	if not on_floor:
		accel *= config.air_control
	var horizontal := Vector3(velocity.x, 0.0, velocity.z).move_toward(wish, accel * delta)
	velocity.x = horizontal.x
	velocity.z = horizontal.z

	if on_floor:
		velocity.y = maxf(velocity.y, 0.0)
		if jump_pressed:
			velocity.y = config.jump_velocity
	else:
		velocity.y -= _gravity * delta

	move_and_slide()

	if global_position.y < config.fall_limit_y:
		fell_out_of_world.emit()


func _on_settings_changed(_key: StringName) -> void:
	_apply_settings()


func _apply_settings() -> void:
	camera.fov = Settings.fov
