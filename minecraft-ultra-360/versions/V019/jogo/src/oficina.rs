//! Trabalho fora da linha principal: gerar chunks, iluminar por dentro, montar malhas e fazer peças do terreno distante.
//! A linha principal só pede e recebe. Tudo o que uma tarefa usa vai junto com ela; nada do mundo é dividido entre as linhas.
//! Sem linhas de trabalho (testes, ou se o Xbox não as criar) o jogo continua fazendo tudo na principal.
use crate::{blocos::Estado, gerador::{Gerador, PARTES}, longe::{Cores, Obra, Pronta}, malha::{Perto, Saida}, mundo::{BlockPos, Chunk, Mundo, FUNDO}};
use alloc::{boxed::Box, collections::{BTreeMap, VecDeque}, sync::Arc};
use core::{cell::UnsafeCell, sync::atomic::{AtomicBool, AtomicU32, Ordering}};
pub type Mudancas = BTreeMap<(i32, i32), BTreeMap<u32, Estado>>;
pub enum Tarefa {
    Chunk { semente: i64, c: (i32, i32), muda: Mudancas },
    Malha { s: (i32, i32, i32), perto: Box<Perto>, saida: Box<Saida> },
    Longe { semente: i64, obra: Box<Obra>, muda: Mudancas, cores: Arc<Cores> },
}
pub enum Feito { Chunk(Box<Chunk>), Malha { s: (i32, i32, i32), abre: [u8; 6], perto: Box<Perto>, saida: Box<Saida> }, Longe(Box<Obra>, Box<Pronta>) }
/// O que cada linha de trabalho guarda para si.
pub struct Oficio { mundo: Mundo, ger: Option<Gerador>, /// A lista de blocos já tem os do mod
    mod_: bool }
impl Default for Oficio { fn default() -> Self { Self::novo() } }
impl Oficio {
    pub fn novo() -> Self { Self { mundo: Mundo::novo(0), ger: None, mod_: crate::fnaf::fnaf().is_some() } }
    pub fn faz(&mut self, t: Tarefa) -> Feito {
        // o mod pode ser ligado ou desligado depois que a linha nasceu
        let com = crate::fnaf::fnaf().is_some(); if com != self.mod_ { self.mod_ = com; self.mundo.reg = crate::blocos::Registro::novo(); }
        if let Tarefa::Chunk { semente, .. } | Tarefa::Longe { semente, .. } = &t && self.ger.as_ref().is_none_or(|g| g.semente != *semente) { self.ger = None; self.ger = Some(Gerador::novo(*semente)); }
        match t {
            Tarefa::Malha { s, mut perto, mut saida } => { let r = &self.mundo.reg; let abre = perto.passagens(r); perto.monta(r, BlockPos { x: s.0 * 16, y: s.1 * 16 + FUNDO, z: s.2 * 16 }, &mut saida); Feito::Malha { s, abre, perto, saida } }
            Tarefa::Chunk { c, muda, .. } => { let g = self.ger.as_ref().unwrap(); let mut q = g.chao(c.0, c.1); for n in 1..PARTES { g.parte(&mut q, n); } self.mundo.mudancas = muda; let q = self.mundo.sozinho(q); self.mundo.mudancas.clear(); Feito::Chunk(q) }
            Tarefa::Longe { mut obra, muda, cores, .. } => { let g = self.ger.as_ref().unwrap(); while !obra.mede(g) {} self.mundo.mudancas = muda; obra.pinta(&self.mundo, g, &cores); self.mundo.mudancas.clear(); let s = obra.monta(); Feito::Longe(obra, Box::new(s)) }
        }
    }
}
/// Quantas tarefas de cada tipo podem estar pedidas ao mesmo tempo.
pub const CHUNKS: u32 = 4; pub const MALHAS: u32 = 10; pub const LONGES: u32 = 2;
struct Filas { malhas: VecDeque<(u32, Tarefa)>, chunks: VecDeque<(u32, Tarefa)>, longe: VecDeque<(u32, Tarefa)>, feitos: VecDeque<(u32, Feito)>, usados: VecDeque<(Box<Perto>, Box<Saida>)> }
/// As filas entre a linha principal e as de trabalho. A trava só cobre pôr e tirar da fila.
pub struct Oficina { trava: AtomicBool, filas: UnsafeCell<Filas>, linhas: AtomicU32, /// Muda a cada mundo: o que chega de um mundo antigo é jogado fora
    vez: AtomicU32, conta: [AtomicU32; 3], /// Tempo de trabalho somado, em µs, para o registro
    pub gasto: AtomicU32 }
