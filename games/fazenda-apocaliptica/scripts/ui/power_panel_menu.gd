class_name PowerPanelMenu
extends CanvasLayer
## Power panel screen: supply/demand, generators (fuel, load), batteries, breakers. Read-only, pauses the game.

var open_flag: bool = false
var _label: Label
var _device: PowerDevice


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	layer = 16
	add_to_group(&"power_panel_menu")
	var dim := ColorRect.new()
	dim.color = Color(0, 0, 0, 0.6)
	dim.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(dim)
	var center := CenterContainer.new()
	center.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(center)
	var panel := PanelContainer.new()
	center.add_child(panel)
	_label = Label.new()
	_label.custom_minimum_size = Vector2(460, 220)
	panel.add_child(_label)
	visible = false


func open(device: PowerDevice, _actor: Node3D) -> void:
	_device = device
	open_flag = true
	visible = true
	get_tree().paused = true
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	refresh()


func close() -> void:
	if not open_flag:
		return
	open_flag = false
	visible = false
	get_tree().paused = false
	Input.mouse_mode = Input.MOUSE_MODE_CAPTURED


func _unhandled_input(event: InputEvent) -> void:
	if open_flag and (event.is_action_pressed(&"pause") or event.is_action_pressed(&"interact") or event.is_action_pressed(&"inventory")):
		close()
		get_viewport().set_input_as_handled()


func refresh() -> void:
	if _device != null and is_instance_valid(_device) and _device.manager != null:
		_label.text = text_for(PowerReport.build(_device.manager, _device.name))


static func text_for(r: Dictionary) -> String:
	var lines: PackedStringArray = ["PAINEL DE ENERGIA", ""]
	lines.append("Oferta %d W   |   Demanda %d W   |   Luzes %d" % [int(r["supply"]), int(r["demand"]), int(r["consumers"])])
	if r["overload"]:
		lines.append("SOBRECARGA: reduza a demanda ou adicione geração.")
	for g: Dictionary in r["generators"]:
		lines.append("Gerador: %s  combustível %.1f/%.0f L  %d W  integridade %d%%" % [("ligado" if g["running"] else "parado"), g["fuel"], g["capacity"], int(g["watts"]), int(g["health"] * 100.0)])
	for b: Dictionary in r["batteries"]:
		var flow: float = b["flow"]
		lines.append("Bateria: %d%%  %s" % [int(b["ratio"] * 100.0), ("carregando" if flow > 0.5 else ("descarregando" if flow < -0.5 else "estável"))])
	for c: Dictionary in r["breakers"]:
		lines.append("Disjuntor: %s" % ("DESARMADO" if c["tripped"] else ("ligado" if c["closed"] else "desligado")))
	lines.append("")
	lines.append("Esc fecha.")
	return "\n".join(lines)
