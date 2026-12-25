class_name BuildController
extends Node
## Player-side build mode: pick a tool (parts, cable, remove), aim with the camera, confirm.
## Rules live in BuildManager; this only aims, previews and forwards.

signal mode_changed(active: bool)
signal tool_changed
signal message(text: String)

const REACH: float = 6.0
const SNAP: float = 0.5
const KIND_PART: StringName = &"part"
const KIND_CABLE: StringName = &"cable"
const KIND_REMOVE: StringName = &"remove"
const KIND_REPAIR: StringName = &"repair"

var active: bool = false
var tool_index: int = 0
var yaw_steps: int = 0

var _player: Player
var _manager: BuildManager
var _tools: Array[Dictionary] = []
var _ghost: MeshInstance3D
var _ghost_mat: StandardMaterial3D
var _cable_first: PowerDevice
var _reason: String = ""


func _ready() -> void:
	_player = get_parent() as Player


func _unhandled_input(event: InputEvent) -> void:
	if not _player.input_enabled:
		return
	if event.is_action_pressed(&"build_mode"):
		set_active(not active)
	elif active:
		if event.is_action_pressed(&"build_next"):
			select_tool(tool_index + 1)
		elif event.is_action_pressed(&"build_prev"):
			select_tool(tool_index - 1)
		elif event.is_action_pressed(&"build_rotate"):
			yaw_steps = (yaw_steps + 1) % 4
		elif event.is_action_pressed(&"build_confirm"):
			confirm()
		elif event.is_action_pressed(&"build_cancel"):
			if _cable_first != null:
				_cable_first = null
				message.emit(tr("Ligação cancelada"))
			else:
				set_active(false)


func set_active(value: bool) -> void:
	if value == active:
		return
	if value:
		_manager = get_tree().get_first_node_in_group(&"build_manager") as BuildManager
		if _manager == null:
			message.emit(tr("Não é possível construir aqui"))
			return
		_tools.clear()
		for p in _manager.catalog.parts:
			_tools.append({"kind": KIND_PART, "part": p})
		_tools.append({"kind": KIND_CABLE})
		_tools.append({"kind": KIND_REPAIR})
		_tools.append({"kind": KIND_REMOVE})
		tool_index = clampi(tool_index, 0, _tools.size() - 1)
	active = value
	_cable_first = null
	if not active:
		_clear_ghost()
	set_physics_process(active)
	mode_changed.emit(active)
	tool_changed.emit()


func select_tool(index: int) -> void:
	if _tools.is_empty():
		return
	tool_index = posmod(index, _tools.size())
	_cable_first = null
	tool_changed.emit()


## Selects a part tool by part id, or a non-part tool by kind ("cable", "repair", "remove"). Returns false if absent.
func select_named(id: StringName) -> bool:
	for i in _tools.size():
		var t: Dictionary = _tools[i]
		if (t["kind"] == KIND_PART and (t["part"] as BuildPartDef).id == id) or (t["kind"] != KIND_PART and t["kind"] == id):
			select_tool(i)
			return true
	return false


func tool_kind() -> StringName:
	return _tools[tool_index]["kind"] if not _tools.is_empty() else &""


func current_part() -> BuildPartDef:
	return _tools[tool_index].get("part") as BuildPartDef if tool_kind() == KIND_PART else null


func tool_name() -> String:
	match tool_kind():
		KIND_PART:
			return current_part().display_name
		KIND_CABLE:
			return tr("Cabo")
		KIND_REPAIR:
			return tr("Reparar")
		KIND_REMOVE:
			return tr("Remover")
	return ""


## One line for the HUD: tool, cost and why it cannot be used right now.
func status_text() -> String:
	if not active:
		return ""
	var line: String = "[%s]" % tool_name()
	match tool_kind():
		KIND_PART:
			line += "  %s" % current_part().cost_text()
			line += "  -  %s" % (tr(_reason) if not _reason.is_empty() else tr("pronto"))
		KIND_CABLE:
			line += "  %s x%d  -  %s" % [_manager.cable_item.display_name, _manager.cable_item_count, tr("escolha o 2º ponto") if _cable_first != null else tr("escolha o 1º ponto")]
		KIND_REPAIR:
			var target: PlacedStructure = _aimed_structure()
			line += "  -  " + (tr("%s: %d%%") % [target.part.display_name, int(target.health_ratio() * 100.0)] if target != null else tr("mire numa construção"))
		KIND_REMOVE:
			line += "  -  " + tr("mire numa construção")
	return line


