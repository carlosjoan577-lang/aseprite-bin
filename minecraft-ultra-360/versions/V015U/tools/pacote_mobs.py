#!/usr/bin/env python3
"""pacote_mobs.py bedrock-samples pasta_java saida.bin [previa.png]: monta ultra360_mobs.bin.

`bedrock-samples` é a cópia do repositório oficial da Mojang (modelos, animações, comportamento e peles); `pasta_java` tem
worldgen/biome e loot_table/entities do Java. O pacote é pessoal, como o de texturas: nada dele entra no repositório nem no XEX.
Tudo big-endian: "U3B1", CRC-32 do resto, largura e altura da folha, palavras de código, palavras de dados, código, dados, folha ARGB.
"""
import fnmatch, glob, json, os, re, struct, sys, zlib
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from molang import Molang
import numpy as np
from PIL import Image
# nome no Java: (arquivo do comportamento, arquivo do cliente); vazio repete o nome. A ordem é a de NOMES em jogo/src/mobs.rs
MOBS = """sheep cow pig chicken zombie skeleton creeper spider
allay armadillo axolotl bat bee blaze bogged breeze camel camel_husk cat cave_spider cod=fish,cod copper_golem creaking dolphin donkey=donkey,donkey_v3 drowned enderman endermite evoker=evocation_illager,evocation_illager
fox frog ghast glow_squid goat guardian happy_ghast hoglin horse=horse,horse_v3 husk iron_golem llama magma_cube mooshroom mule=mule,mule_v3 nautilus ocelot panda parched parrot phantom piglin piglin_brute pillager polar_bear
pufferfish rabbit ravager salmon shulker silverfish skeleton_horse=skeleton_horse,skeleton_horse_v3 slime sniffer snow_golem squid stray strider sulfur_cube tadpole tropical_fish=tropicalfish,tropicalfish turtle vex villager=villager_v2,villager_v2
vindicator wandering_trader warden witch wither_skeleton wolf zoglin zombie_horse=zombie_horse,zombie_horse_v3 zombie_nautilus zombie_villager=zombie_villager_v2,zombie_villager_v2 zombified_piglin=zombie_pigman,zombie_pigman frostbite""".split()
FAMILIAS = """player monster undead skeleton zombie villager irongolem snowgolem wolf cat ocelot fox sheep rabbit chicken creeper baby_turtle axolotl fish squid guardian illager vex pig piglin hoglin armadillo arthropod wandering_trader
cow bee frog slime magmacube endermite silverfish enderman dolphin turtle mob animal aquatic polarbear llama panda goat witch ravager warden blaze strider ghast horse spider phantom breeze nautilus copper_golem allay parrot zombie_nautilus""".split()
APELIDOS = dict(cod="fish", salmon="fish", tropicalfish="fish", pufferfish="fish", tadpole="fish", glow_squid="squid", snowman="snowgolem", iron_golem="irongolem", copper_golem="copper_golem", adult_piglin="piglin", adult_hoglin="hoglin", zombie_villager="zombie", husk="zombie", pillager="illager", evocation_illager="illager", vindicator="illager", undead_nautilus="zombie_nautilus")
# meta: número e os campos que ela usa, na ordem dos parâmetros
METAS = {n: i for i, n in enumerate("""float panic tempt breed follow_parent random_stroll look_at_player random_look_around melee_box_attack hurt_by_target nearest_attackable_target avoid_mob_type ranged_attack leap_at_target follow_owner
stay_while_sitting random_swim swim_wander swim_idle random_hover float_wander random_fly flee_sun move_to_water move_to_land squid_idle squid_flee squid_dive slime_keep_on_jumping slime_random_direction slime_attack slime_float
guardian_attack ram_attack swell random_breach circle_around_anchor swoop_attack jump_to_block follow_mob random_sitting play_dead sonic_boom summon_entity owner_hurt_by_target owner_hurt_target avoid_block eat_block
move_to_random_block stomp_attack delayed_attack charge_attack find_cover nap move_indoors move_to_village offer_flower defend_village_target random_search_and_dig croak eat_mob run_around_like_crazy fire_at_target
move_around_target jump_around_target silverfish_wake_up_friends beg roar sniff dig stalk_and_pounce_on_target raid_garden lay_egg take_flower go_home sneeze roll target_when_pushed move_towards_target move_through_village
teleport_to_owner aquatic_charge_attack charge_held_item stomp_turtle_egg squid_move_away_from_ground squid_out_of_water swim_up_for_breath follow_target_leader""".split())}
IGUAIS = dict(melee_attack="melee_box_attack", ocelotattack="melee_box_attack", nearest_prioritized_attackable_target="nearest_attackable_target", float_tempt="tempt", random_look_around_and_sit="random_sitting", look_at_entity="look_at_player", look_at_trading_player="look_at_player", stroll_towards_village="move_to_village", find_underwater_treasure="random_swim", ocelot_sit_on_block="random_sitting", lay_down="random_sitting")
ITENS = {k: v if isinstance(v, tuple) else (v, 0) for k, v in dict(wheat=296, carrot=391, potato=392, beetroot=434, wheat_seeds=295, beetroot_seeds=435, melon_seeds=362, pumpkin_seeds=361, golden_carrot=396, golden_apple=322, enchanted_golden_apple=(322, 1), apple=260, bread=297, sugar=353, hay_block=170, dandelion=37,
    beef=363, cooked_beef=364, porkchop=319, cooked_porkchop=320, chicken=365, cooked_chicken=366, mutton=423, cooked_mutton=424, rabbit=411, cooked_rabbit=412, rotten_flesh=367, cod=349, salmon=(349, 1), tropical_fish=(349, 2), clownfish=(349, 2), pufferfish=(349, 3), cooked_cod=350, cooked_salmon=(350, 1), spider_eye=375, sweet_berries=0, glow_berries=0,
    slime_ball=341, magma_cream=378, bone=352, bone_meal=(351, 15), leather=334, feather=288, string=287, gunpowder=289, arrow=262, iron_ingot=265, gold_ingot=266, gold_nugget=371, iron_nugget=452, copper_ingot=459, emerald=388, redstone=331, glowstone_dust=348, stick=280, glass_bottle=374, ender_pearl=368, blaze_rod=369, ghast_tear=370, coal=263, lead=0, saddle=0,
    prismarine_shard=409, prismarine_crystals=410, ink_sac=351, rabbit_hide=415, rabbit_foot=414, shulker_shell=0, egg=344, snowball=332, poppy=(38, 0), red_mushroom=40, brown_mushroom=39, bamboo=0, cactus=81, seagrass=0, wither_rose=823, torchflower_seeds=0, crimson_fungus=0, warped_fungus=0, vine=106, dried_kelp=0, sulfur_dust=0, totem_of_undying=0, amethyst_shard=465, honeycomb=466).items()}
