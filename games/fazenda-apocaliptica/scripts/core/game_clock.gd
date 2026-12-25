extends Node
## Simulated time (autoload). Systems that depend on time (crops, hunger, later day/night) listen to `ticked`
## and integrate by `sim_delta`, never by frame count. `advance()` lets tests and future catch-up
## (e.g. loading a save) run simulated time directly. Pauses with the scene tree.

signal ticked(sim_delta: float)

## Simulated seconds per real second.
var time_scale: float = 1.0
var total_sim_seconds: float = 0.0


func _physics_process(delta: float) -> void:
	advance(delta * time_scale)


func advance(sim_seconds: float) -> void:
	if not is_finite(sim_seconds) or sim_seconds <= 0.0:
		return
	total_sim_seconds += sim_seconds
	ticked.emit(sim_seconds)
