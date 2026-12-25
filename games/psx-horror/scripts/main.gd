extends Node3D
## Sala Vermelha — playable PSX-horror test scene.
## Goal: find 3 fuses, unlock the exit door and leave. The visitor only moves when you are not looking.

const ROOM_W := 18.0
const ROOM_D := 14.0
const ROOM_H := 3.2
const TREE_POS := Vector3(-3.0, 0.0, 0.5)
const DOOR_X := -6.0
const FUSES_TOTAL := 3
const SNAP_BASE_STAMP := 23 * 3600 + 11 * 60 + 25

enum State { PLAYING, DEAD, WON }

var state: State = State.PLAYING
var player: Player
var stalker: Stalker
var hud: Hud
var audio: HorrorAudio
var post_mat: ShaderMaterial
var fuses: Array[Node3D] = []
var fuses_got := 0
var door_block: StaticBody3D
var door_light: OmniLight3D
var ceiling_mat: ShaderMaterial
var elapsed := 0.0
var _tree_mm: MultiMesh
var _tree_cols: Array[Color] = []
var _tree_ph: PackedFloat32Array = PackedFloat32Array()
var _unlocked := false
var _glitch := 0.0
var _test_frame := -1
var _test_mode := ""


func _ready() -> void:
	var args := OS.get_cmdline_user_args()
	for a in args:
		if a.begins_with("--autotest"):
			_test_mode = a.get_slice("=", 1) if "=" in a else "shots"
	_setup_environment()
	_build_room()
	_build_props()
	_build_tree()
	_build_lamp()
	_build_fuses()
	_build_exit()
	_spawn_player()
	_spawn_stalker()
	_build_overlay()
	if _test_mode != "":
		_test_frame = 0


# ---------------------------------------------------------------- build helpers

func box(pos: Vector3, size: Vector3, m: Material, solid := true) -> StaticBody3D:
	var body := StaticBody3D.new()
	body.position = pos
	var mi := MeshInstance3D.new()
	var bm := BoxMesh.new()
	bm.size = size
	bm.subdivide_width = int(size.x / 3.0)
	bm.subdivide_height = int(size.y / 3.0)
	bm.subdivide_depth = int(size.z / 3.0)
	mi.mesh = bm
	mi.material_override = m
	body.add_child(mi)
	if solid:
		var cs := CollisionShape3D.new()
		var bs := BoxShape3D.new()
		bs.size = size
		cs.shape = bs
		body.add_child(cs)
	add_child(body)
	return body


func mesh_at(mesh: Mesh, m: Material, pos: Vector3, parent: Node = self) -> MeshInstance3D:
	var mi := MeshInstance3D.new()
	mi.mesh = mesh
	mi.material_override = m
	mi.position = pos
	parent.add_child(mi)
	return mi


func omni(pos: Vector3, col: Color, energy: float, rng: float) -> OmniLight3D:
	var l := OmniLight3D.new()
	l.position = pos
	l.light_color = col
	l.light_energy = energy
	l.omni_range = rng
	l.omni_attenuation = 1.4
	add_child(l)
	return l


# ---------------------------------------------------------------- scene

func _setup_environment() -> void:
	var env := Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color(0.03, 0.0, 0.0)
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = Color(0.6, 0.1, 0.08)
	env.ambient_light_energy = 0.4
	env.tonemap_mode = Environment.TONE_MAPPER_FILMIC
	env.fog_enabled = true
	env.fog_light_color = Color(0.28, 0.04, 0.04)
	env.fog_density = 0.05
	env.glow_enabled = true
	env.glow_intensity = 0.9
	env.glow_bloom = 0.08
	env.glow_hdr_threshold = 0.75
	var we := WorldEnvironment.new()
	we.environment = env
	add_child(we)


