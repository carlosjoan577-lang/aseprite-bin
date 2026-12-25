class_name SwitchToggle
extends DeviceInteractable


func get_prompt(_actor: Node3D) -> String:
	return tr("Desligar interruptor") if (device() as PowerSwitch).closed else tr("Ligar interruptor")


func _perform(_actor: Node3D) -> InteractResult:
	var sw := device() as PowerSwitch
	sw.set_closed(not sw.closed)
	sw.manager.refresh()
	return InteractResult.ok(tr("Interruptor ligado") if sw.closed else tr("Interruptor desligado"))
