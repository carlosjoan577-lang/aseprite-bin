class_name Hud
extends CanvasLayer
## Minimal HUD: crosshair, control hints and an F3 debug readout (FPS, position, speed).

var _debug_label: Label
var _prompt_label: Label
var _toast_label: Label
var _toast_time: float = 0.0
var _player: Player
var _interactor: PlayerInteractor
var _vitals: PlayerVitals
var _builder: BuildController
var _build_label: Label
var _clock_label: Label
var _cross: ColorRect
var _tip_label: Label
var _tip_time: float = 0.0
var _flash: ColorRect
var _last_health: float = -1.0
var _flash_alpha: float = 0.0
var _cycle: DayCycle
var _bars: Dictionary = {}


func _ready() -> void:
	layer = 10
	if get_parent() != null and get_parent().has_signal(&"notice"):
		get_parent().connect(&"notice", _toast)
	var cross := ColorRect.new()
	_cross = cross
	cross.color = Color(1, 1, 1, 0.75)
	cross.set_anchors_preset(Control.PRESET_CENTER)
	cross.offset_left = -2.0
	cross.offset_top = -2.0
	cross.offset_right = 2.0
	cross.offset_bottom = 2.0
	cross.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(cross)

	var hint := Label.new()
	hint.text = tr("WASD mover  |  Shift correr  |  Espaço pular  |  E interagir  |  Tab inventário  |  B construir  |  Botão esq. atacar  |  Esc pausa  |  F3 debug")
	hint.add_theme_font_size_override("font_size", 14)
	hint.add_theme_color_override("font_color", Color(1, 1, 1, 0.65))
	hint.add_theme_color_override("font_shadow_color", Color(0, 0, 0, 0.8))
	hint.set_anchors_preset(Control.PRESET_CENTER_BOTTOM)
	hint.grow_horizontal = Control.GROW_DIRECTION_BOTH
	hint.grow_vertical = Control.GROW_DIRECTION_BEGIN
	hint.offset_bottom = -12.0
	hint.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(hint)

	var box := VBoxContainer.new()
	box.position = Vector2(14, 0)
	box.set_anchors_preset(Control.PRESET_BOTTOM_LEFT)
	box.grow_vertical = Control.GROW_DIRECTION_BEGIN
	box.offset_left = 14.0
	box.offset_bottom = -40.0
	box.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(box)
	for spec: Array in [["health", "Saúde", Color(0.75, 0.2, 0.2)], ["stamina", "Fôlego", Color(0.85, 0.75, 0.25)], ["food", "Fome", Color(0.35, 0.6, 0.25)], ["water", "Água", Color(0.3, 0.55, 0.85)]]:
		var bar := StatBar.new()
		bar.fill_color = spec[2]
		bar.caption = tr(spec[1])
		box.add_child(bar)
		_bars[spec[0]] = bar

	_clock_label = Label.new()
	_clock_label.add_theme_font_size_override("font_size", 18)
	_clock_label.add_theme_color_override("font_shadow_color", Color(0, 0, 0, 0.9))
	_clock_label.set_anchors_preset(Control.PRESET_TOP_RIGHT)
	_clock_label.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	_clock_label.offset_top = 10.0
	_clock_label.offset_right = -16.0
	_clock_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_clock_label)
	_flash = ColorRect.new()
	_flash.color = Color(0.8, 0.0, 0.0, 0.0)
	_flash.set_anchors_preset(Control.PRESET_FULL_RECT)
	_flash.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_flash)

	_tip_label = Label.new()
	_tip_label.add_theme_font_size_override("font_size", 15)
	_tip_label.add_theme_stylebox_override("normal", _label_box(Color(0.07, 0.06, 0.05, 0.85), Color(0.9, 0.55, 0.3)))
	_tip_label.set_anchors_preset(Control.PRESET_TOP_LEFT)
	_tip_label.position = Vector2(14, 12)
	_tip_label.custom_minimum_size = Vector2(0, 0)
	_tip_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_tip_label.size = Vector2(380, 10)
	_tip_label.visible = false
	_tip_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_tip_label)
	if get_parent() != null and get_parent().has_signal(&"tip"):
		get_parent().connect(&"tip", show_tip)
	_clock_label.add_theme_stylebox_override("normal", _label_box(Color(0.07, 0.06, 0.05, 0.75), Color(0.55, 0.32, 0.17)))

	_build_label = _make_center_label(-340.0)
	_build_label.add_theme_color_override("font_color", Color(0.7, 0.95, 0.7))
	_prompt_label = _make_center_label(40.0)
	_toast_label = _make_center_label(86.0)
	_toast_label.add_theme_color_override("font_color", Color(1.0, 0.92, 0.7, 1.0))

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


func show_tip(text: String) -> void:
	_tip_label.text = text
	_tip_label.size = Vector2(380, 10)
	_tip_label.visible = true
	_tip_time = 9.0


static func _label_box(bg: Color, border: Color) -> StyleBoxFlat:
	var b := StyleBoxFlat.new()
	b.bg_color = bg
	b.border_color = border
	b.set_border_width_all(1)
	b.set_corner_radius_all(2)
	b.content_margin_left = 10.0
	b.content_margin_right = 10.0
	b.content_margin_top = 4.0
	b.content_margin_bottom = 4.0
	return b


