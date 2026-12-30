//! Redstone com as regras da 1.12.2: força fraca e forte, fio, agenda de ticks, pistões e as máquinas.
//! Direções como em `DIR`. `fraco(p, d)` é a força que o bloco em `p` dá a quem está em `p + DIR[d]`.
use crate::{blocos::*, formas::{self, aceita_fio, eixo_rele, emite, liga_fio}, inventario::Cont, itens::{NADA, Pilha, p as pilha}, jogo::Jogo, mundo::{BlockPos, FUNDO, Mundo, TETO}};
use alloc::{collections::{BTreeMap, BTreeSet}, vec, vec::Vec};
/// O que cada bloco pediu para fazer daqui a alguns ticks, em ordem de hora, prioridade e pedido.
#[derive(Default)]
pub struct Agenda { pub v: BTreeMap<(u32, i8, u32), (BlockPos, u16)>, tem: BTreeSet<(BlockPos, u16)>, n: u32 }
impl Agenda {
    pub fn pede(&mut self, agora: u32, p: BlockPos, i: u16, espera: u32, prio: i8) { if self.tem.insert((p, i)) { self.n = self.n.wrapping_add(1); self.v.insert((agora + espera.max(1), prio, self.n), (p, i)); } }
    pub fn tem(&self, p: BlockPos, i: u16) -> bool { self.tem.contains(&(p, i)) }
    fn proximo(&mut self, agora: u32) -> Option<(BlockPos, u16)> { let k = *self.v.keys().next()?; if k.0 > agora { return None; } let q = self.v.remove(&k)?; self.tem.remove(&q); Some(q) }
}
/// Bloco a caminho, empurrado por um pistão. `p` é o destino.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Movel { pub p: BlockPos, pub e: Estado, /// Para onde vai
    pub d: usize, pub t: u8, /// Só a base do pistão que recolhe: fica no lugar
    pub parado: bool }
