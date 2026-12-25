class_name CreatureConfig
extends Resource
## Tuning for one creature type (data, not code). Placeholder numbers: balanced in playtest.

@export_group("Body")
@export var max_health: float = 60.0
@export var patrol_speed: float = 1.8  ## m/s
@export var chase_speed: float = 4.8  ## faster than walking (4.0), slower than sprinting (6.5)
@export_group("Senses")
@export var sight_range: float = 22.0
@export_range(10.0, 360.0) var sight_fov_deg: float = 120.0
@export var sense_radius: float = 2.5  ## notices the player this close, even from behind (not through walls)
@export var perception_interval: float = 0.1
@export var lose_interest_time: float = 6.0
@export_group("Light")
@export var light_avoid_radius: float = 8.0  ## will not enter this distance of a lit lamp
@export var retreat_time: float = 4.0
@export_group("Attack")
@export var attack_range: float = 1.6
@export var attack_windup: float = 0.7  ## telegraph before the hit lands
@export var attack_cooldown: float = 1.6
@export var attack_damage: float = 18.0
@export_group("Reactions")
@export var stagger_time: float = 1.2
@export_range(0.0, 1.0) var flee_health_ratio: float = 0.4  ## below this fraction it retreats after a hit
@export var search_time: float = 3.0
@export var stuck_time: float = 2.5  ## gives up chasing when it cannot make progress for this long
