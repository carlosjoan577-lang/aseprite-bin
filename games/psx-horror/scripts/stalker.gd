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


const MODEL_PATH := "res://assets/visitante.glb"  # built by tools/make_visitante.py (Blender 5.3, bpy)

var _anim: AnimationPlayer
var _clip := ""


func _build_model() -> void:
	add_child(_model)
	var packed := load(MODEL_PATH) as PackedScene
	if packed == null:
		push_error("Stalker: %s missing - run tools/make_visitante.py" % MODEL_PATH)
		return
	var inst := packed.instantiate() as Node3D
	_model.add_child(inst)
	for n in inst.find_children("*", "MeshInstance3D", true, false):
		_apply_psx(n as MeshInstance3D)
	_anim = inst.find_children("*", "AnimationPlayer", true, false)[0] as AnimationPlayer
	for clip in ["walk", "idle"]:
		if _anim.has_animation(clip):
			_anim.get_animation(clip).loop_mode = Animation.LOOP_LINEAR
	_anim.active = false  # sampled by hand in _animate (stepped, PS1 style)


func _apply_psx(mi: MeshInstance3D) -> void:
	# Blender materials only carry a base color: map each one to the PSX shader.
	for i in mi.mesh.get_surface_count():
		var src := mi.mesh.surface_get_material(i) as BaseMaterial3D
		var c := src.albedo_color if src != null else Color.WHITE
		var glow := c.r > 0.8 and c.g > 0.7
		var m := PsxTex.mat("default", c, 1.0, 0.6, 1.0,
				Color(1.0, 0.85, 0.4) if glow else Color.BLACK, 1.2 if glow else 0.0)
		mi.set_surface_override_material(i, m)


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
	if _anim == null:
		return
	var clip := "walk" if moving else "idle"
	if clip != _clip:
		_clip = clip
		_anim.current_animation = clip
	# stepped sampling (12 fps), frozen in place while the player is looking
	if not seen:
		var len_s := _anim.current_animation_length
		var rate := 1.0 if moving else 0.5
		var t := floorf(Time.get_ticks_msec() / 1000.0 * 12.0 * rate) / (12.0 * rate)
		_anim.seek(fmod(t, len_s), true)
	_model.position.y = 0.0
	_twitch = fmod(Time.get_ticks_msec() / 1000.0 * 6.0, 1.0)