pub fn tem_vagas(e: Estado) -> usize { match id(e) { FORNALHA | FORNALHA_ACESA | 587..=590 => 3, 154 => 5, 23 | 158 => 9, BAU | 146 | 586 => 27, _ => 0 } }
fn porta(i: u16) -> bool { matches!(i, PORTA | 71 | 193..=197 | 612..=616) }
/// Direção do bloco em que a peça está presa.
fn anexo(e: Estado) -> usize { match id(e) { TOCHA | 75 | 76 | 602 => [0, 4, 5, 2, 3][(meta(e) as usize).min(5) % 5], 69 | 77 | 143 => [1, 4, 5, 2, 3, 0, 0, 1][(meta(e) & 7) as usize], 131 => [2, 5, 3, 4][(meta(e) & 3) as usize], _ => 0 } }
impl Mundo {
    /// Posição para o mapa de forças guardadas (comparador, nota).
    fn dado(&self, p: BlockPos) -> u8 { self.dados.get(&p).copied().unwrap_or(0) }
    pub fn fraco(&self, p: BlockPos, d: usize, fio: bool) -> u8 {
        let e = self.bloco(p); let m = meta(e);
        match id(e) {
            FIO => if !fio || d == 1 { 0 } else if d == 0 { m as u8 } else { let c = liga_fio(&self.reg, &|q| self.bloco(p.mais(q))); let l = |f: usize| c[f - 2] > 0; let lado = if d < 4 { 4 } else { 2 }; if c == [0; 4] || l(d) || l(d ^ 1) && !l(lado) && !l(lado + 1) { m as u8 } else { 0 } },
            76 => if d == anexo(e) { 0 } else { 15 }, 94 => if d == eixo_rele(e) ^ 1 { 15 } else { 0 }, 149 | 150 => if d == eixo_rele(e) ^ 1 { self.dado(p) } else { 0 }, 69 | 77 | 143 | 131 | 28 => if m & 8 != 0 { 15 } else { 0 }, 70 | 72 => if m > 0 { 15 } else { 0 }, 147 | 148 | 151 | 178 | 598 => m as u8, 146 => self.dado(p), 152 => 15, 218 => if m & 8 != 0 && d == (m & 7) as usize ^ 1 { 15 } else { 0 }, _ => 0,
        }
    }
    /// Força que atravessa um bloco cheio encostado.
    pub fn forte(&self, p: BlockPos, d: usize, fio: bool) -> u8 {
        let e = self.bloco(p); match id(e) { FIO | 94 | 149 | 150 | 218 => self.fraco(p, d, fio), 76 => if d == 1 { 15 } else { 0 }, 69 | 77 | 143 | 131 => if d == anexo(e) { self.fraco(p, d, fio) } else { 0 }, 70 | 72 | 147 | 148 | 28 | 146 => if d == 0 { self.fraco(p, d, fio) } else { 0 }, _ => 0 }
    }
    pub fn sinal(&self, p: BlockPos, d: usize, fio: bool) -> u8 { if self.reg.conduz(self.bloco(p)) { (0..6).map(|i| self.forte(p.mais(DIR[i]), i ^ 1, fio)).max().unwrap_or(0) } else { self.fraco(p, d, fio) } }
    /// Maior força que chega neste lugar.
    pub fn forca(&self, p: BlockPos, fio: bool) -> u8 { (0..6).map(|i| self.sinal(p.mais(DIR[i]), i ^ 1, fio)).max().unwrap_or(0) }
    /// Fios que trocam força com este.
    fn vizinhos_fio(&self, p: BlockPos, f: &mut impl FnMut(BlockPos)) { let acima = self.reg.conduz(self.bloco(p.mais([0, 1, 0]))); for d in &DIR[2..] { let q = p.mais(*d); let b = self.bloco(q); if id(b) == FIO { f(q); } else if self.reg.conduz(b) { let c = q.mais([0, 1, 0]); if !acima && id(self.bloco(c)) == FIO { f(c); } } else { let c = q.mais([0, -1, 0]); if id(self.bloco(c)) == FIO { f(c); } } if !acima { let c = q.mais([0, 1, 0]); if id(self.bloco(c)) == FIO && self.reg.firme(b, 1) { f(c); } } } }
}
impl Jogo {
    pub fn pede(&mut self, p: BlockPos, espera: u32, prio: i8) { let i = id(self.mundo.bloco(p)); self.agenda.pede(self.tempo_total, p, i, espera, prio); }
    /// Refaz a rede de fios inteira ligada a `p` de uma vez.
    fn rede(&mut self, p: BlockPos) {
        let m = &self.mundo; let mut rede = BTreeMap::new(); let mut fila = vec![p]; while let Some(q) = fila.pop() { if rede.len() > 4096 || rede.contains_key(&q) { continue; } rede.insert(q, m.forca(q, false)); m.vizinhos_fio(q, &mut |v| fila.push(v)); }
        let mut por: Vec<Vec<BlockPos>> = vec![Vec::new(); 16]; for (q, f) in &rede { por[*f as usize].push(*q); }
        for f in (1..16usize).rev() { while let Some(q) = por[f].pop() { if rede[&q] as usize != f { continue; } let mut v = Vec::new(); m.vizinhos_fio(q, &mut |a| v.push(a)); for a in v { if let Some(k) = rede.get_mut(&a) && (*k as usize) < f - 1 { *k = f as u8 - 1; por[f - 1].push(a); } } } }
        for (q, f) in rede { if meta(self.mundo.bloco(q)) != u16::from(f) { self.mundo.poe(q, e(FIO, f.into())); } }
    }
    fn entrada(&self, p: BlockPos, b: Estado) -> u8 { let f = eixo_rele(b); let q = p.mais(DIR[f]); let v = self.mundo.bloco(q); self.mundo.sinal(q, f ^ 1, true).max(if id(v) == FIO { meta(v) as u8 } else { 0 }) }
    fn lados(&self, p: BlockPos, b: Estado, so_reles: bool) -> u8 { let f = eixo_rele(b); (2..6).filter(|d| d / 2 != f / 2).map(|d| { let q = p.mais(DIR[d]); let v = self.mundo.bloco(q); match id(v) { 93 | 94 | 149 | 150 => self.mundo.fraco(q, d ^ 1, true), _ if so_reles => 0, 152 => 15, FIO => meta(v) as u8, _ if emite(v) => self.mundo.forte(q, d ^ 1, true), _ => 0 } }).max().unwrap_or(0) }
    /// O repetidor está travado por outro de lado.
    pub fn travado(&self, p: BlockPos, b: Estado) -> bool { matches!(id(b), 93 | 94) && self.lados(p, b, true) > 0 }
    /// Quanto o comparador lê de um bloco com conteúdo.
    fn conteudo(&self, p: BlockPos) -> Option<u8> {
        let b = self.mundo.bloco(p); if tem_vagas(b) > 0 { return Some(self.posse.cont.get(&(p.x, p.y, p.z)).map_or(0, |c| { let s: f32 = c.v.iter().filter(|i| !i.vazia()).map(|i| f32::from(i.n) / f32::from(self.posse.itens.max(*i))).sum(); if s > 0.0 { 1 + (s / c.v.len() as f32 * 14.0) as u8 } else { 0 } })); }
        match id(b) { 92 => Some((7 - meta(b).min(7)) as u8 * 2), 118 => Some(meta(b) as u8 & 3), 120 => Some(if meta(b) & 4 != 0 { 15 } else { 0 }), 569 => Some(if meta(b) & 1 != 0 { 15 } else { 0 }), 84 => Some(self.mundo.dado(p).min(15)), _ => None }
    }
    fn compara(&self, p: BlockPos, b: Estado) -> u8 {
        let f = eixo_rele(b); let atras = p.mais(DIR[f]); let mut a = self.entrada(p, b); if let Some(c) = self.conteudo(atras) { a = c; } else if a < 15 && self.mundo.reg.conduz(self.mundo.bloco(atras)) && let Some(c) = self.conteudo(atras.mais(DIR[f])) { a = c; }
        let l = self.lados(p, b, false); if meta(b) & 4 != 0 { a.saturating_sub(l) } else if a >= l { a } else { 0 }
    }
    fn prioridade(&self, p: BlockPos, b: Estado) -> i8 { let d = eixo_rele(b) ^ 1; let v = self.mundo.bloco(p.mais(DIR[d])); if matches!(id(v), 93 | 94 | 149 | 150) && eixo_rele(v) != d ^ 1 { -3 } else if id(b) == 94 { -2 } else { -1 } }
    /// Troca só a variante, sem soltar nada.
    fn vira(&mut self, p: BlockPos, m: u16) { let i = id(self.mundo.bloco(p)); self.mundo.poe(p, e(i, m)); }
    /// Um vizinho de `p` mudou. Verdadeiro se era assunto de redstone.
    pub fn redstone_avisa(&mut self, p: BlockPos, b: Estado) -> bool {
        let m = meta(b);
        match id(b) {
            FIO => self.rede(p),
            75 | 76 => { let a = anexo(b); if (self.mundo.sinal(p.mais(DIR[a]), a ^ 1, true) > 0) == (id(b) == 76) { self.pede(p, 2, 0); } }
            93 | 94 => if !self.travado(p, b) && (self.entrada(p, b) > 0) != (id(b) == 94) { let pr = self.prioridade(p, b); self.pede(p, u32::from((m >> 2) + 1) * 2, pr); },
            149 | 150 => { let f = self.compara(p, b); if f != self.mundo.dado(p) || (f > 0) != (m & 8 != 0) { let pr = if self.prioridade(p, b) == -3 { -1 } else { 0 }; self.pede(p, 2, pr); } }
            123 => if self.mundo.forca(p, true) > 0 { self.mundo.poe(p, e(124, 0)); }, 124 => if self.mundo.forca(p, true) == 0 { self.pede(p, 4, 0); },
            i if porta(i) => { let baixo = if m & 8 != 0 { p.mais([0, -1, 0]) } else { p }; let cima = baixo.mais([0, 1, 0]); let (x, y) = (self.mundo.bloco(baixo), self.mundo.bloco(cima)); if id(x) == i && id(y) == i { let f = self.mundo.forca(baixo, true).max(self.mundo.forca(cima, true)) > 0; if f != (y & 2 != 0) { self.mundo.poe(cima, y ^ 2); if f != (x & 4 != 0) { self.mundo.poe(baixo, x ^ 4); self.abre_som(p, f); } } } return false; }
            _ if matches!(self.mundo.reg.de(b).forma, Forma::Alcapao) => { let f = self.mundo.forca(p, true) > 0; if f != self.mundo.dados.contains_key(&p) { if f { self.mundo.dados.insert(p, 1); } else { self.mundo.dados.remove(&p); } if f != (m & 4 != 0) { self.mundo.poe(p, b ^ 4); self.abre_som(p, f); } } }
            _ if self.mundo.reg.de(b).forma == Forma::Portao => { let f = self.mundo.forca(p, true) > 0; if f != (m & 8 != 0) { let n = b ^ 8; self.mundo.poe(p, if f { n | 4 } else { n & !4 }); self.abre_som(p, f); } }
            TNT => if self.mundo.forca(p, true) > 0 { self.acende(p, 80); },
            23 | 158 => { let f = self.mundo.forca(p, true).max(self.mundo.forca(p.mais([0, 1, 0]), true)) > 0; if f && m & 8 == 0 { self.pede(p, 4, 0); self.vira(p, m | 8); } else if !f && m & 8 != 0 { self.vira(p, m & 7); } }
            154 => { let f = self.mundo.forca(p, true) > 0; if f != (m & 8 != 0) { self.vira(p, m ^ 8); } }
            25 => { let f = self.mundo.forca(p, true) > 0; let d = self.mundo.dado(p); if f != (d & 32 != 0) { self.mundo.dados.insert(p, d ^ 32); if f { self.nota(p); } } }
            569 => { let f = self.mundo.forca(p, true) > 0; if f != (m & 2 != 0) { self.vira(p, if f { (m | 2) ^ 1 } else { m & 1 }); } }
            29 | 33 => { let f = self.quer_abrir(p, b); if f != (m & 8 != 0) && m & 7 < 6 { self.eventos.push(p); } }
            34 => { let a = p.mais(DIR[((m & 7) as usize ^ 1).min(5)]); let v = self.mundo.bloco(a); if !(matches!(id(v), 29 | 33) && v & 15 == m & 7 | 8) && id(v) != 36 { self.mundo.poe(p, 0); } }
            27 | 157 => { let f = self.trilho_ligado(p, b); if f != (m & 8 != 0) { self.vira(p, m ^ 8); } return false; }
            131 => { self.linha(p); return false; } 132 => { self.ganchos(p); return false; }
            _ => return false,
        } true
    }
    /// O observador viu mudar o bloco para onde olha.
    pub fn observa(&mut self, mudou: BlockPos) { for d in 0..6 { let q = mudou.mais(DIR[d]); let b = self.mundo.bloco(q); if id(b) == 218 && (meta(b) & 7) as usize == d ^ 1 && meta(b) & 8 == 0 { self.pede(q, 2, 0); } } }
    /// Chegou a hora que o bloco pediu.
    pub fn agenda_tick(&mut self) {
        for _ in 0..4096 {
            let Some((p, i)) = self.agenda.proximo(self.tempo_total) else { break }; let b = self.mundo.bloco(p); if id(b) != i { continue; } if !self.mundo.carregado(p) { continue; } let m = meta(b);
            match i {
                75 | 76 => {
                    let a = anexo(b); let com = self.mundo.sinal(p.mais(DIR[a]), a ^ 1, true) > 0; let agora = self.tempo_total; self.queimas.retain(|q| agora - q.1 <= 60);
                    if i == 76 && com { self.mundo.poe(p, e(75, m)); self.queimas.push((p, agora)); if self.queimas.iter().filter(|q| q.0 == p).count() >= 8 { self.toca("chia", p); self.fumaca([f64::from(p.x) + 0.5, f64::from(p.y) + 0.5, f64::from(p.z) + 0.5], 0.6, 0.6, 5, 1.0); self.pede(p, 160, 0); } } else if i == 75 && !com && self.queimas.iter().filter(|q| q.0 == p).count() < 8 { self.mundo.poe(p, e(76, m)); }
                }
                93 | 94 => if !self.travado(p, b) { let f = self.entrada(p, b) > 0; if i == 94 && !f { self.mundo.poe(p, e(93, m)); } else if i == 93 { self.mundo.poe(p, e(94, m)); if !f { let n = self.mundo.bloco(p); let pr = self.prioridade(p, n); self.pede(p, u32::from((m >> 2) + 1) * 2, pr); } } },
                149 | 150 => { let f = self.compara(p, b); let velho = self.mundo.dado(p); if f > 0 { self.mundo.dados.insert(p, f); } else { self.mundo.dados.remove(&p); } let n = if f > 0 { m | 8 } else { m & 7 }; if n != m { self.vira(p, n); } else if f != velho { self.mundo.toca(p, b); } }
                124 => if self.mundo.forca(p, true) == 0 { self.mundo.poe(p, e(123, 0)); },
                77 | 143 => if m & 8 != 0 { self.vira(p, m & 7); self.toca("clique_solta", p); }
                218 => { if m & 8 != 0 { self.vira(p, m & 7); } else { self.vira(p, m | 8); self.pede(p, 2, 0); } }
                23 | 158 => self.dispensa(p, b),
                70 | 72 | 147 | 148 => self.placa(p, b), 132 => self.fio_pisado(p, b), 598 => if m > 0 { self.vira(p, 0); }, GELO_FINO => self.derrete(p, m), 213 | AREIA_ALMAS => self.sopra(p), 813..=817 => if !self.molhado_em_volta(p) { self.mundo.poe(p, e(i + 5, 0)); },
                151 | 178 => { let f = self.luz_do_dia(p, i == 178); if f != m { self.vira(p, f); } self.pede(p, 20, 0); }
                AGUA | AGUA_CORRE | LAVA | LAVA_CORRE => self.corre(p, b), AREIA | CASCALHO | 122 => self.desaba(p, b), FOGO => self.alastra(p, b), _ => {}
            }
        }
    }
    fn luz_do_dia(&self, p: BlockPos, inv: bool) -> u16 {
        let a = ((self.tempo as f32 / 24000.0 - 0.25).rem_euclid_(1.0)) * core::f32::consts::TAU; let k = (libm::cosf(a) * 2.0 + 0.5).clamp(0.0, 1.0); let i = i32::from(self.mundo.luz(p.mais([0, 1, 0])) & 15) - ((1.0 - k) * 11.0) as i32;
        if inv { return (15 - i).clamp(0, 15) as u16; } if i <= 0 { return 0; } let v = if a < core::f32::consts::PI { 0.0 } else { core::f32::consts::TAU }; let a = a + (v - a) * 0.2; libm::roundf(i as f32 * libm::cosf(a)).clamp(0.0, 15.0) as u16
    }
    /// Quem está pisando: jogador, bichos e, nas placas de madeira e de peso, itens.
    fn pisam(&self, min: [f64; 3], max: [f64; 3], itens: bool) -> usize {
        let cai = |c: [f64; 6]| (0..3).all(|i| c[i] < max[i] && c[i + 3] > min[i]); usize::from(!self.vida.morto && cai(self.jogador.caixa())) + self.bichos.iter().filter(|b| b.vida > 0.0 && cai(b.caixa())).count()
            + if itens { self.soltos.iter().filter(|s| cai([s.pos[0] - 0.125, s.pos[1], s.pos[2] - 0.125, s.pos[0] + 0.125, s.pos[1] + 0.25, s.pos[2] + 0.125])).count() + self.flechas.iter().filter(|f| cai([f.pos[0] - 0.25, f.pos[1], f.pos[2] - 0.25, f.pos[0] + 0.25, f.pos[1] + 0.5, f.pos[2] + 0.25])).count() } else { 0 }
    }
    fn placa(&mut self, p: BlockPos, b: Estado) {
        let q = [p.x, p.y, p.z].map(f64::from); let n = self.pisam([q[0] + 0.125, q[1], q[2] + 0.125], [q[0] + 0.875, q[1] + 0.25, q[2] + 0.875], id(b) != 70); let peso = |max: usize| (n.min(max) * 15).div_ceil(max) as u16; let f = match id(b) { 147 => peso(15), 148 => peso(150), _ => u16::from(n > 0) };
        if f != meta(b) { self.vira(p, f); if (f > 0) != (meta(b) > 0) { self.toca(if f > 0 { "clique" } else { "clique_solta" }, p); } } if f > 0 { self.pede(p, if id(b) < 100 { 20 } else { 10 }, 0); }
    }
    fn fio_pisado(&mut self, p: BlockPos, b: Estado) { let q = [p.x, p.y, p.z].map(f64::from); let n = self.pisam([q[0], q[1], q[2]], [q[0] + 1.0, q[1] + 0.16, q[2] + 1.0], true) > 0; if n != (meta(b) & 1 != 0) { self.vira(p, meta(b) ^ 1); self.ganchos(p); } if n { self.pede(p, 10, 0); } }
    /// Todo tick: criaturas em cima de placas e linhas.
    pub fn pisadas(&mut self) {
        let mut v: Vec<BlockPos> = Vec::new(); let mut ve = |c: [f64; 6]| { let a = c.map(crate::mundo::floor_i32); for z in a[2]..=a[5] { for x in a[0]..=a[3] { v.push(BlockPos { x, y: a[1], z }); } } };
        if !self.vida.morto { ve(self.jogador.caixa()); } for b in &self.bichos { ve(b.caixa()); } for s in &self.soltos { ve([s.pos[0], s.pos[1], s.pos[2], s.pos[0], s.pos[1], s.pos[2]]); } for f in self.flechas.iter().filter(|f| f.presa > 0) { ve([f.pos[0], f.pos[1], f.pos[2], f.pos[0], f.pos[1], f.pos[2]]); }
        for p in v { let b = self.mundo.bloco(p); match id(b) { 70 | 72 | 147 | 148 if meta(b) == 0 => self.placa(p, b), 132 if meta(b) & 1 == 0 => self.fio_pisado(p, b), _ => {} } }
    }
    /// Acha os dois ganchos de uma linha e liga ou desliga.
    fn ganchos(&mut self, p: BlockPos) { for d in 2..6 { for n in 1..42 { let q = p.mais(DIR[d].map(|v| v * n)); let b = self.mundo.bloco(q); if id(b) == 131 { if anexo(b) == d { self.linha(q); } break; } if id(b) != 132 { break; } } } }
    fn linha(&mut self, p: BlockPos) {
        let b = self.mundo.bloco(p); let d = anexo(b) ^ 1; let mut fim = None; let mut pisado = false; let mut fios = Vec::new();
        for n in 1..42 { let q = p.mais(DIR[d].map(|v| v * n)); let v = self.mundo.bloco(q); if id(v) == 131 { if anexo(v) == d { fim = Some(q); } break; } if id(v) != 132 { break; } pisado |= meta(v) & 1 != 0; fios.push(q); }
        let liga = fim.is_some() && !fios.is_empty(); let bits = if liga { 4 | if pisado { 8 } else { 0 } } else { 0 }; if meta(b) & 12 != bits { self.vira(p, meta(b) & 3 | bits); if (bits ^ meta(b)) & 8 != 0 { self.toca("clique", p); } } if let Some(q) = fim { let v = self.mundo.bloco(q); if meta(v) & 12 != bits { self.vira(q, meta(v) & 3 | bits); } }
        for q in fios { let v = self.mundo.bloco(q); let n = meta(v) & !4 | if liga { 4 } else { 0 }; if n != meta(v) { self.vira(q, n); } }
    }
    /// Trilho elétrico ligado direto ou por até oito trilhos do mesmo tipo.
    fn trilho_ligado(&self, p: BlockPos, b: Estado) -> bool {
        if self.mundo.forca(p, true) > 0 { return true; } let ew = matches!(meta(b) & 7, 1..=3);
        [1, -1].iter().any(|s| { let mut q = p; let mut forma = meta(b) & 7; for _ in 0..8 { let sobe = match (forma, s) { (2, 1) | (3, -1) | (5, 1) | (4, -1) => 1, _ => 0 }; let n = q.mais(if ew { [*s, sobe, 0] } else { [0, sobe, *s] }); let Some(n) = [n, n.mais([0, -1, 0])].into_iter().find(|n| id(self.mundo.bloco(*n)) == id(b)) else { return false }; let v = meta(self.mundo.bloco(n)) & 7; if matches!(v, 1..=3) != ew { return false; } if self.mundo.forca(n, true) > 0 { return true; } q = n; forma = v; } false })
    }
    /// Formato do trilho pelos vizinhos. `novo` também acerta os do lado.
    pub fn trilho(&mut self, p: BlockPos, novo: bool) {
        let b = self.mundo.bloco(p); let eh = |m: &Mundo, q: BlockPos| m.reg.de(m.bloco(q)).forma == Forma::Trilho; if !eh(&self.mundo, p) { return; } let reto = id(b) != 66;
        let acha = |m: &Mundo, d: usize| [0, 1, -1].into_iter().map(|y| (y, p.mais([DIR[d][0], y, DIR[d][2]]))).find(|q| eh(m, q.1)); let pontas = |e: Estado| match if id(e) == 66 { meta(e) } else { meta(e) & 7 } { 0 | 4 | 5 => [2, 3], 6 => [3, 5], 7 => [3, 4], 8 => [2, 4], 9 => [2, 5], _ => [4usize, 5] };
        let mut v: Vec<(usize, i32)> = Vec::new(); for d in 2..6 { if let Some((y, q)) = acha(&self.mundo, d) { let o = self.mundo.bloco(q); let livre = pontas(o).contains(&(d ^ 1)) || pontas(o).iter().filter(|f| [0, 1, -1].iter().any(|y| { let a = q.mais([DIR[**f][0], *y, DIR[**f][2]]); a != p && eh(&self.mundo, a) && pontas(self.mundo.bloco(a)).contains(&(**f ^ 1)) })).count() < 2; if livre { v.push((d, y)); } } }
        if !novo { let atuais: Vec<_> = v.iter().copied().filter(|x| pontas(b).contains(&x.0)).collect(); if atuais.len() == 2 { v = atuais; } }
        let tem = |d: usize| v.iter().find(|x| x.0 == d); let (n, s, o, l) = (tem(2), tem(3), tem(4), tem(5)); let mut f = if (n.is_some() || s.is_some()) && o.is_none() && l.is_none() { 0 } else if (o.is_some() || l.is_some()) && n.is_none() && s.is_none() { 1 } else if v.is_empty() { meta(b) & if reto { 1 } else { 15 } } else if reto { u16::from(n.is_none() || s.is_none()) } else if n.is_some() && s.is_some() { 0 } else if o.is_some() && l.is_some() { 1 } else { match (n.is_some() || s.is_none(), l.is_some()) { (false, true) => 6, (false, false) => 7, (true, false) => 8, _ => 9 } };
        let sobe = |x: Option<&(usize, i32)>| x.is_some_and(|x| x.1 == 1); if f == 0 { if sobe(n) { f = 4; } else if sobe(s) { f = 5; } } else if f == 1 { if sobe(l) { f = 2; } else if sobe(o) { f = 3; } }
        let m = if reto { meta(b) & 8 | f } else { f }; if m != meta(b) { self.vira(p, m); } if novo { for d in 2..6 { if let Some((_, q)) = acha(&self.mundo, d) { self.trilho(q, false); } } }
    }
    fn nota(&mut self, p: BlockPos) { if self.mundo.bloco(p.mais([0, 1, 0])) != 0 { return; } let n = self.mundo.dado(p) & 31; let i = match self.mundo.reg.de(self.mundo.bloco(p.mais([0, -1, 0]))).som { Som::Pedra | Som::Metal => 1, Som::Areia => 2, Som::Vidro => 3, Som::Madeira => 4, _ => 0 }; self.sons.push(crate::som::Pedido::nota(p, i, n)); let c = libm::sinf(f32::from(n) / 24.0 * core::f32::consts::TAU); let f = |d: f32| ((libm::sinf((f32::from(n) / 24.0 + d) * core::f32::consts::TAU) * 0.65 + 0.35).max(0.0) * 255.0) as u32; let _ = c; self.nota_no_ar(p, 0xFF00_0000 | f(0.0) << 16 | f(1.0 / 3.0) << 8 | f(2.0 / 3.0)); }
    /// Mão do jogador no bloco. Verdadeiro se fez algo.
    pub fn redstone_usa(&mut self, p: BlockPos, b: Estado, so_ve: bool) -> bool {
        let m = meta(b); if !matches!(id(b), 69 | 77 | 143 | 93 | 94 | 149 | 150 | 25 | 151 | 178) { return false; } if so_ve { return true; }
        match id(b) {
            69 => { self.vira(p, m ^ 8); self.toca("alavanca", p); } 77 | 143 => if m & 8 == 0 { self.vira(p, m | 8); self.pede(p, if id(b) == 77 { 20 } else { 30 }, 0); self.toca("clique", p); },
            93 | 94 => self.vira(p, m & 3 | (m + 4) & 12), 149 | 150 => { self.vira(p, m ^ 4); let n = self.mundo.bloco(p); self.toca("clique", p); self.redstone_avisa(p, n); }
            25 => { let d = self.mundo.dado(p); self.mundo.dados.insert(p, d & 32 | ((d & 31) + 1) % 25); self.nota(p); } _ => { self.mundo.poe(p, e(if id(b) == 151 { 178 } else { 151 }, 0)); self.pede(p, 1, 0); }
        } true
    }
    // --- pistões
    fn quer_abrir(&self, p: BlockPos, b: Estado) -> bool { let f = (meta(b) & 7) as usize; (0..6).any(|i| i != f && self.mundo.sinal(p.mais(DIR[i]), i ^ 1, true) > 0) || (1..6).any(|i| self.mundo.sinal(p.mais([0, 1, 0]).mais(DIR[i]), i ^ 1, true) > 0) }
    /// 0 não anda, 1 anda, 2 quebra, 3 só empurra.
    fn reage(&self, b: Estado) -> u8 {
        let f = self.mundo.reg.de(b); if b == 0 { return 2; } if f.dureza < 0.0 && !matches!(id(b), 8..=11) || tem_vagas(b) > 0 || matches!(id(b), OBSIDIANA | 528 | 52 | 116 | 138 | 84 | 36 | 34 | 145) { return 0; } if matches!(id(b), 29 | 33) { return u8::from(meta(b) & 8 == 0); }
        if crate::gerador::eh_folha(b) || matches!(id(b), TEIA | ABOBORA | ABOBORA_ACESA | MELANCIA | 122) || matches!(f.forma, Forma::Cruz | Forma::Liquido | Forma::Tocha | Forma::EscadaMao | Forma::Porta | Forma::Camada | Forma::Cama | Forma::Cacto | Forma::Plantacao | Forma::Fogo | Forma::Chao | Forma::Fio | Forma::Rele | Forma::Alavanca | Forma::Botao | Forma::Placa | Forma::Vinha | Forma::Gancho | Forma::Linha | Forma::Vaso | Forma::Bolo | Forma::Ovo | Forma::Lampiao | Forma::Tapete) && id(b) != 171 { return 2; } if matches!(id(b), 235..=250) { 3 } else { 1 }
    }
    /// Blocos que andam e os que quebram, ou nada se algo trava. `p` é o primeiro na frente e `d` para onde vão.
    fn carga(&self, p: BlockPos, d: usize, pistao: BlockPos, puxa: bool) -> Option<(Vec<BlockPos>, Vec<BlockPos>)> {
        let (mut anda, mut quebra): (Vec<BlockPos>, Vec<BlockPos>) = (Vec::new(), Vec::new()); let gruda = |b: Estado| matches!(id(b), 165 | 562); let em = |q: BlockPos| self.mundo.bloco(q);
        let mut fila = vec![p]; let mut i = 0; if self.reage(em(p)) == 2 { return Some((anda, if puxa || em(p) == 0 { vec![] } else { vec![p] })); }
        while i < fila.len() {
            let mut q = fila[i]; i += 1; if anda.contains(&q) { continue; }
            // o que está grudado atrás, na contramão, vem junto
            loop { let t = q.mais(DIR[d ^ 1]); if t == pistao || !gruda(em(q)) || !matches!(self.reage(em(t)), 1) || gruda(em(t)) && id(em(t)) != id(em(q)) || anda.contains(&t) { break; } q = t; }
            loop {
                let b = em(q); if q == pistao || !(FUNDO..TETO).contains(&q.y) || !self.mundo.carregado(q) { return None; } if anda.contains(&q) { break; } match self.reage(b) { 0 => return None, 2 => { if b != 0 && !quebra.contains(&q) { quebra.push(q); } break; } _ => {} }
                anda.push(q); if anda.len() > 12 { return None; } if gruda(b) { for l in (0..6).filter(|l| l / 2 != d / 2) { let v = q.mais(DIR[l]); let o = em(v); if v != pistao && self.reage(o) == 1 && !(gruda(o) && id(o) != id(b)) { fila.push(v); } } } q = q.mais(DIR[d]);
            }
        } Some((anda, quebra))
    }
    fn leva(&mut self, anda: Vec<BlockPos>, quebra: Vec<BlockPos>, d: usize) {
        for q in quebra { self.arranca(q, (Ferramenta::Picareta, 4)); } let blocos: Vec<(BlockPos, Estado, Option<u8>)> = anda.iter().map(|q| (*q, self.mundo.bloco(*q), self.mundo.dados.remove(q))).collect(); let novos: BTreeSet<BlockPos> = anda.iter().map(|q| q.mais(DIR[d])).collect();
        for (q, _, _) in &blocos { if !novos.contains(q) { self.mundo.poe(*q, 0); } } for (q, b, dado) in blocos { let n = q.mais(DIR[d]); self.mundo.poe(n, e(36, 0)); if let Some(v) = dado { self.mundo.dados.insert(n, v); } self.moveis.push(Movel { p: n, e: b, d, t: 0, parado: false }); }
    }
    /// Pistões que decidiram abrir ou fechar neste tick.
    pub fn eventos_tick(&mut self) {
        for p in core::mem::take(&mut self.eventos) {
            let b = self.mundo.bloco(p); if !matches!(id(b), 29 | 33) { continue; } let d = (meta(b) & 7) as usize; let quer = self.quer_abrir(p, b); let frente = p.mais(DIR[d]);
            if quer && meta(b) & 8 == 0 { let Some((anda, quebra)) = self.carga(frente, d, p, false) else { continue }; self.leva(anda, quebra, d); self.mundo.poe(p, b | 8); self.mundo.poe(frente, e(36, 0)); self.moveis.push(Movel { p: frente, e: e(34, d as u16 | if id(b) == 29 { 8 } else { 0 }), d, t: 0, parado: false }); self.toca("pistao_sai", p); }
            else if !quer && meta(b) & 8 != 0 {
                // o que ainda estava a caminho chega já
                if let Some(k) = self.moveis.iter().position(|m| m.p == frente) { let m = self.moveis.swap_remove(k); if id(m.e) != 34 { self.mundo.poe(m.p, m.e); } }
                let longe = frente.mais(DIR[d]); let mut soltou = false; if id(b) == 29 && let Some(k) = self.moveis.iter().position(|m| m.p == longe && m.d == d) { let m = self.moveis.swap_remove(k); self.mundo.poe(m.p, m.e); soltou = true; }
                if matches!(id(self.mundo.bloco(frente)), 34 | 36) { self.mundo.poe(frente, 0); } self.mundo.poe(p, e(36, 0)); self.moveis.push(Movel { p, e: b & !8, d: d ^ 1, t: 0, parado: true });
                if id(b) == 29 && !soltou && self.reage(self.mundo.bloco(longe)) == 1 && let Some((anda, quebra)) = self.carga(longe, d ^ 1, p, true) { self.leva(anda, quebra, d ^ 1); } self.toca("pistao_entra", p);
            }
        }
    }
    /// Os blocos a caminho andam meio bloco por tick e levam quem estiver na frente.
    pub fn moveis_tick(&mut self) {
        let mut v = core::mem::take(&mut self.moveis); let mut chegou = Vec::new(); v.retain_mut(|m| { if m.t >= 2 { chegou.push(*m); false } else { m.t += 1; true } });
        for m in chegou { if id(self.mundo.bloco(m.p)) == 36 { let dado = self.mundo.dados.get(&m.p).copied(); self.mundo.poe(m.p, m.e); if let Some(v) = dado { self.mundo.dados.insert(m.p, v); } if matches!(id(m.e), 29 | 33) { let b = self.mundo.bloco(m.p); self.redstone_avisa(m.p, b); } } }
        for m in &v { if m.parado { continue; } let k = f64::from(m.t) * 0.5 - 1.0; let o: [f64; 3] = core::array::from_fn(|i| f64::from([m.p.x, m.p.y, m.p.z][i]) + f64::from(DIR[m.d][i]) * k); let e = m.d_eixo(); let s = f64::from(DIR[m.d][e]);
            let empurra = |c: [f64; 6]| -> f64 { if (0..3).all(|i| c[i] < o[i] + 1.0 - 1e-4 && c[i + 3] > o[i] + 1e-4) { if s > 0.0 { o[e] + 1.0 - c[e] } else { o[e] - c[e + 3] } } else { 0.0 } }; let mola = id(m.e) == 165;
            let f = empurra(self.jogador.caixa()); if f != 0.0 { let mut d = [0.0; 3]; d[e] = f.clamp(-1.0, 1.0); self.jogador.pos[e] += d[e]; if mola { self.jogador.vel[e] = s; } else if self.jogador.vel[e] * s < 0.0 { self.jogador.vel[e] = 0.0; } self.jogador.queda = 0.0; } for b in &mut self.bichos { let f = empurra(b.caixa()); if f != 0.0 { b.pos[e] += f.clamp(-1.0, 1.0); if mola { b.vel[e] = s; } else if b.vel[e] * s < 0.0 { b.vel[e] = 0.0; } } } for b in &mut self.soltos { let q = b.pos; let f = empurra([q[0] - 0.125, q[1], q[2] - 0.125, q[0] + 0.125, q[1] + 0.25, q[2] + 0.125]); if f != 0.0 { b.pos[e] += f; if mola { b.vel[e] = s; } } } }
        v.append(&mut self.moveis); self.moveis = v;
    }
    // --- ejetor, liberador e funil
    fn dispensa(&mut self, p: BlockPos, b: Estado) {
        let l = (p.x, p.y, p.z); let Some(c) = self.posse.cont.get(&l) else { return }; let cheias: Vec<usize> = (0..c.v.len()).filter(|i| !c.v[*i].vazia()).collect(); if cheias.is_empty() { self.toca("falha", p); return; } let k = cheias[self.acaso(cheias.len() as u32) as usize]; let i = self.posse.cont[&l].v[k]; let d = (meta(b) & 7).min(5) as usize; let q = p.mais(DIR[d]); let v = self.mundo.bloco(q);
        let tira = |s: &mut Self| { if let Some(c) = s.posse.cont.get_mut(&l) { c.v[k].tira(1); } }; let troca = |s: &mut Self, n: Pilha| { if let Some(c) = s.posse.cont.get_mut(&l) { c.v[k].tira(1); if c.v[k].vazia() { c.v[k] = n; } else if let Some(x) = c.v.iter_mut().find(|x| x.vazia()) { *x = n; } } }; self.toca("clique", p);
        let boca: [f64; 3] = core::array::from_fn(|n| f64::from([p.x, p.y, p.z][n]) + 0.5 + f64::from(DIR[d][n]) * 0.7); let dir = DIR[d].map(f64::from);
        if id(b) == 158 { let mut um = i.com(1); if tem_vagas(v) > 0 { um = self.poe_em(q, um, d ^ 1); if um.vazia() { tira(self); } return; } tira(self); self.cospe(boca, dir, um); return; }
        match i.id {
            262 | 332 | 344 => { tira(self); self.lanca(boca, [dir[0], dir[1] + 0.1, dir[2]], 1.1, 6.0, 2.0, false, i.id); }
            326 | 327 if self.mundo.reg.cede(v) => { self.mundo.poe(q, e(if i.id == 326 { AGUA } else { LAVA }, 0)); troca(self, pilha(325, 0, 1)); } 325 if matches!(id(v), 8..=11) && meta(v) == 0 => { self.mundo.poe(q, 0); troca(self, pilha(if id(v) < 10 { 326 } else { 327 }, 0, 1)); }
            259 if id(v) == TNT => self.acende(q, 80), 259 | 385 if v == 0 => { self.mundo.poe(q, e(FOGO, 0)); if i.id == 385 { tira(self); } else if let Some(c) = self.posse.cont.get_mut(&l) { c.v[k].dano += 1; if c.v[k].dano >= 64 { c.v[k] = NADA; } } } TNT if v == 0 => { tira(self); self.acende(q, 80); }
            351 if i.dano == 15 && self.aduba(q) => tira(self), _ => { tira(self); self.cospe(boca, dir, i.com(1)); }
        }
    }
    fn cospe(&mut self, o: [f64; 3], d: [f64; 3], i: Pilha) { let f = self.quebrado() * 0.1 + 0.2; let mut g = || (self.quebrado() + self.quebrado() - 1.0) * 0.045; let v = [d[0] * f + g(), 0.2 + g(), d[2] * f + g()]; self.solta_item([o[0], o[1] - if d[1] == 0.0 { 0.16 } else { 0.125 }, o[2]], v, i, 10); }
    pub fn contem(&mut self, p: BlockPos) -> Option<&mut Cont> { let n = tem_vagas(self.mundo.bloco(p)); if n == 0 { return None; } Some(self.posse.cont.entry((p.x, p.y, p.z)).or_insert_with(|| Cont { v: vec![NADA; n], ..Default::default() })) }
    /// Põe num recipiente entrando pela face `f`. Devolve o que não coube.
    fn poe_em(&mut self, p: BlockPos, i: Pilha, f: usize) -> Pilha {
        let max = self.posse.itens.max(i); let forno = tem_vagas(self.mundo.bloco(p)) == 3; let Some(c) = self.contem(p) else { return i }; let ordem: Vec<usize> = if forno { if f == 1 { vec![0] } else if crate::itens::queima(i) > 0 { vec![1] } else { return i; } } else { (0..c.v.len()).collect() }; let r = crate::inventario::Posse::junta(&mut c.v, &ordem, i, max); if r != i { self.mexeu(p); } r
    }
    /// O conteúdo mudou: comparadores em volta conferem.
    pub fn mexeu(&mut self, p: BlockPos) { for d in 2..6 { for n in 1..3 { let q = p.mais(DIR[d].map(|v| v * n)); let b = self.mundo.bloco(q); if matches!(id(b), 149 | 150) { self.redstone_avisa(q, b); break; } if !self.mundo.reg.conduz(b) { break; } } } }
    /// A cada oito ticks o funil empurra um item e puxa outro.
    pub fn funis_tick(&mut self) {
        if self.tempo_total % 8 != 0 { return; } let v: Vec<BlockPos> = self.posse.cont.iter().filter(|c| c.1.v.len() == 5).map(|c| BlockPos { x: c.0.0, y: c.0.1, z: c.0.2 }).collect();
        for p in v {
            let b = self.mundo.bloco(p); if id(b) != 154 || meta(b) & 8 != 0 { continue; } let l = (p.x, p.y, p.z); let f = match meta(b) & 7 { 0 | 1 => 0, k => (k as usize).min(5) }; let q = p.mais(DIR[f]); let mut mudou = false;
            if tem_vagas(self.mundo.bloco(q)) > 0 && let Some(k) = self.posse.cont[&l].v.iter().position(|i| !i.vazia()) { let i = self.posse.cont[&l].v[k].com(1); if self.poe_em(q, i, f ^ 1).vazia() { if let Some(c) = self.posse.cont.get_mut(&l) { c.v[k].tira(1); } mudou = true; } }
            let cima = p.mais([0, 1, 0]); let de = tem_vagas(self.mundo.bloco(cima));
            if de > 0 { if let Some(c) = self.contem(cima) { let ks: Vec<usize> = if de == 3 { vec![2] } else { (0..de).collect() }; for k in ks { let i = c.v.get(k).copied().unwrap_or(NADA); if i.vazia() { continue; } if self.recolhe(l, i.com(1)).vazia() { if let Some(c) = self.contem(cima) { c.v[k].tira(1); } self.mexeu(cima); mudou = true; } break; } } }
            else if !self.mundo.reg.tapa(self.mundo.bloco(cima)) { for k in 0..self.soltos.len() { let s = self.soltos[k]; if s.i.vazia() || (s.pos[0] - f64::from(p.x) - 0.5).abs() > 0.62 || (s.pos[2] - f64::from(p.z) - 0.5).abs() > 0.62 || !(f64::from(p.y) + 0.6..f64::from(p.y) + 2.0).contains(&s.pos[1]) { continue; } let r = self.recolhe(l, s.i); if r != s.i { self.soltos[k].i = r; mudou = true; break; } } self.soltos.retain(|s| !s.i.vazia()); }
            if mudou { self.mexeu(p); }
        }
    }
    fn recolhe(&mut self, l: (i32, i32, i32), i: Pilha) -> Pilha { let max = self.posse.itens.max(i); self.posse.cont.get_mut(&l).map_or(i, |c| crate::inventario::Posse::junta(&mut c.v, &[0, 1, 2, 3, 4], i, max)) }
}
impl Movel { pub fn d_eixo(&self) -> usize { [1, 1, 2, 2, 0, 0][self.d] } /// Onde está neste quadro, em relação ao destino
    pub fn falta(&self, parcial: f32) -> f32 { if self.parado { 0.0 } else { ((f32::from(self.t) - 1.0 + parcial).max(0.0) * 0.5).min(1.0) - 1.0 } } }
