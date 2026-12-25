class_name Difficulty
extends RefCounted
## Difficulty multipliers (data table). Level comes from Settings.difficulty (0 easy, 1 normal, 2 hard).
## Final numbers are tuned in V024 with the balance harness.

const TABLE: Array[Dictionary] = [
	{"name": "Fácil", "hunger": 0.7, "creature_damage": 0.6, "creature_bonus": 0, "loot": 1.0},
	{"name": "Normal", "hunger": 1.0, "creature_damage": 1.0, "creature_bonus": 0, "loot": 1.0},
	{"name": "Difícil", "hunger": 1.3, "creature_damage": 1.4, "creature_bonus": 1, "loot": 1.0},
]


static func level() -> int:
	return clampi(int(roundf(Settings.difficulty)), 0, TABLE.size() - 1)


static func value(key: String) -> float:
	return float(TABLE[level()][key])


static func label() -> String:
	return String(TABLE[level()]["name"])
