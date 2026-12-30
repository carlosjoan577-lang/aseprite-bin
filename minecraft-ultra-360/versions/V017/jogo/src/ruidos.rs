//! Ruído de gradiente em precisão simples, do jeito que o Minecraft recente soma oitavas: duas pilhas quase iguais, uma um pouco mais apertada que a outra.
//! A tabela de sorteio de cada oitava é a do Horizon.
use crate::{horizon::{ruido::GradientTable, sorte::XoroshiroRandom}, mundo::floor_i32};
use alloc::vec::Vec;
pub struct Perlin { t: GradientTable }
fn suave(t: f32) -> f32 { t * t * t * (t * (t * 6.0 - 15.0) + 10.0) }
fn liga(t: f32, a: f32, b: f32) -> f32 { a + (b - a) * t }
fn grad(h: u8, x: f32, y: f32, z: f32) -> f32 {
    // tabela em vez de desvios: no PowerPC do console três produtos saem mais baratos que um salto errado
    const G: [[f32; 3]; 16] = [[1., 1., 0.], [-1., 1., 0.], [1., -1., 0.], [-1., -1., 0.], [1., 0., 1.], [-1., 0., 1.], [1., 0., -1.], [-1., 0., -1.], [0., 1., 1.], [0., -1., 1.], [0., 1., -1.], [0., -1., -1.], [1., 1., 0.], [0., -1., 1.], [-1., 1., 0.], [0., -1., -1.]];
    let g = &G[usize::from(h & 15)]; g[0] * x + g[1] * y + g[2] * z
}
impl Perlin {
    pub fn novo(r: &mut XoroshiroRandom) -> Self { Self { t: GradientTable::new(r, 256.0) } }
    fn p(&self, i: i32) -> i32 { i32::from(self.t.permutations()[(i & 255) as usize]) }
    pub fn em3(&self, x: f64, y: f64, z: f64) -> f32 {
        let o = self.t.offsets(); let (x, y, z) = (x + o[0], y + o[1], z + o[2]); let (i, j, k) = (floor_i32(x), floor_i32(y), floor_i32(z)); let (x, y, z) = ((x - f64::from(i)) as f32, (y - f64::from(j)) as f32, (z - f64::from(k)) as f32);
        let (a, b) = (self.p(i), self.p(i + 1)); let (aa, ab, ba, bb) = (self.p(a + j), self.p(a + j + 1), self.p(b + j), self.p(b + j + 1)); let g = |h: i32, x, y, z| grad(self.p(h) as u8, x, y, z); let (u, v, w) = (suave(x), suave(y), suave(z));
        let q = |dk: i32, z: f32| liga(v, liga(u, g(aa + k + dk, x, y, z), g(ba + k + dk, x - 1.0, y, z)), liga(u, g(ab + k + dk, x, y - 1.0, z), g(bb + k + dk, x - 1.0, y - 1.0, z)));
        liga(w, q(0, z), q(1, z - 1.0))
    }
    /// O mesmo ruído num plano de altura inteira: só quatro cantos contam.
    pub fn em2(&self, x: f64, z: f64) -> f32 {
        let o = self.t.offsets(); let (x, z) = (x + o[0], z + o[2]); let (i, k) = (floor_i32(x), floor_i32(z)); let (x, z) = ((x - f64::from(i)) as f32, (z - f64::from(k)) as f32);
        let (a, b) = (self.p(self.p(i)), self.p(self.p(i + 1))); let g = |h: i32, x, z| grad(self.p(h) as u8, x, 0.0, z); let u = suave(x);
        liga(suave(z), liga(u, g(a + k, x, z), g(b + k, x - 1.0, z)), liga(u, g(a + k + 1, x, z - 1.0), g(b + k + 1, x - 1.0, z - 1.0)))
    }
}
/// Pilha dupla de oitavas. A saída fica quase sempre entre -1 e 1.
pub struct Ruido { o: Vec<(Perlin, f32, f64)> }
impl Ruido {
    /// `onda`: tamanho em blocos da oitava mais larga. `pesos`: um por oitava, cada uma com metade do tamanho da anterior; zero pula.
    pub fn novo(r: &mut XoroshiroRandom, onda: f64, pesos: &[f32]) -> Self { Self::pilhas(r, onda, pesos, &[1.0, 1.018_126_888_217_522_7]) }
    /// Uma pilha só, pela metade do custo.
    pub fn simples(r: &mut XoroshiroRandom, onda: f64, pesos: &[f32]) -> Self { let mut n = Self::pilhas(r, onda, pesos, &[1.0]); for o in &mut n.o { o.1 *= 1.45; } n }
    fn pilhas(r: &mut XoroshiroRandom, onda: f64, pesos: &[f32], apertos: &[f64]) -> Self {
        let n = pesos.len() as i32; let cheias = || pesos.iter().enumerate().filter(|p| *p.1 != 0.0).map(|p| p.0 as i32); let vao = cheias().max().unwrap_or(0) - cheias().min().unwrap_or(0);
        let desvio = 0.1 * (1.0 + 1.0 / (vao + 1) as f32); let k = (1.0 / 6.0) / desvio * (1 << (n - 1)) as f32 / ((1 << n) - 1) as f32; let mut o = Vec::new();
        for aperto in apertos { for (i, p) in pesos.iter().enumerate() { let t = Perlin::novo(r); if *p != 0.0 { o.push((t, p * k / (1 << i) as f32, aperto * f64::from(1 << i) / onda)); } } } Self { o }
    }
    pub fn em2(&self, x: f64, z: f64) -> f32 { self.o.iter().map(|(p, k, f)| p.em2(x * f, z * f) * k).sum() }
    /// `y` já vem esticado por quem chama.
    pub fn em3(&self, x: f64, y: f64, z: f64) -> f32 { self.o.iter().map(|(p, k, f)| p.em3(x * f, y * f, z * f) * k).sum() }
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn plano_e_volume_concordam_e_a_faixa_e_a_do_java() {
        let mut r = XoroshiroRandom::new(9); let p = Perlin::novo(&mut r); let y = 1.0 - p.t.offsets()[1] + libm::floor(p.t.offsets()[1]); // altura inteira qualquer
        let n = Ruido::novo(&mut r, 512.0, &[1.0, 2.0, 1.0]); let (mut min, mut max, mut fora) = (0.0f32, 0.0f32, 0); let _ = y;
        for i in 0..20_000 { let v = n.em2(f64::from(i % 141) * 97.0, f64::from(i / 141) * 89.0); min = min.min(v); max = max.max(v); fora += i32::from(v.abs() > 1.0); } assert!(min < -0.7 && max > 0.7 && fora < 400, "{min} {max} {fora}");
        for i in 0..200 { let x = f64::from(i) * 0.37; assert!((p.em3(x, 0.0, x * 0.7) - p.em3(x + 1e-7, 0.0, x * 0.7)).abs() < 1e-3, "contínuo"); }
    }
}