unsafe impl Sync for Oficina {} // `filas` só é tocada com a trava
unsafe impl Send for Oficina {}
impl Default for Oficina { fn default() -> Self { Self::nova() } }
impl Oficina {
    pub fn nova() -> Self { let v = || VecDeque::with_capacity(32); Self { trava: AtomicBool::new(false), filas: UnsafeCell::new(Filas { malhas: v(), chunks: v(), longe: v(), feitos: VecDeque::with_capacity(32), usados: VecDeque::with_capacity(32) }), linhas: AtomicU32::new(0), vez: AtomicU32::new(0), conta: [const { AtomicU32::new(0) }; 3], gasto: AtomicU32::new(0) } }
    fn com<T>(&self, f: impl FnOnce(&mut Filas) -> T) -> T {
        while self.trava.compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() { core::hint::spin_loop(); }
        let r = f(unsafe { &mut *self.filas.get() }); self.trava.store(false, Ordering::Release); r
    }
    /// Uma linha de trabalho começou.
    pub fn entra(&self) -> u32 { self.linhas.fetch_add(1, Ordering::AcqRel) }
    pub fn aberta(&self) -> bool { self.linhas.load(Ordering::Acquire) > 0 }
    /// Ainda cabe um pedido deste tipo: 0 chunk, 1 malha, 2 terreno distante.
    pub fn cabe(&self, tipo: usize) -> bool { self.conta[tipo].load(Ordering::Relaxed) < [CHUNKS, MALHAS, LONGES][tipo] }
    pub fn parada(&self) -> bool { self.conta.iter().all(|c| c.load(Ordering::Relaxed) == 0) }
    pub fn andando(&self, tipo: usize) -> u32 { self.conta[tipo].load(Ordering::Relaxed) }
    /// `ja` passa na frente das outras da mesma fila.
    pub fn pede(&self, t: Tarefa, ja: bool) {
        let v = self.vez.load(Ordering::Relaxed); let n = match t { Tarefa::Chunk { .. } => 0, Tarefa::Malha { .. } => 1, Tarefa::Longe { .. } => 2 }; self.conta[n].fetch_add(1, Ordering::Relaxed);
        self.com(|f| { let q = [&mut f.chunks, &mut f.malhas, &mut f.longe]; let q = q.into_iter().nth(n).unwrap(); if ja { q.push_front((v, t)); } else { q.push_back((v, t)); } });
    }
    /// A próxima tarefa. Malhas primeiro; a segunda linha prefere o terreno distante aos chunks, para os dois andarem juntos.
    pub fn pega(&self, linha: u32) -> Option<(u32, Tarefa)> { self.com(|f| f.malhas.pop_front().or_else(|| if linha == 1 { f.longe.pop_front().or_else(|| f.chunks.pop_front()) } else { f.chunks.pop_front().or_else(|| f.longe.pop_front()) })) }
    pub fn entrega(&self, vez: u32, r: Feito) { self.com(|f| f.feitos.push_back((vez, r))); }
    /// Tira um resultado pronto deste tipo. Os de outro mundo somem aqui.
    pub fn recebe(&self, tipo: usize) -> Option<Feito> {
        loop {
            let v = self.vez.load(Ordering::Relaxed);
            let (q, r) = self.com(|f| { let i = f.feitos.iter().position(|(q, r)| *q != v || tipo == match r { Feito::Chunk(_) => 0, Feito::Malha { .. } => 1, Feito::Longe(..) => 2 })?; f.feitos.remove(i) })?;
            let n = match r { Feito::Chunk(_) => 0, Feito::Malha { .. } => 1, Feito::Longe(..) => 2 }; self.conta[n].fetch_sub(1, Ordering::Relaxed); if q == v { return Some(r); }
        }
    }
    /// Espaço de trabalho de uma malha, reaproveitado.
    pub fn espaco(&self) -> (Box<Perto>, Box<Saida>) { self.com(|f| f.usados.pop_front()).unwrap_or_else(|| (Box::new(Perto::novo()), Box::default())) }
    pub fn devolve(&self, p: Box<Perto>, s: Box<Saida>) { self.com(|f| if f.usados.len() < 16 { f.usados.push_back((p, s)); }); }
    /// Troca de mundo: esquece os pedidos que ninguém começou e desvaloriza os que já andam.
    pub fn troca(&self) { self.vez.fetch_add(1, Ordering::Relaxed); let v = self.com(|f| [core::mem::take(&mut f.chunks), core::mem::take(&mut f.malhas), core::mem::take(&mut f.longe)]); for (n, q) in v.into_iter().enumerate() { self.conta[n].fetch_sub(q.len() as u32, Ordering::Relaxed); } }
}
#[cfg(test)]
mod testes {
    use super::*; use crate::{jogo::Jogo, mundo::SECOES}; use std::{thread, time::{Duration, Instant}, vec::Vec};
    /// Duas linhas de verdade, como no console.
    pub fn abre(of: &Arc<Oficina>, fim: &Arc<AtomicBool>) -> Vec<thread::JoinHandle<()>> { let v = (0..2).map(|_| { let (of, fim) = (of.clone(), fim.clone()); thread::spawn(move || { let mut o = Oficio::novo(); let n = of.entra(); while !fim.load(Ordering::Relaxed) { if let Some((v, t)) = of.pega(n) { let r = o.faz(t); of.entrega(v, r); } else { thread::sleep(Duration::from_micros(200)); } } }) }).collect(); while of.linhas.load(Ordering::Acquire) < 2 { thread::yield_now(); } v }
    fn mundo(of: Option<Arc<Oficina>>, anda: bool) -> Jogo {
        let mut j = Jogo::novo(360); j.raio(4); j.mundo.mudancas.entry((1, -1)).or_default().insert(crate::mundo::chave(3, 100, 4), crate::blocos::e(89, 0)); let t = Instant::now(); let com = of.is_some(); j.oficina = of; let mut v = [0.0, 80.0]; if !anda { v = [80.0, 80.0]; }
        for x in v { j.jogador.pos = [x, 120.0, 0.0]; if com { loop { let f = j.carrega_fora(&mut || true); if !f { break; } assert!(t.elapsed().as_secs() < 60); thread::sleep(Duration::from_micros(300)); } } else { while j.carrega() {} } } j
    }
    #[test]
    fn as_linhas_fazem_o_mesmo_mundo() {
        let (of, fim) = (Arc::new(Oficina::nova()), Arc::new(AtomicBool::new(false))); let l = abre(&of, &fim); let a = mundo(None, false); let b = mundo(Some(of.clone()), false); let mut n = 0;
        for c in a.mundo.todos() { let Some(d) = b.mundo.chunk(c.x, c.z) else { panic!("falta {} {}", c.x, c.z) }; assert_eq!((c.s.len(), c.bioma, c.iluminado), (d.s.len(), d.bioma, d.iluminado)); for (p, q) in c.s.iter().zip(&d.s) { assert!(p.b == q.b && p.cheios == q.cheios); if c.iluminado && a.mundo.vizinhos(c.x, c.z, |c| c.iluminado) { let dif = p.luz.iter().zip(&q.luz).filter(|(p, q)| p != q).count(); assert_eq!(dif, 0, "luz em {} {}", c.x, c.z); n += 1; } } }
        assert!(n > 100); fim.store(true, Ordering::Relaxed); for l in l { l.join().unwrap(); }
    }
    #[test]
    fn blocos_do_mod_ligado_depois_aparecem() {
        use crate::{blocos::{PEDRA, e}, fnaf, jogo::testes::plano}; let mut o = Oficio::novo(); crate::mobs::guarda(crate::mobs::de_teste(|_, _| {})); fnaf::guarda(fnaf::de_teste()); let mut g = plano(); let n = (0..43).find(|n| fnaf::movel_de(e(fnaf::BLOCOS + n, 0)).is_some_and(|m| !m.faces.is_empty())).unwrap();
        g.mundo.poe(BlockPos { x: 3, y: 100, z: 3 }, e(fnaf::BLOCOS + n, 0)); g.mundo.poe(BlockPos { x: 3, y: 99, z: 3 }, e(PEDRA, 0)); let mut p = Box::new(Perto::novo()); let s = (0, (100 - FUNDO) >> 4, 0); assert!(p.copia(&g.mundo, s.0, s.1, s.2));
        let Feito::Malha { saida, .. } = o.faz(Tarefa::Malha { s, perto: p, saida: Box::default() }) else { panic!() }; assert!(!saida.modelos.is_empty());
    }
    #[test]
    fn trocar_de_mundo_joga_fora_o_que_estava_pedido() {
        let of = Oficina::nova(); of.entra(); let mut o = Oficio::novo(); let c = |n| Tarefa::Chunk { semente: 5, c: (n, 0), muda: Mudancas::new() }; of.pede(c(0), false); of.pede(c(1), false); let (v, t) = of.pega(0).unwrap(); of.troca(); of.entrega(v, o.faz(t)); assert!(of.pega(0).is_none()); assert!(of.recebe(0).is_none() && of.parada());
        of.pede(c(2), false); of.pede(c(3), true); let (v, t) = of.pega(0).unwrap(); of.entrega(v, o.faz(t)); assert!(of.recebe(1).is_none()); let Some(Feito::Chunk(q)) = of.recebe(0) else { panic!() }; assert_eq!((q.x, q.meia, of.andando(0)), (3, true, 1)); assert!(SECOES > 0);
    }
}
