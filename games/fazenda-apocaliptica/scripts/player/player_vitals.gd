class_name PlayerVitals
extends Node
## Health, stamina and food. Food/health run on simulated time (GameClock.ticked), stamina on real
## physics time because it follows the player's actions. Long ticks are integrated in bounded steps,
## so one big advance equals many small ones.

signal changed
signal food_state_changed(state: StringName)  ## &"ok", &"hungry", &"starving"
signal exhausted_changed(exhausted: bool)
signal died
signal damaged(amount: float)

@export var config: VitalsConfig

var health: float
var stamina: float
var food: float
var dead: bool = false
var exhausted: bool = false

var _since_spend: float = 0.0
var _food_state: StringName = &"ok"


func _ready() -> void:
	if config == null:
		config = VitalsConfig.new()
	_reset()
	GameClock.ticked.connect(_on_clock)


func _reset() -> void:
	health = config.max_health
	stamina = config.max_stamina
	food = config.max_food
	dead = false
	exhausted = false
	_since_spend = 0.0
	_food_state = &"ok"


func food_state() -> StringName:
	return _food_state


func can_sprint() -> bool:
	return not dead and not exhausted and stamina > 0.0


## Called every physics tick by the player with the real delta.
func tick_stamina(delta: float, sprinting: bool) -> void:
	if dead:
		return
	var before: float = stamina
	if sprinting:
		stamina = maxf(stamina - config.sprint_drain * delta, 0.0)
		_since_spend = 0.0
	else:
		_since_spend += delta
		if _since_spend >= config.regen_delay:
			stamina = minf(stamina + config.stamina_regen * delta, config.max_stamina)
	_update_exhaustion()
	if stamina != before:
		changed.emit()


## Spends stamina for a discrete action (jump). Refused (false) when there is not enough.
func try_spend_stamina(cost: float) -> bool:
	if dead or exhausted or stamina < cost:
		return false
	stamina -= cost
	_since_spend = 0.0
	_update_exhaustion()
	changed.emit()
	return true


func take_damage(amount: float) -> void:
	if dead or not is_finite(amount) or amount <= 0.0:
		return
	health = maxf(health - amount, 0.0)
	damaged.emit(amount)
	_check_death()
	changed.emit()


func heal(amount: float) -> void:
	if dead or not is_finite(amount) or amount <= 0.0:
		return
	health = minf(health + amount, config.max_health)
	changed.emit()


## True if using the item would change something (avoids wasting food at full stats).
func can_consume(item: ItemDef) -> bool:
	if dead or item == null or not item.is_consumable():
		return false
	return (item.food_value > 0.0 and food < config.max_food) \
		or (item.health_value > 0.0 and health < config.max_health) \
		or (item.stamina_value > 0.0 and stamina < config.max_stamina)


func consume(item: ItemDef) -> bool:
	if not can_consume(item):
		return false
	if item.food_value > 0.0:
		Sfx.play("eat", -3.0)
	food = minf(food + item.food_value, config.max_food)
	health = minf(health + item.health_value, config.max_health)
	stamina = minf(stamina + item.stamina_value, config.max_stamina)
	_update_exhaustion()
	_update_food_state()
	changed.emit()
	return true


## Loads saved values (already validated by the caller): clears death/exhaustion flags first.
func load_state(new_health: float, new_stamina: float, new_food: float) -> void:
	_reset()
	health = clampf(new_health, 0.01, config.max_health)
	stamina = clampf(new_stamina, 0.0, config.max_stamina)
	food = clampf(new_food, 0.0, config.max_food)
	_update_exhaustion()
	_update_food_state()
	changed.emit()


## Brings the player back after death with a fraction of the maximums.
func revive(health_ratio: float, food_ratio: float) -> void:
	_reset()
	health = config.max_health * clampf(health_ratio, 0.01, 1.0)
	food = config.max_food * clampf(food_ratio, 0.0, 1.0)
	_update_food_state()
	changed.emit()


func _on_clock(sim_delta: float) -> void:
	if dead:
		return
	var left: float = sim_delta
	while left > 0.0 and not dead:
		var dt: float = minf(left, config.max_step)
		_step(dt)
		left -= dt
	_update_food_state()
	changed.emit()


func _step(dt: float) -> void:
	var fed_time: float = dt if config.food_drain <= 0.0 else minf(dt, food / (config.food_drain * Difficulty.value("hunger")))
	food = maxf(food - config.food_drain * Difficulty.value("hunger") * dt, 0.0)
	var starving_time: float = dt - fed_time
	if starving_time > 0.0:
		health = maxf(health - config.starve_damage * starving_time, 0.0)
		_check_death()
	elif food / config.max_food >= config.regen_min_food_ratio and health < config.max_health:
		health = minf(health + config.health_regen * dt, config.max_health)


func _check_death() -> void:
	if health <= 0.0 and not dead:
		dead = true
		died.emit()


func _update_exhaustion() -> void:
	var next: bool = exhausted
	if stamina <= 0.0:
		next = true
	elif exhausted and stamina >= config.max_stamina * config.exhausted_recover_ratio:
		next = false
	if next != exhausted:
		exhausted = next
		exhausted_changed.emit(exhausted)


func _update_food_state() -> void:
	var state: StringName = &"ok"
	if food <= 0.0:
		state = &"starving"
	elif food / config.max_food <= config.hungry_ratio:
		state = &"hungry"
	if state != _food_state:
		_food_state = state
		food_state_changed.emit(state)
