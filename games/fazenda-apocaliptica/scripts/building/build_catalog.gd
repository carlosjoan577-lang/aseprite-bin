class_name BuildCatalog
extends Resource

@export var parts: Array[BuildPartDef] = []


func find(part_id: StringName) -> BuildPartDef:
	for p in parts:
		if p.id == part_id:
			return p
	return null
