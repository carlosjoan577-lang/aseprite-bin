class_name FarmPlot
extends Interactable
## One cultivable plot: wild -> tilled (hoe) -> planted (seed) -> watered (watering can) -> ripe -> harvest.
## Growth is integrated from simulated time (`simulate`), so chunked, long or tiny ticks give the same result.
## Simplifications until V003: the watering can is always full (no water source), no soil nutrients,
## no plant health or withering.

signal changed

enum State { WILD, TILLED, PLANTED }

const TOOL_HOE: StringName = &"hoe"
const TOOL_CAN: StringName = &"watering_can"
const STATE_VERSION: int = 1

@export var crop: CropDef
@export var plot_size: Vector2 = Vector2(1.2, 1.2)

var state: State = State.WILD
var growth: float = 0.0  ## simulated seconds of growth accumulated while wet
var moisture: float = 0.0  ## 0..1

var _soil: MeshInstance3D
var _plant: MeshInstance3D
var _soil_mat: StandardMaterial3D
var _plant_mat: StandardMaterial3D


func _ready() -> void:
	super._ready()
	_build()
	GameClock.ticked.connect(simulate)
	_refresh()


func is_ripe() -> bool:
	return state == State.PLANTED and crop != null and growth >= crop.total_growth_time()


func stage() -> int:
	if state != State.PLANTED or crop == null:
		return -1
	return crop.stage_for(growth)


func simulate(sim_delta: float) -> void:
	if state == State.WILD or crop == null or not is_finite(sim_delta) or sim_delta <= 0.0:
		return
	if state == State.PLANTED and not is_ripe() and crop.moisture_drain > 0.0:
		var wet_time: float = minf(sim_delta, moisture / crop.moisture_drain)
		growth = minf(growth + wet_time, crop.total_growth_time())
	moisture = maxf(moisture - crop.moisture_drain * sim_delta, 0.0)
	_refresh()


func get_prompt(_actor: Node3D) -> String:
	match state:
		State.WILD:
			return tr("Preparar solo")
		State.TILLED:
			return tr("Plantar %s") % crop.display_name
		_:
			return tr("Colher %s") % crop.display_name if is_ripe() else tr("Regar")


func interaction_point() -> Vector3:
	return global_position + Vector3(0.0, 0.1, 0.0)


func _state_block_reason(actor: Node3D) -> String:
	var inv: Inventory = _inventory_of(actor)
	if inv == null or crop == null:
		return tr("Não é possível")
	match state:
		State.WILD:
			if not inv.has(TOOL_HOE):
				return tr("Precisa de uma enxada")
		State.TILLED:
			if not inv.has(crop.seed_item.id):
				return tr("Precisa de %s") % crop.seed_item.display_name
		_:
			if is_ripe():
				if not inv.can_add_all(_harvest_stacks()):
					return tr("Inventário cheio")
			elif moisture >= crop.water_threshold:
				return tr("Crescendo (fase %d de %d)") % [stage() + 1, crop.stage_durations.size() + 1]
			elif not inv.has(TOOL_CAN):
				return tr("Precisa de um regador")
	return ""


func _perform(actor: Node3D) -> InteractResult:
	var inv: Inventory = _inventory_of(actor)
	var msg: String = ""
	match state:
		State.WILD:
			state = State.TILLED
			moisture = 0.0
			msg = tr("Solo preparado")
		State.TILLED:
			inv.remove(crop.seed_item.id, 1)
			state = State.PLANTED
			growth = 0.0
			msg = tr("Plantado: %s") % crop.display_name
		_:
			if is_ripe():
				for s in _harvest_stacks():
					inv.add(s.item, s.count)
				state = State.TILLED
				growth = 0.0
				msg = tr("Colhido: %s x%d") % [crop.yield_item.display_name, crop.yield_amount]
			else:
				moisture = 1.0
				msg = tr("Regado")
	_refresh()
	return InteractResult.ok(msg)


func to_dict() -> Dictionary:
	return {"v": STATE_VERSION, "id": String(object_id), "state": int(state), "growth": growth, "moisture": moisture}


## True if `d` is a well-formed saved state (nothing is modified).
func can_load(d: Dictionary) -> bool:
	if int(d.get("v", -1)) != STATE_VERSION or not d.has("state") or not d.has("growth") or not d.has("moisture"):
		return false
	var s: Variant = d["state"]
	var g: Variant = d["growth"]
	var m: Variant = d["moisture"]
	if typeof(s) not in [TYPE_INT, TYPE_FLOAT] or typeof(g) not in [TYPE_INT, TYPE_FLOAT] or typeof(m) not in [TYPE_INT, TYPE_FLOAT]:
		return false
	return int(s) >= 0 and int(s) <= State.PLANTED and is_finite(float(g)) and is_finite(float(m)) and float(g) >= 0.0


## Restores a saved state. Returns false (and changes nothing) for malformed or out-of-range data.
func from_dict(d: Dictionary) -> bool:
	if not can_load(d):
		return false
	state = int(d["state"]) as State
	growth = minf(float(d["growth"]), crop.total_growth_time()) if crop != null else 0.0
	moisture = clampf(float(d["moisture"]), 0.0, 1.0)
	_refresh()
	return true


func _harvest_stacks() -> Array[ItemStack]:
	var out: Array[ItemStack] = []
	var fruit := ItemStack.new()
	fruit.item = crop.yield_item
	fruit.count = crop.yield_amount
	out.append(fruit)
	if crop.seed_return > 0:
		var seeds := ItemStack.new()
		seeds.item = crop.seed_item
		seeds.count = crop.seed_return
		out.append(seeds)
	return out


func _inventory_of(actor: Node3D) -> Inventory:
	return actor.get("inventory") as Inventory if actor != null else null


func _build() -> void:
	var body := StaticBody3D.new()
	body.collision_layer = LAYER_INTERACTABLE
	body.collision_mask = 0
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(plot_size.x, 0.4, plot_size.y)
	cs.shape = box
	cs.position.y = 0.15
	body.add_child(cs)
	add_child(body)
	_soil_mat = StandardMaterial3D.new()
	_plant_mat = StandardMaterial3D.new()
	_soil = MeshInstance3D.new()
	var bm := BoxMesh.new()
	bm.size = Vector3(plot_size.x, 0.12, plot_size.y)
	_soil.mesh = bm
	_soil.position.y = 0.04
	_soil.material_override = _soil_mat
	add_child(_soil)
	_plant = MeshInstance3D.new()
	var cone := CylinderMesh.new()
	cone.top_radius = 0.0
	cone.bottom_radius = 0.22
	cone.height = 0.8
	cone.radial_segments = 6
	cone.rings = 1
	_plant.mesh = cone
	_plant.material_override = _plant_mat
	add_child(_plant)


func _refresh() -> void:
	if _soil_mat == null:
		return
	match state:
		State.WILD:
			_soil_mat.albedo_color = Color(0.28, 0.4, 0.2)
		_:
			_soil_mat.albedo_color = Color(0.2, 0.13, 0.09) if moisture > 0.15 else Color(0.42, 0.3, 0.2)
	_plant.visible = state == State.PLANTED
	if _plant.visible:
		var st: int = stage()
		var top: int = crop.stage_durations.size()
		var f: float = 0.25 + 0.75 * float(st) / float(maxi(top, 1))
		_plant.scale = Vector3(f, f, f)
		_plant.position.y = 0.1 + 0.4 * f
		_plant_mat.albedo_color = Color(0.85, 0.7, 0.2) if st == top else Color(0.25, 0.5, 0.18)
	changed.emit()
