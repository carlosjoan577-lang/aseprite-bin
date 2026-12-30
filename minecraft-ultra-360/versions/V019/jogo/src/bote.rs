//! Botes e jangadas: flutuam, deslizam no gelo, levam até dois e quebram com 40 de dano somado.
use crate::{bichos::{bloco_em, raio_caixa}, blocos::*, ia::BOTE, inventario::{Cont, Janela}, itens::{NADA, Pilha, p as pilha}, jogador::{correnteza, move_caixa}, jogo::Jogo, malha::altura_liquido, mundo::{BlockPos, Mundo, floor_i32}};
use alloc::{format, string::String, vec, vec::Vec};
/// Itens, na ordem das madeiras: carvalho, abeto, bétula, selva, acácia, escuro, mangue, cerejeira, pálido e a jangada de bambu.
pub const BOTES: [u16; 10] = [333, 444, 445, 446, 447, 448, 486, 487, 488, 489]; pub const BOTES_BAU: [u16; 10] = [490, 491, 492, 493, 494, 495, 496, 497, 450, 451];
pub const LARGO: f64 = 1.375; pub const ALTO: f64 = 0.5625; /// Lugar ocupado pelo jogador
pub const EU: u32 = u32::MAX; const JANGADA: u8 = 9;
/// Altura das gavetas dos botes no mapa de conteúdos: fora do mundo, para não bater com bloco nenhum.
const GAVETA: i32 = 1 << 20;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Onde { NaAgua, Fundo, FundoCorre, NoChao, #[default] NoAr }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bote { pub madeira: u8, /// Número da gaveta; zero é bote sem baú
    pub bau: i32, pub pos: [f64; 3], pub antes: [f64; 3], pub vel: [f64; 3], pub yaw: f32, pub yaw_antes: f32, giro: f32, pub onde: Onde, conhece: bool, nivel: f64, atrito: f64, submerso: u8,
    pub remos: [f32; 2], pub rema: [bool; 2], pub golpe: u8, pub lado: bool, pub dano: f32, bolha: u8, desce: bool, pub balanco: [f32; 2], mexe: f32, pub idade: u32, pub gente: [u32; 2], pub id: u32 }
