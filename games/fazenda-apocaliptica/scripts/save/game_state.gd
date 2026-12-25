class_name GameState
extends RefCounted
## Captures the whole play state into plain data and applies it back. `apply` validates EVERYTHING before
## touching the world (build restore, which is itself atomic, goes first), so a bad save changes nothing.
## Resolves content by stable ids only: items by id, objects by Interactable.object_id, parts by catalog id.

const VERSION := 1
const MAX_COORD := 400.0
const MAX_CREATURES := 8
const RESTORABLE_STATES: Array = [Errante.State.PATROL, Errante.State.INVESTIGATE, Errante.State.CHASE, Errante.State.SEARCH, Errante.State.RETURN]


static func supported(main: Node) -> bool:
	var world: Node = main.get("world")
	return world != null and world.has_node("DayCycle") and world.has_node("NightDirector") and world.has_node("BuildManager")


static func capture(main: Node) -> Dictionary:
	var player: Player = main.get("player")
	var world: Node = main.get("world")
	var cycle := world.get_node("DayCycle") as DayCycle
	var inv: Array = []
	var snap: Array = player.inventory.snapshot()
	for i in snap[0].size():
		var it: ItemDef = snap[0][i]
		inv.append(null if it == null else [String(it.id), int(snap[1][i])])
	var plots := {}
	var collectibles := {}
	var doors := {}
	var chests := {}
	for n in world.find_children("*", "StorageChest", true, false):
		if not n.get_parent() is PlacedStructure:  # placed chests save their contents with the structure
			chests[String((n as StorageChest).object_id)] = (n as StorageChest).to_array()
	for n in main.get_tree().get_nodes_in_group(&"interactable"):
		if n is FarmPlot:
			plots[String(n.object_id)] = (n as FarmPlot).to_dict()
	for n in world.find_children("*", "Collectible", true, false):
		var c := n as Collectible
		if RegionManager.region_of(c) != &"":
			continue  # region pickups are saved by the RegionManager (they exist only while it is loaded)
		if not c.is_collected():
			collectibles[String(c.object_id)] = c.amount
	for n in world.find_children("*", "Door", true, false):
		doors[String((n as Door).object_id)] = (n as Door).is_open()
	var creatures: Array = []
	var director := world.get_node("NightDirector") as NightDirector
	for c in director.creatures:
		if is_instance_valid(c) and c.state != Errante.State.DEFEATED:
			creatures.append({"pos": _v3(c.global_position), "yaw": c.rotation.y, "health": c.health})
	return {
		"v": VERSION,
		"player": {"pos": _v3(player.global_position), "yaw": player.rotation.y, "pitch": player.pitch(),
			"health": player.vitals.health, "stamina": player.vitals.stamina, "food": player.vitals.food, "inventory": inv, "water": player.water},
		"clock": {"sim": GameClock.total_sim_seconds, "elapsed": cycle.elapsed},
		"plots": plots, "collectibles": collectibles, "doors": doors,
		"build": (world.get_node("BuildManager") as BuildManager).serialize(),
		"night": {"active": director.night_active, "creatures": creatures},
		"chests": chests,
		"weather": (world.get_node("Weather") as WeatherSystem).to_dict() if world.has_node("Weather") else {},
		"regions": (world.get_node("Regions") as RegionManager).to_dict() if world.has_node("Regions") else {},
		"tips": (main.get("tutorial") as Tutorial).seen_list() if main.get("tutorial") != null else [],
	}


static func meta_of(main: Node) -> Dictionary:
	var cycle := (main.get("world") as Node).get_node("DayCycle") as DayCycle
	return {"day": cycle.day(), "hour": cycle.hour()}


