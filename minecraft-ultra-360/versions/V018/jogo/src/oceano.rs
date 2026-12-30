//! Vida nos mares: algas, relva, corais e pepinos na geração; bolhas, coral que seca e farinha de osso depois.
use crate::{biomas::*, blocos::*, gerador::{Coluna, Gerador, MAR}, horizon::sorte::RandomSource, jogo::Jogo, mundo::{BlockPos, Chunk}};
/// Chance em mil por coluna de relva, e quantas em mil dela são altas.
fn relva(b: u8) -> (u32, u32) { match b { MORNO | TEPIDO => (240, 300), OCEANO => (170, 300), OCEANO_FUNDO => (170, 800), FRIO => (120, 300), RIO => (170, 400), PANTANO => (220, 600), _ => (0, 0) } }
fn algas(b: u8) -> f32 { match b { FRIO | OCEANO | OCEANO_FUNDO => 0.30, TEPIDO => 0.22, _ => 0.0 } }
/// Chão onde planta do mar se prende.
fn segura(b: Estado) -> bool { matches!(id(b), AREIA | CASCALHO | ARGILA | TERRA | PEDRA | ARENITO | GRAMA) }
pub fn povoa(g: &Gerador, c: &mut Chunk, cols: &[Coluna; 256]) {
    if !cols.iter().any(|k| k.alt < MAR && (relva(k.bioma).0 > 0 || k.bioma == MORNO)) { return; } let mut s = g.sorte(c.x, c.z, 71); let mut r = |n: u32| s.next_int() as u32 % n;
    if cols[8 * 16 + 8].bioma == MORNO { for _ in 0..3 + r(5) { let (x, z) = (3 + r(10) as i32, 3 + r(10) as i32); let k = cols[(z * 16 + x) as usize]; if k.bioma == MORNO && k.alt < MAR - 5 && segura(c.bloco(x, k.alt, z)) { recife(c, x, k.alt + 1, z, &mut r); } } }
    for (i, k) in cols.iter().enumerate() {
        let (x, z) = (i as i32 & 15, i as i32 >> 4); let y = k.alt + 1; if y > MAR || c.bloco(x, y, z) != e(AGUA, 0) || !segura(c.bloco(x, k.alt, z)) { continue; }
        let m = algas(k.bioma); if m > 0.0 && y < MAR - 2 { let n = g.mancha(c.x * 16 + x, c.z * 16 + z, 9); if n > 0.05 && (r(1000) as f32) < 1000.0 * m * (n + 0.35).min(1.0) { let h = (1 + r(10) as i32).min(MAR - y); let mut j = 0; while j < h && c.bloco(x, y + j, z) == e(AGUA, 0) { c.poe(x, y + j, z, e(ALGA_PE, 0)); j += 1; } c.poe(x, y + j - 1, z, e(ALGA, r(15) as u16)); continue; } }
        let (q, alta) = relva(k.bioma); if r(1000) < q { if r(1000) < alta && c.bloco(x, y + 1, z) == e(AGUA, 0) { c.poe(x, y, z, e(GRAMA_MAR_ALTA, 0)); c.poe(x, y + 1, z, e(GRAMA_MAR_ALTA, 8)); } else { c.poe(x, y, z, e(GRAMA_MAR, 0)); } }
        else if k.bioma == MORNO && r(160) == 0 { c.poe(x, y, z, e(PEPINOS[r(4) as usize], 0)); }
    }
}
/// Um pedaço de coral com o que cresce nele.
fn bloco(c: &mut Chunk, x: i32, y: i32, z: i32, cor: u16, r: &mut impl FnMut(u32) -> u32) -> bool {
    if !(0..16).contains(&x) || !(0..16).contains(&z) || y >= MAR || !matches!(id(c.bloco(x, y, z)), AGUA | 744..=753) { return false; } c.poe(x, y, z, e(813 + cor, 0));
    if c.bloco(x, y + 1, z) == e(AGUA, 0) { let q = r(20); if q < 5 { let k = r(5) as u16; c.poe(x, y + 1, z, e(if r(2) == 0 { CORAL } else { LEQUE } + k, 0)); } else if q == 5 { c.poe(x, y + 1, z, e(PEPINOS[r(4) as usize], 0)); } } true
}
/// Árvore, garra ou cogumelo de coral, cada um de uma cor.
fn recife(c: &mut Chunk, x: i32, y: i32, z: i32, r: &mut impl FnMut(u32) -> u32) {
    let cor = r(5) as u16; const L: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    match r(3) {
        0 => { let h = 1 + r(3) as i32; for j in 0..h { if !bloco(c, x, y + j, z, cor, r) { return; } } let g = r(4) as usize; for n in 0..2 + r(3) as usize { let (dx, dz) = L[(g + n) % 4]; let (mut a, mut b, mut k) = (x + dx, y + h - 1, z + dz); let mut reto = 0; for i in 0..2 + r(5) { if !bloco(c, a, b, k, cor, r) { break; } b += 1; reto += 1; if i == 0 || reto >= 2 && r(4) == 0 { a += dx; k += dz; reto = 0; } } } }
        1 => { if !bloco(c, x, y, z, cor, r) { return; } let g = r(4) as usize; for n in 0..2 + r(2) as usize { let (dx, dz) = L[(g + n + 3) % 4]; let (mut a, mut b, mut k) = (x, y, z); for i in 0..3 + r(3) { a += dx; k += dz; if i > 0 { b += r(2) as i32; } if !bloco(c, a, b, k, cor, r) { break; } } } }
        _ => { let [h, l, p] = [3 + r(3) as i32, 3 + r(3) as i32, 3 + r(3) as i32]; let fundo = r(3) as i32 + 1; for i in 0..=l { for k in 0..=p { for j in 0..=h { let (bx, by, bz) = (i == 0 || i == l, j == 0 || j == h, k == 0 || k == p); if u8::from(bx) + u8::from(by) + u8::from(bz) == 1 && r(10) > 0 { bloco(c, x + i - l / 2, y + j - fundo, z + k - p / 2, cor, r); } } } } }
    }
}
impl Jogo {
    /// Um vizinho de planta do mar, coral, magma ou areia das almas mudou. Verdadeiro quando já cuidou de tudo.
    pub fn mar_avisa(&mut self, p: BlockPos, b: Estado) -> bool {
        let cima = self.mundo.bloco(p.mais([0, 1, 0])); let alga = |b: Estado| matches!(id(b), ALGA | ALGA_PE);
        match id(b) {
            213 | AREIA_ALMAS => { if cima == e(AGUA, 0) || matches!(id(cima), BOLHAS | REDEMOINHO) { self.pede(p, 20, 0); } false }
            i @ (BOLHAS | REDEMOINHO) => { let baixo = id(self.mundo.bloco(p.mais([0, -1, 0]))); if baixo != i && baixo != if i == BOLHAS { AREIA_ALMAS } else { 213 } { self.mundo.poe(p, e(AGUA, 0)); } else if cima == e(AGUA, 0) { self.mundo.poe(p.mais([0, 1, 0]), b); } true }
            813..=817 => { if !self.molhado_em_volta(p) { let t = 60 + self.acaso(40); self.pede(p, t, 0); } false }
            ALGA if alga(cima) => { self.mundo.poe(p, e(ALGA_PE, 0)); false } ALGA_PE if !alga(cima) => { let k = self.acaso(12) as u16; self.mundo.poe(p, e(ALGA, k)); false }
            GRAMA_MAR_ALTA if b & 8 == 0 && id(cima) != GRAMA_MAR_ALTA => { self.mundo.poe(p, e(AGUA, 0)); true } _ => false,
        }
    }
    pub fn molhado_em_volta(&self, p: BlockPos) -> bool { DIR.iter().any(|d| agua(self.mundo.bloco(p.mais(*d)))) }
    /// Areia das almas sopra para cima, magma puxa para baixo.
    pub fn sopra(&mut self, p: BlockPos) { let n = if id(self.mundo.bloco(p)) == 213 { REDEMOINHO } else { BOLHAS }; for y in 1..400 { let q = p.mais([0, y, 0]); if self.mundo.bloco(q) != e(AGUA, 0) { break; } self.mundo.poe(q, e(n, 0)); } }
    /// Velocidade de quem está numa coluna de bolhas.
    pub fn nas_bolhas(&self, pos: [f64; 3], v: f64) -> f64 { bolha(&self.mundo, pos, v) }
    /// Farinha de osso no fundo do mar: relva em volta e, no oceano morno, também corais.
    pub fn aduba_mar(&mut self, p: BlockPos) -> bool {
        if !segura(self.mundo.bloco(p)) || self.mundo.bloco(p.mais([0, 1, 0])) != e(AGUA, 0) { return false; } let morno = self.mundo.chunk(p.x >> 4, p.z >> 4).is_some_and(|c| c.bioma[((p.z & 15) << 4 | p.x & 15) as usize] == MORNO);
        for n in 0..48 { let mut q = p.mais([0, 1, 0]); for _ in 0..n / 16 { q = q.mais([self.acaso(3) as i32 - 1, (self.acaso(3) as i32 - 1) * self.acaso(3) as i32 / 2, self.acaso(3) as i32 - 1]); } if self.mundo.bloco(q) != e(AGUA, 0) { continue; } let k = self.acaso(5) as u16; let b = if morno && self.acaso(4) == 0 { e(if self.acaso(2) == 0 { CORAL } else { LEQUE } + k, 0) } else { e(GRAMA_MAR, 0) }; if self.apoio(q, b) { self.mundo.poe(q, b); } } true
    }
}
pub fn bolha(m: &crate::mundo::Mundo, pos: [f64; 3], v: f64) -> f64 {
    let p = crate::bichos::bloco_em([pos[0], pos[1] + 0.2, pos[2]]); let i = id(m.bloco(p)); let solto = m.bloco(p.mais([0, 1, 0])) == 0;
    match (i, solto) { (BOLHAS, true) => (v + 0.1).min(1.8), (BOLHAS, false) => (v + 0.06).min(0.7), (REDEMOINHO, true) => (v - 0.03).max(-0.9), (REDEMOINHO, false) => (v - 0.03).max(-0.3), _ => v }
}
#[cfg(test)]
mod testes {
    use super::*; use crate::jogo::{Comandos, testes::{p, passa, plano}};
    fn poco() -> Jogo { let mut g = plano(); g.nascem = false; g.jogador.pos = [30.5, 4.0, 30.5]; for y in 4..14 { for z in -4..=4 { for x in -4..=4 { g.mundo.poe(p(x, y, z), e(if x.abs() == 4 || z.abs() == 4 { PEDRA } else { AGUA }, 0)); } } } passa(&mut g, 3); g }
    #[test]
    fn alga_cresce_e_vira_agua_ao_sair() {
        let mut g = poco(); g.mundo.poe(p(0, 4, 0), e(ALGA, 14)); g.mundo.poe(p(0, 5, 0), e(ALGA, 15)); passa(&mut g, 2); assert_eq!((id(g.mundo.bloco(p(0, 4, 0))), id(g.mundo.bloco(p(0, 5, 0)))), (ALGA_PE, ALGA)); g.arranca(p(0, 4, 0), (Ferramenta::Nenhuma, 0)); passa(&mut g, 2); assert_eq!((g.mundo.bloco(p(0, 4, 0)), g.mundo.bloco(p(0, 5, 0))), (e(AGUA, 0), e(AGUA, 0))); assert_eq!(g.soltos.iter().filter(|s| s.i.id == ALGA).map(|s| u32::from(s.i.n)).sum::<u32>(), 2);
    }
    #[test]
    fn colunas_de_bolhas_sobem_e_descem() {
        for (chao, bolha) in [(AREIA_ALMAS, BOLHAS), (213, REDEMOINHO)] { let mut g = poco(); g.mundo.poe(p(0, 4, 0), e(chao, 0)); passa(&mut g, 24); assert!((5..14).all(|y| id(g.mundo.bloco(p(0, y, 0))) == bolha), "{bolha}"); let mut v = 0.0; for _ in 0..40 { v = g.nas_bolhas([0.5, 8.0, 0.5], v); } assert_eq!(v, if bolha == BOLHAS { 0.7 } else { -0.3 }); g.mundo.poe(p(0, 4, 0), e(PEDRA, 0)); passa(&mut g, 4); assert!((5..14).all(|y| g.mundo.bloco(p(0, y, 0)) == e(AGUA, 0))); }
    }
    #[test]
    fn coral_seca_fora_da_agua() { let mut g = plano(); g.mundo.poe(p(3, 4, 3), e(813, 0)); passa(&mut g, 110); assert_eq!(id(g.mundo.bloco(p(3, 4, 3))), 818); let mut g = poco(); g.mundo.poe(p(1, 4, 1), e(814, 0)); passa(&mut g, 110); assert_eq!(id(g.mundo.bloco(p(1, 4, 1))), 814); }
    #[test]
    fn mares_nascem_com_vida() {
        let g = Gerador::novo(360); let mut tem = std::collections::BTreeMap::new(); let mut vistos = [0; 256]; for z in -40..40 { for x in -40..40 { let k = g.ponto(x * 96, z * 96); if mar(k.bioma) && vistos[k.bioma as usize] < 6 && k.alt < MAR - 8 { vistos[k.bioma as usize] += 1; let c = g.gera(x * 6, z * 6); for y in 20..=MAR { for i in 0..256 { let b = id(c.bloco(i & 15, y, i >> 4)); if matches!(b, 739..=758 | 813..=817) { *tem.entry(b).or_insert(0) += 1; assert!(y <= MAR && c.bloco(i & 15, y - 1, i >> 4) != 0); } } } } } }
        assert!(tem.get(&ALGA).is_some_and(|n| *n > 20) && tem.contains_key(&GRAMA_MAR) && tem.contains_key(&GRAMA_MAR_ALTA), "{tem:?} {vistos:?}"); if vistos[MORNO as usize] > 0 { assert!((813..=817).any(|i| tem.contains_key(&i)) && (744..=753).any(|i| tem.contains_key(&i)), "{tem:?}"); }
    }
    #[test]
    fn quem_nada_na_alga_continua_na_agua() { let mut g = poco(); for y in 4..13 { g.mundo.poe(p(0, y, 0), e(ALGA_PE, 0)); } g.mundo.poe(p(0, 13, 0), e(ALGA, 3)); g.jogador.pos = [0.5, 6.0, 0.5]; g.jogador.antes = g.jogador.pos; g.tick(&Comandos::default(), 0); assert!(g.jogador.na_agua && g.jogador.olho_na_agua(&g.mundo)); passa(&mut g, 3); assert!(g.vida.ar < 300); }
}
