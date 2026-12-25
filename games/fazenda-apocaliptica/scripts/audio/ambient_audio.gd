class_name AmbientAudio
extends Node
## World ambience: day/night beds crossfaded by daylight, constant wind, and the heartbeat at low health.

const WIND_LEVEL := 0.22
var weather_rain: float = 0.0  ## 0..1, set by the weather system (V007)
var weather_wind: float = 0.25  ## 0..1

var _cycle: DayCycle
var _beat: float = 0.0


func _ready() -> void:
	_cycle = get_parent().get_node_or_null("DayCycle") as DayCycle


func _process(delta: float) -> void:
	var light: float = DayClock.daylight(_cycle.hour()) if _cycle != null else 1.0
	Sfx.set_loop("amb_day", "amb_day", light * 0.7)
	Sfx.set_loop("amb_night", "amb_night", (1.0 - light) * 0.8)
	Sfx.set_loop("amb_wind", "amb_wind", WIND_LEVEL * (0.4 + 1.6 * weather_wind))
	Sfx.set_loop("rain", "rain_loop", weather_rain * 0.8)
	var player := get_tree().get_first_node_in_group(&"player") as Player
	if player != null and not player.vitals.dead:
		var ratio: float = player.vitals.health / player.vitals.config.max_health
		if ratio < 0.3:
			_beat -= delta
			if _beat <= 0.0:
				_beat = lerpf(0.5, 1.1, ratio / 0.3)
				Sfx.play("heartbeat", -4.0, 1, 0.0)