# biomas do jogo e o nome no Java
BIOMAS = dict(zip([0, 1, 2, 3, 4, 5, 6, 7, 10, 11, 12, 16, 21, 23, 24, 25, 26, 27, 29, 30, 32, 34, 35, 36, 37, 38, 44, 45, 46, 132, 155, 163, 177, 178, 179, 180, 181, 182, 192],
    "ocean plains desert windswept_hills forest taiga swamp river frozen_ocean frozen_river snowy_plains beach jungle sparse_jungle deep_ocean stony_shore snowy_beach birch_forest dark_forest snowy_taiga old_growth_spruce_taiga windswept_forest savanna savanna_plateau badlands wooded_badlands warm_ocean lukewarm_ocean cold_ocean flower_forest old_growth_birch_forest windswept_savanna meadow grove snowy_slopes jagged_peaks frozen_peaks stony_peaks cherry_grove".split()))
FRIO = {10, 11, 12, 26, 30, 178, 179, 180, 181, 5, 32, 3, 34, 46}; QUENTE = {2, 21, 23, 35, 36, 163, 37, 38, 44}
BRILHO = {"blaze_body", "blaze_head", "magma_cube", "glow_squid", "creaking_eyes", "breeze_eyes", "copper_golem_eyes", "warden_bioluminescent_layer", "allay", "vex"}; OLHOS = {"enderman", "spider", "phantom", "drowned", "strider"}; VIDRO = {"slime_outer", "sulfur_cube_outer", "breeze", "slime", "breeze_wind"}; TINGE = {"wolf", "cat"}
def le(f):
    """JSON com comentários e vírgulas sobrando."""
    t = open(f, encoding="utf-8-sig").read(); o = []; i = 0; s = False
    while i < len(t):
        c = t[i]
        if s:
            o.append(c)
            if c == "\\": o.append(t[i + 1]); i += 1
            elif c == '"': s = False
        elif c == '"': s = True; o.append(c)
        elif t[i:i + 2] == "//":
            while i < len(t) and t[i] != "\n": i += 1
            continue
        elif t[i:i + 2] == "/*": i = t.index("*/", i) + 2; continue
        else: o.append(c)
        i += 1
    return json.loads(re.sub(r",(\s*[}\]])", r"\1", "".join(o)))
