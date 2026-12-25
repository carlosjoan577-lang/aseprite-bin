class_name CropDef
extends Resource
## Crop data (SISTEMAS_E_REGRAS §5). Times are simulated seconds (GameClock), not frames.
## Placeholder numbers: balanced in playtest (V002/V003).

@export var id: StringName = &""
@export var display_name: String = ""
@export var seed_item: ItemDef
@export var yield_item: ItemDef
@export_range(1, 99) var yield_amount: int = 3
@export_range(0, 99) var seed_return: int = 1
## Duration of each growth stage before ripe: stage 0 lasts durations[0], stage 1 durations[1], ... then ripe.
@export var stage_durations: PackedFloat32Array = PackedFloat32Array([45.0, 90.0])
## Moisture (0..1) lost per simulated second; growth only advances while moisture > 0.
@export var moisture_drain: float = 1.0 / 120.0
## Below this the plant asks for water.
@export_range(0.0, 1.0) var water_threshold: float = 0.5
## Soil nutrients (0..1) consumed by each harvest.
@export_range(0.0, 1.0) var nutrient_use: float = 0.25
## Simulated seconds with the soil completely dry before the plant withers.
@export var wither_after: float = 240.0


func total_growth_time() -> float:
	var t: float = 0.0
	for d in stage_durations:
		t += d
	return t


## Stage index for an accumulated growth time: 0..stage_durations.size(); the last one is "ripe".
func stage_for(growth: float) -> int:
	var acc: float = 0.0
	for i in stage_durations.size():
		acc += stage_durations[i]
		if growth < acc:
			return i
	return stage_durations.size()
