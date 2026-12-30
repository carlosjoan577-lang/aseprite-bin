"""O Minecraft e o Forge 1.12.2 vistos por um mod durante a conversão: guarda o que ele registra, monta e desenha."""
import io, json, math, zipfile
from .avalia import Falta, Lanca, Mod, Obj, Sim, conta, f32
from .classfile import parse_desc
MR, MB = "net/minecraft/client/model/ModelRenderer", "net/minecraft/client/model/ModelBase"
CIMA = {"net/minecraft/entity/monster/EntityMob": "net/minecraft/entity/EntityCreature", "net/minecraft/entity/EntityCreature": "net/minecraft/entity/EntityLiving", "net/minecraft/entity/EntityLiving": "net/minecraft/entity/EntityLivingBase", "net/minecraft/entity/EntityLivingBase": "net/minecraft/entity/Entity",
    "net/minecraft/client/renderer/entity/RenderLiving": "net/minecraft/client/renderer/entity/RenderLivingBase", "net/minecraft/client/renderer/entity/RenderLivingBase": "net/minecraft/client/renderer/entity/Render", "net/minecraft/item/ItemBlock": "net/minecraft/item/Item", "net/minecraft/entity/player/EntityPlayer": "net/minecraft/entity/EntityLivingBase"}
LADOS = ["DOWN", "UP", "NORTH", "SOUTH", "WEST", "EAST"]; HORIZ = [3, 4, 2, 5]  # do número horizontal (sul, oeste, norte, leste) ao lado
GL = {"func_179094_E": "push", "func_179121_F": "pop", "func_179109_b": "move", "func_179152_a": "escala", "func_179139_a": "escala", "func_179114_b": "gira", "glPushMatrix": "push", "glPopMatrix": "pop", "glTranslatef": "move", "glTranslated": "move", "glScalef": "escala", "glScaled": "escala", "glRotatef": "gira", "glRotated": "gira"}
UM = [[1.0 if i == j else 0.0 for j in range(4)] for i in range(4)]
def vezes(a, b): return [[sum(a[i][k] * b[k][j] for k in range(4)) for j in range(4)] for i in range(4)]
def move(x, y, z): return [[1, 0, 0, x], [0, 1, 0, y], [0, 0, 1, z], [0, 0, 0, 1]]
def escala(x, y, z): return [[x, 0, 0, 0], [0, y, 0, 0], [0, 0, z, 0], [0, 0, 0, 1]]
def gira(g, x, y, z):
    n = math.sqrt(x * x + y * y + z * z)
    if n == 0: return UM
    x, y, z = x / n, y / n, z / n; c, s = math.cos(math.radians(g)), math.sin(math.radians(g)); k = 1 - c
    return [[x * x * k + c, x * y * k - z * s, x * z * k + y * s, 0], [y * x * k + z * s, y * y * k + c, y * z * k - x * s, 0], [x * z * k - y * s, y * z * k + x * s, z * z * k + c, 0], [0, 0, 0, 1]]


