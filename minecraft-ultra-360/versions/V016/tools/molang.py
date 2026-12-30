#!/usr/bin/env python3
"""Molang para bytecode de pilha: uma palavra por instrução (operação nos 8 bits altos, argumento nos 24 baixos)."""
import re, struct
OPS = "FIM CONST QUERY VAR GUARDA MAIS MENOS VEZES DIV NEG NAO MENOR MENORIG MAIOR MAIORIG IGUAL DIFER SALTAF SALTA SALTADEF VARCRU ISTO TIRA FUNC".split()
O = {n: i for i, n in enumerate(OPS)}
FUNCS = {n: (i, a) for i, (n, a) in enumerate([("sin", 1), ("cos", 1), ("clamp", 3), ("lerp", 3), ("lerprotate", 3), ("abs", 1), ("min", 2), ("max", 2), ("mod", 2), ("pow", 2), ("sqrt", 1), ("exp", 1), ("floor", 1), ("ceil", 1), ("round", 1), ("random", 2), ("atan2", 2), ("asin", 1), ("acos", 1), ("ln", 1), ("hermite_blend", 1), ("trunc", 1), ("min_angle", 1), ("atan", 1), ("die_roll", 3), ("random_integer", 2), ("die_roll_integer", 3), ("inverse_lerp", 3), ("sign", 1), ("copy_sign", 2)])}
# curvas: 64 + família * 3 + (entra, sai, os dois)
FACIL = {j + "_" + f: 64 + i * 3 + k for i, f in enumerate("quad cubic quart quint sine expo circ back elastic bounce".split()) for k, j in enumerate(("in", "out", "in_out"))}
# a ordem é a mesma de `consulta` em jogo/src/mobs.rs
QUERIES = """anim_time life_time modified_distance_moved modified_move_speed target_x_rotation target_y_rotation is_baby is_on_ground is_in_water is_angry is_sitting is_tamed variant mark_variant
is_sheared is_moving is_sprinting is_charging is_sneaking is_sleeping has_target delta_time frame_alpha body_y_rotation body_x_rotation ground_speed vertical_speed all_animations_finished any_animation_finished hurt_time
is_alive is_swimming swell_amount current_squish_value previous_squish_value model_scale is_shaking is_saddled is_chested health distance_from_camera head_y_rotation head_x_rotation skin_id is_delayed_attacking
is_roaring is_sniffing is_digging is_emerging is_jumping is_levitating is_in_water_or_rain is_gliding is_standing standing_scale is_eating is_grazing is_playing_dead is_croaking is_celebrating time_stamp
trade_tier is_casting is_using_item is_attacking facing_target_to_range_attack death_ticks is_powered is_on_fire is_resting is_stalking is_interested sit_amount lie_amount tail_angle swim_amount has_collision walk_distance is_searching propriedade tentaculo asa segura mira golem_bate nado_peixe""".split()
Q = {n: i for i, n in enumerate(QUERIES)}
# variáveis que o motor da Mojang dá prontas: consulta nossa ou número fixo. Só valem no que o próprio arquivo do mob não calcula
MOTOR = {"gliding_speed_value": 1.0, "goat_has_left_horn": 1.0, "goat_has_right_horn": 1.0, "squid.tentacle_angle": "tentaculo", "wing_flap": "asa", "is_holding_right": "segura", "charge_amount": "mira", "crossbow_charge": "mira", "ischarging": "is_charging",
    "attack_animation_tick": "golem_bate", "animationamount": "nado_peixe", "animationamountprev": "nado_peixe", "swim_amount": "swim_amount", "leftarmswim_amount": "swim_amount", "rightarmswim_amount": "swim_amount", "has_target": "has_target", "liedownamount": "lie_amount", "liedownamounttail": "lie_amount"}
