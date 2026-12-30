#!/usr/bin/env python3
"""Converte as texturas do client.jar do próprio jogador (1.12.2 ou recente) para o pacote que o jogo lê em GAME:.

  pacote_texturas.py client.jar ultra360_texturas.bin [previa.png]
  pacote_texturas.py PASTA/JavaVanilla ultra360_texturas.bin [previa.png]   (atlas montado do jar 1.21.11, com mapping_report.txt)
  SITE=PASTA na frente: usa também as texturas soltas de uma versão recente (PASTA/textures/block, item, particle, entity)

O pacote contém arte da Mojang: é de uso pessoal e não entra no repositório nem no XEX.
Textura que faltar no jar continua sendo a desenhada por texturas.py; a lista sai no final.
A interface (barra, corações, letras) e as nuvens saem de 1_2_2/gui/java, ao lado de JavaVanilla; sem ela, ficam as nossas.
Formato: "UTX5", total de texturas, CRC-32 dos nomes, CRC-32 do resto, atlas 512x1024 ARGB, interface e peles 512x256 ARGB, nuvens 256x256 em bits; tudo big-endian.
"""
import io, os, struct, sys, zipfile, zlib
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from PIL import Image
import interface, texturas

MADEIRA = dict(carvalho=("oak", "oak"), abeto=("spruce", "spruce"), betula=("birch", "birch"), selva=("jungle", "jungle"), acacia=("acacia", "acacia"), escuro=("dark_oak", "big_oak"))
COR = dict(branco="white", laranja="orange", magenta="magenta", azul_claro="light_blue", amarelo="yellow", lima="lime", rosa="pink", cinza="gray", cinza_claro="light_gray", ciano="cyan", roxo="purple", azul="blue", marrom="brown", verde="green", vermelho="red", preto="black")
MATERIAL = dict(madeira=("wooden", "wood"), pedra=("stone", "stone"), ferro=("iron", "iron"), ouro=("golden", "gold"), diamante=("diamond", "diamond"), couro=("leather", "leather"))
# nosso nome -> nomes possíveis (recente, 1.12.2); "i:" é item, o resto é bloco
N = {}
def b(texto, item=False):
    for l in texto.split():
        k, v = l.split("="); N[k] = [("item" if item else "block", x) for x in v.split(",")]
