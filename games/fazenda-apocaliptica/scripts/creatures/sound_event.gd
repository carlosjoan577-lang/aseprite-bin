class_name SoundEvent
extends RefCounted
## Sound events (SISTEMAS_E_REGRAS §9/§11). Anything that makes noise calls SoundEvent.make; listeners join the
## group "noise_listeners" and implement hear_noise(position, radius).


static func make(tree: SceneTree, position: Vector3, radius: float) -> void:
	if tree != null and radius > 0.0 and position.is_finite():
		tree.call_group(&"noise_listeners", &"hear_noise", position, radius)