TOK = re.compile(r"\s*(?:(\d+\.?\d*|\.\d+)f?|([A-Za-z_][\w]*(?:\.[A-Za-z_]\w*)*)|'([^']*)'|(\?\?|&&|\|\||<=|>=|==|!=|[-+*/%()<>!?:,;=\[\]{}]))")
class Molang:
    def __init__(s): s.cod = []; s.vars = {}; s.postas = set(); s.lidas = set(); s.textos = {"": 0}; s.faltam = {}; s.feitos = {}; s.nomes = {}; s.dono = 0; s.escritas = set(); [s.texto(x) for x in ("temperate", "warm", "cold", "unrolled", "rolled_up", "rolled_up_peeking", "rolled_up_unrolling")]
    def novo_dono(s): s.dono += 1; s.vars = {}; s.postas = {0, 1, 2}; s.lidas = set(); [s.var(x) for x in ("attack_time", "__i", "state")]
    def var(s, n):
        n = n.lower(); return s.vars.setdefault(n, len(s.vars))
    def texto(s, t): return s.textos.setdefault(t.lower(), len(s.textos))
    def expr(s, t, nomes=None):
        """Endereço do código de um número, de uma expressão ou de vários comandos."""
        if isinstance(t, bool): t = float(t)
        if isinstance(t, list): t = "".join(x if x.rstrip().endswith(";") else x + ";" for x in t)
        k = (t, s.dono if re.search(r"(?i)\b(v|variable|t|temp|array|texture|geometry)\.", t) else None) if isinstance(t, str) else float(t)
        if k in s.feitos: return s.feitos[k]
        s.nomes = nomes or {}; s.o = []
        if isinstance(t, str): s._le(t); s._prog()
        else: s._c(float(t))
        s._e("FIM"); a = len(s.cod); s.cod += s.o; s.feitos[k] = a; return a
    def _le(s, t):
        s.t = []; i = 0; t = t.rstrip()
        while i < len(t):
            m = TOK.match(t, i)
            if not m: raise ValueError("molang: %r em %d" % (t, i))
            i = m.end(); s.t.append(("n", float(m[1])) if m[1] else ("i", m[2]) if m[2] else ("s", m[3]) if m[3] is not None else ("o", m[4]))
        s.t.append(("f", None)); s.p = 0
    def _e(s, op, a=0): s.o.append(O[op] << 24 | a & 0xFFFFFF); return len(s.o) - 1
    def _c(s, v): s._e("CONST"); s.o.append(struct.unpack(">I", struct.pack(">f", v))[0])
    def _v(s, *q): return s.t[s.p][0] == "o" and s.t[s.p][1] in q
    def _come(s, q):
        if not s._v(q): raise ValueError("molang: esperava %s em %s" % (q, s.t[s.p:s.p + 5]))
        s.p += 1
    def _prog(s):
        teve = False
        while s.t[s.p][0] != "f":
            if s._v(";"): s.p += 1; continue
            if teve: s._e("TIRA")
            if s.t[s.p] == ("i", "return"): s.p += 1
            s._atrib(); teve = True
        if not teve: s._c(0.0)
    def _atrib(s):
        a, b = s.t[s.p], s.t[s.p + 1]
        if a[0] == "i" and b == ("o", "=") and re.match(r"(?i)(v|variable|t|temp)\.", a[1]):
            s.p += 2; s._tern(); v = s.var(a[1].split(".", 1)[1]); s.postas.add(v); s._e("GUARDA", v)
        else: s._tern()
    def _alvo(s, i): s.o[i] |= len(s.o) - i - 1
    def _tern(s):
        s._nulo()
        if s._v("?"):
            s.p += 1; j = s._e("SALTAF"); s._atrib()
            if s._v(":"): s.p += 1; k = s._e("SALTA"); s._alvo(j); s._atrib(); s._alvo(k)
            else: k = s._e("SALTA"); s._alvo(j); s._c(0.0); s._alvo(k)
    def _nulo(s):
        ini = len(s.o); s._ou()
        while s._v("??"):
            s.p += 1
            if s.o[-1] >> 24 == O["VAR"]: s.o[-1] = O["VARCRU"] << 24 | s.o[-1] & 0xFFFFFF
            j = s._e("SALTADEF"); s._ou(); s._alvo(j)
    def _ou(s):
        s._e_()
        while s._v("||"): s.p += 1; j = s._e("SALTAF"); s._c(1.0); k = s._e("SALTA"); s._alvo(j); s._e_(); s._e("NAO"); s._e("NAO"); s._alvo(k)
    def _e_(s):
        s._igual()
        while s._v("&&"): s.p += 1; j = s._e("SALTAF"); s._igual(); s._e("NAO"); s._e("NAO"); k = s._e("SALTA"); s._alvo(j); s._c(0.0); s._alvo(k)
    def _bin(s, m, f):
        f()
        while s._v(*m): o = m[s.t[s.p][1]]; s.p += 1; f(); s._e(o)
    def _igual(s): s._bin({"==": "IGUAL", "!=": "DIFER"}, s._rel)
    def _rel(s): s._bin({"<": "MENOR", "<=": "MENORIG", ">": "MAIOR", ">=": "MAIORIG"}, s._soma)
    def _soma(s): s._bin({"+": "MAIS", "-": "MENOS"}, s._mul)
    def _mul(s): s._bin({"*": "VEZES", "/": "DIV"}, s._un)
    def _un(s):
        if s._v("-"): s.p += 1; s._un(); s._e("NEG")
        elif s._v("!"): s.p += 1; s._un(); s._e("NAO")
        elif s._v("+"): s.p += 1; s._un()
        else: s._prim()
    def _args(s):
        n = 0
        if s._v("("):
            s.p += 1
            while not s._v(")"):
                s._atrib(); n += 1
                if s._v(","): s.p += 1
            s.p += 1
        return n
    def _indice(s, lista):
        """Lista com índice: compara um a um, o que passar do fim volta ao começo."""
        s._come("["); s._atrib(); s._come("]"); v = s.var("__i"); s._e("GUARDA", v); s._e("TIRA"); fim = []
        for i, x in enumerate(lista[1:], 1): s._e("VAR", v); s._c(float(i)); s._e("IGUAL"); j = s._e("SALTAF"); s._c(float(x)); fim.append(s._e("SALTA")); s._alvo(j)
        s._c(float(lista[0]))
        for f in fim: s._alvo(f)
    def _prim(s):
        k, x = s.t[s.p]; s.p += 1
        if k == "n": return s._c(x)
        if k == "s": return s._c(float(s.texto(x)))
        if k == "o" and x == "(": s._atrib(); return s._come(")")
        if k == "o" and x == "{":
            n = 0
            while not s._v("}"):
                if s._v(";"): s.p += 1; continue
                if n: s._e("TIRA")
                s._atrib(); n += 1
            s.p += 1
            if not n: s._c(0.0)
            return
        if k != "i": raise ValueError("molang: %s" % (s.t[s.p - 1:],))
        l = x.lower(); a, _, b = l.partition(".")
        if l == "this": s._e("ISTO"); return
        if l in ("true", "false"): return s._c(float(l == "true"))
        if a == "math":
            if b == "pi": return s._c(3.14159265)
            if b.startswith("ease_"): n = s._args(); assert n == 3, b; s._e("FUNC", FACIL[b[5:]]); return
            if b not in FUNCS: raise ValueError("função " + b)
            n = s._args(); assert n == FUNCS[b][1], (b, n); s._e("FUNC", FUNCS[b][0]); return
        if a in ("v", "variable") and b in MOTOR and b not in s.escritas: m = MOTOR[b]; return s._c(m) if isinstance(m, float) else s._e("QUERY", Q[m])
        if a in ("v", "variable", "t", "temp"): v = s.var(b); s.lidas.add(v); s._e("VAR", v); return
        if a in ("q", "query"):
            if b == "property" and s.t[s.p + 1][0] == "s" and s.t[s.p + 1][1].endswith("climate_variant"): n0 = len(s.o); s._args(); del s.o[n0:]; s._e("QUERY", Q["mark_variant"]); return
            if b == "property" and s.t[s.p + 1][0] == "s" and s.t[s.p + 1][1].endswith("armadillo_state"): n0 = len(s.o); s._args(); del s.o[n0:]; s._e("QUERY", Q["propriedade"]); return
            n = s._args()
            for _ in range(n): s._e("TIRA")
            if b in Q: s._e("QUERY", Q[b])
            else: s.faltam[b] = s.faltam.get(b, 0) + 1; s._c(0.0)
            return
        if l in s.nomes:
            v = s.nomes[l]
            if isinstance(v, list): return s._indice(v)
            return s._c(float(v))
        s.faltam[l] = s.faltam.get(l, 0) + 1
        if s._v("["): s.p += 1; s._atrib(); s._come("]"); s._e("TIRA")
        s._c(0.0)