## Tests and UI: the transform the current aim would place at (null transform flag when nothing aimed).
func aim_transform() -> Variant:
	var hit: Dictionary = _ray()
	if hit.is_empty() or (hit["normal"] as Vector3).y < 0.9:
		return null
	var pos: Vector3 = hit["position"]
	pos.x = snappedf(pos.x, SNAP)
	pos.z = snappedf(pos.z, SNAP)
	var raw := Transform3D(Basis(Vector3.UP, yaw_steps * PI * 0.5), pos)
	var part: BuildPartDef = current_part()
	return BuildSnap.snap(part, raw, _manager.neighbours_near(pos)) if part != null and _manager != null else raw


func confirm() -> InteractResult:
	if not active or _manager == null:
		return null
	var res: InteractResult = null
	match tool_kind():
		KIND_PART:
			var xf: Variant = aim_transform()
			res = InteractResult.fail(tr("Mire numa superfície plana")) if xf == null else _manager.place(current_part(), xf, _player)
		KIND_CABLE:
			var dev: PowerDevice = _aimed_structure() as PowerDevice
			if dev == null:
				res = InteractResult.fail(tr("Mire num ponto de energia"))
			elif _cable_first == null:
				_cable_first = dev
				res = InteractResult.ok(tr("Primeiro ponto escolhido"))
			else:
				res = _manager.toggle_cable(_cable_first, dev, _player)
				_cable_first = null
		KIND_REPAIR:
			res = _manager.repair(_aimed_structure(), _player)
		KIND_REMOVE:
			res = _manager.remove(_aimed_structure(), _player)
	message.emit(res.message)
	return res


func _physics_process(_delta: float) -> void:
	if not active or tool_kind() != KIND_PART:
		_clear_ghost()
		_reason = ""
		return
	var part: BuildPartDef = current_part()
	var xf: Variant = aim_transform()
	if xf == null:
		_reason = "Mire numa superfície plana"
		_clear_ghost()
		return
	_reason = _manager.validate_placement(part, xf, _player)
	_show_ghost(part, xf, _reason.is_empty())


func _ray() -> Dictionary:
	var cam: Camera3D = _player.camera
	var from: Vector3 = cam.global_position
	var q := PhysicsRayQueryParameters3D.create(from, from - cam.global_basis.z * REACH, BuildValidator.WORLD_LAYER | BuildValidator.BUILDABLE_LAYER)
	q.exclude = [_player.get_rid()]
	return _player.get_world_3d().direct_space_state.intersect_ray(q)


func _aimed_structure() -> PlacedStructure:
	var hit: Dictionary = _ray()
	if hit.is_empty():
		return null
	var n: Node = hit["collider"] as Node
	while n != null:
		if n is PlacedStructure:
			return n as PlacedStructure
		n = n.get_parent()
	return null


func _show_ghost(part: BuildPartDef, xf: Transform3D, valid: bool) -> void:
	if _ghost == null:
		_ghost = MeshInstance3D.new()
		_ghost.mesh = BoxMesh.new()
		_ghost_mat = StandardMaterial3D.new()
		_ghost_mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		_ghost_mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
		_ghost.material_override = _ghost_mat
		_manager.add_child(_ghost)
	(_ghost.mesh as BoxMesh).size = part.size
	_ghost.global_transform = Transform3D(xf.basis, xf.origin + Vector3(0.0, part.size.y * 0.5, 0.0))
	_ghost_mat.albedo_color = Color(0.3, 1.0, 0.4, 0.45) if valid else Color(1.0, 0.3, 0.25, 0.45)
	_ghost.visible = true


func _clear_ghost() -> void:
	if _ghost != null:
		_ghost.visible = false