class Fonte:
    def __init__(s, r):
        s.r = os.path.join(r, "resource_pack"); s.b = os.path.join(r, "behavior_pack"); s.geo = {}; s.ani = {}; s.ctl = {}; s.ren = {}; cru = {}
        for f in sorted(glob.glob(s.r + "/models/entity/*.json")):
            j = le(f)
            for g in j.get("minecraft:geometry", []): d = g["description"]; s.geo[d["identifier"]] = dict(w=d.get("texture_width", 64), h=d.get("texture_height", 64), bones=g.get("bones", []))
            for n, g in j.items():
                if n.startswith("geometry."): a, _, p = n.partition(":"); cru[a] = (p, g)
        if os.path.exists(s.r + "/models/mobs.json"):
            for n, g in le(s.r + "/models/mobs.json").items():
                if n.startswith("geometry."): a, _, p = n.partition(":"); cru.setdefault(a, (p, g))
        def liga(n):
            if n in s.geo: return s.geo[n]
            p, g = cru[n]; b = liga(p) if p else dict(w=64, h=64, bones=[]); o = {x["name"].lower(): dict(x) for x in b["bones"]}
            for x in g.get("bones", []): o[x["name"].lower()] = {**o.get(x["name"].lower(), {}), **x}
            s.geo[n] = dict(w=g.get("texturewidth", b["w"]), h=g.get("textureheight", b["h"]), bones=list(o.values())); return s.geo[n]
        for n in cru: liga(n)
        # nestes o próprio jogo deita o corpo, sem dizer no arquivo
        for n in ("geometry.cat", "geometry.ocelot.v1.8", "geometry.polarbear"): next(b for b in s.geo[n]["bones"] if b["name"] == "body")["bind_pose_rotation"] = [90, 0, 0]
        for d, k, c in ((s.ani, "animations", "animations"), (s.ctl, "animation_controllers", "animation_controllers"), (s.ren, "render_controllers", "render_controllers")):
            for f in sorted(glob.glob("%s/%s/*.json" % (s.r, k))): d.update(le(f).get(c, {}))
def tri(v):
    if isinstance(v, dict): v = v.get("vector", v.get("post", v.get("pre", 0)))
    if isinstance(v, dict): return tri(v)
    return [x if isinstance(x, (int, float, str)) else 0 for x in (v if len(v) == 3 else v * 3)] if isinstance(v, list) else [v, v, v]
class Escreve:
    def __init__(s): s.v = []
    def i(s, *a):
        for x in a: s.v.append(int(x) & 0xFFFFFFFF)
    def f(s, *a):
        for x in a: s.v.append(struct.unpack(">I", struct.pack(">f", float(x)))[0])
    def t(s, x): b = x.encode()[:24].ljust(24, b"\0"); s.v += struct.unpack(">6I", b)
class Folha:
    """Junta as peles em prateleiras de uma folha só."""
    def __init__(s, l): s.l = l; s.im = {}; s.x = s.y = s.a = 0
    def poe(s, k, im):
        if k not in s.im: s.im[k] = im
        return k
    def fecha(s):
        s.onde = {}; x = y = h = 0
        for k, im in sorted(s.im.items(), key=lambda q: (-q[1].size[1], -q[1].size[0], str(q[0]))):
            l, a = im.size
            if x + l > s.l: x = 0; y += h; h = 0
            s.onde[k] = (x, y, l, a); x += l; h = max(h, a)
        alt = 256
        while alt < y + h: alt *= 2
        o = Image.new("RGBA", (s.l, alt))
        for k, (x, y, _, _) in s.onde.items(): o.paste(s.im[k], (x, y))
        return o
def pele(F, cam, mats, so_olho=False):
    for e in (".tga", ".png"):
        f = os.path.join(F.r, cam + e)
        if os.path.exists(f): break
    else: return None
    a = np.asarray(Image.open(f).convert("RGBA")).copy(); al = a[..., 3].copy()
    if so_olho:
        q = (al > 0) & (al < 40); 
        if not q.any() or q.sum() > al.size / 4: return None
        a[~q] = 0; a[q, 3] = 255; return Image.fromarray(a)
    if mats & VIDRO: a[(al > 0), 3] = np.where(al[al > 0] < 250, np.maximum(al[al > 0], 110), 255)
    else:
        if e == ".tga" and mats & TINGE and (al == 4).any() or mats & {"wolf"} and (al == 4).any(): q = al > 200; a[q, :3] = a[q, :3] * np.array([176, 46, 38]) // 255
        a[al > 0, 3] = 255
    return Image.fromarray(a) if (a[..., 3] > 0).any() else None