func _make_center_label(offset_y: float) -> Label:
	var label := Label.new()
	label.add_theme_font_size_override("font_size", 18)
	label.add_theme_color_override("font_shadow_color", Color(0, 0, 0, 0.9))
	label.set_anchors_preset(Control.PRESET_CENTER)
	label.grow_horizontal = Control.GROW_DIRECTION_BOTH
	label.offset_top = offset_y
	label.offset_bottom = offset_y + 24.0
	label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(label)
	return label


static func key_label(action: StringName) -> String:
	for ev: InputEvent in InputMap.action_get_events(action):
		if ev is InputEventKey:
			return (ev as InputEventKey).as_text_physical_keycode()
	return "?"


func _toast(text: String) -> void:
	_toast_label.text = text
	_toast_time = 3.5


func _on_food_state(state: StringName) -> void:
	if state == &"hungry":
		_toast(tr("Você está com fome."))
	elif state == &"starving":
		_toast(tr("Você está faminto. Sua saúde está caindo."))


func _on_exhausted(exhausted: bool) -> void:
	if exhausted:
		_toast(tr("Sem fôlego."))


func _on_died() -> void:
	_toast(tr("Você apagou e acordou na entrada da fazenda."))


func _on_interacted(_target: Interactable, result: InteractResult) -> void:
	if not result.message.is_empty():
		_toast_label.text = result.message
		_toast_time = 3.5


func _process(delta: float) -> void:
	if _player == null:
		var owner_main: Node = get_parent()
		_player = (owner_main.get("player") if owner_main != null else null) as Player
		if _player == null:
			_player = get_tree().get_first_node_in_group(&"player") as Player
		if _player == null:
			return
		_interactor = _player.get_node("Interactor") as PlayerInteractor
		_interactor.interacted.connect(_on_interacted)
		_vitals = _player.vitals
		_builder = _player.get_node("Builder") as BuildController
		_builder.message.connect(_toast)
		_vitals.food_state_changed.connect(_on_food_state)
		_vitals.exhausted_changed.connect(_on_exhausted)
		_vitals.died.connect(_on_died)
	if _cycle == null:
		_cycle = get_tree().get_first_node_in_group(&"day_cycle") as DayCycle
		var director := get_tree().get_first_node_in_group(&"night_director") as NightDirector
		if director != null:
			director.message.connect(_toast)
	if _cycle != null:
		var wx := get_tree().get_first_node_in_group(&"weather") as WeatherSystem
		_clock_label.text = "%s   %s   %s%s" % [Calendar.label(_cycle.day()), DayClock.format_hour(_cycle.hour()), DayClock.phase_name(_cycle.phase), "" if wx == null else "   " + tr(wx.label())]
	_tip_time -= delta
	if _tip_time <= 0.0:
		_tip_label.visible = false
	if _interactor != null:
		var focused: bool = _interactor.focus != null
		_cross.color = Color(1.0, 0.7, 0.35, 0.95) if focused else Color(1, 1, 1, 0.7)
		var r: float = 3.5 if focused else 2.0
		_cross.offset_left = -r
		_cross.offset_top = -r
		_cross.offset_right = r
		_cross.offset_bottom = r
	_flash_alpha = maxf(_flash_alpha - delta * 1.6, 0.0)
	_flash.color.a = _flash_alpha
	if _vitals != null:
		if _last_health >= 0.0 and _vitals.health < _last_health - 0.01 and not _vitals.dead:
			_flash_alpha = 0.45
		_last_health = _vitals.health
		(_bars["health"] as StatBar).ratio = _vitals.health / _vitals.config.max_health
		(_bars["stamina"] as StatBar).ratio = _vitals.stamina / _vitals.config.max_stamina
		(_bars["food"] as StatBar).ratio = _vitals.food / _vitals.config.max_food
		var plr: Player = _player
		var has_can: bool = plr != null and plr.inventory.has(&"watering_can")
		(_bars["water"] as StatBar).visible = has_can
		if has_can:
			(_bars["water"] as StatBar).ratio = float(plr.water) / float(Player.WATER_MAX)
			(_bars["water"] as StatBar).caption = "%s %d/%d" % [tr("Água"), plr.water, Player.WATER_MAX]
	_build_label.text = _builder.status_text()
	var prompt: String = _interactor.prompt()
	if prompt.is_empty():
		_prompt_label.text = ""
	elif _interactor.prompt_is_blocked():
		_prompt_label.text = prompt
		_prompt_label.modulate = Color(1, 1, 1, 0.55)
	else:
		_prompt_label.text = "[%s] %s" % [key_label(&"interact"), prompt]
		_prompt_label.modulate = Color.WHITE
	_toast_time = maxf(_toast_time - delta, 0.0)
	if _toast_time <= 0.0:
		_toast_label.text = ""
	if not _debug_label.visible:
		return
	var p: Vector3 = _player.global_position
	var horizontal_speed: float = Vector2(_player.velocity.x, _player.velocity.z).length()
	_debug_label.text = "Fazenda Apocalíptica v%s\nFPS %d\nPos %.2f %.2f %.2f\nVel %.2f m/s  chão=%s  correndo=%s" % [
		ProjectSettings.get_setting("application/config/version"), Engine.get_frames_per_second(),
		p.x, p.y, p.z, horizontal_speed, _player.is_on_floor(), _player.is_sprinting]
