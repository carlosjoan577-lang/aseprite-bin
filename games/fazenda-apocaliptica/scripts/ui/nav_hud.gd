class_name NavHud
extends CanvasLayer
## Navigation overlay: compass strip, region banner on entering a region, POI discovery toasts, and the map (M).

const STRIP_W: float = 360.0
const FOV_DEG: float = 120.0

var manager: RegionManager
var player: Player
var map_open: bool = false

var _compass: Control
var _banner: Label
var _banner_time: float = 0.0
var _map: Control
var _poi_toast: Label
var _poi_time: float = 0.0


func _ready() -> void:
	layer = 11
	process_mode = Node.PROCESS_MODE_ALWAYS
	_compass = Control.new()
	_compass.set_anchors_preset(Control.PRESET_CENTER_TOP)
	_compass.custom_minimum_size = Vector2(STRIP_W, 34)
	_compass.offset_left = -STRIP_W * 0.5
	_compass.offset_right = STRIP_W * 0.5
	_compass.offset_top = 8.0
	_compass.offset_bottom = 42.0
	_compass.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_compass.draw.connect(_draw_compass)
	add_child(_compass)
	_banner = Label.new()
	_banner.add_theme_font_size_override("font_size", 34)
	_banner.add_theme_color_override("font_color", Color(1.0, 0.85, 0.6))
	_banner.add_theme_color_override("font_shadow_color", Color(0, 0, 0, 0.9))
	_banner.add_theme_constant_override("shadow_offset_x", 2)
	_banner.add_theme_constant_override("shadow_offset_y", 2)
	_banner.set_anchors_preset(Control.PRESET_CENTER_TOP)
	_banner.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_banner.offset_top = 70.0
	_banner.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_banner.modulate.a = 0.0
	add_child(_banner)
	_poi_toast = Label.new()
	_poi_toast.add_theme_font_size_override("font_size", 18)
	_poi_toast.set_anchors_preset(Control.PRESET_CENTER_TOP)
	_poi_toast.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_poi_toast.offset_top = 118.0
	_poi_toast.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_poi_toast.modulate.a = 0.0
	add_child(_poi_toast)
	_map = Control.new()
	_map.set_anchors_preset(Control.PRESET_FULL_RECT)
	_map.visible = false
	_map.draw.connect(_draw_map)
	add_child(_map)


func bind(region_manager: RegionManager, p: Player) -> void:
	manager = region_manager
	player = p
	manager.region_entered.connect(func(def: RegionDef) -> void: show_banner(def.display_name))
	manager.poi_discovered.connect(func(_r: RegionDef, n: String) -> void: show_poi(n))


func show_banner(text: String) -> void:
	_banner.text = text
	_banner_time = 4.0


func show_poi(poi_name: String) -> void:
	_poi_toast.text = "%s: %s" % [tr("Descoberto"), poi_name]
	_poi_time = 4.0
	Sfx.play("ui_save", -6.0)


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed(&"map") and (map_open or not get_tree().paused):
		set_map_open(not map_open)
		get_viewport().set_input_as_handled()
	elif map_open and event.is_action_pressed(&"pause"):
		set_map_open(false)
		get_viewport().set_input_as_handled()


func set_map_open(open: bool) -> void:
	if open == map_open or (open and (manager == null or player == null)):
		return
	map_open = open
	_map.visible = open
	get_tree().paused = open
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE if open else Input.MOUSE_MODE_CAPTURED
	_map.queue_redraw()


func _process(delta: float) -> void:
	if _banner_time > 0.0:
		_banner_time -= delta
		_banner.modulate.a = clampf(minf(_banner_time, 4.0 - _banner_time) * 1.5, 0.0, 1.0)
	if _poi_time > 0.0:
		_poi_time -= delta
		_poi_toast.modulate.a = clampf(minf(_poi_time, 4.0 - _poi_time) * 1.5, 0.0, 1.0)
	_compass.queue_redraw()


