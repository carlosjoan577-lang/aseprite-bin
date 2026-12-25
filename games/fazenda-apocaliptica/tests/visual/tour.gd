extends SceneTree
## Scripted camera/input tour for Movie Maker frames (graphical validation, not an assertion test):
##   xvfb-run -a godot --path . --rendering-driver opengl3 --write-movie out/f.png --fixed-fps 30 \
##     --quit-after 330 -s res://tests/visual/tour.gd
## Drives the real input actions, mouse-motion events and the pause menu.

var _main: Node3D
var _player: Node
var _frame: int = 0


func _initialize() -> void:
	_main = (load("res://scenes/bootstrap/main.tscn") as PackedScene).instantiate() as Node3D
	_main.set("world_scene", load("res://scenes/world/test_area.tscn"))
	root.add_child(_main)
	_player = _main.get("player") as Node


func _process(_delta: float) -> bool:
	_frame += 1
	if _player == null:
		_player = _main.get("player") as Node
	if _frame % 30 == 0 and _player != null:
		print("TOUR f=%d pos=%s yaw=%.2f pitch=%.2f mouse_mode=%d" % [_frame, _player.global_position.snapped(Vector3(0.01, 0.01, 0.01)), _player.rotation.y, _player.call("pitch"), Input.mouse_mode])
	match _frame:
		20:
			Input.action_press(&"move_forward")
		70:
			_mouse(Vector2(300, 0))  # look right (needs captured mouse)
		95:
			Input.action_release(&"move_forward")
			_mouse(Vector2(-120, 20))
			Input.action_press(&"move_forward")
			Input.action_press(&"sprint")
		140:
			Input.action_press(&"jump")
		145:
			Input.action_release(&"jump")
		190:
			Input.action_release(&"sprint")
			Input.action_release(&"move_forward")
			_player.call("look", Vector2(-0.9, 0.0))
		220:
			_key_event(&"pause")
		300:
			_key_event(&"pause")
	return false


func _mouse(rel: Vector2) -> void:
	var ev := InputEventMouseMotion.new()
	ev.relative = rel
	Input.parse_input_event(ev)


func _key_event(action: StringName) -> void:
	var ev := InputEventAction.new()
	ev.action = action
	ev.pressed = true
	Input.parse_input_event(ev)
