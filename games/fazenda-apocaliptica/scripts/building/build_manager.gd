class_name BuildManager
extends Node3D
## Owns placed structures and the power grid of one world. Placement, removal and cables are validated here,
## so every caller (the player's build controller, tests, a future server) gets the same rules.

signal structures_changed
signal power_changed

const SAVE_VERSION: int = 1
const REPAIR_KIT: StringName = &"repair_kit"
const REPAIR_PLANK: StringName = &"plank"
const PLANK_REPAIR_FRACTION: float = 0.4

## Loaded lazily (not preloaded): catalog -> part scenes -> scripts that reference BuildManager would be a load cycle.
@export var catalog: BuildCatalog
@export var max_build_distance: float = 6.0
@export var cable_max_length: float = 10.0
@export var cable_item: ItemDef = preload("res://resources/items/scrap_metal.tres")
@export var cable_item_count: int = 1

var grid: PowerGrid = PowerGrid.new()
var structures: Dictionary = {}  ## object_id (StringName) -> PlacedStructure

var _next_id: int = 1
var _cables_root: Node3D
var _mat_cable: StandardMaterial3D


func _ready() -> void:
	if catalog == null:
		catalog = load("res://resources/build/catalog.tres") as BuildCatalog
	add_to_group(&"build_manager")
	_cables_root = Node3D.new()
	_cables_root.name = "Cables"
	add_child(_cables_root)
	_mat_cable = StandardMaterial3D.new()
	_mat_cable.albedo_color = Color(0.1, 0.08, 0.07)
	GameClock.ticked.connect(_on_clock)


func in_build_zone(point: Vector3) -> bool:
	var q := PhysicsPointQueryParameters3D.new()
	q.position = point + Vector3(0.0, 0.1, 0.0)
	q.collision_mask = BuildValidator.ZONE_LAYER
	q.collide_with_areas = true
	q.collide_with_bodies = false
	return not get_world_3d().direct_space_state.intersect_point(q, 1).is_empty()


func validate_placement(part: BuildPartDef, xform: Transform3D, actor: Node3D) -> String:
	return BuildValidator.validate(self, part, xform, actor)


func place(part: BuildPartDef, xform: Transform3D, actor: Node3D) -> InteractResult:
	var reason: String = validate_placement(part, xform, actor)
	if not reason.is_empty():
		return InteractResult.fail(reason)
	var inv: Inventory = actor.get("inventory") as Inventory
	for s in part.cost:
		inv.remove(s.item.id, s.count)
	var st: PlacedStructure = _spawn(part, xform, StringName("build_%04d" % _next_id))
	_next_id += 1
	refresh()
	structures_changed.emit()
	Sfx.play_at("build_place", xform.origin, 0.0)
	return InteractResult.ok(tr("Construído: %s") % part.display_name, st)


func remove(structure: PlacedStructure, actor: Node3D) -> InteractResult:
	if structure == null or not is_instance_valid(structure) or structures.get(structure.name) != structure:
		return InteractResult.fail(tr("Nada para remover"))
	var inv: Inventory = actor.get("inventory") as Inventory
	if inv == null:
		return InteractResult.fail(tr("Sem inventário"))
	var refund: Array[ItemStack] = []
	for s in structure.part.cost:
		refund.append(s)
	var cables: int = grid.degree(structure.name) if structure is PowerDevice else 0
	if cables > 0:
		var c := ItemStack.new()
		c.item = cable_item
		c.count = cable_item_count * cables
		refund.append(c)
	if not inv.can_add_all(refund):
		return InteractResult.fail(tr("Inventário cheio"))
	for s in refund:
		inv.add(s.item, s.count)
	_despawn(structure)
	refresh()
	structures_changed.emit()
	if structure.is_inside_tree():
		Sfx.play_at("build_remove", structure.global_position, -3.0)
	return InteractResult.ok(tr("Removido: %s") % structure.part.display_name)


## Toggles a cable between two devices: connects (costs material) or disconnects (refunds it).
func toggle_cable(a: PowerDevice, b: PowerDevice, actor: Node3D) -> InteractResult:
	if a == null or b == null or not is_instance_valid(a) or not is_instance_valid(b):
		return InteractResult.fail(tr("Ponto inválido"))
	var inv: Inventory = actor.get("inventory") as Inventory
	if inv == null:
		return InteractResult.fail(tr("Sem inventário"))
	if grid.is_connected_pair(a.name, b.name):
		if not inv.can_add(cable_item, cable_item_count):
			return InteractResult.fail(tr("Inventário cheio"))
		inv.add(cable_item, cable_item_count)
		grid.disconnect_nodes(a.name, b.name)
		_after_cable_change()
		if a.is_inside_tree():
			Sfx.play_at("cable", a.global_position, -6.0)
		return InteractResult.ok(tr("Cabo removido"))
	var reason: String = grid.connect_block_reason(a.name, b.name)
	if reason.is_empty() and a.socket_position().distance_to(b.socket_position()) > cable_max_length:
		reason = "Cabo curto demais (máx. %.0f m)" % cable_max_length
	if reason.is_empty() and not inv.has(cable_item.id, cable_item_count):
		reason = "Faltam materiais: %s %d/%d" % [cable_item.display_name, inv.count(cable_item.id), cable_item_count]
	if not reason.is_empty():
		return InteractResult.fail(tr(reason))
	inv.remove(cable_item.id, cable_item_count)
	grid.connect_nodes(a.name, b.name)
	_after_cable_change()
	if a.is_inside_tree():
		Sfx.play_at("cable", a.global_position, -3.0)
	return InteractResult.ok(tr("Cabo ligado"))


