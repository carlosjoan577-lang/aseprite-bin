//! Terreno da superfície no esquema do Minecraft recente: cinco ruídos de clima escolhem bioma e relevo, um ruído de volume quebra as encostas, e só depois entram cavernas, minérios, árvores e plantas.
//! Cada chunk sai só da semente e da posição, em qualquer ordem. O sorteio e a tabela do ruído são do Horizon; as regras são nossas.
pub use crate::{biomas::*, plantio::*};
use crate::{blocos::*, horizon::sorte::{RandomSource, XoroshiroRandom, mix_stafford13}, mundo::Chunk, ruidos::Ruido};
use alloc::{boxed::Box, collections::VecDeque, rc::Rc, vec::Vec};
use core::cell::RefCell;
pub const MAR: i32 = 62;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coluna { pub alt: i32, pub bioma: u8 }
/// Um chunk antes dos blocos: clima, altura e o volume do chão, guardado porque os vizinhos também perguntam.
pub struct Esboco { x: i32, z: i32, pub cols: [Coluna; 256], base: [f32; 25], solto: [f32; 25], y0: i32, camadas: usize, vol: Vec<f32> }
pub struct Gerador { semente: i64, clima: [Ruido; 5], volume: Ruido, queijo: Ruido, tunel: [Ruido; 2], entrada: Ruido, mancha: Ruido, faixas: [u16; 64], guardados: RefCell<VecDeque<Rc<Esboco>>> }
const GUARDA: usize = 160;
fn liga(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
fn hash(x: i32, z: i32, s: u32) -> u32 { let h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (z as u32).wrapping_mul(0x85EB_CA77) ^ s.wrapping_mul(0xC2B2_AE3D); let h = (h ^ h >> 15).wrapping_mul(0x2C1B_3C6D); let h = (h ^ h >> 12).wrapping_mul(0x297A_2D39); h ^ h >> 15 }
/// Valor entre os quatro cantos de uma casa de 4x4.
fn plano(g: &[f32; 25], x: usize, z: usize) -> f32 { let (i, j, tx, tz) = (x / 4, z / 4, (x & 3) as f32 / 4.0, (z & 3) as f32 / 4.0); liga(liga(g[j * 5 + i], g[j * 5 + i + 1], tx), liga(g[j * 5 + i + 5], g[j * 5 + i + 6], tx), tz) }
impl Esboco {
    /// Quanto falta para virar ar: positivo é chão.
    fn coluna(&self, x: usize, z: usize, v: &mut [f32]) { let (i, j, tx, tz) = (x / 4, z / 4, (x & 3) as f32 / 4.0, (z & 3) as f32 / 4.0); let n = self.camadas; let q = |i: usize, j: usize| &self.vol[(j * 5 + i) * n..][..n]; let (a, b, c, d) = (q(i, j), q(i + 1, j), q(i, j + 1), q(i + 1, j + 1)); for k in 0..n { v[k] = liga(liga(a[k], b[k], tx), liga(c[k], d[k], tx), tz); } }
    fn cheio(&self, h: f32, s: f32, v: &[f32], y: i32) -> bool { let d = y - self.y0; if d < 0 { return true; } let k = (d / 8) as usize; if k + 1 >= self.camadas { return false; } h - y as f32 + s * liga(v[k], v[k + 1], (d & 7) as f32 / 8.0) > 0.0 }
}
impl Gerador {
    pub fn novo(semente: i64) -> Self {
        let mut r = XoroshiroRandom::new(semente);
        let clima = [Ruido::novo(&mut r, 4096.0, &[1.5, 0.0, 1.0]), Ruido::novo(&mut r, 1024.0, &[1.0, 1.0]), Ruido::novo(&mut r, 2048.0, &[1.0, 1.0, 2.0, 2.0, 2.0, 1.0]), Ruido::novo(&mut r, 2048.0, &[1.0, 1.0, 0.0, 1.0, 1.0]), Ruido::novo(&mut r, 512.0, &[1.0, 2.0, 1.0])];
        let volume = Ruido::simples(&mut r, 88.0, &[1.0, 1.0, 1.0]); let queijo = Ruido::simples(&mut r, 96.0, &[1.0, 0.6]); let tunel = [Ruido::simples(&mut r, 72.0, &[1.0, 0.35]), Ruido::simples(&mut r, 72.0, &[1.0, 0.35])]; let entrada = Ruido::simples(&mut r, 120.0, &[1.0, 1.0]); let mancha = Ruido::simples(&mut r, 48.0, &[1.0, 1.0, 1.0]);
        // faixas de terracota das terras áridas
        let mut faixas = [e(BARRO, 0); 64]; let mut n = |k: u32| (r.next_int() as u32 >> 3) % k; let mut i = 0; while i < 64 { i += n(5) as usize + 1; if i < 64 { faixas[i] = e(TERRACOTA, 1); } } for (cor, vezes, larg) in [(4, 7, 2), (12, 7, 3), (14, 7, 2)] { for _ in 0..vezes { let (a, l) = (n(64) as usize, 1 + n(larg) as usize); for j in a..(a + l).min(64) { faixas[j] = e(TERRACOTA, cor); } } } let mut a = 4; while a < 62 { faixas[a] = e(TERRACOTA, 0); if n(2) == 0 { faixas[a - 1] = e(TERRACOTA, 8); } if n(2) == 0 { faixas[a + 1] = e(TERRACOTA, 8); } a += 5 + n(14) as usize; }
        Self { semente, clima, volume, queijo, tunel, entrada, mancha, faixas, guardados: RefCell::new(VecDeque::new()) }
    }
    fn sorte(&self, x: i32, z: i32, sal: u64) -> XoroshiroRandom { XoroshiroRandom::new(mix_stafford13((self.semente as u64).wrapping_add(sal.wrapping_mul(0x9E37_79B9_7F4A_7C15)) ^ mix_stafford13((x as u32 as u64) << 32 | z as u32 as u64)) as i64) }
    fn grao(&self, x: i32, z: i32, s: u32) -> u32 { hash(x, z, s ^ (self.semente as u32).wrapping_mul(31) ^ (self.semente >> 32) as u32) }
    fn clima(&self, x: i32, z: i32) -> Clima { let (x, z) = (f64::from(x), f64::from(z)); let q = |i: usize| self.clima[i].em2(x, z); Clima { t: q(0), u: q(1), c: q(2), e: q(3), w: q(4) } }
    fn faz_esboco(&self, cx: i32, cz: i32) -> Esboco {
        let cl: [Clima; 25] = core::array::from_fn(|i| self.clima(cx * 16 + (i as i32 % 5) * 4, cz * 16 + (i as i32 / 5) * 4)); let mut base = [0.0; 25]; let mut solto = [0.0; 25]; let (mut menor, mut maior) = (255.0f32, 0.0f32);
        for i in 0..25 { let (h, s) = relevo(&cl[i]); base[i] = h; solto[i] = s; menor = menor.min(h - s); maior = maior.max(h + s); }
        let y0 = (menor as i32 - 2).max(0) & !7; let camadas = ((maior as i32 + 10 - y0) / 8 + 1).clamp(2, 32) as usize; let mut vol = Vec::with_capacity(25 * camadas);
        for i in 0..25 { let (x, z) = (f64::from(cx * 16 + (i % 5) * 4), f64::from(cz * 16 + (i / 5) * 4)); for k in 0..camadas { vol.push(self.volume.em3(x, f64::from(y0 + k as i32 * 8) * 1.25, z).clamp(-1.0, 1.0)); } }
        let mut s = Esboco { x: cx, z: cz, cols: [Coluna { alt: 0, bioma: 0 }; 256], base, solto, y0, camadas, vol };
        let campo = |f: fn(&Clima) -> f32| -> [f32; 25] { core::array::from_fn(|i| f(&cl[i])) }; let g = [campo(|c| c.t), campo(|c| c.u), campo(|c| c.c), campo(|c| c.e), campo(|c| c.w)]; let mut v = [0.0f32; 32];
        for i in 0..256 {
            let (x, z) = (i & 15, i >> 4); let (h, a) = (plano(&s.base, x, z), plano(&s.solto, x, z)); s.coluna(x, z, &mut v); let mut y = s.y0 + (s.camadas as i32 - 1) * 8; while y > 1 && !s.cheio(h, a, &v, y) { y -= 1; }
            // a divisa entre biomas treme um pouco, como no jogo original
            let k = self.grao(cx * 16 + x as i32, cz * 16 + z as i32, 11); let t = |s: u32| ((k >> s & 255) as f32 / 255.0 - 0.5) * 0.02; let c = Clima { t: plano(&g[0], x, z) + t(0), u: plano(&g[1], x, z) + t(8), c: plano(&g[2], x, z), e: plano(&g[3], x, z) + t(16) * 0.5, w: plano(&g[4], x, z) };
            let mut b = c.bioma();
            // a beira da água é decidida pela altura que saiu de verdade
            if mar(b) && y > MAR { b = if y < MAR + 4 { PRAIA } else { c.no_seco() }; } else if (praia(b) && b != COSTA_PEDRA || rio(b)) && y > MAR + 3 { b = c.no_seco(); }
            s.cols[i] = Coluna { alt: y, bioma: b };
        }
        s
    }
    pub fn esboco(&self, cx: i32, cz: i32) -> Rc<Esboco> {
        if let Some(e) = self.guardados.borrow().iter().rev().find(|e| e.x == cx && e.z == cz) { return e.clone(); }
        let e = Rc::new(self.faz_esboco(cx, cz)); let mut g = self.guardados.borrow_mut(); if g.len() >= GUARDA { g.pop_front(); } g.push_back(e.clone()); e
    }
    /// Um pedaço do trabalho por chamada. Verdadeiro quando os nove esboços que `gera` consulta estão prontos.
    pub fn prepara(&self, cx: i32, cz: i32) -> bool { for j in -1..=1 { for i in -1..=1 { let (x, z) = (cx + i, cz + j); if !self.guardados.borrow().iter().any(|e| e.x == x && e.z == z) { self.esboco(x, z); return i == 1 && j == 1; } } } true }
    pub fn coluna(&self, x: i32, z: i32) -> Coluna { self.esboco(x >> 4, z >> 4).cols[((z & 15) * 16 + (x & 15)) as usize] }
    fn mancha(&self, x: i32, z: i32, n: i32) -> f32 { self.mancha.em2(f64::from(x + n * 5000), f64::from(z - n * 3000)) }
    /// Lugares onde a caverna pode abrir para fora.
    fn entrada(&self, x: i32, z: i32) -> bool { self.entrada.em2(f64::from(x), f64::from(z)) > 0.42 }
    fn arvores(&self, cx: i32, cz: i32, f: &mut impl FnMut(i32, i32, Coluna, u8, &mut XoroshiroRandom)) {
        let mut r = self.sorte(cx, cz, 1); let q = self.esboco(cx, cz); let uma = |r: &mut XoroshiroRandom, k: i32| i32::from(r.next_int() as u32 % k as u32 == 0);
        let n = match q.cols[136].bioma { FLORESTA | BETULAS | BETULAS_ALTAS | TAIGA | TAIGA_NEVADA | TAIGA_ANTIGA | ARVOREDO => 10, CEREJEIRAS => 7, FLORIDA => 6, ESCURA => 16, SELVA => 18, SELVA_RALA => 2, SAVANA | SAVANA_ALTA => 1 + uma(&mut r, 10), SAVANA_VENTO => 2, VENTANIA => uma(&mut r, 3), VENTANIA_FLORESTA => 3, ARIDO_MATA => 5, PANTANO => 2 + uma(&mut r, 10), PLANICIE => uma(&mut r, 14), NEVADO => uma(&mut r, 10), CAMPINA => uma(&mut r, 60), RIO => uma(&mut r, 4), _ => 0 };
        let mut pes: Vec<[i32; 3]> = Vec::new();
        for _ in 0..n {
            let (dx, dz) = (r.next_int() & 15, r.next_int() & 15); let mut s = r.fork(); let c = q.cols[(dz * 16 + dx) as usize]; let k = s.next_int() as u32 >> 8 & 0xFFFF; let em = |p: u32| k % 100 < p; let outra = k / 100;
            let tipo = match c.bioma {
                FLORESTA | FLORIDA | VENTANIA_FLORESTA => if em(20) { BETULA } else if em(30) { CARVALHO_GRANDE } else { CARVALHO }, BETULAS => BETULA, BETULAS_ALTAS => if em(50) { BETULA_ALTA } else { BETULA },
                ESCURA => if em(66) { ESCURO } else if em(74) { BETULA } else if em(82) { CARVALHO_GRANDE } else { CARVALHO }, TAIGA | TAIGA_NEVADA | ARVOREDO => if em(33) { PINHEIRO } else { ABETO }, NEVADO => ABETO, TAIGA_ANTIGA => if em(34) { ABETO_GIGANTE } else if em(56) { PINHEIRO } else { ABETO },
                SELVA => if em(10) { CARVALHO_GRANDE } else if em(48) { MOITA } else if em(64) { SELVA_GIGANTE } else { DA_SELVA }, SELVA_RALA => if em(10) { CARVALHO_GRANDE } else if em(55) { MOITA } else { DA_SELVA }, SAVANA | SAVANA_ALTA | SAVANA_VENTO => if em(80) { ACACIA } else { CARVALHO }, VENTANIA => if em(66) { ABETO } else { CARVALHO },
                CEREJEIRAS => CEREJEIRA, PANTANO => DO_BREJO, ARIDO_MATA if c.alt > 90 => CARVALHO, PLANICIE | RIO => if outra % 3 == 0 { CARVALHO_GRANDE } else { CARVALHO }, CAMPINA => if em(75) { CARVALHO_GRANDE } else { BETULA }, _ => continue,
            };
            let l = larga(tipo); if l && (dx > 14 || dz > 14) { continue; } let longe = match tipo { ESCURO => 3, CEREJEIRA => 5, CARVALHO_GRANDE | ACACIA | ABETO_GIGANTE | SELVA_GIGANTE => 4, _ => 2 };
            if pes.iter().any(|p| (p[0] - dx).abs().max((p[1] - dz).abs()) < longe.max(p[2])) { continue; }
            let (x, z) = (cx * 16 + dx, cz * 16 + dz); let raso = i32::from(tipo == DO_BREJO) * 2; if c.alt < MAR - raso || c.alt > 200 || self.entrada(x, z) { continue; }
            if l && [(1, 0), (0, 1), (1, 1)].iter().any(|(a, b)| { let o = q.cols[((dz + b) * 16 + dx + a) as usize].alt; !(c.alt - 1..=c.alt).contains(&o) }) { continue; }
            pes.push([dx, dz, longe]); f(x, z, c, tipo, &mut s);
        }
    }
    /// Grupos de plantas, com o centro em um chunk e alguns passos de alcance: posição, estado de baixo e se ocupa dois blocos.
    fn grupos(&self, cx: i32, cz: i32, f: &mut impl FnMut(i32, i32, Estado, bool, &mut XoroshiroRandom)) {
        let mut r = self.sorte(cx, cz, 5); let b = self.esboco(cx, cz).cols[136].bioma; let uma = |r: &mut XoroshiroRandom, k: u32| r.next_int() as u32 % k == 0;
        let mut solta = |r: &mut XoroshiroRandom, b: Estado, alta: bool, vezes: i32, raio: i32| { let (x, z) = (cx * 16 + (r.next_int() & 15), cz * 16 + (r.next_int() & 15)); let mut s = r.fork(); for _ in 0..vezes { let mut d = || (s.next_int() as u32 >> 5) as i32 % (raio + 1) - (s.next_int() as u32 >> 5) as i32 % (raio + 1); let (i, j) = (d(), d()); f(x + i, z + j, b, alta, &mut s); } };
        let flor = |r: &mut XoroshiroRandom| { let k = r.next_int() as u32 >> 6; match b { FLORIDA => [e(DENTE, 0), e(FLOR, 0), e(FLOR, 2), e(FLOR, 3), e(FLOR, 4), e(FLOR, 5), e(FLOR, 6), e(FLOR, 7), e(FLOR, 8), e(FLOR, 9), e(FLOR, 10)][k as usize % 11], PANTANO => e(FLOR, 1), PLANICIE => [e(DENTE, 0), e(FLOR, 0), e(FLOR, 3), e(FLOR, 9), e(FLOR, 8), e(FLOR, 4), e(FLOR, 6)][k as usize % 7], CAMPINA => [e(FLOR, 2), e(FLOR, 9), e(FLOR, 0), e(DENTE, 0), e(FLOR, 3), e(FLOR, 8)][k as usize % 6], FLORESTA | BETULAS | BETULAS_ALTAS | ESCURA => [e(DENTE, 0), e(FLOR, 0), e(FLOR, 10)][k as usize % 3], _ => [e(DENTE, 0), e(FLOR, 0)][k as usize % 2] } };
        let n = match b { FLORIDA => 5, CAMPINA => 4, PLANICIE => 1 + i32::from(uma(&mut r, 3)), CEREJEIRAS => 1, SELVA | FLORESTA | BETULAS | BETULAS_ALTAS | ESCURA | PANTANO | TAIGA | SELVA_RALA | VENTANIA | RIO => i32::from(uma(&mut r, 3)), SAVANA | SAVANA_ALTA => i32::from(uma(&mut r, 8)), _ => 0 }; for _ in 0..n { let q = flor(&mut r); solta(&mut r, q, false, 28, 6); }
        if matches!(b, FLORESTA | FLORIDA | BETULAS | BETULAS_ALTAS | ESCURA) && uma(&mut r, if b == FLORIDA { 2 } else { 4 }) { let q = [1, 4, 5][(r.next_int() as u32 >> 4) as usize % 3]; solta(&mut r, e(ALTA, q), true, 14, 5); }
        if b == PLANICIE && uma(&mut r, 24) { solta(&mut r, e(ALTA, 0), true, 30, 7); } if matches!(b, PLANICIE | SAVANA | SAVANA_ALTA | CAMPINA) && uma(&mut r, 3) { solta(&mut r, e(ALTA, 2), true, 40, 7); } if matches!(b, TAIGA | TAIGA_ANTIGA | SELVA) && uma(&mut r, 3) { solta(&mut r, e(ALTA, 3), true, 24, 6); }
        if matches!(b, TAIGA_ANTIGA | ESCURA | PANTANO) || uma(&mut r, 18) { let q = if r.next_int() & 1 == 0 { COG_MARROM } else { COG_VERMELHO }; solta(&mut r, e(q, 0), false, 6, 4); }
        for _ in 0..match b { DESERTO | ARIDO | ARIDO_MATA => 1, _ => 0 } { solta(&mut r, e(ARBUSTO, 0), false, 4, 6); } if matches!(b, DESERTO | ARIDO | ARIDO_MATA) && uma(&mut r, 3) { { solta(&mut r, e(CACTO, 0), false, 6, 6); } }
        for _ in 0..if matches!(b, DESERTO | PANTANO) { 5 } else { 2 } { solta(&mut r, e(CANA, 0), false, 20, 4); } if uma(&mut r, 90) { solta(&mut r, e(ABOBORA, 0), false, 24, 6); } if matches!(b, SELVA) && uma(&mut r, 6) { solta(&mut r, e(MELANCIA, 0), false, 24, 6); } if b == PANTANO { for _ in 0..3 { solta(&mut r, e(NENUFAR, 0), false, 10, 6); } } if b == CEREJEIRAS { for _ in 0..4 { solta(&mut r, e(PETALAS, 0), false, 60, 6); } }
    }
    pub fn gera(&self, cx: i32, cz: i32) -> Box<Chunk> { let mut c = self.chao(cx, cz); self.termina(&mut c); c }
    /// Primeira metade: chão, água e minérios.
    pub fn chao(&self, cx: i32, cz: i32) -> Box<Chunk> {
        let mut c = Box::new(Chunk::novo(cx, cz)); let q = self.esboco(cx, cz); let cols = &q.cols; let mut v = [0.0f32; 32]; for i in 0..256 { c.bioma[i] = cols[i].bioma; }
        // abaixo de tudo que varia é pedra lisa
        let liso = cols.iter().map(|k| k.alt).min().unwrap_or(0).min(MAR) - 19; let liso = liso.min(q.y0).max(5); c.enche(5, liso, e(PEDRA, 0));
        for i in 0..256 { let (x, z) = (i & 15, i >> 4); let (h, a) = (plano(&q.base, x, z), plano(&q.solto, x, z)); q.coluna(x, z, &mut v); let k = cols[i]; self.pinta(&mut c, x as i32, z as i32, k, inclinado(cols, x, z), liso, &|y| y <= k.alt && q.cheio(h, a, &v, y)); }
        let mut r = self.sorte(cx, cz, 2); self.minerios(&mut c, &mut r); c
    }
    /// Segunda metade: cavernas, árvores e plantas.
    pub fn termina(&self, c: &mut Chunk) {
        let (cx, cz) = (c.x, c.z); let q = self.esboco(cx, cz); let cols = &q.cols; self.cavernas(c);
        // árvores e grupos dos chunks em volta também chegam aqui
        for j in -1..=1 { for i in -1..=1 { self.arvores(cx + i, cz + j, &mut |x, z, k, t, s| planta(c, x - cx * 16, k.alt + 1, z - cz * 16, t, s)); } }
        for j in -1..=1 { for i in -1..=1 { self.grupos(cx + i, cz + j, &mut |x, z, b, alta, s| { let (x, z) = (x - cx * 16, z - cz * 16); let k = s.next_int() as u32 >> 7; if (0..16).contains(&x) && (0..16).contains(&z) { self.enfeita(c, x, z, cols[(z * 16 + x) as usize], b, alta, k); } }); } }
        self.relva(c, cols);
    }
    /// O bloco de uma coluna a `d` blocos do chão mais alto acima dele.
    #[allow(clippy::too_many_arguments)]
    fn camada(&self, [px, y, pz]: [i32; 3], b: u8, alt: i32, d: i32, ingreme: bool, m: f32, g: u32) -> Estado {
        let fundo = 3 + (g & 1) as i32 + i32::from(m > 0.2); let (pedra, terra, grama) = (e(PEDRA, 0), e(TERRA, 0), e(GRAMA, 0)); let onda = if matches!(b, ARIDO | ARIDO_MATA) { (m * 3.0) as i32 } else { 0 }; let molhado = d == 0 && y < MAR; let topo = d == 0;
        if d > 18 { pedra } else { match b {
                DESERTO | PRAIA | PRAIA_NEVADA => if d <= fundo { e(AREIA, 0) } else if d < fundo + 4 { e(ARENITO, 0) } else { pedra },
                MORNO | TEPIDO | OCEANO | OCEANO_FUNDO | FRIO | OCEANO_GELADO => if d > fundo { if b == MORNO && d < fundo + 3 { e(ARENITO, 0) } else { pedra } } else if matches!(b, MORNO | TEPIDO) || b == OCEANO && alt > 44 { e(AREIA, 0) } else if m > 0.5 { e(ARGILA, 0) } else { e(CASCALHO, 0) },
                RIO | RIO_GELADO => if d > fundo { pedra } else if y >= MAR { if topo { grama } else { terra } } else { let n = self.mancha(px, pz, 1); if n > 0.18 { e(AREIA, 0) } else if n < -0.3 { e(CASCALHO, 0) } else if m > 0.42 { e(ARGILA, 0) } else { terra } },
                COSTA_PEDRA => if m > 0.35 && d < fundo { e(CASCALHO, 0) } else { pedra },
                ARIDO | ARIDO_MATA => if y > 74 || d > 2 && y > 58 { if b == ARIDO_MATA && y > 92 && d <= fundo { if topo { if m > 0.1 { e(TERRA, 1) } else { grama } } else { terra } } else if topo && y < 80 && !ingreme { e(AREIA, 1) } else { self.faixas[((y + onda) & 63) as usize] } } else if d < 3 { e(AREIA, 1) } else if d < 6 { e(TERRACOTA, 1) } else { pedra },
                RECORTADO => if ingreme { pedra } else if d < fundo { e(BLOCO_NEVE, 0) } else { pedra }, CONGELADO => if ingreme || d >= fundo + 1 { pedra } else if m > 0.3 { e(174, 0) } else if m < -0.55 { e(GELO, 0) } else { e(BLOCO_NEVE, 0) }, ENCOSTA => if ingreme { pedra } else if d < fundo { e(BLOCO_NEVE, 0) } else { pedra },
                PEDREGOSO => if (self.mancha(px + y, pz - y, 2) * 8.0) as i32 % 3 == 1 { e(PEDRA, 3) } else { pedra },
                _ => { let pelado = match b { VENTANIA | VENTANIA_FLORESTA => m > if ingreme { -0.2 } else { 0.45 } || y > 140, ARVOREDO | CAMPINA | CEREJEIRAS => ingreme && m > 0.1, _ => false };
                    if d > fundo || pelado { if pelado && m > 0.62 && d < fundo { e(CASCALHO, 0) } else { pedra } } else if topo && !molhado { match b { TAIGA_ANTIGA => if m > 0.22 { e(TERRA, 1) } else if m > -0.15 { e(TERRA, 2) } else { grama }, SAVANA_VENTO => if m > 0.3 { pedra } else if m > -0.1 { e(TERRA, 1) } else { grama }, _ => grama } } else if molhado && b == PANTANO && m > 0.4 { e(ARGILA, 0) } else { terra } }
            } }
    }
    /// O que cobre a coluna vista de cima, sem gerar o chunk: bloco do chão e se há neve em cima.
    pub fn casca(&self, x: i32, z: i32, k: Coluna, ingreme: bool) -> (Estado, bool) { let (g, m) = (self.grao(x, z, 3), self.mancha(x, z, 0)); let b = self.camada([x, k.alt, z], k.bioma, k.alt, 0, ingreme, m, g); (b, neva(k.bioma).is_some_and(|h| k.alt >= MAR && k.alt + (g >> 20 & 7) as i32 >= h)) }
    /// Altura e bioma num ponto múltiplo de 4, sem o esboço do chunk inteiro. É a mesma conta, sem o tremor da divisa dos biomas.
    pub fn ponto(&self, x: i32, z: i32) -> Coluna {
        let c = self.clima(x, z); let (h, s) = relevo(&c); let mut y = ((h + s) as i32 + 8).clamp(8, 255) & !7; let fora = |y: i32| self.volume.em3(f64::from(x), f64::from(y) * 1.25, f64::from(z)).clamp(-1.0, 1.0); let mut em_cima = fora(y); let mut alt = 1;
        'acha: while y > 1 { let baixo = (y - 8).max(0); let v = fora(baixo); for k in (baixo..y).rev() { if h - k as f32 + s * liga(v, em_cima, (k & 7) as f32 / 8.0) > 0.0 { alt = k; break 'acha; } } y = baixo; em_cima = v; }
        let mut b = c.bioma(); if mar(b) && alt > MAR { b = if alt < MAR + 4 { PRAIA } else { c.no_seco() }; } else if (praia(b) && b != COSTA_PEDRA || rio(b)) && alt > MAR + 3 { b = c.no_seco(); } Coluna { alt: alt.max(1), bioma: b }
    }
    /// As árvores que nascem num chunk: pé, altura do chão e tipo.
    pub fn copas(&self, cx: i32, cz: i32, f: &mut impl FnMut(i32, i32, i32, u8)) { self.arvores(cx, cz, &mut |x, z, k, t, _| f(x, z, k.alt, t)); }
    pub fn acaso(&self, x: i32, z: i32) -> u32 { self.grao(x, z, 21) }
    /// Uma coluna inteira: pedra, terra, areia, água e gelo.
    fn pinta(&self, c: &mut Chunk, x: i32, z: i32, k: Coluna, ingreme: bool, liso: i32, cheio: &impl Fn(i32) -> bool) {
        let (px, pz) = (c.x * 16 + x, c.z * 16 + z); let b = k.bioma; let g = self.grao(px, pz, 3); let m = self.mancha(px, pz, 0); let mut desde = 0;
        for y in (liso..=k.alt.max(MAR)).rev().chain((0..5).rev()) {
            if y < 5 && (y == 0 || (g >> (4 + y * 4) & 15) as i32 > y * 4) { c.poe(x, y, z, e(MATRIZ, 0)); continue; }
            if !cheio(y) { desde = 0; if y <= MAR { let gelo = y == MAR && matches!(b, RIO_GELADO | OCEANO_GELADO | NEVADO | TAIGA_NEVADA | PRAIA_NEVADA | ENCOSTA | ARVOREDO) && (b != OCEANO_GELADO || m > -0.35); c.poe(x, y, z, if gelo { e(GELO, 0) } else { e(AGUA, 0) }); } continue; }
            let d = desde; desde += 1; let bloco = self.camada([px, y, pz], b, k.alt, d, ingreme, m, g);
            c.poe(x, y, z, bloco);
        }
        if let Some(h) = neva(b) && k.alt >= MAR && k.alt + (g >> 20 & 7) as i32 >= h { let t = id(c.bloco(x, k.alt, z)); if !matches!(t, 0 | AGUA | GELO | 174) { c.poe(x, k.alt + 1, z, e(NEVE, 0)); } }
    }
    /// Põe uma planta de grupo se o chão serve.
    #[allow(clippy::too_many_arguments)]
    fn enfeita(&self, c: &mut Chunk, x: i32, z: i32, k: Coluna, b: Estado, alta: bool, n: u32) {
        let y = k.alt + 1; let chao = c.bloco(x, k.alt, z); let aqui = c.bloco(x, y, z); let agua = |c: &Chunk| [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(i, j)| (0..16).contains(&(x + i)) && (0..16).contains(&(z + j)) && id(c.bloco(x + i, k.alt, z + j)) == AGUA);
        match id(b) {
            NENUFAR => if id(c.bloco(x, MAR, z)) == AGUA && c.bloco(x, MAR + 1, z) == 0 { c.poe(x, MAR + 1, z, b); }
            CANA => if aqui == 0 && matches!(id(chao), GRAMA | TERRA | AREIA) && agua(c) { for j in 0..2 + (n % 5 / 2) as i32 { if c.bloco(x, y + j, z) == 0 { c.poe(x, y + j, z, b); } else { break; } } }
            CACTO => if aqui == 0 && id(chao) == AREIA && (1..15).contains(&x) && (1..15).contains(&z) && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|(i, j)| (0..3).all(|h| c.bloco(x + i, y + h, z + j) == 0)) { for j in 0..1 + (n % 3) as i32 { c.poe(x, y + j, z, b); } }
            ARBUSTO => if aqui == 0 && matches!(id(chao), AREIA | TERRACOTA | BARRO | TERRA) { c.poe(x, y, z, b); }
            ABOBORA | MELANCIA => if aqui == 0 && id(chao) == GRAMA && n & 3 == 0 { c.poe(x, y, z, e(id(b), n as u16 >> 3 & 3)); }
            COG_MARROM | COG_VERMELHO => if aqui == 0 && matches!(id(chao), GRAMA | TERRA) && k.alt >= MAR { c.poe(x, y, z, b); }
            PETALAS => if aqui == 0 && id(chao) == GRAMA { c.poe(x, y, z, e(PETALAS, n as u16 & 15)); }
            _ => if aqui == 0 && id(chao) == GRAMA && (!alta || c.bloco(x, y + 1, z) == 0) { c.poe(x, y, z, b); if alta { c.poe(x, y + 1, z, b | 8); } }
        }
    }
    /// Capim e samambaia em manchas, com a densidade de cada bioma.
    fn relva(&self, c: &mut Chunk, cols: &[Coluna; 256]) {
        for (i, k) in cols.iter().enumerate() {
            let (x, z) = (i as i32 & 15, i as i32 >> 4); let cem = match k.bioma { PLANICIE | SAVANA | SAVANA_ALTA | SAVANA_VENTO => 30, CAMPINA => 24, SELVA => 34, SELVA_RALA => 30, TAIGA | TAIGA_ANTIGA => 14, PANTANO => 10, FLORESTA | FLORIDA | BETULAS | BETULAS_ALTAS | ESCURA => 9, CEREJEIRAS => 8, VENTANIA | VENTANIA_FLORESTA | RIO => 6, ARIDO_MATA | PRAIA => 4, TAIGA_NEVADA | NEVADO | ARVOREDO => 3, _ => continue };
            if id(c.bloco(x, k.alt, z)) != GRAMA { continue; } let y = k.alt + 1; let a = c.bloco(x, y, z); if a != 0 && a != e(NEVE, 0) { continue; }
            let (px, pz) = (c.x * 16 + x, c.z * 16 + z); let g = self.grao(px, pz, 7); let m = (self.mancha(px, pz, 3) * 1.3 + 0.75).clamp(0.1, 1.8); if (g % 1000) as f32 >= cem as f32 * 10.0 * m { continue; }
            c.poe(x, y, z, e(CAPIM, if matches!(k.bioma, TAIGA | TAIGA_ANTIGA | TAIGA_NEVADA) && g >> 12 & 3 > 0 || k.bioma == SELVA && g >> 12 & 3 == 0 { 2 } else { 1 }));
        }
    }
    fn minerios(&self, c: &mut Chunk, r: &mut XoroshiroRandom) {
        let alto = matches!(c.bioma[136], VENTANIA | VENTANIA_FLORESTA | RECORTADO | CONGELADO | PEDREGOSO | ENCOSTA | ARVOREDO | CAMPINA | CEREJEIRAS); let topo = c.s.len() as u32 * 16;
        // bloco, veios por chunk, tamanho, altura menor e maior
        for (b, veios, tam, de, ate) in [(e(TERRA, 0), 7, 24, 1, 160), (e(CASCALHO, 0), 6, 24, 1, 160), (e(PEDRA, 1), 6, 26, 1, 90), (e(PEDRA, 3), 6, 26, 1, 90), (e(PEDRA, 5), 6, 26, 1, 90), (e(MIN_CARVAO, 0), 20, 14, 1, 128), (e(MIN_CARVAO, 0), if topo > 128 { 14 } else { 0 }, 14, 110, 200), (e(MIN_FERRO, 0), 20, 8, 1, 64), (e(MIN_FERRO, 0), if topo > 112 { 18 } else { 0 }, 8, 80, 200), (e(MIN_OURO, 0), 2, 8, 1, 32), (e(MIN_REDSTONE, 0), 8, 7, 1, 16), (e(MIN_DIAMANTE, 0), 1, 7, 1, 16), (e(MIN_LAPIS, 0), 1, 6, 1, 30)] {
            for _ in 0..veios {
                let mut p = [r.next_int() & 15, (r.next_int() as u32 % (ate - de)) as i32 + de as i32, r.next_int() & 15];
                for _ in 0..tam { if p.iter().zip([16, 250, 16]).all(|(v, m)| (0..m).contains(v)) && c.bloco(p[0], p[1], p[2]) == e(PEDRA, 0) { c.poe(p[0], p[1], p[2], b); } let k = r.next_int(); p[(k as u32 >> 8) as usize % 3] += if k & 1 == 0 { 1 } else { -1 }; }
            }
        }
        if alto { for _ in 0..12 { let p = [r.next_int() & 15, 4 + (r.next_int() as u32 >> 4) as i32 % 160, r.next_int() & 15]; if c.bloco(p[0], p[1], p[2]) == e(PEDRA, 0) { c.poe(p[0], p[1], p[2], e(MIN_ESMERALDA, 0)); } } }
    }
    /// Menor altura num raio de 4 blocos, para a caverna não furar o fundo do mar nem a margem.
    fn teto(&self, cx: i32, cz: i32) -> [i32; 25] {
        let alt = |x: i32, z: i32| { let q = self.esboco(cx + (x >> 4), cz + (z >> 4)); q.cols[((z & 15) * 16 + (x & 15)) as usize].alt }; let mut g = [0; 49]; for (i, v) in g.iter_mut().enumerate() { *v = alt((i as i32 % 7 - 1) * 4, (i as i32 / 7 - 1) * 4); }
        core::array::from_fn(|i| { let (x, z) = (i % 5 + 1, i / 5 + 1); let mut m = 255; for j in z - 1..=z + 1 { for i in x - 1..=x + 1 { m = m.min(g[j * 7 + i]); } } m })
    }
    fn cavernas(&self, c: &mut Chunk) {
        // medidas a cada 4 blocos (8 na altura para os salões) e ligadas em linha reta; túnel é onde dois ruídos passam perto de zero, salão é onde o terceiro é forte
        let baixo = self.teto(c.x, c.z); let alto = self.esboco(c.x, c.z); let ny = (alto.cols.iter().map(|c| c.alt).max().unwrap_or(0) / 4 + 2) as usize; let mut g: Vec<[f32; 3]> = Vec::with_capacity(25 * ny);
        for z in 0..5 { for x in 0..5 { let p = [f64::from(c.x * 16 + x * 4), f64::from(c.z * 16 + z * 4)]; for y in 0..ny { let h = y as f64 * 4.0; let a = self.tunel[0].em3(p[0], h * 1.6, p[1]); let b = if a.abs() < 0.34 { self.tunel[1].em3(p[0], h * 1.6, p[1]) } else { 1.0 }; let q = if h > 72.0 { 0.0 } else if y & 1 == 0 { self.queijo.em3(p[0], h * 2.2, p[1]) } else { f32::NAN }; g.push([a, b, q]); } let n = g.len() - ny; for y in (1..ny).step_by(2) { if g[n + y][2].is_nan() { g[n + y][2] = (g[n + y - 1][2] + g.get(n + y + 1).map_or(0.0, |v| v[2])) / 2.0; } } } }
        for cz in 0..4usize { for cx in 0..4usize { for cy in 1..ny - 1 {
            // casa de 4x4x4: pula quando nenhum canto chega perto
            let q: [[f32; 3]; 8] = core::array::from_fn(|i| g[((cz + (i >> 1 & 1)) * 5 + cx + (i & 1)) * ny + cy + (i >> 2)]); let faixa = |n: usize| q.iter().fold((9.0f32, -9.0f32), |m, v| (m.0.min(v[n]), m.1.max(v[n]))); let (a, b, s) = (faixa(0), faixa(1), faixa(2)); let tun = a.0 < 0.1 && a.1 > -0.1 && b.0 < 0.1 && b.1 > -0.1; if !tun && s.1 < 0.48 { continue; }
            for i in 0..64usize {
                let (dx, dz, dy) = (i & 3, i >> 2 & 3, i >> 4); let (x, z, y) = ((cx * 4 + dx) as i32, (cz * 4 + dz) as i32, (cy * 4 + dy) as i32); let k = alto.cols[(z * 16 + x) as usize]; let m = baixo[(z as usize + 2) / 4 * 5 + (x as usize + 2) / 4];
                let teto = if m <= MAR + 1 { m - 7 } else if self.aberta(c.x * 16 + x, c.z * 16 + z, i, y, k.alt) { k.alt } else { m.min(k.alt) - 6 }; if y > teto || y < 5 { continue; }
                let (tx, ty, tz) = (dx as f32 / 4.0, dy as f32 / 4.0, dz as f32 / 4.0); let v = |n: usize| liga(liga(liga(q[0][n], q[1][n], tx), liga(q[2][n], q[3][n], tx), tz), liga(liga(q[4][n], q[5][n], tx), liga(q[6][n], q[7][n], tx), tz), ty);
                let fura = tun && { let (a, b) = (v(0), v(1)); a * a + b * b < 0.0062 } || s.1 >= 0.48 && v(2) > 0.48 + (y as f32 - 40.0).max(0.0) * 0.012; if !fura { continue; }
                if matches!(id(c.bloco(x, y, z)), MATRIZ | AGUA | GELO | 0) { continue; } c.poe(x, y, z, if y <= 10 { e(LAVA, 0) } else { 0 });
                if y == k.alt && id(c.bloco(x, y + 1, z)) == NEVE { c.poe(x, y + 1, z, 0); }
            }
        } } }
    }
    fn aberta(&self, x: i32, z: i32, _i: usize, y: i32, alt: i32) -> bool { y > alt - 7 && self.entrada(x, z) || y <= alt - 7 }
    /// Lugar seco perto da origem para começar.
    pub fn comeco(&self) -> [i32; 2] {
        for r in 0..400i32 { for (x, z) in [(r, 0), (-r, 0), (0, r), (0, -r), (r, r), (-r, -r), (r, -r), (-r, r)] { let p = [x * 24 + 8, z * 24 + 8]; let k = self.clima(p[0], p[1]); if k.c < -0.11 || k.pv() < -0.7 || k.e < -0.3 && r < 200 { continue; } let c = self.coluna(p[0], p[1]); if c.alt > MAR + 1 && c.alt < 110 && !mar(c.bioma) && !rio(c.bioma) && !self.entrada(p[0], p[1]) { return p; } } } [8, 8]
    }
}
/// Encosta forte: quatro blocos ou mais de diferença entre vizinhos.
fn inclinado(c: &[Coluna; 256], x: usize, z: usize) -> bool { let a = |x: usize, z: usize| c[z * 16 + x].alt; (a((x + 1).min(15), z) - a(x.max(1) - 1, z)).abs() >= 4 || (a(x, (z + 1).min(15)) - a(x, z.max(1) - 1)).abs() >= 4 }
#[cfg(test)]
mod testes {
    use super::*;
    fn resumo(c: &Chunk) -> u64 { let mut h = 0xcbf2_9ce4_8422_2325u64; for s in &c.s { for b in s.b { h = (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3); } } h }
    #[test]
    fn de_longe_e_igual_ao_de_perto() {
        // o ponto solto dá a altura do esboço, e a casca é o bloco de cima do chunk pronto
        let g = Gerador::novo(360); let (mut n, mut alt, mut topo, mut total) = (0, 0, 0, 0); for i in 0..60 { let (cx, cz) = (i * 37 - 900, i * 53 - 1400); let q = g.esboco(cx, cz); for z in (0..16).step_by(4) { for x in (0..16).step_by(4) { n += 1; alt += usize::from(g.ponto(cx * 16 + x, cz * 16 + z).alt != q.cols[(z * 16 + x) as usize].alt); } } if i % 6 == 0 { let c = g.chao(cx, cz); for (i, k) in q.cols.iter().enumerate() { let (x, z) = (i as i32 & 15, i as i32 >> 4); total += 1; topo += usize::from(g.casca(cx * 16 + x, cz * 16 + z, *k, inclinado(&q.cols, x as usize, z as usize)).0 == c.bloco(x, k.alt, z)); } } }
        assert!(alt == 0, "{alt} de {n} alturas diferentes"); assert!(topo * 100 >= total * 97, "{topo} de {total}");
    }
    #[test]
    fn mesma_semente_mesmo_mundo_em_pc_e_powerpc() {
        let g = Gerador::novo(360); let h: Vec<u64> = [(0, 0), (-3, 7), (40, -25)].iter().map(|(x, z)| resumo(&g.gera(*x, *z))).collect();
        assert_eq!(resumo(&Gerador::novo(360).gera(-3, 7)), h[1]); assert_ne!(resumo(&Gerador::novo(361).gera(-3, 7)), h[1]);
        assert_eq!(h, RESUMOS);
    }
    const RESUMOS: [u64; 3] = [14921731912374028474, 13449417216293254480, 17506027743975969377];
    #[test]
    fn mundo_variado_e_proporcional() {
        let g = Gerador::novo(360); let mut b = [0u32; 256]; let mut n = 0; let (mut alto, mut baixo) = (0, 255);
        for z in -40..40 { for x in -40..40 { let c = g.coluna(x * 160, z * 160); b[c.bioma as usize] += 1; n += 1; alto = alto.max(c.alt); baixo = baixo.min(c.alt); } }
        for (i, q) in b.iter().enumerate().filter(|b| *b.1 > 0) { std::println!("{} {:.1}%", bioma(i as u8).0, *q as f32 * 100.0 / n as f32); } std::println!("alturas {baixo} a {alto}");
        assert!(b.iter().filter(|b| **b > 0).count() >= 24, "{b:?}"); let agua: u32 = (0..=255u8).filter(|i| mar(*i)).map(|i| b[i as usize]).sum(); assert!((n / 8..n * 55 / 100).contains(&agua), "{agua}/{n}"); assert!(alto > 150 && alto < 230 && baixo < 45, "{baixo} {alto}");
    }
    #[test]
    fn arvore_na_divisa_sai_inteira_e_o_esboco_bate_com_o_chunk() {
        let g = Gerador::novo(360); let p = g.comeco(); let (ox, oz) = (p[0] >> 4, p[1] >> 4); let mut n = 0;
        for cz in -8..8 { for cx in -8..8 { g.arvores(ox + cx, oz + cz, &mut |x, z, k, t, _| if x & 15 == 15 && matches!(t, CARVALHO | BETULA | ABETO | DA_SELVA) { n += 1; let v = g.gera((x + 1) >> 4, z >> 4); assert!((1..40).any(|d| eh_folha(v.bloco(0, k.alt + d, z & 15))), "{x} {z} {t}"); }); } } assert!(n > 0);
        let c = g.gera(ox, oz); let q = g.esboco(ox, oz); for (i, k) in q.cols.iter().enumerate() { if k.alt >= MAR && !g.entrada(ox * 16 + (i as i32 & 15), oz * 16 + (i as i32 >> 4)) { assert!(c.bloco(i as i32 & 15, k.alt, i as i32 >> 4) != 0); } }
    }
    #[test]
    fn toda_folha_alcanca_um_tronco() {
        struct Solo(alloc::collections::BTreeMap<(i32, i32, i32), Estado>); impl Canteiro for Solo { fn le(&self, x: i32, y: i32, z: i32) -> Option<Estado> { Some(if y < 64 { e(GRAMA, 0) } else { self.0.get(&(x, y, z)).copied().unwrap_or(0) }) } fn poe(&mut self, x: i32, y: i32, z: i32, b: Estado) { self.0.insert((x, y, z), b); } }
        for t in 0..14u8 { for s in 0..60 { let mut m = Solo(Default::default()); planta(&mut m, 0, 64, 0, t, &mut XoroshiroRandom::new(s)); let mut perto: Vec<_> = m.0.iter().filter(|b| eh_tronco(*b.1)).map(|b| *b.0).collect(); let mut vistos: alloc::collections::BTreeSet<_> = perto.iter().copied().collect();
            for _ in 0..6 { let mut prox = Vec::new(); for (x, y, z) in perto { for d in DIR { let q = (x + d[0], y + d[1], z + d[2]); if m.0.get(&q).is_some_and(|b| eh_folha(*b)) && vistos.insert(q) { prox.push(q); } } } perto = prox; }
            let solta: Vec<_> = m.0.iter().filter(|(p, b)| eh_folha(**b) && !vistos.contains(p)).map(|b| *b.0).collect(); assert!(solta.is_empty(), "árvore {t} semente {s}: {solta:?}"); assert!(m.0.keys().all(|p| p.0.abs() < 16 && p.2.abs() < 16)); } }
    }
}
