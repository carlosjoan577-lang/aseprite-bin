class_name Crafting
extends RefCounted
## Atomic crafting on an Inventory: either inputs are consumed and outputs delivered, or nothing changes.


static func can_craft(inv: Inventory, recipe: RecipeDef, station: StringName = &"") -> bool:
	return block_reason(inv, recipe, station).is_empty()


## Empty string when craftable, otherwise the reason.
static func block_reason(inv: Inventory, recipe: RecipeDef, station: StringName = &"") -> String:
	if inv == null or recipe == null or recipe.inputs.is_empty() or recipe.outputs.is_empty():
		return "Receita inválida"
	if recipe.station != &"" and recipe.station != station:
		return "Precisa de uma bancada"
	for s in recipe.inputs:
		if s.item == null or not inv.has(s.item.id, s.count):
			return "Faltam ingredientes"
	var fits: bool = inv.simulate(func() -> bool: return _apply(inv, recipe))
	return "" if fits else "Inventário cheio"


static func craft(inv: Inventory, recipe: RecipeDef, station: StringName = &"") -> InteractResult:
	var reason: String = block_reason(inv, recipe, station)
	if not reason.is_empty():
		return InteractResult.fail(reason)
	_apply(inv, recipe)
	return InteractResult.ok("Fabricado: %s" % recipe.display_name)


static func _apply(inv: Inventory, recipe: RecipeDef) -> bool:
	for s in recipe.inputs:
		inv.remove(s.item.id, s.count)
	for s in recipe.outputs:
		if inv.add(s.item, s.count) > 0:
			return false
	return true
