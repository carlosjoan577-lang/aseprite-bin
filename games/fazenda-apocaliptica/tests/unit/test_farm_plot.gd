extends TestSuite
## FarmPlot growth is driven by simulated time only.

var _plot: FarmPlot
var _crop: CropDef


func _make(planted: bool = true) -> FarmPlot:
	_crop = (load("res://resources/crops/corn.tres") as CropDef).duplicate() as CropDef
	_plot = FarmPlot.new()
	_plot.crop = _crop
	_plot.object_id = &"test.plot"
	_plot.nutrients = (1.0 - FarmPlot.MIN_GROWTH_RATE) / (FarmPlot.MAX_GROWTH_RATE - FarmPlot.MIN_GROWTH_RATE)  # growth rate exactly 1
	tree.root.add_child(_plot)
	await tree.process_frame
	if planted:
		_plot.state = FarmPlot.State.PLANTED
		_plot.moisture = 1.0
	return _plot


func _drop() -> void:
	_plot.queue_free()


func test_corn_data_is_valid() -> void:
	await _make()
	check(_crop.seed_item != null and _crop.yield_item != null, "items set")
	check_near(_crop.total_growth_time(), 135.0, 0.001, "135 s to ripe")
	check(_crop.stage_for(0.0) == 0 and _crop.stage_for(44.9) == 0, "stage 0")
	check(_crop.stage_for(45.0) == 1 and _crop.stage_for(134.0) == 1, "stage 1")
	check(_crop.stage_for(135.0) == 2, "ripe stage")
	_drop()


func test_growth_stops_when_moisture_runs_out() -> void:
	var p := await _make()
	_crop.wither_after = 1.0e9  # withering has its own test
	p.simulate(500.0)  # one watering lasts 120 s
	check_near(p.growth, 120.0, 0.05, "grew only while wet (growth=%.2f)" % p.growth)
	check(p.moisture == 0.0 and not p.is_ripe(), "dry and not ripe")
	p.moisture = 1.0
	p.simulate(500.0)
	check(p.is_ripe() and p.growth <= 135.001, "second watering finishes it, growth capped")
	_drop()


func test_chunked_ticks_equal_one_big_tick() -> void:
	var a := await _make()
	a.simulate(100.0)
	var big := a.growth
	var bigm := a.moisture
	a.growth = 0.0
	a.moisture = 1.0
	for i in 100:
		a.simulate(1.0)
	check_near(a.growth, big, 0.01, "growth equal")
	check_near(a.moisture, bigm, 0.001, "moisture equal")
	_drop()


func test_wild_and_tilled_plots_do_not_grow() -> void:
	var p := await _make(false)
	p.simulate(1000.0)
	check(p.growth == 0.0 and p.state == FarmPlot.State.WILD, "wild stays wild")
	p.state = FarmPlot.State.TILLED
	p.simulate(1000.0)
	check(p.growth == 0.0, "tilled empty plot has no growth")
	p.simulate(-5.0)
	p.simulate(NAN)
	check(p.growth == 0.0, "invalid deltas ignored")
	_drop()


func test_state_roundtrip_and_rejection_of_bad_data() -> void:
	var p := await _make()
	p.simulate(60.0)
	var d := p.to_dict()
	var q := await _make(false)
	check(q.from_dict(d), "valid dict loads")
	check(q.state == FarmPlot.State.PLANTED and absf(q.growth - float(d["growth"])) < 0.001 and absf(q.moisture - float(d["moisture"])) < 0.001, "state equal to the saved dict")
	check(not q.from_dict({}), "empty dict rejected")
	check(not q.from_dict({"v": 99, "state": 1, "growth": 0.0, "moisture": 0.0}), "unknown version rejected")
	check(not q.from_dict({"v": 1, "state": 7, "growth": 0.0, "moisture": 0.0}), "bad state rejected")
	check(not q.from_dict({"v": 1, "state": 1, "growth": NAN, "moisture": 0.0}), "NaN rejected")
	check(not q.from_dict({"v": 1, "state": "x", "growth": 0.0, "moisture": 0.0}), "wrong type rejected")
	check(absf(q.growth - float(d["growth"])) < 0.001, "failed loads change nothing")
	q.queue_free()
	_drop()
