extends TestSuite
## PowerGrid with batteries: pure logic, no scenes.


func _grid(gen_w: float, lamp_w: float, charge: float = 0.0) -> PowerGrid:
	var g := PowerGrid.new()
	g.add_node(&"gen", PowerGrid.Kind.SOURCE, gen_w, true)
	g.add_node(&"bat", PowerGrid.Kind.BATTERY, 100.0, true)
	g.add_node(&"lamp", PowerGrid.Kind.CONSUMER, lamp_w, true)
	g.set_battery(&"bat", 1000.0, charge)
	g.connect_nodes(&"gen", &"bat")
	g.connect_nodes(&"bat", &"lamp")
	g.solve()
	return g


func test_surplus_charges_the_battery_with_losses() -> void:
	var g := _grid(100.0, 25.0, 0.0)
	check(g.is_powered(&"lamp"), "lamp powered")
	check_near(g.info(&"bat")["flow_w"], 75.0, 0.001, "75 W of surplus charges (capped by the 100 W rate)")
	g.step(10.0)
	check_near(g.battery_charge(&"bat"), 75.0 * PowerGrid.CHARGE_EFFICIENCY * 10.0, 0.001, "stored with efficiency")
	check_near(g.info(&"gen")["load_share"], 100.0, 0.001, "the generator carries load + charging")


func test_battery_covers_a_stopped_generator_until_empty() -> void:
	var g := _grid(100.0, 25.0, 100.0)
	g.set_active(&"gen", false)
	g.solve()
	check(g.is_powered(&"lamp"), "battery alone powers the lamp")
	check_near(g.info(&"bat")["flow_w"], -25.0, 0.001, "discharging 25 W")
	var changed := g.step(3.0)
	check(not changed and absf(g.battery_charge(&"bat") - 25.0) < 0.001, "25 left after 3 s")
	changed = g.step(2.0)
	check(changed and g.battery_charge(&"bat") == 0.0, "reports the moment it empties")
	g.solve()
	check(not g.is_powered(&"lamp"), "dark once empty")


func test_battery_adds_capability_before_overload() -> void:
	var g := _grid(100.0, 150.0, 500.0)
	check(g.is_powered(&"lamp") and not g.info(&"lamp")["overload"], "100 W generator + 100 W battery carry 150 W")
	check_near(g.info(&"bat")["flow_w"], -50.0, 0.001, "battery supplies the 50 W gap")
	var h := _grid(100.0, 250.0, 500.0)
	check(h.info(&"lamp")["overload"] and not h.is_powered(&"lamp"), "250 W exceeds 200 W total: overload")


func test_full_battery_stops_charging_and_clamps() -> void:
	var g := _grid(100.0, 25.0, 999.0)
	g.step(100.0)
	check(g.battery_charge(&"bat") == 1000.0, "clamped at capacity")
	g.solve()
	check_near(g.info(&"bat")["flow_w"], 0.0, 0.001, "no flow when full")
	check_near(g.info(&"gen")["load_share"], 25.0, 0.001, "generator back to just the load")


func test_component_ignores_switch_state_and_rejects_bad_battery_data() -> void:
	var g := PowerGrid.new()
	g.add_node(&"a", PowerGrid.Kind.SOURCE, 10.0, true)
	g.add_node(&"s", PowerGrid.Kind.SWITCH, 0.0, false)
	g.add_node(&"b", PowerGrid.Kind.BATTERY, 10.0, true)
	g.connect_nodes(&"a", &"s")
	g.connect_nodes(&"s", &"b")
	check(g.component(&"a").size() == 3, "physical component includes past an open switch")
	g.set_battery(&"b", NAN, 5.0)
	check(g.battery_capacity(&"b") == 0.0, "NaN capacity ignored")
	g.set_battery(&"a", 100.0, 5.0)
	check(g.battery_capacity(&"a") == 0.0, "only batteries take battery data")
	check(g.component(&"nope").is_empty(), "unknown id is empty")
	check(not g.step(NAN) and not g.step(-1.0), "bad dt ignored")
