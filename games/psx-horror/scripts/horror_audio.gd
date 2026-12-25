class_name HorrorAudio
extends Node
## Procedural drone + heartbeat + scare burst, streamed through AudioStreamGenerator.

const RATE := 22050.0
var fear := 0.0
var _player := AudioStreamPlayer.new()
var _pb: AudioStreamGeneratorPlayback
var _t := 0.0
var _beat := 0.0
var _burst := 0.0
var _lp := 0.0


func _ready() -> void:
	var gen := AudioStreamGenerator.new()
	gen.mix_rate = RATE
	gen.buffer_length = 0.25
	_player.stream = gen
	_player.volume_db = -6.0
	add_child(_player)
	_player.play()
	_pb = _player.get_stream_playback() as AudioStreamGeneratorPlayback


func scare() -> void:
	_burst = 1.0


func blip() -> void:
	_burst = maxf(_burst, 0.25)


func _process(_delta: float) -> void:
	if _pb == null:
		return
	var n := mini(_pb.get_frames_available(), 1500)
	if n <= 0:
		return
	var buf := PackedVector2Array()
	buf.resize(n)
	var dt := 1.0 / RATE
	var period := lerpf(1.15, 0.42, fear)
	for i in n:
		_t += dt
		_beat += dt
		if _beat > period:
			_beat -= period
		var s := sin(TAU * 49.0 * _t) * 0.10 + sin(TAU * 50.3 * _t) * 0.09 + sin(TAU * 98.5 * _t) * 0.025
		s *= 0.7 + 0.3 * sin(TAU * 0.13 * _t)
		_lp += (randf_range(-1.0, 1.0) - _lp) * 0.04
		s += _lp * 0.03
		var hb := 0.0
		for off: float in [0.0, 0.2]:
			var tau: float = _beat - off
			if tau >= 0.0:
				hb += exp(-28.0 * tau) * sin(TAU * 52.0 * tau)
		s += hb * fear * 0.55
		if _burst > 0.0:
			s += randf_range(-1.0, 1.0) * _burst * 0.5 + sin(TAU * 140.0 * _t) * _burst * 0.2
			_burst = maxf(0.0, _burst - dt * 1.6)
		buf[i] = Vector2(s, s)
	_pb.push_buffer(buf)
