//! Vértice do mundo, cantos e sombra das faces, e os níveis menores da textura.
use crate::gui::cor;
use alloc::vec::Vec;
/// Vértice do formato `mundo` de shaders.xsh: posição em 1/256 de bloco, uv em 1/4096 da textura, luz do bloco e do céu de 0 a 255.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VertMundo { pub yx: u32, pub luz_z: u32, pub vu: u32, pub c: u32 }
impl VertMundo {
    pub fn novo(p: [i32; 3], uv: [i32; 2], luz: [u8; 2], c: u32) -> Self {
        let b = |a: i32, b: i32| (a as u32 & 0xFFFF) | (b as u32) << 16;
        Self { yx: b(p[0], p[1]), luz_z: (p[2] as u32 & 0xFFFF) | u32::from(luz[0]) << 16 | u32::from(luz[1]) << 24, vu: b(uv[0], uv[1]), c: cor(c) }
    }
}
/// Os três bits altos de `u` dizem para onde a face olha, para os shaders: 0 a 5 na ordem de `CANTOS`, 6 parada sem lado (planta, tocha), 7 planta que balança.
pub const PARADA: u32 = 6; pub const BALANCA: u32 = 7;
impl VertMundo { pub fn vira(&mut self, f: u32) { self.vu = self.vu & !0xE000 | f << 13; } fn lado(&self) -> u32 { self.vu >> 13 & 7 } fn p(&self) -> [i32; 3] { [self.yx as i16 as i32, (self.yx >> 16) as i16 as i32, self.luz_z as i16 as i32] } }
/// Marca a face de cada quadrado pela posição dos cantos. Os que já têm marca de planta ficam como estão.
pub fn marca_faces(v: &mut [VertMundo]) {
    for q in v.chunks_exact_mut(4) {
        if q[0].lado() >= PARADA { continue; } let p: [[i32; 3]; 4] = core::array::from_fn(|i| q[i].p()); let igual = |i: usize| p.iter().all(|c| (c[i] - p[0][i]).abs() <= 1);
        let f = if let Some(e) = [1usize, 2, 0].into_iter().find(|i| igual(*i)) { let (i, j) = ((e + 1) % 3, (e + 2) % 3); let (a, b) = ([p[1][i] - p[0][i], p[1][j] - p[0][j]], [p[2][i] - p[0][i], p[2][j] - p[0][j]]); (match e { 1 => 0, 2 => 2, _ => 4 }) + u32::from(a[0] * b[1] - a[1] * b[0] > 0) } else { PARADA };
        for w in q { w.vira(f); }
    }
}
/// Cantos de cada face de um cubo vista de fora: alto-esquerda, baixo-esquerda, baixo-direita, alto-direita. Ordem: -y +y -z +z -x +x.
pub const CANTOS: [[[i32; 3]; 4]; 6] = [
    [[0, 0, 1], [0, 0, 0], [1, 0, 0], [1, 0, 1]], [[0, 1, 0], [0, 1, 1], [1, 1, 1], [1, 1, 0]],
    [[1, 1, 0], [1, 0, 0], [0, 0, 0], [0, 1, 0]], [[0, 1, 1], [0, 0, 1], [1, 0, 1], [1, 1, 1]],
    [[0, 1, 0], [0, 0, 0], [0, 0, 1], [0, 1, 1]], [[1, 1, 1], [1, 0, 1], [1, 0, 0], [1, 1, 0]],
];
pub const UV: [[i32; 2]; 4] = [[0, 0], [0, 1], [1, 1], [1, 0]];
/// Sombra por face do Minecraft: baixo, cima, norte, sul, oeste, leste.
pub const SOMBRA: [f32; 6] = [0.5, 1.0, 0.8, 0.8, 0.6, 0.6];
/// Junta os níveis menores: média de 4 pontos, com a cor pesada pelo alfa para as bordas transparentes não escurecerem.
pub fn niveis(mut t: Vec<u32>, lado: usize, n: u32) -> (Vec<u32>, u32) {
    let (mut ini, mut l, mut alto) = (0, lado, t.len() / lado);
    for _ in 1..n {
        let m = l / 2;
        for y in 0..alto / 2 { for x in 0..m {
            let p = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| t[ini + (y * 2 + j) * l + x * 2 + i]);
            let a: u32 = p.iter().map(|c| c >> 24).sum();
            let k = |s: u32| if a == 0 { p.iter().map(|c| c >> s & 255).sum::<u32>() / 4 } else { p.iter().map(|c| (c >> s & 255) * (c >> 24)).sum::<u32>() / a } << s;
            t.push((a + 2) / 4 << 24 | k(16) | k(8) | k(0));
        } }
        ini += l * alto; l = m; alto /= 2;
    }
    (t, n)
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn faces_viradas_para_fora() {
        for (f, c) in CANTOS.iter().enumerate() {
            let d = |a: usize, b: usize| core::array::from_fn::<i32, 3, _>(|i| c[a][i] - c[b][i]);
            let (a, b) = (d(1, 0), d(2, 0));
            let n = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
            let mut e = [0; 3]; e[[1, 1, 2, 2, 0, 0][f]] = if f % 2 == 0 { -1 } else { 1 };
            assert_eq!(n, e, "face {f}");
        }
    }
    #[test]
    fn marca_a_face_de_cada_lado() {
        for (f, c) in CANTOS.iter().enumerate() { let mut v = c.map(|c| VertMundo::novo(c.map(|v| v * 256), [4096, 0], [0; 2], !0)); marca_faces(&mut v); assert!(v.iter().all(|w| w.vu >> 13 & 7 == f as u32 && w.vu & 0x1FFF == 4096), "{f}"); }
        let mut v = [[0, 256, 0], [0, 0, 0], [256, 0, 256], [256, 256, 256]].map(|p| VertMundo::novo(p, [0, 0], [0; 2], !0)); marca_faces(&mut v); assert_eq!(v[0].vu >> 13 & 7, PARADA); for w in &mut v { w.vira(BALANCA); } marca_faces(&mut v); assert_eq!(v[3].vu >> 13 & 7, BALANCA);
    }
    #[test]
    fn vertice_do_mundo() {
        let v = VertMundo::novo([-1, 256, 4096], [8, 4096], [17, 255], 0xFF11_2233);
        assert_eq!(v, VertMundo { yx: 0x0100_FFFF, luz_z: 0xFF11_1000, vu: 0x1000_0008, c: 0xFF33_2211 });
        assert_eq!(size_of::<VertMundo>(), 16);
    }
    #[test]
    fn niveis_nao_escurecem_a_borda() {
        let (t, _) = niveis(vec![0xFF80_4020, 0, 0, 0xFF80_4020], 2, 2);
        assert_eq!(t[4], 0x8080_4020);
    }
}