b("""pedra=stone granito=granite,stone_granite diorito=diorite,stone_diorite andesito=andesite,stone_andesite terra=dirt grama_cima=grass_block_top,grass_top
grama_lado=dirt grama_franja=grass_block_side_overlay,grass_side_overlay grama_neve=grass_block_snow,grass_side_snowed neve=snow pedregulho=cobblestone pedregulho_musgo=mossy_cobblestone,cobblestone_mossy
rocha_matriz=bedrock areia=sand areia_vermelha=red_sand cascalho=gravel argila=clay obsidiana=obsidian minerio_carvao=coal_ore minerio_ferro=iron_ore minerio_ouro=gold_ore minerio_diamante=diamond_ore
minerio_redstone=redstone_ore minerio_lapis=lapis_ore minerio_esmeralda=emerald_ore bloco_ferro=iron_block bloco_ouro=gold_block bloco_diamante=diamond_block bloco_esmeralda=emerald_block bloco_lapis=lapis_block
bloco_carvao=coal_block bloco_redstone=redstone_block tijolos=bricks,brick tijolos_pedra=stone_bricks,stonebrick tijolos_pedra_musgo=mossy_stone_bricks,stonebrick_mossy tijolos_pedra_rachados=cracked_stone_bricks,stonebrick_cracked
laje_topo=smooth_stone,stone_slab_top laje_lado=smooth_stone_slab_side,stone_slab_side arenito=sandstone,sandstone_normal arenito_topo=sandstone_top arenito_base=sandstone_bottom vidro=glass gelo=ice gelo_compacto=packed_ice,ice_packed
estante=bookshelf bancada_topo=crafting_table_top bancada_lado=crafting_table_side fornalha_lado=furnace_side fornalha_topo=furnace_top fornalha_frente=furnace_front,furnace_front_off fornalha_acesa=furnace_front_on
tnt_lado=tnt_side tnt_topo=tnt_top tnt_base=tnt_bottom terracota=terracotta,hardened_clay quartzo=quartz_block_side netherrack=netherrack areia_almas=soul_sand pedra_luminosa=glowstone pedra_fim=end_stone lanterna_mar=sea_lantern
capim=short_grass,grass,tallgrass samambaia=fern arbusto_seco=dead_bush,deadbush dente_de_leao=dandelion,flower_dandelion papoula=poppy,flower_rose orquidea=blue_orchid,flower_blue_orchid allium=allium,flower_allium
margarida=oxeye_daisy,flower_oxeye_daisy tulipa=orange_tulip,flower_tulip_orange cogumelo_marrom=brown_mushroom,mushroom_brown cogumelo_vermelho=red_mushroom,mushroom_red cana=sugar_cane,reeds cacto_lado=cactus_side cacto_topo=cactus_top
abobora_lado=pumpkin_side abobora_topo=pumpkin_top abobora_cara=carved_pumpkin,pumpkin_face_off abobora_acesa=jack_o_lantern,pumpkin_face_on melancia_lado=melon_side melancia_topo=melon_top feno_lado=hay_block_side feno_topo=hay_block_top
terra_arada=farmland,farmland_dry terra_arada_molhada=farmland_moist,farmland_wet teia=cobweb,web tocha=torch,torch_on escada_mao=ladder porta_cima=oak_door_top,door_wood_upper porta_baixo=oak_door_bottom,door_wood_lower
agua=water_still lava=lava_still fogo=fire_0,fire_layer_0""")
b("""graveto=stick lingote_ferro=iron_ingot lingote_ouro=gold_ingot tijolo_item=brick carvao=coal carvao_vegetal=charcoal bola_argila=clay_ball bola_neve=snowball polvora=gunpowder redstone=redstone,redstone_dust po_luminoso=glowstone_dust
silex=flint acucar=sugar po_osso=bone_meal,dye_powder_white lapis=lapis_lazuli,dye_powder_blue olho_aranha=spider_eye diamante=diamond esmeralda=emerald maca=apple pao=bread porco_cru=porkchop,porkchop_raw porco_assado=cooked_porkchop,porkchop_cooked
boi_cru=beef,beef_raw boi_assado=cooked_beef,beef_cooked carneiro_cru=mutton,mutton_raw carneiro_assado=cooked_mutton,mutton_cooked carne_podre=rotten_flesh frango_cru=chicken,chicken_raw frango_assado=cooked_chicken,chicken_cooked
balde=bucket,bucket_empty balde_agua=water_bucket,bucket_water balde_lava=lava_bucket,bucket_lava balde_leite=milk_bucket,bucket_milk arco=bow,bow_standby flecha=arrow linha=string pena=feather osso=bone couro=leather trigo_item=wheat
sementes=wheat_seeds,seeds_wheat tigela=bowl ensopado=mushroom_stew papel=paper livro=book,book_normal isqueiro=flint_and_steel tesoura=shears ovo=egg porta_item=oak_door,door_wood cama_item=red_bed,bed cenoura=carrot batata=potato cana_item=sugar_cane,reeds
batata_assada=baked_potato,potato_baked melancia_fatia=melon_slice,melon biscoito=cookie""", True)
for k, (n, v) in MADEIRA.items():
    N["tabuas_" + k] = [("block", n + "_planks"), ("block", "planks_" + v)]; N["tronco_" + k] = [("block", n + "_log"), ("block", "log_" + v)]
    N["tronco_topo_" + k] = [("block", n + "_log_top"), ("block", "log_" + v + "_top")]; N["folhas_" + k] = [("block", n + "_leaves"), ("block", "leaves_" + v)]
    if "muda_" + k in texturas.T: N["muda_" + k] = [("block", n + "_sapling"), ("block", "sapling_" + n)]
for k, n in COR.items():
    v = "silver" if n == "light_gray" else n
    for a, r, o in (("la_", "wool", "wool_colored_" + v), ("concreto_", "concrete", "concrete_" + v), ("terracota_", "terracotta", "hardened_clay_stained_" + v)): N[a + k] = [("block", n + "_" + r), ("block", o)]
