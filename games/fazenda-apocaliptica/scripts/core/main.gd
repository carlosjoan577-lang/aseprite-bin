extends Node3D
## Bootstrap: loads the world, spawns the player, owns mouse capture and the HUD/pause wiring.

const PLAYER_SCENE: PackedScene = preload("res://scenes/player/player.tscn")

@export var world_scene: PackedScene

var player: Player
var world: Node3D
var spawn_point: Marker3D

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