## Pushes device state into the grid, solves, and presents the result on every device.
func refresh() -> void:
	for id: StringName in structures:
		var st: PlacedStructure = structures[id]
		if st is PowerDevice:
			var dev := st as PowerDevice
			grid.set_active(id, dev.grid_active())
			grid.set_watts(id, dev.grid_watts())
	grid.solve()
	# Circuit breakers in an overloaded network trip (once each) and the network is solved again without them.
	for _pass in 3:
		var tripped: bool = false
		for id: StringName in structures:
			var cb := structures[id] as CircuitBreaker
			if cb != null and cb.grid_active() and bool(grid.info(id).get("overload", false)):
				cb.trip()
				grid.set_active(id, false)
				tripped = true
		if not tripped:
			break
		grid.solve()
	for id: StringName in structures:
		if structures[id] is PowerDevice:
			(structures[id] as PowerDevice).apply_power(grid.is_powered(id), grid.info(id))
	power_changed.emit()


func serialize() -> Dictionary:
	var list: Array = []
	for id: StringName in structures:
		var st: PlacedStructure = structures[id]
		list.append({"id": String(id), "part": String(st.part.id), "pos": [st.global_position.x, st.global_position.y, st.global_position.z],
			"yaw": st.rotation.y, "state": st.get_state(), "hp": st.health})
	var cables: Array = []
	for e in grid.edges():
		cables.append([String(e[0]), String(e[1])])
	return {"v": SAVE_VERSION, "next_id": _next_id, "structures": list, "cables": cables}


## True if `data` is a well-formed serialize() result that restore() would accept. Changes nothing.
func validate(data: Dictionary) -> bool:
	if int(data.get("v", -1)) != SAVE_VERSION or not data.get("structures") is Array or not data.get("cables") is Array:
		return false
	var ids: Dictionary = {}
	for e: Variant in data["structures"]:
		if not e is Dictionary or not (e as Dictionary).has_all(["id", "part", "pos", "yaw", "state"]):
			return false
		var d: Dictionary = e
		var pos: Variant = d["pos"]
		if typeof(d["id"]) != TYPE_STRING or ids.has(d["id"]) or String(d["id"]).is_empty():
			return false
		if catalog.find(StringName(String(d["part"]))) == null or not pos is Array or (pos as Array).size() != 3 or not d["state"] is Dictionary:
			return false
		for n: Variant in pos:
			if typeof(n) not in [TYPE_INT, TYPE_FLOAT] or not is_finite(float(n)):
				return false
		if typeof(d["yaw"]) not in [TYPE_INT, TYPE_FLOAT] or not is_finite(float(d["yaw"])):
			return false
		if d.has("hp") and (typeof(d["hp"]) not in [TYPE_INT, TYPE_FLOAT] or not is_finite(float(d["hp"])) or float(d["hp"]) < 0.0 or float(d["hp"]) > 10000.0):
			return false
		ids[d["id"]] = true
	var probe := PowerGrid.new()
	for e: Dictionary in data["structures"]:
		var part: BuildPartDef = catalog.find(StringName(String(e["part"])))
		var tmp: PlacedStructure = part.scene.instantiate() as PlacedStructure
		if tmp is PowerDevice:
			probe.add_node(StringName(String(e["id"])), (tmp as PowerDevice).grid_kind(), 0.0, false)
		tmp.free()
	for c: Variant in data["cables"]:
		if not c is Array or (c as Array).size() != 2 or not probe.connect_nodes(StringName(String(c[0])), StringName(String(c[1]))):
			return false
	return true


## Rebuilds the world's structures from serialize() data. Validates everything first; on any problem
## returns false and leaves the current structures untouched.
func restore(data: Dictionary) -> bool:
	if not validate(data):
		return false
	clear_all()
	for e: Dictionary in data["structures"]:
		var part: BuildPartDef = catalog.find(StringName(String(e["part"])))
		var p: Array = e["pos"]
		var xf := Transform3D(Basis(Vector3.UP, float(e["yaw"])), Vector3(float(p[0]), float(p[1]), float(p[2])))
		var st := _spawn(part, xf, StringName(String(e["id"])))
		st.set_state(e["state"])
		if e.has("hp"):
			st.health = minf(float(e["hp"]), st.max_health())
	for c: Array in data["cables"]:
		grid.connect_nodes(StringName(String(c[0])), StringName(String(c[1])))
	_next_id = maxi(int(data.get("next_id", 1)), _next_id)
	_after_cable_change()
	structures_changed.emit()
	return true