def caixa(E, c, b, g):
    """Caixa do osso: origem no espaço do Java (y para baixo), tamanho, sobra, giro e as seis faces em texels."""
    o, t = c.get("origin", [0, 0, 0]), c["size"]; m = c.get("mirror", b.get("mirror", False)); E.f(o[0], 24 - o[1] - t[1], o[2], *t); E.f(c.get("inflate", b.get("inflate", 0)))
    bind = b.get("bind_pose_rotation"); r = c.get("rotation", bind or [0, 0, 0]); p = c.get("pivot", b.get("pivot", [0, 0, 0]) if bind else [o[i] + t[i] / 2 for i in range(3)]) if any(r) else [0, 24, 0]; E.f(p[0], 24 - p[1], p[2], *r); uv = c.get("uv", [0, 0]); x, y, z = [float(int(v + 1e-4)) for v in t]
    if isinstance(uv, dict):
        for n in ("up", "down", "north", "south", "east", "west"):
            q = uv.get(n)
            if not q: E.f(0, 0, 0, 0); continue
            u, v = q["uv"]; l, a = q.get("uv_size", {"up": (t[0], t[2]), "down": (t[0], t[2]), "north": t[:2], "south": t[:2]}.get(n, (t[2], t[1]))); E.f(*((u, v + a, u + l, v) if n == "down" else (u, v, u + l, v + a)))
        return
    u, v = uv; q = [(u + z, v, u + z + x, v + z), (u + z + x, v, u + z + x + x, v + z), (u + z, v + z, u + z + x, v + z + y), (u + z + x + z, v + z, u + z + x + z + x, v + z + y), (u, v + z, u + z, v + z + y), (u + z + x, v + z, u + z + x + z, v + z + y)]
    if m: q[4], q[5] = q[5], q[4]; q = [(c_, b_, a_, d_) for a_, b_, c_, d_ in q]
    for f in q: E.f(*f)
def familias(f, bom=True, r=None):
    """Quem o filtro aceita e quem recusa, só pelo que diz de família."""
    r = r if r is not None else [set(), set()]
    if isinstance(f, list): [familias(x, bom, r) for x in f]
    elif isinstance(f, dict):
        for k, v in f.items():
            if k in ("all_of", "any_of", "AND", "OR"): familias(v, bom, r)
            elif k == "none_of": familias(v, not bom, r)
        if f.get("test") == "is_family" and f.get("subject", "other") == "other": r[0 if (f.get("operator", "==") in ("==", "equals", "=")) == bom else 1].add(f.get("value"))
    return r
def bits(s):
    v = 0
    for x in s: x = APELIDOS.get(x, x); v |= 1 << FAMILIAS.index(x) if x in FAMILIAS else 0
    return v >> 32, v & 0xFFFFFFFF
def numero(v, d=0.0):
    if isinstance(v, dict): v = v.get("range_min", v.get("value", d))
    if isinstance(v, list): v = v[0]
    return float(v) if isinstance(v, (int, float)) else d
def comp(j, modo):
    """Componentes de uma fase: o que nasce, o filhote, o domado e o bravo."""
    g = j.get("component_groups") or {}; ev = j.get("events") or {}; feitos = []
    bebe = lambda e: any("minecraft:is_baby" in g.get(x, {}) for x in grupos(e, set())); ruim = {"has_biome_tag", "is_biome", "is_snow_covered", "is_difficulty", "random_chance"}
    def grupos(e, v):
        if not isinstance(e, dict): return []
        r = list(e.get("add", {}).get("component_groups", []))
        for q in e.get("sequence", []) + e.get("randomize", []): r += grupos(q, v)
        t = e.get("trigger"); t = t.get("event") if isinstance(t, dict) else t
        if t and t not in v: r += grupos(ev.get(t, {}), v | {t})
        return r
    def faz(e, v):
        if not isinstance(e, dict): return
        for x in e.get("remove", {}).get("component_groups", []):
            while x in feitos: feitos.remove(x)
        for x in e.get("add", {}).get("component_groups", []): feitos.append(x)
        for q in e.get("sequence", []):
            if not any(t in json.dumps(q.get("filters", {})) for t in ruim): faz(q, v)
        r = e.get("randomize", [])
        if r:
            bons = [q for q in r if bebe(q) == (modo == 1)] or r; faz(max(bons, key=lambda q: q.get("weight", 1)), v)
        t = e.get("trigger"); t = t.get("event") if isinstance(t, dict) else t
        if t and t not in v: faz(ev.get(t, {}), v | {t})
    faz(ev.get("minecraft:entity_spawned", {}), set())
    if modo == 1 and not any("minecraft:is_baby" in g.get(x, {}) for x in feitos):
        b = [n for n, c in g.items() if "minecraft:is_baby" in c]
        if not b: return None
        feitos = [x for x in feitos if "adult" not in x] + b[:1]
    def junta(l):
        c = dict(j["components"])
        for x in l: c.update(g.get(x, {}))
        return c
    base = junta(feitos)
    if modo == 2:
        t = base.get("minecraft:tameable") or base.get("minecraft:tamemount") or {}; e = t.get("tame_event")
        if not e: return None
        faz(ev.get(e.get("event"), {}), set()); return junta(feitos)
    if modo == 3:
        e = (base.get("minecraft:on_target_acquired") or {}).get("event") if isinstance(base.get("minecraft:on_target_acquired"), dict) else None; antes = list(feitos)
        if e: faz(ev.get(e, {}), set())
        if feitos == antes:
            for e in ("minecraft:become_angry", "become_hostile", "minecraft:become_hostile", "attacked"):
                if e in ev: faz(ev[e], set()); break
        return junta(feitos) if feitos != antes else None
    return base
