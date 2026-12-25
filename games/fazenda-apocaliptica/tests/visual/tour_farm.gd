extends SceneTree
## Scripted tour of the farm (V001.2) for Movie Maker frames: walk, door prompt, open door, enter, barn, pickup.
##   xvfb-run -a godot --path . --rendering-driver opengl3 --write-movie out/f.png --fixed-fps 30 \
##     --quit-after 400 -s res://tests/visual/tour_farm.gd

var _main: Node3D
var _player: Node
var _frame: int = 0


func _initialize() -> void:
	_main = (load("res://scenes/bootstrap/main.tscn") as PackedScene).instantiate() as Node3D
	root.add_child(_main)


func _marker(n: String) -> Vector3:
	return ((_main.get("world") as Node3D).get_node(n) as Marker3D).global_position


func _stand(marker: String, pitch_down: float = 0.0, yaw: float = 0.0) -> void:
	_player.call("teleport", _marker(marker), yaw)
	if pitch_down != 0.0:
		_player.call("look", Vector2(0.0, pitch_down))


func _interact() -> void:
	var ev := InputEventAction.new()
	ev.action = &"interact"
	ev.pressed = true
	Input.parse_input_event(ev)


func _process(_delta: float) -> bool:
	_frame += 1
	if _player == null:
		_player = _main.get("player") as Node
		return false
	match _frame:
		20:
			Input.action_press(&"move_forward")
		70:
			Input.action_release(&"move_forward")
		80:
			_stand("HouseDoorApproach")
		115:
			_interact()
		150:
			Input.action_press(&"move_forward")
		235:
			Input.action_release(&"move_forward")
			_player.call("look", Vector2(PI, 0.0))
		265:
			_stand("BarnLeftApproach")
		270:
			_interact()
		275:
			_stand("BarnRightApproach")
		280:
			_interact()
		330:
			_stand("BarnLeftApproach", 0.0, -0.3)
		350:
			_stand("Log01Approach", 0.9)
		375:
			_interact()
		410:
			_player.call("teleport", Vector3(-26.0, 0.05, 4.0), 1.2)
	return false