func _build_room() -> void:
	var carpet := PsxTex.mat("carpet", Color(1.0, 0.8, 0.75), 0.5, 0.35)
	var wall := PsxTex.mat("wall", Color(1.0, 0.85, 0.8), 0.4, 0.35)
	var ceil_m := PsxTex.mat("ceiling", Color(0.9, 0.8, 0.8), 0.5, 0.35)
	box(Vector3(0, -0.2, 0), Vector3(ROOM_W + 0.8, 0.4, ROOM_D + 0.8), carpet)
	box(Vector3(0, ROOM_H + 0.2, 0), Vector3(ROOM_W + 0.8, 0.4, ROOM_D + 0.8), ceil_m)
	box(Vector3(0, ROOM_H / 2, -ROOM_D / 2 - 0.2), Vector3(ROOM_W + 0.8, ROOM_H, 0.4), wall)
	box(Vector3(0, ROOM_H / 2, ROOM_D / 2 + 0.2), Vector3(ROOM_W + 0.8, ROOM_H, 0.4), wall)
	box(Vector3(-ROOM_W / 2 - 0.2, ROOM_H / 2, 0), Vector3(0.4, ROOM_H, ROOM_D), wall)
	box(Vector3(ROOM_W / 2 + 0.2, ROOM_H / 2, 0), Vector3(0.4, ROOM_H, ROOM_D), wall)


func _build_props() -> void:
	var concrete := PsxTex.mat("wall", Color(0.8, 0.65, 0.6), 0.4, 0.35)
	for p in [Vector2(5.0, -1.5), Vector2(-6.0, 3.0), Vector2(1.0, -4.5), Vector2(-1.5, 4.5)]:
		box(Vector3(p.x, ROOM_H / 2, p.y), Vector3(0.8, ROOM_H, 0.8), concrete)
	box(Vector3(3.0, ROOM_H / 2, 1.8), Vector3(0.3, ROOM_H, 4.0), concrete)
	box(Vector3(-5.5, ROOM_H / 2, -1.2), Vector3(4.0, ROOM_H, 0.3), concrete)

	var wood := PsxTex.mat("wood", Color(1, 0.85, 0.8), 0.7, 0.8)
	box(Vector3(6.5, 0.4, -5.0), Vector3(1.8, 0.8, 0.9), wood)
	box(Vector3(7.8, 0.3, 2.2), Vector3(0.9, 0.6, 1.8), wood)
	for g in [[Vector3(-2.0, 0.2, 1.6), Color(0.9, 0.2, 0.2)], [Vector3(-4.1, 0.15, 1.9), Color(0.2, 0.7, 0.3)], [Vector3(-3.4, 0.25, -0.9), Color(0.9, 0.8, 0.3)]]:
		var s := 0.3 + (0.2 if g[1] == Color(0.9, 0.8, 0.3) else 0.0)
		box(g[0], Vector3(s * 1.4, s * 1.2, s * 1.4), PsxTex.mat("present", g[1], 2.0, 0.8, 1.0), false)

	# flickering ceiling panel + its light
	ceiling_mat = PsxTex.mat("plain", Color(1, 0.55, 0.5), 1.0, 0.0, 0.0, Color(1, 0.35, 0.3), 1.4)
	box(Vector3(0.5, ROOM_H - 0.04, 0), Vector3(1.4, 0.08, 0.6), ceiling_mat, false)
	omni(Vector3(0.5, ROOM_H - 0.4, 0), Color(1, 0.3, 0.25), 0.9, 12.0)


