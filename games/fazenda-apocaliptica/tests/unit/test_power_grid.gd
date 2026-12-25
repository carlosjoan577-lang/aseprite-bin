extends TestSuite
## PowerGrid logic only: no scenes.


func _grid_with(gen_w: float = 100.0, lamps: int = 1, lamp_w: float = 25.0) -> PowerGrid:
	var g := PowerGrid.new()
	g.add_node(&"gen", PowerGrid.Kind.SOURCE, gen_w, true)
	for i in lamps:
		var id := StringName("lamp%d" % i)
		g.add_node(id, PowerGrid.Kind.CONSUMER, lamp_w, true)
		g.connect_nodes(&"gen", id)
	g.solve()
	return g


func test_source_powers_connected_consumer() -> void:
	var g := _grid_with()
	check(g.is_powered(&"lamp0"), "lamp powered")
	check_near(g.info(&"lamp0")["supply"], 100.0, 0.001, "supply 100")
	check_near(g.info(&"gen")["load_share"], 25.0, 0.001, "generator load 25")


func test_not_connected_or_source_stopped_means_dark() -> void:
	var g := PowerGrid.new()
	g.add_node(&"gen", PowerGrid.Kind.SOURCE, 100.0, true)
	g.add_node(&"lamp", PowerGrid.Kind.CONSUMER, 25.0, true)
	g.solve()
	check(not g.is_powered(&"lamp"), "no cable, no power")
	g.connect_nodes(&"gen", &"lamp")
	g.set_active(&"gen", false)
	g.solve()
	check(not g.is_powered(&"lamp"), "stopped source gives nothing")
	g.set_active(&"gen", true)
	g.set_active(&"lamp", false)
	g.solve()
	check(not g.is_powered(&"lamp") and g.info(&"gen")["demand"] == 0.0, "an off consumer is neither powered nor a load")


func test_switch_conducts_only_when_closed() -> void:
	var g := PowerGrid.new()
	g.add_node(&"gen", PowerGrid.Kind.SOURCE, 100.0, true)
	g.add_node(&"sw", PowerGrid.Kind.SWITCH, 0.0, false)
	g.add_node(&"lamp", PowerGrid.Kind.CONSUMER, 25.0, true)
	g.connect_nodes(&"gen", &"sw")
	g.connect_nodes(&"sw", &"lamp")
	g.solve()
	check(not g.is_powered(&"lamp"), "open switch cuts the lamp")
	g.set_active(&"sw", true)
	g.solve()
	check(g.is_powered(&"lamp"), "closed switch passes power")
	g.set_active(&"sw", false)
	g.solve()
	check(not g.is_powered(&"lamp"), "open again, dark again")


func test_overload_trips_the_whole_part_and_recovers() -> void:
	var g := _grid_with(100.0, 5, 25.0)  # 125 W on a 100 W source
	check(g.info(&"gen")["overload"], "overload flagged")
	for i in 5:
		check(not g.is_powered(StringName("lamp%d" % i)), "lamp%d dark under overload" % i)
	g.remove_node(&"lamp4")
	g.solve()
	check(not g.info(&"gen")["overload"] and g.is_powered(&"lamp0"), "back to normal after removing a load")
	check_near(g.info(&"gen")["load_share"], 100.0, 0.001, "exactly at capacity is allowed")


func test_two_sources_share_one_part() -> void:
	var g := PowerGrid.new()
	g.add_node(&"g1", PowerGrid.Kind.SOURCE, 100.0, true)
	g.add_node(&"g2", PowerGrid.Kind.SOURCE, 100.0, true)
	g.add_node(&"hub", PowerGrid.Kind.CONSUMER, 150.0, true)
	g.connect_nodes(&"g1", &"hub")
	g.connect_nodes(&"g2", &"hub")
	g.solve()
	check(g.is_powered(&"hub"), "150 W fits on 2 x 100 W")
	check_near(g.info(&"g1")["load_share"], 75.0, 0.001, "load split evenly")


func test_independent_parts_do_not_interfere() -> void:
	var g := _grid_with(100.0, 5, 25.0)
	g.add_node(&"g2", PowerGrid.Kind.SOURCE, 50.0, true)
	g.add_node(&"solo", PowerGrid.Kind.CONSUMER, 25.0, true)
	g.connect_nodes(&"g2", &"solo")
	g.solve()
	check(g.is_powered(&"solo"), "separate network unaffected by the other overload")
	check(not g.is_powered(&"lamp0"), "overloaded network stays dark")


func test_connection_rules() -> void:
	var g := _grid_with(100.0, 2)
	check(g.connect_block_reason(&"gen", &"gen") != "", "self loop refused")
	check(g.connect_block_reason(&"gen", &"lamp0") == "Já estão ligados", "duplicate refused")
	check(g.connect_block_reason(&"lamp0", &"lamp1") == "Isso fecharia um laço na rede", "cycle refused")
	check(g.connect_block_reason(&"gen", &"ghost") == "Ponto inválido", "unknown node refused")
	check(not g.connect_nodes(&"lamp0", &"lamp1"), "connect returns false on refusal")
	g.add_node(&"a", PowerGrid.Kind.CONSUMER, 1.0)
	for i in PowerGrid.MAX_DEGREE:
		var id := StringName("x%d" % i)
		g.add_node(id, PowerGrid.Kind.CONSUMER, 1.0)
		check(g.connect_nodes(&"a", id), "link %d accepted" % i)
	g.add_node(&"extra", PowerGrid.Kind.CONSUMER, 1.0)
	check(g.connect_block_reason(&"a", &"extra") == "Conexões demais neste ponto", "degree limit")


func test_remove_node_cleans_edges_and_invalid_inputs() -> void:
	var g := _grid_with(100.0, 2)
	g.remove_node(&"gen")
	check(g.edges().is_empty() and g.degree(&"lamp0") == 0, "edges removed with the node")
	check(not g.add_node(&"lamp0", PowerGrid.Kind.CONSUMER, 1.0), "duplicate id refused")
	check(not g.add_node(&"", PowerGrid.Kind.CONSUMER, 1.0), "empty id refused")
	check(not g.add_node(&"n", PowerGrid.Kind.CONSUMER, NAN), "NaN watts refused")
	check(not g.add_node(&"n", PowerGrid.Kind.CONSUMER, -5.0), "negative watts refused")
	check(g.disconnect_nodes(&"lamp0", &"lamp1") == false, "disconnecting nothing is false")


func test_disconnect_and_result_is_deterministic() -> void:
	var g := _grid_with(100.0, 2)
	var first: Dictionary = g.info(&"lamp1").duplicate()
	g.solve()
	check(g.info(&"lamp1") == first, "solve is repeatable")
	check(g.disconnect_nodes(&"gen", &"lamp1"), "cable removed")
	g.solve()
	check(not g.is_powered(&"lamp1") and g.is_powered(&"lamp0"), "only the cut lamp goes dark")
