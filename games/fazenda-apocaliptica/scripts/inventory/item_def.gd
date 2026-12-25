class_name ItemDef
extends Resource
## Item definition (SISTEMAS_E_REGRAS §3). Data only; behaviour lives in Inventory, Crafting and the player.
## Weight is data for later (carry limits are not enforced yet, capacity is slot-based).

enum Category { RESOURCE, FOOD, SEED, TOOL, MATERIAL }

@export var id: StringName = &""
@export var display_name: String = ""
@export_multiline var description: String = ""
@export var category: Category = Category.RESOURCE
@export_range(1, 999) var stack_size: int = 10
@export var weight: float = 0.0  ## kg
@export_group("Other data")
@export var fuel_liters: float = 0.0  ## fuel this item adds to a generator tank
@export_group("Use effects (consumed on use)")
@export var food_value: float = 0.0
@export var health_value: float = 0.0
@export var stamina_value: float = 0.0


func is_consumable() -> bool:
	return food_value > 0.0 or health_value > 0.0 or stamina_value > 0.0


static func category_name(c: Category) -> String:
	match c:
		Category.FOOD: return "Comida"
		Category.SEED: return "Semente"
		Category.TOOL: return "Ferramenta"
		Category.MATERIAL: return "Material"
	return "Recurso"
