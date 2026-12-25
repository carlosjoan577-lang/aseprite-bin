class_name Hud
extends CanvasLayer
## Labels, battery bar, VHS timestamp and the touch controls (joystick, drag-look, flashlight button).

signal flashlight_pressed
signal restart_pressed

var move_vec := Vector2.ZERO
var look_delta := Vector2.ZERO
var overlay_active := false
var touch_ui := false

var _objective := Label.new()
var _stamp := Label.new()
var _msg := Label.new()
var _sub := Label.new()
var _hint := Label.new()
var _batt_bg := ColorRect.new()
var _batt_fg := ColorRect.new()
var _pad := Control.new()
var _move_id := -1
var _look_id := -1
var _origin := Vector2.ZERO
var _stick := Vector2.ZERO
var _flash_on := true


func _ready() -> void:
	layer = 20
	touch_ui = DisplayServer.is_touchscreen_available()
	var root := Control.new()
	root.set_anchors_preset(Control.PRESET_FULL_RECT)
	root.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(root)

	_style(_objective, 10, Color(1, 0.85, 0.7))
	_objective.position = Vector2(8, 6)
	root.add_child(_objective)

	_style(_stamp, 10, Color(0.9, 0.9, 0.85))
	_stamp.position = Vector2(8, 22)
	root.add_child(_stamp)

	_batt_bg.color = Color(0, 0, 0, 0.6)
	_batt_bg.position = Vector2(8, 40)
	_batt_bg.size = Vector2(46, 6)
	root.add_child(_batt_bg)
	_batt_fg.color = Color(1, 0.85, 0.4)
	_batt_fg.position = Vector2(9, 41)
	_batt_fg.size = Vector2(44, 4)
	root.add_child(_batt_fg)

	for l in [_msg, _sub, _hint]:
		l.set_anchors_preset(Control.PRESET_FULL_RECT)
		l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		l.mouse_filter = Control.MOUSE_FILTER_IGNORE
		root.add_child(l)
	_style(_msg, 22, Color(1, 0.3, 0.25))
	_style(_sub, 10, Color(1, 0.9, 0.85))
	_style(_hint, 9, Color(0.85, 0.8, 0.8))
	_sub.offset_top = 36
	_hint.vertical_alignment = VERTICAL_ALIGNMENT_BOTTOM
	_hint.offset_bottom = -6

	_pad.set_anchors_preset(Control.PRESET_FULL_RECT)
	_pad.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_pad.draw.connect(_on_pad_draw)
	root.add_child(_pad)


func _style(l: Label, size: int, col: Color) -> void:
	l.add_theme_font_size_override("font_size", size)
	l.add_theme_color_override("font_color", col)
	l.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0.9))
	l.add_theme_constant_override("outline_size", 3)
	l.mouse_filter = Control.MOUSE_FILTER_IGNORE


func set_objective(text: String) -> void:
	_objective.text = text


func set_stamp(text: String) -> void:
	_stamp.text = text


func set_battery(v: float, flash_on: bool) -> void:
	_flash_on = flash_on
	_batt_fg.size.x = 44.0 * clampf(v, 0.0, 1.0)
	_batt_fg.color = Color(1, 0.85, 0.4) if v > 0.22 else Color(1, 0.25, 0.2)


func set_hint(text: String) -> void:
	_hint.text = text


func show_overlay(title: String, sub: String, col: Color) -> void:
	overlay_active = true
	_msg.text = title
	_msg.add_theme_color_override("font_color", col)
	_sub.text = sub
	_hint.text = ""


func flash_center(vp: Vector2) -> Vector2:
	return Vector2(vp.x - 34.0, vp.y - 38.0)


func _input(event: InputEvent) -> void:
	var vp := get_viewport().get_visible_rect().size
	if event is InputEventScreenTouch:
		var st := event as InputEventScreenTouch
		touch_ui = true
		if st.pressed:
			if overlay_active:
				restart_pressed.emit()
				return
			if st.position.distance_to(flash_center(vp)) < 26.0:
				flashlight_pressed.emit()
				return
			if st.position.x < vp.x * 0.45 and _move_id == -1:
				_move_id = st.index
				_origin = st.position
				_stick = st.position
			elif _look_id == -1:
				_look_id = st.index
		else:
			if st.index == _move_id:
				_move_id = -1
				move_vec = Vector2.ZERO
			elif st.index == _look_id:
				_look_id = -1
	elif event is InputEventScreenDrag:
		var sd := event as InputEventScreenDrag
		if sd.index == _move_id:
			_stick = sd.position
			move_vec = ((_stick - _origin) / 38.0).limit_length(1.0)
		elif sd.index == _look_id:
			look_delta += sd.relative


func _process(_delta: float) -> void:
	_pad.queue_redraw()


func _on_pad_draw() -> void:
	if not touch_ui:
		return
	var vp := get_viewport().get_visible_rect().size
	var fc := flash_center(vp)
	var col := Color(1, 0.9, 0.6, 0.55) if _flash_on else Color(1, 1, 1, 0.2)
	_pad.draw_circle(fc, 22.0, Color(0, 0, 0, 0.45))
	_pad.draw_arc(fc, 22.0, 0.0, TAU, 24, col, 2.0)
	_pad.draw_polyline(PackedVector2Array([fc + Vector2(-6, -5), fc + Vector2(6, -2), fc + Vector2(6, 2), fc + Vector2(-6, 5), fc + Vector2(-6, -5)]), col, 1.5)
	if _move_id != -1:
		_pad.draw_circle(_origin, 30.0, Color(1, 1, 1, 0.08))
		_pad.draw_arc(_origin, 30.0, 0.0, TAU, 24, Color(1, 1, 1, 0.3), 1.5)
		_pad.draw_circle(_origin + (_stick - _origin).limit_length(30.0), 11.0, Color(1, 1, 1, 0.35))
