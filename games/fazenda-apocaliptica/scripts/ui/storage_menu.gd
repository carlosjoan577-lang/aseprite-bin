class_name StorageMenu
extends CanvasLayer
## Two-column container screen: click a slot to move its whole stack to the other side (pauses the game).

const COLUMNS: int = 5

var _chest: StorageChest
var _player: Player
var _title: Label
var _mine: GridContainer
var _theirs: GridContainer
var _msg: Label
var open_flag: bool = false


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	layer = 16
	add_to_group(&"storage_menu")
	var dim := ColorRect.new()
	dim.color = Color(0, 0, 0, 0.6)
	dim.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(dim)
	var center := CenterContainer.new()
	center.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(center)
	var panel := PanelContainer.new()
	center.add_child(panel)
	var box := VBoxContainer.new()
	panel.add_child(box)
	_title = Label.new()
	_title.add_theme_font_size_override("font_size", 22)
	box.add_child(_title)
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 28)
	box.add_child(row)
	for side in 2:
		var col := VBoxContainer.new()
		row.add_child(col)
		var cap := Label.new()
		cap.text = tr("Mochila") if side == 0 else tr("Baú")
		col.add_child(cap)
		var grid := GridContainer.new()
		grid.columns = COLUMNS
		col.add_child(grid)
		if side == 0:
			_mine = grid
		else:
			_theirs = grid
	_msg = Label.new()
	_msg.text = tr("Clique em um espaço para mandar a pilha para o outro lado. Esc fecha.")
	_msg.add_theme_font_size_override("font_size", 12)
	box.add_child(_msg)
	visible = false


func open(chest: StorageChest, player: Player) -> void:
	_chest = chest
	_player = player
	_title.text = tr(chest.title)
	open_flag = true
	visible = true
	get_tree().paused = true
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	_rebuild()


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


## Moves the whole stack in `slot` of `from` into `to`. Returns how many items moved.
static func transfer(from: Inventory, slot: int, to: Inventory) -> int:
	var item: ItemDef = from.get_item(slot)
	if item == null:
		return 0
	var n: int = from.get_count(slot)
	var accepted: int = mini(n, to.free_space_for(item))
	if accepted <= 0:
		return 0
	to.add(item, accepted)
	from.remove_from_slot(slot, accepted)
	return accepted


func _on_slot(from_player: bool, slot: int) -> void:
	var moved: int = StorageMenu.transfer(_player.inventory, slot, _chest.inventory) if from_player else StorageMenu.transfer(_chest.inventory, slot, _player.inventory)
	Sfx.play("ui_click" if moved > 0 else "deny", -4.0)
	_rebuild()


func _rebuild() -> void:
	_fill(_mine, _player.inventory, true)
	_fill(_theirs, _chest.inventory, false)
	var first := _mine.get_child(0) as Button if _mine.get_child_count() > 0 else null
	if first != null:
		first.grab_focus.call_deferred()


func _fill(grid: GridContainer, inv: Inventory, mine: bool) -> void:
	for c in grid.get_children():
		grid.remove_child(c)
		c.queue_free()
	for i in inv.slot_count():
		var b := Button.new()
		b.custom_minimum_size = Vector2(92, 56)
		b.clip_text = true
		b.add_theme_font_size_override("font_size", 12)
		var it: ItemDef = inv.get_item(i)
		b.text = "" if it == null else "%s\nx%d" % [it.display_name, inv.get_count(i)]
		b.pressed.connect(_on_slot.bind(mine, i))
		grid.add_child(b)
