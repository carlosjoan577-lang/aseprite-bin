//! Botes, jangadas e o escudo: caixas com a textura dobrada do Java, numa folha só deles.
use crate::{bote::Bote, cena::CANTOS, gui::{Vert, cor}, mat4::{Mat4, aplica, escala, gira, move_por, vezes}, modelo::escurece};
use alloc::vec::Vec;
/// Folha de 512x256 com casas de 128x64: dez cascos, o baú do bote e o escudo.
pub const T_COISAS: i32 = 13; const BAU: u8 = 10; const ESCUDO: u8 = 11;
/// Luz de uma face pela direção dela, com as duas lâmpadas que o Java usa nas entidades.
fn claro(n: [f32; 3]) -> f32 { let l = libm::sqrtf(n.iter().map(|v| v * v).sum::<f32>()).max(1e-6); let p = |a: [f32; 3]| (n.iter().zip(a).map(|(n, a)| n * a).sum::<f32>() / l / 1.236_93).max(0.0); (0.4 + 0.6 * (p([0.2, 1.0, -0.7]) + p([-0.2, 1.0, 0.7]))).min(1.0) }
/// Uma caixa em 1/16 de bloco, com y para baixo, como nos modelos do Java. `plana` ilumina tudo igual.
fn cx(casa: u8, uv: [f32; 2], de: [f32; 3], tam: [f32; 3], m: &Mat4, luz: f32, v: &mut Vec<Vert>) {
    let [dx, dy, dz] = tam; let base = [f32::from(casa % 4) * 128.0 + uv[0], f32::from(casa / 4) * 64.0 + uv[1]];
    for (f, c) in CANTOS.iter().enumerate() {
        let (u, w, l, a) = match f { 0 => (dz, 0.0, dx, dz), 1 => (dz + dx, 0.0, dx, dz), 2 => (dz, dz, dx, dy), 3 => (dz + dx + dz, dz, dx, dy), 4 => (0.0, dz, dz, dy), _ => (dz + dx, dz, dz, dy) };
        let d = crate::blocos::DIR[f].map(|v| v as f32); let n = core::array::from_fn(|i| m[i][0] * d[0] + m[i][1] * d[1] + m[i][2] * d[2]); let s = claro(n) * luz;
        for q in c { let [x, y, z] = q.map(|v| v as f32); let s1 = match f { 3 => 1.0 - x, 4 => 1.0 - z, 5 => z, _ => x }; let t = if f < 2 { 1.0 - z } else { y }; let r = aplica(m, core::array::from_fn(|i| de[i] + q[i] as f32 * tam[i])); let e = 0.02;
            v.push(Vert { p: [r[0], r[1], r[2]], uv: [(base[0] + u + (s1 * l).clamp(e, l - e)) / 512.0, (base[1] + w + (t * a).clamp(e, a - e)) / 256.0], c: cor(escurece(!0, s)) }); }
    }
}
fn peca(m: &Mat4, pivo: [f32; 3], rot: [f32; 3]) -> Mat4 { vezes(m, &vezes(&move_por(pivo), &vezes(&gira(2, rot[2]), &vezes(&gira(1, rot[1]), &gira(0, rot[0]))))) }
/// Do espaço do modelo para o mundo, com o balanço da pancada e das bolhas.
fn lugar(b: &Bote, p: [f32; 3], parcial: f32) -> Mat4 {
    let yaw = b.yaw_antes + (b.yaw - b.yaw_antes) * parcial; let mut m = vezes(&move_por([p[0], p[1] + 0.375, p[2]]), &gira(1, (180.0 - yaw).to_radians())); let h = f32::from(b.golpe) - parcial; if h > 0.0 { m = vezes(&m, &gira(0, (libm::sinf(h) * h * (b.dano - parcial).max(0.0) / 10.0 * if b.lado { 1.0 } else { -1.0 }).to_radians())); }
    let a = b.balanco[0] + (b.balanco[1] - b.balanco[0]) * parcial; if a.abs() > 1e-3 { let q = core::f32::consts::FRAC_PI_4; m = vezes(&m, &vezes(&gira(1, -q), &vezes(&gira(0, a.to_radians()), &gira(1, q)))); }
    vezes(&m, &vezes(&escala([-1.0 / 16.0, -1.0 / 16.0, 1.0 / 16.0]), &gira(1, core::f32::consts::FRAC_PI_2)))
}
/// O bote inteiro. `p` é onde ele está em relação à câmera.
pub fn bote(b: &Bote, p: [f32; 3], parcial: f32, luz: f32, v: &mut Vec<Vert>) {
    use core::f32::consts::{FRAC_PI_2 as Q, FRAC_PI_3, FRAC_PI_4, PI}; let m = lugar(b, p, parcial); let c = b.madeira; let balsa = c == 9;
    if balsa { let f = peca(&m, [0.0, -2.1, 1.0], [Q, 0.0, 0.0]); cx(c, [0.0, 0.0], [-14.0, -11.0, -4.0], [28.0, 20.0, 4.0], &f, luz, v); cx(c, [0.0, 0.0], [-14.0, -9.0, -8.0], [28.0, 16.0, 4.0], &f, luz, v); }
    else {
        cx(c, [0.0, 0.0], [-14.0, -9.0, -3.0], [28.0, 16.0, 3.0], &peca(&m, [0.0, 3.0, 1.0], [Q, 0.0, 0.0]), luz, v); cx(c, [0.0, 19.0], [-13.0, -7.0, -1.0], [18.0, 6.0, 2.0], &peca(&m, [-15.0, 4.0, 4.0], [0.0, 3.0 * Q, 0.0]), luz, v); cx(c, [0.0, 27.0], [-8.0, -7.0, -1.0], [16.0, 6.0, 2.0], &peca(&m, [15.0, 4.0, 0.0], [0.0, Q, 0.0]), luz, v);
        cx(c, [0.0, 35.0], [-14.0, -7.0, -1.0], [28.0, 6.0, 2.0], &peca(&m, [0.0, 4.0, -9.0], [0.0, PI, 0.0]), luz, v); cx(c, [0.0, 43.0], [-14.0, -7.0, -1.0], [28.0, 6.0, 2.0], &peca(&m, [0.0, 4.0, 9.0], [0.0; 3]), luz, v);
    }
    for i in 0..2 {
        let t = if b.rema[i] { b.remos[i] - PI / 8.0 * (1.0 - parcial) } else { 0.0 }; let entre = |a: f32, b: f32, k: f32| a + (b - a) * ((k + 1.0) / 2.0).clamp(0.0, 1.0); let x = entre(-FRAC_PI_3, -0.261_799_4, libm::sinf(-t)); let y = entre(-FRAC_PI_4, FRAC_PI_4, libm::sinf(-t + 1.0)); let (z, y, uv, dx) = if i == 0 { (9.0, y, [[62.0, 0.0], [0.0, 24.0]], -1.001) } else { (-9.0, PI - y, [[62.0, 20.0], [40.0, 24.0]], 0.001) };
        let k = peca(&m, [3.0, if balsa { -4.0 } else { -5.0 }, z], [x, y, PI / 16.0]); let uv = uv[usize::from(balsa)]; cx(c, uv, [-1.0, 0.0, -5.0], [2.0, 2.0, 18.0], &k, luz, v); cx(c, uv, [dx, -3.0, 8.0], [1.0, 6.0, 7.0], &k, luz, v);
    }
    if b.bau != 0 { let y = if balsa { -5.1 } else { 0.0 }; for (uv, tam, q) in [([0.0, 17.0], [12.0, 8.0, 12.0], [-2.0, -5.0, -6.0]), ([0.0, 0.0], [12.0, 4.0, 12.0], [-2.0, -9.0, -6.0]), ([0.0, 0.0], [2.0, 4.0, 1.0], [-1.0, -6.0, -1.0])] { cx(BAU, uv, [0.0; 3], tam, &peca(&m, [q[0], q[1] + y, q[2]], [0.0, -Q, 0.0]), luz, v); } }
}
/// Tampa que não se vê: grava só a profundidade, para a água não aparecer dentro do casco.
pub fn tampa(b: &Bote, p: [f32; 3], parcial: f32, v: &mut Vec<Vert>) { if b.madeira != 9 && !matches!(b.onde, crate::bote::Onde::Fundo | crate::bote::Onde::FundoCorre) { cx(0, [0.0, 0.0], [-14.0, -9.0, -3.0], [28.0, 16.0, 3.0], &peca(&lugar(b, p, parcial), [0.0, -3.0, 1.0], [core::f32::consts::FRAC_PI_2, 0.0, 0.0]), 1.0, v); } }
/// Onde o escudo aparece, com os números de `models/item/shield*.json`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Modo { Vaga, Olho, OlhoFirme, Corpo, CorpoFirme, Chao }
/// `m` é a mão, o chão ou a vaga; o escudo é desenhado do lado certo dela.
pub fn escudo(m: &Mat4, modo: Modo, esquerda: bool, luz: f32, v: &mut Vec<Vert>) {
    let e = esquerda; let (r, t, k): ([f32; 3], [f32; 3], f32) = match modo { Modo::Vaga => ([15.0, -25.0, -5.0], [2.0, 3.0, 0.0], 0.65), Modo::Olho => ([0.0, 180.0, 5.0], if e { [10.0, 0.0, -10.0] } else { [-10.0, 1.75, -10.0] }, 1.25), Modo::OlhoFirme => ([0.0, 180.0, -5.0], if e { [5.0, 5.0, -11.0] } else { [-15.0, 3.25, -11.0] }, 1.25), Modo::Corpo => ([0.0, 90.0, 0.0], if e { [10.0, 6.0, 12.0] } else { [10.0, 6.0, -4.0] }, 1.0), Modo::CorpoFirme => ([45.0, 155.0, 0.0], if e { [11.51, 7.0, 2.5] } else { [-3.49, 11.0, -2.0] }, 1.0), Modo::Chao => ([0.0; 3], [2.0, 4.0, 2.0], 0.25) };
    let s = if e { -1.0 } else { 1.0 }; let g = |i: usize, a: f32| gira(i, a.to_radians()); let t = [s * t[0] / 16.0, t[1] / 16.0, t[2] / 16.0]; let q = [move_por(t), g(0, r[0]), g(1, s * r[1]), g(2, s * r[2]), escala([k; 3]), move_por([-0.5; 3]), escala([1.0 / 16.0, -1.0 / 16.0, -1.0 / 16.0])].iter().fold(*m, |a, b| vezes(&a, b));
    cx(ESCUDO, [26.0, 0.0], [-1.0, -3.0, -1.0], [2.0, 6.0, 6.0], &q, luz, v); cx(ESCUDO, [0.0, 0.0], [-6.0, -11.0, -2.0], [12.0, 22.0, 1.0], &q, luz, v);
}
/// Na vaga da mochila: `x`, `y` é o canto e `k` os pontos da tela por ponto da vaga. Só as faces que se veem, de trás para a frente.
pub fn escudo_na_vaga(x: f32, y: f32, k: f32, v: &mut Vec<Vert>) { let mut w = Vec::new(); escudo(&crate::mat4::UM, Modo::Vaga, false, 1.3, &mut w); for q in w.chunks_exact(4).filter(|q| crate::modelo::frente(q)) { v.extend(q.iter().map(|a| Vert { p: [x + (8.0 + a.p[0] * 16.0) * k, y + (8.0 - a.p[1] * 16.0) * k, 0.0], ..*a })); } }
#[cfg(test)]
mod testes {
    use super::*;
    fn limites(v: &[Vert]) -> [[f32; 2]; 3] { core::array::from_fn(|i| [v.iter().map(|a| a.p[i]).fold(f32::MAX, f32::min), v.iter().map(|a| a.p[i]).fold(f32::MIN, f32::max)]) }
    #[test]
    fn casco_cabe_na_caixa_e_a_proa_olha_para_a_frente() {
        for c in [0, 9] { let mut b = Bote::default(); b.madeira = c; let mut v = Vec::new(); bote(&b, [0.0; 3], 0.0, 1.0, &mut v); let casco = if c == 9 { 48 } else { 120 }; let l = limites(&v[..casco]); assert!(l[1][0] > -0.02 && l[1][1] < 0.7, "{l:?}"); assert!(l[2][1] - l[2][0] > 1.7 && l[0][1] - l[0][0] < 1.5, "{l:?}"); }
        // a folga de trás do assento fica em -z quando o bote olha para +z
        let mut v = Vec::new(); bote(&Bote::default(), [0.0; 3], 0.0, 1.0, &mut v); let tras = limites(&v[24..48]); assert!(tras[2][1] < -0.8, "{tras:?}"); let mut v = Vec::new(); tampa(&Bote::default(), [0.0; 3], 0.0, &mut v); let l = limites(&v); assert!(l[1][1] < 0.6 && l[1][1] > 0.3, "{l:?}");
        assert!(v.iter().all(|a| (0.0..=1.0).contains(&a.uv[0]) && (0.0..=1.0).contains(&a.uv[1])));
    }
    #[test]
    fn escudo_enche_a_vaga_e_mostra_a_frente() { let mut v = Vec::new(); escudo_na_vaga(100.0, 50.0, 1.0, &mut v); let l = limites(&v); assert!(l[0][0] > 98.0 && l[0][1] < 118.0 && l[1][0] > 48.0 && l[1][1] < 68.0 && l[1][1] - l[1][0] > 12.0, "{l:?}"); assert!(v.len() >= 12); }
}
