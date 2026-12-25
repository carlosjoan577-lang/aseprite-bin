class_name PauseMenu
extends CanvasLayer
## Esc toggles pause (tree paused): settings, save, load and back to the title.
## Runs with PROCESS_MODE_ALWAYS so it keeps receiving input while the tree is paused.

signal save_requested
signal load_requested
signal title_requested

var _panel: PanelContainer
var _settings: SettingsPanel
var _status: Label
var _load_button: Button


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
		_settings.sync()
		_status.text = ""
		_load_button.disabled = not SaveFile.exists("slot1")


func show_status(text: String) -> void:
	_status.text = text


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
	_settings = SettingsPanel.new()
	box.add_child(_settings)

	var resume := _button(box, tr("Continuar"), func() -> void: set_open(false))
	resume.grab_focus()
	_button(box, tr("Salvar (F5)"), func() -> void: save_requested.emit())
	_load_button = _button(box, tr("Carregar (F9)"), func() -> void: load_requested.emit())
	_status = Label.new()
	_status.add_theme_color_override("font_color", Color(1.0, 0.92, 0.7))
	box.add_child(_status)
	_button(box, tr("Voltar ao título"), func() -> void: title_requested.emit())
	_button(box, tr("Sair do jogo"), func() -> void: get_tree().quit())


func _button(parent: Control, text: String, on_press: Callable) -> Button:
	var b := Button.new()
	b.text = text
	b.pressed.connect(on_press)
	UiSfx.hook(b)
	parent.add_child(b)
	return b
