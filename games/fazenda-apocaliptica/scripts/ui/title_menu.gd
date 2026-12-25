class_name TitleMenu
extends CanvasLayer
## Title screen: Continue (newest save), New game, Settings, Quit. Pure UI: emits signals.

signal continue_requested(slot: String)
signal new_game_requested

var _continue_button: Button
var _settings: SettingsPanel
var _main_box: VBoxContainer
var _settings_box: VBoxContainer
var _latest: String = ""


func _ready() -> void:
	layer = 30
	var bg := ColorRect.new()
	bg.color = Color(0.05, 0.04, 0.05)
	bg.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(bg)
	var center := CenterContainer.new()
	center.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(center)
	var holder := VBoxContainer.new()
	holder.add_theme_constant_override("separation", 16)
	center.add_child(holder)
	var title := Label.new()
	title.text = tr("FAZENDA APOCALÍPTICA")
	title.add_theme_font_size_override("font_size", 40)
	title.add_theme_color_override("font_color", Color(0.9, 0.55, 0.3))
	title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	holder.add_child(title)
	var sub := Label.new()
	sub.text = tr("versão %s  -  protótipo interno") % str(ProjectSettings.get_setting("application/config/version", "?"))
	sub.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	sub.add_theme_color_override("font_color", Color(1, 1, 1, 0.5))
	holder.add_child(sub)

	_main_box = VBoxContainer.new()
	_main_box.add_theme_constant_override("separation", 8)
	_main_box.custom_minimum_size = Vector2(300, 0)
	holder.add_child(_main_box)
	_continue_button = _button(_main_box, tr("Continuar"), func() -> void: continue_requested.emit(_latest))
	_button(_main_box, tr("Novo jogo"), func() -> void: new_game_requested.emit())
	_button(_main_box, tr("Configurações"), func() -> void: _show_settings(true))
	_button(_main_box, tr("Sair"), func() -> void: get_tree().quit())

	_settings_box = VBoxContainer.new()
	_settings_box.custom_minimum_size = Vector2(300, 0)
	_settings_box.visible = false
	holder.add_child(_settings_box)
	_settings = SettingsPanel.new()
	_settings_box.add_child(_settings)
	_button(_settings_box, tr("Voltar"), func() -> void: _show_settings(false))
	refresh()


## Re-reads the save list (call whenever the title becomes visible again).
func refresh() -> void:
	_latest = SaveFile.latest_slot()
	_continue_button.disabled = _latest.is_empty()
	_continue_button.text = tr("Continuar") if _latest.is_empty() else tr("Continuar  (%s)") % _describe(_latest)
	_show_settings(false)
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	(_continue_button if not _continue_button.disabled else _main_box.get_child(1)).grab_focus()


func _describe(slot: String) -> String:
	var r: Dictionary = SaveFile.read(slot)
	if not r["ok"]:
		return slot
	return "Dia %d, %s" % [int(r["meta"]["day"]), DayClock.format_hour(float(r["meta"]["hour"]))]


func _show_settings(on: bool) -> void:
	_main_box.visible = not on
	_settings_box.visible = on
	if on:
		_settings.sync()


func _button(parent: Control, text: String, on_press: Callable) -> Button:
	var b := Button.new()
	b.text = text
	b.pressed.connect(on_press)
	UiSfx.hook(b)
	parent.add_child(b)
	return b
