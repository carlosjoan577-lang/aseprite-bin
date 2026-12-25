class_name FuelPort
extends DeviceInteractable
## Refuel handle of a Generator: consumes one fuel item that fits entirely in the tank.

const FUEL_ITEM: StringName = &"fuel_can"


func get_prompt(_actor: Node3D) -> String:
	var g := device() as Generator
	return tr("Abastecer (%.0f/%.0f L)") % [g.fuel, g.fuel_capacity]


func _state_block_reason(actor: Node3D) -> String:
	var g := device() as Generator
	var inv: Inventory = actor.get("inventory") as Inventory
	if inv == null or not inv.has(FUEL_ITEM):
		return tr("Precisa de um galão de combustível")
	var liters: float = _liters(inv)
	if g.fuel_capacity - g.fuel < liters:
		return tr("Tanque cheio demais para um galão")
	return ""


func _perform(actor: Node3D) -> InteractResult:
	var g := device() as Generator
	var inv: Inventory = actor.get("inventory") as Inventory
	var liters: float = _liters(inv)
	inv.remove(FUEL_ITEM, 1)
	g.refuel(liters)
	g.manager.refresh()
	return InteractResult.ok(tr("Abastecido: %.0f L no tanque") % g.fuel)


func _liters(inv: Inventory) -> float:
	for i in inv.slot_count():
		var item: ItemDef = inv.get_item(i)
		if item != null and item.id == FUEL_ITEM:
			return item.fuel_liters
	return 0.0