def itens(l):
    r = []
    for x in l if isinstance(l, list) else [l]:
        x = (x.get("item") if isinstance(x, dict) else x) or ""; q = ITENS.get(str(x).split(":")[-1].split(".")[-1])
        if q and q[0]: r.append(q[0] << 16 | q[1])
    return sorted(set(r))[:10]
def meta(n, m):
    """Uma meta como oito números: rapidez, distância, a, b e as famílias; e os itens."""
    v = numero(m.get("speed_multiplier", m.get("walk_speed_multiplier", 1.0)), 1.0); d = numero(m.get("within_radius", m.get("look_distance", m.get("max_dist", m.get("attack_radius", 0))))); a = b = 0.0; fam = [set(), set()]
    tipos = m.get("entity_types", []); tipos = tipos if isinstance(tipos, list) else [tipos]
    for t in tipos: familias(t.get("filters", {}), True, fam); d = max(d, numero(t.get("max_dist", 0))); v = numero(t.get("walk_speed_multiplier", v), v)
    if n == "random_stroll" or n in ("random_swim", "random_fly", "swim_wander", "random_hover"): a, b, d = numero(m.get("interval", m.get("wander_time", 120)), 120), numero(m.get("y_dist", 7), 7), numero(m.get("xz_dist", 10), 10)
    elif n == "look_at_player": a, d = numero(m.get("probability", 0.02)), d or 8.0
    elif n == "melee_box_attack": a, d = numero(m.get("cooldown_time", 1.0), 1.0), numero(m.get("horizontal_reach", 0.8), 0.8)
    elif n in ("ranged_attack", "fire_at_target"): a, b, d = numero(m.get("attack_interval_min", m.get("attack_interval", 1)), 1), numero(m.get("attack_interval_max", m.get("attack_interval", 3)), 3), numero(m.get("attack_radius", 16), 16)
    elif n == "leap_at_target": a = numero(m.get("yd", 0.4), 0.4)
    elif n == "follow_owner": d, a = numero(m.get("start_distance", 10), 10), numero(m.get("stop_distance", 2), 2)
    elif n == "avoid_mob_type": a = numero(m.get("sprint_speed_multiplier", 1.0), 1.0); d = d or 6.0; a = max([a] + [numero(t.get("sprint_speed_multiplier", 1), 1) for t in tipos])
    elif n == "tempt": d = d or 10.0
    elif n == "ram_attack": v, a, d = numero(m.get("ram_speed", 1.8), 1.8), numero(m.get("knockback_force", 2.5), 2.5), 7.0
    elif n in ("nearest_attackable_target", "hurt_by_target"): d = d or 16.0; a = float(bool(m.get("must_see", False))); b = float(bool(m.get("alert_same_type", False)))
    return [v, d, a, b], fam, itens(m.get("items", []))
def fase(E, c):
    """Números e metas de uma fase."""
    if c is None: E.i(0); return []
    E.i(1); g = lambda n: c.get("minecraft:" + n) if isinstance(c.get("minecraft:" + n), dict) else {"value": c["minecraft:" + n]} if c.get("minecraft:" + n) else {}; cx = g("collision_box"); at = g("attack").get("damage", 0); at = sum(at) / 2 if isinstance(at, list) else numero(at); h = g("health"); mv = g("movement").get("value", 0.25)
    mv = (mv["range_min"] + mv["range_max"]) / 2 if isinstance(mv, dict) else mv; nav = [k.split("navigation.")[1] for k in c if "navigation." in k]; jeito = [k.split("movement.")[1] for k in c if "minecraft:movement." in k]
    vida = numero(h.get("max", h.get("value", 10)), 10) if isinstance(h, dict) else 10; bl = [n for n in ("fire_immune", "burns_in_daylight", "can_climb", "can_fly", "tameable", "tamemount", "breedable", "ageable", "rideable", "sittable", "persistent", "is_tamed", "angry", "projectile", "block_climber", "physics", "underwater_movement", "flying_speed", "input_ground_controlled", "explode")]
    E.f(cx.get("width", 0.6), cx.get("height", 1.0), vida, mv, at, numero(g("follow_range").get("value", 16), 16), numero(g("scale").get("value", 1), 1), numero(g("knockback_resistance").get("value", 0)), numero(g("underwater_movement").get("value", 0)), numero(g("flying_speed").get("value", 0)))
    voa = "flying_speed" in str(list(c)) and bool({"hover", "fly", "float"} & set(nav + jeito)) or bool({"fly", "hover", "float"} & set(nav)); br = g("breathable"); agua = br.get("breathes_water", False) or "swim" in nav; ar = br.get("breathes_air", True)
    E.i(sum(1 << i for i, n in enumerate(bl) if "minecraft:" + n in c), 2 if voa else 1 if agua and not ar else 3 if agua else 0, {"jump": 1, "skip": 2, "glide": 3, "sway": 4, "hover": 5, "fly": 6}.get(jeito[0] if jeito else "", 0))
    f = g("type_family").get("family", []); E.i(*bits(f)); br = g("breedable"); E.v += [len(q := itens(br.get("breed_items", [])))] + q; t = g("tameable"); E.v += [len(q := itens(t.get("tame_items", [])))] + q; E.f(numero(t.get("probability", 0.33), 0.33)); l = []
    for k, m in c.items():
        if "behavior." not in k: continue
        n = k.split("behavior.")[1]; n = IGUAIS.get(n, n)
        if n not in METAS or not isinstance(m, dict): l.append(n); continue
        E_, fam, it = meta(n, m); l.append((m.get("priority", 0), METAS[n], E_, fam, it))
    boas = sorted([x for x in l if isinstance(x, tuple)], key=lambda x: x[0]); E.i(len(boas))
    for p, n, v, fam, it in boas: E.i(p, n); E.f(*v); E.i(*bits(fam[0]), *bits(fam[1])); E.v += [len(it)] + it
    return [x for x in l if isinstance(x, str)]
