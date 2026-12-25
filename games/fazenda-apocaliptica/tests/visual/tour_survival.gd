extends SceneTree
## Scripted tour of the V001.3 loop for Movie Maker frames: HUD vitals, garden cycle, inventory menu.
##   xvfb-run -a godot --path . --rendering-driver opengl3 --write-movie out/f.png --fixed-fps 30 \
##     --quit-after 230 -s res://tests/visual/tour_survival.gd

var _main: Node3D
var _player: Node
var _frame: int = 0


func _initialize() -> void:
	_main = (load("res://scenes/bootstrap/main.tscn") as PackedScene).instantiate() as Node3D
	root.add_child(_main)


func _action(a: StringName) -> void:
	var ev := InputEventAction.new()
	ev.action = a
	ev.pressed = true
	Input.parse_input_event(ev)


func _give(id: String, n: int) -> void:
	var inv: Object = _player.get("inventory")
	inv.call("add", load("res://resources/items/%s.tres" % id), n)


func _process(_delta: float) -> bool:
	_frame += 1
	if _player == null:
		_player = _main.get("player") as Node
		return false
	var marker: Vector3 = ((_main.get("world") as Node3D).get_node("GardenApproach") as Marker3D).global_position
	match _frame:
		10:
			_give("hoe", 1)
			_give("watering_can", 1)
			_give("corn_seed", 3)
			_give("ration", 2)
			_give("wood_log", 3)
			_player.call("teleport", marker, PI)
			_player.call("look", Vector2(0.0, 0.98))
			_player.get("vitals").set("food", 62.0)
			_player.get("vitals").set("health", 78.0)
		30, 40, 50:
			_action(&"interact")  # till, plant, water
		60:
			(root.get_node("/root/GameClock") as Node).call("advance", 60.0)
		85:
			(root.get_node("/root/GameClock") as Node).call("advance", 100.0)
		95:
			_action(&"interact")  # water again
		105:
			(root.get_node("/root/GameClock") as Node).call("advance", 60.0)
		125:
			_action(&"interact")  # harvest
		145:
			_action(&"inventory")
		165:
			(_main.get_node("InventoryMenu").get("slot_buttons")[0] as Button).pressed.emit()
	return false
