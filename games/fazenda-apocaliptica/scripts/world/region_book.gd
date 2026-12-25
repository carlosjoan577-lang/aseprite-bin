class_name RegionBook
extends Resource

@export var regions: Array[RegionDef] = []


func find(region_id: StringName) -> RegionDef:
	for r in regions:
		if r.id == region_id:
			return r
	return null


## The region containing `pos` (the smallest one when areas overlap), or null in the open wilds.
func region_at(pos: Vector3) -> RegionDef:
	var best: RegionDef = null
	for r in regions:
		if r.contains(pos) and (best == null or r.size.x * r.size.y < best.size.x * best.size.y):
			best = r
	return best
