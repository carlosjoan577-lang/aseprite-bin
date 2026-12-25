class_name Stalker
extends CharacterBody3D
## "Weeping angel" style hunter: freezes while in the player's view, closes in when not.
## The flashlight makes it recoil. Reaching the player emits `caught`.

signal caught

var target: Player
var active := true
var speed := 2.1
var seen := false
var _stuck := 0.0
var _dodge_t := 0.0
var _dodge_side := 1.0
var _model := Node3D.new()
var _legs: Array[Node3D] = []
var _arms: Array[Node3D] = []
var _head := Node3D.new()
var _twitch := 0.0


func _ready() -> void:
	collision_layer = 4
	collision_mask = 1
	var cs := CollisionShape3D.new()
	var cap := CapsuleShape3D.new()
	cap.radius = 0.35
	cap.height = 1.8
	cs.shape = cap
	cs.position.y = 0.9
	add_child(cs)
	_build_model()


func _part(mesh: Mesh, m: Material, pos: Vector3, parent: Node3D) -> MeshInstance3D:
	var mi := MeshInstance3D.new()
	mi.mesh = mesh
	mi.material_override = m
	mi.position = pos
	parent.add_child(mi)
	return mi


func _build_model() -> void:
	add_child(_model)
	var dress := PsxTex.mat("dress", Color.WHITE, 1.6, 0.6, 1.0)
	var skin := PsxTex.mat("skin", Color(0.9, 0.95, 0.9), 1.6, 0.6, 1.0)
	var hair := PsxTex.mat("hair", Color.WHITE, 1.6, 0.6, 1.0)

	var skirt := CylinderMesh.new()
	skirt.top_radius = 0.16
	skirt.bottom_radius = 0.40
	skirt.height = 0.85
	skirt.radial_segments = 8
	skirt.rings = 1
	_part(skirt, dress, Vector3(0, 0.88, 0), _model)

	var chest := BoxMesh.new()
	chest.size = Vector3(0.36, 0.42, 0.20)
	_part(chest, dress, Vector3(0, 1.43, 0), _model)

	for sx in [-0.09, 0.09]:
		var leg := Node3D.new()
		leg.position = Vector3(sx, 0.5, 0)
		_model.add_child(leg)
		var lm := BoxMesh.new()
		lm.size = Vector3(0.09, 0.5, 0.09)
		_part(lm, skin, Vector3(0, -0.25, 0), leg)
		_legs.append(leg)

	for sx in [-0.24, 0.24]:
		var arm := Node3D.new()
		arm.position = Vector3(sx, 1.6, 0)
		_model.add_child(arm)
		var am := BoxMesh.new()
		am.size = Vector3(0.08, 0.7, 0.08)
		_part(am, skin, Vector3(0, -0.35, 0), arm)
		arm.rotation.x = -0.35
		_arms.append(arm)

	_head.position = Vector3(0, 1.78, 0)
	_model.add_child(_head)
	var hm := SphereMesh.new()
	hm.radius = 0.13
	hm.height = 0.28
	hm.radial_segments = 8
	hm.rings = 5
	_part(hm, skin, Vector3.ZERO, _head)
	var hr := BoxMesh.new()
	hr.size = Vector3(0.30, 0.62, 0.12)
	_part(hr, hair, Vector3(0, -0.14, -0.1), _head)
	var hr_top := BoxMesh.new()
	hr_top.size = Vector3(0.28, 0.08, 0.26)
	_part(hr_top, hair, Vector3(0, 0.12, -0.02), _head)
	var face := QuadMesh.new()
	face.size = Vector2(0.24, 0.24)
	var fm := PsxTex.mat("face", Color.WHITE, 1.0 / 0.24, 0.0, 1.0)
	fm.set_shader_parameter("uv_offset", Vector2(0.5, 0.5))
	_part(face, fm, Vector3(0, -0.01, 0.125), _head)


func _is_seen() -> bool:
	var cam := target.cam
	var chest := global_position + Vector3(0, 1.2, 0)
	if cam.is_position_behind(chest) or cam.global_position.distance_to(chest) > 22.0:
		return false
	var sp := cam.unproject_position(chest)
	var vp := cam.get_viewport().get_visible_rect().size
	if sp.x < -30.0 or sp.y < -50.0 or sp.x > vp.x + 30.0 or sp.y > vp.y + 50.0:
		return false
	var q := PhysicsRayQueryParameters3D.create(cam.global_position, chest, 1)
	return get_world_3d().direct_space_state.intersect_ray(q).is_empty()


func teleport_behind_view(dist: float) -> void:
	var back := target.global_transform.basis * Vector3(0, 0, 1)
	back.y = 0.0
	global_position = target.global_position + back.normalized() * dist
	global_position.y = 0.0


func _physics_process(delta: float) -> void:
	if not active or target == null:
		velocity = Vector3.ZERO
		return
	var to_p := target.global_position - global_position
	to_p.y = 0.0
	var dist := to_p.length()
	var dir := to_p.normalized() if dist > 0.01 else Vector3.ZERO
	seen = _is_seen()

	if dist < 1.05:
		active = false
		caught.emit()
		return

	var moving := false
	if seen:
		var beam := target.flash_active() and dist < 9.0
		velocity = -dir * 1.5 if beam else Vector3.ZERO
		moving = beam
		_stuck = 0.0
	else:
		var sp := speed * (1.0 + clampf((12.0 - dist) / 30.0, 0.0, 0.35))
		var go := dir
		if _dodge_t > 0.0:
			_dodge_t -= delta
			go = dir.rotated(Vector3.UP, _dodge_side * 1.15)
		velocity = go * sp
		moving = true
		if get_real_velocity().length() < sp * 0.35:
			_stuck += delta
		else:
			_stuck = maxf(0.0, _stuck - delta)
		if _stuck > 0.8 and _dodge_t <= 0.0:
			_dodge_t = 0.9
			_dodge_side = -_dodge_side
			_stuck = 0.3
		if _stuck > 4.5 and dist > 7.0:
			teleport_behind_view(clampf(dist, 8.0, 11.0))
			_stuck = 0.0
	velocity.y = 0.0
	move_and_slide()
	global_position.y = 0.0
	_model.rotation.y = lerp_angle(_model.rotation.y, atan2(to_p.x, to_p.z), minf(1.0, delta * 6.0))
	_animate(moving)


func _animate(moving: bool) -> void:
	# stepped (low-FPS) animation sampling, PS1 style
	var t := floorf(Time.get_ticks_msec() / 1000.0 * 9.0) / 9.0
	var swing := sin(t * 9.0) * 0.7 if moving else 0.0
	if _legs.size() == 2:
		_legs[0].rotation.x = swing
		_legs[1].rotation.x = -swing
	if _arms.size() == 2:
		_arms[0].rotation.x = -0.35 - swing * 0.25
		_arms[1].rotation.x = -0.35 + swing * 0.25
	_model.position.y = absf(sin(t * 9.0)) * 0.04 if moving else 0.0
	_twitch = fmod(t * 6.0, 1.0)
	var jerk := floorf(t * 6.0)
	_head.rotation.z = sin(jerk * 12.9) * (0.28 if seen else 0.10)
	_head.rotation.x = sin(jerk * 7.3) * (0.18 if seen else 0.05)
