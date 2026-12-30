//! Partículas com os desenhos, tamanhos e movimentos do Java: fumaça, chama, lava, corações, explosão, gotas, folhas e pedaços de bloco.
use crate::{biomas, bichos::bloco_em, blocos::*, itens::Pilha, jogo::Jogo, mundo::{BlockPos, floor_i32}, tex};
/// De onde sai o desenho.
#[derive(Clone, Copy, Debug)]
pub enum Arte { /// Um quarto da textura de um bloco, a partir deste ponto
    Pedaco(u16, [u8; 2]), /// Desenhos de 8x8 que mudam com a idade: o primeiro, quantos e se do último para o primeiro
    Serie(u16, u8, bool), Explosao }
impl Arte {
    /// Célula, começo e lado do desenho, em frações da célula.
    pub fn lugar(self, idade: i16, vida: i16) -> (u16, [f32; 2], f32) {
        let k = |n: u8| (i32::from(idade.max(0)) * i32::from(n - 1) / i32::from(vida.max(1))).min(i32::from(n - 1)) as u16;
        match self { Arte::Pedaco(t, uv) => (t, uv.map(|v| f32::from(v) / 16.0), 0.25), Arte::Serie(s, n, volta) => { let q = s + if volta { u16::from(n) - 1 - k(n) } else { k(n) }; (tex::PARTES + q / 4, [f32::from(q % 2) * 0.5, f32::from(q / 2 % 2) * 0.5], 0.5) } Arte::Explosao => { let n = (tex::EXPLOSAO - tex::AGUA_CORRE_0) / 2 + k(16); (tex::AGUA_CORRE_0 + n / 16 * 64 + n % 16 * 2, [0.0; 2], 2.0) } }
    }
}
/// Como o tamanho muda com a idade.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Muda { Fixo, Nasce, Chama, Lava }
/// O que nasce quando esta acaba ou bate no chão.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Depois { Nada, Cai(bool), Pinga(bool) }
#[derive(Clone, Copy, Debug)]
pub struct Parte { pub pos: [f64; 3], pub antes: [f64; 3], pub vel: [f64; 3], /// Negativa: ainda não apareceu
    pub idade: i16, pub vida: i16, pub arte: Arte, pub cor: u32, /// Metade do lado, em blocos
    pub tam: f32, pub peso: f64, pub atrito: f64, pub bate: bool, pub muda: Muda, pub depois: Depois, /// Não escurece com a luz do lugar
    pub brilha: bool }
