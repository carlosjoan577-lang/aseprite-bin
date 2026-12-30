#!/usr/bin/env python3
"""pacote_sons.py pasta_res saida: monta ultra360_sons.bin e ultra360_musica_NN.bin com os sons do jogo do próprio jogador.

`pasta_res` tem audio/*.xwb e TitleUpdate/{audio,sounds}. Precisa de ffmpeg e gcc.
Com SITE=PASTA na frente, as vozes dos mobs recentes saem de PASTA/sounds.json e PASTA/sounds/*.ogg. Nada disto entra no repositório nem no XEX.
"""
import concurrent.futures as cf, glob, json, os, re, struct, subprocess, sys, tempfile
T = "TitleUpdate/sounds/"; J = T + "java121/"; M = J + "mob/"
# nome no jogo: (origem, velocidade). Origem com "/" é um arquivo sem o número; sem "/" é o nome no banco XWB.
SONS = {}
for a, b in dict(pedra="stone", madeira="wood", cascalho="gravel", grama="grass", areia="sand", la="cloth", neve="snow").items(): SONS["bloco_" + a] = (J + "dig/" + b, 1); SONS["passo_" + a] = (J + "step/" + b, 1)
SONS.update(bloco_metal=(J + "dig/stone", 1.5), passo_metal=(J + "step/stone", 1.5), vidro=(J + "random/glass", 1), nada=(T + "aquatic/entity_player_swim", 1),
    queda=(M + "player/small_fall", 1), queda_grande=(M + "player/big_fall", 1), dor=(M + "player/hurt", 1), teleporte=(M + "enderman/teleport", 1),
    ovo=(M + "chicken/egg", 1), tosa=(M + "sheep/shear", 1), lanca=("random_bow", .5), arco=("random_bow", 1), flecha=("random_bowhit", 1), come=("random_eat", 1), arroto=("random_burp", 1), bebe=("random_drink", 1),
    porta_abre=("random_door_open", 1), porta_fecha=("random_door_close", 1), clique=("random_click", 1), clique_solta=("random_click", .85), alavanca=("random_click", .9), falha=("random_click", 1.2),
    chia=("random_fizz", 1), isqueiro=("fire_ignite", 1), pistao_sai=("tile_piston_out", 1), pistao_entra=("tile_piston_in", 1), bau_abre=("random_chestopen", 1), bau_fecha=("random_chestclosed", 1),
    nota_harpa=("note_harp", 1), nota_bumbo=("note_bd", 1), nota_caixa=("note_snare", 1), nota_chimbal=("note_hat", 1), nota_baixo=("note_bassattack", 1),
    explosao=("random_explode", 1), pavio=("random_fuse", 1), xp=("random_orb", 1), nivel=("random_levelup", 1), pega=("random_pop", 1), quebra=("random_break", 1), agua=("random_splash", 1), fogo=("fire_fire", 1), lava=("liquid_lava", 1), lava_pop=("liquid_lavapop", 1), caverna=("ambient_cave_cave", 1))
for a, b, v, d, m in (("ovelha", "sheep", "ambient", "ambient", "ambient"), ("vaca", "cow", "ambient", "hurt", "hurt"), ("porco", "pig", "ambient", "ambient", "death"), ("galinha", "chicken", "ambient", "hurt", "hurt"), ("zumbi", "zombie", "ambient", "hurt", "death"), ("esqueleto", "skeleton", "ambient", "hurt", "death"), ("aranha", "spider", "ambient", "ambient", "death")):
    for s, k in (("", v), ("_dor", d), ("_morre", m)): SONS[a + s] = (M + b + "/" + k, 1)
