"""Writes the data resources (items, recipes, crops) as .tres. Data lives in the .tres files; this script exists so
the tables below stay reviewable and reproducible. Usage (from tools/): python3 gen_data.py .."""
import sys
root = sys.argv[1]
RES = "RESOURCE FOOD SEED TOOL MATERIAL".split()

# id, name, description, category, stack, weight, food, health, stamina
ITEMS = [
    ("wood_log", "Lenha", "Um tronco partido, seco o bastante para queimar.", "RESOURCE", 10, 2.0, 0, 0, 0),
    ("stone", "Pedra", "Pedra de tamanho bom para construção.", "RESOURCE", 20, 1.5, 0, 0, 0),
    ("scrap_metal", "Sucata", "Chapas e peças de metal enferrujado.", "RESOURCE", 20, 0.5, 0, 0, 0),
    ("plank", "Tábua", "Tábua serrada de forma tosca.", "MATERIAL", 20, 1.0, 0, 0, 0),
    ("ration", "Lata de conserva", "Comida enlatada. Ainda fecha direito.", "FOOD", 5, 0.4, 35, 0, 0),
    ("corn_seed", "Semente de milho", "Sementes para uma cova de milho.", "SEED", 20, 0.01, 0, 0, 0),
    ("corn", "Milho", "Espigas colhidas. Dá para comer cru, mas rende pouco.", "FOOD", 20, 0.3, 12, 0, 0),
    ("roasted_corn", "Milho assado", "Milho assado na brasa. Enche e faz bem.", "FOOD", 10, 0.3, 40, 4, 0),
    ("fuel_can", "Galão de combustível", "Dez litros de combustível para o gerador.", "RESOURCE", 3, 8.0, 0, 0, 0),
    ("hoe", "Enxada", "Serve para preparar o solo.", "TOOL", 1, 1.5, 0, 0, 0),
    ("watering_can", "Regador", "Regador de lata. Nenhum poço por perto ainda: está sempre cheio.", "TOOL", 1, 1.2, 0, 0, 0),
]
ITEM_SCRIPT = "res://scripts/inventory/item_def.gd"
for i, name, desc, cat, stack, w, food, hp, st in ITEMS:
    open(f"{root}/resources/items/{i}.tres", "w").write(
        f'[gd_resource type="Resource" script_class="ItemDef" load_steps=2 format=3]\n\n'
        f'[ext_resource type="Script" path="{ITEM_SCRIPT}" id="1_item"]\n\n[resource]\nscript = ExtResource("1_item")\n'
        f'id = &"{i}"\ndisplay_name = "{name}"\ndescription = "{desc}"\ncategory = {RES.index(cat)}\nstack_size = {stack}\n'
        f'weight = {w}\nfuel_liters = {10.0 if i == "fuel_can" else 0.0}\nfood_value = {float(food)}\nhealth_value = {float(hp)}\nstamina_value = {float(st)}\n')

# recipes: id, name, inputs [(item, n)], outputs [(item, n)]
RECIPES = [
    ("plank", "Tábua", [("wood_log", 1)], [("plank", 2)]),
    ("roasted_corn", "Milho assado", [("corn", 1), ("wood_log", 1)], [("roasted_corn", 1)]),
]
for rid, name, ins, outs in RECIPES:
    exts, subs, refs_in, refs_out = {}, [], [], []
    def ext(item):
        exts.setdefault(item, f"item_{item}")
        return exts[item]
    def stack(item, n):
        sid = f"Stack_{len(subs)}"
        subs.append(f'[sub_resource type="Resource" id="{sid}"]\nscript = ExtResource("stack")\nitem = ExtResource("{ext(item)}")\ncount = {n}\n')
        return sid
    refs_in = [stack(i, n) for i, n in ins]
    refs_out = [stack(i, n) for i, n in outs]
    head = ('[ext_resource type="Script" path="res://scripts/inventory/recipe_def.gd" id="recipe"]\n'
            '[ext_resource type="Script" path="res://scripts/inventory/item_stack.gd" id="stack"]\n'
            + "".join(f'[ext_resource type="Resource" path="res://resources/items/{i}.tres" id="{e}"]\n' for i, e in exts.items()))
    n = 1 + len(exts) + len(subs) + 2
    open(f"{root}/resources/recipes/{rid}.tres", "w").write(
        f'[gd_resource type="Resource" script_class="RecipeDef" load_steps={n} format=3]\n\n{head}\n' + "\n".join(subs) +
        f'\n[resource]\nscript = ExtResource("recipe")\nid = &"{rid}"\ndisplay_name = "{name}"\n'
        f'inputs = Array[ExtResource("stack")]([{", ".join(f"SubResource(\"{s}\")" for s in refs_in)}])\n'
        f'outputs = Array[ExtResource("stack")]([{", ".join(f"SubResource(\"{s}\")" for s in refs_out)}])\n')
open(f"{root}/resources/recipes/recipe_book.tres", "w").write(
    '[gd_resource type="Resource" script_class="RecipeBook" load_steps=%d format=3]\n\n'
    '[ext_resource type="Script" path="res://scripts/inventory/recipe_book.gd" id="book"]\n[ext_resource type="Script" path="res://scripts/inventory/recipe_def.gd" id="recipe"]\n'
    % (len(RECIPES) + 3)
    + "".join(f'[ext_resource type="Resource" path="res://resources/recipes/{r[0]}.tres" id="r_{r[0]}"]\n' for r in RECIPES)
    + '\n[resource]\nscript = ExtResource("book")\nrecipes = Array[ExtResource("recipe")]([' + ", ".join(f'ExtResource("r_{r[0]}")' for r in RECIPES) + '])\n')
open(f"{root}/resources/crops/corn.tres", "w").write(
    '[gd_resource type="Resource" script_class="CropDef" load_steps=4 format=3]\n\n'
    '[ext_resource type="Script" path="res://scripts/farming/crop_def.gd" id="crop"]\n'
    '[ext_resource type="Resource" path="res://resources/items/corn_seed.tres" id="seed"]\n'
    '[ext_resource type="Resource" path="res://resources/items/corn.tres" id="yield"]\n\n[resource]\n'
    'script = ExtResource("crop")\nid = &"corn"\ndisplay_name = "Milho"\nseed_item = ExtResource("seed")\nyield_item = ExtResource("yield")\n'
    'yield_amount = 3\nseed_return = 1\nstage_durations = PackedFloat32Array(45, 90)\nmoisture_drain = 0.008333\nwater_threshold = 0.5\n')
print("data written")
