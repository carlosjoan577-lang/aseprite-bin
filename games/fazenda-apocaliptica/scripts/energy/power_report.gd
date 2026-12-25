class_name PowerReport
extends RefCounted
## Read-only summary of the network a device belongs to (pure data, used by the power panel and by tests).


## {supply, demand, overload, generators[], batteries[], consumers, breakers[]} for the whole physical network of `id`.
static func build(manager: BuildManager, id: StringName) -> Dictionary:
	var ids: Array[StringName] = manager.grid.component(id)
	var gens: Array = []
	var batts: Array = []
	var breakers: Array = []
	var consumers: int = 0
	var watts: float = 0.0
	var supply: float = 0.0
	var demand: float = 0.0
	var overload: bool = false
	for n in ids:
		var st: Node = manager.structures.get(n)
		if st is Generator:
			var g := st as Generator
			gens.append({"id": String(n), "running": g.running, "fuel": g.fuel, "capacity": g.fuel_capacity, "watts": g.grid_watts(), "health": g.health_ratio()})
		elif st is Battery:
			var b := st as Battery
			batts.append({"id": String(n), "ratio": b.charge_ratio(), "flow": float(manager.grid.info(n).get("flow_w", 0.0))})
		elif st is CircuitBreaker:
			var cb := st as CircuitBreaker
			breakers.append({"id": String(n), "tripped": cb.tripped, "closed": cb.closed})
		elif st is Lamp:
			consumers += 1
			if (st as Lamp).powered:
				watts += (st as Lamp).demand_watts
		var inf: Dictionary = manager.grid.info(n)
		if not inf.is_empty():
			supply = maxf(supply, float(inf["supply"]))
			demand = maxf(demand, float(inf["demand"]))
			overload = overload or bool(inf["overload"])
	return {"supply": supply, "demand": demand, "overload": overload, "generators": gens, "batteries": batts, "breakers": breakers,
		"consumers": consumers, "lit_watts": watts, "devices": ids.size()}
