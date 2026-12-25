extends TestSuite
## V001.5 on the real farm: day/night cycle, lighting, the night event, the Errante's senses/states/attack,
## light as counterplay, the club, and dawn.

const MAIN_SCENE := "res://scenes/bootstrap/main.tscn"
const CREATURE_SCENE := "res://scenes/creatures/errante.tscn"

var _main: Node3D
var _world: Node3D
var _player: Player
var _cycle: DayCycle
var _director: NightDirector
var _wall: StaticBody3D


func _boot(keep_director: bool = false) -> void:
	_main = (load(MAIN_SCENE) as PackedScene).instantiate() as Node3D
	tree.root.add_child(_main)
	await tree.process_frame
	await physics_frames(20)
	_world = _main.get("world") as Node3D
	_player = _main.get("player") as Player
	_cycle = _world.get_node("DayCycle") as DayCycle
	_director = _world.get_node("NightDirector") as NightDirector
	if not keep_director:
		_director.queue_free()
		await tree.process_frame
	_player.teleport(Vector3(0.0, 0.05, 26.0), 0.0)
	await physics_frames(5)


func _teardown() -> void:
	tree.paused = false
	for a in InputSetup.ACTIONS:
		Input.action_release(a)
	_main.queue_free()
	await tree.process_frame


func _creature(pos: Vector3, points: Array[Vector3] = []) -> Errante:
	var c := (load(CREATURE_SCENE) as PackedScene).instantiate() as Errante
	_world.add_child(c)
	c.activate(pos, points)
	return c


func _add_wall(center: Vector3, size: Vector3) -> void:
	_wall = StaticBody3D.new()
	_wall.collision_layer = 1
	var shape := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = size
	shape.shape = box
	_wall.add_child(shape)
	_world.add_child(_wall)
	_wall.global_position = center


func _place_lit_lamp(at: Vector3) -> Lamp:
	var mgr := _world.get_node("BuildManager") as BuildManager
	_player.inventory.add(load("res://resources/items/plank.tres") as ItemDef, 10)
	_player.inventory.add(load("res://resources/items/scrap_metal.tres") as ItemDef, 20)
	_player.teleport(at + Vector3(0.0, 0.05, 3.0), 0.0)
	await physics_frames(3)
	var gen := mgr.place(mgr.catalog.find(&"generator"), Transform3D(Basis(), at + Vector3(3.0, 0.0, 0.0)), _player).payload as Generator
	var lamp := mgr.place(mgr.catalog.find(&"lamp_post"), Transform3D(Basis(), at), _player).payload as Lamp
	mgr.toggle_cable(gen, lamp, _player)
	gen.refuel(10.0)
	gen.start()
	mgr.refresh()
	return lamp


# ---------------------------------------------------------------- day / night

func test_cycle_phases_signals_and_lighting() -> void:
	await _boot()
	var phases: Array = []
	_cycle.phase_changed.connect(func(p: DayClock.Phase) -> void: phases.append(p))
	var dawns: Array = []
	_cycle.day_started.connect(func(d: int) -> void: dawns.append(d))
	var sun := _world.get_node("Sun") as DirectionalLight3D
	check_near(_cycle.hour(), 17.0, 0.05, "starts at 17h")
	_cycle.set_hour(12.0)
	check(_cycle.day() == 2 and _cycle.phase == DayClock.Phase.DAY, "set_hour never goes back in time: next day noon")
	(_world.get_node("Weather") as WeatherSystem).force(WeatherModel.Type.CLEAR, true)  # compare light, not clouds
	var noon_energy: float = sun.light_energy
	_cycle.set_hour(18.5)
	check(_cycle.phase == DayClock.Phase.DUSK, "dusk")
	_cycle.set_hour(21.0)
	check(_cycle.is_night() and _cycle.phase == DayClock.Phase.NIGHT, "night")
	check(sun.light_energy < noon_energy * 0.4, "sun is dim at night (%.2f vs %.2f)" % [sun.light_energy, noon_energy])
	_cycle.set_hour(5.5)
	check(_cycle.phase == DayClock.Phase.DAWN and dawns == [3], "dawn starts day 3 (dawns=%s)" % str(dawns))
	check(phases == [DayClock.Phase.DUSK, DayClock.Phase.NIGHT, DayClock.Phase.DAWN], "phase changes fire once each, in order (%s)" % str(phases))
	await _teardown()