## Destroys a structure from damage (no refund). Cables on it go with it.
func destroy(structure: PlacedStructure) -> void:
	if structure == null or not is_instance_valid(structure) or structures.get(structure.name) != structure:
		return
	if structure.is_inside_tree():
		Sfx.play_at("build_remove", structure.global_position, 2.0)
	_despawn(structure)
	refresh()
	structures_changed.emit()


## Repairs with a repair kit (full) or planks (40%). Returns the result for the HUD.
func repair(structure: PlacedStructure, actor: Node3D) -> InteractResult:
	if structure == null or not is_instance_valid(structure) or structures.get(structure.name) != structure:
		return InteractResult.fail(tr("Nada para reparar"))
	if structure.health >= structure.max_health() - 0.01:
		return InteractResult.fail(tr("Não precisa de reparo"))
	if _actor_eye(actor).distance_to(structure.global_position) > max_build_distance + 2.0:
		return InteractResult.fail(tr("Longe demais"))
	var inv: Inventory = actor.get("inventory") as Inventory
	if inv == null:
		return InteractResult.fail(tr("Sem inventário"))
	if inv.has(REPAIR_KIT):
		inv.remove(REPAIR_KIT, 1)
		structure.repair(structure.max_health())
	elif inv.has(REPAIR_PLANK):
		inv.remove(REPAIR_PLANK, 1)
		structure.repair(structure.max_health() * PLANK_REPAIR_FRACTION)
	else:
		return InteractResult.fail(tr("Precisa de um kit de reparo ou tábua"))
	Sfx.play_at("build_place", structure.global_position, -4.0)
	return InteractResult.ok(tr("Reparado: %s (%d%%)") % [structure.part.display_name, int(structure.health_ratio() * 100.0)])


## Neighbours within `radius` of `pos` for BuildSnap: [{part, xf}].
func neighbours_near(pos: Vector3, radius: float = 4.5) -> Array:
	var out: Array = []
	for id: StringName in structures:
		var st: PlacedStructure = structures[id]
		if st.global_position.distance_to(pos) <= radius:
			out.append({"part": st.part, "xf": st.global_transform})
	return out


func _actor_eye(actor: Node3D) -> Vector3:
	var cam: Variant = actor.get("camera")
	return (cam as Node3D).global_position if cam is Node3D else actor.global_position


func clear_all() -> void:
	for id: StringName in structures.keys():
		_despawn(structures[id])
	refresh()


func _spawn(part: BuildPartDef, xform: Transform3D, id: StringName) -> PlacedStructure:
	var st: PlacedStructure = part.scene.instantiate() as PlacedStructure
	st.name = id
	st.part = part
	st.manager = self
	st.transform = xform
	add_child(st)
	var key: StringName = st.name  # Godot may rewrite invalid characters: the node name is the id
	structures[key] = st
	if st is PowerDevice:
		var dev := st as PowerDevice
		grid.add_node(key, dev.grid_kind(), dev.grid_watts(), dev.grid_active())
		if st is Battery:
			grid.set_battery(key, (st as Battery).capacity_ws, 0.0)
		if st is Generator:
			st.damaged.connect(func(_h: float) -> void: refresh())
	return st


func _despawn(st: PlacedStructure) -> void:
	structures.erase(st.name)
	if st is PowerDevice:
		grid.remove_node(st.name)
	st.get_parent().remove_child(st)
	st.queue_free()
	_rebuild_cables()


func _after_cable_change() -> void:
	refresh()
	_rebuild_cables()


func _on_clock(sim_delta: float) -> void:
	var dry: bool = grid.step(sim_delta)
	for id: StringName in structures:
		if structures[id] is Generator:
			var g := structures[id] as Generator
			var share: float = float(grid.info(id).get("load_share", 0.0)) if g.running else 0.0
			if g.simulate(sim_delta, share):
				dry = true
	for id: StringName in structures:
		if structures[id] is Battery:
			(structures[id] as Battery)._present()
	if dry:
		refresh()


func _rebuild_cables() -> void:
	if _cables_root == null:
		return
	for c in _cables_root.get_children():
		c.queue_free()
	for e in grid.edges():
		var a: PlacedStructure = structures.get(e[0])
		var b: PlacedStructure = structures.get(e[1])
		if a == null or b == null:
			continue
		var pa: Vector3 = (a as PowerDevice).socket_position()
		var pb: Vector3 = (b as PowerDevice).socket_position()
		var length: float = pa.distance_to(pb)
		if length < 0.01:
			continue
		var m := MeshInstance3D.new()
		var cyl := CylinderMesh.new()
		cyl.top_radius = 0.02
		cyl.bottom_radius = 0.02
		cyl.height = length
		cyl.radial_segments = 4
		cyl.rings = 1
		m.mesh = cyl
		m.material_override = _mat_cable
		_cables_root.add_child(m)
		var mid: Vector3 = (pa + pb) * 0.5
		var dir: Vector3 = (pb - pa).normalized()
		var up: Vector3 = Vector3.UP if absf(dir.dot(Vector3.UP)) < 0.99 else Vector3.RIGHT
		var x: Vector3 = up.cross(dir).normalized()
		m.global_transform = Transform3D(Basis(x, dir, x.cross(dir).normalized()), mid)
