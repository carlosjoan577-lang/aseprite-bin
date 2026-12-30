//! Criaturas, flechas, TNT acesa, explosões e partículas, com os números da 1.12.2.
use crate::{extras::{CHAMAS, EMPURRA, EXPLOSAO, FLECHA_FOGO, INFINITO, LARGO, POTENCIA, SAQUE, SOCO}, vida::Causa, vida::ef, fnaf, blocos::*, ia::{self, Alvo, ENDERMAN, Extra}, itens::{NADA, Pilha, p as pilha}, jogador::move_caixa, jogo::Jogo, mobs, mundo::{BlockPos, Mundo, floor_i32}, tex};
use alloc::{collections::{BTreeMap, BinaryHeap}, format, string::String, vec, vec::Vec};
use core::cmp::Reverse;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
/// Número em `mobs::NOMES`. Os oito primeiros existem sem o pacote de mobs.
pub struct Tipo(pub u8);
#[allow(non_upper_case_globals)]
impl Tipo { pub const Ovelha: Self = Self(0); pub const Vaca: Self = Self(1); pub const Porco: Self = Self(2); pub const Galinha: Self = Self(3); pub const Zumbi: Self = Self(4); pub const Esqueleto: Self = Self(5); pub const Creeper: Self = Self(6); pub const Aranha: Self = Self(7); }
pub const TIPOS: [Tipo; 8] = [Tipo::Ovelha, Tipo::Vaca, Tipo::Porco, Tipo::Galinha, Tipo::Zumbi, Tipo::Esqueleto, Tipo::Creeper, Tipo::Aranha];
impl Tipo {
    pub fn som(self) -> &'static str { ["ovelha", "vaca", "porco", "galinha", "zumbi", "esqueleto", "creeper", "aranha"].get(self.0 as usize).copied().or(mobs::NOMES.get(self.0 as usize).copied()).unwrap_or("") }
    fn fase(self) -> Option<&'static mobs::Fase> { mobs::mobs()?.de(self).fases[0].as_ref() }
    pub fn hostil(self) -> bool { if self.0 < 8 { self.0 >= 4 } else { self.fase().is_some_and(|f| f.familia >> 1 & 1 == 1) } }
    pub fn nome(self) -> &'static str { if let Some(n) = crate::nomes::exato(crate::nomes::CRIATURA, self.0.into()) { return n; } ia::NOMES.get(self.0 as usize).copied().or_else(|| Some(fnaf::criatura(self)?.nome.as_str())).unwrap_or("?") }
    /// Largura, altura, vida, velocidade.
    /// Largura, altura, vida e passo do adulto. A caixa do arquivo é antes da escala: a do coelho dá 0,49 por 0,6; a do gato já é a do Java.
    pub fn medidas(self) -> (f64, f64, f32, f64) { if self.0 >= 8 { return self.fase().map_or((0.6, 1.8, 20.0, 0.25), |f| { let k = if self == crate::ia::GATO { 1.0 } else { f64::from(f.escala) }; (f64::from(f.larg) * k, f64::from(f.alt) * k, f.vida, f.vel.into()) }); } [(0.9, 1.3, 8.0, 0.23), (0.9, 1.4, 10.0, 0.2), (0.9, 0.9, 10.0, 0.25), (0.4, 0.7, 4.0, 0.25), (0.6, 1.95, 20.0, 0.23), (0.6, 1.99, 20.0, 0.25), (0.6, 1.7, 20.0, 0.25), (1.4, 0.9, 16.0, 0.3)][self.0 as usize] }
    /// O que faz o animal seguir o jogador e namorar.
    pub fn comida(self, i: Pilha) -> bool { !i.vazia() && match self { Tipo::Ovelha | Tipo::Vaca => i.id == 296, Tipo::Porco => matches!(i.id, 391 | 392), Tipo::Galinha => i.id == 295, _ => self.0 >= 8 && self.fase().is_some_and(|f| ia::tem(&f.cria, i)) } }
}
#[derive(Clone, Debug)]
pub struct Bicho {
    pub tipo: Tipo, pub pos: [f64; 3], pub antes: [f64; 3], pub vel: [f64; 3], pub yaw: f32, pub yaw_antes: f32, /// Para onde a cabeça olha: yaw do mundo e inclinação
    pub olha: [f32; 2], pub vida: f32, pub golpe: i32, pub morte: u32, pub idade: u32, /// Passada das pernas e o quanto balançam
    pub anda: f32, pub quanto: f32, pub no_chao: bool, /// Menor que zero é filhote; maior que zero espera para namorar de novo
    pub cresce: i32, pub amor: u32, pub tosada: bool, pub cor: u8, /// Pavio do creeper, de 0 a 30
    pub pavio: i32, pub fogo: i32, pub braco: i32, pub molhado: bool, /// Tamanho do último golpe: outro maior antes da folga acabar passa só a diferença
    pub(crate) ultimo: f32, pub x: Extra, pub(crate) caminho: Vec<BlockPos>, pub(crate) pressa: f64, pub(crate) medo: u32, pub(crate) ve: bool, espera: i32, voz: i32, longe: u32, pub(crate) queda: f64, pub(crate) preso: u32,
}
#[derive(Clone, Copy, Debug)]
pub struct Flecha { /// Empurrão a mais, em chamas e se não volta para a mochila
    pub soco: u8, pub acesa: bool, pub some: bool, pub pos: [f64; 3], pub antes: [f64; 3], pub vel: [f64; 3], pub dir: [f64; 3], pub dano: f64, pub minha: bool, pub presa: u32, pub idade: u32, pub critica: bool, /// 262 flecha, 332 bola de neve, 344 ovo, 368 pérola, 374 frasco da bruxa, 385 bola de fogo
    pub i: u16, /// Criatura que atirou
    pub de: u32 }