N["folhas_betula"].append(("block", "oak_leaves"))
for f, n in dict(espada="sword", pa="shovel", picareta="pickaxe", machado="axe", enxada="hoe").items():
    for m in ("madeira", "pedra", "ferro", "ouro", "diamante"): N[f + "_" + m] = [("item", MATERIAL[m][0] + "_" + n), ("item", MATERIAL[m][1] + "_" + n)]
for f, n in dict(capacete="helmet", peitoral="chestplate", calca="leggings", botas="boots").items():
    for m in ("couro", "ferro", "ouro", "diamante"): N[f + "_" + m] = [("item", MATERIAL[m][0] + "_" + n), ("item", MATERIAL[m][1] + "_" + n)]
for k, n in dict(folhas="leaves", tronco="log", tronco_topo="log_top", tabuas="planks").items(): N[k + "_cerejeira"] = [("block", "cherry_" + n)]
for e in range(8): N["trigo_%d" % e] = [("block", "wheat_stage%d" % e), ("block", "wheat_stage_%d" % e)]
for e in range(10): N["racha_%d" % e] = [("block", "destroy_stage_%d" % e)]

for k, (n, _, _) in texturas.NOVOS.items(): N[k] = [("block", n)]
for k, n in COR.items(): N["vidro_" + k] = [("block", n + "_stained_glass"), ("block", "glass_" + ("silver" if n == "light_gray" else n))]

for t, k, n, _, _, _ in texturas.NOVAS: N[k] = [("item" if t == "i" else "block", n)]
for k, n in COR.items():
    for f in texturas.LEITO: N["leito_%s_%s" % (k, f)] = [("block", "leito_%s_%s" % (n, f))]
def converte(jar):
    z = zipfile.ZipFile(jar); nomes = set(z.namelist()); T = {k: v.copy() for k, v in texturas.T.items()}; falta = []
    assert not set(N) - set(T), sorted(set(N) - set(T))
    for k, op in N.items():
        for pasta, n in op:
            c = next((c for c in ("assets/minecraft/textures/%s/%s.png" % (p, n) for p in (pasta, pasta + "s")) if c in nomes), None)
            if c: break
        else: falta.append(k); continue
        if z.getinfo(c).file_size > 1 << 20: raise SystemExit("%s: grande demais" % c)
        i = Image.open(io.BytesIO(z.read(c))).convert("RGBA"); l = i.width
        i = i.crop((0, 0, l, l)) # animação: primeiro quadro
        T[k] = np.asarray(i.resize((16, 16), Image.BOX if l > 16 else Image.NEAREST)).astype(float)
    return T, falta
# Atlas da pasta JavaVanilla: a ordem do relatório é a posição no atlas até a primeira célula dupla (147 nos blocos, 143 nos
# itens). Depois disso, posições conferidas pela imagem.
CELULAS = dict(lapis_block=144, green_wool=145, lime_wool=146, jungle_log=153, lapis_ore=160, brown_wool=161, yellow_wool=162, emerald_ore=171, end_stone=175, sandstone_top=176, blue_wool=177, light_blue_wool=178, sandstone=192, purple_wool=193, magenta_wool=194,
    jungle_leaves=196, spruce_planks=198, jungle_planks=199, water_still=205, sandstone_bottom=208, cyan_wool=209, orange_wool=210, birch_planks=214, light_gray_wool=225, quartz_block_side=235, lava_still=237, hay_block_side=250, hay_block_top=253, coal_block=256, terracotta=257,
    spruce_log_top=269, jungle_log_top=270, birch_log_top=271, red_sand=320, acacia_log=321, acacia_log_top=322, acacia_leaves=323, acacia_planks=324, granite=377, diorite=379, andesite=381, packed_ice=383, blue_orchid=400, allium=401, orange_tulip=404, oxeye_daisy=407,
    cherry_log=532, cherry_log_top=533, cherry_planks=536, cherry_leaves=540, dark_oak_log=414, dark_oak_log_top=415, dark_oak_leaves=416, dark_oak_planks=417, sea_lantern=547)
