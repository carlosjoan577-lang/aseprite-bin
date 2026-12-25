class_name FarmPlot
extends Interactable
## One cultivable plot: wild -> tilled (hoe) -> planted (seed) -> watered (watering can) -> ripe -> harvest.
## Growth is integrated from simulated time (`simulate`), so chunked, long or tiny ticks give the same result.
## V003: soil nutrients (growth speed, depleted by harvest, restored by compost and by fallow time), water
## charges from the player's watering can (refilled at a WaterSource) and withering after a long drought.

signal changed

enum State { WILD, TILLED, PLANTED, WITHERED }

const TOOL_HOE: StringName = &"hoe"
const TOOL_CAN: StringName = &"watering_can"
const STATE_VERSION: int = 2
const ITEM_COMPOST: StringName = &"compost"
const COMPOST_NUTRIENTS: float = 0.5
const FALLOW_REGEN: float = 1.0 / 7200.0  ## nutrients per second while nothing grows (about 0.2 per game day)
const MIN_GROWTH_RATE: float = 0.5  ## growth speed at 0 nutrients
const MAX_GROWTH_RATE: float = 1.15  ## growth speed at full nutrients
const LOW_NUTRIENTS: float = 0.35

@export var crop: CropDef  ## last/preferred crop; planting picks from the seeds the player carries
@export var crop_book: CropBook  ## defaults to resources/crops/crop_book.tres (lazy load: avoids a preload cycle)
@export var plot_size: Vector2 = Vector2(1.2, 1.2)

var state: State = State.WILD
var growth: float = 0.0  ## simulated seconds of growth accumulated while wet
var moisture: float = 0.0  ## 0..1
var nutrients: float = 0.7  ## 0..1
var dry_time: float = 0.0  ## simulated seconds with moisture at 0 while planted

var _soil: MeshInstance3D
var _plant: MeshInstance3D
var _soil_mat: StandardMaterial3D
var _plant_mat: StandardMaterial3D


func _ready() -> void:
	super._ready()
	if crop_book == null:
		crop_book = load("res://resources/crops/crop_book.tres") as CropBook
	_build()
	GameClock.ticked.connect(simulate)
	_refresh()


## Called by the weather while rain falls on the plot: refreshes the look (moisture changed outside simulate).
func notify_rained_on() -> void:
	_refresh()


func is_ripe() -> bool:
	return state == State.PLANTED and crop != null and growth >= crop.total_growth_time()


func stage() -> int:
	if state != State.PLANTED or crop == null:
		return -1
	return crop.stage_for(growth)


## Growth speed multiplier for the current nutrient level.
func growth_rate() -> float:
	return lerpf(MIN_GROWTH_RATE, MAX_GROWTH_RATE, nutrients)


func simulate(sim_delta: float) -> void:
	if not is_finite(sim_delta) or sim_delta <= 0.0:
		return
	if state != State.PLANTED:
		if state != State.WITHERED:
			nutrients = minf(nutrients + FALLOW_REGEN * sim_delta, 1.0)
		if crop != null:
			moisture = maxf(moisture - crop.moisture_drain * sim_delta, 0.0)
		_refresh()
		return
	if crop == null:
		return
	var wet_time: float = 0.0
	if moisture > 0.0 and crop.moisture_drain > 0.0:
		wet_time = minf(sim_delta, moisture / crop.moisture_drain)
	if not is_ripe():
		growth = minf(growth + wet_time * growth_rate(), crop.total_growth_time())
	var dry: float = sim_delta - wet_time
	moisture = maxf(moisture - crop.moisture_drain * sim_delta, 0.0)
	if dry > 0.0 and not is_ripe():
		dry_time += dry
		if dry_time >= crop.wither_after:
			state = State.WITHERED
	elif wet_time > 0.0 and moisture > 0.0:
		dry_time = 0.0
	_refresh()


func get_prompt(actor: Node3D) -> String:
	match state:
		State.WILD:
			return tr("Preparar solo")
		State.TILLED:
			if _wants_compost(actor):
				return tr("Adubar solo")
			var c: CropDef = _crop_to_plant(actor)
			return tr("Plantar %s") % (c.display_name if c != null else "?")
		State.WITHERED:
			return tr("Limpar planta seca")
		_:
			return tr("Colher %s") % crop.display_name if is_ripe() else tr("Regar")


func interaction_point() -> Vector3:
	return global_position + Vector3(0.0, 0.1, 0.0)


