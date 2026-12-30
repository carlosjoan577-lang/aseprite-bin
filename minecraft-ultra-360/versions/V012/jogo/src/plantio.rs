//! Árvores no formato do Minecraft recente. Os desenhos são nossos, feitos pelas medidas de altura, raio e galho de cada espécie.
use crate::{blocos::*, horizon::sorte::{RandomSource, XoroshiroRandom}, mundo::Chunk};
/// Onde uma árvore pode nascer: um chunk sendo gerado ou o mundo pronto.
pub trait Canteiro { fn le(&self, x: i32, y: i32, z: i32) -> Option<Estado>; fn poe(&mut self, x: i32, y: i32, z: i32, b: Estado); }
impl Canteiro for Chunk { fn le(&self, x: i32, y: i32, z: i32) -> Option<Estado> { ((0..16).contains(&x) && (0..16).contains(&z)).then(|| self.bloco(x, y, z)) } fn poe(&mut self, x: i32, y: i32, z: i32, b: Estado) { Chunk::poe(self, x, y, z, b); } }
impl Canteiro for crate::mundo::Mundo { fn le(&self, x: i32, y: i32, z: i32) -> Option<Estado> { let p = crate::mundo::BlockPos { x, y, z }; self.carregado(p).then(|| self.bloco(p)) } fn poe(&mut self, x: i32, y: i32, z: i32, b: Estado) { crate::mundo::Mundo::poe(self, crate::mundo::BlockPos { x, y, z }, b); } }
pub const CARVALHO: u8 = 0; pub const ABETO: u8 = 1; pub const BETULA: u8 = 2; pub const DA_SELVA: u8 = 3; pub const ACACIA: u8 = 4; pub const ESCURO: u8 = 5; pub const CEREJEIRA: u8 = 6; pub const CARVALHO_GRANDE: u8 = 7; pub const PINHEIRO: u8 = 8; pub const ABETO_GIGANTE: u8 = 9; pub const SELVA_GIGANTE: u8 = 10; pub const MOITA: u8 = 11; pub const DO_BREJO: u8 = 12; pub const BETULA_ALTA: u8 = 13;
/// As que ocupam 2x2 no chão.
pub const fn larga(t: u8) -> bool { matches!(t, ESCURO | ABETO_GIGANTE | SELVA_GIGANTE) }
const fn sai(a: Estado) -> bool { a == 0 || matches!(id(a), CAPIM | NEVE | DENTE | FLOR | COG_MARROM | COG_VERMELHO | PETALAS | ALTA | ARBUSTO | MUDA | MUDA_CEREJA) }
pub const fn eh_folha(b: Estado) -> bool { matches!(id(b), FOLHAS | FOLHAS2 | CEREJA_FOLHAS | 767..=773) }
pub const fn eh_tronco(b: Estado) -> bool { matches!(id(b), TRONCO | TRONCO2 | CEREJA_TRONCO | 574 | 763 | 774) }
struct Pe<'a, C: Canteiro> { c: &'a mut C, r: &'a mut XoroshiroRandom, t: Estado, f: Estado }
impl<C: Canteiro> Pe<'_, C> {
    fn n(&mut self, k: i32) -> i32 { (self.r.next_int() as u32 >> 4) as i32 % k }
    fn folha(&mut self, x: i32, y: i32, z: i32) { if y < 255 && self.c.le(x, y, z).is_some_and(sai) { self.c.poe(x, y, z, self.f); } }
    /// `eixo`: 0 em pé, 4 leste-oeste, 8 norte-sul.
    fn tronco(&mut self, x: i32, y: i32, z: i32, eixo: u16) { if y < 255 && let Some(a) = self.c.le(x, y, z) && (sai(a) || eh_folha(a) || matches!(id(a), GRAMA | TERRA | AGUA)) { self.c.poe(x, y, z, self.t | eixo); } }
    fn terra(&mut self, x: i32, y: i32, z: i32) { if let Some(a) = self.c.le(x, y, z) { if id(a) == GRAMA { self.c.poe(x, y, z, e(TERRA, 0)); } else if sai(a) { self.tronco(x, y, z, 0); } } }
    /// Camada redonda ou quadrada; `canto` diz se aquele canto fica.
    fn camada(&mut self, x: i32, y: i32, z: i32, r: i32, l: i32, canto: &mut impl FnMut(&mut Self, i32, i32) -> bool) {
        for dz in -r..=r + l { for dx in -r..=r + l { let (a, b) = (if dx > 0 { (dx - l).max(0) } else { -dx }, if dz > 0 { (dz - l).max(0) } else { -dz }); if canto(self, a, b) { self.folha(x + dx, y, z + dz); } } }
    }
    /// Copa do carvalho comum: duas camadas largas, duas estreitas em cruz.
    fn bola(&mut self, x: i32, y: i32, z: i32, r: i32) { for d in 0..4 { let q = (r - d / 2).max(0); let topo = d == 3; self.camada(x, y - 2 + d, z, q, 0, &mut |s, a, b| !(a == q && b == q && q > 0) || !topo && s.n(2) == 0); } }
    fn redonda(&mut self, x: i32, y: i32, z: i32, r: i32, l: i32) { self.camada(x, y, z, r, l, &mut |_, a, b| a * a + b * b <= r * r + r / 2); }
    /// Galho em linha, do pé até a ponta.
    fn galho(&mut self, a: [i32; 3], b: [i32; 3]) { let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]; let n = d.iter().map(|v| v.abs()).max().unwrap_or(0); let eixo = if d[0].abs().max(d[2].abs()) == 0 { 0 } else if d[0].abs() >= d[2].abs() { 4 } else { 8 }; for i in 0..=n { let k = |j: usize| a[j] + if n == 0 { 0 } else { (d[j] * i * 2 + n * d[j].signum()) / (2 * n) }; self.tronco(k(0), k(1), k(2), eixo); } }
}
const LADOS: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];
/// Árvore na posição dada, relativa ao canteiro; o que cai fora dele é ignorado. `y` é o primeiro bloco acima do chão.
pub fn planta(c: &mut impl Canteiro, x: i32, y: i32, z: i32, tipo: u8, r: &mut XoroshiroRandom) {
    let (t, f) = match tipo { ABETO | PINHEIRO | ABETO_GIGANTE => (e(TRONCO, 1), e(FOLHAS, 1)), BETULA | BETULA_ALTA => (e(TRONCO, 2), e(FOLHAS, 2)), DA_SELVA | SELVA_GIGANTE => (e(TRONCO, 3), e(FOLHAS, 3)), MOITA => (e(TRONCO, 3), e(FOLHAS, 0)), ACACIA => (e(TRONCO2, 0), e(FOLHAS2, 0)), ESCURO => (e(TRONCO2, 1), e(FOLHAS2, 1)), CEREJEIRA => (e(CEREJA_TRONCO, 0), e(CEREJA_FOLHAS, 0)), _ => (e(TRONCO, 0), e(FOLHAS, 0)) };
    let mut p = Pe { c, r, t, f }; for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter().take(if larga(tipo) { 4 } else { 1 }) { p.terra(x + dx, y - 1, z + dz); }
    match tipo {
        ABETO => { let h = 5 + p.n(3) + p.n(3); let nu = 1 + p.n(2); let lim = 2 + p.n(2); let (mut q, mut m, mut volta) = (p.n(2), 1, 0); for yy in (y + nu..=y + h + 1).rev() { let k = q; p.camada(x, yy, z, k, 0, &mut |_, a, b| a != k || b != k || k == 0); if q >= m { q = volta; volta = 1; m = (m + 1).min(lim); } else { q += 1; } } for i in 0..h { p.tronco(x, y + i, z, 0); } }
        PINHEIRO => { let h = 6 + p.n(5); let copa = 3 + p.n(2); let lim = 1 + p.n(2); let mut q = 0; for (i, yy) in (y + h - copa..=y + h).rev().enumerate() { let k = q; p.camada(x, yy, z, k, 0, &mut |_, a, b| a != k || b != k || k == 0); if q >= 1 && i as i32 == copa - 1 { q -= 1; } else if q < lim { q += 1; } } for i in 0..h { p.tronco(x, y + i, z, 0); } }
        ABETO_GIGANTE => { let h = 15 + p.n(10); let copa = if p.n(2) == 0 { 13 } else { 5 }.min(h - 3); let mut antes = 0; for yy in y + h - copa..=y + h { let falta = y + h - yy; let q = (falta as f32 / copa as f32 * 3.5) as i32; let k = q + i32::from(falta > 0 && q == antes && yy & 1 == 0); p.redonda(x, yy, z, k, 1); antes = q; } for i in 0..h { for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] { p.tronco(x + a, y + i, z + b, 0); } } }
        BETULA | BETULA_ALTA => { let h = 5 + p.n(3) + if tipo == BETULA_ALTA { p.n(6) } else { 0 }; p.bola(x, y + h - 1, z, 2); for i in 0..h { p.tronco(x, y + i, z, 0); } }
        DA_SELVA => { let h = 4 + p.n(9); p.bola(x, y + h - 1, z, 2); for i in 0..h { p.tronco(x, y + i, z, 0); } }
        SELVA_GIGANTE => {
            let h = 12 + p.n(12); for (i, r) in [(-2, 3), (-1, 3), (0, 2)] { p.redonda(x, y + h + i, z, r, 1); }
            let mut k = h - 2 - p.n(4); while k > h / 2 { let a = p.n(16) as f32 * core::f32::consts::TAU / 16.0; let (dx, dz) = (libm::cosf(a), libm::sinf(a)); let q = 4; let (ex, ez) = (x + libm::floorf(0.5 + dx * q as f32) as i32, z + libm::floorf(0.5 + dz * q as f32) as i32); let b = y + k; p.galho([x + i32::from(dx > 0.0), b - 2, z + i32::from(dz > 0.0)], [ex, b, ez]); p.redonda(ex, b, ez, 2, 0); p.redonda(ex, b + 1, ez, 1, 0); k -= 2 + p.n(4); }
            for i in 0..h { for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] { p.tronco(x + a, y + i, z + b, 0); } }
        }
        ACACIA => {
            let h = 5 + p.n(3) + p.n(3); let l = LADOS[p.n(4) as usize]; let dobra = h - p.n(4) - 1; let mut inclina = 3 - p.n(3); let (mut a, mut b, mut topo) = (x, z, y);
            for i in 0..h { if i >= dobra && inclina > 0 { a += l[0]; b += l[1]; inclina -= 1; } p.tronco(a, y + i, b, 0); topo = y + i; }
            let copa = |p: &mut Pe<_>, x: i32, y: i32, z: i32, r: i32| { p.camada(x, y, z, r, 0, &mut |_, a, b| a != r || b != r); p.camada(x, y + 1, z, r - 1, 0, &mut |_, a, b| a + b <= r - 1); }; copa(&mut p, a, topo, b, 3);
            let m = LADOS[p.n(4) as usize]; if m != l { let sobe = dobra - p.n(2) - 1; let mut k = 1 + p.n(3); let (mut a, mut b, mut alto) = (x, z, 0); let mut i = sobe.max(1); while i < h && k > 0 { a += m[0]; b += m[1]; p.tronco(a, y + i, b, 0); alto = y + i; i += 1; k -= 1; } if alto > 0 { copa(&mut p, a, alto, b, 2); } }
        }
        ESCURO => {
            let h = 6 + p.n(3) + p.n(2); let l = LADOS[p.n(4) as usize]; let dobra = h - p.n(4); let mut inclina = 2 - p.n(3); let (mut a, mut b) = (x, z); let topo = y + h - 1;
            for i in 0..h { if i >= dobra && inclina > 0 { a += l[0]; b += l[1]; inclina -= 1; } for (u, v) in [(0, 0), (1, 0), (0, 1), (1, 1)] { p.tronco(a + u, y + i, b + v, 0); } }
            p.camada(a, topo - 1, b, 2, 1, &mut |_, a, b| a + b < 4); p.camada(a, topo, b, 3, 1, &mut |_, a, b| a + b < 6); p.camada(a, topo + 1, b, 2, 1, &mut |s, a, b| a + b < 4 && (a + b < 3 || s.n(2) == 0)); if p.n(2) == 0 { p.camada(a, topo + 2, b, 0, 1, &mut |_, _, _| true); }
            // troncos curtos que descem da copa
            for dz in -1..=2 { for dx in -1..=2 { if ((0..2).contains(&dx) && (0..2).contains(&dz)) || p.n(3) > 0 { continue; } let k = 2 + p.n(3); for j in 0..k { p.tronco(a + dx, topo - 1 - j, b + dz, 0); } p.camada(a + dx, topo, b + dz, 1, 0, &mut |_, _, _| true); } }
        }
        CEREJEIRA => {
            let h = 7 + p.n(2); let galhos = 1 + p.n(3); let d = p.n(4); for i in 0..h - i32::from(galhos < 3) * 2 { p.tronco(x, y + i, z, 0); } let topo = y + h - 1;
            for g in 0..galhos.min(2) { let l = LADOS[((d + g * 2) & 3) as usize]; let fora = 2 + p.n(3); let b = topo - 4 + g + p.n(2); let ponta = topo - 1 + p.n(2); let (ex, ez) = (x + l[0] * fora, z + l[1] * fora); for i in 1..=fora { p.tronco(x + l[0] * i, b + (ponta - b) * i / (fora * 2), z + l[1] * i, if l[0] != 0 { 4 } else { 8 }); } for yy in b + (ponta - b) / 2..=ponta { p.tronco(ex, yy, ez, 0); } copa_cereja(&mut p, ex, ponta + 1, ez); }
            if galhos != 2 { copa_cereja(&mut p, x, topo + 1 - i32::from(galhos < 3) * 2, z); }
        }
        CARVALHO_GRANDE => {
            // tronco alto com galhos que saem da metade de cima, cada um com a sua bola de folhas
            let h = 7 + p.n(6); let base = h * 3 / 5; let bola = |p: &mut Pe<_>, x, y, z| for (i, q) in [(0, 1), (1, 2), (2, 2), (3, 1)] { p.redonda(x, y + i, z, q, 0); };
            for i in 0..h { p.tronco(x, y + i, z, 0); } bola(&mut p, x, y + h - 2, z); let n = 2 + h / 4 + p.n(2); let giro = p.n(16);
            for g in 0..n { let k = base + (h - 2 - base) * g / n; let a = (giro * 5 + g * 37) as f32 * 0.39 + p.n(8) as f32 * 0.08; let q = 2.2 + p.n(3) as f32 * 0.8; let (ex, ez) = (x + libm::roundf(libm::cosf(a) * q) as i32, z + libm::roundf(libm::sinf(a) * q) as i32); let sobe = 1 + p.n(2); p.galho([x, y + k - 1, z], [ex, y + k - 1 + sobe, ez]); bola(&mut p, ex, y + k - 1 + sobe, ez); }
        }
        MOITA => { p.tronco(x, y, z, 0); p.camada(x, y, z, 2, 0, &mut |s, a, b| a != 2 || b != 2 || s.n(2) == 0); p.camada(x, y + 1, z, 1, 0, &mut |s, a, b| a != 1 || b != 1 || s.n(2) == 0); }
        DO_BREJO => { let h = 5 + p.n(4); p.bola(x, y + h - 1, z, 3); for i in 0..h { p.tronco(x, y + i, z, 0); } }
        _ => { let h = 4 + p.n(3); p.bola(x, y + h - 1, z, 2); for i in 0..h { p.tronco(x, y + i, z, 0); } }
    }
}
/// Nuvem de folhas rosas com pontas penduradas na beira.
fn copa_cereja<C: Canteiro>(p: &mut Pe<C>, x: i32, y: i32, z: i32) {
    for (dy, r) in [(-1, 3), (0, 4), (1, 4), (2, 3), (3, 2)] { p.camada(x, y + dy - 1, z, r, 0, &mut |s, a, b| { let d = a * a + b * b; d <= r * r + 1 && (d < r * r - r || s.n(5) > 0) }); }
    for dz in -4..=4i32 { for dx in -4..=4i32 { let d = dx * dx + dz * dz; if (10..=17).contains(&d) && p.n(3) == 0 { for k in 0..(1 + p.n(2)).min(6 - dx.abs() - dz.abs()) { if p.c.le(x + dx, y - 1 - k, z + dz).is_some_and(eh_folha) { p.folha(x + dx, y - 2 - k, z + dz); } } } } }
}
