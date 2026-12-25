class_name InputSetup
extends RefCounted
## Registers the default input actions in code (keyboard/mouse + gamepad).
## Kept as data so remapping (V022) can replace single entries and persist them later.

const ACTIONS: Array[StringName] = [
	&"move_forward", &"move_back", &"move_left", &"move_right",
	&"sprint", &"jump", &"interact", &"inventory", &"build_mode", &"build_next", &"build_prev", &"build_rotate", &"build_confirm", &"build_cancel", &"attack", &"quick_save", &"quick_load", &"pause", &"toggle_debug", &"map",
	&"look_left", &"look_right", &"look_up", &"look_down",
]


static func register_defaults() -> void:
	_key(&"move_forward", KEY_W)
	_key(&"move_back", KEY_S)
	_key(&"move_left", KEY_A)
	_key(&"move_right", KEY_D)
	_key(&"sprint", KEY_SHIFT)
	_key(&"jump", KEY_SPACE)
	_key(&"interact", KEY_E)
	_key(&"inventory", KEY_TAB)
	_key(&"build_mode", KEY_B)
	_key(&"quick_save", KEY_F5)
	_key(&"quick_load", KEY_F9)
	_key(&"build_next", KEY_F)
	_key(&"build_prev", KEY_Q)
	_key(&"build_rotate", KEY_R)
	_mouse(&"build_confirm", MOUSE_BUTTON_LEFT)
	_mouse(&"build_cancel", MOUSE_BUTTON_RIGHT)
	_mouse(&"attack", MOUSE_BUTTON_LEFT)
	_mouse(&"build_next", MOUSE_BUTTON_WHEEL_DOWN)
	_mouse(&"build_prev", MOUSE_BUTTON_WHEEL_UP)
	_key(&"map", KEY_M)
	_key(&"pause", KEY_ESCAPE)
	_key(&"toggle_debug", KEY_F3)
	# Gamepad (Xbox layout): left stick moves, right stick looks.
	_axis(&"move_left", JOY_AXIS_LEFT_X, -1.0)
	_axis(&"move_right", JOY_AXIS_LEFT_X, 1.0)
	_axis(&"move_forward", JOY_AXIS_LEFT_Y, -1.0)
	_axis(&"move_back", JOY_AXIS_LEFT_Y, 1.0)
	_axis(&"look_left", JOY_AXIS_RIGHT_X, -1.0)
	_axis(&"look_right", JOY_AXIS_RIGHT_X, 1.0)
	_axis(&"look_up", JOY_AXIS_RIGHT_Y, -1.0)
	_axis(&"look_down", JOY_AXIS_RIGHT_Y, 1.0)
	_button(&"jump", JOY_BUTTON_A)
	_button(&"sprint", JOY_BUTTON_LEFT_STICK)
	_button(&"interact", JOY_BUTTON_X)
	_button(&"inventory", JOY_BUTTON_Y)
	_button(&"build_mode", JOY_BUTTON_DPAD_UP)
	_button(&"build_next", JOY_BUTTON_RIGHT_SHOULDER)
	_button(&"build_prev", JOY_BUTTON_LEFT_SHOULDER)
	_button(&"build_rotate", JOY_BUTTON_DPAD_RIGHT)
	_button(&"build_cancel", JOY_BUTTON_B)
	_axis(&"build_confirm", JOY_AXIS_TRIGGER_RIGHT, 1.0)
	_axis(&"attack", JOY_AXIS_TRIGGER_RIGHT, 1.0)
	_button(&"pause", JOY_BUTTON_START)
	_button(&"map", JOY_BUTTON_BACK)


static func _ensure(action: StringName) -> void:
	if not InputMap.has_action(action):
		InputMap.add_action(action, 0.2)


static func _key(action: StringName, keycode: Key) -> void:
	_ensure(action)
	var ev := InputEventKey.new()
	ev.physical_keycode = keycode
	InputMap.action_add_event(action, ev)


static func _mouse(action: StringName, button: MouseButton) -> void:
	_ensure(action)
	var ev := InputEventMouseButton.new()
	ev.button_index = button
	InputMap.action_add_event(action, ev)


static func _axis(action: StringName, axis: JoyAxis, value: float) -> void:
	_ensure(action)
	var ev := InputEventJoypadMotion.new()
	ev.axis = axis
	ev.axis_value = value
	InputMap.action_add_event(action, ev)


static func _button(action: StringName, button: JoyButton) -> void:
	_ensure(action)
	var ev := InputEventJoypadButton.new()
	ev.button_index = button
	InputMap.action_add_event(action, ev)
