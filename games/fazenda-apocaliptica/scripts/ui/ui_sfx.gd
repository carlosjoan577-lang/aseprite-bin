class_name UiSfx
extends RefCounted
## Adds hover/click sounds to a button (UI runs while paused; Sfx has PROCESS_MODE_ALWAYS).


static func hook(b: Button) -> Button:
	b.mouse_entered.connect(func() -> void: Sfx.play("ui_hover", -8.0))
	b.focus_entered.connect(func() -> void: Sfx.play("ui_hover", -8.0))
	b.pressed.connect(func() -> void: Sfx.play("ui_click", -4.0))
	return b
