//! Escudo, encantamentos vestidos e o que eles mudam no dano, no desgaste e no que os blocos soltam.
use crate::{bichos::{Tipo, bloco_em}, blocos::*, extras::{*, FIO, FOGO}, ia, itens::{self, NADA, Pilha, Uso, p as pilha}, jogador::Poder, jogo::Jogo, mundo::BlockPos, vida::Causa};
use alloc::{vec, vec::Vec};
impl Pilha { pub fn encantado_com(self, n: u8) -> bool { self.nivel(n) > 0 } }
/// Dano a mais da arma contra esta criatura.
pub fn extra_no(i: Pilha, t: Tipo) -> f32 { let n = |k| f32::from(i.nivel(k)); (if n(FIO) > 0.0 { 0.5 * n(FIO) + 0.5 } else { 0.0 }) + if ia::morto_vivo(t) { 2.5 * n(CASTIGO) } else { 0.0 } + if ia::inseto(t) { 2.5 * n(INSETOS) } else { 0.0 } }
/// Blocos que o Toque Suave tira inteiros e que sem ele soltam outra coisa.
fn inteiro(i: u16) -> bool { matches!(i, GRAMA | 110 | 559 | 560 | MIN_CARVAO | MIN_FERRO | MIN_OURO | MIN_DIAMANTE | MIN_ESMERALDA | MIN_LAPIS | MIN_REDSTONE | 74 | 153 | 534..=542 | 544 | GELO | 174 | 526 | VIDRO | VIDRO_COR | 102 | 160 | FOLHAS | FOLHAS2 | CEREJA_FOLHAS | 767..=773 | LUMINOSA | MELANCIA | ARGILA | CASCALHO | BLOCO_NEVE | ESTANTE | 99 | 100 | ARDOSIA | 570 | 596 | 806 | 807 | 813..=817 | 744..=753 | 611 | 898 | 899 | 543 | TEIA | 599 | 130) }
/// O que o bloco solta contando Toque Suave e Fortuna.
pub fn queda(b: &Bloco, s: Estado, f: (Ferramenta, u8), (seda, sorte): (bool, u32), r: &mut impl FnMut(u32) -> u32) -> Vec<Pilha> {
    let i = id(s); if seda && itens::colhe(b, f) { if i == PEDRA && meta(s) == 0 { return vec![pilha(PEDRA, 0, 1)]; } if inteiro(i) { return vec![pilha(if i == 74 { MIN_REDSTONE } else if i == VIDRO_COR || i == 160 || i == FOLHAS || i == FOLHAS2 { i } else { i }, match i { VIDRO_COR | 160 => meta(s), FOLHAS => meta(s) & 3, FOLHAS2 => meta(s) & 1, _ => 0 }, 1)]; } }
    let mut v = itens::queda(b, s, f, r); if sorte == 0 { return v; }
    match i {
        // minério: vezes 1 com peso 2 e vezes 2 até n+1 com peso 1 cada
        MIN_CARVAO | MIN_DIAMANTE | MIN_ESMERALDA | MIN_LAPIS | MIN_FERRO | MIN_OURO | 534..=538 | 540..=542 | 544 | 153 => { let k = r(sorte + 2).max(1); for q in &mut v { q.n = (u32::from(q.n) * k).min(64) as u8; } }
        MIN_REDSTONE | 74 | 539 => for q in &mut v { q.n += r(sorte + 1) as u8; }, LUMINOSA => for q in &mut v { q.n = (q.n + r(sorte + 1) as u8).min(4); }, MELANCIA => for q in &mut v { q.n = (q.n + r(sorte + 1) as u8).min(9); },
        TRIGO | 141 | 142 | 207 if meta(s) >= if i == 207 { 3 } else { 7 } => { let k = (0..sorte).filter(|_| r(7) < 4).count() as u8; let q = match i { TRIGO => 295, 141 => 391, 142 => 392, _ => 435 }; if let Some(a) = v.iter_mut().find(|a| a.id == q) { a.n += k; } else if k > 0 { v.push(pilha(q, 0, k)); } }
        115 if meta(s) >= 3 => for q in &mut v { q.n += r(sorte + 1) as u8; }, CASCALHO => if sorte >= 3 || r([10, 7, 4][sorte as usize]) == 0 { v = vec![pilha(318, 0, 1)]; },
        _ => {}
    } v
}
impl Jogo {
    /// Soma do nível de um encantamento nas quatro peças vestidas.
    pub fn veste(&self, n: u8) -> u8 { self.posse.armadura.iter().map(|i| i.nivel(n)).sum() }
    /// Pontos de proteção e fôlego, que `Vida` usa na conta do dano.
    pub fn protege(&mut self) { let v = |n: u8, k: u8| self.veste(n).saturating_mul(k); let p = [v(PROTECAO, 1), v(FOGO, 2), v(EXPLOSAO, 2), v(PROJETIL, 2), v(PENA, 3)]; self.vida.prot = p; self.vida.folego = self.posse.armadura[0].nivel(FOLEGO); }
    pub fn poder_do_corpo(&self) -> Poder { let a = &self.posse.armadura; let n = |i: usize, e| f64::from(a[i].nivel(e)); let s = n(3, ALMAS); Poder { fundo: (n(3, FUNDO_MAR) / 3.0).min(1.0), leve: (0.15 * n(2, LEVE)).min(0.7), almas: if s > 0.0 { 0.405 + 0.105 * (s - 1.0) } else { 0.0 }, ..Default::default() } }
    /// Pega fogo por tantos ticks; Proteção contra Fogo encurta.
    pub fn queima_por(&mut self, ticks: i32) { let k = (1.0 - 0.15 * f32::from(self.veste(FOGO))).max(0.0); self.vida.fogo = self.vida.fogo.max((ticks as f32 * k) as i32); }
    /// O item depois de `n` usos; Inquebrável poupa alguns. Vazio quando quebra.
    pub fn gasto(&mut self, i: Pilha, n: u16) -> Pilha {
        let d = self.posse.itens.dura(i); if d == 0 { return i; } let k = u32::from(i.nivel(DURA)); let roupa = matches!(self.posse.itens.uso(i), Uso::Arma(..));
        let n = if k == 0 { n } else { (0..n).filter(|_| roupa && self.acaso(10) < 6 || self.acaso(k + 1) == 0).count() as u16 }; if i.dano + n >= d { NADA } else { Pilha { dano: i.dano + n, ..i } }
    }
    /// Remendo: cada ponto conserta dois num item sorteado entre os gastos. Devolve o que sobrou.
    pub fn remenda(&mut self, mut xp: u32) -> u32 {
        for _ in 0..6 { let m = self.mao_da_vez(); let v: Vec<usize> = (0..6).filter(|n| { let i = match n { 0 => self.posse.inv[m], 1 => self.posse.segunda, n => self.posse.armadura[n - 2] }; i.dano > 0 && i.encantado_com(REPARO) && self.posse.itens.dura(i) > 0 }).collect(); if xp == 0 || v.is_empty() { break; }
            let n = v[self.acaso(v.len() as u32) as usize]; let i = match n { 0 => &mut self.posse.inv[m], 1 => &mut self.posse.segunda, n => &mut self.posse.armadura[n - 2] }; let k = (xp * 2).min(i.dano.into()); i.dano -= k as u16; xp -= k.div_ceil(2); } xp
    }
    /// Espinhos: 15% por nível em cada peça de devolver de 1 a 5.
    pub fn espinha(&mut self, quem: u32) { for n in 0..4 { let i = self.posse.armadura[n]; let k = u32::from(i.nivel(ESPINHO)); if k > 0 && self.acaso(100) < 15 * k { let dano = 1.0 + self.acaso(5) as f32; self.ia.golpes.push(ia::Golpe { em: quem, dano, de: self.jogador.pos, quem: 0, forca: 0.0, sobe: 0.0 }); self.posse.armadura[n] = self.gasto(i, 2); let q = self.jogador.pos; self.toca_em("espinhos", q, 1.0); } } }
    /// O escudo está valendo e o golpe vem da metade da frente.
    pub fn defende(&self, de: [f64; 3]) -> bool {
        if !self.escudo || self.comendo < 5 || self.vida.morto { return false; } let j = self.jogador.pos; let (x, z) = (de[0] - j[0], de[2] - j[2]); let a = f64::from(self.jogador.yaw).to_radians(); -libm::sin(a) * x + libm::cos(a) * z >= 0.0
    }
    /// Golpe parado: gasta 1 mais o dano inteiro quando ele é de 3 para cima.
    pub fn segurou(&mut self, dano: f32, de: [f64; 3], causa: Causa) -> bool {
        let q = self.jogador.olho(1.0); self.toca_em("escudo", q, 1.0); let _ = (de, causa); if dano >= 3.0 && !self.criativo { let m = self.mao_da_vez(); let i = if self.esquerda { self.posse.segunda } else { self.posse.inv[m] }; let v = self.gasto(i, 1 + dano as u16); if self.esquerda { self.posse.segunda = v; } else { self.posse.inv[m] = v; } if v.vazia() { self.escudo = false; self.comendo = 0; self.toca_em("escudo_quebra", q, 0.8); } } true
    }
    /// Machado: cinco segundos sem escudo.
    pub fn baixa_escudo(&mut self) { self.escudo = false; self.comendo = 0; self.escudo_espera = 100; let q = self.jogador.olho(1.0); self.toca_em("escudo_quebra", q, 0.8); }
    /// Passos Gelados: a água parada em volta dos pés vira gelo que derrete sozinho.
    pub fn congela(&mut self) {
        let n = i32::from(self.posse.armadura[3].nivel(GELADO)); let j = self.jogador; if n == 0 || !j.no_chao || j.pos == j.antes { return; } let r = 2 + n; let c = bloco_em([j.pos[0], j.pos[1] - 0.5, j.pos[2]]);
        for z in -r..=r { for x in -r..=r { if x * x + z * z > r * r { continue; } let p = c.mais([x, 0, z]); if self.mundo.bloco(p) == e(AGUA, 0) && self.mundo.bloco(p.mais([0, 1, 0])) == 0 && !self.ocupado(p) { self.mundo.poe(p, e(GELO_FINO, 0)); let t = 60 + self.acaso(60); self.pede(p, t, 0); } } }
    }
    /// O gelo fino racha aos poucos quando há luz ou falta apoio dos lados.
    pub fn derrete(&mut self, p: BlockPos, m: u16) {
        let perto = DIR.iter().filter(|d| id(self.mundo.bloco(p.mais(**d))) == GELO_FINO).count(); let l = self.mundo.luz(p.mais([0, 1, 0])); let claro = (l >> 4).max(l & 15) > 11 - m as u8; if (self.acaso(3) == 0 || perto < 4) && claro { if m >= 3 { self.mundo.poe(p, e(AGUA, 0)); return; } self.mundo.poe(p, e(GELO_FINO, m + 1)); } let t = 20 + self.acaso(20); self.pede(p, t, 0);
    }
    fn ocupado(&self, p: BlockPos) -> bool { let c = [f64::from(p.x), f64::from(p.y), f64::from(p.z)]; self.bichos.iter().any(|b| { let q = b.caixa(); (0..3).all(|i| q[i] < c[i] + 1.0 && q[i + 3] > c[i]) }) }
}
#[cfg(test)]
mod testes {
    use super::*; use crate::{jogo::Comandos, vida::Vida};
    fn g() -> Jogo { crate::jogo::testes::plano() }
    #[test]
    fn protecao_diminui_quatro_por_cento_por_nivel() {
        let fere = |enc: &[(usize, u8, u8)], c: Causa| { let mut g = g(); for (n, e, k) in enc { g.posse.armadura[*n] = pilha([310, 311, 312, 313][*n], 0, 1).encanta(*e, *k); } g.protege(); let p = g.vida.prot; let mut v = Vida { prot: p, ..Default::default() }; v.fere(10.0, (0, 0.0), false, c); 20.0 - v.vida };
        let todas: Vec<_> = (0..4).map(|n| (n, PROTECAO, 4)).collect(); assert!((fere(&todas, Causa::Golpe) - 3.6).abs() < 0.01); assert!((fere(&todas, Causa::Vazio) - 10.0).abs() < 0.01, "o vazio não respeita"); let q = [(3, PENA, 4), (0, PROTECAO, 4), (1, PROTECAO, 4), (2, PROTECAO, 4)]; assert!((fere(&q, Causa::Queda) - 2.0).abs() < 0.01, "teto de 80%"); assert!((fere(&[(0, FOGO, 4)], Causa::Golpe) - 10.0).abs() < 0.01); assert!((fere(&[(0, FOGO, 4)], Causa::Lava) - 6.8).abs() < 0.01);
    }
    #[test]
    fn escudo_para_o_golpe_da_frente_e_gasta() {
        let mut g = g(); g.nascem = false; g.posse.segunda = pilha(ESCUDO, 0, 1); let c = Comandos { usar: true, ..Default::default() }; g.jogador.pitch = -60.0; for _ in 0..4 { g.tick(&c, 0); } assert!(g.escudo && g.esquerda); let j = g.jogador.pos; let a = f64::from(g.jogador.yaw).to_radians(); let f = [j[0] - libm::sin(a) * 2.0, j[1], j[2] + libm::cos(a) * 2.0]; let t = [2.0 * j[0] - f[0], j[1], 2.0 * j[2] - f[2]];
        assert!(!g.defende(f), "só vale depois de 5 ticks"); g.tick(&c, 0); assert!(g.defende(f) && !g.defende(t)); assert!(g.atinge(6.0, f, Causa::Golpe)); assert_eq!((g.vida.vida, g.posse.segunda.dano), (20.0, 7)); g.atinge(2.0, f, Causa::Golpe); assert_eq!(g.posse.segunda.dano, 7, "golpe fraco não gasta"); g.atinge(4.0, t, Causa::Golpe); assert_eq!(g.vida.vida, 16.0);
        g.baixa_escudo(); for _ in 0..99 { g.tick(&c, 0); assert!(!g.escudo); } for _ in 0..3 { g.tick(&c, 0); } assert!(g.escudo); g.tick(&Comandos::default(), 0); assert!(!g.escudo && g.comendo == 0);
    }
    #[test]
    fn toque_suave_e_fortuna() {
        let r = Registro::novo(); let f = (Ferramenta::Picareta, 4); let q = |b: u16, enc, k: u32| queda(r.de(e(b, 0)), e(b, 0), f, enc, &mut |n| k % n.max(1)); assert_eq!(q(PEDRA, (true, 0), 0), [pilha(PEDRA, 0, 1)]); assert_eq!(q(MIN_DIAMANTE, (true, 0), 0), [pilha(MIN_DIAMANTE, 0, 1)]); assert_eq!(q(MIN_DIAMANTE, (false, 3), 4)[0].n, 4); assert_eq!(q(MIN_DIAMANTE, (false, 3), 0)[0].n, 1); assert_eq!(q(VIDRO, (false, 0), 0), []); assert_eq!(q(VIDRO, (true, 0), 0).len(), 1); assert_eq!(q(CASCALHO, (false, 3), 5)[0].id, 318);
        for b in (0..FIM_BLOCOS).filter(|b| inteiro(*b) && !r.de(e(*b, 0)).nome.is_empty()) { let v = queda(r.de(e(b, 0)), e(b, 0), (r.de(e(b, 0)).ferramenta, 9), (true, 0), &mut |_| 0); assert!(crate::itens::Itens::novo().uso(v[0]) != Uso::Nada, "{b}"); }
    }
    #[test]
    fn inquebravel_e_remendo() {
        let mut g = g(); let a = pilha(278, 0, 1).encanta(DURA, 3); let n: u16 = (0..4000).map(|_| g.gasto(a, 1).dano).sum(); assert!((800..1200).contains(&n), "{n}"); let b = pilha(310, 0, 1).encanta(DURA, 3); let n: u16 = (0..4000).map(|_| g.gasto(b, 1).dano).sum(); assert!((2600..3000).contains(&n), "{n}");
        g.posse.inv[0] = Pilha { dano: 7, ..pilha(276, 0, 1).encanta(REPARO, 1) }; assert_eq!((g.remenda(10), g.posse.inv[0].dano), (6, 0));
    }
    #[test]
    fn espada_encantada_bate_mais() { let i = pilha(276, 0, 1).encanta(FIO, 5); assert_eq!(extra_no(i, Tipo::Vaca), 3.0); let i = pilha(276, 0, 1).encanta(CASTIGO, 5); assert_eq!((extra_no(i, Tipo::Zumbi), extra_no(i, Tipo::Vaca), extra_no(pilha(276, 0, 1).encanta(INSETOS, 2), Tipo::Aranha)), (12.5, 0.0, 5.0)); }
    #[test]
    fn passos_gelados_congelam_e_o_gelo_derrete() {
        let mut g = g(); g.nascem = false; let c = bloco_em(g.jogador.pos).mais([0, -1, 0]); for z in -5..=5 { for x in 1..=6 { g.mundo.poe(c.mais([x, 0, z]), e(AGUA, 0)); } } g.posse.armadura[3] = pilha(313, 0, 1).encanta(GELADO, 2); g.jogador.no_chao = true; g.jogador.antes = [0.0; 3]; g.congela(); assert_eq!(id(g.mundo.bloco(c.mais([1, 0, 0]))), GELO_FINO); assert_eq!(id(g.mundo.bloco(c.mais([5, 0, 0]))), AGUA);
        g.posse.armadura[3] = NADA; let k = Comandos::default(); for _ in 0..900 { g.tick(&k, 0); } assert_eq!(id(g.mundo.bloco(c.mais([1, 0, 0]))), AGUA);
    }
}