func test_cycle_follows_game_clock_and_ignores_bad_input() -> void:
	await _boot()
	var h0: float = _cycle.hour()
	GameClock.advance(60.0)
	check_near(fposmod(_cycle.hour() - h0, 24.0), 1.0, 0.05, "60 simulated seconds = 1 game hour")
	var e: float = _cycle.elapsed
	_cycle.advance(-5.0)
	_cycle.advance(NAN)
	check(_cycle.elapsed == e, "negative / NaN deltas ignored")
	await _teardown()


func test_hud_shows_clock() -> void:
	await _boot()
	await physics_frames(5)
	var hud := _main.get_node("Hud") as Hud
	var found := false
	for c in hud.get_children():
		if c is Label and (c as Label).text.begins_with("Dia "):
			found = true
	check(found, "HUD clock label present")
	await _teardown()


# ---------------------------------------------------------------- night director

func test_director_count_scales_with_nights() -> void:
	await _boot(true)
	check(_director.count_for_day(1) == 1 and _director.count_for_day(2) == 1, "first nights: one")
	check(_director.count_for_day(3) == 2 and _director.count_for_day(5) == 3, "grows every two nights")
	check(_director.count_for_day(99) == 3 and _director.count_for_day(0) == 1, "capped and safe")
	await _teardown()


func test_night_spawns_creatures_and_dawn_sends_them_away() -> void:
	await _boot(true)
	var msgs: Array[String] = []
	_director.message.connect(func(t: String) -> void: msgs.append(t))
	check(_director.alive_count() == 0 and not _director.night_active, "no creature in daylight")
	_cycle.set_hour(18.5)
	check(msgs.size() == 1 and msgs[0].contains("sol"), "dusk warning (%s)" % str(msgs))
	_cycle.set_hour(20.5)
	check(_director.night_active and _director.alive_count() == 1, "one creature on night 1")
	var c: Errante = _director.creatures[0]
	check(c.state == Errante.State.PATROL, "starts patrolling")
	_cycle.set_hour(5.5)
	check(not _director.night_active and c.state == Errante.State.RETREAT, "dawn: it retreats")
	await physics_frames(1800)
	check(not is_instance_valid(c), "and is gone")
	await _teardown()


func test_player_death_calms_creatures() -> void:
	await _boot(true)
	_cycle.set_hour(20.5)
	var c: Errante = _director.creatures[0]
	_player.vitals.take_damage(999.0)
	await physics_frames(2)
	check(c.state == Errante.State.RETREAT, "creature backs off after the player dies (state=%d)" % c.state)
	await _teardown()


# ---------------------------------------------------------------- creature senses and states

func test_patrol_walks_the_loop() -> void:
	await _boot()
	_player.teleport(Vector3(-24.0, 0.05, 36.0), 0.0)
	var pts: Array[Vector3] = [Vector3(12, 0, 22), Vector3(20, 0, 22), Vector3(20, 0, 30)]
	var c := _creature(pts[0], pts)
	await physics_frames(30)
	check(c.state == Errante.State.PATROL, "patrolling")
	var seen := {}
	var travelled: float = 0.0
	var last: Vector3 = c.global_position
	for i in 700:
		await tree.physics_frame
		seen[c._patrol_index] = true
		travelled += last.distance_to(c.global_position)
		last = c.global_position
	check(seen.has(1) and seen.has(2), "visited the waypoints in order (%s)" % str(seen.keys()))
	check(travelled > 14.0 and travelled < 700.0 / 60.0 * c.config.patrol_speed * 1.1, "walked at patrol speed (%.1f m)" % travelled)
	check(c.state == Errante.State.PATROL, "still patrolling, never saw the player")
	await _teardown()


func test_sight_cone_front_chase_back_ignored() -> void:
	await _boot()
	_player.teleport(Vector3(0.0, 0.05, 24.0), 0.0)
	var c := _creature(Vector3(0, 0, 32), [Vector3(0, 0, 32)])
	await physics_frames(20)
	check(c.state == Errante.State.CHASE, "player in front, 8 m: chase (state=%d)" % c.state)
	c.queue_free()
	await tree.process_frame
	var back := _creature(Vector3(0, 0, 18), [Vector3(0, 0, 18)])  # faces -z, player is behind at +z
	await physics_frames(20)
	check(back.state == Errante.State.PATROL, "player behind, outside the close-sense radius: not seen (state=%d)" % back.state)
	await _teardown()


func test_wall_blocks_sight() -> void:
	await _boot()
	_player.teleport(Vector3(0.0, 0.05, 24.0), 0.0)
	_add_wall(Vector3(0, 1.5, 28), Vector3(30, 3, 0.5))
	await physics_frames(3)  # let the physics server register the wall before anyone looks through it
	var c := _creature(Vector3(0, 0, 32), [Vector3(0, 0, 32)])
	await physics_frames(40)
	check(c.state != Errante.State.CHASE, "no line of sight through a wall (state=%d)" % c.state)
	await _teardown()


