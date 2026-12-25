class_name Inventory
extends RefCounted
## Slot-based inventory: add, remove, move/swap/merge, split, snapshot/restore (SISTEMAS_E_REGRAS §3).
## Mutations are validated; invalid arguments never change state. `remove` is all-or-nothing.

signal changed

var _quiet: bool = false
var _items: Array[ItemDef] = []
var _counts: Array[int] = []


func _init(slots: int = 20) -> void:
	for i in maxi(slots, 1):
		_items.append(null)
		_counts.append(0)


func slot_count() -> int:
	return _items.size()


func get_item(slot: int) -> ItemDef:
	return _items[slot] if _valid_slot(slot) else null


func get_count(slot: int) -> int:
	return _counts[slot] if _valid_slot(slot) else 0


func count(item_id: StringName) -> int:
	var total: int = 0
	for i in _items.size():
		if _items[i] != null and _items[i].id == item_id:
			total += _counts[i]
	return total


func has(item_id: StringName, amount: int = 1) -> bool:
	return count(item_id) >= amount


## How many more units of `item` fit (partial stacks of the same item plus empty slots).
func free_space_for(item: ItemDef) -> int:
	if item == null:
		return 0
	var space: int = 0
	for i in _items.size():
		if _items[i] == null:
			space += item.stack_size
		elif _items[i].id == item.id:
			space += maxi(item.stack_size - _counts[i], 0)
	return space


func can_add(item: ItemDef, amount: int) -> bool:
	return amount > 0 and free_space_for(item) >= amount


## True if every stack fits at once (used before multi-item rewards, e.g. a harvest).
func can_add_all(stacks: Array[ItemStack]) -> bool:
	return simulate(func() -> bool:
		for s in stacks:
			if s.item == null or add(s.item, s.count) > 0:
				return false
		return true)


## Runs `probe` against the current contents, then restores them exactly. No `changed` signal is emitted
## (UI listeners must not react to what-if checks). Returns the probe's result.
func simulate(probe: Callable) -> bool:
	var snap: Array = snapshot()
	_quiet = true
	var result: bool = probe.call()
	_quiet = false
	_items.assign(snap[0])
	_counts.assign(snap[1])
	return result


## Adds as much as fits (existing stacks first). Returns the leftover that did not fit.
func add(item: ItemDef, amount: int) -> int:
	if item == null or amount <= 0:
		return maxi(amount, 0)
	var left: int = amount
	for i in _items.size():
		if left == 0:
			break
		if _items[i] != null and _items[i].id == item.id and _counts[i] < item.stack_size:
			var put: int = mini(item.stack_size - _counts[i], left)
			_counts[i] += put
			left -= put
	for i in _items.size():
		if left == 0:
			break
		if _items[i] == null:
			var put: int = mini(item.stack_size, left)
			_items[i] = item
			_counts[i] = put
			left -= put
	if left != amount:
		_notify()
	return left


## Removes exactly `amount` of the item (last slots first) or nothing. Returns success.
func remove(item_id: StringName, amount: int) -> bool:
	if amount <= 0 or count(item_id) < amount:
		return false
	var left: int = amount
	for i in range(_items.size() - 1, -1, -1):
		if left == 0:
			break
		if _items[i] != null and _items[i].id == item_id:
			var take: int = mini(_counts[i], left)
			_take(i, take)
			left -= take
	_notify()
	return true


func remove_from_slot(slot: int, amount: int) -> bool:
	if not _valid_slot(slot) or amount <= 0 or _counts[slot] < amount:
		return false
	_take(slot, amount)
	_notify()
	return true


## Moves a stack: into an empty slot, merged into the same item (up to the stack size, the rest stays),
## or swapped with a different item.
func move(from: int, to: int) -> bool:
	if from == to or not _valid_slot(from) or not _valid_slot(to) or _items[from] == null:
		return false
	if _items[to] == null:
		_items[to] = _items[from]
		_counts[to] = _counts[from]
		_items[from] = null
		_counts[from] = 0
	elif _items[to].id == _items[from].id:
		var put: int = mini(_items[to].stack_size - _counts[to], _counts[from])
		if put <= 0:
			return false
		_counts[to] += put
		_take(from, put)
	else:
		var item: ItemDef = _items[to]
		var n: int = _counts[to]
		_items[to] = _items[from]
		_counts[to] = _counts[from]
		_items[from] = item
		_counts[from] = n
	_notify()
	return true


## Splits `amount` off a stack into the first empty slot. Returns the new slot or -1.
func split(slot: int, amount: int) -> int:
	if not _valid_slot(slot) or _items[slot] == null or amount <= 0 or amount >= _counts[slot]:
		return -1
	for i in _items.size():
		if _items[i] == null:
			_items[i] = _items[slot]
			_counts[i] = amount
			_counts[slot] -= amount
			_notify()
			return i
	return -1


func snapshot() -> Array:
	return [_items.duplicate(), _counts.duplicate()]


func restore(snap: Array) -> void:
	_items.assign(snap[0])
	_counts.assign(snap[1])
	_notify()


func _notify() -> void:
	if not _quiet:
		changed.emit()


func _take(slot: int, amount: int) -> void:
	_counts[slot] -= amount
	if _counts[slot] <= 0:
		_counts[slot] = 0
		_items[slot] = null


func _valid_slot(slot: int) -> bool:
	return slot >= 0 and slot < _items.size()
