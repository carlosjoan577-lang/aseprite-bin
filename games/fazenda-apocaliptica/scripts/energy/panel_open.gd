class_name PanelOpen
extends DeviceInteractable


func get_prompt(_actor: Node3D) -> String:
	return tr("Ver painel de energia")


func _perform(actor: Node3D) -> InteractResult:
	var menu: Node = get_tree().get_first_node_in_group(&"power_panel_menu")
	if menu != null:
		menu.call(&"open", device(), actor)
	return InteractResult.ok()