def saque(E, J, n):
    """O que solta: itens com quantidade, peso e o que vira assado."""
    v = []; f = os.path.join(J, "loot_table/entities/%s.json" % n)
    if os.path.exists(f):
        for p in json.load(open(f)).get("pools", []):
            t = json.dumps(p.get("condition", p.get("conditions", ""))); ch = re.search(r'"(?:chance|unenchanted_chance)": ([\d.]+)', t); ch = float(ch[1]) if ch else 1.0; es = [e for e in p.get("entries", [])]; tot = sum(e.get("weight", 1) for e in es) or 1
            for e in es:
                it = ITENS.get(e.get("name", "").split(":")[-1], (0, 0))
                if not it[0]: continue
                a = b = 1; assa = 0
                for m in e.get("modifier", e.get("functions", [])) if isinstance(e.get("modifier", e.get("functions", [])), list) else [e["modifier"]]:
                    k = m.get("type", m.get("function", ""))
                    if k.endswith("set_count"): c = m["count"]; a, b = (c.get("min", 0), c.get("max", 1)) if isinstance(c, dict) else (c, c)
                    if k.endswith("furnace_smelt"): assa = (ITENS.get("cooked_" + e["name"].split(":")[-1], (0, 0))); assa = assa[0] << 16 | assa[1]
                v.append((it[0] << 16 | it[1], int(numero(a)), int(numero(b, 1)), ch * e.get("weight", 1) / tot, assa))
    E.i(len(v))
    for i, a, b, c, s in v: E.i(i, max(a, 0), b); E.f(c); E.i(s)