pub fn item(i: u16) -> Option<(u8, bool)> { BOTES.iter().position(|b| *b == i).map(|n| (n as u8, false)).or_else(|| BOTES_BAU.iter().position(|b| *b == i).map(|n| (n as u8, true))) }
impl Bote {
    pub fn caixa(&self) -> [f64; 6] { let (p, l) = (self.pos, LARGO / 2.0); [p[0] - l, p[1], p[2] - l, p[0] + l, p[1] + ALTO, p[2] + l] }
    pub fn lugares(&self) -> usize { if self.bau != 0 { 1 } else { 2 } }
    pub fn quantos(&self) -> usize { self.gente.iter().filter(|g| **g != 0).count() }
    pub fn comigo(&self) -> bool { self.gente.contains(&EU) }
    fn guio(&self) -> bool { self.gente[0] == EU }
    pub fn vira_item(&self) -> Pilha { pilha(if self.bau != 0 { BOTES_BAU } else { BOTES }[usize::from(self.madeira.min(9))], 0, 1) }
    fn gaveta(&self) -> (i32, i32, i32) { (self.bau, GAVETA, 0) }
    /// Onde fica o passageiro `n`, com os pés `fundo` abaixo do banco.
    pub fn assento(&self, n: usize, animal: bool, fundo: f64) -> [f64; 3] {
        let z = if self.quantos() > 1 { (if n == 0 { 0.2 } else { -0.6 }) + if animal { 0.2 } else { 0.0 } } else if self.bau != 0 { 0.15 } else { 0.0 }; let r = f64::from(self.yaw).to_radians(); let alto = if self.madeira == JANGADA { ALTO * 8.0 / 9.0 } else { ALTO / 3.0 };
        [self.pos[0] - libm::sin(r) * z, self.pos[1] + alto - fundo, self.pos[2] + libm::cos(r) * z]
    }
    /// Onde o casco está: a mesma ordem de perguntas do Java.
    fn olha(&mut self, m: &Mundo) -> Onde {
        let c = self.caixa(); let faixa = |a: f64, b: f64| floor_i32(a)..=floor_i32(b - 1e-9).max(floor_i32(a)); let topo = c[4] + 0.001; let mut fundo = false;
        for x in faixa(c[0], c[3]) { for z in faixa(c[2], c[5]) { let y = floor_i32(topo); if let Some(h) = agua_em(m, x, y, z) && topo < f64::from(y) + h { self.nivel = c[4]; if meta(liquido(m.bloco(BlockPos { x, y, z }))) != 0 { return Onde::FundoCorre; } fundo = true; } } } if fundo { return Onde::Fundo; }
        let mut nada = false; self.nivel = f64::MIN; for x in faixa(c[0], c[3]) { for z in faixa(c[2], c[5]) { let y = floor_i32(c[1]); if let Some(h) = agua_em(m, x, y, z) { let n = f64::from(y) + h; self.nivel = self.nivel.max(n); nada |= c[1] < n; } } } if nada { return Onde::NaAgua; }
        let (mut s, mut n) = (0.0, 0.0); let mut v = Vec::new(); for x in faixa(c[0], c[3]) { for z in faixa(c[2], c[5]) { let y = floor_i32(c[1] - 0.001); let p = BlockPos { x, y, z }; let i = id(m.bloco(p)); if i == NENUFAR { continue; } v.clear(); m.solidos([f64::from(x) + 0.01, c[1] - 0.001, f64::from(z) + 0.01], [f64::from(x) + 0.99, c[1], f64::from(z) + 0.99], &mut v); if v.iter().any(|b| b[0] < f64::from(x) + 1.0 && b[3] > f64::from(x) && b[2] < f64::from(z) + 1.0 && b[5] > f64::from(z) && b[1] < c[1] && b[4] >= c[1] - 0.001) { s += match i { GELO | 174 | GELO_FINO => 0.98, 526 => 0.989, SLIME => 0.8, _ => 0.6 }; n += 1.0; } } }
        if n > 0.0 { self.atrito = s / n; Onde::NoChao } else { Onde::NoAr }
    }
}
fn agua_em(m: &Mundo, x: i32, y: i32, z: i32) -> Option<f64> { let p = BlockPos { x, y, z }; let b = m.bloco(p); agua(b).then(|| if agua(m.bloco(p.mais([0, 1, 0]))) { 1.0 } else { f64::from(altura_liquido(b)) }) }
/// Topo da água em que o casco caiu.
fn tona(m: &Mundo, c: [f64; 6], queda: f64) -> f64 {
    let (a, b) = (floor_i32(c[4]), libm::ceil(c[4] - queda) as i32); for y in a..b.max(a + 1) { let mut h = 0.0f64; for x in floor_i32(c[0])..=floor_i32(c[3]) { for z in floor_i32(c[2])..=floor_i32(c[5]) { h = h.max(agua_em(m, x, y, z).unwrap_or(0.0)); } } if h < 1.0 { return f64::from(y) + h; } } f64::from(b + 1)
}
impl Jogo {
    /// Põe um bote na água ou no chão mirado. Falso se não cabe.
    pub fn poe_bote(&mut self, mao: usize, o: [f64; 3], d: [f64; 3]) -> bool {
        let Some((madeira, bau)) = item(self.posse.inv[mao].id) else { return false }; let Some(q) = na_mira(&self.mundo, o, d, if self.criativo { 5.0 } else { 4.5 }) else { return false }; if self.botes.len() >= 64 { return false; }
        let mut b = Bote { madeira, pos: q, antes: q, yaw: self.jogador.yaw, yaw_antes: self.jogador.yaw, id: self.novo_id(), ..Default::default() }; let c = b.caixa(); let mut v = Vec::new(); self.mundo.solidos([c[0], c[1] + 1e-3, c[2]], [c[3], c[4], c[5]], &mut v); if v.iter().any(|k| (0..3).all(|i| k[i] < c[i + 3] - 1e-3 && k[i + 3] > c[i] + 1e-3)) { return false; }
        if bau { b.bau = 1 + self.botes.iter().map(|b| b.bau).chain(self.posse.cont.keys().filter(|k| k.1 == GAVETA).map(|k| k.0)).max().unwrap_or(0); self.posse.cont.insert(b.gaveta(), Cont { v: vec![NADA; 27], ..Default::default() }); } self.botes.push(b); self.consome(mao); true
    }
    pub fn bote_mirado(&self, o: [f64; 3], d: [f64; 3], alcance: f64) -> Option<(usize, f64)> { let max = self.mundo.mira(o, d, alcance).map_or(alcance, |a| { let v: f64 = (0..3).map(|i| (a.2[i] - o[i]) * (a.2[i] - o[i])).sum(); libm::sqrt(v) }); self.botes.iter().enumerate().filter(|(_, b)| !b.comigo()).filter_map(|(n, b)| raio_caixa(o, d, b.caixa()).filter(|t| *t <= max).map(|t| (n, t))).min_by(|a, b| a.1.total_cmp(&b.1)) }
    /// Botão de usar num bote: entra, ou abre o baú se estiver agachado ou sem lugar.
    pub fn usa_bote(&mut self, n: usize) -> bool {
        let b = self.botes[n]; let livre = b.quantos() < b.lugares() && !matches!(b.onde, Onde::Fundo | Onde::FundoCorre); if b.bau != 0 && (self.jogador.agachado || !livre) { self.abre_bau_do_bote(b); return true; } if self.jogador.agachado || !livre || self.ia.montado != 0 { return false; }
        let b = &mut self.botes[n]; if b.gente[0] == 0 { b.gente[0] = EU; } else { b.gente[1] = b.gente[0]; b.gente[0] = EU; } self.ia.montado = BOTE; self.ia.desmonta = false; let j = &mut self.jogador; j.voando = false; j.correndo = false; j.vel = [0.0; 3]; j.queda = 0.0; true
    }
    fn abre_bau_do_bote(&mut self, b: Bote) { self.toca_em("bau_abre", b.pos, 0.5); self.posse.cont.entry(b.gaveta()).or_insert_with(|| Cont { v: vec![NADA; 27], ..Default::default() }); self.posse.abre(Janela::Bau(b.gaveta())); }
    /// Dentro de um bote com baú, o botão da mochila abre o baú.
    pub fn abre_o_meu_bote(&mut self) -> bool { let Some(b) = self.botes.iter().find(|b| b.comigo() && b.bau != 0).copied() else { return false }; self.abre_bau_do_bote(b); true }
    pub fn fere_bote(&mut self, n: usize, dano: f32) {
        let b = &mut self.botes[n]; b.lado = !b.lado; b.golpe = 10; b.dano += dano * 10.0; if b.dano > 40.0 || self.criativo { self.desfaz_bote(n, !self.criativo); }
    }
    pub(crate) fn desfaz_bote(&mut self, n: usize, solta: bool) {
        let b = self.botes.swap_remove(n); if b.comigo() { self.ia.montado = 0; } for g in b.gente { if let Some(k) = self.bichos.iter_mut().find(|k| g != 0 && k.x.id == g) { k.x.bote = 0; } }
        if solta { self.solta_item([b.pos[0], b.pos[1] + 0.2, b.pos[2]], [0.0, 0.1, 0.0], b.vira_item(), 10); } if self.posse.janela == Some(Janela::Bau(b.gaveta())) { self.posse.fecha(); } if b.bau != 0 && let Some(c) = self.posse.cont.remove(&b.gaveta()) { for i in c.v { let v = [(self.quebrado() - 0.5) * 0.2, 0.2, (self.quebrado() - 0.5) * 0.2]; self.solta_item([b.pos[0], b.pos[1] + 0.4, b.pos[2]], v, i, 10); } }
    }
    pub fn botes_tick(&mut self) {
        self.mundo.barcos.clear(); let mut fim = Vec::new(); for n in 0..self.botes.len() { if !self.mundo.carregado(bloco_em(self.botes[n].pos)) { self.botes[n].antes = self.botes[n].pos; continue; } if !self.um_bote(n) { fim.push(n); } } for n in fim.into_iter().rev() { self.desfaz_bote(n, false); }
        for b in &self.botes { if !b.comigo() { self.mundo.barcos.push(b.caixa()); } } if self.ia.montado == BOTE && !self.botes.iter().any(Bote::comigo) { self.ia.montado = 0; }
    }
    fn um_bote(&mut self, n: usize) -> bool {
        let mut b = self.botes[n]; b.antes = b.pos; b.yaw_antes = b.yaw; b.idade += 1; b.golpe = b.golpe.saturating_sub(1); b.dano = (b.dano - 1.0).max(0.0); if b.pos[1] < -128.0 { return false; } let era = core::mem::replace(&mut b.conhece, true); let velho = b.onde; b.onde = b.olha(&self.mundo);
        for g in &mut b.gente { if *g != 0 && *g != EU && !self.bichos.iter().any(|k| k.x.id == *g && k.vida > 0.0) { *g = 0; } } if b.gente[0] == 0 { b.gente.swap(0, 1); }
        // afundado por três segundos, joga todos para fora
        b.submerso = if matches!(b.onde, Onde::Fundo | Onde::FundoCorre) { b.submerso.saturating_add(1) } else { 0 }; let expulsa = b.submerso >= 60; let guio = b.guio(); let c = if guio { self.ia.cmd } else { Default::default() };
        if let Some(p) = Some(bloco_em(b.pos)).filter(|p| agua(self.mundo.bloco(*p))) { let f = correnteza(&self.mundo, p); for i in 0..3 { b.vel[i] += f[i] * 0.014; } }
        // flutua
        let (mut cai, mut sobe, mut k) = (-0.04, 0.0, 0.9); if era && velho == Onde::NoAr && !matches!(b.onde, Onde::NoAr | Onde::NoChao) { let y = tona(&self.mundo, b.caixa(), b.vel[1]) - ALTO + 0.101; let mut v = Vec::new(); let q = Bote { pos: [b.pos[0], y, b.pos[2]], ..b }.caixa(); self.mundo.solidos([q[0] + 0.01, q[1] + 0.01, q[2] + 0.01], [q[3] - 0.01, q[4], q[5] - 0.01], &mut v); if !v.iter().any(|k| (0..3).all(|i| k[i] < q[i + 3] - 0.01 && k[i + 3] > q[i] + 0.01)) { b.pos[1] = y; b.vel[1] = 0.0; } b.onde = Onde::NaAgua; }
        else { match b.onde { Onde::NaAgua => sobe = (b.nivel - b.pos[1]) / ALTO, Onde::FundoCorre => cai = -7e-4, Onde::Fundo => { sobe = 0.01; k = 0.45; } Onde::NoAr => {} Onde::NoChao => { k = b.atrito; if guio { b.atrito /= 2.0; } } } b.vel[0] *= k; b.vel[2] *= k; b.vel[1] += cai; b.giro *= k as f32; if sobe > 0.0 { b.vel[1] = (b.vel[1] + sobe * (0.04 / 0.65)) * 0.75; } }
        // remos: virar gasta um lado, para a frente gasta os dois
        b.rema = [false; 2]; if guio { let (esq, dir, frente, tras) = (c.mover[0] > 0.35, c.mover[0] < -0.35, c.mover[1] > 0.35, c.mover[1] < -0.35); let mut a = 0.0; if esq { b.giro -= 1.0; } if dir { b.giro += 1.0; } if esq != dir && !frente && !tras { a += 0.005; } b.yaw += b.giro; if frente { a += 0.04; } if tras { a -= 0.005; } let r = f64::from(b.yaw).to_radians(); b.vel[0] -= libm::sin(r) * a; b.vel[2] += libm::cos(r) * a; b.rema = [dir && !esq || frente, esq && !dir || frente]; }
        // bolhas: três segundos balançando e então sobe de vez ou é puxado
        let sob = [0.0, -0.5].iter().map(|d| id(self.mundo.bloco(bloco_em([b.pos[0], b.pos[1] + d, b.pos[2]])))).find(|i| matches!(*i, BOLHAS | REDEMOINHO)); match sob { Some(i) => { b.desce = i == REDEMOINHO; if b.bolha == 0 { b.bolha = 60; } b.bolha -= 1; b.mexe = (b.mexe + 0.05).min(1.0); if b.bolha == 0 { if b.desce { b.vel[1] -= 0.7; } else { b.vel[1] = if b.comigo() { 2.7 } else { 0.6 }; } } } None => { b.bolha = 0; b.mexe = (b.mexe - 0.1).max(0.0); } } b.balanco = [b.balanco[1], 10.0 * libm::sinf(0.5 * b.idade as f32) * b.mexe];
        let d = b.vel; let (r, _) = move_caixa(&self.mundo, &mut b.pos, LARGO, ALTO, d, 0.0, false); for i in 0..3 { if (r[i] - d[i]).abs() > 1e-9 { b.vel[i] = 0.0; } }
        // subiu com alguém em pé em cima: leva junto, em vez de engolir os pés
        if !b.comigo() { let c = b.caixa(); let topo = b.antes[1] + ALTO; let j = &mut self.jogador; let p = j.pos; if p[1] >= topo - 1e-3 && p[1] < c[4] && p[0] + 0.3 > c[0] && p[0] - 0.3 < c[3] && p[2] + 0.3 > c[2] && p[2] - 0.3 < c[5] { j.pos[1] = c[4]; } }
        // vitória-régia se solta quando o casco passa
        let c = b.caixa(); for x in floor_i32(c[0])..=floor_i32(c[3]) { for z in floor_i32(c[2])..=floor_i32(c[5]) { for y in [floor_i32(c[1]), floor_i32(c[1] + 0.2)] { let p = BlockPos { x, y, z }; if id(self.mundo.bloco(p)) == NENUFAR { self.arranca(p, (Ferramenta::Nenhuma, 0)); } } } }
        for i in 0..2 { if b.rema[i] { let antes = b.remos[i]; b.remos[i] += core::f32::consts::FRAC_PI_8; let volta = core::f32::consts::TAU; if antes % volta <= core::f32::consts::FRAC_PI_4 && b.remos[i] % volta >= core::f32::consts::FRAC_PI_4 && let Some(s) = match b.onde { Onde::NaAgua | Onde::Fundo | Onde::FundoCorre => Some("remo_agua"), Onde::NoChao => Some("remo_terra"), Onde::NoAr => None } { self.toca_em(s, b.pos, 1.0); } } else { b.remos[i] = 0.0; } }
        // quem encosta entra, se ninguém estiver no comando
        if !guio && !b.comigo() && !expulsa && b.quantos() < b.lugares() { let q = b.caixa(); let dentro = |c: &[f64; 6]| (0..3).all(|i| { let f = if i == 1 { -0.01 } else { 0.2 }; c[i] < q[i + 3] + f && c[i + 3] > q[i] - f }); let max = b.lugares(); for k in &mut self.bichos { if b.quantos() >= max { break; } if k.x.bote == 0 && k.vida > 0.0 && k.x.id != 0 && k.x.id != self.ia.montado && k.tamanho().0 < LARGO && !k.nada_na_agua() && dentro(&k.caixa()) { k.x.bote = b.id; if b.gente[0] == 0 { b.gente[0] = k.x.id; } else { b.gente[1] = k.x.id; } } } }
        let vira = b.yaw - b.yaw_antes; let solta = expulsa || self.vida.morto || core::mem::take(&mut self.ia.desmonta) && b.comigo(); for (n, g) in b.gente.into_iter().enumerate() {
            if g == EU { if solta { self.sai_do_bote(&b); b.gente[n] = 0; continue; } let j = &mut self.jogador; j.antes = j.pos; j.pos = b.assento(n, false, 0.6); j.vel = [0.0; 3]; j.queda = 0.0; j.no_chao = true; j.yaw += vira; let d = crate::bichos::volta(j.yaw - b.yaw); j.yaw += d.clamp(-105.0, 105.0) - d; }
            else if g != 0 && let Some(k) = self.bichos.iter_mut().find(|k| k.x.id == g) { if expulsa { k.x.bote = 0; b.gente[n] = 0; k.vel[1] = 0.2; continue; } let (l, a) = k.tamanho(); k.antes = k.pos; k.pos = b.assento(n, a < 1.5 && l > 0.5, if a >= 1.5 { 0.7 } else { 0.0 }); k.vel = [0.0; 3]; k.no_chao = true; k.quanto = 0.0; k.yaw += vira; }
        }
        if b.gente[0] == 0 { b.gente.swap(0, 1); } self.botes[n] = b; true
    }
    /// Procura um lugar firme ao lado; sem nenhum, fica em cima.
    fn sai_do_bote(&mut self, b: &Bote) {
        self.ia.montado = 0; let r = f64::from(self.jogador.yaw).to_radians(); let mut p = [b.pos[0], b.pos[1] + ALTO, b.pos[2]]; 'acha: for g in [0.0, 1.0, -1.0, 2.0] { let a = r + g * core::f64::consts::FRAC_PI_2; let q = [b.pos[0] - libm::sin(a) * 1.3, b.pos[1], b.pos[2] + libm::cos(a) * 1.3]; for y in [0.0, 1.0, -1.0] { let k = bloco_em([q[0], q[1] + y + 0.01, q[2]]); let m = &self.mundo; let vazio = |k: BlockPos| !m.reg.solido(m.bloco(k)); if vazio(k) && vazio(k.mais([0, 1, 0])) && (!vazio(k.mais([0, -1, 0])) || y == 0.0 && agua(m.bloco(k.mais([0, -1, 0]))) && agua(m.bloco(k))) { p = [q[0], if vazio(k.mais([0, -1, 0])) { q[1] + 0.3 } else { f64::from(k.y) }, q[2]]; break 'acha; } } }
        let j = &mut self.jogador; (j.pos, j.antes, j.vel, j.queda) = (p, p, [0.0; 3], 0.0);
    }
    pub fn texto_dos_botes(&self) -> String { let mut s = String::new(); for b in &self.botes { s += &format!("bote {} {} {} {} {} {}\n", b.pos[0], b.pos[1], b.pos[2], b.yaw, b.madeira, b.bau); } s }
    pub fn le_bote<'a>(&mut self, mut p: impl Iterator<Item = &'a str>) -> Option<()> { let mut n = || p.next()?.parse::<f64>().ok().filter(|v| v.is_finite()); let pos = [n()?, n()?, n()?]; let yaw = n()? as f32; let (madeira, bau) = (n()?, n()?); if !(0.0..10.0).contains(&madeira) || bau < 0.0 || self.botes.len() >= 64 { return None; } let id = self.novo_id(); self.botes.push(Bote { pos, antes: pos, yaw, yaw_antes: yaw, madeira: madeira as u8, bau: bau as i32, id, ..Default::default() }); Some(()) }
}
/// Ponto mirado, contando a superfície da água.
fn na_mira(m: &Mundo, o: [f64; 3], d: [f64; 3], alcance: f64) -> Option<[f64; 3]> {
    let solido = m.mira(o, d, alcance).map(|a| a.2); let fim = solido.map_or(alcance, |q| { let s: f64 = (0..3).map(|i| (q[i] - o[i]) * (q[i] - o[i])).sum(); libm::sqrt(s) }); let mut t = 0.0; let mut fora = !agua(m.bloco(bloco_em(o)));
    while t < fim { let q: [f64; 3] = core::array::from_fn(|i| o[i] + d[i] * t); let k = bloco_em(q); match agua_em(m, k.x, k.y, k.z) { Some(h) if q[1] < f64::from(k.y) + h => if fora { return Some([q[0], f64::from(k.y) + h, q[2]]); }, _ => fora = true } t += 0.02; } solido
}
#[cfg(test)]
mod testes {
    use super::*; use crate::{bichos::Tipo, itens::escreve, jogo::{Comandos, testes::{p, passa, plano}}};
    fn lago(chao: Estado) -> Jogo { let mut g = plano(); g.nascem = false; for z in -40..40 { for x in -4..=4 { g.mundo.poe(p(x, 3, z), chao); } } g.jogador.pos = [0.5, 4.2, 0.5]; g.jogador.antes = g.jogador.pos; g.mundo.avisos.clear(); g }
    fn com_bote(chao: Estado) -> Jogo { let mut g = lago(chao); g.criativo = true; g.jogador.pos = [2.5, 4.0, -14.0]; g.botes.push(Bote { pos: [0.5, 4.0, -14.0], antes: [0.5, 4.0, -14.0], id: 9999, ..Default::default() }); passa(&mut g, 10); assert!(g.usa_bote(0)); g }
    fn corre(chao: Estado, t: u32) -> f64 { let mut g = com_bote(chao); g.jogador.yaw = 0.0; let c = Comandos { mover: [0.0, 1.0], ..Default::default() }; let mut v = 0.0; for _ in 0..t { g.tick(&c, 0); v = libm::hypot(g.botes[0].pos[2] - g.botes[0].antes[2], 0.0) * 20.0; } assert!(g.botes[0].comigo() && g.jogador.queda == 0.0); v }
    #[test]
    fn velocidades_da_tabela() { let v = corre(e(AGUA, 0), 60); assert!((v - 8.0).abs() < 0.6, "água {v}"); let v = corre(e(PEDRA, 0), 40); assert!((v - 2.0).abs() < 0.8, "chão {v}"); let v = corre(e(GELO, 0), 36); assert!(v > 18.0, "gelo {v}"); }
    #[test]
    fn da_para_ficar_em_pe_em_cima() { let mut g = lago(e(AGUA, 0)); g.botes.push(Bote { pos: [0.5, 4.0, 0.5], antes: [0.5, 4.0, 0.5], id: 9, ..Default::default() }); g.jogador.pos = [0.5, 4.8, 0.5]; g.jogador.antes = g.jogador.pos; passa(&mut g, 200); let (a, b) = (g.jogador.pos[1], g.botes[0].pos[1] + ALTO); assert!((a - b).abs() < 0.05, "{a} {b}"); }
    #[test]
    fn entra_vira_e_sai() {
        let mut g = com_bote(e(AGUA, 0)); passa(&mut g, 3); assert!(g.jogador.pos[1] < 4.0 && (g.jogador.pos[0] - 0.5).abs() < 0.1, "{:?}", g.jogador.pos); let y = g.botes[0].yaw; for _ in 0..20 { g.tick(&Comandos { mover: [-1.0, 0.0], ..Default::default() }, 0); } assert!(g.botes[0].yaw > y + 40.0, "{}", g.botes[0].yaw); assert!((g.jogador.yaw - g.botes[0].yaw).abs() <= 180.1); g.jogador.agachado = true; passa(&mut g, 2); assert!(g.ia.montado == 0 && !g.botes[0].comigo());
    }
    #[test]
    fn item_vira_bote_na_agua_e_volta_a_ser_item() {
        let mut g = lago(e(AGUA, 0)); g.jogador.pos = [0.5, 4.5, 0.5]; g.jogador.pitch = 60.0; g.posse.inv[0] = pilha(BOTES[2], 0, 1); let o = g.jogador.olho(1.0); let d = crate::mat4::direcao(0.0, 60.0).map(f64::from); assert!(g.poe_bote(0, o, d)); assert!(g.posse.inv[0].vazia() && g.botes[0].madeira == 2 && (g.botes[0].pos[1] - 3.888).abs() < 0.01, "{:?}", g.botes[0].pos); for _ in 0..4 { g.fere_bote(0, 1.0); } assert_eq!(g.botes.len(), 1, "quarenta certos ainda aguentam"); g.fere_bote(0, 1.0); assert!(g.botes.is_empty() && g.soltos.iter().any(|s| s.i.id == BOTES[2]));
    }
    #[test]
    fn quem_encosta_fica_preso() {
        let mut g = lago(e(PEDRA, 0)); g.jogador.pos = [3.5, 4.0, 8.5]; g.botes.push(Bote { pos: [0.5, 4.0, 0.5], antes: [0.5, 4.0, 0.5], id: 9999, ..Default::default() }); for x in [0.4, 0.6, 0.5] { g.cria(Tipo::Porco, [x, 4.0, 0.5]); } passa(&mut g, 40); let b = g.botes[0]; assert_eq!((b.quantos(), g.bichos.iter().filter(|k| k.x.bote == 9999).count()), (2, 2)); for k in g.bichos.iter().filter(|k| k.x.bote != 0) { assert!((k.pos[0] - b.pos[0]).abs() < 1.0 && (k.pos[2] - b.pos[2]).abs() < 1.0); }
    }
    #[test]
    fn bau_do_bote_guarda_salva_e_cai() {
        let mut g = lago(e(PEDRA, 0)); g.posse.inv[0] = pilha(BOTES_BAU[9], 0, 1); g.jogador.pitch = 60.0; let o = g.jogador.olho(1.0); assert!(g.poe_bote(0, o, crate::mat4::direcao(0.0, 60.0).map(f64::from))); assert_eq!(g.botes[0].lugares(), 1); let l = g.botes[0].gaveta(); g.posse.cont.get_mut(&l).unwrap().v[5] = pilha(264, 0, 7); let mut h = Jogo::abre(&g.texto_salvo()).unwrap(); assert_eq!((h.botes[0].bau, h.botes[0].madeira), (l.0, 9)); assert!(escreve(&h.posse.cont[&l].v).contains("264")); h.desfaz_bote(0, true); assert!(h.soltos.iter().any(|s| s.i.id == 264 && s.i.n == 7) && !h.posse.cont.contains_key(&l));
    }
    #[test]
    fn da_para_ficar_em_pe_no_bote() { let mut g = lago(e(PEDRA, 0)); g.botes.push(Bote { pos: [0.5, 4.0, 0.5], antes: [0.5, 4.0, 0.5], id: 9999, ..Default::default() }); g.jogador.pos = [0.5, 6.0, 0.5]; passa(&mut g, 30); assert!((g.jogador.pos[1] - 4.5625).abs() < 0.01, "{:?}", g.jogador.pos); }
}