## "" when the data can be applied; otherwise why not. Does not modify anything.
static func validate(main: Node, d: Dictionary) -> String:
	var player: Player = main.get("player")
	var world: Node = main.get("world")
	if int(_num(d.get("v"), -1.0)) != VERSION:
		return "Versão do estado desconhecida"
	for key in ["player", "clock", "plots", "collectibles", "doors", "build", "night"]:
		if not d.has(key) or not d[key] is Dictionary:
			return "Campo ausente: %s" % key
	var p: Dictionary = d["player"]
	if not _pos_ok(p.get("pos")) or not _is_num(p.get("yaw")) or not _is_num(p.get("pitch")):
		return "Jogador: posição inválida"
	var vc: VitalsConfig = player.vitals.config
	if not _in_range(p.get("health"), 0.01, vc.max_health) or not _in_range(p.get("stamina"), 0.0, vc.max_stamina) or not _in_range(p.get("food"), 0.0, vc.max_food):
		return "Jogador: vitais inválidos"
	var inv_err: String = _validate_inventory(p.get("inventory"), player.inventory.slot_count())
	if inv_err != "":
		return inv_err
	var clk: Dictionary = d["clock"]
	if not _in_range(clk.get("sim"), 0.0, 1.0e9) or not _in_range(clk.get("elapsed"), 0.0, 1.0e9):
		return "Relógio inválido"
	var plot_nodes := {}
	for n in main.get_tree().get_nodes_in_group(&"interactable"):
		if n is FarmPlot:
			plot_nodes[String(n.object_id)] = n
	for id: Variant in d["plots"]:
		if not plot_nodes.has(id) or not d["plots"][id] is Dictionary or not (plot_nodes[id] as FarmPlot).can_load(d["plots"][id]):
			return "Canteiro inválido: %s" % str(id)
	var coll_nodes := _by_id(world, "Collectible")
	for id: Variant in d["collectibles"]:
		if not coll_nodes.has(id) or not _in_range(d["collectibles"][id], 1.0, 999.0):
			return "Coletável inválido: %s" % str(id)
	var door_nodes := _by_id(world, "Door")
	for id: Variant in d["doors"]:
		if not door_nodes.has(id) or typeof(d["doors"][id]) != TYPE_BOOL:
			return "Porta inválida: %s" % str(id)
	if d.has("chests"):
		if not d["chests"] is Dictionary:
			return "Baús inválidos"
		var chest_nodes := _by_id(world, "StorageChest")
		for id: Variant in d["chests"]:
			if not chest_nodes.has(id):
				return "Baú desconhecido: %s" % str(id)
			var cerr: String = _validate_inventory(d["chests"][id], (chest_nodes[id] as StorageChest).slots)
			if cerr != "":
				return cerr
	if p.has("water") and (not _is_num(p["water"]) or float(p["water"]) < 0.0 or float(p["water"]) > Player.WATER_MAX):
		return "Água inválida"
	if d.has("weather") and not (d["weather"] as Dictionary).is_empty() and not WeatherSystem.valid_dict(d["weather"]):
		return "Clima inválido"
	if d.has("regions") and not (d["regions"] as Dictionary).is_empty() and not RegionManager.valid_dict(d["regions"]):
		return "Regiões inválidas"
	if d.has("tips") and not Tutorial.valid_ids(d["tips"]):
		return "Dicas inválidas"
	var night: Dictionary = d["night"]
	if typeof(night.get("active")) != TYPE_BOOL or not night.get("creatures") is Array or (night["creatures"] as Array).size() > MAX_CREATURES:
		return "Evento noturno inválido"
	var cfg := load("res://resources/creatures/errante.tres") as CreatureConfig
	for c: Variant in night["creatures"]:
		if not c is Dictionary or not _pos_ok(c.get("pos")) or not _is_num(c.get("yaw")) or not _in_range(c.get("health"), 0.01, cfg.max_health):
			return "Criatura inválida"
	if not (world.get_node("BuildManager") as BuildManager).validate(d["build"]):
		return "Construções inválidas"
	return ""


