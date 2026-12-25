extends SceneTree
## Scripted tour of the V001.4 build mode: ghost (valid/invalid), generator, cables, lamps lit by the grid.
##   xvfb-run -a godot --path . --rendering-driver opengl3 --write-movie out/f.png --fixed-fps 30 \
##     --quit-after 150 -s res://tests/visual/tour_build.gd

var _main: Node3D
var _player: Node
var _builder: Node
var _mgr: Node
var _frame: int = 0
var _gen: Node
var _lamps: Array[Node] = []


func _initialize() -> void:
	_main = (load("res://scenes/bootstrap/main.tscn") as PackedScene).instantiate() as Node3D
	root.add_child(_main)


func _give(id: String, n: int) -> void:
	(_player.get("inventory") as Object).call("add", load("res://resources/items/%s.tres" % id), n)


func _at(x: float, z: float) -> Transform3D:
	return Transform3D(Basis(), Vector3(x, 0.0, z))


func _process(_delta: float) -> bool:
	_frame += 1
	if _player == null:
		_player = _main.get("player") as Node
		return false
	match _frame:
		5:
			_builder = _player.get_node("Builder")
			_mgr = (_main.get("world") as Node).get_node("BuildManager")
			_give("plank", 30)
			_give("scrap_metal", 30)
			_give("fuel_can", 2)
			_player.call("teleport", Vector3(15.0, 0.05, 22.0), 0.0)
			_player.call("look", Vector2(0.0, 0.55))
		10:
			_builder.call("set_active", true)  # platform ghost, green
		30:
			_builder.call("select_named", &"generator")  # generator ghost
		40:
			_builder.call("confirm")
		45:
			_gen = (_mgr.call("place", _mgr.catalog.find(&"lamp_post"), _at(11.5, 19.0), _player) as Object).get("payload")
			_lamps.append(_gen)
			_lamps.append((_mgr.call("place", _mgr.catalog.find(&"lamp_post"), _at(18.5, 19.5), _player) as Object).get("payload"))
			_lamps.append((_mgr.call("place", _mgr.catalog.find(&"lamp_post"), _at(15.0, 16.0), _player) as Object).get("payload"))
		55:
			var generator: Node = null
			for id in _mgr.structures:
				if _mgr.structures[id].get_script().get_global_name() == &"Generator":
					generator = _mgr.structures[id]
			_gen = generator
			for l in _lamps:
				_mgr.call("toggle_cable", _gen, l, _player)
		70:
			_gen.call("refuel", 10.0)
			_gen.call("start")
			_mgr.call("refresh")
		100:
			_builder.call("select_named", &"wooden_wall")  # wall ghost, overlapping the generator -> red
			_player.call("look", Vector2(0.0, 0.2))
		120:
			_builder.call("set_active", false)
	return false
