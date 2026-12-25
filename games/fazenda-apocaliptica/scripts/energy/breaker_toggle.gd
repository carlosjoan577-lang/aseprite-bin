class_name BreakerToggle
extends DeviceInteractable


func get_prompt(_actor: Node3D) -> String:
	var b := device() as CircuitBreaker
	if b.tripped:
		return tr("Rearmar disjuntor (desarmou por sobrecarga)")
	return tr("Desligar disjuntor") if b.closed else tr("Ligar disjuntor")


func _perform(_actor: Node3D) -> InteractResult:
	var b := device() as CircuitBreaker
	var msg: String = b.toggle()
	b.manager.refresh()
	return InteractResult.ok(tr(msg))