## Applies a saved state. Returns "" on success or the reason (world untouched on failure).
static func apply(main: Node, d: Dictionary) -> String:
	var err: String = validate(main, d)
	if err != "":
		return err
	var player: Player = main.get("player")
	var world: Node = main.get("world")
	if not (world.get_node("BuildManager") as BuildManager).restore(d["build"]):
		return "Construções inválidas"
	var p: Dictionary = d["player"]
	var pos: Array = p["pos"]
	player.teleport(Vector3(pos[0], pos[1], pos[2]), float(p["yaw"]))
	player.set_pitch(float(p["pitch"]))
	player.vitals.load_state(float(p["health"]), float(p["stamina"]), float(p["food"]))
	var items: Array = []
	var counts: Array = []
	for slot: Variant in p["inventory"]:
		items.append(null if slot == null else load("res://resources/items/%s.tres" % slot[0]))
		counts.append(0 if slot == null else int(slot[1]))
	player.inventory.restore([items, counts])
	player.water = int(p.get("water", Player.WATER_MAX))
	GameClock.total_sim_seconds = float(d["clock"]["sim"])
	(world.get_node("DayCycle") as DayCycle).restore_elapsed(float(d["clock"]["elapsed"]))
	for n in main.get_tree().get_nodes_in_group(&"interactable"):
		if n is FarmPlot and d["plots"].has(String(n.object_id)):
			(n as FarmPlot).from_dict(d["plots"][String(n.object_id)])
	var coll_nodes := _by_id(world, "Collectible")
	for id: String in coll_nodes:
		var c := coll_nodes[id] as Collectible
		if d["collectibles"].has(id):
			c.set_collected(false)
			c.amount = int(d["collectibles"][id])
		else:
			c.set_collected(true)
	var door_nodes := _by_id(world, "Door")
	for id: String in door_nodes:
		if d["doors"].has(id):
			(door_nodes[id] as Door).set_open_instant(bool(d["doors"][id]))
	var chest_nodes2 := _by_id(world, "StorageChest")
	for id: String in chest_nodes2:
		(chest_nodes2[id] as StorageChest).load_array(d["chests"][id] if d.has("chests") and d["chests"].has(id) else [])
	if world.has_node("Weather") and d.has("weather") and not (d["weather"] as Dictionary).is_empty():
		(world.get_node("Weather") as WeatherSystem).restore(d["weather"])
	if world.has_node("Regions") and d.has("regions") and not (d["regions"] as Dictionary).is_empty():
		(world.get_node("Regions") as RegionManager).restore(d["regions"])
	if main.get("tutorial") != null:
		(main.get("tutorial") as Tutorial).restore(d.get("tips", []))
	(world.get_node("NightDirector") as NightDirector).restore(bool(d["night"]["active"]), d["night"]["creatures"])
	return ""


static func _by_id(world: Node, cls: String) -> Dictionary:
	var out := {}
	for n in world.find_children("*", cls, true, false):
		if cls == "StorageChest" and n.get_parent() is PlacedStructure:
			continue
		if RegionManager.region_of(n) != &"":
			continue
		out[String(n.get("object_id"))] = n
	return out


static func _validate_inventory(inv: Variant, slots: int) -> String:
	if not inv is Array or (inv as Array).size() != slots:
		return "Inventário: tamanho inválido"
	var re := RegEx.new()
	re.compile("^[a-z0-9_]{1,40}$")
	for slot: Variant in inv:
		if slot == null:
			continue
		if not slot is Array or (slot as Array).size() != 2 or not slot[0] is String or not _is_num(slot[1]):
			return "Inventário: slot inválido"
		var id: String = slot[0]
		var path := "res://resources/items/%s.tres" % id
		if re.search(id) == null or not ResourceLoader.exists(path):
			return "Inventário: item desconhecido (%s)" % id
		var item := load(path) as ItemDef
		if item == null or String(item.id) != id or not _in_range(slot[1], 1.0, float(item.stack_size)) or float(slot[1]) != floorf(float(slot[1])):
			return "Inventário: quantidade inválida (%s)" % id
	return ""


static func _v3(v: Vector3) -> Array:
	return [v.x, v.y, v.z]


static func _is_num(v: Variant) -> bool:
	return typeof(v) in [TYPE_INT, TYPE_FLOAT] and is_finite(float(v))


static func _num(v: Variant, fallback: float) -> float:
	return float(v) if _is_num(v) else fallback


static func _in_range(v: Variant, lo: float, hi: float) -> bool:
	return _is_num(v) and float(v) >= lo and float(v) <= hi


static func _pos_ok(v: Variant) -> bool:
	if not v is Array or (v as Array).size() != 3:
		return false
	for i in 3:
		if not _is_num(v[i]) or absf(float(v[i])) > MAX_COORD:
			return false
	return true
