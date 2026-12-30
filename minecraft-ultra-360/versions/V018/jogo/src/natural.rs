//! Água, lava, fogo e areia com os tempos da 1.12.2, tudo pela agenda de ticks.
use crate::{blocos::*, itens::p as pilha, jogador::move_caixa, jogo::Jogo, mundo::{BlockPos, floor_i32}};
use alloc::vec::Vec;
/// Areia, cascalho ou bigorna no ar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caindo { pub pos: [f64; 3], pub antes: [f64; 3], pub vel: f64, pub e: Estado }
fn quente(e: Estado) -> bool { matches!(id(e), LAVA | LAVA_CORRE) }
fn igual(a: Estado, b: Estado) -> bool { quente(a) && quente(b) || agua(a) && agua(b) }
/// Chance de pegar fogo e de queimar até sumir.
pub fn arde(e: Estado) -> (u32, u32) {
    match id(e) { TABUAS | CEREJA_TABUAS | 575 | 764 | 775 | 779 | 780 | 843..=850 | 878..=883 | LAJE_MADEIRA | CERCA | 188..=192 | 627 | 630 | 107 | 183..=187 | 631 | 634 | ESCADA_MADEIRA | 134..=136 | 163 | 164 | 635 | 638 => (5, 20), TRONCO | TRONCO2 | CEREJA_TRONCO | 574 | 576..=582 | 585 | 173 | 763 | 765 | 774 | 776 | 778 | 781 => (5, 5), FOLHAS | FOLHAS2 | CEREJA_FOLHAS | 767..=773 | LA => (30, 60), ESTANTE => (30, 20), TNT | 106 => (15, 100), CAPIM | ALTA | DENTE | FLOR | ARBUSTO | PETALAS | 823..=831 => (60, 100), FENO | 171 => (60, 20), _ => (0, 0) }
}
impl Jogo {
    /// Bloco que segura a água.
    fn barra(&self, q: BlockPos) -> bool { let b = self.mundo.bloco(q); !self.mundo.carregado(q) || q.y < crate::mundo::FUNDO || self.mundo.reg.solido(b) && id(b) != NENUFAR || matches!(self.mundo.reg.de(b).forma, Forma::EscadaMao | Forma::Porta | Forma::Portao) || id(b) == CANA }
    fn entra(&self, q: BlockPos, b: Estado) -> bool { let v = self.mundo.bloco(q); !igual(v, b) && !quente(v) && !self.barra(q) }
    /// A menor distância até uma descida, até 4 blocos (lava 2).
    fn descida(&self, p: BlockPos, b: Estado, passo: u32, de: usize) -> u32 {
        let mut m = 1000; for d in 2..6 { if d == de { continue; } let q = p.mais(DIR[d]); let v = self.mundo.bloco(q); if self.barra(q) || igual(v, b) && meta(liquido(v)) == 0 { continue; } if !self.barra(q.mais([0, -1, 0])) { return passo; } if passo < if quente(b) { 2 } else { 4 } { m = m.min(self.descida(q, b, passo + 1, d ^ 1)); } } m
    }
    /// Água e lava que se encostam viram pedra.
    fn mistura(&mut self, p: BlockPos, b: Estado) -> bool { if !quente(b) || ![1, 2, 3, 4, 5].iter().any(|d| agua(self.mundo.bloco(p.mais(DIR[*d])))) { return false; } let m = meta(b); if m == 0 { self.mundo.poe(p, e(OBSIDIANA, 0)); } else if m <= 4 { self.mundo.poe(p, e(PEDREGULHO, 0)); } else { return false; } self.chia(p); true }
    fn chia(&mut self, p: BlockPos) { self.toca("chia", p); self.fumaca([f64::from(p.x) + 0.5, f64::from(p.y) + 1.2, f64::from(p.z) + 0.5], 1.0, 0.0, 8, 2.5); }
    /// Um vizinho mudou: o líquido vai pensar daqui a 5 ticks (lava 30).
    pub fn liquido_avisa(&mut self, p: BlockPos, b: Estado) { if !self.mistura(p, b) { self.pede(p, if quente(b) { 30 } else { 5 }, 0); } }
    pub fn corre(&mut self, p: BlockPos, b: Estado) {
        let q = quente(b); let base = if q { LAVA_CORRE } else { AGUA_CORRE }; let passo = if q { 2 } else { 1 }; let mut m = meta(b); let baixo = p.mais([0, -1, 0]);
        if m > 0 {
            let (mut menor, mut fontes) = (100, 0); for d in &DIR[2..] { let v = self.mundo.bloco(p.mais(*d)); if igual(v, b) { let n = meta(liquido(v)); if n == 0 { fontes += 1; } menor = menor.min(if n >= 8 { 0 } else { n }); } }
            let mut n = menor + passo; if n >= 8 { n = 100; } let cima = self.mundo.bloco(p.mais([0, 1, 0])); if igual(cima, b) { n = meta(liquido(cima)) | 8; } if fontes >= 2 && !q && self.regra.liga(crate::comandos::FONTE) { let a = self.mundo.bloco(baixo); if self.mundo.reg.solido(a) || igual(a, b) && meta(liquido(a)) == 0 { n = 0; } }
            if n != m { if q && n < 8 && n > m && self.acaso(4) != 0 { self.pede(p, 30, 0); return; } self.mundo.poe(p, if n >= 100 { 0 } else if n == 0 { e(base + 1, 0) } else { e(base, n) }); if n >= 100 { return; } m = n; }
        }
        let abaixo = self.mundo.bloco(baixo); if q && agua(abaixo) { self.mundo.poe(baixo, e(PEDRA, 0)); self.chia(baixo); return; }
        if self.entra(baixo, b) { self.molha(baixo, e(base, m | 8)); return; } if !(m == 0 || self.barra(baixo)) { return; }
        let n = if m >= 8 { 1 } else { m + passo }; if n >= 8 { return; }
        let (mut menor, mut para) = (1000, Vec::new()); for d in 2..6 { let a = p.mais(DIR[d]); let v = self.mundo.bloco(a); if self.barra(a) || igual(v, b) && meta(liquido(v)) == 0 { continue; } let k = if self.barra(a.mais([0, -1, 0])) { self.descida(a, b, 1, d ^ 1) } else { 0 }; if k < menor { para.clear(); } if k <= menor { para.push(a); menor = k; } }
        for a in para { if self.entra(a, b) { self.molha(a, e(base, n)); } }
    }
    fn molha(&mut self, p: BlockPos, n: Estado) { let v = self.mundo.bloco(p); if v != 0 && !agua(v) { if quente(n) { self.chia(p); self.tira(p); } else { self.arranca(p, (Ferramenta::Nenhuma, 0)); } self.quebrados.pop(); } self.mundo.poe(p, n); }
    /// Areia sem chão vira bloco caindo.
    pub fn desaba(&mut self, p: BlockPos, b: Estado) { let a = self.mundo.bloco(p.mais([0, -1, 0])); if p.y <= crate::mundo::FUNDO || !self.mundo.reg.cede(a) || !self.mundo.carregado(p) { return; } self.mundo.poe(p, 0); let q = [f64::from(p.x) + 0.5, f64::from(p.y), f64::from(p.z) + 0.5]; self.caindo.push(Caindo { pos: q, antes: q, vel: 0.0, e: b }); }
    pub fn caindo_tick(&mut self) {
        let mut v = core::mem::take(&mut self.caindo); let mut fim = Vec::new();
        v.retain_mut(|c| { c.antes = c.pos; c.vel -= 0.04; let d = [0.0, c.vel, 0.0]; let q = BlockPos { x: floor_i32(c.pos[0]), y: floor_i32(c.pos[1]), z: floor_i32(c.pos[2]) }; if !self.mundo.carregado(q) || c.pos[1] < -128.0 { return false; } let (_, chao) = move_caixa(&self.mundo, &mut c.pos, 0.98, 0.98, d, 0.0, false); c.vel *= 0.98; if chao { fim.push(*c); } !chao });
        for c in fim { let p = BlockPos { x: floor_i32(c.pos[0]), y: floor_i32(c.pos[1] + 0.01), z: floor_i32(c.pos[2]) }; if self.mundo.reg.cede(self.mundo.bloco(p)) { let v = self.mundo.bloco(p); if v != 0 && !agua(v) && !quente(v) { self.arranca(p, (Ferramenta::Nenhuma, 0)); self.quebrados.pop(); } self.mundo.poe(p, c.e); self.som_bloco(p, c.e, true); } else { self.espirra(p, pilha(id(c.e), meta(c.e), 1)); } }
        v.append(&mut self.caindo); self.caindo = v;
    }
    /// Fogo: queima o que está perto, espalha e apaga.
    pub fn alastra(&mut self, p: BlockPos, b: Estado) {
        let chao = self.mundo.bloco(p.mais([0, -1, 0])); let eterno = matches!(id(chao), NETHERRACK | 213); let perto = DIR.iter().any(|d| arde(self.mundo.bloco(p.mais(*d))).0 > 0); let mut idade = meta(b); if !eterno && !perto && (!self.mundo.reg.firme(chao, 1) || idade > 3) { self.mundo.poe(p, 0); return; }
        if idade < 15 { idade = (idade + u16::from(self.acaso(3) == 0)).min(15); self.mundo.poe(p, e(FOGO, idade)); } if !eterno && arde(chao).0 == 0 && idade == 15 && self.acaso(4) == 0 { self.mundo.poe(p, 0); return; } let espera = 30 + self.acaso(10); self.pede(p, espera, 0);
        let r = self.regra.0[crate::comandos::FOGO_ANDA]; let j = self.jogador.pos; if r == 0 || r > 0 && crate::bichos::dist2(j, [f64::from(p.x), f64::from(p.y), f64::from(p.z)]) > f64::from(r) * f64::from(r) { return; }
        for (i, d) in DIR.iter().enumerate() { let q = p.mais(*d); let v = self.mundo.bloco(q); if self.acaso(if i < 2 { 250 } else { 300 }) < arde(v).1 { if id(v) == TNT { self.acende(q, 80); } else if self.acaso(u32::from(idade) + 10) < 5 { self.mundo.poe(q, e(FOGO, idade)); } else { self.mundo.poe(q, 0); } } }
        for x in -1..=1 { for z in -1..=1 { for y in -1..=4 { if (x, y, z) == (0, 0, 0) { continue; } let q = p.mais([x, y, z]); if self.mundo.bloco(q) != 0 { continue; } let k = DIR.iter().map(|d| arde(self.mundo.bloco(q.mais(*d))).0).max().unwrap_or(0); if k == 0 { continue; } let c = (k + 40 + 14) / (u32::from(idade) + 30); if c > 0 && self.acaso(if y > 1 { 100 + (y as u32 - 1) * 100 } else { 100 }) <= c { let n = (idade + self.acaso(5) as u16 / 4).min(15); self.mundo.poe(q, e(FOGO, n)); } } } }
    }
    /// Farinha de osso num bloco, como na 1.12.2. Verdadeiro se gastou.
    pub fn aduba(&mut self, p: BlockPos) -> bool {
        let b = self.mundo.bloco(p); let ok = match id(b) { _ if self.aduba_mar(p) => true,
            TRIGO | 141 | 142 | 104 | 105 if meta(b) < 7 => { let n = 2 + self.acaso(4) as u16; self.mundo.poe(p, e(id(b), (meta(b) + n).min(7))); true } 207 | 606 if meta(b) < 3 => { self.mundo.poe(p, b + 1); true }
            MUDA | MUDA_CEREJA => { if self.acaso(100) < 45 { self.cresce(p, b); } true } ALTA => { self.espirra(p, pilha(ALTA, meta(b) & 7, 1)); meta(b) & 7 != 2 }
            GRAMA => { for _ in 0..24 { let d = [self.acaso(7) as i32 - 3, 1, self.acaso(7) as i32 - 3]; let q = p.mais(d); if self.mundo.bloco(q) == 0 && id(self.mundo.bloco(q.mais([0, -1, 0]))) == GRAMA { let k = if self.acaso(8) == 0 { e(DENTE, 0) } else { e(CAPIM, 1) }; self.mundo.poe(q, k); } } true } _ => false };
        if ok { for _ in 0..12 { let q = [f64::from(p.x) + self.quebrado(), f64::from(p.y) + self.quebrado(), f64::from(p.z) + self.quebrado()]; self.brilho(q, !0); } } ok
    }
}
#[cfg(test)]
mod testes {
    use super::*; use crate::{blocos::e, jogo::testes::{p, passa, plano}};
    #[test]
    fn liquidos_no_ritmo_do_java() {
        let mut g = plano(); g.jogador.pos = [30.5, 4.0, 30.5]; g.mundo.poe(p(0, 4, 0), e(AGUA, 0)); passa(&mut g, 7); assert_eq!((g.mundo.bloco(p(1, 4, 0)), g.mundo.bloco(p(2, 4, 0))), (e(AGUA_CORRE, 1), 0), "um bloco a cada 5 ticks"); passa(&mut g, 60); assert_eq!((g.mundo.bloco(p(7, 4, 0)), g.mundo.bloco(p(8, 4, 0))), (e(AGUA_CORRE, 7), 0));
        let mut n = 0; for x in -9..10 { for z in -9..10 { n += i32::from(g.mundo.bloco(p(x, 4, z)) != 0); } } assert_eq!(n, 113, "losango de sete"); g.mundo.poe(p(0, 4, 0), 0); passa(&mut g, 300); for x in -8..9 { for z in -8..9 { assert_eq!(g.mundo.bloco(p(x, 4, z)), 0, "{x} {z}"); } }
        // com um buraco a três blocos ela só corre para ele
        g.mundo.poe(p(3, 3, 0), 0); g.mundo.poe(p(0, 4, 0), e(AGUA, 0)); passa(&mut g, 80); assert_eq!((g.mundo.bloco(p(-1, 4, 0)), id(g.mundo.bloco(p(3, 3, 0)))), (0, AGUA_CORRE)); assert_eq!(g.mundo.bloco(p(0, 4, 1)), 0);
        let mut g = plano(); g.jogador.pos = [30.5, 4.0, 30.5]; g.mundo.poe(p(0, 4, 0), e(LAVA, 0)); passa(&mut g, 28); assert_eq!(g.mundo.bloco(p(1, 4, 0)), 0); passa(&mut g, 200); assert_eq!((g.mundo.bloco(p(3, 4, 0)), g.mundo.bloco(p(4, 4, 0))), (e(LAVA_CORRE, 6), 0), "lava anda três");
        g.mundo.poe(p(0, 4, 1), e(AGUA, 0)); passa(&mut g, 4); assert_eq!(id(g.mundo.bloco(p(0, 4, 0))), OBSIDIANA);
    }
    #[test]
    fn fogo_espalha_apaga_e_netherrack_segura() {
        let mut g = plano(); g.jogador.pos = [30.5, 4.0, 30.5]; g.mundo.poe(p(0, 4, 0), e(FOGO, 0)); g.mundo.poe(p(10, 3, 0), e(NETHERRACK, 0)); g.mundo.poe(p(10, 4, 0), e(FOGO, 0)); for x in -10..-4 { for y in 4..7 { g.mundo.poe(p(x, y, 0), e(LA, 0)); } } g.mundo.poe(p(-4, 4, 0), e(FOGO, 0)); passa(&mut g, 4000);
        assert_eq!((g.mundo.bloco(p(0, 4, 0)), id(g.mundo.bloco(p(10, 4, 0)))), (0, FOGO)); let mut n = 0; for x in -10..-4 { for y in 4..7 { n += i32::from(id(g.mundo.bloco(p(x, y, 0))) == LA); } } assert!(n < 18);
    }
}