func _build_tree() -> void:
	var needles := PsxTex.mat("needles", Color(0.9, 1.0, 0.9), 1.0, 0.8, 1.0)
	var trunk := CylinderMesh.new()
	trunk.top_radius = 0.12
	trunk.bottom_radius = 0.14
	trunk.height = 0.6
	trunk.radial_segments = 6
	mesh_at(trunk, PsxTex.mat("wood", Color.WHITE, 1.0, 0.8, 1.0), TREE_POS + Vector3(0, 0.3, 0))
	var layers := 4
	var rng := RandomNumberGenerator.new()
	rng.seed = 7
	_tree_mm = MultiMesh.new()
	_tree_mm.transform_format = MultiMesh.TRANSFORM_3D
	_tree_mm.use_colors = true
	var bulb := BoxMesh.new()
	bulb.size = Vector3(0.07, 0.07, 0.07)
	_tree_mm.mesh = bulb
	_tree_mm.instance_count = 150
	var palette := [Color(1, 0.15, 0.1), Color(0.2, 1, 0.3), Color(1, 0.85, 0.3), Color(0.3, 0.5, 1), Color(1, 0.95, 0.85)]
	for l in layers:
		var cone := CylinderMesh.new()
		cone.top_radius = 0.04
		cone.bottom_radius = 1.25 - 0.24 * l
		cone.height = 0.85
		cone.radial_segments = 8
		cone.rings = 1
		var yc := 0.55 + l * 0.5 + 0.42
		mesh_at(cone, needles, TREE_POS + Vector3(0, yc, 0))
	for i in _tree_mm.instance_count:
		var l := rng.randi() % layers
		var yc := 0.55 + l * 0.5 + 0.42
		var f := rng.randf_range(0.1, 0.95)
		var r := (1.25 - 0.24 * l) * (1.0 - f) * 1.03
		var a := rng.randf() * TAU
		var pos := TREE_POS + Vector3(cos(a) * r, yc - 0.425 + f * 0.85, sin(a) * r)
		_tree_mm.set_instance_transform(i, Transform3D(Basis.IDENTITY, pos))
		var col: Color = palette[rng.randi() % palette.size()]
		_tree_cols.append(col)
		_tree_ph.append(rng.randf() * TAU)
		_tree_mm.set_instance_color(i, col)
	var lights_mat := StandardMaterial3D.new()
	lights_mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	lights_mat.vertex_color_use_as_albedo = true
	var mmi := MultiMeshInstance3D.new()
	mmi.multimesh = _tree_mm
	mmi.material_override = lights_mat
	add_child(mmi)
	var star := SphereMesh.new()
	star.radius = 0.1
	star.height = 0.2
	star.radial_segments = 6
	star.rings = 3
	mesh_at(star, PsxTex.mat("plain", Color(1, 0.9, 0.4), 1.0, 0.0, 1.0, Color(1, 0.85, 0.3), 2.0), TREE_POS + Vector3(0, 2.86, 0))
	var skirt := CylinderMesh.new()
	skirt.top_radius = 0.9
	skirt.bottom_radius = 1.2
	skirt.height = 0.12
	skirt.radial_segments = 10
	mesh_at(skirt, PsxTex.mat("carpet", Color(1.6, 0.4, 0.4), 1.0, 0.6, 1.0), TREE_POS + Vector3(0, 0.06, 0))
	var body := StaticBody3D.new()
	body.position = TREE_POS + Vector3(0, 1.2, 0)
	var cs := CollisionShape3D.new()
	var cyl := CylinderShape3D.new()
	cyl.radius = 0.95
	cyl.height = 2.4
	cs.shape = cyl
	body.add_child(cs)
	add_child(body)
	omni(TREE_POS + Vector3(0, 1.8, 0), Color(1.0, 0.55, 0.35), 1.7, 8.0)


func _build_lamp() -> void:
	var pos := Vector3(8.0, 0.0, -3.2)
	var pole := CylinderMesh.new()
	pole.top_radius = 0.03
	pole.bottom_radius = 0.03
	pole.height = 1.6
	pole.radial_segments = 5
	var dark := PsxTex.mat("hair", Color(2.0, 2.0, 2.0), 1.0, 0.5, 1.0)
	mesh_at(pole, dark, pos + Vector3(0, 0.8, 0))
	var base := CylinderMesh.new()
	base.top_radius = 0.18
	base.bottom_radius = 0.22
	base.height = 0.06
	base.radial_segments = 8
	mesh_at(base, dark, pos + Vector3(0, 0.03, 0))
	var shade := CylinderMesh.new()
	shade.top_radius = 0.17
	shade.bottom_radius = 0.34
	shade.height = 0.42
	shade.radial_segments = 8
	shade.rings = 1
	mesh_at(shade, PsxTex.mat("plain", Color(1, 0.8, 0.6), 1.0, 0.0, 1.0, Color(1, 0.7, 0.45), 1.6), pos + Vector3(0, 1.75, 0))
	omni(pos + Vector3(0, 1.6, 0), Color(1.0, 0.72, 0.45), 1.5, 7.0)
	var body := StaticBody3D.new()
	body.position = pos + Vector3(0, 0.8, 0)
	var cs := CollisionShape3D.new()
	var cyl := CylinderShape3D.new()
	cyl.radius = 0.25
	cyl.height = 1.6
	cs.shape = cyl
	body.add_child(cs)
	add_child(body)


func _build_fuses() -> void:
	var spots := [Vector3(-7.6, 1.1, 5.8), Vector3(6.5, 1.05, -5.0), Vector3(-2.0, 1.1, 6.3)]
	var fm := PsxTex.mat("plain", Color(1.0, 0.9, 0.3), 1.0, 0.3, 1.0, Color(1.0, 0.85, 0.25), 2.2)
	for p in spots:
		var n := Node3D.new()
		n.position = p
		var bm := BoxMesh.new()
		bm.size = Vector3(0.14, 0.14, 0.42)
		mesh_at(bm, fm, Vector3.ZERO, n)
		var l := OmniLight3D.new()
		l.light_color = Color(1.0, 0.85, 0.3)
		l.light_energy = 0.9
		l.omni_range = 3.2
		n.add_child(l)
		add_child(n)
		fuses.append(n)


