//! Divide um bloco grande de memória da GPU entre as malhas. O que é solto só volta a ser usado dois quadros depois, porque a GPU ainda pode estar lendo.
use alloc::{collections::{BTreeMap, VecDeque}};
pub struct Reserva { livres: BTreeMap<u32, u32>, esperando: VecDeque<(u32, u32, u32)>, pub quadro: u32, pub usado: u32, pub total: u32 }
const GRAO: u32 = 256;
impl Reserva {
    pub fn nova(total: u32) -> Self { Self { livres: BTreeMap::from([(0, total)]), esperando: VecDeque::new(), quadro: 0, usado: 0, total } }
    fn grao(n: u32) -> u32 { n.max(1).div_ceil(GRAO) * GRAO }
    /// O menor pedaço que serve.
    pub fn pega(&mut self, n: u32) -> Option<u32> {
        let n = Self::grao(n); let (p, t) = self.livres.iter().filter(|(_, t)| **t >= n).min_by_key(|(_, t)| **t).map(|(p, t)| (*p, *t))?;
        self.livres.remove(&p); if t > n { self.livres.insert(p + n, t - n); } self.usado += n; Some(p)
    }
    pub fn solta(&mut self, p: u32, n: u32) { self.esperando.push_back((self.quadro, p, Self::grao(n))); }
    /// Há pedaços soltos que ainda não voltaram.
    pub fn espera(&self) -> bool { !self.esperando.is_empty() }
    pub fn vira_quadro(&mut self) {
        self.quadro += 1;
        while let Some((q, p, n)) = self.esperando.front().copied() && self.quadro - q > 2 {
            self.esperando.pop_front(); self.usado -= n; let (mut p, mut n) = (p, n);
            if let Some(d) = self.livres.remove(&(p + n)) { n += d; }
            if let Some((a, t)) = self.livres.range(..p).next_back().map(|(a, t)| (*a, *t)) && a + t == p { self.livres.remove(&a); p = a; n += t; }
            self.livres.insert(p, n);
        }
    }
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn pedacos_nao_se_cruzam_e_tudo_volta() {
        let mut r = Reserva::nova(1 << 20); let mut v: Vec<(u32, u32)> = Vec::new(); let mut s = 7u32;
        for _ in 0..20_000 {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); let n = (s >> 16) % 20_000 + 1;
            if s >> 8 & 1 == 0 { if let Some(p) = r.pega(n) { assert!(p + n <= 1 << 20 && v.iter().all(|(a, t)| p + n <= *a || a + t <= p)); v.push((p, n)); } } else if !v.is_empty() { let (p, n) = v.swap_remove((s >> 4) as usize % v.len()); r.solta(p, n); }
            r.vira_quadro();
        }
        for (p, n) in v { r.solta(p, n); } for _ in 0..4 { r.vira_quadro(); } assert_eq!((r.usado, r.livres), (0, BTreeMap::from([(0, 1 << 20)])));
    }
}
