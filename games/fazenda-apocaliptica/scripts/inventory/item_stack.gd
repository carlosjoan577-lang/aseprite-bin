class_name ItemStack
extends Resource
## An item and a count, used by recipes and crop yields.

@export var item: ItemDef
@export_range(1, 999) var count: int = 1