def roda(cod, a, q, v, isto=0.0):
    """A mesma máquina de mobs.rs, para conferir."""
    import math; p = []; f = lambda w: struct.unpack(">f", struct.pack(">I", w))[0]; R = math.radians
    F = [lambda x: math.sin(R(x)), lambda x: math.cos(R(x)), lambda x, a, b: min(max(x, a), b), lambda a, b, t: a + (b - a) * t]
    while 1:
        w = cod[a]; a += 1; o, n = OPS[w >> 24], w & 0xFFFFFF
        if o == "FIM": return p[-1]
        if o == "CONST": p.append(f(cod[a])); a += 1
        elif o == "QUERY": p.append(q.get(QUERIES[n], 0.0))
        elif o == "VAR": p.append(v.get(n, 0.0))
        elif o == "VARCRU": p.append(v.get(n))
        elif o == "GUARDA": v[n] = p[-1]
        elif o == "ISTO": p.append(isto)
        elif o == "TIRA": p.pop()
        elif o == "NEG": p.append(-p.pop())
        elif o == "NAO": p.append(float(p.pop() == 0))
        elif o == "SALTA": a += n
        elif o == "SALTAF": a += n if p.pop() == 0 else 0
        elif o == "SALTADEF":
            if p[-1] is not None: a += n
            else: p.pop()
        elif o == "FUNC": k = FUNCS_N[n]; x = p[-k:]; del p[-k:]; p.append(F[n](*x))
        else: y, x = p.pop(), p.pop(); p.append(float({"MAIS": lambda: x + y, "MENOS": lambda: x - y, "VEZES": lambda: x * y, "DIV": lambda: x / y if y else 0.0, "MENOR": lambda: x < y, "MENORIG": lambda: x <= y, "MAIOR": lambda: x > y, "MAIORIG": lambda: x >= y, "IGUAL": lambda: x == y, "DIFER": lambda: x != y}[o]()))
FUNCS_N = [a for _, a in FUNCS.values()]
if __name__ == "__main__":
    m = Molang(); casos = [("1 + 2 * 3", 7), ("-(4 - 1) / 2", -1.5), ("query.is_baby ? 2.0 : 1.0", 2), ("v.a ?? 5", 5), ("v.b = 3; v.b * 2", 6), ("return v.b ?? 9;", 3), ("0 || 4", 1), ("1 && 0", 0), ("math.clamp(12, 0, 10) - math.sin(90)", 9), ("Array.x[2]", 30), ("Array.x[9]", 10), ("q.life_time > 1 ? {v.c = 4;} : {v.c = 1;}; v.c", 4), ("!q.is_baby", 0), ("'a' == 'A'", 1), ("query.nada(1, 2) + 1", 1), ("this * 2", 4), ("1 ? 0 ? 5 : 6 : 7", 6)]
    v = {}
    for t, r in casos: x = roda(m.cod, m.expr(t, {"array.x": [10, 20, 30]}), {"is_baby": 1.0, "life_time": 2.0}, v, 2.0); assert abs(x - r) < 1e-6, (t, x, r)
    print("PASSOU molang: %d expressões" % len(casos))
