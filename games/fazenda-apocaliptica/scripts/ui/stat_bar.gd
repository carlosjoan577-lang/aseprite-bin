class_name StatBar
extends Control
## Flat horizontal bar with a label, drawn in code (HUD vitals).

var ratio: float = 1.0:
	set(value):
		ratio = clampf(value, 0.0, 1.0)
		queue_redraw()
var fill_color: Color = Color(0.8, 0.2, 0.2)
var caption: String = ""


func _init() -> void:
	custom_minimum_size = Vector2(200, 14)
	mouse_filter = Control.MOUSE_FILTER_IGNORE


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color(0, 0, 0, 0.55))
	draw_rect(Rect2(Vector2(1, 1), Vector2((size.x - 2.0) * ratio, size.y - 2.0)), fill_color)
	var font: Font = ThemeDB.fallback_font
	draw_string(font, Vector2(6, size.y - 3.0), caption, HORIZONTAL_ALIGNMENT_LEFT, -1.0, 11, Color(1, 1, 1, 0.9))