#[derive(Clone, Copy, Debug)]
pub struct Pavio { pub pos: [f64; 3], pub antes: [f64; 3], pub vel: [f64; 3], pub resta: i32 }
pub fn novo(tipo: Tipo, pos: [f64; 3], yaw: f32) -> Bicho { Bicho { tipo, pos, antes: pos, vel: [0.0; 3], yaw, yaw_antes: yaw, olha: [yaw, 0.0], vida: tipo.medidas().2, golpe: 0, morte: 0, idade: 0, anda: 0.0, quanto: 0.0, no_chao: false, cresce: 0, amor: 0, tosada: false, cor: 0, pavio: 0, fogo: 0, braco: 0, molhado: false, ultimo: 0.0, x: Extra::default(), caminho: Vec::new(), pressa: 1.0, medo: 0, ve: false, voz: 0, espera: 0, longe: 0, queda: 0.0, preso: 0 } }
impl Bicho {
    pub fn tamanho(&self) -> (f64, f64) { let (l, a, _, _) = self.tipo.medidas(); if self.gelatina() { let t = f64::from(self.x.tam.max(1)); return (l * t, a * t); } if self.cresce < 0 { (l / 2.0, a / 2.0) } else { (l, a) } }
    pub fn caixa(&self) -> [f64; 6] { let (l, a) = self.tamanho(); let p = self.pos; [p[0] - l / 2.0, p[1], p[2] - l / 2.0, p[0] + l / 2.0, p[1] + a, p[2] + l / 2.0] }
    pub fn vida_cheia(&self) -> f32 { if self.gelatina() { let t = f32::from(self.x.tam.max(1)); return t * t; } if self.tipo.0 < 8 { return self.tipo.medidas().2; } mobs::mobs().map_or(20.0, |m| self.fase(m.de(self.tipo)).vida.max(1.0)) }
    pub fn longe_zero(&mut self) { self.longe = 0; }
    pub fn olho(&self) -> [f64; 3] { [self.pos[0], self.pos[1] + self.tamanho().1 * 0.85, self.pos[2]] }
    pub fn no_quadro(&self, k: f32) -> [f64; 3] { core::array::from_fn(|i| self.antes[i] + (self.pos[i] - self.antes[i]) * f64::from(k)) }
    /// Uma linha para salvar.
    pub fn texto(&self) -> String { format!("{} {:.2} {:.2} {:.2} {:.0} {} {} {} {} {}", self.tipo.0, self.pos[0], self.pos[1], self.pos[2], self.yaw, self.vida, self.cresce, u8::from(self.tosada), self.cor, ia::texto(&self.x)) }
    pub fn le<'a>(p: impl Iterator<Item = &'a str>) -> Option<Self> { let v: Vec<f64> = p.map_while(|v| v.parse().ok()).filter(|v: &f64| v.is_finite()).collect(); let [t, x, y, z, yaw, vida, cresce, tosada, cor, ref mais @ ..] = v[..] else { return None }; if t >= 8.0 && (mobs::mobs().is_none() || t as usize >= mobs::NOMES.len() && (t > 255.0 || fnaf::criatura(Tipo(t as u8)).is_none())) { return None; } let mut b = novo(Tipo(t as u8), [x, y, z], yaw as f32); if mais.len() == 6 { b.x = ia::le(mais); } b.cresce = cresce.clamp(-24000.0, 6000.0) as i32; b.vida = (vida as f32).clamp(1.0, b.vida_cheia()); b.tosada = tosada == 1.0; b.cor = (cor as u8).min(15); Some(b) }
}
pub fn bloco_em(p: [f64; 3]) -> BlockPos { let q = p.map(floor_i32); BlockPos { x: q[0], y: q[1], z: q[2] } }
pub fn dist2(a: [f64; 3], b: [f64; 3]) -> f64 { (0..3).map(|i| (a[i] - b[i]) * (a[i] - b[i])).sum() }
/// Yaw de quem está em `a` olhando para `b`.
pub fn rumo(a: [f64; 3], b: [f64; 3]) -> f32 { (libm::atan2(b[2] - a[2], b[0] - a[0]).to_degrees() - 90.0) as f32 }
pub fn volta(a: f32) -> f32 { let r = libm::fmodf(a + 180.0, 360.0); (if r < 0.0 { r + 360.0 } else { r }) - 180.0 }
pub fn gira_ate(a: f32, b: f32, max: f32) -> f32 { a + volta(b - a).clamp(-max, max) }
/// Distância em que o raio entra na caixa.
pub fn raio_caixa(o: [f64; 3], d: [f64; 3], c: [f64; 6]) -> Option<f64> {
    let (mut a, mut b) = (0.0f64, f64::MAX);
    for i in 0..3 { if d[i].abs() < 1e-9 { if o[i] < c[i] || o[i] > c[i + 3] { return None; } } else { let (x, y) = ((c[i] - o[i]) / d[i], (c[i + 3] - o[i]) / d[i]); a = a.max(x.min(y)); b = b.min(x.max(y)); } } (a <= b).then_some(a)
}
/// Dá para ver um ponto do outro sem bloco no meio.
pub fn ve(m: &Mundo, a: [f64; 3], b: [f64; 3]) -> bool { let l = libm::sqrt(dist2(a, b)); l < 0.01 || m.mira(a, core::array::from_fn(|i| (b[i] - a[i]) / l), l).is_none_or(|(p, _, _)| !m.reg.solido(m.bloco(p))) }
fn livre(m: &Mundo, p: BlockPos) -> bool { let b = m.bloco(p); !m.reg.solido(b) && !matches!(id(b), LAVA | LAVA_CORRE | FOGO) }
/// Dá para ficar em pé aqui.
pub fn serve(m: &Mundo, p: BlockPos) -> bool { cabe(m, p, false) }
pub fn cabe(m: &Mundo, p: BlockPos, baixo: bool) -> bool { let b = m.bloco(p.mais([0, -1, 0])); livre(m, p) && (baixo || livre(m, p.mais([0, 1, 0]))) && (m.reg.solido(b) && !matches!(id(b), CACTO | CERCA) || agua_id(id(b))) }
/// Caminho andando: sobe 1 bloco e desce até 3. Se não chega, vai até o ponto mais próximo.
pub fn caminho(m: &Mundo, de: BlockPos, para: BlockPos, teto: usize) -> Vec<BlockPos> { caminho_de(m, de, para, teto, false) }
/// O mesmo para quem tem menos de um bloco de altura e passa por dutos.
pub fn caminho_de(m: &Mundo, de: BlockPos, para: BlockPos, teto: usize, baixo: bool) -> Vec<BlockPos> {
    let serve = |m: &Mundo, p: BlockPos| cabe(m, p, baixo); let sobra = |p: BlockPos| baixo || livre(m, p);
    let h = |p: BlockPos| ((p.x - para.x).unsigned_abs() + (p.z - para.z).unsigned_abs()) * 10 + (p.y - para.y).unsigned_abs() * 5; let k = |p: BlockPos| (p.x, p.y, p.z);
    let mut fila = BinaryHeap::from([Reverse((h(de), 0u32, k(de)))]); let mut veio = BTreeMap::from([(k(de), (0u32, k(de)))]); let mut melhor = (h(de), k(de)); let mut n = 0;
    while let Some(Reverse((_, g, q))) = fila.pop() {
        let p = BlockPos { x: q.0, y: q.1, z: q.2 }; if veio[&q].0 < g { continue; } if h(p) < melhor.0 { melhor = (h(p), q); } n += 1; if q == k(para) || n > teto { break; }
        let mut abre = [false; 4];
        for (i, (x, z)) in [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)].into_iter().enumerate() {
            if i >= 4 && !(abre[i - 4] && abre[(i - 3) % 4]) { continue; } let a = p.mais([x, 0, z]);
            let v = if serve(m, a) { Some(a) } else if i < 4 && !livre(m, a) && serve(m, a.mais([0, 1, 0])) && livre(m, p.mais([0, if baixo { 1 } else { 2 }, 0])) { Some(a.mais([0, 1, 0])) } else if i < 4 && livre(m, a) && sobra(a.mais([0, 1, 0])) { (1..=3).map(|y| a.mais([0, -y, 0])).find(|v| serve(m, *v) || !livre(m, *v)).filter(|v| serve(m, *v)) } else { None };
            let Some(v) = v else { continue }; if i < 4 { abre[i] = v.y == p.y; }
            let custo = g + if i < 4 { 10 } else { 14 } + if v.y == p.y { 0 } else { 5 } + if agua_id(id(m.bloco(v))) { 30 } else { 0 }; if veio.get(&k(v)).is_none_or(|o| o.0 > custo) { veio.insert(k(v), (custo, q)); fila.push(Reverse((custo + h(v), custo, k(v)))); }
        }
    }
    let mut v = Vec::new(); let mut q = melhor.1; while q != k(de) { v.push(BlockPos { x: q.0, y: q.1, z: q.2 }); q = veio[&q].1; } v.reverse(); v
}
/// Quanto o bloco segura uma explosão.
fn resiste(b: &Bloco, i: u16) -> f64 { match i { MATRIZ => 3_600_000.0, OBSIDIANA => 1200.0, AGUA | AGUA_CORRE | LAVA | LAVA_CORRE => 100.0, PEDRA | PEDREGULHO | TIJOLOS | TIJ_PEDRA | MUSGO | 41 | 42 | 57 | 133 => 6.0, PEDRA_FIM => 9.0, TABUAS | CERCA => 3.0, _ => f64::from(b.dureza.max(0.0)) } }
/// O que a criatura solta.
fn solta(b: &Bicho, saque: u32, r: &mut impl FnMut(u32) -> u32) -> Vec<Pilha> {
    if b.cresce < 0 { return Vec::new(); } let q = b.fogo > 0; let c = |cru, assado| if q { assado } else { cru };
    let mut v = match b.tipo { Tipo::Ovelha => vec![pilha(c(423, 424), 0, 1 + r(2) as u8), if b.tosada { NADA } else { pilha(LA, u16::from(b.cor), 1) }], Tipo::Vaca => vec![pilha(334, 0, r(3) as u8), pilha(c(363, 364), 0, 1 + r(3) as u8)], Tipo::Porco => vec![pilha(c(319, 320), 0, 1 + r(3) as u8)], Tipo::Galinha => vec![pilha(288, 0, r(3) as u8), pilha(c(365, 366), 0, 1)],
        Tipo::Zumbi => vec![pilha(367, 0, r(3) as u8), if r(120) == 0 { pilha(265, 0, 1) } else { NADA }, if r(120) == 0 { pilha(391, 0, 1) } else { NADA }], Tipo::Esqueleto => vec![pilha(262, 0, r(3) as u8), pilha(352, 0, r(3) as u8)], Tipo::Creeper => vec![pilha(289, 0, r(3) as u8)], Tipo::Aranha => vec![pilha(287, 0, r(3) as u8), pilha(375, 0, u8::from(r(3) == 0))], _ => { if b.gelatina() && b.x.tam > 1 { return Vec::new(); } mobs::mobs().map_or(Vec::new(), |m| m.de(b.tipo).saques.iter().map(|s| { if r(1000) >= (s.chance * 1000.0) as u32 { return NADA; } let i = if q && s.assado.0 > 0 { s.assado } else { s.i }; pilha(i.0, i.1, s.de + r(u32::from(s.a.saturating_sub(s.de)) + 1) as u8) }).collect()) } };
    if saque > 0 { for i in &mut v { if i.id > 0 && !matches!(i.id, LA | 265 | 391 | 392) { i.n += r(saque + 1) as u8; } } } v.retain(|i| !i.vazia()); v
}
/// Dano e golpes por segundo do que está na mão, como na 1.12.2.
pub fn arma(i: Pilha) -> (f32, f32) {
    let nivel = |v: [u16; 7]| v.iter().position(|v| *v == i.id); // madeira, pedra, ferro, ouro, diamante, cobre, netherita
    if let Some(n) = nivel([268, 272, 267, 283, 276, 477, 468]) { ([4.0, 5.0, 6.0, 4.0, 7.0, 5.0, 8.0][n], 1.6) } else if let Some(n) = nivel([271, 275, 258, 286, 279, 480, 471]) { ([7.0, 9.0, 9.0, 7.0, 9.0, 9.0, 10.0][n], [0.8, 0.8, 0.9, 1.0, 1.0, 0.8, 1.0][n]) }
    else if let Some(n) = nivel([270, 274, 257, 285, 278, 479, 470]) { ([2.0, 3.0, 4.0, 2.0, 5.0, 3.0, 6.0][n], 1.2) } else if let Some(n) = nivel([269, 273, 256, 284, 277, 478, 469]) { ([2.5, 3.5, 4.5, 2.5, 5.5, 3.5, 6.5][n], 1.0) } else if let Some(n) = nivel([290, 291, 292, 294, 293, 481, 472]) { (1.0, [1.0, 2.0, 3.0, 1.0, 4.0, 2.0, 4.0][n]) } else { (1.0, 4.0) }
}
/// Experiência que a criatura solta quando o jogador a mata.
fn xp_de(b: &Bicho, r: u32) -> u32 { match b.tipo { ia::BLAZE | ia::GUARDIAO | ia::BRISA | ia::INVOCADOR => 10, ia::DEVASTADOR | ia::PIGLIN_BRUTO => 20, ia::ENDERMITE | ia::VEX => 3, ia::GOLEM_FERRO | ia::BONECO_NEVE | ia::ALDEAO | ia::MORCEGO | ia::ALLAY => 0, _ if b.gelatina() => b.x.tam.max(1).into(), Tipo::Zumbi | ia::RESSECADO_ZUMBI | ia::AFOGADO | ia::ALDEAO_ZUMBI | ia::PIGLIN_ZUMBI if b.cresce < 0 => 12, t if t.hostil() => 5, _ if b.cresce < 0 => 0, _ => 1 + r } }
impl Jogo {
    pub fn cria(&mut self, t: Tipo, p: [f64; 3]) { let y = self.acaso(360) as f32; let mut b = novo(t, p, y); if t == Tipo::Ovelha { b.cor = match self.acaso(100) { 0..5 => 15, 5..10 => 7, 10..15 => 8, 15..18 => 12, 18 => 6, _ => 0 }; } self.enfeita_bicho(&mut b); b.x.id = self.novo_id(); self.bichos.push(b); }
    pub fn sons_bicho(&mut self, tipo: Tipo, fim: &str, q: [f64; 3], bebe: bool) { let nome = if tipo.0 < fnaf::CRIATURAS { alloc::format!("{}{fim}", tipo.som()) } else { fnaf::som(tipo, fim) }; if self.sons.len() < 64 && !nome.is_empty() { let t = (self.quebrado() - self.quebrado()) as f32 * 0.2 + if bebe { 1.5 } else { 1.0 }; self.sons.push(crate::som::Pedido { nome, pos: Some(q), vol: if fim == "_passo" { 0.15 } else { 1.0 }, tom: t }); } }
    /// Machuca uma criatura. `de` é de onde veio o golpe, para empurrar.
    pub fn fere(&mut self, n: usize, dano: f32, de: Option<([f64; 3], f64)>, meu: bool) -> bool { self.fere_por(n, dano, de, meu, 0) }
    /// `quem` é o número da criatura que bateu, 0 se não foi uma.
    pub fn fere_por(&mut self, n: usize, dano: f32, de: Option<([f64; 3], f64)>, meu: bool, agressor: u32) -> bool {
        let quem = self.jogador.pos; let b = &mut self.bichos[n]; if b.vida <= 0.0 || b.golpe > 0 && dano <= b.ultimo { return false; } let novo = b.golpe <= 0; let bruto = dano; let dano = if novo { dano } else { dano - b.ultimo }; b.ultimo = bruto; let armadura = if b.tipo == Tipo::Zumbi { 2.0f32 } else if fnaf::criatura(b.tipo).is_some_and(|c| c.marcas & fnaf::ANIMATRONICO != 0) { 8.0 } else { 0.0 }; let dano = dano * (1.0 - (armadura - dano / 2.0).clamp(armadura * 0.2, 20.0) / 25.0);
        b.vida -= dano; if novo { b.golpe = 10; } if meu || agressor > 0 { b.x.por = if meu { Alvo::Jogador } else { Alvo::Bicho(agressor) }; b.x.por_t = 0; b.x.acao_t = b.x.acao_t.min(1); if b.x.dono { b.x.senta = false; } } if !b.tipo.hostil() { b.medo = 100; b.caminho.clear(); } else if meu { b.ve = true; b.longe = 0; } b.amor = 0; let id = b.x.id; if meu { self.anota_vitima(id); self.chama_iguais(n); } let b = &mut self.bichos[n];
        let (morreu, q) = (b.vida <= 0.0, b.pos); let nome = b.tipo; let bebe = b.cresce < 0; b.voz = -80; let _ = quem; self.sons_bicho(nome, if morreu { "_morre" } else { "_dor" }, q, bebe); let b = &mut self.bichos[n];
        if let Some((o, f)) = de.filter(|_| novo) { let f = f * (1.0 - f64::from(mobs::mobs().filter(|_| b.tipo.0 >= 8).map_or(0.0, |m| b.fase(m.de(b.tipo)).firme.clamp(0.0, 1.0)))); let (x, z) = (o[0] - b.pos[0], o[2] - b.pos[2]); let l = libm::sqrt(x * x + z * z).max(0.01); b.vel = [b.vel[0] / 2.0 - x / l * f, if b.no_chao { (b.vel[1] / 2.0 + f).min(0.4) } else { b.vel[1] }, b.vel[2] / 2.0 - z / l * f]; }
        if b.vida <= 0.0 { b.morte = 1; b.olha = [b.yaw, 0.0]; let b = b.clone(); let saque = if meu { self.saque } else { 0 }; let s = if self.regra.liga(crate::comandos::SOLTA_BICHO) { solta(&b, saque, &mut |n| self.acaso(n)) } else { Vec::new() }; for i in s { let v = [(self.quebrado() - 0.5) * 0.2, 0.2, (self.quebrado() - 0.5) * 0.2]; self.solta_item([b.pos[0], b.pos[1] + 0.3, b.pos[2]], v, i, 10); } if meu && self.regra.liga(crate::comandos::SOLTA_BICHO) && b.tipo.0 < fnaf::CRIATURAS && dist2(b.pos, quem) < 4096.0 { let r = self.acaso(3); self.espalha_xp([b.pos[0], b.pos[1] + 0.3, b.pos[2]], xp_de(&b, r)); self.feitos |= if b.tipo.hostil() { crate::menu::FEITO_MONSTRO } else { 0 }; } }
        true
    }
    /// Criatura no caminho do olhar, mais perto que o bloco mirado.
    pub fn bicho_mirado(&self, o: [f64; 3], d: [f64; 3], alcance: f64) -> Option<usize> {
        let max = self.mundo.mira(o, d, alcance).map_or(alcance, |a| libm::sqrt(dist2(a.2, o))); self.bichos.iter().enumerate().filter(|(_, b)| b.vida > 0.0 && (b.x.id == 0 || b.x.id != self.ia.montado)).filter_map(|(n, b)| { let c = b.caixa(); raio_caixa(o, d, core::array::from_fn(|i| c[i] + if i < 3 { -0.1 } else { 0.1 })).filter(|t| *t < max).map(|t| (n, t)) }).min_by(|a, b| a.1.total_cmp(&b.1)).map(|a| a.0)
    }
    /// Golpe do jogador. Devolve se acertou algo.
    pub fn golpeia(&mut self, mao: usize) -> bool {
        let o = self.jogador.olho(1.0); let d = crate::mat4::direcao(self.jogador.yaw, self.jogador.pitch).map(f64::from); let i = self.posse.inv[mao]; let (dano, vel) = arma(i); let k = ((self.carga as f32 + 0.5) * vel / 20.0).clamp(0.0, 1.0); self.carga = 0;
        let Some(n) = self.bicho_mirado(o, d, if self.criativo { 5.0 } else { 3.0 }) else { if let Some((n, _)) = self.bote_mirado(o, d, if self.criativo { 5.0 } else { 3.0 }) { self.fere_bote(n, dano * (0.2 + k * k * 0.8)); return true; } return self.rebate(o, d) }; let critico = k > 0.9 && self.jogador.queda > 0.0 && !self.jogador.no_chao && !self.jogador.na_agua && !self.jogador.correndo;
        let dano = (dano + 3.0 * self.vida.tem(ef::FORCA) as f32 - 4.0 * self.vida.tem(ef::FRAQUEZA) as f32).max(0.0); let mut dano = dano * (0.2 + k * k * 0.8); let espada = matches!(i.id, 268 | 272 | 267 | 283 | 276 | 477 | 468); let roda = espada && k > 0.9 && !critico && self.jogador.no_chao && !self.jogador.correndo; let alvo = self.bichos[n].caixa(); if critico { dano *= 1.5; } dano += k * crate::combate::extra_no(i, self.bichos[n].tipo); let forca = if self.jogador.correndo && k > 0.9 { 0.8 } else { 0.4 } + 0.5 * f64::from(i.nivel(EMPURRA)); let chama = i.nivel(CHAMAS); if chama > 0 && !self.bichos[n].nao_queima() { let b = &mut self.bichos[n]; b.fogo = b.fogo.max(80 * i32::from(chama)); } self.saque = i.nivel(SAQUE).into();
        if self.fere(n, dano, Some((self.jogador.pos, forca)), true) { self.gasta(mao, if matches!(i.id, 268 | 272 | 267 | 283 | 276 | 477 | 468) { 1 } else { 2 }); self.vida.cansaco += 0.1; if roda { self.varre(n, alvo, dano * f32::from(i.nivel(LARGO)) / (f32::from(i.nivel(LARGO)) + 1.0)); } if self.jogador.correndo { self.jogador.correndo = false; } if critico { let q = self.bichos[n].pos; let l = self.bichos[n].tamanho(); self.golpes(q, l.0 * 2.0, l.1, 24, tex::S_CRITICAL_HIT); } if dano >= 4.0 { let b = &self.bichos[n]; let (q, l) = (b.pos, b.tamanho()); self.golpes([q[0], q[1] + l.1 * 0.5, q[2]], 0.2, 0.0, (dano * 0.5) as u32, tex::S_DAMAGE); } }
        self.saque = 0; true
    }
    /// Golpe em área da espada: um de dano em quem está a um bloco do alvo.
    fn varre(&mut self, n: usize, c: [f64; 6], mais: f32) {
        let j = self.jogador.pos; let id = self.bichos[n].x.id; for k in 0..self.bichos.len() { let b = &self.bichos[k]; if k == n || b.x.id == id && id != 0 || b.x.dono || b.vida <= 0.0 || dist2(b.pos, j) >= 9.0 { continue; } let q = b.caixa(); if (0..3).all(|i| { let f = if i == 1 { 0.25 } else { 1.0 }; q[i] < c[i + 3] + f && q[i + 3] > c[i] - f }) { self.fere(k, 1.0 + mais, Some((j, 0.4)), true); } }
        let d = crate::mat4::direcao(self.jogador.yaw, 0.0).map(f64::from); self.nuvem([j[0] + d[0], j[1] + 0.9, j[2] + d[2]], 1.2, 0.1, 6); self.toca_em("lanca", j, 0.8);
    }
    /// Usa o item da mão numa criatura: comida, tesoura, balde.
    pub fn trata(&mut self, n: usize, mao: usize) -> bool {
        let i = self.posse.inv[mao]; if self.bichos[n].tipo.0 >= 8 || i.id == 383 { return self.trata_mob(n, mao); } let b = &mut self.bichos[n];
        if b.tipo.comida(i) { if b.cresce < 0 { b.cresce = (b.cresce + b.cresce.abs() / 10).min(0); } else if b.cresce == 0 && b.amor == 0 { b.amor = 600; } else { return false; } let q = b.pos; self.consome(mao); self.coracoes(q); return true; }
        if b.tipo == Tipo::Ovelha && i.id == 359 && !b.tosada && b.cresce >= 0 { b.tosada = true; let q = b.pos; self.toca_em("tosa", q, 1.0); let b = &mut self.bichos[n]; let (q, c) = (b.pos, b.cor); let n = 1 + self.acaso(3); for _ in 0..n { let v = [(self.quebrado() - 0.5) * 0.2, 0.2, (self.quebrado() - 0.5) * 0.2]; self.solta_item([q[0], q[1] + 1.0, q[2]], v, pilha(LA, c.into(), 1), 10); } self.gasta(mao, 1); return true; }
        if b.tipo == Tipo::Vaca && i.id == 325 && b.cresce >= 0 { if !self.criativo { self.posse.inv[mao].tira(1); let c = pilha(335, 0, 1); if self.posse.inv[mao].vazia() { self.posse.inv[mao] = c; } else { let r = self.posse.guarda(c); self.joga(r); } } return true; }
        false
    }
    /// Arco: `t` é quantos ticks ficou puxado.
    pub fn atira(&mut self, mao: usize, t: u32) {
        let c = (t as f64 / 20.0).min(1.0); let f = (c * c + c * 2.0) / 3.0; if f < 0.1 { return; } let Some(n) = (0..36).find(|n| self.posse.inv[*n].id == 262 && !self.posse.inv[*n].vazia()).or(self.criativo.then_some(0)) else { return };
        let arco = self.posse.inv[mao]; let infinito = arco.nivel(INFINITO) > 0; if !self.criativo && !infinito { self.posse.inv[n].tira(1); } let o = self.jogador.olho(1.0); let d = crate::mat4::direcao(self.jogador.yaw, self.jogador.pitch).map(f64::from); self.lanca([o[0], o[1] - 0.1, o[2]], d, f.min(1.0) * 3.0, 1.0, 2.0 + match arco.nivel(POTENCIA) { 0 => 0.0, n => 0.5 * f64::from(n) + 0.5 }, true, 262); if let Some(a) = self.flechas.last_mut() { a.critica = f >= 1.0; a.soco = arco.nivel(SOCO); a.acesa = arco.nivel(FLECHA_FOGO) > 0; a.some = infinito && !self.criativo; } self.gasta(mao, 1); self.toca_em("arco", o, 1.0);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn lanca(&mut self, pos: [f64; 3], d: [f64; 3], forca: f64, erro: f64, dano: f64, minha: bool, i: u16) { let l = libm::sqrt(d.iter().map(|v| v * v).sum()).max(0.001); let vel: [f64; 3] = core::array::from_fn(|i| (d[i] / l + (self.quebrado() + self.quebrado() - 1.0) * 2.45 * 0.0075 * erro) * forca); if self.flechas.len() > 100 { self.flechas.remove(0); } self.flechas.push(Flecha { pos, antes: pos, vel, dir: vel, dano, minha, presa: 0, idade: 0, critica: false, i, de: 0, soco: 0, acesa: false, some: false }); }
    /// Golpe numa bola de fogo no ar: ela volta para onde o jogador olha.
    fn rebate(&mut self, o: [f64; 3], d: [f64; 3]) -> bool { let Some(f) = self.flechas.iter_mut().find(|f| f.i == 385 && !f.minha && raio_caixa(o, d, core::array::from_fn(|i| f.pos[i % 3] + if i < 3 { -0.6 } else { 0.6 })).is_some_and(|t| t < 4.0)) else { return false }; f.minha = true; f.vel = d; f.dir = d; f.idade = 0; f.dano = 1000.0; true }
    /// Quem anda em bando ajuda o que apanhou.
    fn chama_iguais(&mut self, n: usize) { let (t, p) = (self.bichos[n].tipo, self.bichos[n].pos); if self.bichos[n].x.dono || !matches!(t, ia::LOBO | ia::ABELHA | ia::PIGLIN_ZUMBI | Tipo::Zumbi | ia::PIGLIN) { return; } for b in &mut self.bichos { if b.tipo == t && !b.x.dono && b.cresce >= 0 && dist2(b.pos, p) < 400.0 { b.x.por = Alvo::Jogador; b.x.por_t = 0; } } }
    /// Acaba a bola de neve, o ovo ou a pérola.
    fn estoura(&mut self, f: &Flecha, em: [f64; 3], bicho: Option<usize>) {
        if let Some(n) = bicho { let o = core::array::from_fn(|i| em[i] - f.vel[i]); let d = if f.i == 332 && self.bichos[n].tipo == ia::BLAZE { 3.0 } else { f.dano.max(0.01) as f32 }; self.fere_por(n, d, Some((o, 0.4)), f.minha, f.de); if f.i == 385 && !self.bichos[n].nao_queima() { self.bichos[n].fogo = 100; } }
        if f.i == 385 { if f.critica { let q = self.regra.liga(crate::comandos::ESTRAGA); self.explode_com(em, 1.0, q); } return; }
        if f.i == 384 { let n = 3 + self.acaso(5) + self.acaso(5); self.espalha_xp(em, n); self.toca_em("vidro", em, 1.0); }
        if f.i == 374 && !f.minha { let c = self.jogador.caixa(); let q: [f64; 3] = core::array::from_fn(|i| em[i].clamp(c[i], c[i + 3])); let d = libm::sqrt(dist2(q, em)); self.pocao_da_bruxa(d); self.nuvem(em, 2.0, 0.5, 20); self.toca_em("vidro", em, 1.0); }
        match f.i { 344 => if self.acaso(8) == 0 { let mut b = novo(Tipo::Galinha, em, 0.0); b.cresce = -24000; self.nascidos.push(b); }, 368 if f.minha && !self.vida.morto => { self.jogador.pos = [em[0], em[1] + 0.1, em[2]]; self.jogador.antes = self.jogador.pos; self.jogador.queda = 0.0; self.machuca(5.0, false, Causa::Queda); self.toca_em("teleporte", em, 1.0); } _ => {} }
        self.migalhas(pilha(f.i, 0, 1), em, [0.0, 1.0, 0.0], 8);
    }
    fn flechas_tick(&mut self) {
        let mut v = core::mem::take(&mut self.flechas);
        v.retain_mut(|f| {
            f.antes = f.pos; f.idade += 1; if !self.mundo.carregado(bloco_em(f.pos)) || f.idade > 1200 { return false; }
            let perto = { let c = self.jogador.caixa(); let k = f.pos; (0..3).all(|i| k[i] > c[i] - 0.7 && k[i] < c[i + 3] + 0.7) };
            if f.presa > 0 { f.presa += 1; let l = libm::sqrt(dist2(f.dir, [0.0; 3])).max(0.01); let q: [f64; 3] = core::array::from_fn(|i| f.pos[i] + f.dir[i] / l * 0.2); if self.mundo.bloco(bloco_em(q)) == 0 { f.presa = 0; f.vel = [0.0; 3]; } return !(f.minha && f.presa > 7 && perto && !self.vida.morto && !f.some && (self.criativo || self.posse.guarda(pilha(262, 0, 1)).vazia())); }
            let l = libm::sqrt(dist2(f.vel, [0.0; 3])); if l > 1e-6 {
                let d = f.vel.map(|v| v / l); let bloco = self.mundo.mira(f.pos, d, l).filter(|b| self.mundo.reg.solido(self.mundo.bloco(b.0))); let max = bloco.map_or(l, |b| libm::sqrt(dist2(b.2, f.pos))); let bola = f.i != 262; let mut forte = if bola { f.dano as f32 } else { libm::ceil(l * f.dano) as f32 }; if f.critica && !bola { forte += self.acaso(forte as u32 / 2 + 2) as f32; }
                if f.minha || f.de > 0 || f.idade > 5 { if let Some(n) = self.bichos.iter().enumerate().filter(|(_, b)| b.vida > 0.0 && (f.de == 0 || b.x.id != f.de)).filter_map(|(n, b)| { let c = b.caixa(); raio_caixa(f.pos, d, core::array::from_fn(|i| c[i] + if i < 3 { -0.3 } else { 0.3 })).filter(|t| *t <= max).map(|t| (n, t)) }).min_by(|a, b| a.1.total_cmp(&b.1)).map(|a| a.0) { if self.bichos[n].tipo == ENDERMAN && self.bichos[n].x.id > 0 { let mut b = self.bichos[n].clone(); self.teleporta(&mut b, 32); self.bichos[n] = b; return true; } if bola { let q = f.pos; self.estoura(f, q, Some(n)); return false; } let o = core::array::from_fn(|i| f.pos[i] - d[i]); let q = f.pos; self.toca_em("flecha", q, 0.8); if f.acesa && !self.bichos[n].nao_queima() { let b = &mut self.bichos[n]; b.fogo = b.fogo.max(100); } self.fere_por(n, forte, Some((o, 0.4 + 0.6 * f64::from(f.soco))), f.minha, f.de); return false; } }
                if !f.minha { let c = self.jogador.caixa(); if raio_caixa(f.pos, d, core::array::from_fn(|i| c[i] + if i < 3 { -0.3 } else { 0.3 })).is_some_and(|t| t <= max) { let o = core::array::from_fn(|i| f.pos[i] - d[i]); if f.de > 0 { self.anota_agressor(f.de); } if forte > 0.0 { let antes = self.vida.vida; if self.atinge(forte, o, if bola { Causa::Projetil } else { Causa::Flecha }) && !bola { f.vel = f.vel.map(|v| v * -0.1); f.dir = f.vel; f.idade = 0; return true; } let t = self.bichos.iter().find(|b| f.de > 0 && b.x.id == f.de).map(|b| b.tipo); if let Some(t) = t.filter(|_| self.vida.vida < antes) { self.deixa_efeito(t); } } if f.i == 385 && !self.criativo { if !self.escudo { self.queima_por(100); } } if bola { let q = f.pos; self.estoura(f, q, None); } return false; } }
                f.dir = f.vel; if let Some(b) = bloco { if bola { self.estoura(f, b.2, None); return false; } self.toca("flecha", b.0); let e = self.mundo.bloco(b.0); if id(e) == 598 { self.no_alvo(b.0, b.2); } if matches!(id(e), 143) && meta(e) & 8 == 0 { self.redstone_usa(b.0, e, false); } if id(e) == TNT && f.acesa { self.acende(b.0, 80); } f.pos = b.2; f.presa = 1; f.vel = [0.0; 3]; return true; }
            }
            for i in 0..3 { f.pos[i] += f.vel[i]; } if f.i == 332 && f.critica && !self.vida.morto { let o = self.jogador.pos; let q = [o[0] - f.pos[0], o[1] + 0.9 - f.pos[1], o[2] - f.pos[2]]; let l = libm::sqrt(dist2(q, [0.0; 3])).max(0.1); f.vel = core::array::from_fn(|i| f.vel[i] * 0.8 + q[i] / l * 0.08); f.dir = f.vel; if f.idade > 300 { return false; } return true; } let k = if agua_id(id(self.mundo.bloco(bloco_em(f.pos)))) { 0.6 } else if f.i == 385 { 1.0 } else { 0.99 }; f.vel = f.vel.map(|v| v * k); f.vel[1] -= if f.i == 262 { 0.05 } else if f.i == 385 { 0.0 } else if f.i == 384 { 0.07 } else { 0.03 }; if f.i == 385 { let q = f.pos; self.fumaca(q, 0.1, 0.1, 1, 1.0); } if f.critica && f.i == 262 { let q = f.pos; for k in 0..4 { let q = core::array::from_fn(|i| q[i] - f.vel[i] * f64::from(k) / 4.0); self.golpes(q, 0.0, 0.0, 1, tex::S_CRITICAL_HIT); if let Some(t) = self.partes.last_mut() { t.vel = [-f.vel[0] * 0.1, -f.vel[1] * 0.1 + 0.05, -f.vel[2] * 0.1]; } } } true
        });
        v.append(&mut self.flechas); self.flechas = v;
    }
    /// Flecha no alvo: quanto mais no centro, mais força, por 20 ticks.
    fn no_alvo(&mut self, p: BlockPos, h: [f64; 3]) { let mut v = [(h[0] - f64::from(p.x) - 0.5).abs(), (h[1] - f64::from(p.y) - 0.5).abs(), (h[2] - f64::from(p.z) - 0.5).abs()]; v.sort_by(f64::total_cmp); let m = v[1]; let f = libm::ceil(15.0 * ((0.5 - m) / 0.5).clamp(0.0, 1.0)).max(1.0) as u16; self.mundo.poe(p, e(598, f)); self.pede(p, 20, 0); }
    /// Golpe de criatura no jogador, já com a dificuldade.
    pub fn atinge(&mut self, dano: f32, de: [f64; 3], causa: Causa) -> bool {
        if self.dificuldade > 0 && dano > 0.0 && self.defende(de) { return self.segurou(dano, de, causa); } let d = match self.dificuldade { 0 => return false, 1 => (dano / 2.0 + 1.0).min(dano), 3 => dano * 1.5, _ => dano }; let antes = self.vida.vida; self.machuca(d, true, causa); if self.vida.vida < antes { self.empurra(de, 0.4); } false
    }
    fn empurra(&mut self, de: [f64; 3], f: f64) { let f = f * (1.0 - self.posse.firmeza()); if f <= 0.0 { return; } let j = &mut self.jogador; let (x, z) = (de[0] - j.pos[0], de[2] - j.pos[2]); let l = libm::sqrt(x * x + z * z).max(0.01); j.vel[0] = j.vel[0] / 2.0 - x / l * f; j.vel[2] = j.vel[2] / 2.0 - z / l * f; if j.no_chao { j.vel[1] = (j.vel[1] / 2.0 + f).min(0.4); } }
    /// TNT acesa no lugar do bloco.
    pub fn acende(&mut self, p: BlockPos, resta: i32) { if !self.regra.liga(crate::comandos::TNT_VALE) { return; } self.mundo.poe(p, 0); self.toca("pavio", p); let a = self.quebrado() * core::f64::consts::TAU; let q = [f64::from(p.x) + 0.5, f64::from(p.y), f64::from(p.z) + 0.5]; self.pavios.push(Pavio { pos: q, antes: q, vel: [-libm::sin(a) * 0.02, 0.2, -libm::cos(a) * 0.02], resta }); }
    /// Explosão pela conta de raios da 1.12.2.
    pub fn explode(&mut self, c: [f64; 3], forca: f64) { self.explode_com(c, forca, true); }
    /// Sem `quebra`, fere e empurra, mas não abre buraco.
    pub fn explode_com(&mut self, c: [f64; 3], forca: f64, quebra: bool) {
        if self.sons.len() < 64 { let t = (1.0 + (self.quebrado() - self.quebrado()) as f32 * 0.2) * 0.7; self.sons.push(crate::som::Pedido { nome: "explosao".into(), pos: Some(c), vol: 4.0, tom: t }); }
        let mut some: BTreeMap<(i32, i32, i32), Estado> = BTreeMap::new();
        for x in 0..16 { for y in 0..16 { for z in 0..16 { if ![x, y, z].iter().any(|v| *v == 0 || *v == 15) { continue; }
            let d = [x, y, z].map(|v| f64::from(v) / 15.0 * 2.0 - 1.0); let l = libm::sqrt(dist2(d, [0.0; 3])); let d = d.map(|v| v / l * 0.3); let mut p = c; let mut f = forca * (0.7 + self.quebrado() * 0.6);
            while f > 0.0 { let q = bloco_em(p); let e = self.mundo.bloco(q); if e != 0 { f -= (resiste(self.mundo.reg.de(e), id(e)) + 0.3) * 0.3; if f > 0.0 { some.insert((q.x, q.y, q.z), e); } } for i in 0..3 { p[i] += d[i]; } f -= 0.225; }
        } } }
        let raio = forca * 2.0; let efeito = |m: &Mundo, b: [f64; 6], pos: [f64; 3]| { let d = libm::sqrt(dist2(pos, c)) / raio; if d > 1.0 { return 0.0; } let mut n = 0; for x in 0..2 { for y in 0..3 { for z in 0..2 { let k = [f64::from(x), f64::from(y) / 2.0, f64::from(z)]; n += u32::from(ve(m, core::array::from_fn(|i| b[i] + (b[i + 3] - b[i]) * (0.05 + k[i] * 0.9)), c)); } } } (1.0 - d) * f64::from(n) / 12.0 }; let dano = |e: f64| ((e * e + e) / 2.0 * 7.0 * raio + 1.0) as f32;
        for n in 0..self.bichos.len() { let b = &self.bichos[n]; let e = efeito(&self.mundo, b.caixa(), b.pos); if e > 0.0 { self.fere(n, dano(e), Some((c, e * 0.8)), false); } }
        let e = efeito(&self.mundo, self.jogador.caixa(), self.jogador.pos); if e > 0.0 && !self.criativo { let d = dano(e); let e = if self.atinge(d, c, Causa::Explosao) { 0.0 } else { e * (1.0 - 0.15 * f64::from(self.veste(EXPLOSAO))).max(0.0) }; let o = self.jogador.olho(1.0); let l = libm::sqrt(dist2(o, c)).max(0.1); for i in 0..3 { self.jogador.vel[i] += (o[i] - c[i]) / l * e * 0.6; } }
        self.soltos.retain(|s| dist2(s.pos, c) > forca * forca);
        if !quebra { some.clear(); }
        for ((x, y, z), e) in some { let p = BlockPos { x, y, z }; if id(e) == MATRIZ || (agua_id(id(e)) || matches!(id(e), LAVA | LAVA_CORRE)) || self.mundo.bloco(p) != e { continue; } if id(e) == TNT { let r = 10 + self.acaso(20) as i32; self.acende(p, r); continue; } if forca == 4.0 || self.quebrado() < 1.0 / forca { self.arranca(p, (Ferramenta::Picareta, 4)); } else { self.tira(p); } }
        self.quebrados.clear(); self.estouro(c); self.estrondo = Some((libm::sqrt(dist2(c, self.jogador.pos)), forca as f32));
    }
    fn pavios_tick(&mut self) {
        let mut v = core::mem::take(&mut self.pavios); let mut boom = Vec::new();
        v.retain_mut(|t| { t.antes = t.pos; t.vel[1] -= 0.04; let d = t.vel; let (r, chao) = move_caixa(&self.mundo, &mut t.pos, 0.98, 0.98, d, 0.0, false); for i in 0..3 { if r[i] != d[i] { t.vel[i] = 0.0; } } let k = if chao { 0.7 * 0.98 } else { 0.98 }; t.vel = [t.vel[0] * k, t.vel[1] * 0.98, t.vel[2] * k]; t.resta -= 1; if t.resta <= 0 { boom.push(t.pos); } else if t.resta % 3 == 0 { self.fumaca([t.pos[0], t.pos[1] + 1.0, t.pos[2]], 0.0, 0.0, 1, 1.0); } t.resta > 0 });
        v.append(&mut self.pavios); self.pavios = v; for p in boom { self.explode([p[0], p[1] + 0.06, p[2]], 4.0); }
    }
    /// Quanto a noite tira da luz do céu.
    pub fn escuro(&self) -> i32 { ((1.0 - self.ceu(0.0).0.clamp(0.2, 1.0)) / 0.8 * 11.0) as i32 }
    /// Setenta por 17 × 17 chunks, como no Java, na proporção do que está carregado.
    pub(crate) fn maximo_de_maus(&self) -> u32 { let l = 2 * self.raio.min(7) as u32 + 1; 70 * l * l / 289 }
    fn nasce(&mut self) {
        if self.nasce_pacote() { return; }
        let (cx, cz) = self.chunk_atual(); let j = self.jogador.pos; let r = self.raio.min(7); let (mut maus, mut bons) = (0, 0); for b in &self.bichos { if b.tipo.hostil() { maus += 1; } else if dist2(b.pos, j) < 9216.0 { bons += 1; } }
        for x in -r..=r { for z in -r..=r { let (x, z) = (cx + x, cz + z); if self.povoados.contains(&(x, z)) || !self.mundo.chunk(x, z).is_some_and(|c| c.iluminado) { continue; } self.povoados.insert((x, z)); if self.acaso(10) == 0 { let t = TIPOS[self.acaso(4) as usize]; self.grupo(t, x, z, None, 4); } } }
        if self.tempo_total % 400 == 0 && bons < 10 { let t = TIPOS[self.acaso(4) as usize]; let (x, z) = (cx + self.acaso(9) as i32 - 4, cz + self.acaso(9) as i32 - 4); self.grupo(t, x, z, None, 4); }
        if self.dificuldade == 0 || !self.regra.liga(crate::comandos::MONSTROS) || maus >= self.maximo_de_maus() { return; }
        for _ in 0..6 { let (x, z) = (cx + self.acaso(2 * r as u32 + 1) as i32 - r, cz + self.acaso(2 * r as u32 + 1) as i32 - r); let n = self.mundo.chunk(x, z).filter(|c| c.iluminado).map_or(0, |c| c.s.len()) as u32 * 16; if n == 0 { continue; } let y = crate::mundo::FUNDO + 1 + self.acaso(n) as i32; let t = TIPOS[4 + [0, 0, 1, 1, 2, 2, 3][self.acaso(7) as usize]]; self.grupo(t, x, z, Some(y), 4); }
    }
    /// Grupo de criaturas perto de um ponto do chunk. Sem `y`, nasce na superfície.
    fn grupo(&mut self, t: Tipo, cx: i32, cz: i32, y: Option<i32>, n: u32) {
        let (mut x, mut z) = (cx * 16 + self.acaso(16) as i32, cz * 16 + self.acaso(16) as i32); let mal = t.hostil();
        for _ in 0..n {
            let p = BlockPos { x, y: y.unwrap_or(0), z }; x += self.acaso(6) as i32 - self.acaso(6) as i32; z += self.acaso(6) as i32 - self.acaso(6) as i32; if !self.mundo.carregado(p) { continue; }
            let p = if y.is_some() { p } else { let Some(y) = (1..200).rev().find(|y| self.mundo.reg.solido(self.mundo.bloco(BlockPos { y: *y, ..p }))) else { continue }; BlockPos { y: y + 1, ..p } };
            let chao = self.mundo.bloco(p.mais([0, -1, 0])); if !serve(&self.mundo, p) || !self.mundo.reg.tapa(chao) || agua_id(id(self.mundo.bloco(p))) { continue; } let l = self.mundo.luz(p); let (ceu, bloco) = (i32::from(l & 15), i32::from(l >> 4)); let c = [f64::from(p.x) + 0.5, f64::from(p.y), f64::from(p.z) + 0.5];
            if mal { if dist2(c, self.jogador.pos) < 576.0 || ceu > self.acaso(32) as i32 || bloco > 0 || !self.pode_monstro(p) || ceu - self.escuro() > self.acaso(8) as i32 || id(chao) == MATRIZ { continue; } if t == Tipo::Aranha && ![[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]].iter().all(|d| livre(&self.mundo, p.mais(*d))) { continue; } } else if id(chao) != GRAMA || bloco.max(ceu) <= 8 { continue; }
            self.cria(t, c);
        }
    }
    pub fn bichos_tick(&mut self, mao: usize) {
        if self.dificuldade == 0 { self.bichos.retain(|b| match fnaf::criatura(b.tipo) { Some(c) => c.marcas & fnaf::SOME_NO_PACIFICO == 0, None => !b.tipo.hostil() }); } if self.nascem && self.regra.liga(crate::comandos::NASCEM) { self.nasce(); } if self.nascem && self.regra.liga(crate::comandos::GAIOLAS) { self.gaiolas_tick(); } self.partes_tick(); self.pavios_tick(); self.flechas_tick(); let mut v = core::mem::take(&mut self.bichos); self.ve_todos(&mut v); let n = v.len();
        // um animal pode namorar um igual por perto
        let mut filhotes = Vec::new(); for a in 0..n { if v[a].amor == 0 || v[a].vida <= 0.0 { continue; } if let Some(b) = (0..n).find(|b| *b != a && v[*b].tipo == v[a].tipo && v[*b].amor > 0 && dist2(v[*b].pos, v[a].pos) < 64.0) { if dist2(v[a].pos, v[b].pos) < 4.0 { for k in [a, b] { v[k].amor = 0; v[k].cresce = 6000; } let mut f = novo(v[a].tipo, v[a].pos, v[a].yaw); f.cresce = -24000; f.cor = v[a].cor; f.x = v[a].x.filho(&v[b].x); f.vida = f.vida_cheia(); filhotes.push(f); let (q, n) = (v[a].pos, 1 + self.acaso(7)); self.espalha_xp(q, n); } else if v[a].idade % 10 == 0 { v[a].caminho = caminho(&self.mundo, bloco_em(v[a].pos), bloco_em(v[b].pos), 120); v[a].pressa = 1.0; } } }
        // empurrão entre os que se encostam
        let raios: Vec<(f64, f64)> = v.iter().map(|b| (b.pos[0], b.tamanho().0 / 2.0)).collect();
        for a in 0..n { for b in a + 1..n { let r = raios[a].1 + raios[b].1; if (raios[a].0 - raios[b].0).abs() >= r { continue; } let (p, q) = (v[a].pos, v[b].pos); let (x, z) = (q[0] - p[0], q[2] - p[2]); if x.abs() < r && z.abs() < r && (p[1] - q[1]).abs() < 1.5 { let l = x.abs().max(z.abs()).max(0.01); let k = 0.05 / libm::sqrt(l).max(0.3) / l.max(1.0); v[a].vel[0] -= x * k; v[a].vel[2] -= z * k; v[b].vel[0] += x * k; v[b].vel[2] += z * k; } } }
        let mut boom = Vec::new(); let mut k = 0;
        while k < v.len() { let b = &mut v[k]; let fica = self.um_bicho(b, mao, &mut boom); if fica { k += 1; } else { v.swap_remove(k); } }
        v.append(&mut self.bichos); v.append(&mut filhotes); v.append(&mut self.nascidos); self.bichos = v; self.golpes_de_bichos(); for c in boom { let q = self.regra.liga(crate::comandos::ESTRAGA); self.explode_com(c, 3.0, q); }
    }
    fn um_bicho(&mut self, b: &mut Bicho, mao: usize, boom: &mut Vec<[f64; 3]>) -> bool {
        b.antes = b.pos; b.yaw_antes = b.yaw; b.idade += 1; b.golpe = (b.golpe - 1).max(0); let aqui = bloco_em(b.pos); if !self.mundo.carregado(aqui) { return !b.tipo.hostil() || b.tipo.0 >= fnaf::CRIATURAS; }
        if b.vida <= 0.0 { b.morte += 1; if b.morte > 20 { let l = b.tamanho(); self.nuvem(b.pos, l.0 * 2.0, l.1, 20); self.divide(b); return false; } self.fisica(b, 0.0); return true; }
        let j = self.jogador.pos; let d2 = dist2(b.pos, j); let hostil = b.tipo.hostil(); if b.pos[1] < -128.0 { return false; }
        if b.x.bote == 0 && b.passageiro() && d2 > 4096.0 && (d2 > 16384.0 || self.acaso(600) == 0) { return false; }
        if hostil && b.x.bote == 0 && b.tipo.0 < fnaf::CRIATURAS { if d2 > 16384.0 { return false; } b.longe = if d2 > 1024.0 { b.longe + 1 } else { 0 }; if b.longe > 600 && self.acaso(800) == 0 { return false; } }
        b.cresce -= b.cresce.signum(); b.amor = b.amor.saturating_sub(1); b.medo = b.medo.saturating_sub(1); b.espera = (b.espera - 1).max(0); b.braco = (b.braco - 1).max(0); if b.amor % 20 == 1 { self.coracoes(b.pos); }
        // voz: quanto mais tempo calada, mais provável
        b.voz += 1; if self.acaso(1000) as i32 <= b.voz - 1 { b.voz = if hostil { -80 } else { -120 }; let fala = fnaf::criatura(b.tipo).is_none_or(|c| c.chance > 0 && self.acaso(c.chance) == 0); if fala { self.sons_bicho(b.tipo, "", b.pos, b.cresce < 0); } }
        // fogo e luz do sol
        let luz = self.mundo.luz(aqui); let claro = i32::from(luz >> 4).max(i32::from(luz & 15) - self.escuro()); let dentro = id(self.mundo.bloco(aqui)); let agua = agua_id(dentro); b.molhado = agua; let imune = b.nao_queima();
        if b.queima_no_sol() && luz & 15 == 15 && claro >= 12 && !agua && !self.clima.molha() && self.acaso(30) == 0 { b.fogo = 160; } if agua || b.fogo > 0 && self.chove_em(aqui) { b.fogo = 0; }
        // o corpo inteiro conta, não só os pés: lava tira 4, fogo 1, e quem sai continua queimando
        let (c, mut lava, mut chama) = (b.caixa(), false, false); let (a, z) = ([c[0] + 0.01, c[1], c[2] + 0.01].map(floor_i32), [c[3] - 0.01, c[4] - 0.01, c[5] - 0.01].map(floor_i32)); for y in a[1]..=z[1] { for q in a[2]..=z[2] { for x in a[0]..=z[0] { match id(self.mundo.bloco(BlockPos { x, y, z: q })) { LAVA | LAVA_CORRE => lava = true, FOGO | 599 => chama = true, _ => {} } } } }
        if imune { (lava, chama) = (false, false); b.fogo = 0; } if lava { b.fogo = 300; self.dano_simples(b, 4.0); } else if chama { b.fogo = b.fogo.max(160); self.dano_simples(b, 1.0); } if b.fogo > 0 { if b.fogo % 20 == 0 && !lava { self.dano_simples(b, 1.0); } b.fogo -= 1; if b.fogo % 4 == 0 { let l = b.tamanho(); self.fumaca(b.pos, l.0, l.1, 1, 2.0); } } if DIR.iter().chain([&[0; 3]]).any(|d| d[1] == 0 && id(self.mundo.bloco(aqui.mais(*d))) == CACTO && { let q = aqui.mais(*d); c[3] > f64::from(q.x) + 0.05 && c[0] < f64::from(q.x) + 0.95 && c[5] > f64::from(q.z) + 0.05 && c[2] < f64::from(q.z) + 0.95 }) { self.dano_simples(b, 1.0); }
        if b.vida <= 0.0 { return true; } if b.nova_ia() { return self.pensa(b, mao); }
        let podia = !self.vida.morto && !self.criativo; let mut frente = 0.0;
        if hostil {
            let alcance = if b.tipo == Tipo::Zumbi { 35.0 } else { 16.0 }; let olho = [j[0], j[1] + 1.62, j[2]]; let calma = b.tipo == Tipo::Aranha && claro >= 12;
            if b.idade % 5 == 0 { let v = podia && d2 < alcance * alcance && (!calma || b.ve) && ve(&self.mundo, b.olho(), olho); if v { b.ve = true; b.medo = 0; } else if b.ve { b.medo += 5; if b.medo > 60 || !podia { b.ve = false; b.caminho.clear(); } } if calma && self.acaso(100) == 0 { b.ve = false; } }
            if b.ve && podia {
                let l = b.tamanho().0; let perto = d2 < (l * 2.0) * (l * 2.0) + 0.6; b.olha = [rumo(b.pos, j), -(libm::atan2(olho[1] - b.olho()[1], libm::sqrt(d2)).to_degrees()) as f32]; b.pressa = 1.0;
                match b.tipo {
                    Tipo::Creeper => { let v = d2 < if b.pavio > 0 { 49.0 } else { 9.0 } && ve(&self.mundo, b.olho(), olho); b.pavio = (b.pavio + if v { 1 } else { -1 }).max(0); if b.pavio == 1 && v { let q = b.pos; self.toca_em("pavio", q, 1.0); } if b.pavio >= 30 { boom.push([b.pos[0], b.pos[1] + 0.5, b.pos[2]]); return false; } }
                    Tipo::Esqueleto => if d2 < 225.0 && b.medo == 0 { b.caminho.clear(); b.yaw = gira_ate(b.yaw, b.olha[0], 20.0); if b.espera == 0 { b.espera = 40; b.braco = 10; let o = b.olho(); let h = libm::sqrt((j[0] - o[0]) * (j[0] - o[0]) + (j[2] - o[2]) * (j[2] - o[2])); let e = 6.0; self.lanca(o, [j[0] - o[0], j[1] + 0.6 - o[1] + h * 0.2, j[2] - o[2]], 1.6, e, 2.0, false, 262); self.toca_em("arco", o, 1.0); } },
                    t => { if perto && b.espera == 0 { b.espera = 20; b.braco = 6; self.atinge(if t == Tipo::Zumbi { 3.0 } else { 2.0 }, b.pos, Causa::Golpe); self.quem = Some((t, self.tempo_total)); } else if t == Tipo::Aranha && b.no_chao && (4.0..16.0).contains(&d2) && self.acaso(5) == 0 { let h = libm::sqrt(d2).max(0.1); b.vel = [(j[0] - b.pos[0]) / h * 0.4 + b.vel[0] * 0.2, 0.4, (j[2] - b.pos[2]) / h * 0.4 + b.vel[2] * 0.2]; } }
                }
                let para = b.tipo == Tipo::Esqueleto && d2 < 225.0 && b.medo == 0 || b.pavio > 0; if !para && b.idade % (10 + (d2 as u32 / 64).min(20)) == 0 { b.caminho = caminho(&self.mundo, aqui, bloco_em(j), 250); if b.caminho.is_empty() && !perto { b.caminho.push(bloco_em(j)); } }
            } else { b.pavio = (b.pavio - 1).max(0); }
        } else {
            if self.tempo_total % 6000 == u32::from(b.cor) * 7 && b.tipo == Tipo::Galinha && b.cresce >= 0 { self.solta_item([b.pos[0], b.pos[1] + 0.2, b.pos[2]], [0.0, 0.1, 0.0], pilha(344, 0, 1), 10); }
            if b.medo > 0 { if b.caminho.is_empty() { b.pressa = 1.6; self.passeia(b, 5); } }
            else if d2 < 64.0 && podia && b.tipo.comida(self.posse.inv[mao]) { b.olha = [rumo(b.pos, j), 0.0]; if d2 < 6.25 { b.caminho.clear(); } else if b.idade % 10 == 0 { b.caminho = caminho(&self.mundo, aqui, bloco_em(j), 120); b.pressa = 1.15; } }
            else if b.tipo == Tipo::Ovelha && self.acaso(if b.cresce < 0 { 50 } else { 1000 }) == 0 && id(self.mundo.bloco(aqui.mais([0, -1, 0]))) == GRAMA { self.mundo.poe(aqui.mais([0, -1, 0]), e(TERRA, 0)); b.tosada = false; if b.cresce < 0 { b.cresce = (b.cresce + 1200).min(0); } }
        }
        if b.caminho.is_empty() && b.medo == 0 && !(b.ve && podia) { b.pressa = 1.0; if self.acaso(120) == 0 { self.passeia(b, 10); } else if d2 < 64.0 && b.idade / 80 % 3 == 0 { b.olha = [rumo(b.pos, j), (d2 < 9.0) as u8 as f32 * -8.0]; } else if self.acaso(100) == 0 { let g = self.acaso(120) as f32 - 60.0; b.olha = [b.yaw + g, 0.0]; } }
        // anda para o próximo ponto do caminho
        if let Some(&p) = b.caminho.first() {
            let q = [f64::from(p.x) + 0.5, f64::from(p.y), f64::from(p.z) + 0.5]; let (x, z) = (q[0] - b.pos[0], q[2] - b.pos[2]);
            if x * x + z * z < 0.12 && (b.pos[1] - q[1]).abs() < 1.2 { b.caminho.remove(0); b.preso = 0; } else { b.yaw = gira_ate(b.yaw, rumo(b.pos, q), 30.0); frente = 1.0; b.preso += 1; if b.preso > 60 { b.caminho.clear(); b.preso = 0; } if !b.ve || !podia { b.olha = [b.yaw, 0.0]; } if q[1] > b.pos[1] + 0.6 && x * x + z * z < 2.0 && b.no_chao { b.vel[1] = 0.42; } }
        }
        let d = volta(b.olha[0] - b.yaw); if d.abs() > 75.0 { b.yaw += d - 75.0 * d.signum(); } if frente == 0.0 && d.abs() > 10.0 && b.idade % 40 < 10 { b.yaw = gira_ate(b.yaw, b.olha[0], 10.0); }
        self.fisica(b, frente); true
    }
    pub fn dano_simples(&mut self, b: &mut Bicho, d: f32) { if b.golpe > 0 || b.vida <= 0.0 { return; } b.vida -= d; b.golpe = 10; if b.vida <= 0.0 { b.morte = 1; let s = solta(b, 0, &mut |n| self.acaso(n)); for i in s { self.solta_item([b.pos[0], b.pos[1] + 0.3, b.pos[2]], [0.0, 0.2, 0.0], i, 10); } } else if !b.tipo.hostil() { b.medo = 100; } }
    pub fn passeia(&mut self, b: &mut Bicho, r: u32) { let p = bloco_em(b.pos); let a = p.mais([self.acaso(2 * r + 1) as i32 - r as i32, 0, self.acaso(2 * r + 1) as i32 - r as i32]); if let Some(q) = [0, 1, -1, 2, -2, 3, -3].into_iter().map(|y| a.mais([0, y, 0])).find(|q| cabe(&self.mundo, *q, b.tamanho().1 < 1.0) && !agua_id(id(self.mundo.bloco(*q)))) { b.caminho = caminho_de(&self.mundo, p, q, 80, b.tamanho().1 < 1.0); } }
    pub fn fisica(&mut self, b: &mut Bicho, frente: f64) {
        let m = &self.mundo; let (l, a) = b.tamanho(); let q = bloco_em([b.pos[0], b.pos[1] + 0.3, b.pos[2]]); let liquido = agua_id(id(m.bloco(q))) || matches!(id(m.bloco(q)), LAVA | LAVA_CORRE); let v = mobs::mobs().filter(|_| b.tipo.0 >= 8).map_or(b.tipo.medidas().3, |k| f64::from(b.fase(k.de(b.tipo)).vel)) * b.pressa * if b.x.acao == ia::Acao::Duto { 0.565 } else { 1.0 }; let ac = frente * 0.98 * if liquido { 0.02 } else if b.no_chao { v * v } else { 0.02 * v };
        let r = f64::from(b.yaw).to_radians(); b.vel[0] -= libm::sin(r) * ac; b.vel[2] += libm::cos(r) * ac; if liquido { b.vel[1] += 0.04; }
        let d = b.vel; let (r, chao) = move_caixa(m, &mut b.pos, l, a, d, 0.6, b.no_chao); let bate = r[0] != d[0] || r[2] != d[2]; for i in 0..3 { if r[i] != d[i] { b.vel[i] = 0.0; } }
        if liquido { b.queda = 0.0; } else if chao { let q = core::mem::take(&mut b.queda); if q > 3.0 && !b.nao_cai() { self.dano_simples(b, libm::ceil(q - 3.0) as f32); } } else if r[1] < 0.0 { b.queda -= r[1]; }
        let k = if liquido { 0.8 } else if chao { 0.546 } else { 0.91 }; b.no_chao = chao; b.vel[0] *= k; b.vel[2] *= k; b.vel[1] = if liquido { b.vel[1] * 0.8 - 0.02 } else { (b.vel[1] - 0.08) * 0.98 }; if b.tipo == Tipo::Galinha && !chao && b.vel[1] < 0.0 { b.vel[1] *= 0.6; } if bate && (liquido || b.sobe_parede() && frente > 0.0) { b.vel[1] = 0.2; } else if bate && chao && frente > 0.0 { b.vel[1] = 0.42; }
        let (x, z) = (b.pos[0] - b.antes[0], b.pos[2] - b.antes[2]); let w = (libm::sqrt(x * x + z * z) as f32 * 4.0).min(1.0); b.quanto += (w - b.quanto) * 0.4; b.anda += b.quanto;
        if b.tipo.0 >= fnaf::CRIATURAS && chao { b.x.passo += libm::sqrt(x * x + z * z) as f32 * 0.6; if b.x.passo > 1.0 { b.x.passo = 0.0; self.sons_bicho(b.tipo, "_passo", b.pos, false); } }
    }
}
#[cfg(test)]
mod testes {
    use super::*; use crate::{jogo::{Comandos, testes::{p, passa, plano}}};
    fn com(t: Tipo, q: [f64; 3]) -> Jogo { let mut g = plano(); g.tempo = 18000; g.nascem = false; g.bichos.push(novo(t, q, 0.0)); g }
    #[test]
    fn caminho_contorna_parede_e_sobe_degrau() {
        let mut g = plano(); for z in -3..=3 { for y in 4..7 { g.mundo.poe(p(3, y, z), e(PEDRA, 0)); } } let v = caminho(&g.mundo, p(0, 4, 0), p(6, 4, 0), 400); assert_eq!(v.last(), Some(&p(6, 4, 0))); assert!(v.iter().any(|q| q.z.abs() == 4) && v.iter().all(|q| livre(&g.mundo, *q)));
        for z in -20..20 { g.mundo.poe(p(5, 4, z), e(PEDRA, 0)); } let v = caminho(&g.mundo, p(4, 4, 0), p(7, 4, 0), 400); assert!(v.contains(&p(5, 5, 0)) && v.last() == Some(&p(7, 4, 0)));
    }
    #[test]
    fn zumbi_persegue_bate_e_morre() {
        let mut g = com(Tipo::Zumbi, [8.5, 4.0, 0.5]); let mut n = 0; while g.vida.vida == 20.0 { g.tick(&Comandos::default(), 0); n += 1; assert!(n < 200, "{:?}", g.bichos); } assert!((40..160).contains(&n), "2,3 blocos por segundo: {n}"); assert_eq!(g.vida.vida, 17.0);
        g.criativo = true; g.posse.inv[0] = pilha(276, 0, 1); let mut golpes = 0; while g.bichos.first().is_some_and(|b| b.vida > 0.0) { let b = g.bichos[0].pos; let j = g.jogador.pos; g.jogador.yaw = rumo(j, b); g.jogador.pitch = 20.0; passa(&mut g, 14); let b = g.bichos[0].pos; g.jogador.pos = [b[0] - 1.5, 4.0, b[2]]; g.jogador.yaw = -90.0; let v = g.bichos[0].vida; g.tick(&Comandos { atacar: true, ..Default::default() }, 0); golpes += u32::from(g.bichos[0].vida < v); assert!(golpes < 9); } assert!((3..=4).contains(&golpes), "espada de diamante: {golpes}"); passa(&mut g, 30); assert!(g.bichos.is_empty(), "{:?} {:?}", g.bichos, g.jogador.pos);
    }
    #[test]
    fn creeper_explode_e_esqueleto_atira() {
        let mut g = com(Tipo::Creeper, [2.0, 4.0, 0.5]); passa(&mut g, 60); assert!(g.bichos.is_empty() && g.vida.vida < 10.0, "{} {:?}", g.vida.vida, g.bichos); assert_eq!(g.mundo.bloco(p(2, 3, 0)), 0); assert!(g.estrondo.is_some());
        let mut g = com(Tipo::Esqueleto, [10.0, 4.0, 0.5]); let mut n = 0; while g.vida.vida == 20.0 { g.tick(&Comandos::default(), 0); n += 1; assert!(n < 600); } assert!(g.bichos[0].pos[0] > 6.0, "fica longe");
        let mut g = com(Tipo::Zumbi, [8.5, 4.0, 0.5]); g.dificuldade = 0; passa(&mut g, 3); assert!(g.bichos.is_empty(), "no pacífico somem");
    }
    #[test]
    fn criar_tosar_e_ordenhar() {
        let mut g = com(Tipo::Vaca, [2.5, 4.0, 0.5]); g.tempo = 6000; g.bichos.push(novo(Tipo::Vaca, [2.5, 4.0, 3.5], 0.0)); g.posse.inv[0] = pilha(296, 0, 2); assert!(g.trata(0, 0) && g.trata(1, 0) && !g.trata(0, 0)); assert!(g.posse.inv[0].vazia()); let mut n = 0; while g.bichos.len() < 3 { passa(&mut g, 1); n += 1; assert!(n < 400); } assert!(g.bichos.iter().any(|b| b.cresce < -23000));
        g.posse.inv[0] = pilha(325, 0, 1); assert!(g.trata(0, 0)); assert_eq!(g.posse.inv[0].id, 335); g.bichos.push(novo(Tipo::Ovelha, [0.5, 4.0, 5.5], 0.0)); let k = g.bichos.len() - 1; g.posse.inv[0] = pilha(359, 0, 1); let s = g.soltos.len(); assert!(g.trata(k, 0) && !g.trata(k, 0)); assert!(g.soltos.len() > s && g.posse.inv[0].dano == 1);
        let t = g.bichos[k].texto(); let b = Bicho::le(t.split(' ')).unwrap(); assert_eq!((b.tipo, b.tosada, b.texto()), (Tipo::Ovelha, true, t));
    }
    #[test]
    fn tnt_abre_buraco_e_acende_a_vizinha() {
        let mut g = com(Tipo::Porco, [30.0, 4.0, 30.0]); g.jogador.pos = [12.5, 4.0, 12.5]; g.mundo.poe(p(0, 4, 0), e(TNT, 0)); g.mundo.poe(p(2, 4, 0), e(TNT, 0)); g.mundo.poe(p(0, 3, 3), e(OBSIDIANA, 0)); g.acende(p(0, 4, 0), 80); passa(&mut g, 78); assert_eq!(id(g.mundo.bloco(p(2, 4, 0))), TNT); passa(&mut g, 4); assert_eq!((g.pavios.len(), g.mundo.bloco(p(0, 3, 0))), (1, 0)); passa(&mut g, 40); assert!(g.pavios.is_empty()); assert_eq!(id(g.mundo.bloco(p(0, 3, 3))), OBSIDIANA); assert_eq!(id(g.mundo.bloco(p(0, 0, 0))), id(plano().mundo.bloco(p(0, 0, 0))));
    }
    #[test]
    fn flecha_recolhida_no_criativo_nao_vira_item() {
        for criativo in [false, true] { let mut g = plano(); g.criativo = criativo; let q = g.jogador.pos; g.lanca([q[0], q[1] + 0.5, q[2] + 0.5], [0.0, -1.0, 0.0], 0.5, 0.0, 2.0, true, 262); for _ in 0..40 { g.flechas_tick(); } assert!(g.flechas.is_empty()); assert_eq!(g.posse.inv.iter().filter(|i| i.id == 262).count(), usize::from(!criativo)); }
    }
    #[test]
    fn flecha_do_jogador_acerta_longe() {
        let mut g = com(Tipo::Porco, [0.5, 4.0, 12.5]); g.jogador.pos = [0.5, 4.0, 0.5]; g.jogador.yaw = 0.0; g.jogador.pitch = 3.0; g.posse.inv[5] = pilha(262, 0, 2); g.atira(0, 20); assert_eq!(g.posse.inv[5].n, 1); for _ in 0..12 { g.tick(&Comandos::default(), 0); } assert!(g.bichos.is_empty() || g.bichos[0].vida <= 4.0, "{:?}", g.bichos[0].vida);
        g.bichos.clear(); g.jogador.pitch = 60.0; g.atira(0, 20); passa(&mut g, 4); assert_eq!(g.flechas.len(), 1); assert!(g.flechas[0].presa > 0);
    }
    #[test]
    fn lava_fogo_e_cacto_matam() {
        for (b, max) in [(e(LAVA, 0), 40), (e(FOGO, 0), 260)] { let mut g = plano(); g.jogador.pos = [30.5, 4.0, 30.5]; g.nascem = false; g.mundo.poe(p(0, 3, 0), e(NETHERRACK, 0)); for d in [[1, 4, 0], [-1, 4, 0], [0, 4, 1], [0, 4, -1], [1, 5, 0], [-1, 5, 0], [0, 5, 1], [0, 5, -1]] { g.mundo.poe(p(d[0], d[1], d[2]), e(PEDRA, 0)); } g.mundo.poe(p(0, 4, 0), b); g.cria(Tipo::Vaca, [0.5, 4.0, 0.5]); let mut t = 0; while g.bichos.iter().any(|b| b.vida > 0.0) { passa(&mut g, 1); t += 1; assert!(t < max, "ainda vivo em {}", id(b)); } assert!(t > 5); }
    }
}