class Forge:
    """Responde pelo que não é do mod. `cena` diz o que está acontecendo com a criatura que está sendo desenhada."""
    def __init__(s, jars):
        s.arq = {}
        for j in jars:
            z = zipfile.ZipFile(j)
            for n in z.namelist():
                if not n.endswith("/"): s.arq.setdefault(n, z.read(n))
        s.m = Mod(lambda n: s.arq[n + ".class"], {n[:-6] for n in s.arq if n.endswith(".class")}); s.m.fora = s
        s.criaturas, s.maquinas, s.desenho, s.desenho_maq, s.campos = [], {}, {}, {}, {}; s.pilha = [UM]; s.feito = []; s.cena = dict(remoto=1, dia=0, tubo=0, monta=None, anda=0); s.sorte = 0; s.sorteios = []; s.falas = []; s.poses = []; s.textura = None; s.avisos = {}; s.props = {}
        base = s.m.acha
        # o desenho de uma peça e o de uma animação são anotados, não seguidos
        s.m.acha = lambda n, sig: None if n and (sig == "func_78785_a(F)V" and s.m.eh(n, MR) or sig.startswith(("initTBL(Lnet", "initBKM(Lnet", "updateModel(", "isEntityMoving("))) else base(n, sig)
    def eh(s, n, de):
        while n:
            if n == de: return True
            n = CIMA.get(n)
        return de == "java/lang/Object"
    def enumera(s, n, nome): return s.campos.setdefault((n, nome), Obj(n, nome=nome))
    def lado(s, i): return s.enumera("net/minecraft/util/EnumFacing", LADOS[i])
    def campo(s, n, f):
        if (n, f) in s.campos: return s.campos[n, f]
        if n.endswith("Plane"): return s.enumera(n, f)
        return s.enumera(n, f)
    def padrao(s, o, n, f, d):
        if f in o.f: return o.f[f]
        x = {"field_70170_p": lambda: s.mundo(), "field_70714_bg": lambda: Obj("tarefas", v=[]), "field_70715_bh": lambda: Obj("tarefas", v=[]), "field_78804_l": lambda: [], "field_78806_j": lambda: 1, "field_70146_Z": lambda: Obj("java/util/Random")}.get(f)
        if x: x = x(); o.f[f] = x; return x
        if f == "field_72995_K": return s.cena["remoto"]
        return 0 if d[0] in "ZBCSIJ" else 0.0 if d[0] in "FD" else None
    def pos(s, o, f, x): pass
    def mundo(s): return s.campos.setdefault("mundo", Obj("net/minecraft/world/World"))
    def anota(s, o, x): s.falas.append((o, x))

    def cria(s, o, n, sig, a):
        o.f.setdefault("de", n); o.f.setdefault("args", a); o.f.setdefault("sig", sig); f = o.f
        if n == MB: f.update(field_78090_t=64, field_78089_u=32, field_78092_r=[])
        elif n == MR:
            f.update(field_78795_f=0.0, field_78796_g=0.0, field_78808_h=0.0, field_78800_c=0.0, field_78797_d=0.0, field_78798_e=0.0, field_82906_o=0.0, field_82908_p=0.0, field_82907_q=0.0, field_78804_l=[], field_78805_m=None, field_78809_i=0, field_78806_j=1, field_78807_k=0, tu=0, tv=0, field_78802_n=a[1] if len(a) == 2 else None)
            a[0].f["field_78092_r"].append(o); f["folha"] = (a[0].f["field_78090_t"], a[0].f["field_78089_u"])
            if len(a) == 3: f["tu"], f["tv"] = a[1:]
        elif n.endswith("ModelBox"): f["caixa"] = tuple(a[1:])
        elif n.endswith("ResourceLocation"): f["nome"] = (a[0] if len(a) == 1 else a[0] + ":" + a[1]).lower()  # o 1.12 passa tudo para minúsculas
        elif n.endswith(("ArrayList", "LinkedList")): f["v"] = list(s.itens(a[0])) if a and not isinstance(a[0], int) else []
        elif n.endswith(("HashMap", "LinkedHashMap")): f["d"] = {}
        elif n.endswith("AxisAlignedBB"): f["v"] = a
        elif n in ("net/minecraft/client/renderer/entity/RenderLiving", "net/minecraft/client/renderer/entity/RenderLivingBase"): f["modelo"], f["sombra"] = a[1], a[2]
        elif n == "net/minecraft/block/Block": f["material"] = a[0].f["nome"]
        elif n.endswith("StringBuilder"): f["t"] = a[0] if a and isinstance(a[0], str) else ""
        elif n.endswith("/EntityMob") or n.endswith("/EntityCreature"): f.update(field_70170_p=a[0], atrib={"field_111263_d": .7, "field_111267_a": 20.0, "field_111265_b": 16.0, "field_111266_c": 0.0, "field_188791_g": 0.0}); s.m.chama(o, "func_110147_ax()V"); s.m.chama(o, "func_184651_r()V") if s.m.acha(o.c, "func_184651_r()V") else None
    def itens(s, x): return x if isinstance(x, list) else x.f["v"]

    def tabela(s, o, nome):
        """Lê um modelo do Tabula (.tbl) ou do Bookworm (.bkm) e entrega as peças como o Bookworm faria."""
        dom, p = nome.split(":"); z = zipfile.ZipFile(io.BytesIO(s.arq["assets/%s/%s" % (dom, p)])); fim = ".bkm" if p.endswith(".bkm") else ".json"; j = json.loads(z.read(next(n for n in z.namelist() if n.endswith(fim))))
        BR, MP = "net/soggymustache/bookworm/client/animation/part/BookwormModelRenderer", "net/soggymustache/bookworm/client/model/ModelPart"; por = {}; velho = fim == ".json"
        o.f["field_78089_u"], o.f["field_78090_t"] = (j["textureHeight"], j["textureWidth"]) if velho else (j["th"], j["tw"])
        def poe(c, pai):
            n = c["name"]; txo, r, of, p_, d, mi = [c[k] for k in (("txOffset", "rotation", "offset", "position", "dimensions", "txMirror") if velho else ("txo", "rot", "off", "pos", "box", "txm"))]
            q = Obj(BR); s.m.cria(q, BR, "(Lnet/soggymustache/bookworm/client/animation/part/BookwormModelBase;IILjava/lang/String;)V", (o, int(txo[0]), int(txo[1]), n)); f = q.f; f["field_78809_i"] = int(bool(mi))
            f["field_78800_c"], f["field_78797_d"], f["field_78798_e"] = map(float, p_); f["field_78795_f"], f["field_78796_g"], f["field_78808_h"] = [math.radians(float(v)) for v in r]; f["field_78804_l"].append(Obj("caixa", de="ModelBox", caixa=(f["tu"], f["tv"], *map(float, of), *map(int, d), 0.0), espelho=int(bool(mi) and velho)))
            pt = Obj(MP, part=q, topLevel=int(pai is None)); o.f["parts"].f["v"].append(pt); por.setdefault(n, q)
            if pai is not None: s.chama(pai, MR, "func_78792_a(Lnet/minecraft/client/model/ModelRenderer;)V", [q])
            return q
        def desce(c, pai):
            q = poe(c, pai)
            for k in c.get("children", []): desce(k, q)
        for c in j["cubes"]:
            if velho: desce(c, None)
            else: poe(c, None if c["par"] == "null" else por[c["par"]])

    def chama(s, o, n, sig, a):
        nome = sig.split("(")[0]; p = n.split("/")[-1]; f = o.f if isinstance(o, Obj) else {}
        # desenho
        if nome in GL and (n.startswith("org/lwjgl") or p == "GlStateManager"):
            k = GL[nome]
            if k == "push": s.pilha.append(s.pilha[-1])
            elif k == "pop": s.pilha.pop()
            else:
                a = [float(x) for x in a]; s.pilha[-1] = vezes(s.pilha[-1], move(*[x * 16 for x in a]) if k == "move" else escala(*a) if k == "escala" else gira(*a))
            return None
        if n.startswith("org/lwjgl") or p == "GlStateManager": return None
        if o is not None and s.m.eh(o.c if isinstance(o, Obj) else "", MR):
            if nome == "func_78785_a": s.feito.append((o, s.pilha[-1])); return None
            if nome == "func_78793_a": f["field_78800_c"], f["field_78797_d"], f["field_78798_e"] = a; return None
            if nome == "func_78784_a": f["tu"], f["tv"] = a; return o
            if nome == "func_78787_b": f["folha"] = tuple(a); return o
            if nome in ("func_78790_a", "func_78789_a"):
                e = a[6:] if nome == "func_78790_a" else [0.0]; f["field_78804_l"].append(Obj("caixa", de="ModelBox", caixa=(f["tu"], f["tv"], *a[:6], *e), espelho=f["field_78809_i"] if len(a) < 7 or sig.count("Z") == 0 else a[6])); return o
            if nome == "func_78792_a": f["field_78805_m"] = (f["field_78805_m"] or []) + [a[0]]; return None
        if s.m.eh(n, MB) and nome in ("func_78087_a", "func_78088_a", "func_78086_a"): return None
        if nome.startswith(("initTBL", "initBKM")): s.tabela(o, a[0].f["nome"]); f["loaded"] = a[0]; return None
        if nome == "updateModel": s.poses.append((o, a[0])); return None
        if nome == "isEntityMoving": return s.cena["anda"]
        if nome in ("func_177041_b", "func_77041_b", "func_110776_a", "func_147499_a", "func_110577_a"):
            if a and isinstance(a[0], Obj) and "nome" in a[0].f: s.textura = a[0].f["nome"]
            return None
        if p in ("MathHelper", "Math", "StrictMath"):
            k = {"func_76134_b": "cos", "func_76126_a": "sin", "func_76135_e": "abs", "func_76129_c": "sqrt", "func_76133_a": "sqrt"}.get(nome, nome); x = a[0]
            if k in ("cos", "sin"): return Sim("math.%s(%s * 57.29577951)" % (k, x.t)) if isinstance(x, Sim) else getattr(math, k)(x)
            if k == "abs": return Sim("math.abs(%s)" % x.t) if isinstance(x, Sim) else abs(x)
            if k == "toRadians": return conta("/", x, 57.29577951308232, float)
            if k == "toDegrees": return conta("*", x, 57.29577951308232, float)
            if k == "sqrt": return math.sqrt(x)
            if k in ("max", "min"): return getattr(__builtins__, k, None)(*a) if not isinstance(__builtins__, dict) else __builtins__[k](*a)
            if k == "random": return .5
        # coleções
        if isinstance(o, list) or "v" in f and p not in ("AxisAlignedBB",):
            v = s.itens(o)
            if nome == "add": v.append(a[0]) if len(a) == 1 else v.insert(a[0], a[1]); return 1
            if nome == "get": return v[a[0]]
            if nome == "size": return len(v)
            if nome == "isEmpty": return int(not v)
            if nome == "contains": return int(a[0] in v)
            if nome == "clear": v.clear(); return None
            if nome == "stream": return Obj("java/util/stream/Stream", v=list(v))
            if nome == "filter": return Obj(o.c, v=[x for x in v if s.m.solta(a[0], x)])
            if nome == "forEach": [s.m.solta(a[0], x) for x in v]; return None
            if nome == "iterator": return Obj("java/util/Iterator", v=v, i=[0])
            if nome == "toArray": return list(v)
            if nome == "hasNext": return int(f["i"][0] < len(v))
            if nome == "next": f["i"][0] += 1; return v[f["i"][0] - 1]
            if nome == "func_75776_a": v.append((a[0], a[1])); return None
            if nome == "func_85156_a": v[:] = [x for x in v if x[1] is not a[0]]; return None
        if nome == "newArrayList": return Obj("java/util/ArrayList", v=[])
        if "d" in f:
            if nome == "put": f["d"][a[0]] = a[1]; return None
            if nome == "get": return f["d"].get(a[0])
            if nome == "containsKey": return int(a[0] in f["d"])
        if p == "StringBuilder":
            if nome == "append": f["t"] += str(a[0].f.get("nome") if isinstance(a[0], Obj) else a[0]); return o
            if nome == "toString": return f["t"]
        if isinstance(o, str):
            if nome in ("equals", "endsWith", "startsWith"): return int({"equals": lambda: o == a[0], "endsWith": lambda: o.endswith(a[0]), "startsWith": lambda: o.startswith(a[0])}[nome]())
            if nome == "toString": return o
            if nome == "toLowerCase": return o.lower()
        # criaturas
        if nome == "func_110623_a": return f["nome"].split(":")[-1]
        if nome == "func_110624_b": return f["nome"].split(":")[0]
        if nome == "func_70105_a": f["tam"] = tuple(a); return None
        if nome == "func_110147_ax": return None
        if nome == "func_110148_a": f["atrib"].setdefault(a[0].f["nome"], 0.0); return Obj("atributo", dono=f["atrib"], k=a[0].f["nome"])
        if nome == "func_111128_a": f["dono"][f["k"]] = a[0]; return None
        if nome == "func_111126_e": return f["dono"][f["k"]]
        if nome == "func_184185_a": s.anota(o, (a[0], a[1], a[2])); return None
        if nome == "func_70610_aX": return 0
        if nome == "nextInt": s.sorteios.append(a[0]); return s.sorte % a[0]
        if nome in ("nextFloat", "nextDouble"): return .5
        if p == "World" or n.endswith("World"):
            if nome == "func_72935_r": return s.cena["dia"]
            if nome in ("func_180495_p", "func_177230_c"): return Obj("estado", tubo=s.cena["tubo"], prop=s.cena.get("prop"))
            if nome in ("func_72890_a", "func_175625_s"): return None
            if nome == "func_175659_aa": return s.enumera("net/minecraft/world/EnumDifficulty", "NORMAL")
        if o is not None and isinstance(o, Obj) and o.c == "estado":
            if nome == "func_177230_c": return s.enumera("net/minecraft/init/Blocks", "field_150350_a") if not f["tubo"] else Obj("bloco")
            if nome == "func_177228_b": return Obj("props", d={f["prop"][0]: f["prop"][1]} if f["prop"] else {})
            if nome == "func_177229_b": return f["prop"][1]
            if nome == "func_177226_a": return o
            if nome == "func_185904_a": return s.enumera("net/minecraft/block/material/Material", "ar")
        if nome == "func_184187_bx": return s.cena["monta"]
        if nome == "func_184218_aH": return int(s.cena["monta"] is not None)
        if nome == "func_70613_aW": return int(not s.cena["remoto"])
        if nome in ("func_70071_h_", "func_70636_d", "func_70619_bc", "func_70097_a", "func_180663_b", "func_70012_b", "func_82149_j", "func_70634_a", "func_70107_b", "func_184220_m", "func_72838_d"): 
            if nome in ("func_184220_m", "func_72838_d"): s.anota(o, (nome, a))
            return 0
        if nome == "func_145831_w": return s.mundo()
        if nome in ("func_174877_v", "func_177982_a", "func_177977_b", "func_177984_a"): return Obj("net/minecraft/util/math/BlockPos")
        if nome == "func_174813_aQ": return Obj("net/minecraft/util/math/AxisAlignedBB", v=[0.0] * 6)
        # valores do Java
        if p == "EnumFacing" and nome == "values": return [s.lado(i) for i in range(6)]
        if nome == "func_176731_b": return s.lado(HORIZ[a[0]])
        if nome == "ordinal": return LADOS.index(f["nome"]) if f["nome"] in LADOS else sum(ord(x) for x in f["nome"])
        if nome == "getClass": return o
        if nome in ("valueOf", "intValue", "floatValue", "doubleValue", "booleanValue") and n.startswith("java/lang/"): return a[0] if a else o
        if nome == "func_177712_a": return s.props.setdefault(a[0], Obj("propriedade", nome=a[0]))  # duas propriedades de mesmo nome são iguais, venham do bloco que vierem
        if nome == "asList": return Obj("java/util/ArrayList", v=list(a[0]))
        # blocos e itens: o que for configuração devolve o próprio objeto e fica anotado
        if nome in ("func_149711_c", "func_149752_b", "func_149672_a", "func_149715_a", "func_149647_a", "func_77637_a", "func_149663_c", "func_77655_b", "func_77625_d", "func_149713_g", "setRegistryName", "setHarvestLevel"): f[nome] = a if len(a) > 1 else a[0]; return o
        if nome == "getRegistryName": return Obj("net/minecraft/util/ResourceLocation", nome=str(f.get("setRegistryName")))
        if nome == "func_76348_h": f["absoluto"] = 1; return o
        # registros
        if nome == "registerModEntity": s.criaturas.append((a[0].f["nome"], a[1].n, a[2], a[8:10])); return None
        if nome == "registerTileEntity": s.maquinas[a[0].n] = a[1]; return None
        if nome == "registerEntityRenderingHandler": s.desenho[a[0].n] = a[1]; return None
        if nome == "bindTileEntitySpecialRenderer": s.desenho_maq[a[0].n] = a[1]; return None
        if nome == "getRegistry": return Obj("registro", v=[])
        if nome == "registerAll" or nome.startswith("println"): return None
        if nome in ("func_180639_a", "func_180633_a", "func_70693_a"): return 0
        s.avisos[p + "." + nome] = s.avisos.get(p + "." + nome, 0) + 1; r = parse_desc(sig[sig.index("("):])[1]
        return 0 if r[0] in "ZBCSIJ" else 0.0 if r[0] in "FD" else None