CELULAS.update({c + "_terracotta": 272 + i for i, c in enumerate("black blue brown cyan gray green light_blue lime magenta orange pink purple red light_gray white yellow".split())}, **{"destroy_stage_%d" % i: 240 + i for i in range(10)})
CELULAS.update({c + "_stained_glass": 288 + i for i, c in enumerate("black blue brown cyan gray green light_blue lime magenta orange pink purple red light_gray white yellow".split())}, **{n: c for n, c, _ in texturas.NOVOS.values()})
CELULAS.update({n: int(c) for t, _, n, c, _, _ in texturas.NOVAS if t == "b" and c not in "-+="}); FITA_CORES = "white orange magenta light_blue yellow lime pink gray light_gray cyan purple blue brown green black".split()
CELULAS.update({"leito_%s_%s" % (c, f): 643 + 6 * i + j for i, c in enumerate(FITA_CORES) for j, f in enumerate(texturas.LEITO)}, **{"leito_red_" + f: c for f, c in zip(texturas.LEITO, (134, 149, 150, 135, 152, 151))})
PETALAS = 880 # quatro quantidades, cada uma em quatro posições
CELULAS_ITEM = dict(charcoal=168, emerald=186, bone_meal=191, red_bed=45, mutton=388, cooked_mutton=389, **{n: int(c) for t, _, n, c, _, _ in texturas.NOVAS if t == "i" and c not in "-+="})
COURO = dict(capacete=144, peitoral=160, calca=176, botas=192) # a camada que não é tingida
def converte_pasta(pasta):
    T = {k: v.copy() for k, v in texturas.T.items()}; im, pos = {}, {}
    for tipo, arq, livre, fixo in (("block", "terrain", 147, CELULAS), ("item", "items", 143, CELULAS_ITEM)):
        im[tipo] = np.asarray(Image.open(os.path.join(pasta, "res", arq + ".png")).convert("RGBA")).astype(float); p = pos[tipo] = dict(fixo); i = -1
        for l in open(os.path.join(pasta, "mapping_report.txt")):
            c = l.split()
            if c[:1] != [arq]: continue
            i += 1
            if i <= livre and c[2] == "<-": p.setdefault(c[3].split("/", 1)[1][:-4], i)
    falta = []
    for k, op in N.items():
        c = next(((t, pos[t][n]) for t, n in op if n in pos[t]), None)
        if c is None: falta.append(k); continue
        y, x = c[1] // 16 * 16, c[1] % 16 * 16; t = im[c[0]][y:y + 16, x:x + 16]
        if not t[..., 3].any(): raise SystemExit("%s: célula %d vazia" % (k, c[1]))
        T[k] = t.copy()
    for i in range(16): y, x = (PETALAS + i) // 16 * 16, (PETALAS + i) % 16 * 16; T["petalas_%d" % i] = im["block"][y:y + 16, x:x + 16].copy()
    c = os.path.join(pasta, "../1_2_2/item/chest.png")
    if os.path.isfile(c):
        c = Image.open(c).convert("RGBA")
        if c.size == (64, 64): T.update(texturas.bau_java(np.asarray(c).astype(float)))
    y = lambda k: im["item"][k // 16 * 16:k // 16 * 16 + 16, k % 16 * 16:k % 16 * 16 + 16]
    for f, k in COURO.items(): T[f + "_couro"][..., :3] *= np.array([160, 101, 64]) / 255; T[f + "_couro"] = texturas.sobre(T[f + "_couro"], y(k))
    return T, falta
def laranja(pasta):
    """Quadros da lava com as cores da lava do Java: a fita do pacote é vermelha, a célula do HexxitClassic tem as cores certas. Troca cada cor pela do mesmo brilho relativo."""
    a = np.asarray(Image.open(os.path.join(pasta, "../HexxitClassic/res/terrain.png")).convert("RGBA")).astype(float); v = {}
    for n, arq, cel, l in (("lava", "lava", 237, 16), ("lava_corre", "lava_flow", 238, 32)):
        c = a[cel // 16 * 16:cel // 16 * 16 + 16, cel % 16 * 16:cel % 16 * 16 + 16, :3].reshape(-1, 3); c = c[np.argsort(c.sum(1), kind="stable")]
        f = np.asarray(Image.open(os.path.join(pasta, "../TitleUpdate/res/textures/blocks", arq + ".png")).convert("RGBA")).astype(float); q = [f[y:y + 16, :16, :3] for y in range(0, f.shape[0], l)]; b = np.stack(q); s = b.sum(-1); o = np.argsort(np.argsort(s.ravel(), kind="stable"), kind="stable") * 256 // s.size
        v[n] = [np.concatenate([x, np.full((16, 16, 1), 255.)], 2) for x in c[o].reshape(b.shape)]
    return v
def quatro(v):
    """Sem as texturas soltas a corrente só tem 16x16 por quadro: repete nas quatro células."""
    for n in ("agua_corre", "lava_corre"): q = v.pop(n); v.update({"%s_%d" % (n, c): q for c in range(4)})
# o que na folha pronta estava trocado, velho ou faltando, e vem das texturas soltas
SOLTAS = "folhas_betula batatas_3 magnetita_lado magnetita_topo toca_discos toca_discos_topo pepita_ferro tufo_talhado quartzo_talhado desc_topo_abeto feno_lado".split()
def abre(*p): return np.asarray(Image.open(os.path.join(*p)).convert("RGBA")).astype(float)
def soltas(raiz, T, falta, v):
    """Texturas soltas por cima: blocos que faltam, líquidos, partículas e explosão."""
    t = os.path.join(raiz, "textures")
    if "escudo" in falta: # no Java é um modelo; aqui só o retrato da frente, para quem não tem o modelo
        falta.remove("escudo"); f = Image.fromarray(abre(t, "entity/shield", "shield_base_nopattern.png")[1:23, 1:13].astype(np.uint8)).resize((9, 16), 0); T["escudo"] = np.zeros((16, 16, 4)); T["escudo"][:, 4:13] = np.asarray(f)
    for k in SOLTAS + falta: q, n = N[k][0]; T[k] = abre(t, q, n + ".png")[:16, :16]
    q8 = []
    for n in texturas.SPRITES:
        a = abre(t, "particle", n + ".png")
        if n == "note" or max(a.shape[:2]) <= 8: c = np.zeros((8, 8, 4)); y, x = (8 - a.shape[0]) // 2, (8 - a.shape[1]) // 2; c[y:y + a.shape[0], x:x + a.shape[1]] = a; q8.append(c)
        else: raise SystemExit("%s: tamanho novo" % n)
    for i, c in enumerate(texturas.celulas(q8)): T["parte_%d" % i] = c
    em = lambda n, g: [T.__setitem__("%s_%d" % (n, c), g[c // 2 * 16:c // 2 * 16 + 16, c % 2 * 16:c % 2 * 16 + 16].copy()) for c in range(4)]
    for i in range(16): em("explosao_%02d" % i, abre(t, "particle", "explosion_%d.png" % i))
    for n, a, l in (("agua", "water_still", 16), ("agua_corre", "water_flow", 32), ("lava", "lava_still", 16), ("lava_corre", "lava_flow", 32)):
        f = abre(t, "block", a + ".png"); q = [f[y:y + l] for y in range(0, f.shape[0], l)]
        if l == 16: v[n] = q; T[n] = q[0].copy()
        else:
            em(n, q[0])
            for c in range(4): v["%s_%d" % (n, c)] = [g[c // 2 * 16:c // 2 * 16 + 16, c % 2 * 16:c % 2 * 16 + 16] for g in q]
    for k, n in COR.items():  # camas: a folha 64x64 da entidade (até a 1.21), aberta nas faces do modelo
        if not os.path.isfile(os.path.join(t, "entity", "bed", n + ".png")): continue
        f = abre(t, "entity", "bed", n + ".png"); pe = f[3:6, 50:53]
        for m, y, q in (("cabeca", 0, f[5::-1, 6:22]), ("pes", 22, f[27:21:-1, 22:38])):
            T["leito_%s_%s_topo" % (k, m)] = np.rot90(f[y + 6:y + 22, 6:22], -1).copy(); lado = f[y + 21:y + 5 if y else 5:-1, 22:28].transpose(1, 0, 2)
            for nome, c, esq, dir in (("fim", q, 1, 1), ("lado", lado, m == "pes", m == "cabeca")):
                r = np.zeros((16, 16, 4)); r[7:13] = c
                if esq: r[13:, :3] = pe
                if dir: r[13:, 13:] = pe
                T["leito_%s_%s_%s" % (k, m, nome)] = r
    texturas.brilho(abre(t, "misc", "enchanted_glint_item.png"), T); texturas.orbes(abre(t, "entity", "experience", "experience_orb.png"), T)
    texturas.extras(abre(t, "environment", "rain.png"), abre(t, "environment", "snow.png"), [abre(t, "mob_effect", n + ".png") for n in texturas.EFEITOS], abre(t, "gui", "sprites", "hud", "effect_background.png"), T)
    for n, k in texturas.FITAS:
        if n in v or n not in N: continue
        f = abre(t, "block", N[n][0][1] + ".png"); v[n] = [f[y:y + 16, :16] for y in range(0, f.shape[0], 16)]; T[n] = v[n][0].copy(); assert len(v[n]) == k, n
    T["agua_lado"] = abre(t, "block", "water_overlay.png"); falta.clear()
def fitas_da_pasta(pasta, T):
    v = laranja(pasta); t = os.path.join(pasta, "../TitleUpdate/res/textures/blocks"); j = os.path.join(pasta, "res/textures/blocks")
    for n, arq, l in (("agua", j + "/water.png", 16), ("agua_corre", j + "/water_flow.png", 32), ("fogo", t + "/fire_0.png", 16), ("fogo_1", t + "/fire_1.png", 16), ("fogo_portal", t + "/portal.png", 16)):
        f = np.asarray(Image.open(arq).convert("RGBA")).astype(float); v[n] = [f[y:y + 16, :16] for y in range(0, f.shape[0], l)]
    quatro(v)
    for n in v: T[n] = v[n][0].copy()
    r = os.path.join(pasta, "../1_2_2/terrain/"); s = np.asarray(Image.open(r + "sun.png").convert("RGBA")).astype(float); texturas.quartos("sol", s, T); l = np.asarray(Image.open(r + "moon_phases.png").convert("RGBA")).astype(float)
    for k in range(8): texturas.quartos("lua%d" % k, l[k // 4 * 32:k // 4 * 32 + 32, k % 4 * 32:k % 4 * 32 + 32], T)
    return v
def main():
    if len(sys.argv) < 3: raise SystemExit(__doc__)
    try: T, falta = (converte_pasta if os.path.isdir(sys.argv[1]) else converte)(sys.argv[1])
    except (zipfile.BadZipFile, OSError) as e: raise SystemExit("não li %s: %s" % (sys.argv[1], e))
    if len(falta) == len(N): raise SystemExit("nenhuma textura do Minecraft neste arquivo; é o client.jar da versão?")
    pasta = os.path.isdir(sys.argv[1]); fitas = fitas_da_pasta(sys.argv[1], T) if pasta else {}
    if os.environ.get("SITE"): soltas(os.environ["SITE"], T, falta, fitas)
    if not pasta:
        for f in COURO: T[f + "_couro"][..., :3] *= np.array([160, 101, 64]) / 255 # no Java o couro é pintado na hora
    px, im = texturas.atlas(T); gui, peles, nuvens = interface.nossa(texturas.T), interface.segunda_nossa(), interface.nuvens_nossas(); r = os.path.join(sys.argv[1], "..")
    if os.path.isfile(os.path.join(r, "1_2_2/gui/java/widgets.png")): gui = interface.java(os.path.join(r, "1_2_2")); peles = interface.segunda_java(os.path.join(r, "1_2_2")); print("interface, letras e peles da pasta 1_2_2")
    if os.path.isfile(os.path.join(sys.argv[1], "res/environment/clouds.png")): nuvens = interface.nuvens_java(os.path.join(sys.argv[1], "res/environment/clouds.png"))
    px = interface.junta(px, gui, peles, nuvens) + texturas.fitas(T, fitas) + interface.argb(interface.coisas(os.environ.get("SITE"))); open(sys.argv[2], "wb").write(b"UTX5" + struct.pack(">III", len(T), texturas.assinatura(), zlib.crc32(px)) + px)
    if len(sys.argv) > 3: texturas.previa(im, len(T), sys.argv[3])
    print("%d texturas do jar; %d ficaram com a nossa%s" % (len(N) - len(falta), len(T) - len(N) + len(falta), ": faltam " + ", ".join(falta) if falta else ""))
    return 2 if falta else 0
if __name__ == "__main__": sys.exit(main())