SONS.update(creeper_dor=(M + "creeper/hurt", 1), creeper_morre=(M + "creeper/death", 1))
TAXA_MOB = 22050; TAXA = 32000; TAXA_MUSICA = 24000; MUSICAS = 12 # as doze primeiras do banco; as outras são discos
def banco(f):
    """Sons de um XWB do Xbox 360 como arquivos RIFF: nome, RIFF."""
    d = open(f, "rb").read(); assert d[:4] == b"DNBW"; seg = [struct.unpack(">II", d[12 + 8 * i:20 + 8 * i]) for i in range(5)]; n = struct.unpack(">I", d[seg[0][0] + 4:seg[0][0] + 8])[0]
    for i in range(n):
        p = seg[1][0] + 24 * i; dur, w, po, ta = struct.unpack(">4I", d[p:p + 16]); nome = d[seg[3][0] + 64 * i:][:64].split(b"\0")[0].decode() if seg[3][1] else str(i); c, r = w >> 2 & 7, w >> 5 & 0x3FFFF; dur >>= 4
        if w & 3 != 1: continue
        ex = struct.pack("<HIIIIIIIBBH", 1, 3 if c == 2 else 4, dur, 65536, 0, dur, 0, 0, 0, 4, (ta + 65535) // 65536); h = struct.pack("<HHIIHHH", 0x166, c, r, r * c * 2, 2048, 16, 34) + ex
        yield nome, b"RIFF" + struct.pack("<I", ta + len(h) + 20) + b"WAVEfmt " + struct.pack("<I", len(h)) + h + b"data" + struct.pack("<I", ta) + d[seg[4][0] + po:][:ta]
OUTRO = dict(cave_spider="spider", mooshroom="cow", camel_husk="camel", sulfur_cube="slime", trader_llama="llama") # quem usa a voz de outro
RAIVA = dict(enderman="stare", wolf="growl", warden="roar", ghast="warn", evoker="prepare_summon", horse="angry", donkey="angry", mule="angry", llama="angry", piglin="angry", bee="loop_aggressive", zombified_piglin="angry")
def sons_do_site(site, nomes):
    """Nome no jogo: arquivos, pelos eventos entity.MOB.* do sounds.json. Poucas gravações de cada, para caber na memória."""
    j = json.load(open(os.path.join(site, "sounds.json"))); sai = {}
    def ev(e, n):
        v = []
        for q in j.get(e, {}).get("sounds", []): v += ev(q["name"].split(":")[-1], n) if isinstance(q, dict) and q.get("type") == "event" else [(q["name"] if isinstance(q, dict) else q).split(":")[-1]]
        return v[:n]
    for m in nomes[8:]:
        k = m if any(e.startswith("entity.%s." % m) for e in j) else OUTRO.get(m, m); k2 = OUTRO.get(m, m)
        for fim, es, n in (("", ["ambient", "ambient_land", "idle", "idle_air", "ambient_water", "ambient_without_item", "loop"], 3), ("_dor", ["hurt", "hurt_land"], 2), ("_morre", ["death", "death_land"], 1), ("_raiva", [RAIVA.get(m, "angry")], 1), ("_pulo", ["jump"], 2)):
            v = next((v for q in (k, k2) for e in es if (v := ev("entity.%s.%s" % (q, e), n))), [])
            if v: sai[m + fim] = v
    return sai
def cifra(tmp, chave, dado, taxa):
    """RIFF ou caminho para (amostras, ADPCM)."""
    f = dado
    if isinstance(dado, bytes): f = os.path.join(tmp, re.sub(r"\W", "_", chave) + ".wav"); open(f, "wb").write(dado)
    r = subprocess.run(["ffmpeg", "-v", "error", "-i", f, "-f", "s16le", "-ac", "1", "-ar", str(taxa), "-"], capture_output=True); pcm = r.stdout
    if len(pcm) < 200: raise SystemExit("não decifrei %s: %s" % (chave, r.stderr.decode()[-300:]))
    a = subprocess.run([os.path.join(tmp, "adpcm")], input=pcm, capture_output=True, check=True).stdout; return len(pcm) // 2, a
def main():
    if len(sys.argv) != 3: raise SystemExit(__doc__)
    res, sai = sys.argv[1:]; os.makedirs(sai, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp, cf.ThreadPoolExecutor(4) as ex:
        subprocess.run(["gcc", "-O2", "-o", os.path.join(tmp, "adpcm"), os.path.join(os.path.dirname(os.path.abspath(__file__)), "adpcm.c")], check=True); b = dict(banco(os.path.join(res, "audio/resident.xwb"))); feito = {}; lista = []
        for nome, (de, vel) in SONS.items():
            k = [f for f in sorted(glob.glob(os.path.join(res, glob.escape(de)) + "*.wav")) if re.fullmatch(r"\d*\.wav", f[len(os.path.join(res, de)):])] if "/" in de else [n for n in b if re.fullmatch(re.escape(de) + r"\d*", n)]
            if not k: print("faltou", nome, de); continue
            for i, c in enumerate(k):
                if c not in feito: feito[c] = ex.submit(cifra, tmp, c, c if "/" in de else b[c], TAXA)
                lista.append((nome if len(k) == 1 else "%s.%d" % (nome, i + 1), c, vel))
        if os.environ.get("SITE"):
            t = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../jogo/src/mobs.rs")).read(); nomes = re.findall(r'"(\w+)"', re.search(r"NOMES: \[&str; \d+\] = \[(.*?)\]", t, re.S).group(1)); achou = sons_do_site(os.environ["SITE"], nomes); m = lambda n, k: [n + str(i) for i in range(1, k + 1)]; achou.update(escudo=m("item/shield/block", 5), escudo_quebra=["random/break"], remo_agua=m("entity/boat/paddle_water", 8), remo_terra=m("entity/boat/paddle_land", 6), espinhos=m("enchant/thorns/hit", 4), bolha_sobe=["block/bubble_column/upwards_inside"], bolha_desce=["block/bubble_column/whirlpool_inside"], chuva=["ambient/weather/rain%d" % i for i in range(1, 5)], trovao=["ambient/weather/thunder%d" % i for i in range(1, 4)]); print("sem voz:", [n for n in nomes[8:] if n not in achou])
            for nome, v in achou.items():
                v = [f for f in (os.path.join(os.environ["SITE"], "sounds", a + ".ogg") for a in v) if os.path.isfile(f)]
                for i, c in enumerate(v):
                    if c not in feito: feito[c] = ex.submit(cifra, tmp, c, c, TAXA_MOB)
                    lista.append((nome if len(v) == 1 else "%s.%d" % (nome, i + 1), c, TAXA_MOB / TAXA))
        ini = 8 + 36 * len(lista); dados = bytearray(); onde = {}; cab = b"U3S1" + struct.pack(">I", len(lista))
        for nome, c, vel in lista:
            if c not in onde: n, a = feito[c].result(); onde[c] = (n, ini + len(dados)); dados += a
            n, o = onde[c]; assert len(nome) < 24; cab += nome.encode().ljust(24, b"\0") + struct.pack(">III", min(round(TAXA * vel), 48000), n, o)
        open(os.path.join(sai, "ultra360_sons.bin"), "wb").write(cab + dados); print("%d sons, %d KiB" % (len(lista), (len(cab) + len(dados)) // 1024))
        m = list(banco(os.path.join(res, "audio/streamed.xwb")))[:MUSICAS]
        for i, r in enumerate(ex.map(lambda e: cifra(tmp, "musica" + e[0], e[1], TAXA_MUSICA), m)): open(os.path.join(sai, "ultra360_musica_%02d.bin" % i), "wb").write(b"U3M1" + struct.pack(">II", TAXA_MUSICA, r[0]) + r[1])
        print("%d músicas" % len(m))
if __name__ == "__main__": main()