impl Parte {
    pub fn tamanho(&self, parcial: f32) -> f32 { if self.idade < 0 { return 0.0; } let f = ((f32::from(self.idade) + parcial) / f32::from(self.vida.max(1))).clamp(0.0, 1.0); self.tam * match self.muda { Muda::Fixo => 1.0, Muda::Nasce => (f * 32.0).min(1.0), Muda::Chama => 1.0 - f * f * 0.5, Muda::Lava => 1.0 - f * f } }
}
/// O máximo de uma vez; o Java aceita muito mais, mas aqui a memória do quadro é curta.
const MAXIMO: usize = 900;
const CINZA: Arte = Arte::Serie(tex::S_GENERIC_0, 8, true);
fn cinza(k: f64) -> u32 { let c = (k.clamp(0.0, 1.0) * 255.0) as u32; 0xFF00_0000 | c * 0x1_0101 }
fn liquido(e: Estado) -> bool { agua_id(id(e)) || matches!(id(e), LAVA | LAVA_CORRE) }
fn agua(e: Estado) -> bool { agua_id(id(e)) }
impl Jogo {
    fn vida_de(&mut self, base: f64, a: f64, b: f64) -> i16 { (base / (self.quebrado() * a + b)) as i16 }
    fn normal(&mut self) -> f64 { (0..6).map(|_| self.quebrado()).sum::<f64>() / 3.0 - 1.0 }
    /// Base de quase todas: tamanho de 0,1 a 0,2 e meio segundo de vida.
    pub fn solta(&mut self, pos: [f64; 3], vel: [f64; 3], arte: Arte) -> Option<&mut Parte> {
        if self.partes.len() >= MAXIMO || self.poupa > 0 && self.quebrado() < [0.0, 0.5, 0.85][usize::from(self.poupa.min(2))] { return None; } let tam = 0.1 * (self.quebrado() as f32 * 0.5 + 0.5) * 2.0;
        self.partes.push(Parte { pos, antes: pos, vel, idade: 0, vida: 10, arte, cor: !0, tam, peso: 0.0, atrito: 0.98, bate: false, muda: Muda::Fixo, depois: Depois::Nada, brilha: false }); self.partes.last_mut()
    }
    /// O empurrão ao acaso que o Java dá às partículas jogadas com velocidade.
    fn espalha(&mut self, v: [f64; 3]) -> [f64; 3] { let v: [f64; 3] = core::array::from_fn(|i| v[i] + (self.quebrado() * 2.0 - 1.0) * 0.4); let d = (self.quebrado() + self.quebrado() + 1.0) * 0.15 * 0.4 / libm::sqrt(v.iter().map(|v| v * v).sum::<f64>()).max(1e-4); [v[0] * d, v[1] * d + 0.1, v[2] * d] }
    fn em_volta(&mut self, p: [f64; 3], l: f64, a: f64) -> [f64; 3] { [p[0] + (self.quebrado() - 0.5) * l, p[1] + self.quebrado() * a, p[2] + (self.quebrado() - 0.5) * l] }
    /// Nuvem branca de quando uma criatura some.
    pub fn nuvem(&mut self, p: [f64; 3], larg: f64, alt: f64, n: u32) {
        for _ in 0..n { let q = self.em_volta(p, larg, alt); let v: [f64; 3] = core::array::from_fn(|_| self.normal() * 0.02 + (self.quebrado() * 2.0 - 1.0) * 0.05); let (r, c, vida) = (self.quebrado() as f32, self.quebrado(), self.vida_de(16.0, 0.8, 0.2) + 2); if let Some(t) = self.solta(q, v, CINZA) { (t.tam, t.cor, t.vida, t.peso, t.atrito) = (0.1 * (r * r * 6.0 + 1.0), cinza(c * 0.3 + 0.7), vida, -0.1, 0.9); } }
    }
    /// Fumaça escura que sobe; `k` maior que 1 é a da fogueira e do fogo.
    pub fn fumaca(&mut self, p: [f64; 3], larg: f64, alt: f64, n: u32, k: f32) {
        for _ in 0..n { let q = self.em_volta(p, larg, alt); let v = self.espalha([0.0; 3]).map(|v| v * 0.1); let c = self.quebrado(); let vida = (f32::from(self.vida_de(8.0, 0.8, 0.2)) * k) as i16; if let Some(t) = self.solta(q, v, CINZA) { t.tam *= 0.75 * k; (t.cor, t.vida, t.peso, t.atrito, t.bate, t.muda) = (cinza(c * 0.3), vida.max(1), -0.1, 0.96, true, Muda::Nasce); } }
    }
    pub fn chama(&mut self, p: [f64; 3]) { let v = self.espalha([0.0; 3]).map(|v| v * 0.01); let q = core::array::from_fn(|i| p[i] + (self.quebrado() - self.quebrado()) * 0.05); let vida = self.vida_de(8.0, 0.8, 0.2) + 4; if let Some(t) = self.solta(q, v, Arte::Serie(tex::S_FLAME, 1, false)) { (t.vida, t.atrito, t.muda, t.brilha) = (vida, 0.96, Muda::Chama, true); } }
    /// Pó de redstone, desta cor.
    pub fn po(&mut self, p: [f64; 3], c: u32) { let v = self.espalha([0.0; 3]).map(|v| v * 0.1); let k = (self.quebrado() * 0.4 + 0.6) as f32; let vida = self.vida_de(8.0, 0.8, 0.2); if let Some(t) = self.solta(p, v, CINZA) { t.tam *= 0.75; (t.cor, t.vida, t.atrito, t.muda) = (crate::modelo::escurece(c, k), vida, 0.96, Muda::Nasce); } }
    /// Gota de lava que salta da superfície.
    fn salpico_lava(&mut self, p: [f64; 3]) { let v = self.espalha([0.0; 3]); let y = self.quebrado() * 0.4 + 0.05; let k = self.quebrado() as f32 * 2.0 + 0.2; let vida = self.vida_de(16.0, 0.8, 0.2); if let Some(t) = self.solta(p, [v[0] * 0.8, y, v[2] * 0.8], Arte::Serie(tex::S_LAVA, 1, false)) { t.tam *= k; (t.vida, t.peso, t.atrito, t.bate, t.muda, t.brilha) = (vida, 0.75, 0.999, true, Muda::Lava, true); } }
    /// Pontos de dano: `s` escolhe o desenho (golpe forte ou coração escuro).
    pub fn golpes(&mut self, p: [f64; 3], larg: f64, alt: f64, n: u32, s: u16) { for _ in 0..n { let q = self.em_volta(p, larg, alt); let v = self.espalha([0.0; 3]).map(|v| v * 0.1 + (self.quebrado() - 0.5) * 0.4); let c = self.quebrado() * 0.3 + 0.6; let vida = self.vida_de(6.0, 0.8, 0.6); if let Some(t) = self.solta(q, v, Arte::Serie(s, 1, false)) { t.tam *= 0.75; (t.cor, t.vida, t.peso, t.atrito, t.muda, t.brilha) = (cinza(c), vida, 0.5, 0.7, Muda::Nasce, true); } } }
    pub fn coracoes(&mut self, q: [f64; 3]) { for _ in 0..7 { let p = self.em_volta([q[0], q[1] + 0.5, q[2]], 1.2, 1.2); let v = self.espalha([0.0; 3]).map(|v| v * 0.01); if let Some(t) = self.solta(p, [v[0], v[1] + 0.1, v[2]], Arte::Serie(tex::S_HEART, 1, false)) { t.tam *= 1.5; (t.vida, t.atrito, t.muda) = (16, 0.86, Muda::Nasce); } } }
    /// Brilho verde da farinha de osso.
    pub fn brilho(&mut self, q: [f64; 3], cor: u32) { let v = self.espalha([0.0; 3]).map(|v| v * 0.2); let vida = self.vida_de(20.0, 0.8, 0.2); let k = self.quebrado() as f32 * 0.5 + 0.8; if let Some(t) = self.solta(q, [v[0], v[1] * 0.3, v[2]], Arte::Serie(tex::S_GLINT, 1, false)) { t.tam *= k; (t.vida, t.cor, t.atrito, t.brilha) = (vida.min(40), cor, 0.9, true); } }
    pub fn nota_no_ar(&mut self, p: BlockPos, cor: u32) { let q = [f64::from(p.x) + 0.5, f64::from(p.y) + 1.2, f64::from(p.z) + 0.5]; if let Some(t) = self.solta(q, [0.0, 0.2, 0.0], Arte::Serie(tex::S_NOTE, 1, false)) { t.tam *= 1.5; (t.vida, t.cor, t.atrito, t.muda) = (6, cor, 0.66, Muda::Nasce); } }
    /// O clarão da explosão: seis nuvens por tick, durante oito ticks, e a fumaça que sobra.
    pub fn estouro(&mut self, c: [f64; 3]) {
        for i in 0..48 { let q = core::array::from_fn(|n| c[n] + (self.quebrado() - self.quebrado()) * 4.0); let k = self.quebrado() * 0.6 + 0.4; let vida = 6 + self.acaso(4) as i16; if let Some(t) = self.solta(q, [0.0; 3], Arte::Explosao) { (t.tam, t.cor, t.vida, t.idade, t.brilha) = (2.0 * (1.0 - i as f32 / 48.0 * 0.5), cinza(k), vida, -(i / 6), true); } }
        self.nuvem([c[0], c[1] - 1.0, c[2]], 4.0, 3.0, 24); self.fumaca([c[0], c[1] - 1.0, c[2]], 4.0, 3.0, 24, 1.0);
    }
    /// Um pedacinho de bloco com a velocidade dada.
    fn lasca(&mut self, q: [f64; 3], v: [f64; 3], t: u16, c: u32) { let v = self.espalha(v); let uv = [self.acaso(13) as u8, self.acaso(13) as u8]; let vida = self.vida_de(4.0, 0.9, 0.1); if let Some(p) = self.solta(q, v, Arte::Pedaco(t, uv)) { p.tam *= 0.5; (p.vida, p.cor, p.peso, p.bate) = (vida, c, 1.0, true); } }
    fn pele_de(&self, p: BlockPos, e: Estado) -> (u16, u32) {
        let t = self.mundo.reg.textura(e, 2); let b = self.mundo.reg.de(e).tinta; let c = match b { Tinta::Grama if id(e) != GRAMA => 1, Tinta::Folha if id(e) != NENUFAR && !(id(e) == FOLHAS && matches!(meta(e) & 3, 1 | 2)) => 2, _ => 0 };
        let c = if c == 0 { crate::modelo::tinta(&self.mundo.reg, e, if id(e) == GRAMA { 0 } else { 2 }) } else { let b = biomas::bioma(self.bioma_em(p)); 0xFF00_0000 | if c == 1 { b.1 } else { b.2 } }; (t, crate::modelo::escurece(c, 0.6))
    }
    fn bioma_em(&self, p: BlockPos) -> u8 { self.mundo.chunk(p.x >> 4, p.z >> 4).map_or(1, |c| c.bioma[((p.z & 15) * 16 + (p.x & 15)) as usize]) }
    /// Pedaços do bloco quebrado, `n` por eixo.
    pub fn pedacos(&mut self, p: BlockPos, e: Estado, n: u32) { if liquido(e) || e == 0 { return; } let (t, c) = self.pele_de(p, e); for x in 0..n { for y in 0..n { for z in 0..n { let k = [x, y, z].map(|v| (f64::from(v) + 0.5) / f64::from(n)); self.lasca([f64::from(p.x) + k[0], f64::from(p.y) + k[1], f64::from(p.z) + k[2]], k.map(|k| k - 0.5), t, c); } } } }
    /// Lascas da face que está sendo quebrada.
    pub fn arranha(&mut self, p: BlockPos, f: usize) {
        let e = self.mundo.bloco(p); let (mut a, mut b) = ([16.0f64; 3], [0.0f64; 3]); let m = &self.mundo; m.reg.medidas(e, false, &|d| m.bloco(p.mais(d)), &mut |i, j| for n in 0..3 { a[n] = a[n].min(f64::from(i[n])); b[n] = b[n].max(f64::from(j[n])); }); if a[0] > b[0] { return; }
        let mut q: [f64; 3] = core::array::from_fn(|n| a[n] / 16.0 + 0.1 + self.quebrado() * ((b[n] - a[n]) / 16.0 - 0.2).max(0.0)); let n = [1, 1, 2, 2, 0, 0][f]; q[n] = if f % 2 == 0 { a[n] / 16.0 - 0.1 } else { b[n] / 16.0 + 0.1 };
        let (t, c) = self.pele_de(p, e); let o = [f64::from(p.x), f64::from(p.y), f64::from(p.z)]; self.lasca(core::array::from_fn(|n| o[n] + q[n]), [0.0; 3], t, c); if let Some(l) = self.partes.last_mut() { l.vel = [l.vel[0] * 0.2, (l.vel[1] - 0.1) * 0.2 + 0.1, l.vel[2] * 0.2]; l.tam *= 0.6; }
    }
    /// Migalhas do que se come, na frente da boca, ou do que se quebra na mão.
    pub fn migalhas(&mut self, i: Pilha, q: [f64; 3], d: [f64; 3], n: u32) { let t = self.posse.itens.textura(i); for _ in 0..n { let v = core::array::from_fn(|k| d[k] * 0.1 + (self.quebrado() - 0.5) * 0.1 + if k == 1 { 0.05 } else { 0.0 }); let uv = [4 + self.acaso(5) as u8, 4 + self.acaso(5) as u8]; let vida = self.vida_de(4.0, 0.9, 0.1); if let Some(p) = self.solta(q, v, Arte::Pedaco(t, uv)) { p.tam *= 0.5; (p.vida, p.peso, p.bate) = (vida, 1.0, true); } } }
    fn respingo(&mut self, q: [f64; 3], v: [f64; 3]) { let s = tex::S_SPLASH_0 + self.acaso(4) as u16; let y = self.quebrado() * 0.2 + 0.1; let vida = self.vida_de(8.0, 0.8, 0.2); let c = biomas::bioma(self.bioma_em(bloco_em(q))).3; if let Some(t) = self.solta(q, [v[0] * 0.3, y, v[2] * 0.3], Arte::Serie(s, 1, false)) { (t.vida, t.peso, t.bate, t.cor) = (vida, 1.0, true, 0xFF00_0000 | c); } }
    fn bolha(&mut self, q: [f64; 3], v: [f64; 3]) { let k = self.quebrado() as f32 * 0.6 + 0.2; let vida = self.vida_de(8.0, 0.8, 0.2); if let Some(t) = self.solta(q, v.map(|v| v * 0.2), Arte::Serie(tex::S_BUBBLE, 1, false)) { t.tam *= k; (t.vida, t.peso, t.atrito) = (vida, -0.05, 0.85); } }
    /// Mergulho: bolhas e respingos na altura da água.
    pub fn mergulho(&mut self, p: [f64; 3], larg: f64, v: [f64; 3]) { let y = f64::from(floor_i32(p[1]) + 1); for i in 0..2 * (1 + (larg * 20.0) as u32) { let q = [p[0] + (self.quebrado() * 2.0 - 1.0) * larg, y, p[2] + (self.quebrado() * 2.0 - 1.0) * larg]; if i % 2 == 0 { let d = self.quebrado() * 0.2; self.bolha(q, [v[0], v[1] - d, v[2]]); } else { self.respingo(q, v); } } }
    /// Um passo de todas as partículas.
    pub fn partes_tick(&mut self) {
        let m = &self.mundo; let mut nasce: [([f64; 3], Depois, u8); 32] = [([0.0; 3], Depois::Nada, 0); 32]; let mut n = 0;
        self.partes.retain_mut(|p| {
            p.antes = p.pos; p.idade += 1; if p.idade <= 0 { return true; } let mut chao = false; p.vel[1] -= 0.04 * p.peso;
            if p.bate { for i in 0..3 { let mut t = p.pos; t[i] += p.vel[i]; let b = bloco_em(t); if m.reg.tapa(m.bloco(b)) { if i == 1 { chao = p.vel[1] < 0.0; } p.vel[i] = 0.0; } else { p.pos = t; } } } else { for i in 0..3 { p.pos[i] += p.vel[i]; } }
            p.vel = p.vel.map(|v| v * p.atrito); if chao { p.vel[0] *= 0.7; p.vel[2] *= 0.7; }
            // gota: pendurada até acabar o tempo, depois cai, e no chão respinga
            let acabou = p.idade >= p.vida || chao && matches!(p.depois, Depois::Pinga(_)) || matches!(p.depois, Depois::Pinga(_)) && liquido(m.bloco(bloco_em(p.pos)));
            if acabou && p.depois != Depois::Nada && n < 32 { nasce[n] = (p.pos, p.depois, 1); n += 1; }
            if !acabou && p.muda == Muda::Lava && p.idade % 4 == 0 && n < 32 { nasce[n] = (p.pos, Depois::Nada, 2); n += 1; } !acabou
        });
        for (q, d, _) in nasce.into_iter().take(n) { match d {
            Depois::Nada => self.fumaca(q, 0.0, 0.0, 1, 1.0),
            Depois::Cai(lava) => { let c = if lava { 0xFFFF_4915 } else { 0xFF33_4DFF }; if let Some(t) = self.solta(q, [0.0; 3], Arte::Serie(tex::S_DRIP_FALL, 1, false)) { (t.vida, t.peso, t.bate, t.cor, t.brilha, t.depois) = (100, if lava { 1.5 } else { 1.5 }, true, c, lava, Depois::Pinga(lava)); } }
            Depois::Pinga(false) => self.respingo([q[0], q[1] + 0.05, q[2]], [0.0; 3]),
            Depois::Pinga(true) => { let vida = self.vida_de(16.0, 0.8, 0.2); if let Some(t) = self.solta([q[0], q[1] + 0.03, q[2]], [0.0; 3], Arte::Serie(tex::S_DRIP_LAND, 1, false)) { (t.vida, t.cor, t.brilha, t.bate) = (vida, 0xFFFF_4915, true, true); } }
        } }
    }
    /// O que os blocos em volta soltam sozinhos: tochas, fornalhas, fogo, lava, folhas, pó de redstone e goteiras.
    pub fn enfeita(&mut self) {
        let o = self.jogador.olho(1.0).map(floor_i32); let j = self.jogador; if j.na_agua != self.molhado { self.molhado = j.na_agua; if j.na_agua && j.vel[1] < -0.1 { self.mergulho(j.pos, 0.6, j.vel); } }
        if j.correndo && j.no_chao { let q = [j.pos[0], j.pos[1] - 0.2, j.pos[2]]; let b = bloco_em(q); let e = self.mundo.bloco(b); if e != 0 && !liquido(e) { let (t, c) = self.pele_de(b, e); let q = self.em_volta([j.pos[0], j.pos[1] + 0.1, j.pos[2]], 0.6, 0.0); let d = crate::mat4::direcao(j.yaw, 0.0); self.lasca(q, [f64::from(d[0]) * -0.6, 0.8, f64::from(d[2]) * -0.6], t, c); } }
        for _ in 0..667 {
            let d: [i32; 3] = core::array::from_fn(|_| self.acaso(16) as i32 - self.acaso(16) as i32); let p = BlockPos { x: o[0] + d[0], y: o[1] + d[1], z: o[2] + d[2] }; let e = self.mundo.bloco(p); if e == 0 { continue; } let m = meta(e); let f = [f64::from(p.x), f64::from(p.y), f64::from(p.z)];
            match id(e) {
                TOCHA | 76 => { let (i, k, y) = match m { 1 => (-0.27, 0.0, 0.22), 2 => (0.27, 0.0, 0.22), 3 => (0.0, -0.27, 0.22), 4 => (0.0, 0.27, 0.22), _ => (0.0, 0.0, 0.0) }; let q = [f[0] + 0.5 + i, f[1] + 0.7 + y, f[2] + 0.5 + k]; if id(e) == 76 { let q = core::array::from_fn(|i| q[i] + (self.quebrado() - 0.5) * 0.2); self.po(q, 0xFFFF_0000); } else { self.fumaca(q, 0.0, 0.0, 1, 1.0); self.chama(q); } }
                55 if m > 0 && self.acaso(5) == 0 => { let q = self.em_volta([f[0] + 0.5, f[1] + 0.0625, f[2] + 0.5], 0.8, 0.0); let c = crate::formas::cor_fio(m); self.po(q, c); }
                93 | 94 | 149 | 150 if matches!(id(e), 94 | 150) => { let q = self.em_volta([f[0] + 0.5, f[1] + 0.4, f[2] + 0.5], 0.4, 0.2); self.po(q, 0xFFFF_0000); }
                74 => { let q = self.em_volta([f[0] + 0.5, f[1] - 0.05, f[2] + 0.5], 1.1, 1.1); self.po(q, 0xFFFF_0000); }
                FOGO => for _ in 0..3 { let q = self.em_volta([f[0] + 0.5, f[1] + 0.5, f[2] + 0.5], 1.0, 0.5); self.fumaca(q, 0.0, 0.0, 1, 2.5); },
                FORNALHA_ACESA | 588 | 590 => { let d = DIR[(m & 7).clamp(2, 5) as usize]; let k = self.quebrado() * 0.6 - 0.3; let y = self.quebrado() * 6.0 / 16.0; let q = [f[0] + 0.5 + f64::from(d[0]) * 0.52 + if d[0] == 0 { k } else { 0.0 }, f[1] + y, f[2] + 0.5 + f64::from(d[2]) * 0.52 + if d[2] == 0 { k } else { 0.0 }]; self.fumaca(q, 0.0, 0.0, 1, 1.0); if id(e) == FORNALHA_ACESA { self.chama(q); } }
                90 => { let q = self.em_volta([f[0] + 0.5, f[1], f[2] + 0.5], 1.0, 1.0); let k = self.quebrado() * 0.6 + 0.4; let v = core::array::from_fn(|_| (self.quebrado() - 0.5) * 0.04); let vida = 40 + self.acaso(10) as i16; if let Some(t) = self.solta(q, v, Arte::Serie(tex::S_GENERIC_0, 8, false)) { t.tam *= 0.6; (t.vida, t.atrito, t.brilha, t.cor) = (vida, 1.0, true, crate::modelo::escurece(0xFFE6_4DFF, k as f32)); } }
                CEREJA_FOLHAS | FOLHAS | FOLHAS2 => { let cereja = id(e) == CEREJA_FOLHAS; if self.acaso(if cereja { 10 } else { 100 }) != 0 || self.mundo.reg.solido(self.mundo.bloco(p.mais([0, -1, 0]))) { continue; } let q = self.em_volta([f[0] + 0.5, f[1] - 0.05, f[2] + 0.5], 1.0, 0.0); let grande = self.acaso(2) == 0; let s = self.acaso(12) as u16; let v = [-(self.quebrado() * 0.03), 0.0, (self.quebrado() - 0.5) * 0.03]; let c = if cereja { !0 } else { crate::modelo::escurece(self.pele_de(p, e).1, 1.0 / 0.6) };
                    if let Some(t) = self.solta(q, v, Arte::Serie(if cereja { tex::S_CHERRY_0 } else { tex::S_LEAF_0 } + s, 1, false)) { (t.tam, t.cor, t.vida, t.peso, t.atrito, t.bate) = (if grande { 0.075 } else { 0.05 } * if cereja { 8.0 / 3.0 } else { 2.0 * 8.0 / 5.0 }, c, 300, 0.018_75, 1.0, true); } }
                BOLHAS | REDEMOINHO => { let q = self.em_volta([f[0] + 0.5, f[1], f[2] + 0.5], 0.8, 1.0); let sobe = id(e) == BOLHAS; if let Some(t) = self.solta(q, [0.0, if sobe { 0.12 } else { -0.08 }, 0.0], Arte::Serie(tex::S_GENERIC_0, 1, false)) { (t.vida, t.cor, t.atrito) = (18, 0xFF9F_C6E6, 1.0); t.tam *= 0.5; } }
                AGUA | AGUA_CORRE | LAVA | LAVA_CORRE => {
                    let lava = !agua(e); if lava && self.mundo.bloco(p.mais([0, 1, 0])) == 0 && self.acaso(100) == 0 { let y = f64::from(crate::malha::altura_liquido(e)); let q = self.em_volta([f[0] + 0.5, f[1] + y, f[2] + 0.5], 1.0, 0.0); self.salpico_lava(q); }
                    if !lava && m == 0 && self.acaso(10) == 0 { let q = self.em_volta([f[0] + 0.5, f[1], f[2] + 0.5], 1.0, 1.0); let vida = self.vida_de(16.0, 0.8, 0.2); let k = self.quebrado() as f32 * 0.6 + 0.2; if let Some(t) = self.solta(q, [0.0; 3], Arte::Serie(tex::S_GENERIC_0, 1, false)) { t.tam *= k; (t.vida, t.cor) = (vida, 0xFF66_66B2); } }
                    if self.acaso(10) == 0 { let b = p.mais([0, -1, 0]); let c = self.mundo.bloco(b); if self.mundo.reg.tapa(c) && self.mundo.bloco(p.mais([0, -2, 0])) == 0 { let q = self.em_volta([f[0] + 0.5, f[1] - 1.05, f[2] + 0.5], 1.0, 0.0); if let Some(t) = self.solta(q, [0.0; 3], Arte::Serie(tex::S_DRIP_HANG, 1, false)) { (t.vida, t.peso, t.atrito, t.cor, t.brilha, t.depois) = (40, 0.001, 0.02, if lava { 0xFFFF_8A20 } else { 0xFF33_4DFF }, lava, Depois::Cai(lava)); } } }
                }
                _ => {}
            }
        }
    }
    /// Quanto a vista já se acostumou à água: 0 ao entrar, 0,6 em cinco segundos, 1 em trinta.
    pub fn vista_na_agua(&self) -> f32 { let t = f32::from(self.vista); if t >= 600.0 { 1.0 } else { (t / 100.0).min(1.0) * 0.6 + ((t - 100.0) / 500.0).clamp(0.0, 1.0) * 0.4 } }
}
#[cfg(test)]
mod testes {
    use super::*;
    fn cena() -> Jogo { let mut j = Jogo::novo(1); for z in -1..=1 { for x in -1..=1 { let mut c = crate::mundo::Chunk::novo(x, z); for b in 0..256 { c.poe(b % 16, 3, b / 16, e(PEDRA, 0)); } j.mundo.recebe(alloc::boxed::Box::new(c)); } } j.jogador.pos = [0.5, 4.0, 0.5]; j }
    #[test]
    fn desenho_cabe_na_folha() {
        for (a, vida) in [(CINZA, 20), (Arte::Serie(tex::S_LEAF_0 + 11, 1, false), 300), (Arte::Pedaco(3, [12, 12]), 9), (Arte::Explosao, 9)] { for i in 0..=vida { let (t, o, l) = a.lugar(i, vida); assert!(t < tex::TOTAL && o.iter().all(|v| v + l <= if l > 1.0 { 2.0 } else { 1.0 })); } }
        // a fumaça começa cheia e acaba num ponto; a explosão passa pelos dezesseis quadros na ordem
        assert_eq!((CINZA.lugar(0, 14).0, CINZA.lugar(14, 14).0), (tex::PARTES + 1, tex::PARTES)); for i in 0..16u16 { let n = tex::NOMES[Arte::Explosao.lugar(i as i16, 15).0 as usize]; assert_eq!(n, alloc::format!("explosao_{i:02}_0")); }
    }
    #[test]
    fn nuvem_sobe_some_e_goteira_pinga() {
        let mut j = cena(); j.nuvem([0.5, 4.0, 0.5], 0.9, 1.4, 20); assert_eq!(j.partes.len(), 20); let y = j.partes.iter().map(|p| p.pos[1]).sum::<f64>(); for _ in 0..8 { j.partes_tick(); } assert!(j.partes.iter().map(|p| p.pos[1]).sum::<f64>() / j.partes.len() as f64 > y / 20.0 - 0.2); for _ in 0..90 { j.partes_tick(); } assert!(j.partes.is_empty());
        j.mundo.poe(BlockPos { x: 0, y: 8, z: 0 }, e(PEDRA, 0)); j.solta([0.5, 7.95, 0.5], [0.0; 3], Arte::Serie(tex::S_DRIP_HANG, 1, false)).map(|t| { t.vida = 40; t.atrito = 0.02; t.depois = Depois::Cai(false); }); for _ in 0..39 { j.partes_tick(); } assert!(j.partes[0].pos[1] > 7.9); let mut baixo = 9.0f64; for _ in 0..40 { j.partes_tick(); for p in &j.partes { baixo = baixo.min(p.pos[1]); } } assert!((4.0..4.4).contains(&baixo), "{baixo}");
    }
    #[test]
    fn tocha_solta_chama_e_fumaca() { let mut j = cena(); j.mundo.poe(BlockPos { x: 1, y: 4, z: 1 }, e(TOCHA, 5)); for _ in 0..400 { j.enfeita(); j.partes_tick(); } let mut chama = false; for _ in 0..200 { j.enfeita(); chama |= j.partes.iter().any(|p| matches!(p.arte, Arte::Serie(tex::S_FLAME, ..))); j.partes_tick(); } assert!(chama); }
}
