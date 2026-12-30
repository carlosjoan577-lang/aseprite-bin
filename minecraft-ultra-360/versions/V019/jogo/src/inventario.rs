//! O que o jogador carrega, telas de baú, bancada e fornalha, e as regras de clique da 1.12.2. As posições são as do Java.
use crate::{blocos::Registro, criativo::{self, Catalogo}, itens::*};
use alloc::{collections::BTreeMap, vec, vec::Vec};
pub type Lugar3 = (i32, i32, i32);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Janela { Mochila, Bancada, Fornalha(Lugar3), Bau(Lugar3), Ejetor(Lugar3), Funil(Lugar3), /// Com a aba aberta
    Criativo(u8) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vaga { Mochila(usize), Armadura(usize), /// Mão esquerda
    Segunda, Grade(usize), Sai, Cont(usize), /// Lugar da grade do criativo, tecla da busca e a vaga que apaga
    Cat(usize), Tecla(usize), Lixo }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cont { pub v: Vec<Pilha>, pub queima: u16, pub total: u16, pub assa: u16, pub xp: f32 }
pub struct Posse { pub itens: Itens, pub inv: [Pilha; 36], pub armadura: [Pilha; 4], pub segunda: Pilha, pub grade: [Pilha; 9], pub mao: Pilha, pub janela: Option<Janela>, pub cont: BTreeMap<Lugar3, Cont>, pub xp: f32, pub cat: Catalogo }
impl Janela {
    pub fn tamanho(self) -> (i32, i32) { if matches!(self, Self::Criativo(_)) { return (195, 136); } (176, match self { Self::Bau(_) => 168, Self::Funil(_) => 133, _ => 166 }) }
    pub fn lado(self) -> usize { if self == Self::Bancada { 3 } else { 2 } }
    /// O recipiente que esta janela mostra e quantas vagas tem.
    pub fn lugar(self) -> Option<(Lugar3, usize)> { match self { Self::Fornalha(p) => Some((p, 3)), Self::Funil(p) => Some((p, 5)), Self::Ejetor(p) => Some((p, 9)), Self::Bau(p) => Some((p, 27)), _ => None } }
    /// A vaga da barra em que o cursor começa.
    pub fn comeco(self, barra: usize) -> usize { self.vagas().iter().position(|v| v.0 == Vaga::Mochila(barra)).unwrap_or(0) }
    /// Vagas com a posição dentro da janela, em pontos do Java.
    pub fn vagas(self) -> Vec<(Vaga, i32, i32)> {
        if let Self::Criativo(a) = self { return criativo::vagas(a); } let mut v = Vec::new(); let mut y0 = 84;
        match self {
            Self::Mochila => { for i in 0..4 { v.push((Vaga::Armadura(i), 8, 8 + 18 * i as i32)); } v.push((Vaga::Segunda, 77, 62)); for i in 0..4 { v.push((Vaga::Grade(i), 98 + 18 * (i as i32 % 2), 18 + 18 * (i as i32 / 2))); } v.push((Vaga::Sai, 154, 28)); }
            Self::Criativo(_) => {}
            Self::Bancada => { for i in 0..9 { v.push((Vaga::Grade(i), 30 + 18 * (i as i32 % 3), 17 + 18 * (i as i32 / 3))); } v.push((Vaga::Sai, 124, 35)); }
            Self::Fornalha(_) => for (i, (x, y)) in [(56, 17), (56, 53), (116, 35)].into_iter().enumerate() { v.push((Vaga::Cont(i), x, y)); },
            Self::Ejetor(_) => for i in 0..9 { v.push((Vaga::Cont(i), 62 + 18 * (i as i32 % 3), 17 + 18 * (i as i32 / 3))); }, Self::Funil(_) => { y0 = 51; for i in 0..5 { v.push((Vaga::Cont(i), 44 + 18 * i as i32, 20)); } }
            Self::Bau(_) => { y0 = 85; for i in 0..27 { v.push((Vaga::Cont(i), 8 + 18 * (i as i32 % 9), 18 + 18 * (i as i32 / 9))); } }
        }
        for i in 0..36 { let (c, l) = (i as i32 % 9, i as i32 / 9); v.push((Vaga::Mochila(i), 8 + 18 * c, if l == 0 { y0 + 58 } else { y0 + 18 * (l - 1) })); } v
    }
}
impl Posse {
    pub fn nova() -> Self { Self { itens: Itens::novo(), inv: [NADA; 36], armadura: [NADA; 4], segunda: NADA, grade: [NADA; 9], mao: NADA, janela: None, cont: BTreeMap::new(), xp: 0.0, cat: Catalogo::default() } }
    /// Põe na mochila, primeiro onde já tem igual. Devolve o que não coube.
    pub fn guarda(&mut self, i: Pilha) -> Pilha { let ordem: Vec<usize> = (0..36).collect(); Self::junta(&mut self.inv, &ordem, i, self.itens.max(i)) }
    pub fn junta(v: &mut [Pilha], ordem: &[usize], mut i: Pilha, max: u8) -> Pilha {
        for livre in [false, true] { for n in ordem { if i.vazia() { return NADA; } let q = &mut v[*n]; if if livre { q.vazia() } else { q.igual(i) } { let k = i.n.min(max.saturating_sub(q.n)); *q = i.com(q.n + k); if k > 0 { i = i.com(i.n - k); } } } } i
    }
    pub fn ve(&self, v: Vaga) -> Pilha {
        match v { Vaga::Mochila(i) => self.inv[i], Vaga::Armadura(i) => self.armadura[i], Vaga::Segunda => self.segunda, Vaga::Grade(i) => self.grade[i], Vaga::Sai => self.janela.map_or(NADA, |j| self.itens.monta(&self.grade, j.lado())), Vaga::Cont(i) => self.aberto().and_then(|c| c.v.get(i).copied()).unwrap_or(NADA), Vaga::Cat(n) => self.cat.ve(n), Vaga::Tecla(_) | Vaga::Lixo => NADA }
    }
    pub fn aberto(&self) -> Option<&Cont> { self.cont.get(&self.janela?.lugar()?.0) }
    fn poe(&mut self, v: Vaga, i: Pilha) {
        match v { Vaga::Mochila(n) => self.inv[n] = i, Vaga::Armadura(n) => self.armadura[n] = i, Vaga::Segunda => self.segunda = i, Vaga::Grade(n) => self.grade[n] = i, Vaga::Sai | Vaga::Cat(_) | Vaga::Tecla(_) | Vaga::Lixo => {} Vaga::Cont(n) => if let Some((p, _)) = self.janela.and_then(Janela::lugar) && let Some(q) = self.cont.get_mut(&p).and_then(|c| c.v.get_mut(n)) { *q = i; } }
    }
    fn aceita(&self, v: Vaga, i: Pilha) -> bool { match v { Vaga::Sai => false, Vaga::Armadura(n) => matches!(self.itens.uso(i), Uso::Arma(l, _, _) if l as usize == n), Vaga::Cont(2) if matches!(self.janela, Some(Janela::Fornalha(_))) => false, _ => true } }
    fn gasta_grade(&mut self) { for g in &mut self.grade { if g.id == 335 { *g = p(325, 0, 1); } else { g.tira(1); } } }
    fn recebe_xp(&mut self, v: Vaga) { if v == Vaga::Cont(2) && let Some(Janela::Fornalha(p)) = self.janela && let Some(c) = self.cont.get_mut(&p) { self.xp += core::mem::take(&mut c.xp); } }
    /// Clique esquerdo (pega ou põe tudo) ou direito (metade ou um).
    pub fn clica(&mut self, v: Vaga, direito: bool) {
        match v { Vaga::Tecla(n) => { self.cat.tecla(n); return; } Vaga::Lixo => { self.mao = NADA; return; } _ => {} } let (q, mao) = (self.ve(v), self.mao);
        if let Vaga::Cat(_) = v { let m = self.itens.max(q); self.mao = if mao.vazia() { q.com(if q.vazia() { 0 } else if direito { m } else { 1 }) } else if mao.igual(q) { mao.com(if direito { mao.n - 1 } else { (mao.n + 1).min(m) }) } else { NADA }; return; }
        if v == Vaga::Sai { if !q.vazia() && (mao.vazia() || mao.igual(q) && mao.n + q.n <= self.itens.max(q)) { self.mao = q.com(mao.n + q.n); self.gasta_grade(); } return; }
        if matches!(v, Vaga::Armadura(_)) && q.nivel(crate::extras::PRISAO) > 0 && !matches!(self.janela, Some(Janela::Criativo(_))) { return; }
        let aceita = self.aceita(v, mao); let max = if matches!(v, Vaga::Armadura(_)) { 1 } else { self.itens.max(mao) };
        if mao.vazia() { let mut q = q; self.mao = q.tira(if direito { q.n.div_ceil(2) } else { q.n }); if !self.mao.vazia() { self.recebe_xp(v); } self.poe(v, q); }
        else if !aceita { if q.igual(mao) && mao.n + q.n <= self.itens.max(mao) { self.mao.n += q.n; self.poe(v, NADA); self.recebe_xp(v); } }
        else if q.vazia() || q.igual(mao) { let k = (if direito { 1 } else { mao.n }).min(max.saturating_sub(q.n)); self.mao.tira(k); if k > 0 { self.poe(v, mao.com(q.n + k)); } }
        else if mao.n <= max { self.poe(v, mao); self.mao = q; }
    }
    /// Manda para o outro lado da janela, como o Shift + clique.
    pub fn manda(&mut self, v: Vaga) {
        let Some(j) = self.janela else { return };
        if v == Vaga::Sai { for _ in 0..64 { let q = self.ve(v); if q.vazia() { break; } let antes = self.inv; if !self.guarda(q).vazia() { self.inv = antes; break; } self.gasta_grade(); } return; }
        if v == Vaga::Lixo { self.inv = [NADA; 36]; self.armadura = [NADA; 4]; self.segunda = NADA; self.mao = NADA; return; } if let Vaga::Tecla(n) = v { self.cat.tecla(n); return; }
        // do catálogo vai uma pilha cheia para a barra; nas outras abas, mandar da barra apaga
        if let (Vaga::Cat(_), i) = (v, self.ve(v)) { if !i.vazia() { let n = (0..9).find(|n| self.inv[*n].vazia()).unwrap_or(8); self.inv[n] = i.com(self.itens.max(i)); } return; } if let (Vaga::Mochila(_), Janela::Criativo(a)) = (v, j) && a != criativo::SOBREVIVENCIA { self.poe(v, NADA); return; }
        let i = self.ve(v); if i.vazia() { return; } let max = self.itens.max(i); let mochila: Vec<usize> = (9..36).chain(0..9).collect();
        if matches!(v, Vaga::Armadura(_)) && i.nivel(crate::extras::PRISAO) > 0 && !matches!(j, Janela::Criativo(_)) { return; }
        let resta = match (v, j) {
            (Vaga::Mochila(_), Janela::Bau(p) | Janela::Ejetor(p) | Janela::Funil(p)) => { let k = j.lugar().map_or(27, |l| l.1); let c = self.cont.entry(p).or_insert_with(|| Cont { v: vec![NADA; k], ..Default::default() }); let o: Vec<usize> = (0..c.v.len()).collect(); Self::junta(&mut c.v, &o, i, max) }
            (Vaga::Mochila(_), Janela::Fornalha(p)) if assa(i).is_some() || queima(i) > 0 => { let Some(c) = self.cont.get_mut(&p) else { return }; Self::junta(&mut c.v, if assa(i).is_some() { &[0] } else { &[1] }, i, max) }
            (Vaga::Mochila(n), _) => if let Uso::Arma(l, _, _) = self.itens.uso(i) && matches!(j, Janela::Mochila | Janela::Criativo(_)) && self.armadura[l as usize].vazia() { self.armadura[l as usize] = i; NADA } else { let o: Vec<usize> = if n < 9 { (9..36).collect() } else { (0..9).collect() }; self.inv[n] = NADA; Self::junta(&mut self.inv, &o, i, max) },
            _ => { self.recebe_xp(v); Self::junta(&mut self.inv, &mochila, i, max) }
        };
        self.poe(v, resta);
    }
    pub fn abre_criativo(&mut self, r: &Registro) { self.cat.monta(&self.itens, r); self.abre(Janela::Criativo(self.cat.aba)); }
    pub fn troca_aba(&mut self, aba: u8) { self.cat.vai(aba); self.janela = Some(Janela::Criativo(self.cat.aba)); }
    pub fn abre(&mut self, j: Janela) { let _ = self.fecha(); if let Some((p, n)) = j.lugar() { self.cont.entry(p).or_insert_with(|| Cont { v: vec![NADA; n], ..Default::default() }); } self.janela = Some(j); }
    /// Fecha a janela; o que estava na grade ou na mão volta. Devolve o que não coube.
    pub fn fecha(&mut self) -> Vec<Pilha> { self.janela = None; let mut v: Vec<Pilha> = core::mem::replace(&mut self.grade, [NADA; 9]).to_vec(); v.push(core::mem::take(&mut self.mao)); v.into_iter().map(|i| self.guarda(i)).filter(|i| !i.vazia()).collect() }
    /// Um tick das fornalhas; `de` diz qual bloco está ali. O alto-forno só derrete minério e o defumador só cozinha comida, os dois na metade do tempo. Devolve as que acenderam ou apagaram.
    pub fn fornalhas(&mut self, de: impl Fn(Lugar3) -> u16) -> Vec<(Lugar3, bool)> {
        let mut m = Vec::new();
        for (l, c) in self.cont.iter_mut().filter(|c| c.1.v.len() == 3) {
            let bloco = de(*l); let rapida = matches!(bloco, 587..=590); let k = if rapida { 2 } else { 1 }; let antes = c.queima > 0; c.queima = c.queima.saturating_sub(k);
            let sai = assa(c.v[0]).filter(|(s, _)| !c.v[0].vazia() && match bloco { 587 | 588 => matches!(s.id, 263..=266 | 388 | 331 | 406 | 452 | 459 | 464) && !matches!(c.v[0].id, 17 | 162) && !(s.id == 263 && s.dano == 1) || s.id == 351 && s.dano == 4, 589 | 590 => matches!(s.id, 320 | 350 | 364 | 366 | 393 | 412 | 424 | 463), _ => true }).filter(|(s, _)| c.v[2].vazia() || c.v[2].igual(*s) && c.v[2].n < 64);
            if let Some((s, xp)) = sai {
                if c.queima == 0 { let q = queima(c.v[1]); if q > 0 { c.queima = q; c.total = q; if c.v[1].id == 327 { c.v[1] = p(325, 0, 1); } else { c.v[1].tira(1); } } }
                if c.queima > 0 { c.assa += k; if c.assa >= 200 { c.assa = 0; c.v[0].tira(1); c.v[2] = s.com(c.v[2].n + 1); c.xp += xp; } } else { c.assa = c.assa.saturating_sub(2); }
            } else { c.assa = 0; }
            if antes != (c.queima > 0) { m.push((*l, c.queima > 0)); }
        } m
    }
    /// Dureza e firmeza da armadura: diamante 2 por peça; netherita 3, e cada peça segura um décimo do empurrão.
    pub fn dureza(&self) -> f32 { self.armadura.iter().map(|a| match a.id { 310..=313 => 2.0, 473..=476 => 3.0, _ => 0.0 }).sum() }
    pub fn firmeza(&self) -> f64 { self.armadura.iter().filter(|a| matches!(a.id, 473..=476)).count() as f64 * 0.1 }
    pub fn pontos(&self) -> u8 { self.armadura.iter().map(|a| if let Uso::Arma(_, p, _) = self.itens.uso(*a) { p } else { 0 }).sum() }
}
/// A vaga seguinte na direção apertada: a mais perto, com preferência pela mesma linha ou coluna.
pub fn anda(v: &[(Vaga, i32, i32)], de: usize, dx: i32, dy: i32) -> usize {
    let (x, y) = (v[de].1, v[de].2);
    v.iter().enumerate().filter(|(_, q)| (q.1 - x) * dx + (q.2 - y) * dy > 4).min_by_key(|(_, q)| { let (a, b) = ((q.1 - x).abs(), (q.2 - y).abs()); if dx != 0 { a + b * 4 } else { b + a * 4 } }).map_or(de, |q| q.0)
}
#[cfg(test)]
mod testes {
    use super::*; use crate::blocos::*;
    #[test]
    fn cliques_do_java() {
        let mut s = Posse::nova(); s.abre(Janela::Mochila); assert_eq!(s.guarda(p(17, 0, 64)), NADA); assert_eq!(s.guarda(p(17, 0, 10)), NADA); assert_eq!((s.inv[0].n, s.inv[1].n), (64, 10));
        s.clica(Vaga::Mochila(1), true); assert_eq!((s.mao.n, s.inv[1].n), (5, 5)); s.clica(Vaga::Grade(0), true); assert_eq!((s.mao.n, s.grade[0].n), (4, 1)); s.clica(Vaga::Mochila(1), false); assert_eq!((s.mao, s.inv[1].n), (NADA, 9));
        assert_eq!(s.ve(Vaga::Sai), p(5, 0, 4)); s.clica(Vaga::Sai, false); assert_eq!((s.mao, s.grade[0]), (p(5, 0, 4), NADA)); s.clica(Vaga::Mochila(0), false); assert_eq!((s.mao.id, s.inv[0].id), (17, 5));
        s.clica(Vaga::Armadura(0), false); assert_eq!(s.mao.id, 17, "tronco não é capacete"); assert!(s.fecha().is_empty()); assert_eq!(s.inv.iter().filter(|i| i.id == 17).map(|i| u32::from(i.n)).sum::<u32>(), 73);
    }
    #[test]
    fn mandar_montar_tudo_e_nada_se_perde() {
        let mut s = Posse::nova(); s.abre(Janela::Bancada); s.grade[0] = p(17, 1, 20); s.manda(Vaga::Sai); assert_eq!(s.inv.iter().map(|i| u32::from(i.n)).sum::<u32>(), 80); assert_eq!(s.grade[0], NADA);
        s.inv = [p(1, 0, 64); 36]; s.grade[0] = p(17, 1, 20); s.manda(Vaga::Sai); assert_eq!(s.grade[0].n, 20, "sem lugar não gasta"); assert_eq!(s.fecha(), [p(17, 1, 20)]);
        s.inv = [NADA; 36]; s.inv[4] = p(306, 0, 1); s.abre(Janela::Mochila); s.manda(Vaga::Mochila(4)); assert_eq!((s.armadura[0].id, s.pontos()), (306, 2)); s.manda(Vaga::Armadura(0)); assert_eq!(s.inv[9].id, 306);
        let mut r = 9u32; let total = |s: &Posse| s.inv.iter().chain(&s.grade).chain(&s.armadura).chain([&s.mao]).chain(&s.cont[&(0, 0, 0)].v).map(|i| u32::from(i.n)).sum::<u32>(); let mut s = Posse::nova(); s.abre(Janela::Bau((0, 0, 0))); for i in 0..20 { s.inv[i] = p(1 + i as u16 % 5, 0, 30); } let t = total(&s); let v = Janela::Bau((0, 0, 0)).vagas();
        for _ in 0..20_000 { r = r.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); let q = v[(r >> 8) as usize % v.len()].0; if r >> 30 == 0 { s.manda(q); } else { s.clica(q, r >> 29 & 1 == 0); } assert_eq!(total(&s), t); }
    }
    #[test]
    fn fornalha_assa_em_dez_segundos() {
        let l = (1, 2, 3); let mut s = Posse::nova(); s.abre(Janela::Fornalha(l)); s.inv[0] = p(MIN_FERRO, 0, 10); s.inv[1] = p(263, 0, 2); s.manda(Vaga::Mochila(0)); s.manda(Vaga::Mochila(1)); assert_eq!(s.fornalhas(|_| 61), [(l, true)]);
        for _ in 0..199 { s.fornalhas(|_| 61); } assert_eq!(s.cont[&l].v[2], p(265, 0, 1)); for _ in 0..2000 { s.fornalhas(|_| 61); } assert_eq!(s.cont[&l].v, [NADA, NADA, p(265, 0, 10)]); s.clica(Vaga::Cont(2), false); assert_eq!(s.mao.n, 10); assert!((s.xp - 7.0).abs() < 0.01);
    }
    #[test]
    fn direcional_chega_em_todas_as_vagas() {
        for j in [Janela::Mochila, Janela::Bancada, Janela::Fornalha((0, 0, 0)), Janela::Bau((0, 0, 0)), Janela::Ejetor((0, 0, 0)), Janela::Funil((0, 0, 0)), Janela::Criativo(0), Janela::Criativo(5), Janela::Criativo(10)] { let v = j.vagas(); let mut ja = vec![false; v.len()]; let mut f = vec![j.comeco(0)]; while let Some(i) = f.pop() { if core::mem::replace(&mut ja[i], true) { continue; } for (x, y) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { f.push(anda(&v, i, x, y)); } } assert!(ja.iter().all(|j| *j), "{j:?}"); }
    }
}