func _build_exit() -> void:
	var dm := PsxTex.mat("door", Color(1.0, 0.7, 0.65), 0.9, 0.5, 1.0)
	door_block = box(Vector3(DOOR_X, 1.1, -ROOM_D / 2 + 0.1), Vector3(1.4, 2.2, 0.2), dm)
	door_light = omni(Vector3(DOOR_X, 1.8, -ROOM_D / 2 + 1.2), Color(0.55, 1.0, 0.75), 0.0, 5.0)


func _spawn_player() -> void:
	player = Player.new()
	add_child(player)
	player.global_position = Vector3(7.5, 0.05, 5.5)
	player.set_look(1.04, -0.05)
	player.flashlight_changed.connect(func(_on: bool) -> void: audio.blip())


func _spawn_stalker() -> void:
	stalker = Stalker.new()
	stalker.target = player
	add_child(stalker)
	stalker.global_position = Vector3(-7.0, 0.0, -4.5)
	stalker.caught.connect(_on_caught)


func _build_overlay() -> void:
	var cl := CanvasLayer.new()
	cl.layer = 10
	var rect := ColorRect.new()
	rect.set_anchors_preset(Control.PRESET_FULL_RECT)
	rect.mouse_filter = Control.MOUSE_FILTER_IGNORE
	post_mat = ShaderMaterial.new()
	post_mat.shader = load("res://shaders/post.gdshader")
	rect.material = post_mat
	cl.add_child(rect)
	add_child(cl)
	hud = Hud.new()
	add_child(hud)
	hud.flashlight_pressed.connect(player.toggle_flashlight)
	hud.restart_pressed.connect(_restart)
	audio = HorrorAudio.new()
	add_child(audio)
	hud.set_hint("WASD mover • mouse olhar • F lanterna" if not DisplayServer.is_touchscreen_available() else "Esquerda: andar • Direita: olhar • Botão: lanterna")


# ---------------------------------------------------------------- game loop

func _process(delta: float) -> void:
	elapsed += delta
	_animate_props(delta)
	player.look_delta += hud.look_delta
	hud.look_delta = Vector2.ZERO
	player.move_in = hud.move_vec

	if state == State.PLAYING:
		var d := player.global_position.distance_to(stalker.global_position)
		var fear := clampf(1.0 - (d - 2.0) / 12.0, 0.0, 1.0)
		post_mat.set_shader_parameter("fear", fear)
		audio.fear = fear
		for f in fuses.duplicate():
			if player.global_position.distance_to(f.global_position - Vector3(0, 1.0, 0)) < 1.2:
				_collect(f)
		if _unlocked and Vector2(player.global_position.x - DOOR_X, player.global_position.z + ROOM_D / 2).length() < 1.5:
			_win()
		hud.set_objective("Fusíveis %d/%d" % [fuses_got, FUSES_TOTAL] if not _unlocked else "A saída está aberta!")
		hud.set_battery(player.battery, player.flash_on)
		if hud.overlay_active == false and elapsed > 8.0:
			hud.set_hint("")
	var s := SNAP_BASE_STAMP + int(elapsed)
	hud.set_stamp("REC %02d:%02d:%02d  18.12.1989" % [(s / 3600) % 24, (s / 60) % 60, s % 60])
	_glitch = maxf(0.0, _glitch - delta * 1.2)
	post_mat.set_shader_parameter("glitch", _glitch)
	if _test_frame >= 0:
		_run_test()


func _animate_props(delta: float) -> void:
	for i in range(0, _tree_mm.instance_count):
		if (i + Engine.get_process_frames()) % 3 != 0:
			continue
		var f := 0.45 + 0.55 * (0.5 + 0.5 * sin(elapsed * (1.2 + float(i % 5) * 0.4) + _tree_ph[i]))
		var c := _tree_cols[i]
		_tree_mm.set_instance_color(i, Color(c.r * f, c.g * f, c.b * f, 1.0))
	var flick := 1.0
	if fmod(elapsed, 7.3) > 6.9 or fmod(elapsed, 3.1) > 3.02:
		flick = randf_range(0.1, 0.6)
	ceiling_mat.set_shader_parameter("emission_energy", 1.4 * flick)
	for f in fuses:
		f.rotation.y += delta * 1.6
		f.position.y += sin(elapsed * 2.5 + f.position.x) * delta * 0.15


