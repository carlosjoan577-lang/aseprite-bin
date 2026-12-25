class_name RecipeDef
extends Resource
## Crafting recipe as data (SISTEMAS_E_REGRAS §4): inputs, outputs, optional workstation.

@export var id: StringName = &""
@export var display_name: String = ""
@export var inputs: Array[ItemStack] = []
@export var outputs: Array[ItemStack] = []
## Required workstation id; empty = craftable anywhere. Stations arrive with V001.4.
@export var station: StringName = &""


func describe() -> String:
	var ins: PackedStringArray = []
	for s in inputs:
		ins.append("%s x%d" % [s.item.display_name, s.count])
	var outs: PackedStringArray = []
	for s in outputs:
		outs.append("%s x%d" % [s.item.display_name, s.count])
	return "%s  (%s -> %s)" % [display_name, ", ".join(ins), ", ".join(outs)]
