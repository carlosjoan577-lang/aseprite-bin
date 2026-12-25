class_name WeatherModel
extends RefCounted
## Pure weather logic: a deterministic schedule (seed + 6-hour block -> type, Markov chain) and a smoothed state
## that eases toward the targets of the current type. No nodes, so it is checkable without the game.

enum Type { CLEAR, OVERCAST, RAIN, STORM, FOG }

const BLOCK_HOURS: float = 6.0
const NAMES: Dictionary = {Type.CLEAR: "Céu limpo", Type.OVERCAST: "Nublado", Type.RAIN: "Chuva", Type.STORM: "Tempestade", Type.FOG: "Neblina"}
## type -> [cloud, rain, fog, wind]
const TARGETS: Dictionary = {
	Type.CLEAR: [0.05, 0.0, 0.0, 0.25],
	Type.OVERCAST: [0.55, 0.0, 0.1, 0.4],
	Type.RAIN: [0.8, 0.6, 0.25, 0.55],
	Type.STORM: [1.0, 1.0, 0.35, 1.0],
	Type.FOG: [0.45, 0.0, 1.0, 0.1],
}
## Markov rows: weights to move from the row type to each type [CLEAR, OVERCAST, RAIN, STORM, FOG].
const TRANSITIONS: Dictionary = {
	Type.CLEAR: [5, 3, 0, 0, 1],
	Type.OVERCAST: [3, 2, 3, 1, 1],
	Type.RAIN: [1, 3, 3, 2, 0],
	Type.STORM: [0, 3, 4, 0, 0],
	Type.FOG: [3, 3, 1, 0, 2],
}
const EASE_PER_SECOND: float = 0.05  ## fraction of the remaining gap closed per simulated second (~minute-long fades)

var seed_value: int = 1
var cloud: float = 0.05
var rain: float = 0.0
var fog: float = 0.0
var wind: float = 0.25
var forced: int = -1  ## a Type to use instead of the schedule (debug and tests), -1 = none

var _cache: Array[int] = []


func _init(seed_in: int = 1) -> void:
	seed_value = seed_in
	_cache = [Type.CLEAR]  # the first block is always a fair-weather start


static func _hash(a: int, b: int) -> int:
	var h: int = (a * 73856093) ^ (b * 19349663)
	h = (h ^ (h >> 13)) * 1274126177
	return absi(h ^ (h >> 16))


func type_for_block(block: int) -> int:
	if forced >= 0:
		return forced
	block = maxi(block, 0)
	while _cache.size() <= block:
		var prev: int = _cache[_cache.size() - 1]
		var row: Array = TRANSITIONS[prev]
		var total: int = 0
		for w: int in row:
			total += w
		var pick: int = _hash(seed_value, _cache.size()) % total
		var nxt: int = 0
		for i in row.size():
			pick -= row[i]
			if pick < 0:
				nxt = i
				break
		_cache.append(nxt)
	return _cache[block]


## Weather type at an absolute game hour counted from the start of day 1 (hour 0).
func type_at_hour(total_hours: float) -> int:
	return type_for_block(int(floorf(maxf(total_hours, 0.0) / BLOCK_HOURS)))


func targets_for(type: int) -> Array:
	return TARGETS[type]


## Eases the live values toward the type's targets. Rate is per simulated second, frame-rate independent.
func step(type: int, sim_delta: float) -> void:
	if not is_finite(sim_delta) or sim_delta <= 0.0:
		return
	var k: float = 1.0 - pow(1.0 - EASE_PER_SECOND, sim_delta)
	var t: Array = TARGETS[type]
	cloud = lerpf(cloud, t[0], k)
	rain = lerpf(rain, t[1], k)
	fog = lerpf(fog, t[2], k)
	wind = lerpf(wind, t[3], k)


func snap(type: int) -> void:
	var t: Array = TARGETS[type]
	cloud = t[0]
	rain = t[1]
	fog = t[2]
	wind = t[3]


## Creature sight multiplier: fog and heavy rain shorten it.
func sight_factor() -> float:
	return clampf(1.0 - 0.55 * fog - 0.25 * rain, 0.3, 1.0)


## Light that reaches the ground (multiplies the sun).
func light_factor() -> float:
	return clampf(1.0 - 0.6 * cloud, 0.3, 1.0)


## Moisture a rain-exposed plot gains per simulated second.
func plot_moisture_rate() -> float:
	return 0.004 * rain


static func type_name(type: int) -> String:
	return NAMES.get(type, "?")
