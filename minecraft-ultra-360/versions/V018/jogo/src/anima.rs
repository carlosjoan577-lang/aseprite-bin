//! Texturas que se mexem: água, lava, fogo e portal, com a ordem e o tempo dos quadros do Java.
use crate::{cena, tex};
use alloc::vec::Vec;
pub const QUADROS: usize = { let mut n = 0; let mut i = 0; while i < tex::FITAS.len() { n += tex::FITAS[i].1 as usize; i += 1; } n };
/// Pontos dos cinco níveis de um quadro: 16, 8, 4, 2 e 1.
const PONTOS: usize = 256 + 64 + 16 + 4 + 1;
pub struct Fitas { v: Vec<u32>, agora: [u16; tex::FITAS.len()] }
/// Quadro que aparece neste tick.
pub fn quadro(fita: usize, n: u16, tick: u32) -> u16 {
    let n = u32::from(n); let nome = tex::FITAS[fita].0; let t = tick; (match nome {
        tex::AGUA | tex::ALGA_TOPO | tex::ALGA_PE | tex::GRAMA_MAR | tex::GRAMA_MAR_BAIXO | tex::GRAMA_MAR_CIMA => t / 2 % n, tex::LAVA => { let k = t / 2 % (2 * n - 2); if k < n { k } else { 2 * n - 2 - k } } q if [tex::LAVA_CORRE_0, tex::LAVA_CORRE_1, tex::LAVA_CORRE_2, tex::LAVA_CORRE_3].contains(&q) => t / 3 % n, tex::FOGO => (t + n / 2) % n, _ => t % n }) as u16
}
impl Fitas {
    /// `d` tem todos os quadros, em ARGB, na ordem de `tex::FITAS`.
    pub fn nova(d: &[u32]) -> Self { let mut v = Vec::with_capacity(QUADROS * PONTOS); for q in d.chunks_exact(256).take(QUADROS) { v.extend(cena::niveis(q.to_vec(), 16, 5).0); } Self { v, agora: [0xFFFF; tex::FITAS.len()] } }
    /// Chama `troca(nível, x, y, lado, pontos)` para cada pedaço do atlas que mudou.
    pub fn tick(&mut self, tick: u32, mut troca: impl FnMut(u32, u32, u32, u32, &[u32])) {
        let mut ini = 0; for (i, (t, n)) in tex::FITAS.into_iter().enumerate() {
            let q = quadro(i, n, tick); if q != self.agora[i] && self.v.len() == QUADROS * PONTOS { self.agora[i] = q; let mut k = (ini + q as usize) * PONTOS; for nivel in 0..5 { let l = 16u32 >> nivel; let c = (l * l) as usize; troca(nivel, u32::from(t % 32) * l, u32::from(t / 32) * l, l, &self.v[k..k + c]); k += c; } } ini += n as usize;
        }
    }
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn cada_quadro_no_seu_tempo_e_lugar() {
        let d: Vec<u32> = (0..QUADROS as u32).flat_map(|q| core::iter::repeat_n(0xFF00_0000 | q, 256)).collect(); let mut f = Fitas::nova(&d); let mut n = 0; f.tick(0, |k, x, y, l, c| { n += 1; assert!(l == 16 >> k && c.len() == (l * l) as usize && x + l <= 512 >> k && y + l <= tex::ALTO as u32 >> k); }); assert_eq!(n, 90); n = 0; f.tick(0, |_, _, _, _, _| n += 1); assert_eq!(n, 0, "sem mudança não envia nada");
        f.tick(1, |_, x, y, l, _| { n += 1; assert!(![tex::AGUA, tex::LAVA, tex::LAVA_CORRE_0].iter().any(|t| (u32::from(t % 32) * l, u32::from(t / 32) * l) == (x, y))); }); assert_eq!(n, 35); let lava = tex::FITAS.iter().position(|f| f.0 == tex::LAVA).unwrap(); let v: Vec<u16> = (0..38).map(|t| quadro(lava, 20, t * 2)).collect(); assert_eq!((v[19], v[20], v[37]), (19, 18, 1), "vai e volta");
    }
}
