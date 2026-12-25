class_name ItemDef
extends Resource
## Minimal item definition (stable ID + names). V001.3 extends it: category, icon, stack size, weight, use rules.

@export var id: StringName = &""
@export var display_name: String = ""
@export_multiline var description: String = ""