func _collect(f: Node3D) -> void:
	fuses.erase(f)
	f.queue_free()
	fuses_got += 1
	audio.blip()
	_glitch = 0.3
	if fuses_got >= FUSES_TOTAL:
		_unlock_door()


func _unlock_door() -> void:
	_unlocked = true
	door_block.queue_free()
	door_light.light_energy = 1.6
	var q := QuadMesh.new()
	q.size = Vector2(1.4, 2.2)
	var m := StandardMaterial3D.new()
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.albedo_color = Color(0.7, 1.0, 0.8)
	var mi := mesh_at(q, m, Vector3(DOOR_X, 1.1, -ROOM_D / 2 + 0.02))
	mi.name = "ExitGlow"
	hud.set_hint("A porta destrancou. Corra!")
	stalker.speed = 2.6


func _on_caught() -> void:
	if state != State.PLAYING:
		return
	state = State.DEAD
	player.enabled = false
	stalker.active = false
	_glitch = 1.0
	audio.scare()
	audio.fear = 1.0
	var head := stalker.global_position + Vector3(0, 1.75, 0)
	var to := head - player.cam.global_position
	player.set_look(atan2(-to.x, -to.z), asin(clampf(to.y / to.length(), -1.0, 1.0)))
	var tw := create_tween()
	tw.tween_property(player.cam, "fov", 36.0, 0.25)
	tw.tween_interval(1.1)
	tw.tween_callback(func() -> void:
		hud.show_overlay("VOCÊ FOI ENCONTRADO", "Toque ou pressione R para tentar de novo", Color(1, 0.25, 0.2)))


func _win() -> void:
	state = State.WON
	player.enabled = false
	stalker.active = false
	post_mat.set_shader_parameter("fear", 0.0)
	audio.fear = 0.0
	hud.show_overlay("VOCÊ ESCAPOU", "Tempo: %d s • Toque ou pressione R para jogar de novo" % int(elapsed), Color(0.5, 1.0, 0.7))


func _restart() -> void:
	get_tree().reload_current_scene()


func _unhandled_input(event: InputEvent) -> void:
	if state == State.PLAYING:
		return
	if event is InputEventKey and (event as InputEventKey).pressed and (event as InputEventKey).keycode == KEY_R:
		_restart()
	elif event is InputEventMouseButton and (event as InputEventMouseButton).pressed and hud.overlay_active:
		_restart()


# ---------------------------------------------------------------- automated checks (CLI: -- --autotest[=logic|shots])

func _run_test() -> void:
	_test_frame += 1
	var f := _test_frame
	if _test_mode == "logic":
		if f == 5:
			for fz in fuses.duplicate():
				player.global_position = fz.global_position - Vector3(0, 1.0, 0)
				_collect(fz)
			print("TEST fuses=%d unlocked=%s" % [fuses_got, _unlocked])
		elif f == 8:
			stalker.global_position = Vector3(7.0, 0.0, 5.5)
			player.global_position = Vector3(7.5, 0.05, 5.5) if false else player.global_position
		elif f == 20:
			player.global_position = Vector3(DOOR_X, 0.05, -ROOM_D / 2 + 1.0)
		elif f == 24:
			print("TEST state=%s (WON=%d)" % [state, State.WON])
			get_tree().quit(0 if state == State.WON else 1)
		return
	# shots mode: scripted camera tour for Movie Maker frames
	match f:
		1:
			player.global_position = Vector3(7.5, 0.05, 5.5)
			player.set_look(1.04, -0.05)
		30:
			player.global_position = Vector3(0.6, 0.05, 4.2)
			player.set_look(0.45, 0.0)
		60:
			player.global_position = Vector3(-6.0, 0.05, 0.6)
			player.set_look(1.2, 0.1)
		90:
			player.global_position = Vector3(-0.5, 0.05, 2.0)
			player.set_look(PI * 0.5 + 0.2, 0.0)
			stalker.global_position = Vector3(-4.5, 0.0, 2.6)
		120:
			player.set_look(-PI * 0.5 - 0.4, 0.0)
		160:
			stalker.global_position = player.global_position + Vector3(-1.5, 0, 0.3)
		200:
			print("TEST state=%s fuses=%d" % [state, fuses_got])
