class_name GeneratorToggle
extends DeviceInteractable
## Start/stop handle of a Generator.


func get_prompt(_actor: Node3D) -> String:
	return tr("Desligar gerador") if (device() as Generator).running else tr("Ligar gerador")


func _state_block_reason(_actor: Node3D) -> String:
	var g := device() as Generator
	if not g.running and g.fuel <= 0.0:
		return tr("Sem combustível")
	return ""


func _perform(_actor: Node3D) -> InteractResult:
	var g := device() as Generator
	if g.running:
		g.stop()
	else:
		g.start()
	g.manager.refresh()
	return InteractResult.ok(tr("Gerador ligado") if g.running else tr("Gerador desligado"))
