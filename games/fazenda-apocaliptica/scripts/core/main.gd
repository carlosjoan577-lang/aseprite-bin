class_name Main
extends Node3D
## Bootstrap: loads the world, spawns the player, owns mouse capture and the HUD/pause wiring.

const PLAYER_SCENE: PackedScene = preload("res://scenes/player/player.tscn")

signal notice(text: String)
signal tip(text: String)
signal title_requested

const MANUAL_SLOT := "slot1"
const AUTO_SLOT := "auto"

@export var world_scene: PackedScene

var player: Player
var world: Node3D
var spawn_point: Marker3D
var tutorial: Tutorial
var nav: NavHud

@onready var pause_menu: PauseMenu = $PauseMenu
@onready var inventory_menu: InventoryMenu = $InventoryMenu


func _ready() -> void:
	world = world_scene.instantiate() as Node3D
	add_child(world)
	spawn_point = world.get_node("PlayerSpawn") as Marker3D
	player = PLAYER_SCENE.instantiate() as Player
	add_child(player)
	respawn_player()
	player.fell_out_of_world.connect(respawn_player)
	pause_menu.visibility_changed.connect(_on_menu_visibility_changed)
	inventory_menu.visibility_changed.connect(_on_menu_visibility_changed)
	player.vitals.died.connect(_on_player_died)
	var regions := world.get_node_or_null("Regions") as RegionManager
	if regions != null:
		regions.track(player)
		nav = NavHud.new()
		add_child(nav)
		nav.bind(regions, player)
	add_child(StorageMenu.new())
	add_child(PowerPanelMenu.new())
	tutorial = Tutorial.new()
	add_child(tutorial)
	tutorial.tip_shown.connect(func(_id: StringName, text: String) -> void: tip.emit(text))
	pause_menu.save_requested.connect(func() -> void: _report(save_game(MANUAL_SLOT), tr("Jogo salvo")))
	pause_menu.load_requested.connect(func() -> void: _report(load_game(MANUAL_SLOT), tr("Jogo carregado")))
	pause_menu.title_requested.connect(func() -> void: title_requested.emit())
	var cycle := world.get_node_or_null("DayCycle") as DayCycle
	if cycle != null:  # the greybox test area has no day cycle (and no saves)
		cycle.day_started.connect(_on_new_day)
	Input.mouse_mode = Input.MOUSE_MODE_CAPTURED


func respawn_player() -> void:
	player.teleport(spawn_point.global_position, spawn_point.global_rotation.y)


func _unhandled_input(event: InputEvent) -> void:
	var click := event as InputEventMouseButton
	if click != null and click.pressed and not get_tree().paused \
			and Input.mouse_mode != Input.MOUSE_MODE_CAPTURED:
		Input.mouse_mode = Input.MOUSE_MODE_CAPTURED


func _on_menu_visibility_changed() -> void:
	player.input_enabled = not (pause_menu.visible or inventory_menu.visible)


## Provisional consequence until V001.5 defines threats: wake up at the spawn point at half health and
## food, keeping the inventory.
func _on_player_died() -> void:
	respawn_player()
	player.vitals.revive(0.5, 0.5)


func _input(event: InputEvent) -> void:
	if event.is_action_pressed(&"quick_save") and not get_tree().paused:
		_report(save_game(MANUAL_SLOT), tr("Jogo salvo"))
	elif event.is_action_pressed(&"quick_load"):
		_report(load_game(MANUAL_SLOT), tr("Jogo carregado"))


## Writes the current state to `slot`. Returns "" or the reason.
func save_game(slot: String) -> String:
	if not GameState.supported(self):
		return tr("Este mundo não tem save")
	if player.vitals.dead:
		return tr("Não dá para salvar agora")
	return SaveFile.write(slot, GameState.capture(self), GameState.meta_of(self))


## Loads `slot`. Returns "" or the reason; on failure the running game is untouched.
func load_game(slot: String) -> String:
	if not GameState.supported(self):
		return tr("Este mundo não tem save")
	var r: Dictionary = SaveFile.read(slot)
	if not r["ok"]:
		return String(r["error"])
	var err: String = GameState.apply(self, r["state"])
	if err == "" and bool(r.get("used_backup", false)):
		notice.emit(tr("Save principal corrompido: carregado o backup"))
	return err


func notify(text: String) -> void:
	notice.emit(text)


func _report(err: String, ok_text: String) -> void:
	var text: String = ok_text if err == "" else err
	notice.emit(text)
	pause_menu.show_status(text)


func _on_new_day(_day: int) -> void:
	if GameState.supported(self) and not player.vitals.dead and SaveFile.write(AUTO_SLOT, GameState.capture(self), GameState.meta_of(self)) == "":
		notice.emit(tr("Salvo automaticamente"))
