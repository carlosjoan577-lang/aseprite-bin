//! Terreno da superfície: relevo, biomas, cavernas, minérios, árvores e plantas. O ruído e o sorteio são do Horizon; as regras são nossas.
//! Cada chunk sai só da semente e da posição, em qualquer ordem.
use crate::{blocos::*, horizon::{ruido::SimplexNoise, sorte::{RandomSource, XoroshiroRandom, mix_stafford13}}, mundo::Chunk};
use alloc::{boxed::Box, vec::Vec};
pub const MAR: i32 = 62;
pub const OCEANO: u8 = 0; pub const PLANICIE: u8 = 1; pub const DESERTO: u8 = 2; pub const MONTANHA: u8 = 3; pub const FLORESTA: u8 = 4; pub const TAIGA: u8 = 5; pub const PANTANO: u8 = 6; pub const NEVADO: u8 = 12; pub const PRAIA: u8 = 16; pub const SELVA: u8 = 21; pub const BETULAS: u8 = 27; pub const SAVANA: u8 = 35;
/// Nome, cor da grama, cor das folhas. Os números são os da 1.12.2.
pub fn bioma(b: u8) -> (&'static str, u32, u32) {
    match b {
        OCEANO => ("Oceano", 0x8EB971, 0x71A74D), DESERTO => ("Deserto", 0xBFB755, 0xAEA42A), MONTANHA => ("Montanhas", 0x8AB689, 0x6DA36B), FLORESTA => ("Floresta", 0x79C05A, 0x59AE30), TAIGA => ("Taiga", 0x86B783, 0x68A464), PANTANO => ("Pântano", 0x6A7039, 0x6A7039),
        NEVADO => ("Planície nevada", 0x80B497, 0x60A17B), PRAIA => ("Praia", 0x91BD59, 0x77AB2F), SELVA => ("Selva", 0x59C93C, 0x30BB0B), BETULAS => ("Floresta de bétulas", 0x88BB67, 0x6BA941), SAVANA => ("Savana", 0xBFB755, 0xAEA42A), _ => ("Planície", 0x91BD59, 0x77AB2F),
    }
}
pub struct Gerador { semente: i64, relevo: [SimplexNoise; 5], clima: [SimplexNoise; 2], cava: [SimplexNoise; 2], detalhe: SimplexNoise }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coluna { pub alt: i32, pub bioma: u8 }
fn mistura(a: f32, b: f32, t: f32) -> f32 { let t = t.clamp(0.0, 1.0); let t = t * t * (3.0 - 2.0 * t); a + (b - a) * t }
impl Gerador {
    pub fn novo(semente: i64) -> Self { let mut r = XoroshiroRandom::new(semente); Self { semente, relevo: core::array::from_fn(|_| SimplexNoise::new(&mut r)), clima: core::array::from_fn(|_| SimplexNoise::new(&mut r)), cava: core::array::from_fn(|_| SimplexNoise::new(&mut r)), detalhe: SimplexNoise::new(&mut r) } }
    fn sorte(&self, x: i32, z: i32, sal: u64) -> XoroshiroRandom { XoroshiroRandom::new(mix_stafford13((self.semente as u64).wrapping_add(sal.wrapping_mul(0x9E37_79B9_7F4A_7C15)) ^ mix_stafford13((x as u32 as u64) << 32 | z as u32 as u64)) as i64) }
    pub fn coluna(&self, x: i32, z: i32) -> Coluna {
        let (fx, fz) = (f64::from(x), f64::from(z)); let r = |i: usize, e: f64| self.relevo[i].get2(fx / e, fz / e);
        let cont = r(0, 900.0) * 0.75 + r(1, 260.0) * 0.25 + 0.18; // negativo é mar
        let morro = r(2, 110.0) * 0.6 + r(3, 45.0) * 0.28 + r(4, 18.0) * 0.12;
        let serra = mistura(0.0, 1.0, (r(1, 620.0) - 0.15) / 0.45) * mistura(0.0, 1.0, (cont - 0.1) / 0.25);
        let base = if cont < 0.0 { mistura(MAR as f32 + 1.0, 38.0, -cont / 0.45) } else { mistura(MAR as f32 + 1.0, 70.0, cont / 0.35) };
        let h = base + morro * (3.0 + 4.0 * cont.clamp(0.0, 1.0)) + serra * (28.0 + 34.0 * (1.0 - r(3, 190.0).abs()) + morro * 14.0);
        let alt = libm::floorf(h).clamp(8.0, 200.0) as i32;
        let (t, u) = (self.clima[0].get2(fx / 1100.0, fz / 1100.0) + self.detalhe.get2(fx / 60.0, fz / 60.0) * 0.04 - (alt - 90).max(0) as f32 * 0.012, self.clima[1].get2(fx / 800.0, fz / 800.0) + self.detalhe.get2(fz / 60.0, fx / 60.0) * 0.04);
        let bioma = if alt < MAR - 2 { OCEANO } else if alt <= MAR + 1 && cont < 0.06 { PRAIA } else if serra > 0.45 { MONTANHA } else if t > 0.35 { if u < -0.05 { DESERTO } else if u > 0.4 { SELVA } else { SAVANA } } else if t < -0.45 { if u > 0.1 { TAIGA } else { NEVADO } } else if t < -0.2 { TAIGA }
            else if u > 0.45 && alt < 67 { PANTANO } else if u > 0.22 { BETULAS } else if u > -0.12 { FLORESTA } else { PLANICIE };
        Coluna { alt, bioma }
    }
    fn arvores(&self, cx: i32, cz: i32, f: &mut impl FnMut(i32, i32, Coluna, u8, &mut XoroshiroRandom)) {
        let mut r = self.sorte(cx, cz, 1); let centro = self.coluna(cx * 16 + 8, cz * 16 + 8).bioma;
        let n = match centro { FLORESTA | BETULAS => 8, SELVA => 11, TAIGA => 7, PANTANO => 3, MONTANHA => 1, SAVANA => i32::from(r.next_int() & 1 == 0), NEVADO | PLANICIE => i32::from(r.next_int() & 7 == 0), _ => 0 };
        for _ in 0..n {
            let (x, z) = (cx * 16 + (r.next_int() & 15), cz * 16 + (r.next_int() & 15)); let mut s = r.fork(); let c = self.coluna(x, z);
            if c.alt <= MAR || self.entrada(x, z) { continue; }
            let tipo = match c.bioma { FLORESTA => if s.next_int() & 3 == 0 { 2 } else { 0 }, BETULAS => 2, SELVA => 3, TAIGA | NEVADO | MONTANHA => 1, PANTANO | PLANICIE => 0, SAVANA => 4, _ => continue };
            f(x, z, c, tipo, &mut s);
        }
    }
    /// Lugares onde a caverna pode abrir para fora.
    fn entrada(&self, x: i32, z: i32) -> bool { self.detalhe.get2(f64::from(x) / 70.0 + 500.0, f64::from(z) / 70.0) > 0.62 }
    pub fn gera(&self, cx: i32, cz: i32) -> Box<Chunk> {
        let mut c = Box::new(Chunk::novo(cx, cz)); let mut cols = [Coluna { alt: 0, bioma: 0 }; 256];
        for (i, k) in cols.iter_mut().enumerate() { *k = self.coluna(cx * 16 + (i as i32 & 15), cz * 16 + (i as i32 >> 4)); c.bioma[i] = k.bioma; }
        let mut r = self.sorte(cx, cz, 2);
        for (i, k) in cols.iter().enumerate() {
            let (x, z) = (i as i32 & 15, i as i32 >> 4); let fundo = 3 + (r.next_int() & 1);
            let (cima, meio) = match k.bioma { DESERTO | PRAIA => (e(AREIA, 0), e(AREIA, 0)), OCEANO => if k.alt > 50 { (e(AREIA, 0), e(AREIA, 0)) } else { (e(CASCALHO, 0), e(CASCALHO, 0)) }, MONTANHA if k.alt > 96 => (e(PEDRA, 0), e(PEDRA, 0)), _ => if k.alt < MAR { (e(TERRA, 0), e(TERRA, 0)) } else { (e(GRAMA, 0), e(TERRA, 0)) } };
            for y in 0..=k.alt.max(MAR) {
                let b = if y == 0 || y < 4 && r.next_int() & 3 > y { e(MATRIZ, 0) } else if y > k.alt { if y == MAR && matches!(k.bioma, NEVADO) { e(GELO, 0) } else { e(AGUA, 0) } } else if y == k.alt { cima } else if y >= k.alt - fundo { meio } else if y >= k.alt - fundo - 3 && matches!(k.bioma, DESERTO | PRAIA) { e(ARENITO, 0) } else { e(PEDRA, 0) };
                c.poe(x, y, z, b);
            }
        }
        self.minerios(&mut c, &mut r); self.cavernas(&mut c, &cols);
        for (i, k) in cols.iter().enumerate() {
            let (x, z) = (i as i32 & 15, i as i32 >> 4); let y = k.alt + 1; let chao = c.bloco(x, k.alt, z); let v = r.next_int() as u32 >> 8 & 1023;
            if k.alt < MAR { continue; }
            let p = match (id(chao), k.bioma) {
                (_, NEVADO) if chao != 0 => e(NEVE, 0), (PEDRA | GRAMA, MONTANHA) if k.alt > 104 => e(NEVE, 0),
                (GRAMA, b) => { let mato = match b { PLANICIE | SAVANA => 220, SELVA => 300, FLORESTA | BETULAS => 90, _ => 60 }; if v < mato { e(CAPIM, if b == TAIGA && v & 1 == 0 { 2 } else { 1 }) } else if v < mato + 16 { match (v & 7, b) { (0..=2, _) => e(DENTE, 0), (3 | 4, _) => e(FLOR, 0), (5, PANTANO) => e(FLOR, 1), (5, _) => e(FLOR, 8), (6, FLORESTA) => e(FLOR, 2), (6, _) => e(FLOR, 5), (_, FLORESTA | PANTANO | TAIGA) => e(COG_MARROM + (v as u16 >> 3 & 1), 0), _ => e(DENTE, 0) } } else if v == 1023 && b == PLANICIE { e(ABOBORA, v as u16 & 3) } else { 0 } }
                (AREIA, DESERTO) => match v { 0..=5 => { for j in 0..1 + (v as i32 & 1) + 1 { c.poe(x, y + j, z, e(CACTO, 0)); } continue; } 6..=16 => e(ARBUSTO, 0), _ => 0 }, _ => 0,
            };
            if p != 0 { c.poe(x, y, z, p); }
            if k.alt == MAR && id(chao) == GRAMA && v & 7 == 0 { for j in 0..2 + (v as i32 >> 4 & 1) { c.poe(x, y + j, z, e(CANA, 0)); } }
        }
        // as árvores dos chunks em volta também chegam aqui
        for j in -1..=1 { for i in -1..=1 { self.arvores(cx + i, cz + j, &mut |x, z, k, t, s| planta(&mut *c, x - cx * 16, k.alt + 1, z - cz * 16, t, s)); } }
        c
    }
    fn minerios(&self, c: &mut Chunk, r: &mut XoroshiroRandom) {
        // bloco, veios por chunk, tamanho, altura máxima (como na 1.12.2)
        for (b, veios, tam, alto) in [(e(TERRA, 0), 8, 24, 200), (e(CASCALHO, 0), 6, 24, 200), (e(PEDRA, 1), 8, 24, 80), (e(PEDRA, 3), 8, 24, 80), (e(PEDRA, 5), 8, 24, 80), (e(MIN_CARVAO, 0), 20, 14, 128), (e(MIN_FERRO, 0), 20, 8, 64), (e(MIN_OURO, 0), 2, 8, 32), (e(MIN_REDSTONE, 0), 8, 7, 16), (e(MIN_DIAMANTE, 0), 1, 7, 16), (e(MIN_LAPIS, 0), 1, 6, 30)] {
            for _ in 0..veios {
                let mut p = [r.next_int() & 15, (r.next_int() as u32 % alto) as i32 + 1, r.next_int() & 15];
                for _ in 0..tam { if p.iter().zip([16, 250, 16]).all(|(v, m)| (0..m).contains(v)) && c.bloco(p[0], p[1], p[2]) == e(PEDRA, 0) { c.poe(p[0], p[1], p[2], b); } let k = r.next_int(); p[(k as u32 >> 8) as usize % 3] += if k & 1 == 0 { 1 } else { -1 }; }
            }
        }
        if c.bioma[136] == MONTANHA { for _ in 0..4 { let p = [r.next_int() & 15, 4 + (r.next_int() & 27), r.next_int() & 15]; if id(c.bloco(p[0], p[1], p[2])) == PEDRA { c.poe(p[0], p[1], p[2], e(MIN_ESMERALDA, 0)); } } }
    }
    fn cavernas(&self, c: &mut Chunk, cols: &[Coluna; 256]) {
        // o ruído é medido a cada 4 blocos e ligado em linha reta: túnel é onde os dois ruídos passam perto de zero
        let ny = (cols.iter().map(|c| c.alt).max().unwrap_or(0) / 4 + 2) as usize; let mut g: Vec<[f32; 2]> = Vec::with_capacity(25 * ny);
        for z in 0..5 { for x in 0..5 { for y in 0..ny { let p = [f64::from(c.x * 16 + x * 4), y as f64 * 4.0, f64::from(c.z * 16 + z * 4)]; g.push(core::array::from_fn(|i| self.cava[i].get3(p[0] / 58.0, p[1] / 36.0, p[2] / 58.0))); } } }
        for (i, k) in cols.iter().enumerate() {
            let (x, z) = (i & 15, i >> 4); let teto = if k.alt <= MAR + 2 { k.alt - 8 } else if self.entrada(c.x * 16 + x as i32, c.z * 16 + z as i32) { k.alt } else { k.alt - 6 };
            let (tx, tz) = ((x & 3) as f32 / 4.0, (z & 3) as f32 / 4.0);
            for y in 5..=teto {
                let (yy, ty) = (y as usize / 4, (y & 3) as f32 / 4.0); let q = |n: usize| { let a = |i: usize, j: usize, k: usize| g[((z / 4 + j) * 5 + x / 4 + i) * ny + yy + k][n]; let l = |a: f32, b: f32, t: f32| a + (b - a) * t; let f = |k| l(l(a(0, 0, k), a(1, 0, k), tx), l(a(0, 1, k), a(1, 1, k), tx), tz); l(f(0), f(1), ty) };
                let v = q(0); if v.abs() > 0.13 { continue; } let w = q(1); if v * v + w * w > 0.0145 { continue; }
                let b = c.bloco(x as i32, y, z as i32); if matches!(id(b), MATRIZ | AGUA | 0) { continue; }
                c.poe(x as i32, y, z as i32, if y <= 10 { e(LAVA, 0) } else { 0 });
            }
        }
    }
    /// Lugar seco perto da origem para começar.
    pub fn comeco(&self) -> [i32; 2] { for r in 0..200 { for (x, z) in [(r, 0), (-r, 0), (0, r), (0, -r)] { let p = [x * 24 + 8, z * 24 + 8]; let c = self.coluna(p[0], p[1]); if c.alt > MAR + 1 && c.alt < 90 && c.bioma != MONTANHA && !self.entrada(p[0], p[1]) { return p; } } } [8, 8] }
}
/// Onde uma árvore pode nascer: um chunk sendo gerado ou o mundo pronto.
pub trait Canteiro { fn le(&self, x: i32, y: i32, z: i32) -> Option<Estado>; fn poe(&mut self, x: i32, y: i32, z: i32, b: Estado); }
impl Canteiro for Chunk { fn le(&self, x: i32, y: i32, z: i32) -> Option<Estado> { ((0..16).contains(&x) && (0..16).contains(&z)).then(|| self.bloco(x, y, z)) } fn poe(&mut self, x: i32, y: i32, z: i32, b: Estado) { Chunk::poe(self, x, y, z, b); } }
impl Canteiro for crate::mundo::Mundo { fn le(&self, x: i32, y: i32, z: i32) -> Option<Estado> { let p = crate::mundo::BlockPos { x, y, z }; self.carregado(p).then(|| self.bloco(p)) } fn poe(&mut self, x: i32, y: i32, z: i32, b: Estado) { crate::mundo::Mundo::poe(self, crate::mundo::BlockPos { x, y, z }, b); } }
/// Árvore (0 carvalho, 1 abeto, 2 bétula, 3 selva, 4 acácia) na posição relativa ao chunk; o que cai fora dele é ignorado.
pub fn planta(c: &mut impl Canteiro, x: i32, y: i32, z: i32, tipo: u8, r: &mut XoroshiroRandom) {
    let mut poe = |x: i32, y: i32, z: i32, b: Estado, forte: bool| if y < 255 && let Some(a) = c.le(x, y, z) { if a == 0 || matches!(id(a), CAPIM | NEVE | DENTE | FLOR | COG_MARROM | COG_VERMELHO) || forte && matches!(id(a), FOLHAS | FOLHAS2) { c.poe(x, y, z, b); } };
    let k = r.next_int(); let (t, f) = if tipo < 4 { (e(TRONCO, tipo.into()), e(FOLHAS, tipo.into())) } else { (e(TRONCO2, 0), e(FOLHAS2, 0)) };
    let alt = match tipo { 1 => 7 + (k & 3), 2 => 5 + (k & 1), 3 => 7 + (k & 5), _ => 4 + (k & 1) };
    if tipo == 1 {
        let mut raio = 0; for i in 0..alt - 1 { let yy = y + alt - i; for dz in -raio..=raio { for dx in -raio..=raio { let (ax, az): (i32, i32) = (dx, dz); if raio == 0 || ax.abs() + az.abs() < raio * 2 { poe(x + dx, yy, z + dz, f, false); } } } raio = if raio >= 1 + i / 3 { raio - 1 } else { raio + 1 }.max(i32::from(i > 0)).min(3); }
    } else if tipo == 4 {
        for dy in 0..2 { let q = 3 - dy; for dz in -q..=q { for dx in -q..=q { let (ax, az): (i32, i32) = (dx, dz); if ax.abs() + az.abs() < q * 2 { poe(x + dx, y + alt + dy, z + dz, f, false); } } } }
    } else {
        for dy in -3..=0i32 { let q = if dy < -1 { 2 } else { 1 }; for dz in -q..=q { for dx in -q..=q { let (ax, az): (i32, i32) = (dx, dz); if ax.abs() == q && az.abs() == q && (dy == 0 || r.next_int() & 1 == 0) { continue; } poe(x + dx, y + alt + dy, z + dz, f, false); } } }
    }
    for i in 0..alt { poe(x, y + i, z, t, true); }
    if let Some(b) = c.le(x, y - 1, z) && id(b) == GRAMA { c.poe(x, y - 1, z, e(TERRA, 0)); }
}
#[cfg(test)]
mod testes {
    use super::*;
    fn resumo(c: &Chunk) -> u64 { let mut h = 0xcbf2_9ce4_8422_2325u64; for s in &c.s { for b in s.b { h = (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3); } } h }
    #[test]
    fn mesma_semente_mesmo_mundo_em_pc_e_powerpc() {
        let g = Gerador::novo(360); let h: Vec<u64> = [(0, 0), (-3, 7), (40, -25)].iter().map(|(x, z)| resumo(&g.gera(*x, *z))).collect();
        assert_eq!(resumo(&Gerador::novo(360).gera(-3, 7)), h[1]); assert_ne!(resumo(&Gerador::novo(361).gera(-3, 7)), h[1]);
        assert_eq!(h, RESUMOS);
    }
    const RESUMOS: [u64; 3] = [10016221097237050770, 18305695801857003205, 16651747304001907267];
    #[test]
    fn mundo_variado_e_sem_degraus_absurdos() {
        let g = Gerador::novo(360); let mut b = [0u32; 256]; let mut pior = 0;
        for z in -64..64 { for x in -64..64 { let (px, pz) = (x * 48, z * 48); let c = g.coluna(px, pz); b[c.bioma as usize] += 1; pior = pior.max((g.coluna(px + 1, pz).alt - c.alt).abs()); } }
        for (n, q) in b.iter().enumerate().filter(|b| *b.1 > 0) { std::println!("{} {:.1}%", bioma(n as u8).0, *q as f32 / 163.84); }
        assert!(b.iter().filter(|b| **b > 0).count() >= 9 && b[0] < 7000 && b[0] > 800, "{b:?}"); assert!(pior <= 6, "{pior}");
    }
    #[test]
    fn arvore_na_divisa_sai_inteira() {
        let g = Gerador::novo(360); let mut n = 0;
        for cz in -6..6 { for cx in -6..6 { g.arvores(cx, cz, &mut |x, z, k, _, _| if x & 15 == 15 { n += 1; let v = g.gera((x + 1) >> 4, z >> 4); assert!((2..20).any(|d| matches!(id(v.bloco(0, k.alt + d, z & 15)), FOLHAS | FOLHAS2)), "{x} {z}"); }); } }
        assert!(n > 0);
    }
}
