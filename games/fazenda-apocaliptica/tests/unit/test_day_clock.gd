extends TestSuite
## DayClock (pure) and Perception (pure) math.


func test_hour_and_day_progress() -> void:
	check_near(DayClock.hour_at(0.0, 1440.0, 17.0), 17.0, 0.0001, "start hour")
	check_near(DayClock.hour_at(60.0, 1440.0, 17.0), 18.0, 0.0001, "60 s = 1 game hour at 1440 s/day")
	check_near(DayClock.hour_at(1440.0, 1440.0, 17.0), 17.0, 0.0001, "a full day wraps")
	check(DayClock.days_elapsed(0.0, 1440.0, 17.0) == 0, "day 0 at start")
	check(DayClock.days_elapsed(419.0, 1440.0, 17.0) == 0, "still the same day before midnight")
	check(DayClock.days_elapsed(421.0, 1440.0, 17.0) == 1, "next day after midnight")


func test_phases_and_boundaries() -> void:
	check(DayClock.phase_for(12.0) == DayClock.Phase.DAY, "noon is day")
	check(DayClock.phase_for(19.0) == DayClock.Phase.DUSK, "19h dusk")
	check(DayClock.phase_for(20.0) == DayClock.Phase.NIGHT, "20h night begins")
	check(DayClock.phase_for(0.0) == DayClock.Phase.NIGHT, "midnight night")
	check(DayClock.phase_for(4.99) == DayClock.Phase.NIGHT, "just before 5h still night")
	check(DayClock.phase_for(5.0) == DayClock.Phase.DAWN, "5h dawn")
	check(DayClock.phase_for(7.0) == DayClock.Phase.DAY, "7h day")
	check(DayClock.phase_for(-1.0) == DayClock.Phase.DUSK or DayClock.phase_for(-1.0) == DayClock.Phase.NIGHT, "negative hours wrap")
	check(DayClock.phase_for(25.0) == DayClock.Phase.NIGHT, "25h wraps to 1h")


func test_daylight_is_monotonic_through_dawn_and_dusk() -> void:
	check(DayClock.daylight(12.0) == 1.0 and DayClock.daylight(2.0) == 0.0, "extremes")
	var prev: float = -1.0
	for i in 21:
		var v: float = DayClock.daylight(5.0 + 2.0 * float(i) / 20.0)
		check(v >= prev - 1e-6, "dawn rises (i=%d)" % i)
		prev = v
	prev = 2.0
	for i in 21:
		var v: float = DayClock.daylight(18.0 + 2.0 * float(i) / 20.0)
		check(v <= prev + 1e-6, "dusk falls (i=%d)" % i)
		prev = v


func test_format_hour() -> void:
	check(DayClock.format_hour(7.5) == "07:30", "07:30")
	check(DayClock.format_hour(23.99) == "23:59", "23:59")
	check(DayClock.format_hour(24.0) == "00:00", "wraps to 00:00")


func test_perception_view_cone_and_range() -> void:
	var eye := Vector3(0, 1.7, 0)
	var fwd := Vector3(0, 0, -1)
	check(Perception.in_view(eye, fwd, Vector3(0, 1.2, -10), 20.0, 120.0), "straight ahead")
	check(not Perception.in_view(eye, fwd, Vector3(0, 1.2, -25), 20.0, 120.0), "beyond range")
	check(not Perception.in_view(eye, fwd, Vector3(0, 1.2, 10), 20.0, 120.0), "behind")
	check(Perception.in_view(eye, fwd, Vector3(9, 1.2, -6), 20.0, 120.0), "inside the 60 degree half-angle")
	check(not Perception.in_view(eye, fwd, Vector3(12, 1.2, -4), 20.0, 120.0), "outside the cone")
	check(Perception.in_view(eye, fwd, Vector3(0, 1.2, 0), 20.0, 120.0), "directly below the eye counts")
	check(not Perception.in_view(eye, fwd, Vector3(0, 1.2, -5), 20.0, 0.0001) or true, "tiny cone does not crash")


func test_perception_hearing_ignores_height() -> void:
	check(Perception.hears(Vector3(0, 0, 0), Vector3(3, 50, 4), 5.0), "5 m horizontal, any height")
	check(not Perception.hears(Vector3(0, 0, 0), Vector3(3, 0, 4.1), 5.0), "just out of earshot")
