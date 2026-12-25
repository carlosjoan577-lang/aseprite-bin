class_name Player
extends CharacterBody3D
## First-person controller: WASD + mouse (desktop) or virtual joystick + drag-look (touch).

signal flashlight_changed(on: bool)

const WALK_SPEED := 3.4
const MOUSE_SENS := 0.0022
const TOUCH_SENS := 0.0050
const KEY_LOOK_SPEED := 1.9

var cam: Camera3D
var flash: SpotLight3D
var enabled := true
var yaw := 0.0
var pitch := 0.0
var move_in := Vector2.ZERO  ## written by Hud (touch joystick), y>0 = backwards
var look_delta := Vector2.ZERO  ## written by Hud (touch drag), consumed each frame
var battery := 1.0
var flash_on := true
var _bob := 0.0


func _ready() -> void:
	collision_layer = 2
	collision_mask = 1
	var cs := CollisionShape3D.new()
	var cap := CapsuleShape3D.new()
	cap.radius = 0.32
	cap.height = 1.7
	cs.shape = cap
	cs.position.y = 0.85
	add_child(cs)

	cam = Camera3D.new()
	cam.position.y = 1.6
	cam.fov = 72.0
	cam.near = 0.08
	cam.far = 40.0
	add_child(cam)
	cam.make_current()

	flash = SpotLight3D.new()
	flash.light_color = Color(1.0, 0.92, 0.75)
	flash.light_energy = 4.0
	flash.spot_range = 16.0
	flash.spot_angle = 26.0
	flash.spot_attenuation = 0.8
	cam.add_child(flash)


func set_look(new_yaw: float, new_pitch: float) -> void:
	yaw = new_yaw
	pitch = clampf(new_pitch, -1.25, 1.25)
	rotation.y = yaw
	cam.rotation.x = pitch


func toggle_flashlight() -> void:
	flash_on = not flash_on
	flashlight_changed.emit(flash_on)


func flash_active() -> bool:
	return flash.visible


func _unhandled_input(event: InputEvent) -> void:
	if not enabled:
		return
	if event is InputEventMouseMotion and Input.mouse_mode == Input.MOUSE_MODE_CAPTURED:
		var mm := event as InputEventMouseMotion
		set_look(yaw - mm.relative.x * MOUSE_SENS, pitch - mm.relative.y * MOUSE_SENS)
	elif event is InputEventMouseButton and (event as InputEventMouseButton).pressed:
		if not DisplayServer.is_touchscreen_available():
			Input.mouse_mode = Input.MOUSE_MODE_CAPTURED
	elif event is InputEventKey and (event as InputEventKey).pressed and not (event as InputEventKey).echo:
		var key := (event as InputEventKey).keycode
		if key == KEY_F:
			toggle_flashlight()
		elif key == KEY_ESCAPE:
			Input.mouse_mode = Input.MOUSE_MODE_VISIBLE


func _process(delta: float) -> void:
	if not enabled:
		flash.visible = false
		return
	var turn := float(Input.is_key_pressed(KEY_LEFT)) - float(Input.is_key_pressed(KEY_RIGHT))
	var tilt := float(Input.is_key_pressed(KEY_UP)) - float(Input.is_key_pressed(KEY_DOWN))
	if turn != 0.0 or tilt != 0.0:
		set_look(yaw + turn * KEY_LOOK_SPEED * delta, pitch + tilt * KEY_LOOK_SPEED * 0.6 * delta)
	if look_delta != Vector2.ZERO:
		set_look(yaw - look_delta.x * TOUCH_SENS, pitch - look_delta.y * TOUCH_SENS)
		look_delta = Vector2.ZERO

	if flash_on:
		battery = maxf(0.0, battery - delta / 55.0)
	else:
		battery = minf(1.0, battery + delta / 25.0)
	var lit := flash_on and battery > 0.02
	if lit and battery < 0.22 and randf() < 0.18:
		lit = false
	flash.visible = lit

	var speed_xz := Vector2(velocity.x, velocity.z).length()
	if speed_xz > 0.5 and is_on_floor():
		_bob += delta * speed_xz * 2.6
	cam.position.y = 1.6 + sin(_bob) * 0.03


func _physics_process(delta: float) -> void:
	if not enabled:
		velocity = Vector3.ZERO
		return
	var dir := Vector2(
		float(Input.is_key_pressed(KEY_D)) - float(Input.is_key_pressed(KEY_A)),
		float(Input.is_key_pressed(KEY_S)) - float(Input.is_key_pressed(KEY_W))) + move_in
	dir = dir.limit_length(1.0)
	var wish := global_transform.basis * Vector3(dir.x, 0.0, dir.y)
	velocity.x = wish.x * WALK_SPEED
	velocity.z = wish.z * WALK_SPEED
	velocity.y = 0.0 if is_on_floor() else velocity.y - 9.8 * delta
	move_and_slide()