func test_close_sense_works_without_facing() -> void:
	await _boot()
	_player.teleport(Vector3(0.0, 0.05, 20.0), 0.0)
	var c := _creature(Vector3(0, 0, 18), [Vector3(0, 0, 18)])  # player 2 m behind it
	await physics_frames(20)
	check(c.state == Errante.State.CHASE, "notices the player at 2 m even from behind (state=%d)" % c.state)
	await _teardown()


func test_hears_noise_and_investigates() -> void:
	await _boot()
	_player.teleport(Vector3(-24.0, 0.05, 38.0), 0.0)
	var c := _creature(Vector3(14, 0, 24), [Vector3(14, 0, 24)])
	await physics_frames(5)
	SoundEvent.make(tree, Vector3(14, 0, 40), 10.0)
	check(c.state == Errante.State.PATROL, "noise beyond its radius is not heard")
	SoundEvent.make(tree, Vector3(14, 0, 31), 10.0)
	check(c.state == Errante.State.INVESTIGATE, "noise within the radius: investigate")
	await physics_frames(240)
	check(c.state in [Errante.State.SEARCH, Errante.State.PATROL, Errante.State.RETURN], "arrived and gave up (state=%d)" % c.state)
	check(c.global_position.z > 28.0, "it did walk toward the sound (z=%.1f)" % c.global_position.z)
	await _teardown()


func test_gives_up_when_blocked() -> void:
	await _boot()
	_player.teleport(Vector3(-24.0, 0.05, 38.0), 0.0)
	_add_wall(Vector3(14, 1.5, 28), Vector3(60, 3, 0.5))
	await physics_frames(3)
	var c := _creature(Vector3(14, 0, 30), [Vector3(14, 0, 30)])
	await physics_frames(5)
	SoundEvent.make(tree, Vector3(14, 0, 26), 10.0)
	check(c.state == Errante.State.INVESTIGATE, "investigating the sound behind the wall")
	await physics_frames(260)
	check(c.state != Errante.State.INVESTIGATE, "stuck detection ended the investigation (state=%d)" % c.state)
	await _teardown()


func test_attack_is_telegraphed_and_dodgeable() -> void:
	await _boot()
	_player.teleport(Vector3(0.0, 0.05, 24.0), 0.0)
	var c := _creature(Vector3(0, 0, 29))
	var log := {"windup": -1, "hit": -1, "frame": 0}
	c.attack_windup_started.connect(func() -> void: log["windup"] = log["frame"])
	c.attacked_player.connect(func(_d: float) -> void: log["hit"] = log["frame"])
	var hp0: float = _player.vitals.health
	for i in 400:
		log["frame"] += 1
		await tree.physics_frame
		if log["hit"] >= 0:
			break
	check(log["windup"] >= 0 and log["hit"] > log["windup"], "windup came first (%d -> %d)" % [log["windup"], log["hit"]])
	check_near((log["hit"] - log["windup"]) / 60.0, c.config.attack_windup, 0.1, "telegraph lasts the configured windup")
	check_near(hp0 - _player.vitals.health, c.config.attack_damage, 0.01, "damage as configured")
	# second attack: leave during the windup
	log["windup"] = -1
	log["hit"] = -1
	var hp1: float = _player.vitals.health
	for i in 600:
		log["frame"] += 1
		await tree.physics_frame
		if log["windup"] >= 0:
			_player.teleport(Vector3(0.0, 0.05, 34.0), 0.0)  # 4+ m away from where it swings
			break
	await physics_frames(60)
	check(log["windup"] >= 0 and _player.vitals.health >= hp1, "stepping out of range during the windup avoids the hit (hp %.1f -> %.1f)" % [hp1, _player.vitals.health])
	await _teardown()


func test_lit_lamp_keeps_creature_away() -> void:
	await _boot()
	var lamp := await _place_lit_lamp(Vector3(15, 0, 22))
	check(lamp.is_lit(), "lamp is lit")
	_player.teleport(Vector3(15.0, 0.05, 24.0), PI)  # next to the lamp, facing +z (toward the creature)
	var c := _creature(Vector3(15, 0, 38))
	var min_d: float = INF
	var hp0: float = _player.vitals.health
	for i in 900:
		await tree.physics_frame
		if is_instance_valid(c):
			min_d = minf(min_d, Vector2(c.global_position.x - lamp.global_position.x, c.global_position.z - lamp.global_position.z).length())
	check(min_d > c.config.light_avoid_radius - 1.5, "never closer than the light radius (min %.1f m)" % min_d)
	check(_player.vitals.health == hp0, "player untouched inside the light")
	await _teardown()


