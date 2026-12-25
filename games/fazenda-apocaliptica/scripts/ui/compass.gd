class_name Compass
extends RefCounted
## Pure heading maths. North is -Z (the world forward at yaw 0); heading grows clockwise seen from above.

const NAMES: Array[String] = ["N", "NE", "L", "SE", "S", "SO", "O", "NO"]  ## pt-BR: Norte, Nordeste, Leste, ...


static func heading_deg(yaw_rad: float) -> float:
	return fposmod(-rad_to_deg(yaw_rad), 360.0)


static func cardinal(deg: float) -> String:
	return NAMES[int(roundf(fposmod(deg, 360.0) / 45.0)) % 8]


## Bearing (degrees, same convention) from `from` to `to` on the XZ plane.
static func bearing_deg(from: Vector3, to: Vector3) -> float:
	var d := Vector2(to.x - from.x, to.z - from.z)
	return fposmod(rad_to_deg(atan2(d.x, -d.y)), 360.0)


## Signed shortest angle (-180..180) from heading `a` to heading `b`.
static func delta_deg(a: float, b: float) -> float:
	return fposmod(b - a + 180.0, 360.0) - 180.0
