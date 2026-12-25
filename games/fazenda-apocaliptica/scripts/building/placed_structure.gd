class_name PlacedStructure
extends StaticBody3D
## Root of every placed part. Layers: 1 (world, blocks the player) + 5 (buildable, found by the build ray).
## Has durability: creatures and events damage it, planks or a repair kit mend it, at 0 it is destroyed.

signal damaged(health: float)
signal destroyed

var part: BuildPartDef
var manager: BuildManager
var health: float = 100.0


func _ready() -> void:
	add_to_group(&"placed")
	if part != null:
		health = part.durability


func max_health() -> float:
	return part.durability if part != null else 100.0


func health_ratio() -> float:
	return clampf(health / maxf(max_health(), 0.001), 0.0, 1.0)


## Returns true if the structure was destroyed by this hit.
func take_damage(amount: float) -> bool:
	if not is_finite(amount) or amount <= 0.0 or health <= 0.0:
		return false
	health = maxf(health - amount, 0.0)
	damaged.emit(health)
	if health <= 0.0:
		destroyed.emit()
		if manager != null and is_instance_valid(manager):
			manager.destroy(self)
		return true
	return false


func repair(amount: float) -> void:
	health = minf(health + maxf(amount, 0.0), max_health())
	damaged.emit(health)


## Device-specific state for saving (override).
func get_state() -> Dictionary:
	return {}


func set_state(_state: Dictionary) -> void:
	pass