def cliente(F, M, E, fo, arq):
    """Modelo, peles, camadas e animações do arquivo de cliente."""
    d = le(os.path.join(F.r, "entity", arq + ".entity.json"))["minecraft:client_entity"]["description"]; s = d.get("scripts", {}); M.novo_dono(); M.escritas = {n.lower() for n in re.findall(r"(?:variable|v)\.([\w.]+)\s*=(?!=)", json.dumps(s))}; ossos = {}; osso = lambda n: ossos.setdefault(n.lower(), len(ossos))
    geos = d.get("geometry", {}); gn = {k.lower(): i for i, k in enumerate(geos)}; mats = d.get("materials", {}); D = Escreve(); D.i(len(geos))
    for g in geos.values():
        g = F.geo[g]; D.f(g["w"], g["h"]); nomes = [b["name"].lower() for b in g["bones"]]; ordem = []
        def poe(i):
            if i in ordem: return
            p = g["bones"][i].get("parent", "").lower()
            if p in nomes and nomes.index(p) != i: poe(nomes.index(p))
            ordem.append(i)
        for i in range(len(nomes)): poe(i)
        D.i(len(ordem))
        for i in ordem:
            b = g["bones"][i]; p = b.get("parent", "").lower(); v = b.get("pivot", [0, 0, 0]); cs = [c for c in b.get("cubes", []) if not b.get("neverRender")]; D.i(osso(b["name"]), ordem.index(nomes.index(p)) if p in nomes else -1); D.f(v[0], 24 - v[1], v[2], *tri(b.get("rotation", [0, 0, 0]))); D.i(len(cs))
            for c in cs: caixa(D, c, b, g)
    peles = {}; lp = []; cam = {k.lower(): v for k, v in d.get("textures", {}).items()}
    def poe_pele(k, m, olho=False):
        q = (cam.get(k), olho, bool(m & VIDRO))
        if q[0] is None: return -1
        if q not in peles:
            im = pele(F, q[0], m, olho); peles[q] = -1
            if im is not None: peles[q] = len(lp); lp.append(fo.poe(q, im))
        return peles[q]
    cs = []; rc = d.get("render_controllers", [])
    for r in rc:
        r, cond = (r, 1.0) if isinstance(r, str) else next(iter(r.items()))
        if any(x in r for x in ("armor", "saddle", "decor", "charged", "harness", "wind", "flower")): continue
        R = F.ren.get(r)
        if not R: R = {"geometry": "Geometry.default", "textures": ["Texture.default"], "materials": [{"*": "Material.default"}]}
        ms = {mats.get(x.split(".", 1)[1], "") for m in R.get("materials", []) for x in re.findall(r"Material\.\w+", str(m))} or set(mats.values()); arr = {k.lower(): v for t in R.get("arrays", {}).values() for k, v in t.items()}
        for nt, tx in enumerate(R.get("textures", [])[:2]):
            for olho in (False, True):
                if olho and not (ms & OLHOS and nt == 0): continue
                nm = {"texture." + k: poe_pele(k, ms, olho) for k in {x.lower() for x in re.findall(r"(?i)texture\.(\w+)", str(tx) + str([v for k, v in arr.items() if k in str(tx).lower()]))}}
                if not nm or all(v < 0 for v in nm.values()): continue
                nm.update({k: [nm.get(x.lower(), -1) for x in v] for k, v in arr.items() if k in str(tx).lower()}); ng = {"geometry." + k: i for k, i in gn.items()}; ng.update({k: [ng.get(x.lower(), 0) for x in v] for k, v in arr.items() if v and str(v[0]).lower().startswith("geometry")})
                M.dono += 1; a = M.expr(R.get("geometry", "Geometry.default"), ng); b = M.expr(tx, nm); vis = [(p, M.expr(e)) for q in R.get("part_visibility", []) for p, e in q.items()]; tudo = R.get("ignore_lighting", False)
                cs.append((M.expr(cond), a, b, (1 if olho or tudo or ms & BRILHO else 0) | (4 if ms & VIDRO else 0) | (8 if nt or olho else 0), vis))
    D.i(len(lp)); D.v += [("P", k) for k in lp]; D.i(len(cs))
    for cond, a, b, f, vis in cs:
        D.i(cond, a, b, f, len(vis))
        for p, e in vis: q = [i for n, i in ossos.items() if fnmatch.fnmatch(n, p.lower())]; D.i(e, len(q), *q)
    an = {}; ct = {}; cn = {}; la = []; lc = []; nome = {k.lower(): v for k, v in d.get("animations", {}).items()}
    for c in d.get("animation_controllers", []):
        if isinstance(c, dict): cn.update({k.lower(): v for k, v in c.items()})
    def ref(n, ctl=False):
        v = (cn if ctl else nome).get(n.lower()) or cn.get(n.lower(), n)
        if v in F.ctl:
            if v not in ct: ct[v] = len(lc); lc.append(None); lc[ct[v]] = controla(F.ctl[v])
            return 1, ct[v]
        if v in F.ani:
            if v not in an: an[v] = len(la); la.append(None); la[an[v]] = anima(F.ani[v])
            return 0, an[v]
        return None
    def refs(l):
        o = []
        for x in l or []:
            for n, c in ([(x, 1.0)] if isinstance(x, str) else x.items()):
                r = ref(n)
                if r: o.append((*r, M.expr(c)))
        return o
    def controla(c):
        st = c["states"]; ns = list(st); A = Escreve(); A.i(ns.index(c.get("initial_state", "default")) if c.get("initial_state", "default") in ns else 0, len(ns))
        for n in ns:
            q = st[n]; r = refs(q.get("animations")); A.i(len(r)); [A.i(*x) for x in r]; tr = [(ns.index(k), M.expr(e)) for t in q.get("transitions", []) for k, e in t.items() if k in ns]; A.i(len(tr)); [A.i(*x) for x in tr]; A.i(M.expr([x for x in q.get("on_entry", []) if not x.startswith(("/", "@"))] or 0), M.expr([x for x in q.get("on_exit", []) if not x.startswith(("/", "@"))] or 0))
        return A.v
    def anima(a):
        A = Escreve(); lp_ = a.get("loop", False); qs = []; fim = numero(a.get("animation_length", 0))
        for b, q in a.get("bones", {}).items():
            for k, c in (("rotation", 0), ("position", 1), ("scale", 2)):
                if k not in q: continue
                v = q[k]; ks = []
                if isinstance(v, dict) and all(re.fullmatch(r"-?[\d.]+", x) for x in v):
                    for t, x in sorted(v.items(), key=lambda z: float(z[0])):
                        if isinstance(x, dict): p1 = x.get("post", x.get("pre")); p0 = x.get("pre", p1); p0, p1 = [z.get("vector") if isinstance(z, dict) else z for z in (p0, p1)]; ks.append((float(t), tri(p0), tri(p1), int(x.get("lerp_mode") == "catmullrom")))
                        else: ks.append((float(t), tri(x), tri(x), 0))
                elif isinstance(v, dict): v = v.get("vector", 0); ks = [(0.0, tri(v), tri(v), 0)]
                else: ks = [(0.0, tri(v), tri(v), 0)]
                if ks: fim = max(fim, ks[-1][0]); qs.append((osso(b), c, int(k == "rotation" and "relative_to" in q), ks))
        A.i({True: 1, False: 0}.get(lp_, 2)); A.f(fim); u = a.get("anim_time_update"); A.i(M.expr(u) if u is not None else -1, M.expr(a.get("blend_weight", 1.0)), int(a.get("override_previous_animation", False)), len(qs))
        for o, c, rel, ks in qs:
            A.i(o, c | rel << 2, len(ks))
            for t, p0, p1, m in ks: A.f(t); A.i(m); ig = p0 == p1; e = [M.expr(x) for x in p1]; A.i(*(e if ig else [M.expr(x) for x in p0]), *e)
        return A.v
    toca = refs(s.get("animate", [])) if "animate" in s else []
    for c in d.get("animation_controllers", []):
        for n in [c] if isinstance(c, str) else c.keys(): r = ref(n, True); toca += [(*r, M.expr(1.0))] if r else []
    if "scale" in s: esc = [M.expr(s["scale"])] * 3
    else: esc = [M.expr(s.get("scale" + k, 1.0)) for k in "XYZ"]
    ini, pre = M.expr(s.get("initialize", 0)), M.expr(s.get("pre_animation", 0))
    falta = sorted(n for n, v in M.vars.items() if v in M.lidas - M.postas)
    if falta: print("   %s: o motor precisa dar %s" % (arq, ", ".join(falta)))
    D.i(len(la)); [D.v.extend(x) for x in la]; D.i(len(lc)); [D.v.extend(x) for x in lc]; D.i(len(toca)); [D.i(*x) for x in toca]
    E.i(len(M.vars), len(ossos), next((ossos[n] for n in ("rightitem", "rightarm", "right_arm") if n in ossos), -1), ini, pre, *esc); E.v += D.v
