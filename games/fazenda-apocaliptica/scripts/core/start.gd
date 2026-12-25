extends Node
## Entry point (project main scene): shows the title, then runs the game (main.tscn) as a child.
## "Back to title" frees the game and returns here. Tests and tours instantiate main.tscn directly.

const GAME_SCENE: PackedScene = preload("res://scenes/bootstrap/main.tscn")

var title: TitleMenu
var game: Node


func _ready() -> void:
	title = TitleMenu.new()
	title.continue_requested.connect(func(slot: String) -> void: begin(slot))
	title.new_game_requested.connect(func() -> void: begin(""))
	add_child(title)


## Starts the game. With a slot, loads it; if loading fails the game still starts fresh and says so.
func begin(slot: String) -> void:
	if game != null:
		return
	title.visible = false
	game = GAME_SCENE.instantiate()
	add_child(game)
	game.connect(&"title_requested", back_to_title)
	if slot != "":
		var err: String = game.call(&"load_game", slot)
		if err != "":
			game.call(&"notify", tr("Não foi possível carregar: %s") % err)


func back_to_title() -> void:
	get_tree().paused = false
	if game != null:
		game.queue_free()
		game = null
	title.visible = true
	title.refresh()
