//! Brilho que corre por cima dos itens encantados, com a conta do Java: a textura gira 10 graus, encolhe 8 vezes, anda com o relógio e se soma ao quadrado sobre o desenho.
use crate::{gui::{Vert, cor}, itens::Pilha, mat4::{Mat4, aplica}, modelo, tex};
use alloc::{boxed::Box, vec::Vec};
use core::sync::atomic::{AtomicPtr, AtomicU32, Ordering};
/// Itens que brilham sempre; os encantados também brilham.
const ITENS: [(u16, u16); 3] = [(399, 0), (322, 1), (384, 0)];
struct Brilho { t: Vec<[f32; 3]>, /// Contorno de cada célula do atlas
    m: Vec<[u16; 16]> }
static B: AtomicPtr<Brilho> = AtomicPtr::new(core::ptr::null_mut()); static AGORA: AtomicU32 = AtomicU32::new(0);
/// Força do brilho nas opções do Java, e a velocidade.
const FORCA: f32 = 0.75; const VELOZ: f32 = 0.5;
/// Copia do atlas a textura do brilho e o contorno dos desenhos que brilham. Só na partida.
pub fn guarda(atlas: &[u32]) {
    let ponto = |t: u16, x: usize, y: usize| atlas[(usize::from(t) / 32 * 16 + y) * 512 + usize::from(t) % 32 * 16 + x];
    let t = (0..128 * 128).map(|i| { let (x, y) = (i % 128, i / 128); let c = ponto(tex::BRILHO_0 + (y / 16 * 8 + x / 16) as u16, x % 16, y % 16); [16, 8, 0].map(|s| (c >> s & 255) as f32 / 255.0) }).collect();
    let m = (0..(tex::ALTO * 2) as u16).map(|i| core::array::from_fn(|y| (0..16).filter(|x| ponto(i, *x, y) >> 24 > 25).fold(0, |m, x| m | 1 << x))).collect();
    let _ = B.compare_exchange(core::ptr::null_mut(), Box::into_raw(Box::new(Brilho { t, m })), Ordering::AcqRel, Ordering::Acquire);
}
/// Hora do quadro, em milissegundos.
pub fn agora(ms: u32) { AGORA.store(ms, Ordering::Relaxed); }
pub fn hora() -> u32 { AGORA.load(Ordering::Relaxed) }
pub fn tem(i: Pilha) -> bool { i.x != 0 && i.encantado() || i.id == crate::extras::LIVRO || ITENS.iter().any(|q| q.0 == i.id && q.1 == i.dano) }
fn cor_em(b: &Brilho, x: f32, y: f32, f: f32, g: f32) -> u32 {
    // 16 pontos do item são 1/32 da folha de itens de 512; vezes 8, um quarto da textura do brilho
    let (u, v) = (x / 64.0, y / 64.0); let (c, s) = (0.984_807_7, 0.173_648_18); let e = |k: f32| (k - libm::floorf(k)) * 128.0; let (u, v) = (e(u * c - v * s - f), e(u * s + v * c + g));
    let p = |i: i32, j: i32| b.t[((j & 127) * 128 + (i & 127)) as usize]; let (u, v) = (u - 0.5, v - 0.5); let (i, j) = (libm::floorf(u), libm::floorf(v)); let (a, d) = (u - i, v - j); let (i, j) = (i as i32, j as i32); let q = [p(i, j), p(i + 1, j), p(i, j + 1), p(i + 1, j + 1)];
    let k: [u32; 3] = core::array::from_fn(|n| { let m = ((q[0][n] * (1.0 - a) + q[1][n] * a) * (1.0 - d) + (q[2][n] * (1.0 - a) + q[3][n] * a) * d) * FORCA; (m * m * 255.0) as u32 }); 0xFF00_0000 | k[0] << 16 | k[1] << 8 | k[2]
}
/// Um quadrado por ponto do desenho: cantos em pontos (0 a 16, y para baixo) e cor. Nada se o item não brilha.
pub fn pontos(i: Pilha, cel: u16, mut f: impl FnMut([[f32; 2]; 4], [u32; 4])) {
    if !tem(i) { return; } let n = usize::from(cel); let Some(b) = (unsafe { B.load(Ordering::Acquire).as_ref() }) else { return };
    let t = (f64::from(AGORA.load(Ordering::Relaxed)) * f64::from(VELOZ) * 8.0) as u64; let (p, g) = ((t % 110_000) as f32 / 110_000.0, (t % 30_000) as f32 / 30_000.0);
    for y in 0..16 { for x in 0..16 { if b.m.get(n).is_none_or(|m| m[y] >> x & 1 == 0) { continue; } if b.m[n][y] >> x & 1 == 0 { continue; } let (x, y) = (x as f32, y as f32); let c = [[x, y], [x, y + 1.0], [x + 1.0, y + 1.0], [x + 1.0, y]]; f(c, c.map(|c| cor_em(b, c[0], c[1], p, g))); } }
}
fn vert(p: [f32; 3], c: u32) -> Vert { Vert { p, uv: modelo::canto(tex::BRANCO, [8.0, 8.0]), c: cor(c) } }
/// Na tela, com o canto do item em `x`, `y` e `k` pontos da tela por ponto do desenho.
pub fn na_tela(i: Pilha, cel: u16, x: f32, y: f32, k: f32, v: &mut Vec<Vert>) { pontos(i, cel, |p, c| for n in 0..4 { v.push(vert([x + p[n][0] * k, y + p[n][1] * k, 0.0], c[n])); }); }
/// No mundo: frente e verso do item em pé de `modelo::Mascara::item`, um fio mais perto da câmera.
pub fn no_mundo(i: Pilha, cel: u16, m: &Mat4, v: &mut Vec<Vert>) {
    pontos(i, cel, |p, c| for (z, ordem) in [(8.5 / 16.0, [0, 1, 2, 3]), (7.5 / 16.0, [3, 2, 1, 0])] { for n in ordem { let q = aplica(m, [p[n][0] / 16.0, 1.0 - p[n][1] / 16.0, z]); v.push(vert([q[0] * 0.998, q[1] * 0.998, q[2] * 0.998], c[n])); } });
}
#[cfg(test)]
mod testes {
    use super::*; use crate::itens::p;
    #[test]
    fn brilha_so_onde_ha_desenho_e_anda() {
        let mut a = alloc::vec![0u32; 512 * tex::ALTO]; let mut poe = |t: u16, x: usize, y: usize, c| a[(usize::from(t) / 32 * 16 + y) * 512 + usize::from(t) % 32 * 16 + x] = c;
        for t in 0..64 { for k in 0..256 { poe(tex::BRILHO_0 + t, k % 16, k / 16, 0xFF00_0000 | (k as u32) << 16 | 0x80); } } poe(tex::ESTRELA_NETHER, 3, 4, !0); poe(tex::ESTRELA_NETHER, 4, 4, !0); guarda(&a);
        assert!(tem(p(399, 0, 1)) && tem(p(322, 1, 1)) && !tem(p(322, 0, 1)) && !tem(p(1, 0, 1))); let mut v = Vec::new(); na_tela(p(399, 0, 1), tex::ESTRELA_NETHER, 10.0, 20.0, 3.0, &mut v); assert_eq!(v.len(), 8); assert_eq!(v[0].p, [19.0, 32.0, 0.0]);
        agora(1000); let mut w = Vec::new(); na_tela(p(399, 0, 1), tex::ESTRELA_NETHER, 10.0, 20.0, 3.0, &mut w); assert!(v.iter().zip(&w).any(|(a, b)| a.c != b.c)); let mut x = Vec::new(); no_mundo(p(399, 0, 1), tex::ESTRELA_NETHER, &crate::mat4::move_por([0.0; 3]), &mut x); assert_eq!(x.len(), 16); assert!(modelo::frente(&x[..4]), "a face da frente");
        let mut n = Vec::new(); no_mundo(p(280, 0, 1), tex::ESTRELA_NETHER, &crate::mat4::move_por([0.0; 3]), &mut n); assert!(n.is_empty());
    }
}
