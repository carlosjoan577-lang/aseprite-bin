extends SceneTree
## Launcher for the scripted playthrough (see playthrough_bot.gd). Segments: day | night.
##   xvfb-run -a godot --path . --rendering-driver opengl3 --resolution 960x540 --write-movie out/m.avi \
##     --fixed-fps 30 --quit-after N -s res://tests/visual/playthrough.gd -- night


func _initialize() -> void:
	root.add_child((load("res://tests/visual/playthrough_bot.gd") as GDScript).new())
