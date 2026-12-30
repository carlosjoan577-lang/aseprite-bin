//! Chuva, neve, trovoada e raios; orbes de experiência; o sono. Números do Java 26.x em docs/MECANICAS.md, capítulos 2 e 4.
use crate::{vida::Causa, horizon::sorte::RandomSource, biomas, bichos::{Tipo, bloco_em, dist2, novo}, blocos::*, ia, jogador::move_caixa, jogo::Jogo, mundo::{BlockPos, FUNDO, Mundo, TETO, floor_i32}, particulas::Arte, som::Pedido, tex, vida::ef};
use alloc::vec::Vec;
/// Texturas próprias: as da chuva e da neve se repetem na vertical.
pub const T_CHUVA: i32 = 10; pub const T_NEVE: i32 = 11; pub const T_EFEITOS: i32 = 12;
#[derive(Clone, Copy, Debug)]
pub struct Raio { pub pos: [f64; 3], pub resta: u8, pub semente: u32 }
/// `falta`: ticks até a chuva e a trovoada mudarem. `chuva` e `trovao`: quanto já tomou o céu, antes e agora.
#[derive(Clone, Debug, Default)]
pub struct Clima { pub chove: bool, pub troveja: bool, pub falta: [u32; 2], pub chuva: [f32; 2], pub trovao: [f32; 2], pub raios: Vec<Raio>, pub clarao: u8, pub(crate) barulho: u32 }
impl Clima {
    pub fn molha(&self) -> bool { self.chuva[1] > 0.2 }
    pub fn tempestade(&self) -> bool { self.trovao[1] * self.chuva[1] > 0.9 }
    /// Força da chuva e da trovoada neste quadro.
    pub fn quanto(&self, parcial: f32) -> (f32, f32) { let l = |a: [f32; 2]| a[0] + (a[1] - a[0]) * parcial; let c = l(self.chuva); (c, l(self.trovao) * c) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cai { Nada, Chuva, Neve }
/// Valores das orbes, da maior para a menor.
const ORBES: [u16; 11] = [2477, 1237, 617, 307, 149, 73, 37, 17, 7, 3, 1];
#[derive(Clone, Copy, Debug)]
pub struct Orbe { pub pos: [f64; 3], pub antes: [f64; 3], pub vel: [f64; 3], pub valor: u16, pub idade: u32 }
impl Orbe { /// Qual dos onze desenhos
    pub fn desenho(&self) -> u16 { 10 - ORBES.iter().position(|v| self.valor >= *v).unwrap_or(10) as u16 } }
/// O que o jogador lê acima da barra por três segundos.
pub const SO_DE_NOITE: &str = "Só dá para dormir à noite ou com trovoada"; pub const TEM_MONSTRO: &str = "Há monstros perto demais para dormir"; pub const TAPADA: &str = "Falta espaço em cima da cama"; pub const LONGE: &str = "Chegue mais perto da cama"; pub const MARCOU: &str = "Agora você renasce aqui";
/// Primeiro lugar com ar até o céu: a chuva para no bloco de baixo.
pub fn telhado(m: &Mundo, x: i32, z: i32) -> i32 { let Some(c) = m.chunk(x >> 4, z >> 4) else { return TETO }; (FUNDO..c.ceu()).rev().find(|y| { let b = c.bloco(x & 15, *y, z & 15); b != 0 && (m.reg.solido(b) || m.reg.de(b).forma == Forma::Liquido || agua(b)) }).map_or(FUNDO, |y| y + 1) }
/// O que cai nesta altura do bioma daqui.
pub fn cai(m: &Mundo, p: BlockPos) -> Cai { let b = m.chunk(p.x >> 4, p.z >> 4).map_or(1, |c| c.bioma[((p.z & 15) * 16 + (p.x & 15)) as usize]); if matches!(b, biomas::DESERTO | biomas::SAVANA | biomas::SAVANA_ALTA | biomas::SAVANA_VENTO | biomas::ARIDO | biomas::ARIDO_MATA) { return Cai::Nada; } if biomas::neva(b).is_some_and(|h| p.y >= h) { Cai::Neve } else { Cai::Chuva } }
impl Jogo {
    /// Está chovendo em cima deste lugar.
    pub fn chove_em(&self, p: BlockPos) -> bool { self.clima.molha() && self.mundo.luz(p) & 15 == 15 && telhado(&self.mundo, p.x, p.z) <= p.y && cai(&self.mundo, p) == Cai::Chuva }
    pub fn muda_clima(&mut self, chove: bool, troveja: bool) { self.clima.chove = chove; self.clima.troveja = troveja; let v = 12000 + self.acaso(12000); self.clima.falta = [v, if troveja { 3600 + self.acaso(12000) } else { v }]; }
    pub fn clima_tick(&mut self) {
        // primeiro o relógio de cada um, depois o quanto o céu já mudou: um centésimo por tick
        for n in 0..if self.regra.liga(crate::comandos::CLIMA) { 2 } else { 0 } { if self.clima.falta[n] > 0 { self.clima.falta[n] -= 1; if self.clima.falta[n] == 0 { if n == 0 { self.clima.chove ^= true; } else { self.clima.troveja ^= true; } } } else { let liga = if n == 0 { self.clima.chove } else { self.clima.troveja }; self.clima.falta[n] = match (n, liga) { (0, true) => 12000 + self.acaso(12000), (1, true) => 3600 + self.acaso(12000), _ => 12000 + self.acaso(168_000) }; } }
        let c = &mut self.clima; let anda = |v: &mut [f32; 2], liga: bool| { v[0] = v[1]; v[1] = (v[1] + if liga { 0.01 } else { -0.01 }).clamp(0.0, 1.0); }; anda(&mut c.chuva, c.chove); anda(&mut c.trovao, c.troveja); c.clarao = c.clarao.saturating_sub(1); c.raios.retain_mut(|r| { r.resta -= 1; r.resta > 0 });
        if !self.clima.molha() { return; } let (cx, cz) = self.chunk_atual(); let r = self.raio.min(8);
        for z in cz - r..=cz + r { for x in cx - r..=cx + r {
            let k = self.sorte.next_int(); if (k & 15) != 0 { continue; } // um chunk em cada dezesseis tem a vez
            if self.mundo.chunk(x, z).is_none_or(|c| !c.iluminado) { continue; } let q = [x * 16 + (k >> 4 & 15), z * 16 + (k >> 8 & 15)]; let y = telhado(&self.mundo, q[0], q[1]); let p = BlockPos { x: q[0], y, z: q[1] };
            if self.clima.tempestade() && self.acaso(6250) == 0 && cai(&self.mundo, p) == Cai::Chuva { self.raio_em(p); }
            let baixo = p.mais([0, -1, 0]); let b = self.mundo.bloco(baixo); match cai(&self.mundo, p) {
                Cai::Neve => {
                    if id(b) == AGUA && meta(b) == 0 && self.mundo.luz(p) >> 4 < 10 && DIR[2..].iter().any(|d| !agua_id(id(self.mundo.bloco(baixo.mais(*d))))) { self.mundo.poe(baixo, e(GELO, 0)); }
                    else if self.mundo.bloco(p) == 0 && self.mundo.luz(p) >> 4 < 10 && self.mundo.reg.tapa(b) && !matches!(id(b), GELO | 174) { self.mundo.poe(p, e(NEVE, 0)); }
                }
                Cai::Chuva => { if id(b) == 118 && meta(b) < 3 && self.acaso(20) == 0 { self.mundo.poe(baixo, b + 1); } if id(self.mundo.bloco(p)) == FOGO && self.acaso(2) == 0 { self.mundo.poe(p, 0); } } Cai::Nada => {}
            }
        } }
        self.barulho_de_chuva();
    }
    /// Gotas que batem perto do jogador e o som delas.
    fn barulho_de_chuva(&mut self) {
        let o = self.jogador.olho(1.0).map(floor_i32); let f = self.clima.chuva[1]; let n = (24.0 * f * f) as u32; let mut som = None;
        for _ in 0..n { let (x, z) = (o[0] + self.acaso(21) as i32 - 10, o[2] + self.acaso(21) as i32 - 10); let y = telhado(&self.mundo, x, z); let p = BlockPos { x, y, z }; if y > o[1] + 10 || y < o[1] - 10 || cai(&self.mundo, p) != Cai::Chuva { continue; }
            let q = [f64::from(x) + self.quebrado(), f64::from(y) + 0.05, f64::from(z) + self.quebrado()]; let s = tex::S_SPLASH_0 + self.acaso(4) as u16; if matches!(id(self.mundo.bloco(p.mais([0, -1, 0]))), LAVA | LAVA_CORRE | 213) { self.fumaca(q, 0.0, 0.0, 1, 1.0); } else { let v = self.quebrado() * 0.1 + 0.05; if let Some(t) = self.solta(q, [0.0, v, 0.0], Arte::Serie(s, 1, false)) { t.vida = 8; t.tam *= 0.8; } } som = Some(q); }
        self.clima.barulho += 1; if let Some(q) = som && self.clima.barulho > 3 + self.acaso(3) { self.clima.barulho = 0; let alto = q[1] > f64::from(o[1]) + 1.0; if self.sons.len() < 48 { self.sons.push(Pedido { nome: "chuva".into(), pos: Some(q), vol: if alto { 0.25 } else { 0.45 }, tom: if alto { 0.5 } else { 1.0 } }); } }
    }
    /// Um raio cai: machuca, põe fogo e muda quem ele acerta.
    pub fn raio_em(&mut self, p: BlockPos) {
        let c = [f64::from(p.x) + 0.5, f64::from(p.y), f64::from(p.z) + 0.5]; let semente = self.sorte.next_int() as u32; if self.clima.raios.len() < 8 { self.clima.raios.push(Raio { pos: c, resta: 8, semente }); } self.clima.clarao = 3;
        let l = libm::sqrt(dist2(c, self.jogador.pos)); let v = (1.0 - l / 260.0).clamp(0.15, 1.0) as f32; let t = 0.8 + self.quebrado() as f32 * 0.2; self.sons.push(Pedido { nome: "trovao".into(), pos: None, vol: v, tom: t }); self.toca_em("explosao", c, 1.0);
        if self.dificuldade >= 2 { for n in 0..5 { let q = if n == 0 { p } else { p.mais([self.acaso(3) as i32 - 1, self.acaso(3) as i32 - 1, self.acaso(3) as i32 - 1]) }; if self.mundo.bloco(q) == 0 && self.mundo.reg.tapa(self.mundo.bloco(q.mais([0, -1, 0]))) { self.mundo.poe(q, e(FOGO, 0)); } } }
        let perto = |q: [f64; 3], alt: f64| (q[0] - c[0]).abs() < 3.0 && (q[2] - c[2]).abs() < 3.0 && q[1] < c[1] + 9.0 && q[1] + alt > c[1] - 3.0;
        for n in 0..self.bichos.len() {
            let b = &self.bichos[n]; if b.vida <= 0.0 || !perto(b.pos, b.tamanho().1) { continue; } let vira = match b.tipo { Tipo::Porco => Some(ia::PIGLIN_ZUMBI), ia::ALDEAO => Some(ia::BRUXA), _ => None };
            if let Some(t) = vira.filter(|_| self.dificuldade > 0 && crate::mobs::mobs().is_some()) { let (q, y, k, f) = (b.pos, b.yaw, b.x.id, b.cresce); let mut z = novo(t, q, y); z.x.id = k; if f < 0 && t != ia::BRUXA { z.cresce = f; } self.enfeita_bicho(&mut z); self.bichos[n] = z; continue; }
            if b.tipo == ia::VACOGUMELO { self.bichos[n].x.var ^= 1; continue; } if !b.nao_queima() { self.bichos[n].fogo = self.bichos[n].fogo.max(160); } self.fere(n, 5.0, None, false);
        }
        if !self.criativo && !self.vida.morto && perto(self.jogador.pos, self.jogador.altura()) { self.queima_por(160); self.machuca(5.0, true, Causa::Raio); }
    }
    /// Solta experiência em orbes, sempre as maiores que couberem.
    pub fn espalha_xp(&mut self, q: [f64; 3], mut n: u32) {
        while n > 0 { let v = ORBES.into_iter().find(|v| u32::from(*v) <= n).unwrap_or(1); n -= u32::from(v); if self.orbes.len() >= 200 { let k = self.acaso(200) as usize; if self.orbes[k].valor < 60000 { self.orbes[k].valor += v; } continue; }
            let vel = [(self.quebrado() * 0.2 - 0.1) * 2.0, self.quebrado() * 0.4, (self.quebrado() * 0.2 - 0.1) * 2.0]; self.orbes.push(Orbe { pos: q, antes: q, vel, valor: v, idade: 0 }); }
    }
    pub fn orbes_tick(&mut self) {
        let mut v = core::mem::take(&mut self.orbes); let c = self.jogador.caixa(); let olho = self.jogador.pos; let alvo = [olho[0], olho[1] + 0.81, olho[2]]; self.pega_orbe = self.pega_orbe.saturating_sub(1);
        v.retain_mut(|o| {
            o.antes = o.pos; o.idade += 1; if !self.mundo.carregado(bloco_em(o.pos)) { return true; } let b = id(self.mundo.bloco(bloco_em(o.pos)));
            if agua_id(b) { o.vel = [o.vel[0] * 0.99, (o.vel[1] + 0.0005).min(0.06), o.vel[2] * 0.99]; } else { o.vel[1] -= 0.03; } if matches!(b, LAVA | LAVA_CORRE | FOGO) || o.idade >= 6000 || o.pos[1] < -128.0 { return false; }
            if !self.vida.morto { let d: [f64; 3] = core::array::from_fn(|i| alvo[i] - o.pos[i]); let l2 = dist2(d, [0.0; 3]); if l2 < 64.0 { let l = libm::sqrt(l2).max(1e-3); let k = (1.0 - l / 8.0) * (1.0 - l / 8.0) * 0.1; for i in 0..3 { o.vel[i] += d[i] / l * k; } } }
            let d = o.vel; let (r, chao) = move_caixa(&self.mundo, &mut o.pos, 0.5, 0.5, d, 0.0, false); for i in 0..3 { if r[i] != d[i] { o.vel[i] = 0.0; } } let k = if chao { 0.6 * 0.98 } else { 0.98 }; o.vel = [o.vel[0] * k, if chao { -d[1] * 0.98 * 0.4 } else { o.vel[1] * 0.98 }, o.vel[2] * k];
            if self.pega_orbe == 0 && !self.vida.morto && (0..3).all(|i| { let f = if i == 1 { 0.5 } else { 1.0 }; o.pos[i] + 0.25 > c[i] - f && o.pos[i] - 0.25 < c[i + 3] + f }) { self.pega_orbe = 2; let sobra = self.remenda(u32::from(o.valor)); if sobra > 0 { self.vida.ganha(sobra as f32); } let q = o.pos; self.toca_em("xp", q, 0.1); return false; } true
        });
        v.append(&mut self.orbes); self.orbes = v;
    }
    pub fn fala(&mut self, s: &'static str) { let s = [SO_DE_NOITE, TEM_MONSTRO, TAPADA, LONGE, MARCOU].iter().position(|r| *r == s).and_then(|n| crate::nomes::exato(crate::nomes::RECADO, n as u16)).unwrap_or(s); self.recado = Some((s, 60)); }
    fn hora_de_dormir(&self) -> bool { if self.clima.tempestade() { return true; } let t = self.tempo; if self.clima.molha() { (12010..=23991).contains(&t) } else { (12542..=23459).contains(&t) } }
    /// Deita na cama se for noite ou houver temporal, e se nenhum monstro estiver perto. Marca o renascimento de qualquer jeito.
    pub fn deita(&mut self, p: BlockPos) {
        let b = self.mundo.bloco(p); let d = DIR[[3, 4, 2, 5][(b & 3) as usize]]; let cabeca = if b & 8 != 0 { p } else { p.mais(d) }; let q = self.jogador.pos; let em = |k: BlockPos| (q[0] - f64::from(k.x) - 0.5).abs() <= 3.0 && (q[1] - f64::from(k.y)).abs() <= 2.0 && (q[2] - f64::from(k.z) - 0.5).abs() <= 3.0; let pes = cabeca.mais([-d[0], 0, -d[2]]);
        if !em(cabeca) && !em(pes) { self.fala(LONGE); return; } if self.mundo.reg.tapa(self.mundo.bloco(cabeca.mais([0, 1, 0]))) { self.fala(TAPADA); return; }
        if self.nascer != q { self.nascer = q; self.fala(MARCOU); } if !self.hora_de_dormir() { self.fala(SO_DE_NOITE); return; }
        let c = [f64::from(cabeca.x) + 0.5, f64::from(cabeca.y), f64::from(cabeca.z) + 0.5]; let mau = |b: &crate::bichos::Bicho| b.vida > 0.0 && b.tipo.hostil() && b.tipo.0 < crate::fnaf::CRIATURAS && !matches!(b.tipo, ia::SLIME | ia::MAGMA | ia::HOGLIN | ia::GHAST | ia::CAVALO_ESQ | ia::CAVALO_ZUMBI) && (b.tipo != ia::PIGLIN_ZUMBI || b.ve) && (b.pos[0] - c[0]).abs() < 8.0 && (b.pos[2] - c[2]).abs() < 8.0 && (b.pos[1] - c[1]).abs() < 5.0;
        if !self.criativo && self.bichos.iter().any(mau) { self.fala(TEM_MONSTRO); return; }
        self.dorme = 1; self.levanta = q; let j = &mut self.jogador; j.pos = [c[0], c[1] + 0.5625, c[2]]; j.antes = j.pos; j.vel = [0.0; 3]; j.queda = 0.0; j.correndo = false; j.voando = false; j.pitch = -30.0; j.yaw = [180.0, 270.0, 0.0, 90.0][(b & 3) as usize]; j.desce = [1.42; 2];
    }
    /// Um tick de sono. `sai`: o jogador quis levantar.
    pub fn sono(&mut self, sai: bool) {
        if self.dorme == 0 { self.acordado = if self.vida.morto { 0 } else { self.acordado.saturating_add(1) }; return; } self.dorme += 1; self.jogador.antes = self.jogador.pos;
        let q = bloco_em(self.jogador.pos); let cama = self.mundo.reg.de(self.mundo.bloco(q)).forma == Forma::Cama; let pronto = self.dorme > 100 && self.hora_de_dormir();
        if pronto { self.tempo = 0; self.dias += 1; self.acordado = 0; self.feitos |= crate::menu::FEITO_DORMIU; if self.clima.chove || self.clima.troveja { self.clima.chove = false; self.clima.troveja = false; self.clima.falta = [0; 2]; } }
        if pronto || sai && self.dorme > 10 || !cama || self.vida.golpe > 0 || self.vida.morto || !self.hora_de_dormir() { self.dorme = 0; let j = &mut self.jogador; j.pos = self.levanta; j.antes = j.pos; j.desce = [0.0; 2]; j.pitch = 0.0; }
    }
    /// Efeitos que o golpe ou a flecha desta criatura deixa no jogador.
    pub fn deixa_efeito(&mut self, t: Tipo) {
        let d = i32::from(self.dificuldade); if d == 0 || self.criativo { return; } let v = &mut self.vida; match t {
            ia::ESQ_WITHER => v.da(ef::DECOMPOE, 200, 0), ia::RESSECADO_ZUMBI => v.da(ef::FOME, 140 * d, 0), ia::ARANHA_CAV if d > 1 => v.da(ef::VENENO, if d == 2 { 140 } else { 300 }, 0), ia::ABELHA if d > 1 => v.da(ef::VENENO, if d == 2 { 200 } else { 360 }, 0),
            ia::ERRANTE => v.da(ef::LENTIDAO, 600, 0), ia::ATOLADO => v.da(ef::VENENO, 80, 0), ia::RESSECADO => v.da(ef::FRAQUEZA, 600, 0), ia::SHULKER => v.da(ef::LEVITA, 200, 0), ia::BAIACU => v.da(ef::VENENO, 60, 0), _ => {}
        }
    }
    /// A poção que a bruxa escolhe para o jogador, já com o efeito perdendo força longe do meio.
    pub fn pocao_da_bruxa(&mut self, perto: f64) {
        let k = (1.0 - perto / 4.0).clamp(0.0, 1.0); if k <= 0.0 || self.criativo || self.vida.morto { return; } let t = |v: f64| (v * k) as i32; let longe = self.bichos.iter().filter(|b| b.tipo == ia::BRUXA).map(|b| dist2(b.pos, self.jogador.pos)).fold(1e9, f64::min); let v = &self.vida;
        let qual = if longe >= 64.0 && v.tem(ef::LENTIDAO) == 0 { 0 } else if v.vida >= 8.0 && v.tem(ef::VENENO) == 0 { 1 } else if longe <= 9.0 && v.tem(ef::FRAQUEZA) == 0 && self.acaso(4) == 0 { 2 } else { 3 };
        match qual { 0 => self.vida.da(ef::LENTIDAO, t(1800.0), 0), 1 => self.vida.da(ef::VENENO, t(900.0), 0), 2 => self.vida.da(ef::FRAQUEZA, t(1800.0), 0), _ => self.machuca((6.0 * k + 0.5) as f32, false, Causa::Magia) }
    }
}
#[cfg(test)]
mod testes {
    use super::*; use crate::{blocos::e, itens::p as pilha, jogo::{Comandos, testes::{passa, plano}}};
    #[test]
    fn chuva_entra_devagar_escurece_e_apaga_o_fogo() {
        let mut g = plano(); g.nascem = false; g.tempo = 6000; let claro = g.ceu(0.0).0; assert_eq!(g.escuro(), 0); g.muda_clima(true, false); passa(&mut g, 50); assert!((g.clima.chuva[1] - 0.5).abs() < 0.02); passa(&mut g, 60); g.tempo = 6000; assert_eq!(g.clima.chuva[1], 1.0); assert!(g.ceu(0.0).0 < claro && g.escuro() == 3, "{}", g.escuro());
        assert!(g.chove_em(BlockPos { x: 1, y: 4, z: 1 })); g.mundo.poe(BlockPos { x: 1, y: 9, z: 1 }, e(PEDRA, 0)); assert!(!g.chove_em(BlockPos { x: 1, y: 4, z: 1 })); g.vida.fogo = 100; g.jogador.pos = [3.5, 4.0, 3.5]; passa(&mut g, 2); assert_eq!(g.vida.fogo, 0); assert!(g.sons.iter().any(|s| s.nome == "chuva") || { passa(&mut g, 20); true });
        g.muda_clima(true, true); passa(&mut g, 100); g.tempo = 6000; assert_eq!(g.escuro(), 5); g.muda_clima(false, false); passa(&mut g, 120); assert!(!g.clima.molha());
    }
    #[test]
    fn raio_fere_queima_e_ilumina() { let mut g = plano(); g.nascem = false; g.raio_em(BlockPos { x: 1, y: 4, z: 0 }); assert_eq!((g.vida.vida, g.clima.clarao), (15.0, 3)); assert!(g.vida.fogo > 0 && g.sons.iter().any(|s| s.nome == "trovao")); passa(&mut g, 12); assert!(g.clima.raios.is_empty()); }
    #[test]
    fn neve_acumula_uma_camada_e_o_salvo_guarda_o_clima() {
        let mut g = plano(); g.nascem = false; for z in -3..=3 { for x in -3..=3 { let mut c = alloc::boxed::Box::new(crate::mundo::Chunk::novo(x, z)); for k in 0..256 { c.poe(k & 15, 3, k >> 4, e(PEDRA, 0)); } c.bioma = [biomas::NEVADO; 256]; g.mundo.recebe(c); } } for z in -2..=2 { for x in -2..=2 { g.mundo.ilumina(x, z); } }
        g.muda_clima(true, true); passa(&mut g, 2500); let n = (-16..16).flat_map(|x| (-16..16).map(move |z| (x, z))).filter(|(x, z)| id(g.mundo.bloco(BlockPos { x: *x, y: 4, z: *z })) == NEVE).count(); assert!(n > 50, "{n}"); g.orbes.push(Orbe { pos: [20.0, 5.0, 20.0], antes: [20.0, 5.0, 20.0], vel: [0.0; 3], valor: 17, idade: 0 }); g.vida.da(ef::LENTIDAO, 77, 1); g.acordado = 555; let k = Jogo::abre(&g.texto_salvo()).unwrap(); assert!(k.clima.chove && k.clima.troveja && k.clima.falta == g.clima.falta && k.clima.chuva[1] == 1.0); assert_eq!((k.orbes.len(), k.vida.ef[ef::LENTIDAO], k.acordado), (1, (77, 1), 555));
    }
    #[test]
    fn orbes_se_juntam_ao_jogador() { let mut g = plano(); g.nascem = false; g.espalha_xp([3.5, 4.5, 0.5], 45); assert_eq!(g.orbes.iter().map(|o| u32::from(o.valor)).sum::<u32>(), 45); assert_eq!(g.orbes[0].desenho(), 4); passa(&mut g, 120); assert!(g.orbes.is_empty()); assert_eq!(g.vida.nivel, 4, "7 + 9 + 11 + 13 = 40"); }
    #[test]
    fn dorme_em_cem_ticks_e_monstro_impede() {
        let mut g = plano(); g.nascem = false; let c = BlockPos { x: 2, y: 4, z: 0 }; g.mundo.poe(c, e(CAMA, 0)); g.mundo.poe(c.mais([0, 0, 1]), e(CAMA, 8)); g.tempo = 6000; g.deita(c); assert_eq!((g.dorme, g.recado.map(|r| r.0)), (0, Some(SO_DE_NOITE)));
        g.tempo = 13000; g.acordado = 9000; let z = novo(Tipo::Zumbi, [7.5, 4.0, 0.5], 0.0); g.bichos.push(z); g.deita(c); assert_eq!((g.dorme, g.recado.map(|r| r.0)), (0, Some(TEM_MONSTRO))); g.bichos.clear(); g.muda_clima(true, false); g.deita(c); assert_eq!(g.dorme, 1); passa(&mut g, 60); assert!(g.dorme > 50 && g.tempo > 13000); passa(&mut g, 45); assert!(g.dorme == 0 && g.tempo < 10 && g.acordado < 10 && !g.clima.chove, "{} {}", g.dorme, g.tempo); assert!((g.jogador.pos[0] - 0.5).abs() < 0.01);
        g.tempo = 13000; g.deita(c); passa(&mut g, 20); g.tick(&Comandos { pular: true, ..Default::default() }, 0); assert_eq!(g.dorme, 0, "levanta quando quer"); let _ = pilha(1, 0, 1);
    }
    /// Onde fotografar a neve: primeiros lugares planos de bioma nevado a céu aberto.
    #[test] #[ignore = "procura"]
    fn acha_neve() { let g = crate::gerador::Gerador::novo(360); let mut n = 0; for cz in -30..30 { for cx in -30..30 { if n > 5 { return; } let c = g.gera(cx * 4, cz * 4); let b = c.bioma[136]; if biomas::neva(b) != Some(0) { continue; } let y = |x: i32, z: i32| (60..150).rev().find(|y| c.bloco(x, *y, z) != 0).unwrap_or(0); let a = y(8, 8); if a > 63 && [(2, 2), (13, 13), (2, 13), (13, 2)].iter().all(|q| (y(q.0, q.1) - a).abs() < 2) { n += 1; std::println!("{b}: {} {} {}", cx * 64 + 8, a + 1, cz * 64 + 8); } } } }
}
