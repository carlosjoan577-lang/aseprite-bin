//! Quem está atrás de um morro não precisa ser desenhado. Em volta da câmera, por direção, guarda até que inclinação o terreno cheio já tapa a vista.
//! Tudo é relativo ao olho. As direções usam o "ângulo de losango", que cresce junto com o ângulo de verdade e custa uma divisão.
const N: usize = 256; const FATIA: f32 = N as f32 / 4.0;
pub struct Morro([f32; N]);
/// De 0 a 4 dando a volta.
fn losango(x: f32, z: f32) -> f32 { let t = z / (x.abs() + z.abs()).max(1e-6); if x < 0.0 { 2.0 - t } else if t < 0.0 { 4.0 + t } else { t } }
/// Um retângulo no chão: começo e fim em `x` e `z`.
#[derive(Clone, Copy, Debug)]
pub struct Area { pub x: [f32; 2], pub z: [f32; 2] }
impl Area {
    pub fn nova(x: f32, z: f32, lado: f32) -> Self { Self { x: [x, x + lado], z: [z, z + lado] } }
    fn em_cima(&self) -> bool { self.x[0] <= 1.0 && self.x[1] >= -1.0 && self.z[0] <= 1.0 && self.z[1] >= -1.0 }
    /// Distância até o ponto mais perto e até o mais longe.
    pub fn dist(&self) -> [f32; 2] { let f = |a: [f32; 2]| (a[0].max(-a[1]).max(0.0), (-a[0]).max(a[1])); let (x, z) = (f(self.x), f(self.z)); [libm::sqrtf(x.0 * x.0 + z.0 * z.0), libm::sqrtf(x.1 * x.1 + z.1 * z.1)] }
    /// Direções que a área ocupa, em fatias com fração; o fim pode passar de `N`.
    fn volta(&self) -> [f32; 2] {
        let meio = losango(self.x[0] + self.x[1], self.z[0] + self.z[1]); let (mut a, mut b) = (0.0f32, 0.0f32);
        for x in self.x { for z in self.z { let mut d = losango(x, z) - meio; if d > 2.0 { d -= 4.0; } else if d < -2.0 { d += 4.0; } a = a.min(d); b = b.max(d); } }
        let i = (meio + a) * FATIA; let i = if i < 0.0 { i + N as f32 } else { i }; [i, i + (b - a) * FATIA]
    }
}
impl Default for Morro { fn default() -> Self { Self::novo() } }
impl Morro {
    pub fn novo() -> Self { Self([-1e9; N]) }
    /// Terreno sem vãos até a altura `h` acima do olho, em toda a área.
    pub fn poe(&mut self, a: &Area, h: f32) { if h <= 0.0 || a.em_cima() { return; } let k = h / a.dist()[1]; let v = a.volta(); let (i, f) = (libm::ceilf(v[0]) as usize, v[1] as usize); for n in i..f { let t = &mut self.0[n % N]; *t = t.max(k); } }
    /// O que está nesta área, até a altura `topo`, fica inteiro atrás do que já foi posto.
    pub fn tapa(&self, a: &Area, topo: f32) -> bool { if a.em_cima() { return false; } let d = a.dist(); let k = topo / if topo > 0.0 { d[0] } else { d[1] }.max(1e-3); let v = a.volta(); (v[0] as usize..=v[1] as usize).all(|n| self.0[n % N] > k) }
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn so_some_o_que_o_morro_tapa() {
        let mut m = Morro::novo(); for z in -8..8 { m.poe(&Area::nova(64.0, z as f32 * 16.0, 16.0), 40.0); }
        assert!(m.tapa(&Area::nova(200.0, 0.0, 16.0), 60.0) && m.tapa(&Area::nova(200.0, 0.0, 16.0), -20.0)); assert!(!m.tapa(&Area::nova(200.0, 0.0, 16.0), 130.0)); assert!(!m.tapa(&Area::nova(-200.0, 0.0, 16.0), 1.0) && !m.tapa(&Area::nova(0.0, 200.0, 16.0), 1.0)); assert!(!m.tapa(&Area::nova(-8.0, -8.0, 16.0), -5.0));
    }
    /// Contra raios de verdade: nada que um raio alcança pode ser dado como tapado.
    #[test]
    fn nunca_esconde_o_que_se_ve() {
        let mut s = 77u32; let mut ale = |a: f32, b: f32| { s ^= s << 13; s ^= s >> 17; s ^= s << 5; a + (b - a) * (s >> 8) as f32 / 16_777_216.0 }; let mut some = 0;
        for _ in 0..3000 {
            let mut m = Morro::novo(); let v: Vec<(Area, f32)> = (0..12).map(|_| { let l = ale(8.0, 64.0); (Area::nova(ale(-160.0, 160.0), ale(-160.0, 160.0), l), ale(1.0, 60.0)) }).collect(); for (a, h) in &v { m.poe(a, *h); }
            let l = ale(4.0, 32.0); let g = ale(0.0, 6.28); let alvo = Area::nova(g.cos() * 400.0, g.sin() * 400.0, l); let topo = ale(-20.0, 90.0); if !m.tapa(&alvo, topo) { continue; } some += 1;
            for _ in 0..30 { let (x, z, y) = (ale(alvo.x[0], alvo.x[1]), ale(alvo.z[0], alvo.z[1]), ale(-0.05, 1.0) * topo.max(1.0)); if y > topo || y < 0.0 { continue; }
                let bate = v.iter().any(|(a, h)| { let mut t = [0.0f32, 1.0]; for (o, e) in [(x, a.x), (z, a.z)] { let (p, q) = (e[0] / o, e[1] / o); t[0] = t[0].max(p.min(q)); t[1] = t[1].min(p.max(q)); } t[0] <= t[1] && y * t[0] <= *h }); assert!(bate, "{alvo:?} {topo}"); }
        }
        assert!(some > 100, "{some}");
    }
}
