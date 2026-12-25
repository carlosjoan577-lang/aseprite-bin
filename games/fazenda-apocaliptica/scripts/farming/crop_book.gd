class_name CropBook
extends Resource
## Ordered list of every crop. A plot picks the first crop whose seed the player carries.

@export var crops: Array[CropDef] = []


func for_seed(seed_id: StringName) -> CropDef:
	for c in crops:
		if c.seed_item != null and c.seed_item.id == seed_id:
			return c
	return null


func by_id(crop_id: StringName) -> CropDef:
	for c in crops:
		if c.id == crop_id:
			return c
	return null


## First crop whose seed is in `inv`, preferring `preferred` when the player has its seed.
func pick_for(inv: Inventory, preferred: CropDef = null) -> CropDef:
	if preferred != null and inv.has(preferred.seed_item.id):
		return preferred
	for c in crops:
		if inv.has(c.seed_item.id):
			return c
	return null
