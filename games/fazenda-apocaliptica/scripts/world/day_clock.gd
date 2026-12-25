class_name DayClock
extends RefCounted
## Pure day/night math. Hours are 0..24. Phases: NIGHT 20-5, DAWN 5-7, DAY 7-18, DUSK 18-20.

enum Phase { NIGHT, DAWN, DAY, DUSK }

const DAWN_START: float = 5.0
const DAY_START: float = 7.0
const DUSK_START: float = 18.0
const NIGHT_START: float = 20.0


## Hour of day after `elapsed` simulated seconds, for a day of `day_length` seconds starting at `start_hour`.
static func hour_at(elapsed: float, day_length: float, start_hour: float) -> float:
	return fposmod(start_hour + elapsed / day_length * 24.0, 24.0)


## Whole days since the start (0 for the first day).
static func days_elapsed(elapsed: float, day_length: float, start_hour: float) -> int:
	return int(floorf((start_hour + elapsed / day_length * 24.0) / 24.0))


static func phase_for(hour: float) -> Phase:
	var h: float = fposmod(hour, 24.0)
	if h >= NIGHT_START or h < DAWN_START:
		return Phase.NIGHT
	if h < DAY_START:
		return Phase.DAWN
	if h < DUSK_START:
		return Phase.DAY
	return Phase.DUSK


## 0 (full night) .. 1 (full day), smooth through dawn and dusk.
static func daylight(hour: float) -> float:
	var h: float = fposmod(hour, 24.0)
	if h >= DAY_START and h < DUSK_START:
		return 1.0
	if h >= DAWN_START and h < DAY_START:
		return smoothstep(DAWN_START, DAY_START, h)
	if h >= DUSK_START and h < NIGHT_START:
		return 1.0 - smoothstep(DUSK_START, NIGHT_START, h)
	return 0.0


static func phase_name(p: Phase) -> String:
	match p:
		Phase.DAWN: return "Amanhecer"
		Phase.DAY: return "Dia"
		Phase.DUSK: return "Entardecer"
	return "Noite"


static func format_hour(hour: float) -> String:
	var h: float = fposmod(hour, 24.0)
	return "%02d:%02d" % [int(h), int((h - floorf(h)) * 60.0)]
