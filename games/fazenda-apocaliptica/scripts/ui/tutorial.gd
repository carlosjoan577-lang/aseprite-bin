class_name Tutorial
extends Node
## Contextual tips, shown once each (SISTEMAS_E_REGRAS: feedback claro). Data table below; triggers are wired
## to real game signals. The set of seen tips is saved with the game.

signal tip_shown(id: StringName, text: String)

const TIPS: Dictionary = {
	&"move": "WASD anda, Shift corre, Espaço pula. E interage com o que a mira apontar.",
	&"pickup": "Pressione E para coletar. Tab abre o inventário e a fabricação.",
	&"plot": "No canteiro: enxada prepara o solo, semente planta, regador rega.",
	&"hungry": "Você está com fome. Abra o inventário (Tab) e use uma ração ou comida.",
	&"dusk": "A noite traz criaturas. Elas evitam luz acesa: B abre o modo construção (gerador, cabo, lâmpada).",
	&"build": "Modo construção: F/Q troca a ferramenta, R gira, botão esquerdo confirma, direito cancela.",
	&"generator": "O gerador precisa de combustível: abasteça com um galão, depois ligue.",
	&"creature": "Algo te viu. Fique sob uma lâmpada acesa ou enfrente com a clava (botão esquerdo).",
	&"water": "O regador tem 6 cargas. Encha no poço (E) e regue as plantas antes que sequem.",
	&"soil": "Cada colheita gasta nutrientes. Solo fraco cresce devagar: use adubo (fabrique com milho) antes de plantar.",
	&"repair": "Construções sofrem dano das criaturas. No modo construção, escolha Reparar: tábua cura 40%, kit de reparo cura tudo (fabrique na bancada).",
	&"breaker": "O disjuntor desarma sozinho na sobrecarga. Reduza a demanda (ou ligue outro gerador/bateria) e rearme-o com E.",
	&"map": "M abre o mapa. Regiões e pontos de interesse aparecem conforme você explora; a bússola no alto mostra o rumo.",
	&"rain": "Chuva rega canteiros a céu aberto, mas apaga sua visão: neblina e tempestade também encurtam a visão das criaturas.",
	&"save": "F5 salva o jogo, F9 carrega. O jogo também salva sozinho ao amanhecer.",
}

var enabled: bool = true
var seen: Dictionary = {}
var _timer: float = 4.0
var _player: Player


func _ready() -> void:
	_player = get_parent().get("player") as Player
	if _player == null:
		return
	var inter := _player.get_node("Interactor") as PlayerInteractor
	inter.focus_changed.connect(_on_focus)
	_player.item_received.connect(func(_i: ItemDef, _n: int) -> void: trigger(&"pickup"))
	_player.vitals.food_state_changed.connect(func(s: StringName) -> void:
		if s == &"hungry":
			trigger(&"hungry"))
	(_player.get_node("Builder") as BuildController).mode_changed.connect(func(on: bool) -> void:
		if on:
			trigger(&"build"))
	_player.get_node("Builder").tool_changed.connect(func() -> void:
		if (_player.get_node("Builder") as BuildController).tool_kind() == BuildController.KIND_REPAIR:
			trigger(&"repair"))
	var wx := get_tree().get_first_node_in_group(&"weather") as WeatherSystem
	if wx != null:
		wx.weather_changed.connect(func(t: int) -> void:
			if t == WeatherModel.Type.RAIN or t == WeatherModel.Type.STORM:
				trigger(&"rain"))
	var rm := get_tree().get_first_node_in_group(&"region_manager") as RegionManager
	if rm != null:
		rm.poi_discovered.connect(func(_r: RegionDef, _n: String) -> void: trigger(&"map"))
	var cycle := get_tree().get_first_node_in_group(&"day_cycle") as DayCycle
	if cycle != null:
		cycle.phase_changed.connect(func(p: DayClock.Phase) -> void:
			if p == DayClock.Phase.DUSK:
				trigger(&"dusk"))
	get_tree().node_added.connect(_on_node_added)


func _process(delta: float) -> void:
	if _timer > 0.0:
		_timer -= delta
		if _timer <= 0.0:
			trigger(&"move")


## Shows tip `id` once. Returns true if it was shown now.
func trigger(id: StringName) -> bool:
	if not enabled or seen.has(id) or not TIPS.has(id):
		return false
	seen[id] = true
	tip_shown.emit(id, tr(TIPS[id]))
	return true


func seen_list() -> Array:
	var out: Array = []
	for id: StringName in seen:
		out.append(String(id))
	out.sort()
	return out


func restore(ids: Array) -> void:
	seen.clear()
	for id: Variant in ids:
		seen[StringName(String(id))] = true


static func valid_ids(ids: Variant) -> bool:
	if not ids is Array or (ids as Array).size() > TIPS.size():
		return false
	for id: Variant in ids:
		if not id is String or not TIPS.has(StringName(id)):
			return false
	return true


func _on_focus(target: Interactable) -> void:
	if target is DeviceInteractable and (target as DeviceInteractable).device() is CircuitBreaker:
		trigger(&"breaker")
	if target is WaterSource:
		trigger(&"water")
	elif target is FarmPlot:
		trigger(&"plot")
		if (target as FarmPlot).nutrients < FarmPlot.LOW_NUTRIENTS:
			trigger(&"soil")
	elif target is DeviceInteractable and (target as DeviceInteractable).device() is Generator:
		trigger(&"generator")


func _on_node_added(n: Node) -> void:
	if n is Errante:
		(n as Errante).state_changed.connect(func(s: Errante.State) -> void:
			if s == Errante.State.CHASE:
				trigger(&"creature"))
