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
    ("watering_can", "Regador", "Regador de lata. Enche no poço; cada rega gasta uma carga.", "TOOL", 1, 1.2, 0, 0, 0),
    ("potato_seed", "Semente de batata", "Batata-semente. Gosta de solo magro e fresco.", "SEED", 20, 0.02, 0, 0, 0),
    ("potato", "Batata", "Cresce rápido e enche a barriga depois de assada.", "FOOD", 20, 0.3, 8, 0, 0),
    ("baked_potato", "Batata assada", "Assada na brasa. Barata e confiável.", "FOOD", 10, 0.3, 32, 3, 0),
    ("tomato_seed", "Semente de tomate", "Tomate-cereja de quintal. Exige solo rico e água.", "SEED", 20, 0.005, 0, 0, 0),
    ("tomato", "Tomate", "Suculento. Recupera um pouco de saúde e vigor.", "FOOD", 20, 0.2, 10, 6, 12),
    ("wheat_seed", "Semente de trigo", "Trigo resistente: aguenta seca, esgota o solo.", "SEED", 30, 0.005, 0, 0, 0),
    ("wheat", "Trigo", "Grãos para virar pão.", "RESOURCE", 30, 0.2, 0, 0, 0),
    ("bread", "Pão", "Pão duro de trigo, assado numa chapa.", "FOOD", 10, 0.3, 45, 4, 0),
    ("salad", "Salada", "Tomate com milho cru. Refresca.", "FOOD", 10, 0.3, 24, 8, 10),
    ("repair_kit", "Kit de reparo", "Tábuas, pregos e cola de resina. Recupera uma construção inteira.", "MATERIAL", 5, 1.0, 0, 0, 0),
    ("compost", "Adubo", "Restos fermentados. Devolve nutrientes ao solo.", "RESOURCE", 20, 0.5, 0, 0, 0),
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
    ("baked_potato", "Batata assada", [("potato", 1), ("wood_log", 1)], [("baked_potato", 1)]),
    ("bread", "Pão", [("wheat", 3), ("wood_log", 1)], [("bread", 1)]),
    ("salad", "Salada", [("tomato", 2), ("corn", 1)], [("salad", 1)]),
    ("compost", "Adubo", [("corn", 2)], [("compost", 1)]),
    ("repair_kit", "Kit de reparo", [("plank", 2), ("scrap_metal", 1)], [("repair_kit", 1)], "workbench"),
]
for rid, name, ins, outs, *rest in RECIPES:
    station = rest[0] if rest else ""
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
        f'\n[resource]\nscript = ExtResource("recipe")\nid = &"{rid}"\ndisplay_name = "{name}"\n' + (f'station = &"{station}"\n' if station else "") +
        f'inputs = Array[ExtResource("stack")]([{", ".join(f"SubResource(\"{s}\")" for s in refs_in)}])\n'
        f'outputs = Array[ExtResource("stack")]([{", ".join(f"SubResource(\"{s}\")" for s in refs_out)}])\n')
open(f"{root}/resources/recipes/recipe_book.tres", "w").write(
    '[gd_resource type="Resource" script_class="RecipeBook" load_steps=%d format=3]\n\n'
    '[ext_resource type="Script" path="res://scripts/inventory/recipe_book.gd" id="book"]\n[ext_resource type="Script" path="res://scripts/inventory/recipe_def.gd" id="recipe"]\n'
    % (len(RECIPES) + 3)
    + "".join(f'[ext_resource type="Resource" path="res://resources/recipes/{r[0]}.tres" id="r_{r[0]}"]\n' for r in RECIPES)
    + '\n[resource]\nscript = ExtResource("book")\nrecipes = Array[ExtResource("recipe")]([' + ", ".join(f'ExtResource("r_{r[0]}")' for r in RECIPES) + '])\n')
# crop id, name, seed, yield, yield_amount, seed_return, stages, water drain/s, nutrient use, wither after (s), threshold
CROPS = [
    ("corn", "Milho", 3, 1, (45, 90), 0.008333, 0.25, 240, 0.5),
    ("potato", "Batata", 4, 2, (30, 60), 0.0070, 0.18, 300, 0.45),
    ("tomato", "Tomate", 4, 2, (60, 120, 60), 0.0110, 0.32, 160, 0.55),
    ("wheat", "Trigo", 5, 2, (40, 80), 0.0060, 0.30, 420, 0.4),
]
for cid, name, ya, sr, stages, drain, nuse, wither, thr in CROPS:
    open(f"{root}/resources/crops/{cid}.tres", "w").write(
        '[gd_resource type="Resource" script_class="CropDef" load_steps=4 format=3]\n\n'
        '[ext_resource type="Script" path="res://scripts/farming/crop_def.gd" id="crop"]\n'
        f'[ext_resource type="Resource" path="res://resources/items/{cid}_seed.tres" id="seed"]\n'
        f'[ext_resource type="Resource" path="res://resources/items/{cid}.tres" id="yield"]\n\n[resource]\n'
        f'script = ExtResource("crop")\nid = &"{cid}"\ndisplay_name = "{name}"\nseed_item = ExtResource("seed")\nyield_item = ExtResource("yield")\n'
        f'yield_amount = {ya}\nseed_return = {sr}\nstage_durations = PackedFloat32Array({", ".join(str(x) for x in stages)})\n'
        f'moisture_drain = {drain}\nwater_threshold = {thr}\nnutrient_use = {nuse}\nwither_after = {float(wither)}\n')
open(f"{root}/resources/crops/crop_book.tres", "w").write(
    f'[gd_resource type="Resource" script_class="CropBook" load_steps={len(CROPS) + 2} format=3]\n\n'
    '[ext_resource type="Script" path="res://scripts/farming/crop_book.gd" id="book"]\n[ext_resource type="Script" path="res://scripts/farming/crop_def.gd" id="crop"]\n'
    + "".join(f'[ext_resource type="Resource" path="res://resources/crops/{c[0]}.tres" id="c_{c[0]}"]\n' for c in CROPS)
    + '\n[resource]\nscript = ExtResource("book")\ncrops = Array[ExtResource("crop")]([' + ", ".join(f'ExtResource("c_{c[0]}")' for c in CROPS) + '])\n')
print("data written")
