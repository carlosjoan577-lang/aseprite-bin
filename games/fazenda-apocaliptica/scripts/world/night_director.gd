class_name NightDirector
extends Node
## The night event: at nightfall it sends Errantes in through the spawn markers; at dawn they leave.
## Count grows with the number of the night (data below). Warns at dusk. Uses DayCycle for the clock.

signal message(text: String)
signal night_started(creature_count: int)
signal night_ended

@export var creature_scene: PackedScene
@export var first_night_count: int = 1
@export var max_count: int = 3
@export var nights_per_extra: int = 2

var creatures: Array[Errante] = []
var night_active: bool = false

var _cycle: DayCycle
var _world: Node


func _ready() -> void:
	add_to_group(&"night_director")
	_world = get_parent()
	if creature_scene == null:
		creature_scene = load("res://scenes/creatures/errante.tscn") as PackedScene
	_cycle = _world.get_node_or_null("DayCycle") as DayCycle
	if _cycle != null:
		_cycle.phase_changed.connect(_on_phase)
		if _cycle.is_night():
			_start.call_deferred()
	var player := get_tree().get_first_node_in_group(&"player") as Player
	if player == null:
		await get_tree().process_frame
		player = get_tree().get_first_node_in_group(&"player") as Player
	if player != null:
		player.vitals.died.connect(_on_player_died)


func count_for_day(day: int) -> int:
	var base: int = first_night_count + int(floor(float(maxi(day - 1, 0)) / float(maxi(nights_per_extra, 1))))
	return clampi(base + int(Difficulty.value("creature_bonus")), 1, max_count + int(Difficulty.value("creature_bonus")))


func start_night() -> void:
	_start()


func end_night() -> void:
	_end()


func alive_count() -> int:
	var n: int = 0
	for c in creatures:
		if is_instance_valid(c) and c.state != Errante.State.DEFEATED:
			n += 1
	return n


func _on_phase(phase: DayClock.Phase) -> void:
	match phase:
		DayClock.Phase.DUSK:
			message.emit(tr("O sol está baixando. Acenda as luzes antes de escurecer."))
		DayClock.Phase.NIGHT:
			_start()
		DayClock.Phase.DAWN:
			_end()


func _start() -> void:
	if night_active:
		return
	night_active = true
	var day: int = _cycle.day() if _cycle != null else 1
	var count: int = count_for_day(day)
	var spawns: Array[Node] = _world.find_children("NightSpawn*", "Marker3D", false, false)
	var points: Array[Vector3] = _patrol_points()
	if spawns.is_empty() or creature_scene == null:
		return
	for i in count:
		var c := creature_scene.instantiate() as Errante
		_world.add_child(c)
		var spawn: Vector3 = (spawns[i % spawns.size()] as Marker3D).global_position
		# rotate the patrol loop per creature so they do not walk in lockstep
		var pts: Array[Vector3] = points.duplicate()
		for _k in i:
			if not pts.is_empty():
				pts.push_back(pts.pop_front())
		c.activate(spawn, pts)
		creatures.append(c)
	night_started.emit(count)
	message.emit(tr("Anoiteceu. Algo se move lá fora."))


func _patrol_points() -> Array[Vector3]:
	var points: Array[Vector3] = []
	for p in _world.find_children("Patrol*", "Marker3D", false, false):
		points.append((p as Marker3D).global_position)
	return points


## Persistence: replaces every creature with the saved ones (already validated by GameState).
func restore(active: bool, entries: Array) -> void:
	for n in get_tree().get_nodes_in_group(&"creature"):
		n.remove_from_group(&"creature")
		n.remove_from_group(&"noise_listeners")
		n.queue_free()
	creatures.clear()
	night_active = active
	var points: Array[Vector3] = _patrol_points()
	for e: Dictionary in entries:
		var c := creature_scene.instantiate() as Errante
		_world.add_child(c)
		var pos: Array = e["pos"]
		c.activate(Vector3(pos[0], pos[1], pos[2]), points)
		c.health = float(e["health"])
		c.rotation.y = float(e["yaw"])
		creatures.append(c)


func _end() -> void:
	if not night_active:
		return
	night_active = false
	for c in creatures:
		if is_instance_valid(c):
			c.dismiss()
	creatures.clear()
	night_ended.emit()
	message.emit(tr("Amanheceu. As sombras recuaram."))


func _on_player_died() -> void:
	for c in creatures:
		if is_instance_valid(c) and c.state != Errante.State.DEFEATED:
			c.dismiss()
