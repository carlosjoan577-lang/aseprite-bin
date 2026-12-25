class_name PsxTex
extends RefCounted
## Procedural 64x64 textures + ShaderMaterial factory for the PSX look.

const SHADER: Shader = preload("res://shaders/psx.gdshader")
static var _cache: Dictionary = {}


static func mat(tex: String, tint: Color = Color.WHITE, tex_per_meter: float = 0.5, affine: float = 0.8,
		object_space: float = 0.0, emission: Color = Color.BLACK, emission_energy: float = 0.0) -> ShaderMaterial:
	var m := ShaderMaterial.new()
	m.shader = SHADER
	m.set_shader_parameter("albedo_tex", get_tex(tex))
	m.set_shader_parameter("tint", tint)
	m.set_shader_parameter("tex_per_meter", tex_per_meter)
	m.set_shader_parameter("affine", affine)
	m.set_shader_parameter("object_space", object_space)
	m.set_shader_parameter("emission_color", emission)
	m.set_shader_parameter("emission_energy", emission_energy)
	return m


static func get_tex(kind: String) -> ImageTexture:
	if _cache.has(kind):
		return _cache[kind]
	var t := _make(kind)
	_cache[kind] = t
	return t


static func _n(rng: RandomNumberGenerator, base: Color, amt: float) -> Color:
	var k := rng.randf_range(-amt, amt)
	return Color(clampf(base.r + k, 0.0, 1.0), clampf(base.g + k, 0.0, 1.0), clampf(base.b + k, 0.0, 1.0))


static func _make(kind: String) -> ImageTexture:
	const SIZE := 64
	var rng := RandomNumberGenerator.new()
	rng.seed = hash(kind)
	var img := Image.create(SIZE, SIZE, false, Image.FORMAT_RGB8)
	for y in SIZE:
		for x in SIZE:
			var c := Color.WHITE
			match kind:
				"carpet":
					c = _n(rng, Color(0.42, 0.17, 0.14), 0.07)
					if ((x >> 3) + (y >> 3)) % 2 == 0:
						c = c.darkened(0.14)
				"wall":
					c = _n(rng, Color(0.50, 0.30, 0.24), 0.05)
					if (x >> 2) % 3 == 0:
						c = c.lightened(0.12)
					if y > 52:
						c = c.darkened(0.25)
					if rng.randf() < 0.01:
						c = c.darkened(0.4)
				"ceiling":
					c = _n(rng, Color(0.62, 0.55, 0.52), 0.05)
					if x % 32 < 2 or y % 32 < 2:
						c = Color(0.2, 0.15, 0.14)
				"wood":
					var row := _n(rng, Color(0.36, 0.2, 0.1), 0.0)
					var g := sin(float(y) * 0.9 + float(x >> 4) * 1.7) * 0.05
					c = Color(row.r + g, row.g + g, row.b + g * 0.5)
					c = _n(rng, c, 0.03)
				"door":
					c = _n(rng, Color(0.33, 0.18, 0.09), 0.04)
					if (x > 8 and x < 28 and y > 6 and y < 28) or (x > 36 and x < 56 and y > 6 and y < 28) \
							or (x > 8 and x < 28 and y > 36 and y < 58) or (x > 36 and x < 56 and y > 36 and y < 58):
						c = c.darkened(0.28)
				"needles":
					c = _n(rng, Color(0.10, 0.34, 0.12), 0.09)
					if rng.randf() < 0.07:
						c = Color(0.02, 0.12, 0.04)
				"dress":
					c = _n(rng, Color(0.30, 0.20, 0.12), 0.04)
					var h := (((x >> 2) * 73856093) ^ ((y >> 2) * 19349663)) & 7
					if h < 2:
						c = Color(0.08, 0.05, 0.04)
					elif h == 3:
						c = Color(0.55, 0.36, 0.14)
				"skin":
					c = _n(rng, Color(0.62, 0.55, 0.48), 0.05)
				"hair":
					c = _n(rng, Color(0.07, 0.05, 0.05), 0.03)
				"present":
					c = _n(rng, Color(0.75, 0.75, 0.75), 0.04)
					if abs(x - 32) < 3 or abs(y - 32) < 3:
						c = Color(0.95, 0.9, 0.55)
				"face":
					c = _n(rng, Color(0.66, 0.60, 0.52), 0.04)
					var el := Vector2((x - 21) / 6.5, (y - 27) / 8.0).length()
					var er := Vector2((x - 43) / 6.5, (y - 27) / 8.0).length()
					if el < 1.0 or er < 1.0:
						c = Color(0.03, 0.0, 0.0)
					if Vector2(x - 19, y - 24).length() < 1.6 or Vector2(x - 41, y - 24).length() < 1.6:
						c = Color(0.9, 0.9, 0.85)
					var mo := Vector2((x - 32) / 10.0, (y - 47) / 13.0).length()
					if mo < 1.0:
						c = Color(0.12, 0.01, 0.01).lerp(Color(0.45, 0.03, 0.03), clampf(float(y - 40) / 18.0, 0.0, 1.0))
					if x >= 31 and x <= 33 and y > 31 and y < 40:
						c = c.darkened(0.3)
				_:
					c = _n(rng, Color(0.7, 0.7, 0.7), 0.06)
			img.set_pixel(x, y, c)
	return ImageTexture.create_from_image(img)
