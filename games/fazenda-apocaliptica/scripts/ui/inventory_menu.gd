class_name InventoryMenu
extends CanvasLayer
## Tab opens the inventory (pauses the tree, single-player): slot grid, move/merge/swap by selecting two
## slots, split, use, and the crafting list. All rules live in Inventory/Crafting/Player; this is only wiring.

const COLUMNS: int = 5

@export var recipe_book: RecipeBook = preload("res://resources/recipes/recipe_book.tres")

var slot_buttons: Array[Button] = []
var recipe_buttons: Array[Button] = []
var use_button: Button
var split_button: Button
var selected: int = -1

var _player: Player
var _inv: Inventory
var _details: Label
var _message: Label
var _grid: GridContainer
var _recipes_box: VBoxContainer


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	layer = 15
	_build_ui()
	visible = false


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed(&"inventory"):
		if visible or not get_tree().paused:
			set_open(not visible)
			get_viewport().set_input_as_handled()
	elif visible and event.is_action_pressed(&"pause"):
		set_open(false)
		get_viewport().set_input_as_handled()


func set_open(open: bool) -> void:
	if open == visible:
		return
	if open:
		_player = get_tree().get_first_node_in_group(&"player") as Player
		if _player == null:
			return
		_inv = _player.inventory
		if not _inv.changed.is_connected(_refresh):
			_inv.changed.connect(_refresh)
		selected = -1
		_message.text = ""
		_rebuild_slots()
	visible = open
	get_tree().paused = open
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE if open else Input.MOUSE_MODE_CAPTURED
	if open:
		_refresh()
		if not slot_buttons.is_empty():
			slot_buttons[0].grab_focus.call_deferred()


func _build_ui() -> void:
	var dim := ColorRect.new()
	dim.color = Color(0, 0, 0, 0.6)
	dim.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(dim)
	var center := CenterContainer.new()
	center.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(center)
	var panel := PanelContainer.new()
	center.add_child(panel)
	var margin := MarginContainer.new()
	for side in ["left", "right", "top", "bottom"]:
		margin.add_theme_constant_override("margin_" + side, 16)
	panel.add_child(margin)
	var root := HBoxContainer.new()
	root.add_theme_constant_override("separation", 20)
	margin.add_child(root)

	var left := VBoxContainer.new()
	root.add_child(left)
	var title := Label.new()
	title.text = tr("Inventário")
	title.add_theme_font_size_override("font_size", 22)
	left.add_child(title)
	_grid = GridContainer.new()
	_grid.columns = COLUMNS
	left.add_child(_grid)
	var hint := Label.new()
	hint.text = tr("Clique em dois espaços para mover, juntar ou trocar.")
	hint.add_theme_font_size_override("font_size", 12)
	left.add_child(hint)

	var right := VBoxContainer.new()
	right.custom_minimum_size = Vector2(340, 0)
	root.add_child(right)
	_details = Label.new()
	_details.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_details.custom_minimum_size = Vector2(340, 110)
	right.add_child(_details)
	var row := HBoxContainer.new()
	right.add_child(row)
	use_button = Button.new()
	use_button.text = tr("Usar")
	use_button.pressed.connect(_on_use_pressed)
	row.add_child(use_button)
	split_button = Button.new()
	split_button.text = tr("Dividir")
	split_button.pressed.connect(_on_split_pressed)
	row.add_child(split_button)
	var craft_title := Label.new()
	craft_title.text = tr("Fabricar")
	craft_title.add_theme_font_size_override("font_size", 18)
	right.add_child(craft_title)
	_recipes_box = VBoxContainer.new()
	right.add_child(_recipes_box)
	for recipe in recipe_book.recipes:
		var b := Button.new()
		b.text = recipe.describe()
		b.alignment = HORIZONTAL_ALIGNMENT_LEFT
		b.pressed.connect(_on_recipe_pressed.bind(recipe))
		_recipes_box.add_child(b)
		recipe_buttons.append(b)
	_message = Label.new()
	_message.add_theme_color_override("font_color", Color(1.0, 0.92, 0.7))
	right.add_child(_message)


func _rebuild_slots() -> void:
	for b in slot_buttons:
		b.queue_free()
	slot_buttons.clear()
	for i in _inv.slot_count():
		var b := Button.new()
		b.custom_minimum_size = Vector2(92, 62)
		b.clip_text = true
		b.add_theme_font_size_override("font_size", 12)
		b.pressed.connect(_on_slot_pressed.bind(i))
		UiSfx.hook(b)
		_grid.add_child(b)
		slot_buttons.append(b)


func _refresh() -> void:
	if _inv == null or slot_buttons.size() != _inv.slot_count():
		return
	for i in slot_buttons.size():
		var item: ItemDef = _inv.get_item(i)
		var b: Button = slot_buttons[i]
		b.text = "" if item == null else "%s\n x%d" % [item.display_name, _inv.get_count(i)]
		b.tooltip_text = "" if item == null else item.description
		b.modulate = Color(1.0, 0.85, 0.45) if i == selected else Color.WHITE
	var item: ItemDef = _inv.get_item(selected) if selected >= 0 else null
	if item == null:
		selected = -1
		_details.text = tr("Selecione um item.")
	else:
		_details.text = _describe(item)
	use_button.disabled = item == null or not item.is_consumable()
	split_button.disabled = item == null or _inv.get_count(selected) < 2
	for i in recipe_buttons.size():
		recipe_buttons[i].disabled = not Crafting.can_craft(_inv, recipe_book.recipes[i], station())


## Workstation available at the player's position (empty when none).
func station() -> StringName:
	return Workbench.station_near(get_tree(), _player.global_position) if _player != null else &""


func _describe(item: ItemDef) -> String:
	var lines: PackedStringArray = [item.display_name, "%s  |  pilha %d  |  %.2f kg" % [tr(ItemDef.category_name(item.category)), item.stack_size, item.weight], item.description]
	if item.food_value > 0.0:
		lines.append(tr("Fome +%d") % int(item.food_value))
	if item.health_value > 0.0:
		lines.append(tr("Saúde +%d") % int(item.health_value))
	if item.stamina_value > 0.0:
		lines.append(tr("Fôlego +%d") % int(item.stamina_value))
	return "\n".join(lines)


func _on_slot_pressed(i: int) -> void:
	if selected == -1:
		if _inv.get_item(i) != null:
			selected = i
	elif selected == i:
		selected = -1
	else:
		_inv.move(selected, i)
		selected = -1
	_refresh()


func _on_use_pressed() -> void:
	if selected < 0:
		return
	var res: InteractResult = _player.use_inventory_slot(selected)
	_message.text = res.message
	_refresh()


func _on_split_pressed() -> void:
	if selected < 0:
		return
	var n: int = _inv.get_count(selected)
	if _inv.split(selected, n / 2) < 0:
		_message.text = tr("Não há espaço livre")
	_refresh()


func _on_recipe_pressed(recipe: RecipeDef) -> void:
	_message.text = tr(Crafting.craft(_inv, recipe, station()).message)
	_refresh()
