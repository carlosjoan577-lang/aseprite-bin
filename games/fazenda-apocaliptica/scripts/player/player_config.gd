class_name PlayerConfig
extends Resource
## Tunable player values. Final numbers are balanced in playtests (see docs/DECISIONS.md D-005).

@export_group("Movement")
@export var walk_speed: float = 4.0  ## m/s
@export var sprint_speed: float = 6.5  ## m/s, only while moving forward
@export var acceleration: float = 30.0  ## m/s^2 on the ground
@export var deceleration: float = 40.0  ## m/s^2 on the ground, no input
@export_range(0.0, 1.0) var air_control: float = 0.35  ## fraction of ground acceleration in the air
@export var jump_velocity: float = 4.8  ## m/s (apex about 1.2 m)
@export_range(0.0, 0.6, 0.01) var step_height: float = 0.4  ## m, max riser climbed automatically (stairs, porch)

@export_group("Camera")
@export var eye_height: float = 1.62  ## m above the feet
@export_range(10.0, 89.0) var pitch_limit_deg: float = 85.0

@export_group("Inventory")
@export_range(4, 60) var inventory_slots: int = 20

@export_group("Safety")
@export var fall_limit_y: float = -30.0  ## below this the player is returned to the spawn point
