class_name Perception
extends RefCounted
## Pure perception math for creatures (no nodes, no physics). Line of sight is supplied by the caller.


## True if `target` is in front of the eye within range and field of view (degrees, full angle).
static func in_view(eye: Vector3, forward: Vector3, target: Vector3, max_range: float, fov_deg: float) -> bool:
	var to_target: Vector3 = target - eye
	var dist: float = to_target.length()
	if dist > max_range:
		return false
	if dist < 0.001:
		return true
	var flat_fwd := Vector3(forward.x, 0.0, forward.z).normalized()
	var flat_to := Vector3(to_target.x, 0.0, to_target.z)
	if flat_to.length() < 0.001:
		return true
	return flat_fwd.angle_to(flat_to.normalized()) <= deg_to_rad(fov_deg * 0.5)


## Hearing: horizontal distance to the noise source within the noise radius.
static func hears(ear: Vector3, source: Vector3, radius: float) -> bool:
	return Vector2(ear.x - source.x, ear.z - source.z).length() <= radius
