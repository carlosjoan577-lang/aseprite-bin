class_name RegionManager
extends Node
## Streams region scenes in and out around a tracked node, tracks which region it is in, discovered points of
## interest and pickups taken in regions (kept while a region is unloaded, saved with the game).

signal region_entered(def: RegionDef)
signal region_left(def: RegionDef)
signal region_loaded(def: RegionDef)
signal region_unloaded(def: RegionDef)
signal poi_discovered(region: RegionDef, poi_name: String)

const CHECK_INTERVAL: float = 0.25
const POI_REACH: float = 18.0
const META_REGION: StringName = &"region_id"

@export var book: RegionBook

var tracked: Node3D
var loaded: Dictionary = {}  ## id -> Node3D
var current: RegionDef
var collected: Dictionary = {}  ## object_id (String) -> true
var discovered: Dictionary = {}  ## "region_id/poi name" -> true
var visited: Dictionary = {}  ## region id (String) -> true

var _timer: float = 0.0
var _root: Node3D


func _ready() -> void:
	add_to_group(&"region_manager")
	if book == null:
		book = load("res://resources/world/regions.tres") as RegionBook
	_root = get_parent() as Node3D


func track(node: Node3D) -> void:
	tracked = node
	update_now()


func _process(delta: float) -> void:
	_timer -= delta
	if _timer <= 0.0:
		_timer = CHECK_INTERVAL
		update_now()


## Streams regions and updates the current region / discoveries for the tracked node's position.
func update_now() -> void:
	if tracked == null or not is_instance_valid(tracked) or not tracked.is_inside_tree() or book == null:
		return
	var pos: Vector3 = tracked.global_position
	for r in book.regions:
		if r.scene == null:
			continue
		var d: float = r.distance_to(pos)
		if not loaded.has(r.id) and d <= r.load_radius:
			_load(r)
		elif loaded.has(r.id) and d > r.unload_radius:
			_unload(r)
	var now: RegionDef = book.region_at(pos)
	if now != current:
		if current != null:
			region_left.emit(current)
		current = now
		if current != null:
			visited[String(current.id)] = true
			region_entered.emit(current)
	for r in book.regions:
		for i in r.poi_names.size():
			var key := "%s/%s" % [r.id, r.poi_names[i]]
			if not discovered.has(key) and Vector2(pos.x - r.poi_positions[i].x, pos.z - r.poi_positions[i].z).length() <= POI_REACH:
				discovered[key] = true
				poi_discovered.emit(r, r.poi_names[i])


func is_loaded(region_id: StringName) -> bool:
	return loaded.has(region_id)


func _load(r: RegionDef) -> void:
	var node := r.scene.instantiate() as Node3D
	node.name = String(r.id).capitalize().replace(" ", "")
	node.set_meta(META_REGION, r.id)
	node.position = r.center
	_root.add_child(node)
	loaded[r.id] = node
	_apply_collected(node)
	region_loaded.emit(r)


func _unload(r: RegionDef) -> void:
	var node: Node3D = loaded[r.id]
	_capture_collected(node)
	loaded.erase(r.id)
	_root.remove_child(node)
	node.queue_free()
	region_unloaded.emit(r)


func _apply_collected(node: Node) -> void:
	for n in node.find_children("*", "Collectible", true, false):
		if collected.has(String((n as Collectible).object_id)):
			(n as Collectible).set_collected(true)


func _capture_collected(node: Node) -> void:
	for n in node.find_children("*", "Collectible", true, false):
		if (n as Collectible).is_collected():
			collected[String((n as Collectible).object_id)] = true


## Saved form: pickups taken inside regions and discovered POIs.
func to_dict() -> Dictionary:
	for id: StringName in loaded:
		_capture_collected(loaded[id])
	var c: Array = collected.keys()
	var d: Array = discovered.keys()
	c.sort()
	d.sort()
	var v: Array = visited.keys()
	v.sort()
	return {"collected": c, "discovered": d, "visited": v}


static func valid_dict(d: Variant) -> bool:
	if not d is Dictionary or not d.get("collected") is Array or not d.get("discovered") is Array:
		return false
	if (d["collected"] as Array).size() > 5000 or (d["discovered"] as Array).size() > 500:
		return false
	var re := RegEx.new()
	re.compile("^[A-Za-z0-9_./ \\-\u00c0-\u00ff]{1,80}\\z")
	if d.has("visited") and (not d["visited"] is Array or (d["visited"] as Array).size() > 50):
		return false
	for key in ["collected", "discovered", "visited"]:
		if not d.has(key):
			continue
		for v: Variant in d[key]:
			if not v is String or re.search(v) == null or (v as String).contains(".."):
				return false
	return true


func restore(d: Dictionary) -> void:
	collected.clear()
	for id: String in d["collected"]:
		collected[id] = true
	discovered.clear()
	for k: String in d["discovered"]:
		discovered[k] = true
	visited.clear()
	for k: String in d.get("visited", []):
		visited[k] = true
	for id: StringName in loaded:
		var node: Node = loaded[id]
		for n in node.find_children("*", "Collectible", true, false):
			(n as Collectible).set_collected(collected.has(String((n as Collectible).object_id)))


## Region id a node belongs to (empty when it is not inside a streamed region).
static func region_of(node: Node) -> StringName:
	var n: Node = node
	while n != null:
		if n.has_meta(META_REGION):
			return n.get_meta(META_REGION)
		n = n.get_parent()
	return &""