def main():
    if len(sys.argv) < 4: raise SystemExit(__doc__)
    F, J, M, E, fo = Fonte(sys.argv[1]), sys.argv[2], Molang(), Escreve(), Folha(2048); E.i(len(MOBS)); perdidas = {}; nomes = []
    for m in MOBS:
        n, _, q = m.partition("="); b, _, c = (q or n + "," + n).partition(","); nomes.append(n); E.t(n)
        f = os.path.join(F.b, "entities", b + ".json"); j = le(f)["minecraft:entity"]; tam = E.v; E.v = []
        var = [int(numero(g["minecraft:variant"].get("value", 0))) for g in (j.get("component_groups") or {}).values() if "minecraft:variant" in g]; E.i(max(var + [0]) + 1)
        for k in range(4):
            for x in fase(E, comp(j, k)): perdidas[x] = perdidas.get(x, 0) + 1
        saque(E, J, n); tem = Escreve()
        cliente(F, M, tem, fo, c); E.v += tem.v; corpo = E.v; E.v = tam; E.i(len(corpo) + sum(3 for x in corpo if isinstance(x, tuple))); E.v += corpo
    im = fo.fecha(); d = []
    for x in E.v:
        if isinstance(x, tuple): d += list(fo.onde[x[1]])
        else: d.append(x)
    # quem nasce em cada bioma
    N = Escreve(); N.i(len(BIOMAS))
    for b, n in BIOMAS.items():
        s = json.load(open(os.path.join(J, "worldgen/biome/%s.json" % n)))["attributes"].get("minecraft:gameplay/natural_mob_spawns", {}).get("argument", {}).get("spawns_by_category", {}); l = []
        for ca, v in s.items():
            for x in v:
                k = x["type"].split(":")[1]; q = x["count"]
                if k in nomes: l.append((["creature", "monster", "ambient", "water_creature", "water_ambient", "underground_water_creature", "axolotls"].index(ca), nomes.index(k), x["weight"], *((q["min_inclusive"], q["max_inclusive"]) if isinstance(q, dict) else (q, q))))
        N.i(b, 3 if b in FRIO else 2 if b in QUENTE else 1, len(l)); [N.i(*x) for x in l]
    d = N.v + d; a = np.asarray(im)[..., [3, 0, 1, 2]].tobytes(); r = struct.pack(">4I", im.size[0], im.size[1], len(M.cod), len(d)) + struct.pack(">%dI" % len(M.cod), *M.cod) + struct.pack(">%dI" % len(d), *d) + a
    open(sys.argv[3], "wb").write(b"U3B1" + struct.pack(">I", zlib.crc32(r)) + r)
    if len(sys.argv) > 4: im.save(sys.argv[4])
    print("%d mobs, folha %dx%d, %d peles, código %d, dados %d palavras, %d KiB" % (len(MOBS), *im.size, len(fo.im), len(M.cod), len(d), (len(r) + 8) // 1024)); print("consultas sem resposta:", M.faltam); print("metas sem lugar:", perdidas)
if __name__ == "__main__": main()