func _state_block_reason(actor: Node3D) -> String:
	var inv: Inventory = _inventory_of(actor)
	if inv == null:
		return tr("Não é possível")
	match state:
		State.WILD:
			if not inv.has(TOOL_HOE):
				return tr("Precisa de uma enxada")
		State.TILLED:
			if _wants_compost(actor):
				return ""
			if _crop_to_plant(actor) == null:
				return tr("Precisa de sementes")
		State.WITHERED:
			if not inv.has(TOOL_HOE):
				return tr("Precisa de uma enxada")
		_:
			if crop == null:
				return tr("Não é possível")
			if is_ripe():
				if not inv.can_add_all(_harvest_stacks()):
					return tr("Inventário cheio")
			elif moisture >= crop.water_threshold:
				return tr("Crescendo (fase %d de %d)") % [stage() + 1, crop.stage_durations.size() + 1]
			elif not inv.has(TOOL_CAN):
				return tr("Precisa de um regador")
			elif int(actor.get("water")) <= 0:
				return tr("Regador vazio: encha no poço")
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
			if _wants_compost(actor):
				inv.remove(ITEM_COMPOST, 1)
				nutrients = minf(nutrients + COMPOST_NUTRIENTS, 1.0)
				msg = tr("Solo adubado")
			else:
				var c: CropDef = _crop_to_plant(actor)
				crop = c
				inv.remove(c.seed_item.id, 1)
				state = State.PLANTED
				growth = 0.0
				dry_time = 0.0
				msg = tr("Plantado: %s") % c.display_name
		State.WITHERED:
			state = State.TILLED
			growth = 0.0
			dry_time = 0.0
			msg = tr("Planta seca removida")
		_:
			if is_ripe():
				for st in _harvest_stacks():
					inv.add(st.item, st.count)
				nutrients = maxf(nutrients - crop.nutrient_use, 0.0)
				state = State.TILLED
				growth = 0.0
				dry_time = 0.0
				Sfx.play("harvest", -2.0)
				msg = tr("Colhido: %s x%d") % [crop.yield_item.display_name, crop.yield_amount]
			else:
				actor.set("water", int(actor.get("water")) - 1)
				moisture = 1.0
				dry_time = 0.0
				Sfx.play("water", -4.0)
				msg = tr("Regado")
	_refresh()
	return InteractResult.ok(msg)


## The crop a seed in the actor's inventory would start (null when none).
func _crop_to_plant(actor: Node3D) -> CropDef:
	var inv: Inventory = _inventory_of(actor)
	return crop_book.pick_for(inv, crop) if inv != null and crop_book != null else null


func _wants_compost(actor: Node3D) -> bool:
	var inv: Inventory = _inventory_of(actor)
	return inv != null and nutrients < LOW_NUTRIENTS and inv.has(ITEM_COMPOST)


func to_dict() -> Dictionary:
	return {"v": STATE_VERSION, "id": String(object_id), "state": int(state), "growth": growth, "moisture": moisture,
		"nutrients": nutrients, "dry": dry_time, "crop": String(crop.id) if crop != null else ""}


## True if `d` is a well-formed saved state (nothing is modified).
func can_load(d: Dictionary) -> bool:
	var ver: int = int(d.get("v", -1))
	if ver < 1 or ver > STATE_VERSION or not d.has("state") or not d.has("growth") or not d.has("moisture"):
		return false
	if ver >= 2:
		for k in ["nutrients", "dry"]:
			if typeof(d.get(k)) not in [TYPE_INT, TYPE_FLOAT] or not is_finite(float(d[k])) or float(d[k]) < 0.0:
				return false
		if not d.get("crop") is String or (d["crop"] != "" and (crop_book == null or crop_book.by_id(StringName(d["crop"])) == null)):
			return false
	var s: Variant = d["state"]
	var g: Variant = d["growth"]
	var m: Variant = d["moisture"]
	if typeof(s) not in [TYPE_INT, TYPE_FLOAT] or typeof(g) not in [TYPE_INT, TYPE_FLOAT] or typeof(m) not in [TYPE_INT, TYPE_FLOAT]:
		return false
	return int(s) >= 0 and int(s) <= State.WITHERED and is_finite(float(g)) and is_finite(float(m)) and float(g) >= 0.0


## Restores a saved state. Returns false (and changes nothing) for malformed or out-of-range data.
func from_dict(d: Dictionary) -> bool:
	if not can_load(d):
		return false
	state = int(d["state"]) as State
	if int(d.get("v", 1)) >= 2:
		if d["crop"] != "":
			crop = crop_book.by_id(StringName(d["crop"]))
		nutrients = clampf(float(d["nutrients"]), 0.0, 1.0)
		dry_time = float(d["dry"])
	else:
		nutrients = 0.7
		dry_time = 0.0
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
	if _soil_mat.albedo_texture == null:
		_soil_mat.albedo_texture = load("res://assets/textures/tex_soil.png")
		_soil_mat.texture_filter = BaseMaterial3D.TEXTURE_FILTER_NEAREST
		_soil_mat.uv1_triplanar = true
		_soil_mat.uv1_world_triplanar = true
	var richness: float = lerpf(1.25, 0.8, nutrients)
	match state:
		State.WILD:
			_soil_mat.albedo_color = Color(0.55, 0.75, 0.4)
		_:
			var base := Color(0.55, 0.45, 0.4) if moisture > 0.15 else Color(1.1, 0.85, 0.65)
			_soil_mat.albedo_color = Color(base.r * richness, base.g * richness, base.b * richness)
	_plant.visible = state == State.PLANTED or state == State.WITHERED
	if state == State.WITHERED:
		_plant.scale = Vector3(0.7, 0.5, 0.7)
		_plant.position.y = 0.3
		_plant_mat.albedo_color = Color(0.35, 0.28, 0.15)
		changed.emit()
		return
	if _plant.visible:
		var st: int = stage()
		var top: int = crop.stage_durations.size()
		var f: float = 0.25 + 0.75 * float(st) / float(maxi(top, 1))
		_plant.scale = Vector3(f, f, f)
		_plant.position.y = 0.1 + 0.4 * f
		_plant_mat.albedo_color = _ripe_color() if st == top else Color(0.25, 0.5, 0.18)
	changed.emit()


func _ripe_color() -> Color:
	match String(crop.id):
		"tomato":
			return Color(0.85, 0.15, 0.1)
		"potato":
			return Color(0.6, 0.5, 0.2)
		"wheat":
			return Color(0.9, 0.78, 0.35)
	return Color(0.85, 0.7, 0.2)
