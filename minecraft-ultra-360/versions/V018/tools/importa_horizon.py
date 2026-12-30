#!/usr/bin/env python3
"""Copia do Horizon os trechos usados pelo jogo, sem redigitar nada.

  importa_horizon.py PASTA_DO_HORIZON pasta_de_saida

Cada item sai como está no original. As únicas trocas são as listadas em TROCAS (sem biblioteca padrão no console).
Para se um item sumir ou mudar de forma. Saída: 0 certo, 1 erro.
"""
import re, subprocess, sys, pathlib
COMMIT = "ec103f73863e7c82b0de8d8499a990bf75b0d7a1"
IN = "crates/horizon-client-input/src/"
PAD = [(IN + "gamepad.rs", ["const DEADZONE_MAX", "enum Button", "impl Button", "struct PadState", "impl PadState", "struct Edges", "impl Edges", "const HOTBAR_PREVIOUS", "const HOTBAR_NEXT", "const RADIAL", "const ACTIONS",
        "fn length", "const KEY_TILT", "const SECTOR_EDGE", "fn eight_direction_keys", "fn sector_keys", "const KEY_TILT_MARGIN", "const SECTOR_KEEP_COS", "fn eight_direction_keys_held", "fn heading", "fn radial", "fn move_vector",
        "const YAW_SPEED", "const PITCH_SPEED", "fn look_delta", "struct SmoothLook", "impl SmoothLook", "enum Rumble", "struct Pulse", "impl Pulse", "impl Rumble"]),
       (IN + "radial.rs", ["const RADIAL_TICK", "const RADIAL_PAGE_TICK", "const RADIAL_NOTHING"]), (IN + "mouse.rs", ["struct SmoothDouble", "impl SmoothDouble", "fn java_signum"]), (IN + "input.rs", ["fn keyboard_direction"])]
RELOGIO = [("crates/horizon-client/src/clock.rs", ["struct Timer", "impl Timer"])]
TESTES = [(IN + "gamepad/tests.rs", ["fn " + n for n in """cancelled_holds_stay_released_until_neutral_then_press_again a_stick_holds_the_keys_of_its_nearest_heading
  a_sector_edge_goes_to_the_straight_heading at a_stick_resting_on_a_sector_edge_or_the_key_tilt_keeps_its_keys a_diagonal_tilt_past_the_key_tilt_holds_both_keys a_light_turn_keeps_moving_through_a_sector_change
  a_small_tilt_holds_no_key radial_deadzone_rescales look_turns_right_and_up the_cinematic_camera_eases_the_sticks_turn_in_and_out edges_with_trigger_hysteresis rumble_pulses a_split_buzzes_lighter_and_shorter_than_a_block
  the_trigger_motors_buzz_where_the_action_is a_strength_scales_only_its_own_motors""".split()])]
N = "crates/horizon-core/src/"
SORTE = [(N + "random.rs", ["struct InvalidBound", "trait RandomSource", "struct XoroshiroRandom", "impl XoroshiroRandom", "impl RandomSource for XoroshiroRandom", "fn marsaglia_polar", "const fn mix_stafford13"]),
         (N + "random/positional.rs", ["trait PositionalRandom", "struct XoroshiroPositionalRandom", "impl XoroshiroPositionalRandom", "impl PositionalRandom for XoroshiroPositionalRandom", "const fn position_seed"]),
         (N + "random/hash.rs", ["const K", "const SHIFT", "struct Md5", "impl Md5", "fn seed", "fn seed_from_hash", "fn seed_from_hash_utf16"])]
RUIDO = [(N + "noise/mod.rs", ["struct GradientTable", "impl GradientTable", "const GRADIENTS"]), (N + "noise/simplex.rs", ["const SIMPLEX_GRADIENTS", "struct SimplexNoise", "impl SimplexNoise"])]
TROCAS = [("std::mem::", "core::mem::"), ("std::array::", "core::array::"), ("crate::jmath::log", "libm::log"), ("crate::input::keyboard_direction", "keyboard_direction")]

def item(linhas, nome):
    """Do comentário e atributos que antecedem o item até a chave ou o ponto e vírgula que o fecha na coluna zero."""
    r = re.compile(r"^(pub(\([a-z]+\))? )?" + re.escape(nome) + r"\b(?!<)")
    a = [i for i, l in enumerate(linhas) if r.match(l) and not (nome.startswith("impl") and " for " in l and " for " not in nome)]
    if len(a) != 1: raise SystemExit("erro: '%s' aparece %d vezes" % (nome, len(a)))
    i = f = a[0]
    while i and re.match(r"///|#\[", linhas[i - 1]): i -= 1
    if not re.search(r"(;|\})$", linhas[f]) or linhas[f].endswith("{"):
        while not re.match(r"[}\])]+;?$", linhas[f]): f += 1
    return "\n".join(linhas[i:f + 1]) + "\n"

def monta(raiz, fontes, abre):
    s = "// GERADO por tools/importa_horizon.py. Não editar.\n// Horizon, commit %s, LGPL-3.0-or-later.\n%s" % (COMMIT, abre)
    for arq, nomes in fontes:
        l = (raiz / arq).read_text().split("\n"); s += "\n// --- %s\n" % arq + "\n".join(item(l, n) for n in nomes)
    for a, b in TROCAS: s = s.replace(a, b)
    return s

def main():
    if len(sys.argv) != 3: raise SystemExit(__doc__)
    raiz, sai = map(pathlib.Path, sys.argv[1:])
    c = subprocess.run(["git", "-C", raiz, "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
    if c != COMMIT: raise SystemExit("erro: o Horizon está em %s, esperado %s" % (c, COMMIT))
    (sai / "pad.rs").write_text(monta(raiz, PAD, "#![allow(dead_code, unused_imports)]\nuse crate::config::PadSettings;\nuse crate::mat::Mat;\nuse alloc::{vec, vec::Vec};\n") + '\n#[cfg(test)]\n#[path = "pad_testes.rs"]\nmod testes;\n')
    (sai / "pad_testes.rs").write_text(monta(raiz, TESTES, "use super::*;\n"))
    (sai / "relogio.rs").write_text(monta(raiz, RELOGIO, "#![allow(dead_code)]\n"))
    (sai / "sorte.rs").write_text(monta(raiz, SORTE, "#![allow(dead_code)]\n#[allow(unused_imports)]\nuse crate::mat::Mat;\nuse crate::mundo::BlockPos;\n"))
    (sai / "ruido.rs").write_text(monta(raiz, RUIDO, "#![allow(dead_code)]\n#[allow(unused_imports)]\nuse crate::mat::Mat;\nuse super::sorte::RandomSource;\nuse crate::mundo::floor_i32;\n"))
if __name__ == "__main__": main()
