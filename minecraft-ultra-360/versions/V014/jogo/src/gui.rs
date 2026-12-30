//! Desenho 2D: tudo vira retângulos com textura, agrupados por textura e enviados juntos à GPU.
use alloc::vec::Vec;
pub const LARG: i32 = 1280;
pub const ALT: i32 = 720;
/// Largura e altura de uma letra, pequena e grande (as de `tools/fonte.py`).
pub const LETRA: [(i32, i32); 2] = [(11, 22), (20, 41)];
/// Vértice do formato `geral` de shaders.xsh.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vert { pub p: [f32; 3], pub uv: [f32; 2], pub c: u32 }
/// ARGB para a ordem que o vértice usa.
pub const fn cor(c: u32) -> u32 { (c & 0xFF00_FF00) | (c >> 16 & 255) | (c & 255) << 16 }
/// Texturas da GPU, por número. Zero não existe.
pub const T_BLOCOS: i32 = 1;
pub const T_LETRAS: i32 = 2;
/// Junto do número da textura: soma à tela em vez de cobrir.
pub const SOMADA: i32 = 1 << 16;
/// Folha da interface do Java, 512x256.
pub const T_GUI: i32 = 3;
pub const LADO_LETRAS: i32 = 512;
const NLETRAS: i32 = 191; // 32 a 126 e 160 a 255

/// Onde a letra `i` fica na textura das letras.
fn lugar(g: usize, i: i32) -> (i32, i32) {
    let ((l, a), y0) = (LETRA[g], if g == 0 { 0 } else { 5 * LETRA[0].1 });
    let n = (LADO_LETRAS - 4) / l;
    (i % n * l, y0 + i / n * a)
}
fn indice(c: char) -> i32 { match c as i32 { v @ 32..=126 => v - 32, v @ 160..=255 => v - 65, _ => 31 } }
/// Monta a textura das letras a partir das máscaras de `fonte.h`. O canto de baixo à direita é branco, para retângulos lisos.
pub fn textura_letras(fontes: [&[u8]; 2]) -> Vec<u32> {
    let mut t = alloc::vec![0x00FF_FFFFu32; (LADO_LETRAS * LADO_LETRAS) as usize];
    for (g, d) in fontes.into_iter().enumerate() {
        let (l, a) = LETRA[g];
        for i in 0..NLETRAS {
            let (x, y) = lugar(g, i);
            for j in 0..a { for k in 0..l { t[((y + j) * LADO_LETRAS + x + k) as usize] |= u32::from(d[((i * a + j) * l + k) as usize]) << 24; } }
        }
    }
    for j in 1..=4 { for i in 1..=4 { t[((LADO_LETRAS - j) * LADO_LETRAS + LADO_LETRAS - i) as usize] = !0; } }
    t
}

#[derive(Default)]
pub struct Gui { pub v: Vec<Vert>, /// (textura, primeiro vértice)
    pub grupos: Vec<(i32, usize)> }
impl Gui {
    pub fn limpa(&mut self) { self.v.clear(); self.grupos.clear(); }
    fn textura(&mut self, t: i32) { if self.grupos.last().is_none_or(|g| g.0 != t) { self.grupos.push((t, self.v.len())); } }
    /// Retângulo com um pedaço de textura; `uv` de 0 a 1. Cor ARGB.
    pub fn imagem(&mut self, t: i32, [x, y, l, a]: [f32; 4], [u0, v0, u1, v1]: [f32; 4], c: u32) {
        self.textura(t);
        for (px, py, u, v) in [(x, y, u0, v0), (x + l, y, u1, v0), (x + l, y + a, u1, v1), (x, y + a, u0, v1)] { self.v.push(Vert { p: [px, py, 0.0], uv: [u, v], c: cor(c) }); }
    }
    /// Quadriláteros já prontos, em pontos da tela.
    pub fn quads(&mut self, t: i32, v: impl Iterator<Item = Vert>) { self.textura(t); self.v.extend(v); }
    pub fn vidro(&mut self, x: i32, y: i32, l: i32, a: i32, c: u32) {
        if l <= 0 || a <= 0 { return; }
        let k = 1.0 - 2.0 / LADO_LETRAS as f32;
        self.imagem(T_LETRAS, [x as f32, y as f32, l as f32, a as f32], [k; 4], c);
    }
    pub fn ret(&mut self, x: i32, y: i32, l: i32, a: i32, c: u32) { self.vidro(x, y, l, a, c | 0xFF00_0000); }
    /// Devolve o x logo depois da última letra.
    pub fn texto(&mut self, x: i32, y: i32, grande: bool, c: u32, s: &str) -> i32 {
        let g = usize::from(grande);
        let ((l, a), mut x, k) = (LETRA[g], x, 1.0 / LADO_LETRAS as f32);
        for ch in s.chars() {
            if ch != ' ' {
                let (u, v) = lugar(g, indice(ch));
                self.imagem(T_LETRAS, [x as f32, y as f32, l as f32, a as f32], [u as f32 * k, v as f32 * k, (u + l) as f32 * k, (v + a) as f32 * k], c | 0xFF00_0000);
            }
            x += l;
        }
        x
    }
    pub fn direita(&mut self, x: i32, y: i32, grande: bool, c: u32, s: &str) { self.texto(x - LETRA[usize::from(grande)].0 * s.chars().count() as i32, y, grande, c, s); }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn letras_cabem_sem_se_cobrir() {
        let mut t = vec![0u8; (LADO_LETRAS * LADO_LETRAS) as usize];
        for g in 0..2 { for i in 0..NLETRAS { let ((x, y), (l, a)) = (lugar(g, i), LETRA[g]); for j in y..y + a { for k in x..x + l { let p = &mut t[(j * LADO_LETRAS + k) as usize]; *p += 1; assert_eq!(*p, 1); } } } }
        assert_eq!(t[(LADO_LETRAS * LADO_LETRAS - 1) as usize], 0);
        assert_eq!((indice(' '), indice('~'), indice('ÿ'), indice('漢')), (0, 94, 190, 31));
    }
    #[test]
    fn grupos_por_textura() {
        let mut g = Gui::default();
        g.ret(0, 0, 5, 5, 1); g.texto(0, 0, false, 2, "a b"); g.imagem(T_BLOCOS, [0.0; 4], [0.0; 4], 0); g.ret(0, 0, 1, 1, 0); g.ret(0, 0, 0, 1, 0);
        assert_eq!(g.grupos, [(T_LETRAS, 0), (T_BLOCOS, 12), (T_LETRAS, 16)]);
        assert_eq!(g.v.len(), 20);
    }
}
