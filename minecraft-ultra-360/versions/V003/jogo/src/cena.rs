//! Cena de teste do renderizador: chão, colunas e água no formato do mundo, cubos girando no formato geral.
use crate::{gui::{Vert, cor}, mat4::{Mat4, aplica, gira, move_por, vezes}};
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
/// Cantos de cada face de um cubo vista de fora: alto-esquerda, baixo-esquerda, baixo-direita, alto-direita. Ordem: -y +y -z +z -x +x.
pub const CANTOS: [[[i32; 3]; 4]; 6] = [
    [[0, 0, 1], [0, 0, 0], [1, 0, 0], [1, 0, 1]], [[0, 1, 0], [0, 1, 1], [1, 1, 1], [1, 1, 0]],
    [[1, 1, 0], [1, 0, 0], [0, 0, 0], [0, 1, 0]], [[0, 1, 1], [0, 0, 1], [1, 0, 1], [1, 1, 1]],
    [[0, 1, 0], [0, 0, 0], [0, 0, 1], [0, 1, 1]], [[1, 1, 1], [1, 0, 1], [1, 0, 0], [1, 1, 0]],
];
pub const UV: [[i32; 2]; 4] = [[0, 0], [0, 1], [1, 1], [1, 0]];
/// Sombra por face do Minecraft: baixo, cima, norte, sul, oeste, leste.
pub const SOMBRA: [f32; 6] = [0.5, 1.0, 0.8, 0.8, 0.6, 0.6];
pub const LADO: usize = 512;
const CORES: [u32; 5] = [0x5E9D42, 0x8A6A4B, 0x8C8C8C, 0xC8B27A, 0x3F76E4];
fn cinza(k: f32) -> u32 { let v = (k * 255.0) as u32; 0xFF00_0000 | v << 16 | v << 8 | v }

/// Texturas de 16x16 com ruído, só para o teste, com os níveis menores já em média.
pub fn textura() -> (Vec<u32>, u32) {
    let mut t = alloc::vec![0u32; LADO * LADO];
    for (n, c) in CORES.into_iter().enumerate() { for y in 0..16 { for x in 0..16 {
        let h = ((x * 7919 + y * 104_729 + n * 31) as u32).wrapping_mul(2_654_435_761) >> 28;
        let k = |s: u32| ((c >> s & 255) * (216 + h * 4) / 256).min(255) << s;
        t[y * LADO + n * 16 + x] = (if n == 4 { 0xB000_0000 } else { 0xFF00_0000 }) | k(16) | k(8) | k(0);
    } } }
    niveis(t, LADO, 5)
}
/// Junta os níveis menores: média de 4 pontos, com a cor pesada pelo alfa para as bordas transparentes não escurecerem.
pub fn niveis(mut t: Vec<u32>, lado: usize, n: u32) -> (Vec<u32>, u32) {
    let (mut ini, mut l) = (0, lado);
    for _ in 1..n {
        let m = l / 2;
        for y in 0..m { for x in 0..m {
            let p = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| t[ini + (y * 2 + j) * l + x * 2 + i]);
            let a: u32 = p.iter().map(|c| c >> 24).sum();
            let k = |s: u32| if a == 0 { p.iter().map(|c| c >> s & 255).sum::<u32>() / 4 } else { p.iter().map(|c| (c >> s & 255) * (c >> 24)).sum::<u32>() / a } << s;
            t.push((a + 2) / 4 << 24 | k(16) | k(8) | k(0));
        } }
        ini += l * l; l = m;
    }
    (t, n)
}
pub struct Cena { pub chao: Vec<VertMundo>, pub agua: Vec<VertMundo> }
fn altura(x: i32, z: i32) -> i32 { let d = (x - 16).abs().max((z - 16).abs()); if d == 8 && (x + z) % 4 == 0 { 5 } else if d > 12 { 2 } else if (3..6).contains(&d) { 0 } else { 1 } }
pub fn monta() -> Cena {
    let mut c = Cena { chao: Vec::new(), agua: Vec::new() };
    for z in 0..32 { for x in 0..32 {
        let h = altura(x, z);
        for y in 0..=h { for (f, cantos) in CANTOS.iter().enumerate() {
            let viz = match f { 0 => continue, 1 => y < h, 2 => altura(x, z - 1) >= y, 3 => altura(x, z + 1) >= y, 4 => altura(x - 1, z) >= y, _ => altura(x + 1, z) >= y };
            if viz { continue; }
            let n = if h == 5 { 2 } else if h == 0 { 3 } else if y == h { 0 } else { 1 };
            // luz da tocha imaginária no centro, para ver a mistura com a luz do céu
            let b = (255 - ((x - 16).abs() + (z - 16).abs()) * 17).max(0) as u8;
            for (p, uv) in cantos.iter().zip(UV) { c.chao.push(VertMundo::novo([(x + p[0]) * 256, (y + p[1]) * 256, (z + p[2]) * 256], [(n * 16 + uv[0] * 16) * 8, uv[1] * 128], [b, 255], cinza(SOMBRA[f]))); }
        } }
        if h == 0 { for (p, uv) in CANTOS[1].iter().zip(UV) { c.agua.push(VertMundo::novo([(x + p[0]) * 256, 256 + 224, (z + p[2]) * 256], [(64 + uv[0] * 16) * 8, uv[1] * 128], [0, 255], !0)); } }
    } }
    c
}
/// Cubos girando, no formato geral, já relativos ao olho.
pub fn cubos(t: f32, olho: [f64; 3], v: &mut Vec<Vert>) {
    for n in 0..5 {
        let a = t + n as f32 * 1.2566;
        let p = [16.5 + 3.0 * libm::cosf(a), 4.0 + libm::sinf(t * 2.0 + n as f32), 16.5 + 3.0 * libm::sinf(a)];
        let m: Mat4 = vezes(&move_por(core::array::from_fn(|i| (f64::from(p[i]) - olho[i]) as f32)), &vezes(&gira(1, t), &gira(0, t * 0.7)));
        for (f, cantos) in CANTOS.iter().enumerate() { for (p, uv) in cantos.iter().zip(UV) {
            let q = aplica(&m, p.map(|v| v as f32 - 0.5));
            let k = 1.0 / LADO as f32;
            v.push(Vert { p: [q[0], q[1], q[2]], uv: [(n * 16 + uv[0] * 16) as f32 * k, (uv[1] * 16) as f32 * k], c: cinza(SOMBRA[f]) });
        } }
    }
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
