class_name BuildValidator
extends RefCounted
## Placement rules (SISTEMAS_E_REGRAS §7). Returns the reason a placement is invalid, or "" when valid.
## Order: range -> eligible area -> collision -> materials, so the first message is the most useful.

const WORLD_LAYER: int = 1
const PLAYER_LAYER: int = 2
const BUILDABLE_LAYER: int = 16
const ZONE_LAYER: int = 32


static func validate(manager: BuildManager, part: BuildPartDef, xform: Transform3D, actor: Node3D) -> String:
	if part == null or actor == null or not is_instance_valid(actor):
		return "Nada para construir"
	if not _finite(xform):
		return "Posição inválida"
	var eye: Vector3 = _eye(actor)
	if eye.distance_to(xform.origin) > manager.max_build_distance:
		return "Longe demais"
	if not manager.in_build_zone(xform.origin):
		return "Fora da área de construção"
	if _overlaps(manager, part, xform):
		return "Bloqueado por outro objeto"
	var inv: Inventory = actor.get("inventory") as Inventory
	for s in part.cost:
		var have: int = inv.count(s.item.id) if inv != null else 0
		if have < s.count:
			return "Faltam materiais: %s %d/%d" % [s.item.display_name, have, s.count]
	return ""


static func _overlaps(manager: BuildManager, part: BuildPartDef, xform: Transform3D) -> bool:
	var box := BoxShape3D.new()
	box.size = Vector3(maxf(part.size.x - 0.1, 0.05), maxf(part.size.y - 0.1, 0.05), maxf(part.size.z - 0.1, 0.05))
	var q := PhysicsShapeQueryParameters3D.new()
	q.shape = box
	q.collision_mask = WORLD_LAYER | PLAYER_LAYER | BUILDABLE_LAYER
	q.transform = Transform3D(xform.basis, xform.origin + Vector3(0.0, part.size.y * 0.5, 0.0))
	return not manager.get_world_3d().direct_space_state.intersect_shape(q, 1).is_empty()


static func _eye(actor: Node3D) -> Vector3:
	var cam: Variant = actor.get("camera")
	return (cam as Node3D).global_position if cam is Node3D else actor.global_position


static func _finite(t: Transform3D) -> bool:
	return t.origin.is_finite() and t.basis.x.is_finite() and t.basis.y.is_finite() and t.basis.z.is_finite()
