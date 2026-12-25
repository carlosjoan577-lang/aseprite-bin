extends TestSuite
## Inventory and crafting rules, no scene needed.


func _item(id: String, stack: int = 10) -> ItemDef:
	var it := ItemDef.new()
	it.id = StringName(id)
	it.display_name = id
	it.stack_size = stack
	return it


func _stack(item: ItemDef, n: int) -> ItemStack:
	var s := ItemStack.new()
	s.item = item
	s.count = n
	return s


func test_add_fills_stacks_then_new_slots_and_reports_leftover() -> void:
	var inv := Inventory.new(3)
	var log := _item("log", 10)
	check(inv.add(log, 25) == 0, "25 logs fit in 3 slots of 10")
	check(inv.get_count(0) == 10 and inv.get_count(1) == 10 and inv.get_count(2) == 5, "stacks 10/10/5")
	check(inv.add(log, 10) == 5, "only 5 more fit, leftover 5")
	check(inv.count(&"log") == 30, "total 30")
	check(inv.free_space_for(log) == 0, "no space left")
	check(not inv.can_add(log, 1), "cannot add when full")


func test_invalid_add_changes_nothing() -> void:
	var inv := Inventory.new(2)
	var log := _item("log")
	var fired: Array[int] = [0]
	inv.changed.connect(func() -> void: fired[0] += 1)
	check(inv.add(null, 3) == 3, "null item returns the amount")
	check(inv.add(log, 0) == 0 and inv.add(log, -4) == 0, "non-positive amounts are no-ops")
	check(inv.count(&"log") == 0 and fired[0] == 0, "no state change, no signal")
	inv.add(log, 2)
	check(fired[0] == 1, "one signal for a real change")


func test_remove_is_all_or_nothing() -> void:
	var inv := Inventory.new(3)
	var log := _item("log", 4)
	inv.add(log, 9)
	check(not inv.remove(&"log", 10), "cannot remove more than owned")
	check(inv.count(&"log") == 9, "nothing removed on failure")
	check(not inv.remove(&"log", 0) and not inv.remove(&"log", -1), "non-positive rejected")
	check(inv.remove(&"log", 6), "removes across stacks")
	check(inv.count(&"log") == 3, "3 left")
	check(not inv.remove(&"stone", 1), "unknown id fails")


func test_move_merge_swap_and_invalid() -> void:
	var inv := Inventory.new(4)
	var a := _item("a", 5)
	var b := _item("b", 5)
	inv.add(a, 3)
	inv.add(b, 2)
	check(inv.move(0, 3), "move to empty slot")
	check(inv.get_item(3) == a and inv.get_item(0) == null, "slot 3 holds a")
	check(inv.move(3, 1), "swap with b")
	check(inv.get_item(1) == a and inv.get_item(3) == b, "swapped")
	inv.add(a, 3)  # tops up slot 1 to 5, 1 into a new slot
	check(inv.get_count(1) == 5, "slot 1 full")
	var other: int = -1
	for i in 4:
		if i != 1 and inv.get_item(i) == a:
			other = i
	check(other >= 0 and inv.get_count(other) == 1, "remainder in another slot")
	check(not inv.move(other, 1), "merge into a full stack is refused")
	check(not inv.move(1, 1) and not inv.move(-1, 2) and not inv.move(0, 9), "invalid moves refused")
	var tail := Inventory.new(3)
	tail.add(a, 5)
	tail.split(0, 3)
	check(tail.move(1, 0), "merge partial stacks")
	check(tail.get_count(0) == 5 and tail.get_item(1) == null, "merged into 5, source emptied")


func test_split() -> void:
	var inv := Inventory.new(2)
	var a := _item("a", 10)
	inv.add(a, 7)
	check(inv.split(0, 3) == 1, "split goes to the first empty slot")
	check(inv.get_count(0) == 4 and inv.get_count(1) == 3, "4 + 3")
	check(inv.split(0, 1) == -1, "no empty slot left")
	check(inv.split(1, 3) == -1 and inv.split(1, 0) == -1, "cannot split everything or nothing")
	check(inv.count(&"a") == 7, "total unchanged")


func test_snapshot_restore_and_can_add_all() -> void:
	var inv := Inventory.new(2)
	var a := _item("a", 4)
	var b := _item("b", 4)
	inv.add(a, 4)
	var snap := inv.snapshot()
	inv.add(b, 4)
	inv.restore(snap)
	check(inv.count(&"b") == 0 and inv.count(&"a") == 4, "restored")
	check(inv.can_add_all([_stack(b, 4)] as Array[ItemStack]), "one stack fits")
	check(not inv.can_add_all([_stack(b, 4), _stack(a, 1)] as Array[ItemStack]), "two stacks do not fit together")
	check(inv.count(&"a") == 4 and inv.count(&"b") == 0, "can_add_all leaves no side effects")


func _recipe(inputs: Array[ItemStack], outputs: Array[ItemStack], station: StringName = &"") -> RecipeDef:
	var r := RecipeDef.new()
	r.id = &"test"
	r.display_name = "Teste"
	r.inputs = inputs
	r.outputs = outputs
	r.station = station
	return r


func test_crafting_success_consumes_inputs_and_delivers_outputs() -> void:
	var inv := Inventory.new(3)
	var log := _item("log")
	var plank := _item("plank")
	inv.add(log, 3)
	var r := _recipe([_stack(log, 1)] as Array[ItemStack], [_stack(plank, 2)] as Array[ItemStack])
	check(Crafting.can_craft(inv, r), "craftable")
	var res := Crafting.craft(inv, r)
	check(res.success, "craft ok")
	check(inv.count(&"log") == 2 and inv.count(&"plank") == 2, "log 3->2, plank 0->2")


func test_crafting_failures_leave_inventory_untouched() -> void:
	var log := _item("log", 2)
	var plank := _item("plank", 2)
	var r := _recipe([_stack(log, 2)] as Array[ItemStack], [_stack(plank, 2)] as Array[ItemStack])
	var inv := Inventory.new(1)
	inv.add(log, 1)
	check(Crafting.craft(inv, r).message == "Faltam ingredientes", "missing ingredients")
	check(inv.count(&"log") == 1, "inputs untouched")
	# full inventory: removing the inputs frees the only slot, but outputs of two different items do not fit
	var two_out := _recipe([_stack(log, 2)] as Array[ItemStack], [_stack(plank, 2), _stack(_item("nail", 2), 2)] as Array[ItemStack])
	var inv2 := Inventory.new(1)
	inv2.add(log, 2)
	var res := Crafting.craft(inv2, two_out)
	check(not res.success and res.message == "Inventário cheio", "full inventory rolls back (msg=%s)" % res.message)
	check(inv2.count(&"log") == 2 and inv2.count(&"plank") == 0, "state restored after failed craft")
	var staged := _recipe(r.inputs, r.outputs, &"forge")
	var inv3 := Inventory.new(2)
	inv3.add(log, 2)
	check(not Crafting.craft(inv3, staged).success, "workstation required")
	check(Crafting.craft(inv3, staged, &"forge").success, "works at the right station")
	check(not Crafting.craft(null, r).success and not Crafting.craft(inv3, null).success, "null args rejected")


func test_real_recipe_book_is_consistent() -> void:
	var book := load("res://resources/recipes/recipe_book.tres") as RecipeBook
	check(book.recipes.size() >= 2, "recipes loaded")
	for r in book.recipes:
		check(not r.inputs.is_empty() and not r.outputs.is_empty(), "%s has inputs and outputs" % r.id)
		for s in r.inputs + r.outputs:
			check(s.item != null and s.count > 0, "%s stacks are valid" % r.id)
