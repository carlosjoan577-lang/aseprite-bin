class_name StatBar
extends Control
## Themed horizontal bar (HUD vitals): rusty frame, two-tone fill, pulses red when critical.

var ratio: float = 1.0:
	set(value):
		ratio = clampf(value, 0.0, 1.0)
		queue_redraw()
var fill_color: Color = Color(0.8, 0.2, 0.2)
var caption: String = ""
var _t: float = 0.0


func _init() -> void:
	custom_minimum_size = Vector2(210, 18)
	mouse_filter = Control.MOUSE_FILTER_IGNORE


func _process(delta: float) -> void:
	if ratio < 0.25:
		_t += delta * 6.0
		queue_redraw()


func _draw() -> void:
	var frame := Color(0.55, 0.32, 0.17)
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.04, 0.035, 0.03, 0.82))
	var inner := Rect2(Vector2(2, 2), Vector2((size.x - 4.0) * ratio, size.y - 4.0))
	var fill: Color = fill_color
	if ratio < 0.25:
		fill = fill.lerp(Color(1, 0.15, 0.1), 0.5 + 0.5 * sin(_t))
	draw_rect(inner, fill)
	draw_rect(Rect2(inner.position, Vector2(inner.size.x, inner.size.y * 0.4)), Color(1, 1, 1, 0.12))
	draw_rect(Rect2(Vector2.ZERO, size), frame, false, 2.0)
	var font: Font = ThemeDB.fallback_font
	draw_string(font, Vector2(7, size.y - 5.0), caption, HORIZONTAL_ALIGNMENT_LEFT, -1.0, 12, Color(0.96, 0.9, 0.8, 0.95))
