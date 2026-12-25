class_name SettingsPanel
extends VBoxContainer
## Mouse sensitivity, field of view and Y inversion. Shared by the pause menu and the title screen.

var _syncing: bool = false
var _sens_slider: HSlider
var _fov_slider: HSlider
var _invert_box: CheckBox
var _sens_label: Label
var _fov_label: Label


func _init() -> void:
	add_theme_constant_override("separation", 8)
	_sens_label = Label.new()
	add_child(_sens_label)
	_sens_slider = _make_slider(&"sensitivity_scale", 0.05)
	_fov_label = Label.new()
	add_child(_fov_label)
	_fov_slider = _make_slider(&"fov", 1.0)
	_invert_box = CheckBox.new()
	_invert_box.text = tr("Inverter eixo Y")
	_invert_box.toggled.connect(func(on: bool) -> void:
		if not _syncing:
			Settings.set_value(&"invert_y", on))
	add_child(_invert_box)


func sync() -> void:
	_syncing = true
	_sens_slider.value = Settings.sensitivity_scale
	_fov_slider.value = Settings.fov
	_invert_box.button_pressed = Settings.invert_y
	_syncing = false
	_update_labels()


func _make_slider(key: StringName, step: float) -> HSlider:
	var def: Array = Settings.DEFS[key]
	var s := HSlider.new()
	s.min_value = float(def[1])
	s.max_value = float(def[2])
	s.step = step
	s.value_changed.connect(func(v: float) -> void:
		if not _syncing:
			Settings.set_value(key, v)
			_update_labels())
	add_child(s)
	return s


func _update_labels() -> void:
	_sens_label.text = tr("Sensibilidade do mouse: %.2fx") % Settings.sensitivity_scale
	_fov_label.text = tr("Campo de visão: %d°") % int(Settings.fov)
