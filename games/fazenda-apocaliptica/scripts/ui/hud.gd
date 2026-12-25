class_name Hud
extends CanvasLayer
## Minimal HUD: crosshair, control hints and an F3 debug readout (FPS, position, speed).

var _debug_label: Label
var _player: Player


func _ready() -> void:
	layer = 10
	var cross := ColorRect.new()
	cross.color = Color(1, 1, 1, 0.75)
	cross.set_anchors_preset(Control.PRESET_CENTER)
	cross.offset_left = -2.0
	cross.offset_top = -2.0
	cross.offset_right = 2.0
	cross.offset_bottom = 2.0
	cross.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(cross)

	var hint := Label.new()
	hint.text = tr("WASD mover  |  Shift correr  |  Espaço pular  |  Esc pausa  |  F3 debug")
	hint.add_theme_font_size_override("font_size", 14)
	hint.add_theme_color_override("font_color", Color(1, 1, 1, 0.65))
	hint.add_theme_color_override("font_shadow_color", Color(0, 0, 0, 0.8))
	hint.set_anchors_preset(Control.PRESET_CENTER_BOTTOM)
	hint.grow_horizontal = Control.GROW_DIRECTION_BOTH
	hint.grow_vertical = Control.GROW_DIRECTION_BEGIN
	hint.offset_bottom = -12.0
	hint.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(hint)

	_debug_label = Label.new()
	_debug_label.position = Vector2(12, 8)
	_debug_label.add_theme_font_size_override("font_size", 14)
	_debug_label.add_theme_color_override("font_shadow_color", Color(0, 0, 0, 0.9))
	_debug_label.visible = false
	_debug_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_debug_label)


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed(&"toggle_debug"):
		_debug_label.visible = not _debug_label.visible


func _process(_delta: float) -> void:
	if not _debug_label.visible:
		return
	if _player == null:
		_player = get_tree().get_first_node_in_group(&"player") as Player
		if _player == null:
			return
	var p: Vector3 = _player.global_position
	var horizontal_speed: float = Vector2(_player.velocity.x, _player.velocity.z).length()
	_debug_label.text = "Fazenda Apocalíptica v%s\nFPS %d\nPos %.2f %.2f %.2f\nVel %.2f m/s  chão=%s  correndo=%s" % [
		ProjectSettings.get_setting("application/config/version"), Engine.get_frames_per_second(),
		p.x, p.y, p.z, horizontal_speed, _player.is_on_floor(), _player.is_sprinting]