func _draw_compass() -> void:
	if player == null:
		return
	var font: Font = ThemeDB.fallback_font
	var w: float = _compass.size.x
	_compass.draw_rect(Rect2(0, 0, w, 30), Color(0.05, 0.04, 0.035, 0.6))
	_compass.draw_rect(Rect2(0, 0, w, 30), Color(0.55, 0.32, 0.17, 0.9), false, 1.5)
	var heading: float = Compass.heading_deg(player.rotation.y)
	for deg in range(0, 360, 15):
		var d: float = Compass.delta_deg(heading, float(deg))
		if absf(d) > FOV_DEG * 0.5:
			continue
		var x: float = w * 0.5 + d / FOV_DEG * w
		var major: bool = deg % 45 == 0
		_compass.draw_line(Vector2(x, 22 if not major else 16), Vector2(x, 29), Color(0.9, 0.8, 0.65, 0.9 if major else 0.5), 1.0)
		if major:
			var label: String = Compass.cardinal(float(deg))
			_compass.draw_string(font, Vector2(x - 6, 14), label, HORIZONTAL_ALIGNMENT_LEFT, -1.0, 14, Color(1, 0.85, 0.6) if deg % 90 == 0 else Color(0.85, 0.8, 0.7))
	_compass.draw_colored_polygon([Vector2(w * 0.5 - 5, 0), Vector2(w * 0.5 + 5, 0), Vector2(w * 0.5, 7)], Color(1, 0.5, 0.2))
	# discovered POIs as small markers on the strip
	if manager != null:
		for r in manager.book.regions:
			for i in r.poi_names.size():
				if manager.discovered.has("%s/%s" % [r.id, r.poi_names[i]]):
					var d2: float = Compass.delta_deg(heading, Compass.bearing_deg(player.global_position, r.poi_positions[i]))
					if absf(d2) <= FOV_DEG * 0.5:
						_compass.draw_circle(Vector2(w * 0.5 + d2 / FOV_DEG * w, 26), 2.5, Color(0.6, 0.9, 1.0))


## Map transform: world rectangle of every region (plus margin) fitted into `view`.
static func map_bounds(book: RegionBook) -> Rect2:
	var r := Rect2()
	var first: bool = true
	for def in book.regions:
		r = def.rect() if first else r.merge(def.rect())
		first = false
	return r.grow(20.0)


static func world_to_map(p: Vector3, bounds: Rect2, view: Rect2) -> Vector2:
	var s: float = minf(view.size.x / bounds.size.x, view.size.y / bounds.size.y)
	var off := view.position + (view.size - bounds.size * s) * 0.5
	return off + Vector2(p.x - bounds.position.x, p.z - bounds.position.y) * s


func _draw_map() -> void:
	if manager == null or player == null:
		return
	var font: Font = ThemeDB.fallback_font
	var size: Vector2 = _map.get_viewport_rect().size
	_map.draw_rect(Rect2(Vector2.ZERO, size), Color(0.03, 0.025, 0.02, 0.92))
	var view := Rect2(Vector2(60, 70), size - Vector2(120, 130))
	var bounds: Rect2 = map_bounds(manager.book)
	_map.draw_string(font, Vector2(60, 50), tr("MAPA   (M ou Esc fecham)   norte = acima"), HORIZONTAL_ALIGNMENT_LEFT, -1.0, 20, Color(1, 0.85, 0.6))
	for def in manager.book.regions:
		var a: Vector2 = world_to_map(Vector3(def.rect().position.x, 0, def.rect().position.y), bounds, view)
		var b: Vector2 = world_to_map(Vector3(def.rect().end.x, 0, def.rect().end.y), bounds, view)
		var seen: bool = manager.visited.has(String(def.id))
		_map.draw_rect(Rect2(a, b - a), Color(0.3, 0.22, 0.14, 0.55) if seen else Color(0.15, 0.13, 0.12, 0.5))
		_map.draw_rect(Rect2(a, b - a), Color(0.65, 0.4, 0.2) if seen else Color(0.35, 0.3, 0.27), false, 2.0)
		_map.draw_string(font, a + Vector2(8, 22), def.display_name if seen else "???", HORIZONTAL_ALIGNMENT_LEFT, -1.0, 17, Color(1, 0.9, 0.75) if seen else Color(0.6, 0.55, 0.5))
		if seen:
			for i in def.poi_names.size():
				var key := "%s/%s" % [def.id, def.poi_names[i]]
				if manager.discovered.has(key):
					var p: Vector2 = world_to_map(def.poi_positions[i], bounds, view)
					_map.draw_circle(p, 4.0, Color(0.6, 0.9, 1.0))
					_map.draw_string(font, p + Vector2(7, 4), def.poi_names[i], HORIZONTAL_ALIGNMENT_LEFT, -1.0, 13, Color(0.8, 0.95, 1.0))
	var pp: Vector2 = world_to_map(player.global_position, bounds, view)
	var yaw: float = player.rotation.y
	var fwd := Vector2(-sin(yaw), -cos(yaw))  # map up = north = -Z
	var side := Vector2(-fwd.y, fwd.x)
	_map.draw_colored_polygon([pp + fwd * 11, pp - fwd * 7 + side * 6, pp - fwd * 7 - side * 6], Color(1, 0.55, 0.2))
