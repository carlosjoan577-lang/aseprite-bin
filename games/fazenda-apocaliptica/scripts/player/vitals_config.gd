class_name VitalsConfig
extends Resource
## Survival tuning (SISTEMAS_E_REGRAS §10). Rates per simulated second unless noted. Placeholder values.

@export_group("Capacity")
@export var max_health: float = 100.0
@export var max_stamina: float = 100.0
@export var max_food: float = 100.0
@export_group("Stamina (real seconds)")
@export var sprint_drain: float = 18.0
@export var jump_cost: float = 8.0
@export var stamina_regen: float = 14.0
@export var regen_delay: float = 1.0  ## s after the last spend before regeneration starts
@export_range(0.0, 1.0) var exhausted_recover_ratio: float = 0.25  ## sprint is locked from 0 until this fraction
@export_group("Food and health")
@export var food_drain: float = 0.04  ## 100 -> 0 in about 42 simulated minutes
@export var starve_damage: float = 0.5
@export var health_regen: float = 0.5
@export_range(0.0, 1.0) var regen_min_food_ratio: float = 0.5
@export_range(0.0, 1.0) var hungry_ratio: float = 0.25
@export var max_step: float = 1.0  ## s, long ticks are integrated in steps of at most this size
