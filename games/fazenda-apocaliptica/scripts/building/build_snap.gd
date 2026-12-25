class_name BuildSnap
extends RefCounted
## Pure snapping maths (no physics, testable without a world).
## neighbours: Array of {"part": BuildPartDef, "xf": Transform3D}. Returns the snapped transform (or `raw` unchanged).

const MAX_GRID_PULL_FACTOR: float = 0.75  ## of the cell diagonal
const MAX_EDGE_PULL: float = 1.1  ## metres


static func snap(part: BuildPartDef, raw: Transform3D, neighbours: Array) -> Transform3D:
	if part == null:
		return raw
	if part.snap_grid != Vector2.ZERO:
		var g: Variant = _grid(part, raw, neighbours)
		if g != null:
			return g
	if part.snap_edge:
		var e: Variant = _edge(part, raw, neighbours)
		if e != null:
			return e
	return raw


static func _grid(part: BuildPartDef, raw: Transform3D, neighbours: Array) -> Variant:
	var cell: Vector2 = part.snap_grid
	var best: Variant = null
	var best_d: float = cell.length() * MAX_GRID_PULL_FACTOR
	for n: Dictionary in neighbours:
		var np: BuildPartDef = n["part"]
		if np.snap_grid != cell:
			continue
		var nx: Transform3D = n["xf"]
		var local: Vector3 = nx.basis.inverse() * (raw.origin - nx.origin)
		var k := Vector2(roundf(local.x / cell.x), roundf(local.z / cell.y))
		if k == Vector2.ZERO:
			continue  # that is the neighbour itself
		var pos: Vector3 = nx.origin + nx.basis * Vector3(k.x * cell.x, 0.0, k.y * cell.y)
		pos.y = nx.origin.y if absf(raw.origin.y - nx.origin.y) < 0.35 else raw.origin.y
		var d: float = pos.distance_to(raw.origin)
		if d < best_d:
			best_d = d
			best = Transform3D(nx.basis, pos)
	return best


static func _edge(part: BuildPartDef, raw: Transform3D, neighbours: Array) -> Variant:
	var best: Variant = null
	var best_d: float = MAX_EDGE_PULL
	for n: Dictionary in neighbours:
		var np: BuildPartDef = n["part"]
		if np.snap_grid == Vector2.ZERO or np.snap_edge:
			continue
		var nx: Transform3D = n["xf"]
		var half := Vector2(np.snap_grid.x * 0.5, np.snap_grid.y * 0.5)
		# [offset in neighbour space, extra yaw so the part's long axis (x) runs along the edge]
		for e: Array in [[Vector3(0, 0, half.y), 0.0], [Vector3(0, 0, -half.y), 0.0], [Vector3(half.x, 0, 0), PI * 0.5], [Vector3(-half.x, 0, 0), PI * 0.5]]:
			var pos: Vector3 = nx.origin + nx.basis * (e[0] as Vector3)
			pos.y = nx.origin.y + np.size.y
			var d: float = Vector2(pos.x - raw.origin.x, pos.z - raw.origin.z).length()
			if d < best_d:
				best_d = d
				best = Transform3D(nx.basis * Basis(Vector3.UP, float(e[1])), pos)
	return best
