class_name PauseMenu
extends CanvasLayer
## Esc toggles pause (tree paused) and shows the minimal settings panel.
## Runs with PROCESS_MODE_ALWAYS so it keeps receiving input while the tree is paused.

var _panel: PanelContainer
var _syncing: bool = false
var _sens_slider: HSlider
var _fov_slider: HSlider
var _invert_box: CheckBox
var _sens_label: Label
var _fov_label: Label


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	layer = 20
	_build_ui()
	visible = false


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed(&"pause"):
		set_open(not visible)
		get_viewport().set_input_as_handled()


func set_open(open: bool) -> void:
	if open == visible:
		return
	visible = open
	get_tree().paused = open
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE if open else Input.MOUSE_MODE_CAPTURED
	if open:
		_sync_from_settings()


func _build_ui() -> void:
	var dim := ColorRect.new()
	dim.color = Color(0, 0, 0, 0.55)
	dim.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(dim)

	_panel = PanelContainer.new()
	_panel.set_anchors_preset(Control.PRESET_CENTER)
	_panel.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_panel.grow_vertical = Control.GROW_DIRECTION_BOTH
	_panel.custom_minimum_size = Vector2(380, 0)
	add_child(_panel)
	var margin := MarginContainer.new()
	for side: String in ["left", "right", "top", "bottom"]:
		margin.add_theme_constant_override("margin_" + side, 18)
	_panel.add_child(margin)
	var box := VBoxContainer.new()
	box.add_theme_constant_override("separation", 10)
	margin.add_child(box)

	var title := Label.new()
	title.text = tr("Pausado")
	title.add_theme_font_size_override("font_size", 24)
	box.add_child(title)

	_sens_label = Label.new()
	box.add_child(_sens_label)
	_sens_slider = _make_slider(box, &"sensitivity_scale", 0.05)
	_fov_label = Label.new()
	box.add_child(_fov_label)
	_fov_slider = _make_slider(box, &"fov", 1.0)

	_invert_box = CheckBox.new()
	_invert_box.text = tr("Inverter eixo Y")
	_invert_box.toggled.connect(func(on: bool) -> void:
		if not _syncing:
			Settings.set_value(&"invert_y", on))
	box.add_child(_invert_box)

	var resume := Button.new()
	resume.text = tr("Continuar")
	resume.pressed.connect(func() -> void: set_open(false))
	box.add_child(resume)
	var quit := Button.new()
	quit.text = tr("Sair do jogo")
	quit.pressed.connect(func() -> void: get_tree().quit())
	box.add_child(quit)


func _make_slider(parent: Control, key: StringName, step: float) -> HSlider:
	var def: Array = Settings.DEFS[key]
	var s := HSlider.new()
	s.min_value = float(def[1])
	s.max_value = float(def[2])
	s.step = step
	s.value_changed.connect(func(v: float) -> void:
		if not _syncing:
			Settings.set_value(key, v)
			_update_labels())
	parent.add_child(s)
	return s


func _sync_from_settings() -> void:
	_syncing = true
	_sens_slider.value = Settings.sensitivity_scale
	_fov_slider.value = Settings.fov
	_invert_box.button_pressed = Settings.invert_y
	_syncing = false
	_update_labels()


func _update_labels() -> void:
	_sens_label.text = tr("Sensibilidade do mouse: %.2fx") % Settings.sensitivity_scale
	_fov_label.text = tr("Campo de visão: %d°") % int(Settings.fov)