func test_unlit_lamp_does_not_protect() -> void:
	await _boot()
	var lamp := await _place_lit_lamp(Vector3(15, 0, 22))
	for g in tree.get_nodes_in_group(&"placed"):
		if g is Generator:
			(g as Generator).stop()
	(_world.get_node("BuildManager") as BuildManager).refresh()
	check(not lamp.is_lit(), "lamp is dark")
	_player.teleport(Vector3(15.0, 0.05, 24.0), PI)
	var c := _creature(Vector3(15, 0, 34))
	var hp0: float = _player.vitals.health
	await physics_frames(600)
	check(_player.vitals.health < hp0, "without light it reaches and hurts the player (hp %.1f)" % _player.vitals.health)
	check(c.global_position.distance_to(lamp.global_position) < 9.0, "it came through the dark lamp's area")
	await _teardown()


# ---------------------------------------------------------------- defense

func test_club_hits_staggers_flees_and_defeats() -> void:
	await _boot()
	_player.teleport(Vector3(0.0, 0.05, 26.0), 0.0)
	var melee := _player.get_node("Melee") as PlayerMelee
	var c := _creature(Vector3(0, 0, 24.2))
	await physics_frames(2)
	var defeated := [false]
	c.defeated.connect(func() -> void: defeated[0] = true)
	var hp0: float = c.health
	check(melee.swing(), "first swing connects")
	check_near(hp0 - c.health, PlayerMelee.DAMAGE, 0.001, "damage applied")
	check(c.state == Errante.State.STAGGER and not c.attacking, "stagger interrupts it")
	melee.cooldown_left = 0.0
	c.global_position = Vector3(0, 0, 24.2)
	await physics_frames(1)
	check(melee.swing() and c.health < c.config.max_health * c.config.flee_health_ratio, "second swing leaves it weak")
	await physics_frames(int(c.config.stagger_time * 60.0) + 10)
	check(c.state == Errante.State.RETREAT, "weak creature flees after the stagger (state=%d)" % c.state)
	c.global_position = Vector3(0, 0, 24.2)
	c.state = Errante.State.CHASE  # test hook: bring it back in range for the finishing blow
	melee.cooldown_left = 0.0
	await physics_frames(1)
	check(melee.swing() and c.state == Errante.State.DEFEATED and defeated[0], "third swing defeats it")
	await physics_frames(200)
	check(not is_instance_valid(c), "the body is removed")
	await _teardown()


func test_club_rules_cost_cooldown_noise_range_and_build_mode() -> void:
	await _boot()
	var melee := _player.get_node("Melee") as PlayerMelee
	var c := _creature(Vector3(0, 0, 14))  # 12 m away, in front: out of reach
	await physics_frames(2)
	var s0: float = _player.vitals.stamina
	check(not melee.swing(), "a swing at nothing misses")
	check_near(s0 - _player.vitals.stamina, PlayerMelee.STAMINA_COST, 0.5, "a swing costs stamina")
	check(melee.cooldown_left > 0.0 and not melee.can_swing(), "cooldown blocks the next swing")
	_player.vitals.stamina = 2.0
	melee.cooldown_left = 0.0
	check(not melee.swing(), "not enough stamina: refused")
	_player.vitals.stamina = 50.0
	var heard := _creature(Vector3(14, 0, 30), [Vector3(14, 0, 30)])
	_player.teleport(Vector3(14.0, 0.05, 36.0), 0.0)
	await physics_frames(2)
	melee.swing()
	check(heard.state == Errante.State.INVESTIGATE or heard.state == Errante.State.CHASE, "the swing is loud: the other creature reacts (state=%d)" % heard.state)
	var builder := _player.get_node("Builder") as BuildController
	builder.set_active(true)
	melee.cooldown_left = 0.0
	check(not melee.can_swing(), "no swinging in build mode")
	builder.set_active(false)
	await _teardown()


func test_attack_input_action_swings() -> void:
	await _boot()
	_player.teleport(Vector3(0.0, 0.05, 26.0), 0.0)
	var melee := _player.get_node("Melee") as PlayerMelee
	var c := _creature(Vector3(0, 0, 24.2))
	await physics_frames(2)
	var hp0: float = c.health
	var ev := InputEventAction.new()
	ev.action = &"attack"
	ev.pressed = true
	Input.parse_input_event(ev)
	await physics_frames(3)
	check(c.health < hp0 and melee.cooldown_left > 0.0, "the attack action (left mouse) swings the club")
	await _teardown()