trait Resto { fn rem_euclid_(self, m: f32) -> f32; }
impl Resto for f32 { fn rem_euclid_(self, m: f32) -> f32 { let r = libm::fmodf(self, m); if r < 0.0 { r + m } else { r } } }
#[allow(unused)] fn _usa() { let _ = (formas::SO, aceita_fio); }
#[cfg(test)]
mod testes {
    use super::*; use crate::jogo::{Comandos, testes::{p, passa, plano}};
    fn longe() -> Jogo { let mut g = plano(); g.jogador.pos = [30.5, 4.0, 30.5]; g }
    fn usa(g: &mut Jogo, q: BlockPos) { let b = g.mundo.bloco(q); assert!(g.redstone_usa(q, b, false)); }
    #[test]
    fn fio_perde_um_por_bloco_e_acende_a_lampada() {
        let mut g = longe(); g.mundo.poe(p(0, 4, 0), e(69, 5)); for x in 1..18 { g.mundo.poe(p(x, 4, 0), e(FIO, 0)); } g.mundo.poe(p(15, 4, 1), e(123, 0)); g.mundo.poe(p(18, 4, 0), e(123, 0)); g.mundo.poe(p(5, 4, 1), e(123, 0)); passa(&mut g, 2); usa(&mut g, p(0, 4, 0)); passa(&mut g, 2);
        for x in 1..18 { assert_eq!(i32::from(meta(g.mundo.bloco(p(x, 4, 0)))), (16 - x).max(0), "{x}"); } assert_eq!(id(g.mundo.bloco(p(5, 4, 1))), 123, "fio reto não liga quem está de lado"); assert_eq!(id(g.mundo.bloco(p(18, 4, 0))), 123);
        g.mundo.poe(p(6, 4, 0), 0); passa(&mut g, 2); assert_eq!(meta(g.mundo.bloco(p(7, 4, 0))), 0); usa(&mut g, p(0, 4, 0)); passa(&mut g, 2); assert_eq!(meta(g.mundo.bloco(p(1, 4, 0))), 0);
        let mut g = longe(); g.mundo.poe(p(0, 4, 0), e(152, 0)); g.mundo.poe(p(1, 4, 0), e(FIO, 0)); g.mundo.poe(p(2, 4, 0), e(123, 0)); passa(&mut g, 2); assert_eq!(id(g.mundo.bloco(p(2, 4, 0))), 124); g.mundo.poe(p(0, 4, 0), 0); passa(&mut g, 2); assert_eq!(id(g.mundo.bloco(p(2, 4, 0))), 124); passa(&mut g, 4); assert_eq!(id(g.mundo.bloco(p(2, 4, 0))), 123, "apaga depois de 4 ticks");
    }
    #[test]
    fn tocha_inverte_e_relogio_queima() {
        let mut g = longe(); g.mundo.poe(p(0, 4, 0), e(PEDRA, 0)); g.mundo.poe(p(1, 4, 0), e(76, 1)); g.mundo.poe(p(-1, 4, 0), e(69, 2)); passa(&mut g, 4); assert_eq!(id(g.mundo.bloco(p(1, 4, 0))), 76); usa(&mut g, p(-1, 4, 0)); passa(&mut g, 4); assert_eq!(id(g.mundo.bloco(p(1, 4, 0))), 75, "alavanca no bloco apaga a tocha"); usa(&mut g, p(-1, 4, 0)); passa(&mut g, 4); assert_eq!(id(g.mundo.bloco(p(1, 4, 0))), 76);
        // tocha que se apaga sozinha pelo fio em cima do bloco: queima depois de oito
        g.mundo.poe(p(1, 5, 0), e(PEDRA, 0)); g.mundo.poe(p(0, 5, 0), e(FIO, 0)); passa(&mut g, 60); assert_eq!(id(g.mundo.bloco(p(1, 4, 0))), 75); assert!(g.queimas.len() <= 8);
    }
    #[test]
    fn repetidor_atrasa_trava_e_comparador_subtrai() {
        for n in 0..4u16 { let mut g = longe(); g.mundo.poe(p(1, 4, 0), e(93, 3 | n << 2)); /* leste: entra por leste, sai para oeste */ passa(&mut g, 2); assert_eq!(eixo_rele(e(93, 3)), 5); g.mundo.poe(p(2, 4, 0), e(152, 0)); let mut t = 0; while id(g.mundo.bloco(p(1, 4, 0))) != 94 { passa(&mut g, 1); t += 1; assert!(t < 20); } assert_eq!(t, 1 + (u32::from(n) + 1) * 2); }
        let mut g = longe(); g.mundo.poe(p(1, 4, 0), e(149, 3)); g.mundo.poe(p(2, 4, 0), e(152, 0)); g.mundo.poe(p(0, 4, 0), e(FIO, 0)); passa(&mut g, 6); assert_eq!(meta(g.mundo.bloco(p(0, 4, 0))), 15);
        g.mundo.poe(p(1, 4, 1), e(FIO, 0)); for z in 2..7 { g.mundo.poe(p(1, 4, z), e(FIO, 0)); } g.mundo.poe(p(1, 4, 7), e(152, 0)); usa(&mut g, p(1, 4, 0)); passa(&mut g, 8); assert_eq!(meta(g.mundo.bloco(p(1, 4, 1))), 10); assert_eq!(meta(g.mundo.bloco(p(0, 4, 0))), 5, "15 - 10");
        let mut g = longe(); g.mundo.poe(p(2, 4, 0), e(BAU, 2)); g.contem(p(2, 4, 0)).unwrap().v[0] = pilha(1, 0, 64); g.mundo.poe(p(1, 4, 0), e(149, 3)); g.mundo.poe(p(0, 4, 0), e(FIO, 0)); passa(&mut g, 6); assert_eq!(meta(g.mundo.bloco(p(0, 4, 0))), 1); g.contem(p(2, 4, 0)).unwrap().v.fill(pilha(1, 0, 64)); g.mexeu(p(2, 4, 0)); passa(&mut g, 6); assert_eq!(meta(g.mundo.bloco(p(0, 4, 0))), 15);
        let mut g = longe(); g.mundo.poe(p(1, 4, 0), e(93, 3)); g.mundo.poe(p(1, 4, 1), e(94, 0)); g.mundo.poe(p(1, 4, 2), e(152, 0)); passa(&mut g, 4); assert!(g.travado(p(1, 4, 0), g.mundo.bloco(p(1, 4, 0)))); g.mundo.poe(p(2, 4, 0), e(152, 0)); passa(&mut g, 6); assert_eq!(id(g.mundo.bloco(p(1, 4, 0))), 93, "travado não muda");
    }
    #[test]
    fn pistao_empurra_doze_puxa_um_e_nao_move_obsidiana() {
        let mut g = longe(); g.mundo.poe(p(0, 4, 0), e(33, 5)); for x in 1..13 { g.mundo.poe(p(x, 4, 0), e(PEDRA, 0)); } passa(&mut g, 2); g.mundo.poe(p(0, 4, 1), e(152, 0)); passa(&mut g, 6); assert_eq!((g.mundo.bloco(p(0, 4, 0)), g.mundo.bloco(p(1, 4, 0)), g.mundo.bloco(p(13, 4, 0))), (e(33, 13), e(34, 5), e(PEDRA, 0))); assert!(g.moveis.is_empty());
        g.mundo.poe(p(0, 4, 1), 0); passa(&mut g, 6); assert_eq!((g.mundo.bloco(p(0, 4, 0)), g.mundo.bloco(p(1, 4, 0)), g.mundo.bloco(p(2, 4, 0))), (e(33, 5), 0, e(PEDRA, 0))); g.mundo.poe(p(1, 4, 0), e(PEDRA, 0)); g.mundo.poe(p(0, 4, 1), e(152, 0)); passa(&mut g, 6); assert_eq!(g.mundo.bloco(p(0, 4, 0)), e(33, 5), "treze não andam");
        let mut g = longe(); g.mundo.poe(p(0, 4, 0), e(29, 1)); g.mundo.poe(p(0, 5, 0), e(TABUAS, 2)); g.mundo.poe(p(1, 4, 0), e(152, 0)); passa(&mut g, 6); assert_eq!(g.mundo.bloco(p(0, 6, 0)), e(TABUAS, 2)); g.mundo.poe(p(1, 4, 0), 0); passa(&mut g, 6); assert_eq!((g.mundo.bloco(p(0, 5, 0)), g.mundo.bloco(p(0, 6, 0)), g.mundo.bloco(p(0, 4, 0))), (e(TABUAS, 2), 0, e(29, 1)));
        g.mundo.poe(p(0, 6, 0), e(OBSIDIANA, 0)); g.mundo.poe(p(1, 4, 0), e(152, 0)); passa(&mut g, 6); assert_eq!(g.mundo.bloco(p(0, 4, 0)), e(29, 1));
        let mut g = longe(); g.mundo.poe(p(0, 4, 0), e(29, 1)); g.mundo.poe(p(0, 5, 0), e(165, 0)); g.mundo.poe(p(1, 5, 0), e(TABUAS, 0)); g.mundo.poe(p(-1, 4, 0), e(152, 0)); passa(&mut g, 6); assert_eq!((g.mundo.bloco(p(0, 6, 0)), g.mundo.bloco(p(1, 6, 0))), (e(165, 0), e(TABUAS, 0)), "slime leva o do lado");
        let mut g = longe(); g.jogador.pos = [0.5, 5.0, 0.5]; g.mundo.poe(p(0, 4, 0), e(33, 1)); g.mundo.poe(p(1, 4, 0), e(152, 0)); passa(&mut g, 8); assert!((g.jogador.pos[1] - 6.0).abs() < 0.05, "{}", g.jogador.pos[1]);
    }
    #[test]
    fn porta_botao_placa_e_observador() {
        let mut g = longe(); g.mundo.poe(p(0, 4, 0), e(71, 0)); g.mundo.poe(p(0, 5, 0), e(71, 8)); g.mundo.poe(p(1, 4, 0), e(70, 0)); passa(&mut g, 2); g.jogador.pos = [1.5, 4.0, 0.5]; passa(&mut g, 3); assert_eq!((g.mundo.bloco(p(0, 4, 0)), g.mundo.bloco(p(1, 4, 0))), (e(71, 4), e(70, 1))); g.jogador.pos = [30.5, 4.0, 30.5]; passa(&mut g, 24); assert_eq!((g.mundo.bloco(p(0, 4, 0)), g.mundo.bloco(p(1, 4, 0))), (e(71, 0), e(70, 0)));
        g.mundo.poe(p(5, 4, 5), e(77, 5)); passa(&mut g, 1); usa(&mut g, p(5, 4, 5)); passa(&mut g, 18); assert_eq!(meta(g.mundo.bloco(p(5, 4, 5))), 13); passa(&mut g, 3); assert_eq!(meta(g.mundo.bloco(p(5, 4, 5))), 5);
        g.mundo.poe(p(8, 4, 8), e(218, 5)); g.mundo.poe(p(7, 4, 8), e(FIO, 0)); passa(&mut g, 8); g.mundo.poe(p(9, 4, 8), e(PEDRA, 0)); let mut viu = 0; for _ in 0..8 { passa(&mut g, 1); viu += u32::from(meta(g.mundo.bloco(p(7, 4, 8))) == 15); } assert_eq!(viu, 2, "pulso de dois ticks");
    }
    #[test]
    fn funil_ejetor_linha_e_salvar() {
        let mut g = longe(); g.mundo.poe(p(0, 6, 0), e(BAU, 2)); g.mundo.poe(p(0, 5, 0), e(154, 0)); g.mundo.poe(p(0, 4, 0), e(BAU, 2)); g.contem(p(0, 6, 0)).unwrap().v[3] = pilha(264, 0, 5); passa(&mut g, 70); assert_eq!(g.posse.cont[&(0, 4, 0)].v[0], pilha(264, 0, 5));
        g.mundo.poe(p(5, 4, 0), e(23, 5)); passa(&mut g, 1); g.contem(p(5, 4, 0)).unwrap().v[0] = pilha(262, 0, 3); g.mundo.poe(p(5, 4, 1), e(152, 0)); passa(&mut g, 8); assert_eq!((g.flechas.len(), g.posse.cont[&(5, 4, 0)].v[0].n), (1, 2)); passa(&mut g, 20); assert_eq!(g.flechas.len(), 1, "um disparo por pulso");
        g.mundo.poe(p(-5, 4, 5), e(PEDRA, 0)); g.mundo.poe(p(1, 4, 5), e(PEDRA, 0)); g.mundo.poe(p(-4, 4, 5), e(131, 3)); g.mundo.poe(p(0, 4, 5), e(131, 1)); for x in -3..0 { g.mundo.poe(p(x, 4, 5), e(132, 0)); } passa(&mut g, 2); assert_eq!(meta(g.mundo.bloco(p(0, 4, 5))), 1 | 4); g.jogador.pos = [-1.5, 4.0, 5.5]; passa(&mut g, 2); assert_eq!(meta(g.mundo.bloco(p(0, 4, 5))), 1 | 12);
        let h = Jogo::abre(&g.texto_salvo()).unwrap(); assert_eq!(h.posse.cont, g.posse.cont); assert_eq!(h.agenda.v.len(), g.agenda.v.len()); assert_eq!(h.mundo.dados, g.mundo.dados);
    }
    #[test]
    fn trilho_faz_curva_e_tnt_acende() {
        let mut g = longe(); for q in [p(0, 4, 0), p(1, 4, 0), p(1, 4, 1)] { g.mundo.poe(q, e(66, 0)); g.trilho(q, true); } assert_eq!((g.mundo.bloco(p(0, 4, 0)), g.mundo.bloco(p(1, 4, 0)), g.mundo.bloco(p(1, 4, 1))), (e(66, 1), e(66, 7), e(66, 0))); passa(&mut g, 2);
        g.mundo.poe(p(10, 4, 10), e(TNT, 0)); passa(&mut g, 1); g.mundo.poe(p(11, 4, 10), e(152, 0)); passa(&mut g, 2); assert_eq!((g.mundo.bloco(p(10, 4, 10)), g.pavios.len()), (0, 1)); let _ = Comandos::default();
    }
}
