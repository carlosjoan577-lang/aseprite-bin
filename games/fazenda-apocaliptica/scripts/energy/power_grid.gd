class_name PowerGrid
extends RefCounted
## Pure power logic (SISTEMAS_E_REGRAS §8): no nodes, no scenes, no frames.
## Nodes: SOURCE (generator), CONSUMER (lamp), SWITCH (conducts only while closed). Cables are undirected edges.
## solve() splits the network into connected parts (a closed switch conducts, an open one is a dead end),
## then per part: supply = running sources, demand = active consumers. If demand > supply the part is
## OVERLOADED: its protection trips and nobody in it is powered. Cycles are refused at connection time.
## Ids must be valid node names (no dots): the build manager keys everything by Node.name.

enum Kind { SOURCE, CONSUMER, SWITCH }

const MAX_DEGREE: int = 6

var _kind: Dictionary = {}  ## id -> Kind
var _watts: Dictionary = {}  ## id -> float (output for sources, demand for consumers)
var _active: Dictionary = {}  ## id -> bool (source running / consumer wants power / switch closed)
var _adj: Dictionary = {}  ## id -> Array[StringName]
var _result: Dictionary = {}  ## id -> {powered, supply, demand, overload, load_share}


func add_node(id: StringName, kind: Kind, watts: float = 0.0, active: bool = true) -> bool:
	if id == &"" or _kind.has(id) or not is_finite(watts) or watts < 0.0:
		return false
	_kind[id] = kind
	_watts[id] = watts
	_active[id] = active
	_adj[id] = [] as Array[StringName]
	return true


func has_node(id: StringName) -> bool:
	return _kind.has(id)


func remove_node(id: StringName) -> void:
	if not _kind.has(id):
		return
	for other: StringName in _adj[id]:
		(_adj[other] as Array).erase(id)
	for d: Dictionary in [_kind, _watts, _active, _adj, _result]:
		d.erase(id)


func set_active(id: StringName, active: bool) -> void:
	if _kind.has(id):
		_active[id] = active


func set_watts(id: StringName, watts: float) -> void:
	if _kind.has(id) and is_finite(watts) and watts >= 0.0:
		_watts[id] = watts


func is_connected_pair(a: StringName, b: StringName) -> bool:
	return _adj.has(a) and (_adj[a] as Array).has(b)


func degree(id: StringName) -> int:
	return (_adj[id] as Array).size() if _adj.has(id) else 0


func edges() -> Array[Array]:
	var out: Array[Array] = []
	for a: StringName in _adj:
		for b: StringName in _adj[a]:
			if String(a) < String(b):
				out.append([a, b])
	return out


## Empty string when a cable between a and b is allowed, otherwise the reason.
func connect_block_reason(a: StringName, b: StringName) -> String:
	if not _kind.has(a) or not _kind.has(b):
		return "Ponto inválido"
	if a == b:
		return "Não dá para ligar nele mesmo"
	if is_connected_pair(a, b):
		return "Já estão ligados"
	if degree(a) >= MAX_DEGREE or degree(b) >= MAX_DEGREE:
		return "Conexões demais neste ponto"
	if _path_exists(a, b):
		return "Isso fecharia um laço na rede"
	return ""


func connect_nodes(a: StringName, b: StringName) -> bool:
	if not connect_block_reason(a, b).is_empty():
		return false
	(_adj[a] as Array).append(b)
	(_adj[b] as Array).append(a)
	return true


func disconnect_nodes(a: StringName, b: StringName) -> bool:
	if not is_connected_pair(a, b):
		return false
	(_adj[a] as Array).erase(b)
	(_adj[b] as Array).erase(a)
	return true


## Recomputes every part of the network. Read results with is_powered / info.
func solve() -> void:
	_result.clear()
	var seen: Dictionary = {}
	for start: StringName in _kind:
		if seen.has(start):
			continue
		var part: Array[StringName] = []
		var stack: Array[StringName] = [start]
		seen[start] = true
		while not stack.is_empty():
			var cur: StringName = stack.pop_back()
			part.append(cur)
			if _kind[cur] == Kind.SWITCH and not _active[cur]:
				continue  # open switch: a member of this part, but a dead end
			for n: StringName in _adj[cur]:
				if not seen.has(n):
					seen[n] = true
					stack.append(n)
		_solve_part(part)


func is_powered(id: StringName) -> bool:
	return _result.has(id) and _result[id]["powered"]


## {powered, supply, demand, overload, load_share}; empty when unknown.
func info(id: StringName) -> Dictionary:
	return _result.get(id, {})


func _solve_part(part: Array[StringName]) -> void:
	var supply: float = 0.0
	var demand: float = 0.0
	var running: int = 0
	for id in part:
		if _kind[id] == Kind.SOURCE and _active[id]:
			supply += _watts[id]
			running += 1
		elif _kind[id] == Kind.CONSUMER and _active[id]:
			demand += _watts[id]
	var overload: bool = demand > supply and demand > 0.0 and supply > 0.0
	var live: bool = supply > 0.0 and not overload
	var share: float = (demand / float(running)) if (live and running > 0) else 0.0
	for id in part:
		var powered: bool = live and _kind[id] == Kind.CONSUMER and _active[id]
		_result[id] = {"powered": powered, "supply": supply, "demand": demand, "overload": overload, "load_share": share}


func _path_exists(a: StringName, b: StringName) -> bool:
	var seen: Dictionary = {a: true}
	var stack: Array[StringName] = [a]
	while not stack.is_empty():
		var cur: StringName = stack.pop_back()
		if cur == b:
			return true
		for n: StringName in _adj[cur]:
			if not seen.has(n):
				seen[n] = true
				stack.append(n)
	return false
