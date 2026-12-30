//! Itens em três dimensões: blocos pelas caixas, o resto pelo desenho com espessura. Serve para a barra, a mão e o chão.
use crate::{blocos::*, cena::{CANTOS, SOMBRA, UV}, gui::{Vert, cor}, itens::{Itens, Pilha}, mat4::{Mat4, aplica}, tex};
use alloc::{vec, vec::Vec};
/// Desenhado como figura, não como cubo.
pub fn plano(r: &Registro, i: Pilha) -> bool { !eh_bloco(i.id) || r.de(e(i.id, 0)).icone != NENHUMA || matches!(r.de(e(i.id, 0)).forma, Forma::Painel | Forma::Trilho | Forma::Leque | Forma::Vinha | Forma::Alavanca | Forma::Gancho | Forma::Linha | Forma::Corrente | Forma::Cruz | Forma::Espeto | Forma::Esporo | Forma::Chao | Forma::Tocha | Forma::EscadaMao | Forma::Porta | Forma::Cama | Forma::Fogo | Forma::Plantacao | Forma::Liquido) }
/// Estado que representa o item: baú, fornalha e abóbora com a frente para o norte, como nos modelos do Java.
pub fn estado(i: Pilha) -> Estado { match i.id { FORNALHA | FORNALHA_ACESA | BAU | 146 | ABOBORA | ABOBORA_ACESA | 23 | 158 | 586..=590 | 595 | 596 | 591..=594 => e(i.id, 2), 218 => e(i.id, 3), 29 | 33 => e(i.id, 1), 100 | 99 => e(i.id, 14), 77 | 143 => e(i.id, 4), _ => e(i.id, i.dano & 15) } }
pub fn figura(r: &Registro, t: &Itens, i: Pilha) -> (u16, u32) { if eh_bloco(i.id) { let b = r.de(e(i.id, 0)); if b.icone != NENHUMA { return (b.icone, !0); } let s = e(i.id, i.dano & 15 | if i.id == ALTA { 8 } else { 0 }); (r.textura(s, 2), tinta(r, s, 2)) } else { (t.textura(i), !0) } }
/// Cor de um bloco pintado pelo bioma, longe de qualquer bioma.
pub fn tinta(r: &Registro, s: Estado, f: usize) -> u32 { match r.de(s).tinta { Tinta::Nao => !0, Tinta::Talo => 0xFF00_FF00, Tinta::Fio => crate::formas::cor_fio(meta(s)), Tinta::Grama => if id(s) == GRAMA && f != 1 || id(s) == ALTA && !matches!(meta(s) & 7, 2 | 3) || id(s) == CANA { !0 } else { 0xFF7C_BD6B }, Tinta::Folha => match (id(s), meta(s) & 3) { (NENUFAR, _) => 0xFF20_8030, (FOLHAS, 1) => 0xFF61_9961, (FOLHAS, 2) => 0xFF80_A755, _ => 0xFF48_B518 }, Tinta::Agua => 0xFF3F_76E4 } }
pub fn escurece(c: u32, k: f32) -> u32 { let f = |s: u32| (((c >> s & 255) as f32 * k) as u32).min(255) << s; c & 0xFF00_0000 | f(16) | f(8) | f(0) }
pub fn canto(t: u16, uv: [f32; 2]) -> [f32; 2] { [(f32::from(t % 32) * 16.0 + uv[0]) / 512.0, (f32::from(t / 32) * 16.0 + uv[1]) / crate::tex::ALTO as f32] }
/// Pedaço da textura que cabe a cada face de uma caixa em 1/16.
pub fn uv_caixa(f: usize, a: [i32; 3], b: [i32; 3]) -> [i32; 4] { uv_de(f, a, b, 16) }
pub fn uv_de(f: usize, a: [i32; 3], b: [i32; 3], u: i32) -> [i32; 4] { match f { 0 | 1 => [a[0], a[2], b[0], b[2]], 2 => [u - b[0], u - b[1], u - a[0], u - a[1]], 3 => [a[0], u - b[1], b[0], u - a[1]], 4 => [a[2], u - b[1], b[2], u - a[1]], _ => [u - b[2], u - b[1], u - a[2], u - a[1]] } }
/// Giro do item na vaga, em graus: 225 no Java, 135 para escadas e cercas.
pub fn giro_vaga(r: &Registro, i: Pilha) -> f32 { if matches!(r.de(estado(i)).forma, Forma::Escada | Forma::Cerca | Forma::Muro) { 135.0 } else { 225.0 } }
/// Giro na mão: 45, ou 135 nos blocos que têm frente.
pub fn giro_mao(i: Pilha) -> f32 { if matches!(i.id, FORNALHA | FORNALHA_ACESA | BAU | ABOBORA | ABOBORA_ACESA) { 135.0 } else { 45.0 } }
/// Bloco de 0 a 1 passado por `m`. `clarao` multiplica a cor.
pub fn bloco(r: &Registro, s: Estado, m: &Mat4, clarao: f32, v: &mut Vec<Vert>) {
    let forma = r.de(s).forma; let mut poe = |p: [[f32; 3]; 4], uv: [[f32; 2]; 4], t: u16, c: u32| for (p, uv) in p.into_iter().zip(uv) { let q = aplica(m, p.map(|v| v / 16.0)); v.push(Vert { p: [q[0], q[1], q[2]], uv: canto(t, uv), c: cor(c) }); };
    if forma == Forma::Cubo { let g = r.giro(s); for (f, c) in CANTOS.iter().enumerate() { let uv = if g == (0, 0) { UV } else { crate::formas::cubo_girado(g, f).1 }; let franja = id(s) == GRAMA && f > 1; for (t, k) in [(r.textura(s, f), tinta(r, s, f)), (tex::GRAMA_FRANJA, 0xFF7C_BD6B)].into_iter().take(1 + usize::from(franja)) { poe(c.map(|c| c.map(|v| v as f32 * 16.0)), uv.map(|u| u.map(|v| v as f32 * 16.0)), t, escurece(k, SOMBRA[f] * clarao)); } } return; }
    // na mão e na vaga a cerca mostra dois postes e o muro, um trecho com pilar
    let olha = |d: [i32; 3]| if d[1] == 0 && d[0] == 0 && matches!(forma, Forma::Cerca | Forma::Muro) { s } else if d[1] == 1 && forma == Forma::Muro { s } else { 0 };
    if forma == Forma::Cerca { let t = r.textura(s, 2); for (a, b) in [([6, 0, 0], [10, 16, 4]), ([6, 0, 12], [10, 16, 16]), ([7, 12, 0], [9, 15, 16]), ([7, 5, 0], [9, 8, 16])] { for (f, c) in CANTOS.iter().enumerate() { let uv = uv_caixa(f, a, b); poe(c.map(|c| core::array::from_fn(|i| if c[i] == 0 { a[i] } else { b[i] } as f32)), UV.map(|u| [uv[u[0] as usize * 2] as f32, uv[u[1] as usize * 2 + 1] as f32]), t, escurece(!0, SOMBRA[f] * clarao)); } } return; }
    for q in r.modelo(s, &olha) { poe(q.v, q.uv, q.t, escurece(q.cor, SOMBRA[q.f] * clarao)); }
}
/// Contorno de cada desenho do atlas: um bit por ponto opaco.
pub struct Mascara(Vec<[u16; 16]>);
impl Mascara {
    pub fn nova(atlas: &[u32]) -> Self { Self((0..atlas.len() / 256).map(|t| core::array::from_fn(|y| (0..16).filter(|x| atlas[(t / 32 * 16 + y) * 512 + t % 32 * 16 + x] >> 24 > 127).fold(0, |m, x| m | 1 << x))).collect()) }
    /// Troca uma célula por uma figura de 16 por 16.
    pub fn poe(&mut self, t: u16, px: &[u32]) { if let Some(m) = self.0.get_mut(usize::from(t)) { *m = core::array::from_fn(|y| (0..16).filter(|x| px.get(y * 16 + x).is_some_and(|c| c >> 24 > 127)).fold(0, |m, x| m | 1 << x)); } }
    fn tem(&self, t: u16, x: i32, y: i32) -> bool { (0..16).contains(&x) && (0..16).contains(&y) && self.0[t as usize][y as usize] >> x & 1 != 0 }
    /// Desenho em pé, de 0 a 1 em x e y, com 1/16 de espessura no meio de z.
    pub fn item(&self, t: u16, c: u32, m: &Mat4, clarao: f32, v: &mut Vec<Vert>) {
        const Z0: f32 = 7.5 / 16.0; const Z1: f32 = 8.5 / 16.0; let k = 1.0 / 16.0;
        let mut face = |p: [[f32; 3]; 4], uv: [[f32; 2]; 4], s: f32| for (p, uv) in p.into_iter().zip(uv) { let q = aplica(m, p); v.push(Vert { p: [q[0], q[1], q[2]], uv: canto(t, uv), c: cor(escurece(c, s * clarao)) }); };
        let e = 0.02; face([[0.0, 1.0, Z1], [0.0, 0.0, Z1], [1.0, 0.0, Z1], [1.0, 1.0, Z1]], [[e, e], [e, 16.0 - e], [16.0 - e, 16.0 - e], [16.0 - e, e]], 1.0); face([[1.0, 1.0, Z0], [1.0, 0.0, Z0], [0.0, 0.0, Z0], [0.0, 1.0, Z0]], [[16.0 - e, e], [16.0 - e, 16.0 - e], [e, 16.0 - e], [e, e]], 1.0);
        // bordas: juntas em faixas enquanto o vizinho está vazio
        for y in 0..16 { for (dy, s) in [(-1, 1.0), (1, 0.6)] { let mut x = 0; while x < 16 { if !self.tem(t, x, y) || self.tem(t, x, y + dy) { x += 1; continue; } let a = x; while x < 16 && self.tem(t, x, y) && !self.tem(t, x, y + dy) { x += 1; } let (x0, x1) = (a as f32 * k, x as f32 * k); let h = 1.0 - (if dy < 0 { y } else { y + 1 }) as f32 * k; let (u0, u1, w) = (a as f32 + e, x as f32 - e, y as f32 + 0.5);
            let p = [[x0, h, Z0], [x0, h, Z1], [x1, h, Z1], [x1, h, Z0]]; let uv = [[u0, w], [u0, w], [u1, w], [u1, w]]; if dy < 0 { face(p, uv, s); } else { face([p[1], p[0], p[3], p[2]], [uv[1], uv[0], uv[3], uv[2]], s); } } } }
        for x in 0..16 { for dx in [-1, 1] { let mut y = 0; while y < 16 { if !self.tem(t, x, y) || self.tem(t, x + dx, y) { y += 1; continue; } let a = y; while y < 16 && self.tem(t, x, y) && !self.tem(t, x + dx, y) { y += 1; } let (y0, y1) = (1.0 - a as f32 * k, 1.0 - y as f32 * k); let h = (if dx < 0 { x } else { x + 1 }) as f32 * k; let (v0, v1, u) = (a as f32 + e, y as f32 - e, x as f32 + 0.5);
            let p = [[h, y0, Z0], [h, y1, Z0], [h, y1, Z1], [h, y0, Z1]]; let uv = [[u, v0], [u, v1], [u, v1], [u, v0]]; if dx < 0 { face(p, uv, 0.8); } else { face([p[3], p[2], p[1], p[0]], [uv[3], uv[2], uv[1], uv[0]], 0.8); } } } }
    }
}
/// Item inteiro, de 0 a 1.
pub fn item(r: &Registro, t: &Itens, k: &Mascara, i: Pilha, m: &Mat4, clarao: f32, v: &mut Vec<Vert>) { if plano(r, i) { let (x, c) = figura(r, t, i); k.item(x, c, m, clarao, v); } else { bloco(r, estado(i), m, clarao, v); } }
/// Brilho de uma luz guardada (céu nos bits baixos), a mesma conta do shader do mundo.
pub fn clarao(luz: u8, ceu: f32) -> f32 { let l = (f32::from(luz >> 4) / 15.0).max(f32::from(luz & 15) / 15.0 * ceu); let l = l / (4.0 - 3.0 * l); let g = 1.0 - (1.0 - l) * (1.0 - l) * (1.0 - l) * (1.0 - l); (l + (g - l) * 0.5).max(0.04) }
/// Tudo de frente para quem olha: usado para conferir o sentido das faces.
pub fn frente(q: &[Vert]) -> bool { let (a, b, c) = (q[0].p, q[1].p, q[2].p); (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) > 0.0 }
pub fn vazia() -> Mascara { Mascara(vec![[0; 16]; crate::tex::ALTO * 2]) }
#[cfg(test)]
mod testes {
    use super::*; use crate::mat4::UM;
    #[test]
    fn figura_com_espessura_fecha() {
        let mut a = vec![0u32; 512 * 512]; for (x, y) in [(3, 3), (4, 3), (3, 4)] { a[y * 512 + 5 * 16 + x] = !0; } let k = Mascara::nova(&a); let mut v = Vec::new(); k.item(5, !0, &UM, 1.0, &mut v);
        assert_eq!(v.len(), 4 * (2 + 3 + 3)); assert!(v.iter().all(|v| v.p.iter().all(|p| (0.0..=1.0).contains(p)))); assert!(frente(&v[..4]) && !frente(&v[4..8]));
        let r = Registro::novo(); let mut v = Vec::new(); bloco(&r, e(PEDRA, 0), &UM, 1.0, &mut v); assert_eq!(v.len(), 24); v.clear(); bloco(&r, e(GRAMA, 0), &UM, 1.0, &mut v); assert_eq!(v.len(), 40); assert_eq!((clarao(0, 1.0), clarao(15, 1.0)), (0.04, 1.0));
    }
}
