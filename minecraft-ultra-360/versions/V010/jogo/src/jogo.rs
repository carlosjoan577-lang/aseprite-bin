//! A partida: carrega o mundo em volta do jogador, quebra e coloca blocos, hora do dia.
use crate::{bichos::{Bicho, Flecha, Parte, Pavio}, blocos::*, gerador::{self, Coluna, Gerador}, horizon::sorte::{RandomSource, XoroshiroRandom}, inventario::{Cont, Janela, Posse}, itens::{self, NADA, Pilha, Uso, p as pilha}, jogador::{Jogador, move_caixa}, mat4::direcao, menu, mundo::{BlockPos, Mundo, floor_i32}, tex, vida::Vida};
use alloc::{boxed::Box, collections::BTreeSet, format, string::String, vec::Vec};
#[derive(Clone, Copy, Debug, Default)]
pub struct Comandos { pub mover: [f32; 2], pub pular: bool, pub atacar: bool, pub usar: bool, /// Soltar um item da mão
    pub largar: bool }
/// Item solto no chão.
#[derive(Clone, Copy, Debug)]
pub struct Solto { pub pos: [f64; 3], pub antes: [f64; 3], pub vel: [f64; 3], pub i: Pilha, pub idade: u32, espera: u8 }
pub struct Jogo {
    pub mundo: Mundo, pub ger: Gerador, pub jogador: Jogador, pub tempo: u32, pub raio: i32, pub criativo: bool,
    pub alvo: Option<(BlockPos, usize, [f64; 3])>, /// Bloco sendo quebrado e quanto já foi, de 0 a 1
    pub quebra: Option<(BlockPos, f32)>, pub espera: u8, usa_espera: u8, pub sumiram: Vec<(i32, i32)>, /// Blocos quebrados neste quadro, para vibrar e soltar itens
    pub quebrados: Vec<(BlockPos, Estado)>, ordem: Vec<(i32, i32)>, pronto: bool,
    pub posse: Posse, pub vida: Vida, pub soltos: Vec<Solto>, pub sorte: XoroshiroRandom, pub nascer: [f64; 3], 
    pub bichos: Vec<Bicho>, pub flechas: Vec<Flecha>, pub pavios: Vec<Pavio>, pub partes: Vec<Parte>, /// Chunks que já receberam animais
    pub povoados: BTreeSet<(i32, i32)>, /// 0 pacífico, 1 fácil, 2 normal, 3 difícil
    pub dificuldade: u8, /// Criaturas aparecem sozinhas
    pub nascem: bool, /// Ticks desde o último golpe
    pub carga: u32, /// Distância e força da última explosão, para o controle vibrar
    pub estrondo: Option<(f64, f32)>, /// Conquistas, um bit por uma
    pub feitos: u32, /// Noites que já passaram
    pub dias: u32, /// Ticks comendo o item da mão ou puxando o arco
    pub comendo: u32, /// Balanço do braço: ticks desde o começo do golpe, 6 parado
    pub golpe: u8, /// Ticks desde que o mundo foi aberto, para as nuvens
    pub tempo_total: u32, atacava: bool, bateu: bool, /// Chunk pela metade: o chão num passo, cavernas e árvores no outro
    /// Folhas que perderam um tronco ou uma folha por perto e ainda vão conferir se caem
    pub murchas: Vec<BlockPos>,
    obra: Option<Box<crate::mundo::Chunk>>,
}
/// Mochila do modo criativo.
pub const CRIATIVO: [(u16, u16); 9] = [(GRAMA, 0), (PEDREGULHO, 0), (TABUAS, 0), (TRONCO, 0), (VIDRO, 0), (TOCHA, 0), (LAJE, 0), (ESCADA_MADEIRA, 0), (278, 0)];
impl Jogo {
    pub fn novo(semente: i64) -> Self {
        let ger = Gerador::novo(semente); let p = ger.comeco(); let c = ger.coluna(p[0], p[1]); let nascer = [f64::from(p[0]) + 0.5, f64::from(c.alt) + 1.0, f64::from(p[1]) + 0.5];
        Self { mundo: Mundo::novo(semente), ger, jogador: Jogador { yaw: 180.0, ..Jogador::em(nascer) }, tempo: 1000, raio: 6, criativo: false, alvo: None, quebra: None, espera: 0, usa_espera: 0, sumiram: Vec::new(), quebrados: Vec::new(), ordem: Vec::new(), pronto: false, posse: Posse::nova(), vida: Vida::default(), soltos: Vec::new(), sorte: XoroshiroRandom::new(semente ^ 0x5EED), nascer, bichos: Vec::new(), flechas: Vec::new(), pavios: Vec::new(), partes: Vec::new(), povoados: BTreeSet::new(), dificuldade: 2, nascem: true, carga: 100, estrondo: None, feitos: 0, dias: 0, comendo: 0, golpe: 6, tempo_total: 0, atacava: false, bateu: false, obra: None, murchas: Vec::new() }
    }
    pub fn raio(&mut self, r: i32) { self.raio = r.clamp(3, 12); self.ordem.clear(); }
    pub fn chunk_atual(&self) -> (i32, i32) { (floor_i32(self.jogador.pos[0]) >> 4, floor_i32(self.jogador.pos[2]) >> 4) }
    pub fn aqui(&self) -> Coluna { self.ger.coluna(floor_i32(self.jogador.pos[0]), floor_i32(self.jogador.pos[2])) }
    /// Um passo do carregamento: gera ou ilumina o chunk mais perto que falta. Falso se não há nada a fazer.
    pub fn carrega(&mut self) -> bool {
        let r = self.raio + 2; let (cx, cz) = self.chunk_atual();
        if self.ordem.is_empty() { for z in -r..=r { for x in -r..=r { if x * x + z * z <= r * r + 1 { self.ordem.push((x, z)); } } } self.ordem.sort_by_key(|(x, z)| x * x + z * z); }
        for i in 0..self.ordem.len() {
            let (dx, dz) = self.ordem[i]; let (x, z) = (cx + dx, cz + dz);
            match self.mundo.chunk(x, z) {
                None => { if let Some(v) = self.despeja(x, z) { self.sumiram.push(v); } if let Some(mut c) = self.obra.take_if(|c| c.x == x && c.z == z) { self.ger.termina(&mut c); self.mundo.recebe(c); } else if self.ger.prepara(x, z) { self.obra = Some(self.ger.chao(x, z)); } return true; }
                Some(c) => if !c.iluminado && self.mundo.vizinhos(x, z, |_| true) { self.mundo.ilumina(x, z); return true; }
            }
        }
        let longe: Vec<(i32, i32)> = self.mundo.todos().filter(|c| (c.x - cx).abs().max((c.z - cz).abs()) > r + 2).map(|c| (c.x, c.z)).collect();
        for (x, z) in longe { self.mundo.solta(x, z); self.sumiram.push((x, z)); }
        false
    }
    /// A vaga do chunk pode estar com outro, de 32 chunks atrás.
    fn despeja(&mut self, x: i32, z: i32) -> Option<(i32, i32)> { let v = self.mundo.todos().find(|c| (c.x - x) % 32 == 0 && (c.z - z) % 32 == 0).map(|c| (c.x, c.z))?; self.mundo.solta(v.0, v.1); Some(v) }
    /// O chão debaixo do jogador já existe.
    pub fn pronto(&mut self) -> bool {
        if self.pronto { return true; }
        let (x, z) = self.chunk_atual(); if !self.mundo.vizinhos(x, z, |c| c.iluminado) { return false; }
        // sobe se nasceu dentro de algo (árvore, por exemplo)
        for _ in 0..64 { let c = self.jogador.caixa(); let mut v = Vec::new(); self.mundo.solidos([c[0], c[1] + 0.001, c[2]], [c[3], c[4], c[5]], &mut v); if v.is_empty() { break; } self.jogador.pos[1] = libm::floor(self.jogador.pos[1]) + 1.0; self.jogador.antes = self.jogador.pos; }
        self.pronto = true; true
    }
    fn confere_feitos(&mut self) { if self.criativo { return; } let tem = |v: &[u16]| self.posse.inv.iter().any(|i| !i.vazia() && v.contains(&i.id)); let mut f = self.feitos; for (i, q) in menu::FEITOS.iter().enumerate() { if tem(q.3) { f |= 1 << i; } } if self.posse.armadura.iter().any(|i| !i.vazia()) { f |= menu::FEITO_VESTIU; } self.feitos = f; }
    fn ferramenta(&self, mao: usize) -> (Ferramenta, u8, f32) { match self.posse.itens.uso(self.posse.inv[mao]) { Uso::Ferr(f, n, v, _) => (f, n, v), _ => (Ferramenta::Nenhuma, 0, 1.0) } }
    /// Quanto o bloco quebra por tick com o que está na mão, como na 1.12.2.
    fn ganho(&self, e: Estado, mao: usize) -> f32 {
        let b = self.mundo.reg.de(e); if b.dureza < 0.0 { return 0.0; } if b.dureza == 0.0 || self.criativo { return 1.0; } let (f, n, vel) = self.ferramenta(mao);
        let serve = f == b.ferramenta && f != Ferramenta::Nenhuma; let vel = if f == Ferramenta::Espada && id(e) == TEIA || f == Ferramenta::Tesoura && matches!(id(e), FOLHAS | FOLHAS2 | TEIA) { 15.0 } else if serve { vel } else { 1.0 };
        let mut v = vel / b.dureza / if itens::colhe(b, (f, n)) { 30.0 } else { 100.0 }; if !self.jogador.no_chao { v /= 5.0; } if self.jogador.na_agua { v /= 5.0; } v
    }
    pub fn acaso(&mut self, n: u32) -> u32 { (self.sorte.next_int() as u32) % n.max(1) }
    pub fn quebrado(&mut self) -> f64 { f64::from(self.acaso(1000)) / 1000.0 }
    /// Gasta a ferramenta da mão.
    pub fn gasta(&mut self, mao: usize, n: u16) { let i = self.posse.inv[mao]; let d = self.posse.itens.dura(i); if d > 0 && !self.criativo { self.posse.inv[mao] = if i.dano + n >= d { NADA } else { Pilha { dano: i.dano + n, ..i } }; } }
    pub fn consome(&mut self, mao: usize) { if !self.criativo { self.posse.inv[mao].tira(1); } }
    pub fn solta_item(&mut self, pos: [f64; 3], vel: [f64; 3], i: Pilha, espera: u8) { if i.vazia() { return; } if self.soltos.len() >= 256 { self.soltos.remove(0); } self.soltos.push(Solto { pos, antes: pos, vel, i, idade: 0, espera }); }
    /// Item que sai de um bloco quebrado.
    pub fn espirra(&mut self, p: BlockPos, i: Pilha) { let mut a = || self.quebrado() * 0.5 + 0.25; let d = [a(), a(), a()]; let mut v = || (self.quebrado() - 0.5) * 0.2; let w = [v(), 0.2, v()]; self.solta_item([f64::from(p.x) + d[0], f64::from(p.y) + d[1] - 0.125, f64::from(p.z) + d[2]], w, i, 10); }
    /// O jogador joga um item para a frente.
    pub fn joga(&mut self, i: Pilha) { let o = self.jogador.olho(1.0); let d = direcao(self.jogador.yaw, self.jogador.pitch).map(|v| f64::from(v) * 0.3); self.solta_item([o[0], o[1] - 0.3, o[2]], [d[0], d[1] + 0.1, d[2]], i, 40); self.golpe = 0; }
    pub fn machuca(&mut self, dano: f32, corpo: bool) { let a = self.posse.pontos(); if !self.criativo && self.vida.fere(dano, a, corpo) && corpo { for i in 0..4 { let q = self.posse.armadura[i]; let d = self.posse.itens.dura(q); if d > 0 { let n = ((dano / 4.0) as u16).max(1); self.posse.armadura[i] = if q.dano + n >= d { NADA } else { Pilha { dano: q.dano + n, ..q } }; } } } }
    /// Cada folha na lista tem a mesma chance por tick de um bloco qualquer: três em 4096.
    fn murcham(&mut self) {
        let n = self.murchas.len() as u32 * 3; let vezes = n / 4096 + u32::from(self.acaso(4096) < n % 4096);
        for _ in 0..vezes { if self.murchas.is_empty() { return; } let k = self.acaso(self.murchas.len() as u32) as usize; let p = self.murchas[k]; if !self.mundo.carregado(p) { continue; } self.murchas.swap_remove(k); let b = self.mundo.bloco(p); if gerador::eh_folha(b) && b & 4 == 0 && !self.tem_tronco(p) { self.arranca(p, (Ferramenta::Nenhuma, 0)); self.quebrados.pop(); } }
    }
    pub fn tick(&mut self, c: &Comandos, mao: usize) {
        if !self.pronto() { return; }
        let parado = Comandos::default(); let c = if self.vida.morto || self.posse.janela.is_some() { &parado } else { c };
        self.tempo = (self.tempo + 1) % 24000; self.tempo_total += 1; if self.tempo == 0 { self.dias += 1; } if self.tempo_total % 20 == 0 { self.confere_feitos(); } if self.vida.fome <= 6 && !self.criativo { self.jogador.correndo = false; }
        let (chao, andou) = (self.jogador.no_chao, self.jogador.andou); self.jogador.pulando = c.pular; if !self.vida.morto { self.jogador.tick(if self.comendo > 0 { c.mover.map(|v| v * 0.2) } else { c.mover }, &self.mundo); }
        self.jogador.vira(self.golpe < 6); self.corpo(chao, andou);
        let o = self.jogador.olho(1.0); let d = direcao(self.jogador.yaw, self.jogador.pitch).map(f64::from); self.alvo = self.mundo.mira(o, d, if self.criativo { 5.0 } else { 4.5 });
        self.espera = self.espera.saturating_sub(1); self.usa_espera = self.usa_espera.saturating_sub(1); self.golpe = (self.golpe + 1).min(6);
        self.carga = self.carga.saturating_add(1); if c.atacar && !self.atacava && self.golpeia(mao) { self.golpe = 0; self.bateu = true; } if !c.atacar { self.bateu = false; }
        if c.atacar && self.golpe >= 6 && (self.alvo.is_some() && self.espera == 0 || !self.atacava) { self.golpe = 0; } self.atacava = c.atacar;
        match (c.atacar, self.alvo) {
            (true, Some((p, _, _))) if self.espera == 0 && !self.bateu => {
                let e = self.mundo.bloco(p); let g = self.ganho(e, mao); let v = self.quebra.filter(|q| q.0 == p).map_or(0.0, |q| q.1) + g;
                if v >= 1.0 && g > 0.0 { self.quebra = None; self.espera = if g >= 1.0 && !self.criativo { 0 } else { 5 }; self.minera(p, mao); } else { self.quebra = Some((p, v)); }
            }
            (true, Some(_)) => {} _ => self.quebra = None,
        }
        if c.largar { let i = self.posse.inv[mao].tira(1); if !i.vazia() { self.joga(i); } }
        if !c.usar { if self.comendo > 0 && self.posse.inv[mao].id == 261 { let t = self.comendo; self.atira(mao, t); } self.usa_espera = 0; self.comendo = 0; } else if self.posse.inv[mao].id == 261 { self.comendo += 1; } else if self.come(mao) {} else if self.usa_espera == 0 { self.usa_espera = 4; if self.usa(mao) { self.golpe = 0; } }
        self.vizinhanca(); self.itens_no_chao(); self.natureza(); self.murcham(); self.bichos_tick(mao);
        for ((x, y, z), acesa) in self.posse.fornalhas() { let q = BlockPos { x, y, z }; let b = self.mundo.bloco(q); if matches!(id(b), FORNALHA | FORNALHA_ACESA) { self.mundo.poe(q, e(if acesa { FORNALHA_ACESA } else { FORNALHA }, meta(b))); } }
        let xp = core::mem::take(&mut self.posse.xp); if xp > 0.0 { self.vida.ganha(xp); }
    }
    /// Queda, fogo, lava, cacto, água na cabeça e cansaço.
    fn corpo(&mut self, chao: bool, andou: f64) {
        let vivo = !self.vida.morto; let j = self.jogador; let d = (j.andou - andou) as f32; if self.criativo { self.vida.ar = 300; return; }
        if j.correndo { self.vida.cansaco += 0.1 * d; } else if j.na_agua { self.vida.cansaco += 0.01 * d; } if chao && !j.no_chao && j.vel[1] > 0.0 { self.vida.cansaco += if j.correndo { 0.2 } else { 0.05 }; }
        if j.bateu > 3.0 { self.machuca(libm::ceil(j.bateu - 3.0) as f32, false); }
        let c = j.caixa(); let (mut lava, mut fogo, mut cacto) = (false, false, false); let a = [c[0] - 0.01, c[1], c[2] - 0.01].map(floor_i32); let b = [c[3] + 0.01, c[4], c[5] + 0.01].map(floor_i32);
        for y in a[1]..=b[1] { for z in a[2]..=b[2] { for x in a[0]..=b[0] { match id(self.mundo.bloco(BlockPos { x, y, z })) { LAVA | LAVA_CORRE => lava = true, FOGO => fogo = true, CACTO => cacto = true, _ => {} } } } }
        if lava { self.machuca(4.0, false); self.vida.fogo = 300; } else if fogo { self.machuca(1.0, false); self.vida.fogo = self.vida.fogo.max(160); } if cacto { self.machuca(1.0, true); } if j.na_agua { self.vida.fogo = 0; } if j.pos[1] < -30.0 { self.machuca(4.0, false); }
        let o = j.olho(1.0).map(floor_i32); let molhada = matches!(id(self.mundo.bloco(BlockPos { x: o[0], y: o[1], z: o[2] })), AGUA | AGUA_CORRE);
        self.vida.tick(molhada); if vivo && self.vida.morto { self.morre(); }
    }
    fn morre(&mut self) { let mut v = self.posse.fecha(); v.extend(core::mem::replace(&mut self.posse.inv, [NADA; 36])); v.extend(core::mem::replace(&mut self.posse.armadura, [NADA; 4])); let q = self.jogador.pos.map(floor_i32); for i in v { self.espirra(BlockPos { x: q[0], y: q[1] + 1, z: q[2] }, i); } self.jogador.correndo = false; }
    pub fn renasce(&mut self) { self.vida = Vida::default(); self.jogador = Jogador { yaw: self.jogador.yaw, ..Jogador::em(self.nascer) }; self.pronto = false; }
    /// O jogador quebra o bloco: solta o item, gasta a ferramenta e dá experiência.
    fn minera(&mut self, p: BlockPos, mao: usize) {
        let e = self.mundo.bloco(p); let (f, n, _) = self.ferramenta(mao); let colheu = itens::colhe(self.mundo.reg.de(e), (f, n));
        if !self.criativo { self.vida.cansaco += 0.005; if self.mundo.reg.de(e).dureza > 0.0 { self.gasta(mao, if f == Ferramenta::Espada { 2 } else { 1 }); } }
        if colheu && !self.criativo { let x = match id(e) { MIN_CARVAO => self.acaso(3), MIN_DIAMANTE | MIN_ESMERALDA => 3 + self.acaso(5), MIN_LAPIS => 2 + self.acaso(4), MIN_REDSTONE => 1 + self.acaso(5), _ => 0 }; self.vida.ganha(x as f32); }
        if self.criativo { self.tira(p); } else { self.arranca(p, (f, n)); }
        if id(e) == GELO && !self.criativo && self.mundo.bloco(p.mais([0, -1, 0])) != 0 { self.mundo.poe(p, 9 << 4); }
    }
    /// Tira o bloco e espalha o que ele solta.
    pub fn arranca(&mut self, p: BlockPos, f: (Ferramenta, u8)) { let e = self.mundo.bloco(p); let mut s = core::mem::replace(&mut self.sorte, XoroshiroRandom::new(0)); let v = itens::queda(self.mundo.reg.de(e), e, f, &mut |n| s.next_int() as u32 % n.max(1)); self.sorte = s; self.tira(p); for i in v { self.espirra(p, i); } }
    pub fn tira(&mut self, p: BlockPos) {
        let e = self.mundo.bloco(p); self.quebrados.push((p, e)); self.pedacos(p, e, 3);
        if id(e) == PORTA { let q = p.mais([0, if e & 8 != 0 { -1 } else { 1 }, 0]); if id(self.mundo.bloco(q)) == PORTA { self.mundo.poe(q, 0); } }
        if id(e) == CAMA { let d = DIR[[3, 4, 2, 5][(e & 3) as usize]]; let k = if e & 8 != 0 { -1 } else { 1 }; let q = p.mais([d[0] * k, 0, d[2] * k]); if id(self.mundo.bloco(q)) == CAMA { self.mundo.poe(q, 0); } }
        if let Some(c) = self.posse.cont.remove(&(p.x, p.y, p.z)) { for i in c.v { self.espirra(p, i); } }
        if id(e) == ALTA { let q = p.mais([0, if e & 8 != 0 { -1 } else { 1 }, 0]); if id(self.mundo.bloco(q)) == ALTA { self.mundo.poe(q, 0); } }
        self.mundo.poe(p, 0); if gerador::eh_tronco(e) || gerador::eh_folha(e) { self.murcha(p, if gerador::eh_tronco(e) { 6 } else { 1 }); }
    }
    /// Folhas ligadas a este lugar passam a conferir se ainda têm tronco.
    fn murcha(&mut self, p: BlockPos, passos: u8) { let mut v = Vec::new(); self.folhas(p, passos, &mut |q, b| { if gerador::eh_folha(b) && b & 4 == 0 { v.push(q); } false }); for q in v { if self.murchas.len() < 4096 && !self.murchas.contains(&q) { self.murchas.push(q); } } }
    /// Caminha de folha em folha a partir de `p`; para quando `f` responde verdadeiro.
    fn folhas(&self, p: BlockPos, passos: u8, f: &mut impl FnMut(BlockPos, Estado) -> bool) -> bool { let mut vistos = BTreeSet::from([p]); let mut agora = alloc::vec![p]; for _ in 0..passos { let mut prox = Vec::new(); for q in agora { for d in DIR { let a = q.mais(d); if !vistos.insert(a) { continue; } let b = self.mundo.bloco(a); if f(a, b) { return true; } if gerador::eh_folha(b) { prox.push(a); } } } agora = prox; } false }
    /// Come segurando o gatilho por 32 ticks.
    fn come(&mut self, mao: usize) -> bool {
        let i = self.posse.inv[mao]; let (Uso::Comida(f, s), true) = (self.posse.itens.uso(i), self.vida.fome < 20 && !self.criativo) else { self.comendo = 0; return false };
        if self.comendo == 0 && let Some((p, _, _)) = self.alvo && self.abre_algo(p, true) { return true; }
        self.comendo += 1; if self.comendo >= 32 { self.comendo = 0; self.vida.come(f, s); self.posse.inv[mao] = if i.id == 282 { pilha(281, 0, 1) } else { i.com(i.n - 1) }; if i.id == 367 && self.acaso(10) < 8 { self.vida.cansaco += 12.0; } } true
    }
    /// Porta, bancada, fornalha, baú e cama. Com `so_ve` apenas diz se o bloco responde.
    fn abre_algo(&mut self, p: BlockPos, so_ve: bool) -> bool {
        let e = self.mundo.bloco(p); if self.jogador.agachado || !matches!(id(e), PORTA | BANCADA | FORNALHA | FORNALHA_ACESA | BAU | CAMA) { return false; } if so_ve { return true; } let l = (p.x, p.y, p.z);
        match id(e) {
            PORTA => { let q = if e & 8 != 0 { p.mais([0, -1, 0]) } else { p }; let b = self.mundo.bloco(q); if id(b) == PORTA { self.mundo.poe(q, b ^ 4); } }
            BANCADA => self.posse.abre(Janela::Bancada), BAU => if !self.mundo.reg.tapa(self.mundo.bloco(p.mais([0, 1, 0]))) { self.posse.abre(Janela::Bau(l)); }, FORNALHA | FORNALHA_ACESA => self.posse.abre(Janela::Fornalha(l)),
            _ => { self.nascer = self.jogador.pos; if (12541..23460).contains(&self.tempo) { self.tempo = 0; self.dias += 1; self.feitos |= menu::FEITO_DORMIU; } }
        } true
    }
    /// Usa o que está na mão. Verdadeiro se algo aconteceu.
    fn usa(&mut self, mao: usize) -> bool {
        let i = self.posse.inv[mao]; let o = self.jogador.olho(1.0); let d = direcao(self.jogador.yaw, self.jogador.pitch).map(f64::from); if let Some(n) = self.bicho_mirado(o, d, 3.0) { return self.trata(n, mao); }
        if let Some((p, _, _)) = self.alvo && self.abre_algo(p, false) { return true; }
        if matches!(i.id, 325..=327) { return self.balde(mao); }
        if i.id == NENUFAR { let Some((p, _, _)) = self.mundo.mira_em(o, d, 4.5, true) else { return false }; let q = p.mais([0, 1, 0]); if id(self.mundo.bloco(p)) != AGUA || self.mundo.bloco(q) != 0 { return false; } self.mundo.poe(q, e(NENUFAR, 0)); self.consome(mao); return true; }
        let Some((p, f, h)) = self.alvo else { return false }; let b = self.mundo.bloco(p); let cima = p.mais([0, 1, 0]);
        match self.posse.itens.uso(i) {
            Uso::Enxada(_) if f != 0 && matches!(id(b), GRAMA | TERRA) && self.mundo.bloco(cima) == 0 => { self.mundo.poe(p, e(ARADA, 0)); self.gasta(mao, 1); true }
            _ if i.id == 259 && id(b) == TNT => { self.acende(p, 80); self.gasta(mao, 1); true }
            _ if i.id == 259 => { let q = p.mais(DIR[f]); if self.mundo.bloco(q) != 0 { return false; } self.mundo.poe(q, e(FOGO, 0)); self.gasta(mao, 1); true }
            _ if i.id == 351 && i.dano == 15 => match id(b) { TRIGO if meta(b) < 7 => { let n = 2 + self.acaso(4) as u16; self.mundo.poe(p, e(TRIGO, (meta(b) + n).min(7))); self.consome(mao); true } MUDA | MUDA_CEREJA => { if self.acaso(100) < 45 { self.cresce(p, b); } self.consome(mao); true } GRAMA => { for _ in 0..24 { let d = [self.acaso(7) as i32 - 3, 1, self.acaso(7) as i32 - 3]; let q = p.mais(d); if self.mundo.bloco(q) == 0 && id(self.mundo.bloco(q.mais([0, -1, 0]))) == GRAMA { let k = if self.acaso(8) == 0 { e(DENTE, 0) } else { e(CAPIM, 1) }; self.mundo.poe(q, k); } } self.consome(mao); true } _ => false },
            Uso::Coloca(b) => { if b == e(CAMA, 0) { return self.poe_cama(p, f, mao); } if self.coloca(p, f, h, b) { self.consome(mao); true } else { false } }
            _ => false,
        }
    }
    fn poe_cama(&mut self, alvo: BlockPos, f: usize, mao: usize) -> bool {
        let p = if self.mundo.reg.cede(self.mundo.bloco(alvo)) { alvo } else { alvo.mais(DIR[f]) }; let k = ((floor_i32(f64::from(self.jogador.yaw) / 90.0 + 0.5)) & 3) as u16; let q = p.mais(DIR[[3, 4, 2, 5][k as usize]]); let m = &self.mundo;
        if [p, q].iter().any(|p| !m.reg.cede(m.bloco(*p)) || !m.reg.tapa(m.bloco(p.mais([0, -1, 0])))) { return false; } self.mundo.poe(p, e(CAMA, k)); self.mundo.poe(q, e(CAMA, k | 8)); self.consome(mao); true
    }
    fn balde(&mut self, mao: usize) -> bool {
        let i = self.posse.inv[mao]; let o = self.jogador.olho(1.0); let d = direcao(self.jogador.yaw, self.jogador.pitch).map(f64::from);
        let Some((p, f, _)) = self.mundo.mira_em(o, d, 4.5, i.id == 325) else { return false }; let b = self.mundo.bloco(p);
        if i.id == 325 { let cheio = match id(b) { AGUA | AGUA_CORRE if meta(b) == 0 => 326, LAVA | LAVA_CORRE if meta(b) == 0 => 327, _ => return false }; self.mundo.poe(p, 0); if !self.criativo { self.posse.inv[mao].tira(1); let c = pilha(cheio, 0, 1); if self.posse.inv[mao].vazia() { self.posse.inv[mao] = c; } else { let r = self.posse.guarda(c); if !r.vazia() { self.joga(r); } } } return true; }
        let q = if self.mundo.reg.cede(b) { p } else { p.mais(DIR[f]) }; if !self.mundo.reg.cede(self.mundo.bloco(q)) { return false; } self.mundo.poe(q, e(if i.id == 326 { AGUA } else { LAVA }, 0)); if !self.criativo { self.posse.inv[mao] = pilha(325, 0, 1); } true
    }
    fn itens_no_chao(&mut self) {
        let j = self.jogador.caixa(); let mut v = core::mem::take(&mut self.soltos);
        for k in 0..v.len() {
            let (m, s) = (&self.mundo, &mut v[k]); s.antes = s.pos; s.idade += 1; s.espera = s.espera.saturating_sub(1); let q = s.pos.map(floor_i32); let aqui = BlockPos { x: q[0], y: q[1], z: q[2] }; if !m.carregado(aqui) { continue; }
            match id(m.bloco(aqui)) { AGUA | AGUA_CORRE => s.vel[1] = (s.vel[1] + 0.02).min(0.06), LAVA | LAVA_CORRE | FOGO => { s.i = NADA; continue; } _ => s.vel[1] -= 0.04 }
            let d = s.vel; let (r, chao) = move_caixa(m, &mut s.pos, 0.25, 0.25, d, 0.0, false); for i in 0..3 { if r[i] != d[i] { s.vel[i] = 0.0; } } let a = if chao { 0.6 * 0.98 } else { 0.98 }; s.vel = [s.vel[0] * a, s.vel[1] * 0.98, s.vel[2] * a];
            if s.idade >= 6000 || s.pos[1] < -40.0 { s.i = NADA; }
            if s.idade % 25 == 0 { let (i, pos) = (s.i, s.pos); let max = self.posse.itens.max(i); if let Some(o) = (0..k).find(|o| v[*o].i.igual(i) && v[*o].i.n + i.n <= max && (0..3).all(|e| (v[*o].pos[e] - pos[e]).abs() < 0.6)) { v[o].i.n += i.n; v[k].i = NADA; continue; } }
            let s = &mut v[k]; if s.espera == 0 && !self.vida.morto && !s.i.vazia() && s.pos[0] > j[0] - 1.0 && s.pos[0] < j[3] + 1.0 && s.pos[2] > j[2] - 1.0 && s.pos[2] < j[5] + 1.0 && s.pos[1] > j[1] - 0.6 && s.pos[1] < j[4] + 0.5 { s.i = self.posse.guarda(s.i); }
        }
        v.retain(|s| !s.i.vazia()); v.append(&mut self.soltos); self.soltos = v;
    }
    /// Muda vira árvore; quatro juntas de abeto, selva ou carvalho escuro viram a grande.
    fn cresce(&mut self, p: BlockPos, b: Estado) {
        let especie = if id(b) == MUDA { meta(b) & 7 } else { 8 }; let igual = |m: &Mundo, q: BlockPos| { let a = m.bloco(q); id(a) == id(b) && (id(b) == MUDA_CEREJA || meta(a) & 7 == especie) }; let sorte = self.acaso(10);
        let quina = matches!(especie, 1 | 3 | 5).then(|| [(0, 0), (-1, 0), (0, -1), (-1, -1)].into_iter().map(|(x, z)| p.mais([x, 0, z])).find(|q| [(0, 0), (1, 0), (0, 1), (1, 1)].iter().all(|(x, z)| igual(&self.mundo, q.mais([*x, 0, *z]))))).flatten();
        let (p, tipo) = match (especie, quina) { (1, Some(q)) => (q, gerador::ABETO_GIGANTE), (3, Some(q)) => (q, gerador::SELVA_GIGANTE), (5, Some(q)) => (q, gerador::ESCURO), (5, None) => return, (1, _) => (p, gerador::ABETO), (2, _) => (p, gerador::BETULA), (3, _) => (p, gerador::DA_SELVA), (4, _) => (p, gerador::ACACIA), (8, _) => (p, gerador::CEREJEIRA), _ => (p, if sorte == 0 { gerador::CARVALHO_GRANDE } else { gerador::CARVALHO }) };
        if (1..6).any(|y| { let a = self.mundo.bloco(p.mais([0, y, 0])); a != 0 && !gerador::eh_folha(a) }) { return; } for (x, z) in [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter().take(if quina.is_some() { 4 } else { 1 }) { self.mundo.poe(p.mais([x, 0, z]), 0); }
        let mut s = core::mem::replace(&mut self.sorte, XoroshiroRandom::new(0)); gerador::planta(&mut self.mundo, p.x, p.y, p.z, tipo, &mut s); self.sorte = s;
    }
    /// Três sorteios por seção a cada tick, como na 1.12.2: plantas crescem, grama se espalha, folha sem tronco cai.
    fn natureza(&mut self) {
        let (cx, cz) = self.chunk_atual(); let r = self.raio.min(4); let mut v = Vec::new();
        for z in cz - r..=cz + r { for x in cx - r..=cx + r { let n = self.mundo.chunk(x, z).filter(|c| c.iluminado).map_or(0, |c| c.s.len()); for y in 0..n { if self.mundo.chunk(x, z).is_none_or(|c| c.s[y].cheios == 0) { continue; } for _ in 0..3 { let k = self.sorte.next_int(); let p = BlockPos { x: x * 16 + (k & 15), y: y as i32 * 16 + (k >> 4 & 15), z: z * 16 + (k >> 8 & 15) }; let b = self.mundo.bloco(p); if matches!(id(b), TRIGO | MUDA | MUDA_CEREJA | GRAMA | ARADA | CANA | CACTO | FOGO) { v.push((p, b)); } } } } }
        for (p, b) in v {
            let cima = p.mais([0, 1, 0]); let luz = |m: &Mundo, p| { let l = m.luz(p); (l >> 4).max(l & 15) };
            match id(b) {
                TRIGO if meta(b) < 7 && luz(&self.mundo, p) >= 9 => { let m = meta(self.mundo.bloco(p.mais([0, -1, 0]))) >= 7; if self.acaso(if m { 6 } else { 12 }) == 0 { self.mundo.poe(p, b + 1); } }
                MUDA | MUDA_CEREJA if luz(&self.mundo, p) >= 9 && self.acaso(7) == 0 => if b & 8 == 0 { self.mundo.poe(p, b | 8); } else { self.cresce(p, b); },
                GRAMA => if self.mundo.reg.opaco(self.mundo.bloco(cima)) >= 3 { self.mundo.poe(p, e(TERRA, 0)); } else if luz(&self.mundo, cima) >= 9 { for _ in 0..4 { let q = p.mais([self.acaso(3) as i32 - 1, self.acaso(5) as i32 - 3, self.acaso(3) as i32 - 1]); let a = q.mais([0, 1, 0]); if self.mundo.bloco(q) == e(TERRA, 0) && luz(&self.mundo, a) >= 4 && self.mundo.reg.opaco(self.mundo.bloco(a)) < 3 { self.mundo.poe(q, e(GRAMA, 0)); } } },
                ARADA => { let mut agua = false; for y in 0..2 { for z in -4..=4 { for x in -4..=4 { agua |= matches!(id(self.mundo.bloco(p.mais([x, y, z]))), AGUA | AGUA_CORRE); } } } if agua { self.mundo.poe(p, e(ARADA, 7)); } else if meta(b) > 0 { self.mundo.poe(p, b - 1); } else if id(self.mundo.bloco(cima)) != TRIGO { self.mundo.poe(p, e(TERRA, 0)); } }
                CANA | CACTO if self.mundo.bloco(cima) == 0 && (1..3).any(|y| id(self.mundo.bloco(p.mais([0, -y, 0]))) != id(b)) => if meta(b) == 15 { self.mundo.poe(p, e(id(b), 0)); self.mundo.poe(cima, e(id(b), 0)); } else { self.mundo.poe(p, b + 1); },
                FOGO if self.acaso(3) == 0 => { self.mundo.poe(p, 0); } _ => {}
            }
        }
    }
    /// Há um tronco a até 6 passos, andando por folhas.
    fn tem_tronco(&self, p: BlockPos) -> bool { self.folhas(p, 6, &mut |q, b| gerador::eh_tronco(b) || !self.mundo.carregado(q)) }
    /// Coloca um bloco na face mirada, virado como no Minecraft.
    pub fn coloca(&mut self, alvo: BlockPos, f: usize, h: [f64; 3], novo: Estado) -> bool {
        if novo == 0 { return false; }
        let (m, velho) = (&self.mundo, self.mundo.bloco(alvo)); let fr = h[1] - f64::from(alvo.y);
        if matches!(id(novo), LAJE | LAJE_MADEIRA) && id(velho) == id(novo) && (velho ^ novo) & 7 == 0 && (f == 1 && velho & 8 == 0 || f == 0 && velho & 8 != 0) { return self.mundo.poe(alvo, if id(novo) == LAJE { e(LAJE_DUPLA, novo & 7) } else { e(TABUAS, novo & 7) }); }
        let p = if m.reg.cede(velho) { alvo } else { alvo.mais(DIR[f]) }; if !(0..256).contains(&p.y) || !m.reg.cede(m.bloco(p)) { return false; }
        let frente = ((floor_i32(f64::from(self.jogador.yaw) / 90.0 + 0.5)) & 3) as usize; // 0 sul, 1 oeste, 2 norte, 3 leste
        let alto = f == 0 || f > 1 && fr > 0.5; let firme = |d: [i32; 3]| m.reg.tapa(m.bloco(p.mais(d)));
        let n = match m.reg.de(novo).forma {
            Forma::Escada => (novo & !7) | [2, 1, 3, 0][frente] | if alto { 4 } else { 0 }, Forma::Laje => novo & !8 | if alto { 8 } else { 0 },
            Forma::Tocha => { let v = match f { 1 if firme([0, -1, 0]) || id(m.bloco(p.mais([0, -1, 0]))) == CERCA => 5, 2 if firme([0, 0, 1]) => 4, 3 if firme([0, 0, -1]) => 3, 4 if firme([1, 0, 0]) => 2, 5 if firme([-1, 0, 0]) => 1, _ => return false }; novo & !15 | v }
            Forma::EscadaMao => if f > 1 && firme(DIR[f ^ 1]) { novo & !15 | f as u16 } else { return false },
            Forma::Bau => novo & !15 | [2, 5, 3, 4][frente], Forma::Porta => { if !firme([0, -1, 0]) || !m.reg.cede(m.bloco(p.mais([0, 1, 0]))) { return false; } novo & !15 | [1, 2, 3, 0][frente] }
            Forma::Cruz if id(novo) == ALTA => { if !matches!(id(m.bloco(p.mais([0, -1, 0]))), GRAMA | TERRA) || !m.reg.cede(m.bloco(p.mais([0, 1, 0]))) { return false; } novo & !8 }
            Forma::Cruz | Forma::Plantacao => { if !self.apoio(p, novo) { return false; } novo } Forma::Cacto | Forma::Camada | Forma::Chao => { if !self.apoio(p, novo) { return false; } novo }
            Forma::Cubo => match id(novo) { FOLHAS | FOLHAS2 | CEREJA_FOLHAS => novo | 4, TRONCO | TRONCO2 | CEREJA_TRONCO | FENO | BASALTO | OSSO => novo & !12 | [0, 0, 8, 8, 4, 4][f], FORNALHA => novo & !15 | [2, 5, 3, 4][frente], ABOBORA | ABOBORA_ACESA => novo & !15 | [2, 3, 0, 1][frente], _ => novo }, _ => novo,
        };
        let c = self.jogador.caixa(); let mut bate = false;
        if m.reg.solido(n) { m.reg.caixas(n, 0, &mut |a, b| { let k = |i: usize, v: u8| f64::from([p.x, p.y, p.z][i]) + f64::from(v) / 16.0; bate |= (0..3).all(|i| k(i, a[i]) < c[i + 3] - 1e-6 && k(i, b[i]) > c[i] + 1e-6); }); }
        if bate { return false; }
        self.mundo.poe(p, n); if id(n) == PORTA { self.mundo.poe(p.mais([0, 1, 0]), e(PORTA, 8)); } if id(n) == ALTA { self.mundo.poe(p.mais([0, 1, 0]), n | 8); } true
    }
    /// O bloco pode ficar neste lugar.
    pub fn apoio(&self, p: BlockPos, b: Estado) -> bool {
        let m = &self.mundo; let a = m.bloco(p.mais([0, -1, 0]));
        match id(b) {
            CAPIM | DENTE | FLOR | MUDA | MUDA_CEREJA | PETALAS => matches!(id(a), GRAMA | TERRA | ARADA), ALTA => if b & 8 != 0 { id(a) == ALTA } else { matches!(id(a), GRAMA | TERRA) && id(m.bloco(p.mais([0, 1, 0]))) == ALTA }, NENUFAR => matches!(id(a), AGUA | GELO), TRIGO => id(a) == ARADA, ARBUSTO => matches!(id(a), AREIA | BARRO | TERRACOTA | TERRA), COG_MARROM | COG_VERMELHO | NEVE => m.reg.tapa(a) || gerador::eh_folha(a),
            CANA => id(a) == CANA || matches!(id(a), GRAMA | TERRA | AREIA) && DIR[2..].iter().any(|d| matches!(id(m.bloco(p.mais([d[0], -1, d[2]]))), AGUA | AGUA_CORRE)), CACTO => matches!(id(a), CACTO | AREIA) && DIR[2..].iter().all(|d| !m.reg.solido(m.bloco(p.mais(*d)))),
            TOCHA => m.reg.tapa(m.bloco(p.mais(match meta(b) { 1 => [-1, 0, 0], 2 => [1, 0, 0], 3 => [0, 0, -1], 4 => [0, 0, 1], _ => [0, -1, 0] }))) || meta(b) == 5 && id(a) == CERCA, ESCADA_MAO => m.reg.tapa(m.bloco(p.mais(DIR[(meta(b) as usize ^ 1).min(5)]))), PORTA => if b & 8 != 0 { id(a) == PORTA } else { m.reg.tapa(a) },
            _ => true,
        }
    }
    /// Consequências das trocas de bloco: planta sem chão cai, areia desce, água corre.
    fn vizinhanca(&mut self) {
        let v = core::mem::take(&mut self.mundo.avisos);
        for (n, p) in v.iter().enumerate() {
            if n >= 256 { self.mundo.avisos.extend_from_slice(&v[n..]); break; }
            for q in [[0; 3], DIR[0], DIR[1], DIR[2], DIR[3], DIR[4], DIR[5]].map(|d| p.mais(d)) {
                let b = self.mundo.bloco(q); if b == 0 || !self.mundo.carregado(q) { continue; }
                match id(b) {
                    AREIA | CASCALHO => { let mut d = q; while d.y > 0 && self.mundo.reg.cede(self.mundo.bloco(d.mais([0, -1, 0]))) { d.y -= 1; } if d != q { self.mundo.poe(q, 0); self.mundo.poe(d, b); } }
                    AGUA | AGUA_CORRE | LAVA | LAVA_CORRE => self.corre(q, b),
                    _ => if !self.apoio(q, b) { self.arranca(q, (Ferramenta::Nenhuma, 0)); self.quebrados.pop(); }
                }
            }
        }
    }
    fn corre(&mut self, p: BlockPos, b: Estado) {
        let quente = matches!(id(b), LAVA | LAVA_CORRE); let base = if quente { LAVA_CORRE } else { AGUA_CORRE }; let mesmo = |e: Estado| matches!(id(e), x if x == base || x == base + 1); let passo = if quente { 2 } else { 1 };
        let baixo = p.mais([0, -1, 0]); let nivel = meta(b);
        if nivel != 0 { // corrente: refaz o nível pelos vizinhos
            let cima = mesmo(self.mundo.bloco(p.mais([0, 1, 0]))); let mut m = 8; let mut fontes = 0;
            for d in &DIR[2..] { let v = self.mundo.bloco(p.mais(*d)); if mesmo(v) { if meta(v) == 0 { fontes += 1; } m = m.min(if meta(v) & 8 != 0 { 0 } else { meta(v) } + passo); } }
            let novo = if fontes >= 2 && !quente && (self.mundo.reg.tapa(self.mundo.bloco(baixo)) || self.mundo.bloco(baixo) >> 4 == base + 1 && self.mundo.bloco(baixo) & 15 == 0) { 0 } else if cima { 8 } else if m > 7 { self.mundo.poe(p, 0); return; } else { m };
            if novo != nivel { self.mundo.poe(p, if novo == 0 { e(base + 1, 0) } else { e(base, novo) }); return; }
        }
        let abaixo = self.mundo.bloco(baixo); let pode = |s: &Self, q: BlockPos| { let v = s.mundo.bloco(q); s.mundo.carregado(q) && q.y >= 0 && !mesmo(v) && !matches!(s.mundo.reg.de(v).forma, Forma::Cubo | Forma::Laje | Forma::Escada | Forma::Bau | Forma::Arada | Forma::Cerca | Forma::Porta | Forma::Cacto | Forma::Cama | Forma::Outra | Forma::EscadaMao) };
        if quente && matches!(id(abaixo), AGUA | AGUA_CORRE) { self.mundo.poe(baixo, e(PEDRA, 0)); return; }
        if !quente && matches!(id(abaixo), LAVA | LAVA_CORRE) { self.mundo.poe(baixo, if meta(abaixo) == 0 { e(OBSIDIANA, 0) } else { e(PEDREGULHO, 0) }); return; }
        if pode(self, baixo) { self.mundo.poe(baixo, e(base, 8)); return; }
        if mesmo(abaixo) && meta(b) != 0 { return; }
        let n = if nivel & 8 != 0 { 0 } else { nivel } + passo; if n > 7 { return; }
        for d in &DIR[2..] { let q = p.mais(*d); let v = self.mundo.bloco(q); if quente && matches!(id(v), AGUA | AGUA_CORRE) || !quente && matches!(id(v), LAVA | LAVA_CORRE) { self.mundo.poe(q, if quente || meta(v) != 0 { e(PEDREGULHO, 0) } else { e(OBSIDIANA, 0) }); } else if pode(self, q) || mesmo(v) && meta(v) & 8 == 0 && meta(v) > n { self.mundo.poe(q, e(base, n)); } }
    }
    /// Força do céu de 0,2 (noite) a 1 e cor do céu.
    pub fn ceu(&self, parcial: f32) -> (f32, u32) {
        let a = ((self.tempo as f32 + parcial) / 24000.0 - 0.25) * core::f32::consts::TAU; let k = (libm::cosf(a) * 2.0 + 0.5).clamp(0.0, 1.0);
        let c = |s: u32| ((0x78A7FFu32 >> s & 255) as f32 * (0.05 + 0.95 * k)) as u32; (0.2 + 0.8 * k, 0xFF00_0000 | c(16) << 16 | c(8) << 8 | c(0))
    }
    pub fn texto_salvo(&self) -> String {
        let j = &self.jogador; let mut s = format!("semente {}\ngerador 2\njogador {} {} {} {} {}\ntempo {}\ncriativo {}\n", self.mundo.semente, j.pos[0], j.pos[1], j.pos[2], j.yaw, j.pitch, self.tempo, u8::from(self.criativo));
        let v = &self.vida; s += &format!("vida {} {} {} {} {} {}\nnascer {} {} {}\nmochila{}\narmadura{}\n", v.vida, v.fome, v.sat, v.nivel, v.xp, u8::from(v.morto), self.nascer[0], self.nascer[1], self.nascer[2], itens::escreve(&self.posse.inv), itens::escreve(&self.posse.armadura));
        s += &format!("regras {} {} {}\n", self.dificuldade, self.feitos, self.dias); for b in self.bichos.iter().filter(|b| b.vida > 0.0).take(400) { s += "bicho "; s += &b.texto(); s.push('\n'); } if !self.murchas.is_empty() { s += "murchas"; for p in &self.murchas { s += &format!(" {} {} {}", p.x, p.y, p.z); } s.push('\n'); } s += "povoados"; for (x, z) in &self.povoados { s += &format!(" {x} {z}"); } s.push('\n');
        for ((x, y, z), c) in &self.posse.cont { s += &format!("cont {x} {y} {z} {} {} {} {} {}{}\n", c.v.len(), c.queima, c.total, c.assa, c.xp, itens::escreve(&c.v)); }
        for ((x, z), m) in &self.mundo.mudancas { s += &format!("c {x} {z}"); for (p, e) in m { s += &format!(" {p:x}:{e:x}"); } s.push('\n'); } s
    }
    pub fn abre(t: &str) -> Option<Self> {
        let mut l = t.lines(); let mut g = Self::novo(l.next()?.strip_prefix("semente ")?.parse().ok()?); let (novo, comeco) = (t.contains("\ngerador 2\n"), g.jogador);
        for l in l {
            let mut p = l.split(' '); let nome = p.next()?;
            match nome {
                "jogador" => { let v: Vec<f64> = p.filter_map(|v| v.parse().ok()).filter(|v: &f64| v.is_finite()).collect(); if let [x, y, z, a, b] = v[..] && x.abs() < 3e7 && z.abs() < 3e7 && (-64.0..512.0).contains(&y) { g.jogador = Jogador::em([x, y, z]); g.jogador.olha((a as f32, b as f32)); g.pronto = false; } }
                "tempo" => g.tempo = p.next()?.parse::<u32>().ok()? % 24000, "criativo" => g.criativo = p.next()? == "1",
                "c" => { let k = (p.next()?.parse().ok()?, p.next()?.parse().ok()?); let m = g.mundo.mudancas.entry(k).or_default(); for v in p { let (a, b) = v.split_once(':')?; m.insert(u16::from_str_radix(a, 16).ok()?, u16::from_str_radix(b, 16).ok()?); } }
                "vida" => { let v: Vec<f32> = p.filter_map(|v| v.parse().ok()).filter(|v: &f32| v.is_finite()).collect(); if let [a, b, c, n, x, m] = v[..] { g.vida = Vida { vida: a.clamp(0.0, 20.0), fome: b.clamp(0.0, 20.0) as i32, sat: c.clamp(0.0, 20.0), nivel: n.clamp(0.0, 30000.0) as u32, xp: x.clamp(0.0, 1.0), morto: m == 1.0, ..Vida::default() }; } }
                "regras" => { let v: Vec<u32> = p.filter_map(|v| v.parse().ok()).collect(); if let [a, b, c] = v[..] { g.dificuldade = a.min(3) as u8; g.feitos = b; g.dias = c; } }
                "bicho" => g.bichos.extend(Bicho::le(p)), "povoados" => { let v: Vec<i32> = p.filter_map(|v| v.parse().ok()).collect(); g.povoados.extend(v.chunks_exact(2).map(|v| (v[0], v[1]))); }
                "nascer" => { let v: Vec<f64> = p.filter_map(|v| v.parse().ok()).filter(|v: &f64| v.is_finite() && v.abs() < 3e7).collect(); if let [x, y, z] = v[..] { g.nascer = [x, y, z]; } }
                "murchas" => { let v: Vec<i32> = p.filter_map(|v| v.parse().ok()).collect(); g.murchas.extend(v.chunks_exact(3).take(4096).map(|v| BlockPos { x: v[0], y: v[1], z: v[2] })); }
                "mochila" => itens::le(&mut g.posse.inv, p), "armadura" => itens::le(&mut g.posse.armadura, p),
                "cont" => { let mut n = || p.next()?.parse::<i32>().ok(); let l = (n()?, n()?, n()?); let t = n()?; if t != 3 && t != 27 { return None; } let k = [n()?, n()?, n()?].map(|v| v.clamp(0, 65535) as u16); let xp: f32 = p.next()?.parse().ok()?; let mut c = Cont { v: alloc::vec![NADA; t as usize], queima: k[0], total: k[1], assa: k[2], xp }; itens::le(&mut c.v, p); g.posse.cont.insert(l, c); }
                _ => {}
            }
        }
        // mundo salvo antes do relevo novo: as construções ficam, mas o jogador volta para um chão que existe
        if !novo { g.jogador = comeco; g.nascer = comeco.pos; g.povoados.clear(); } Some(g)
    }
}
pub fn textura_racha(v: f32) -> u16 { tex::RACHA_0 + (v * 10.0).clamp(0.0, 9.0) as u16 }
#[cfg(test)]
pub mod testes {
    use super::*; use crate::mundo::Chunk; use alloc::boxed::Box;
    pub fn plano() -> Jogo { let mut g = Jogo::novo(1); for z in -3..=3 { for x in -3..=3 { let mut c = Box::new(Chunk::novo(x, z)); for y in 0..4 { for k in 0..256 { c.poe(k & 15, y, k >> 4, e(PEDRA, 0)); } } g.mundo.recebe(c); } } for z in -2..=2 { for x in -2..=2 { g.mundo.ilumina(x, z); } } g.jogador = Jogador::em([0.5, 4.0, 0.5]); g }
    pub fn p(x: i32, y: i32, z: i32) -> BlockPos { BlockPos { x, y, z } }
    pub fn passa(g: &mut Jogo, n: u32) { for _ in 0..n { g.tick(&Comandos::default(), 0); } }
    #[test]
    fn folha_so_cai_depois_que_perde_o_tronco() {
        let mut g = plano(); for x in -8..=8 { for z in -8..=8 { g.mundo.poe(p(x, 3, z), e(GRAMA, 0)); } } g.jogador.pos = [20.0, 4.0, 20.0]; let mut s = XoroshiroRandom::new(5); for t in [gerador::ABETO, gerador::ACACIA, gerador::CEREJEIRA] {
            g.mundo.poe(p(0, 3, 0), e(GRAMA, 0)); gerador::planta(&mut g.mundo, 0, 4, 0, t, &mut s); let conta = |g: &Jogo, f: fn(Estado) -> bool| { let mut v = Vec::new(); for y in 4..24 { for z in -12..=12 { for x in -12..=12 { if f(g.mundo.bloco(p(x, y, z))) { v.push(p(x, y, z)); } } } } v }; let n = conta(&g, gerador::eh_folha).len(); passa(&mut g, 3000); assert_eq!(conta(&g, gerador::eh_folha).len(), n, "sozinha nenhuma cai"); assert!(g.murchas.is_empty());
            g.mundo.poe(p(12, 15, 12), e(FOLHAS, 4)); g.tira(p(13, 15, 12)); for q in conta(&g, gerador::eh_tronco) { g.tira(q); } assert!(g.murchas.len() * 2 > n); assert_eq!(Jogo::abre(&g.texto_salvo()).unwrap().murchas, g.murchas); let mut k = 0; while !g.murchas.is_empty() { g.murcham(); k += 1; assert!(k < 60_000); } assert_eq!(conta(&g, gerador::eh_folha), [p(12, 15, 12)], "a que o jogador pôs fica"); g.mundo.poe(p(12, 15, 12), 0); g.soltos.clear(); }
    }
    #[test]
    fn planta_alta_e_mudas_juntas() {
        let mut g = plano(); g.criativo = true; for x in 0..=3 { for z in 5..=8 { g.mundo.poe(p(x, 3, z), e(GRAMA, 0)); } } assert!(g.coloca(p(2, 3, 5), 1, [0.0, 4.0, 0.0], e(ALTA, 4))); assert_eq!((g.mundo.bloco(p(2, 4, 5)), g.mundo.bloco(p(2, 5, 5))), (e(ALTA, 4), e(ALTA, 12))); passa(&mut g, 2); g.tira(p(2, 5, 5)); assert_eq!(g.mundo.bloco(p(2, 4, 5)), 0);
        for (x, z) in [(0, 6), (1, 6), (0, 7), (1, 7)] { g.mundo.poe(p(x, 4, z), e(MUDA, 5)); } g.cresce(p(1, 4, 7), e(MUDA, 5)); assert!([(0, 6), (1, 6), (0, 7), (1, 7)].iter().all(|(x, z)| g.mundo.bloco(p(*x, 4, *z)) == e(TRONCO2, 1)));
        g.mundo.poe(p(3, 3, 5), e(AGUA, 0)); g.jogador.olha((0.0, 0.0)); let velho = g.texto_salvo().replace("gerador 2\n", ""); let h = Jogo::abre(&velho).unwrap(); assert_eq!(h.jogador.pos, h.nascer, "mundo do relevo antigo volta ao começo"); assert_eq!(h.mundo.mudancas, g.mundo.mudancas);
    }
    #[test]
    fn carrega_o_mundo_e_o_jogador_pisa_no_chao() {
        let mut g = Jogo::novo(360); g.raio(3); let mut n = 0; while g.carrega() { n += 1; assert!(n < 900); }
        assert!(g.pronto()); let y = g.jogador.pos[1]; passa(&mut g, 60); assert!(g.jogador.no_chao || g.jogador.na_agua); assert!((g.jogador.pos[1] - y).abs() < 2.0);
        g.jogador.pos[0] += 200.0; while g.carrega() {} assert!(!g.sumiram.is_empty());
    }
    #[test]
    fn quebrar_leva_o_tempo_certo_e_colocar_respeita_o_corpo() {
        let mut g = plano(); g.jogador.pitch = 90.0; passa(&mut g, 2); let c = Comandos { atacar: true, ..Default::default() }; let mut n = 0; while g.mundo.bloco(p(0, 3, 0)) != 0 { g.tick(&c, 0); n += 1; assert!(n < 400); } assert!((150..=151).contains(&n), "pedra na mão: 7,5 s");
        let mut g = plano(); g.posse.inv[0] = pilha(1, 0, 2); g.jogador.pitch = 90.0; passa(&mut g, 2); g.tick(&Comandos { usar: true, ..Default::default() }, 0); assert_eq!(g.mundo.bloco(p(0, 4, 0)), 0, "não se tranca dentro do bloco");
        assert!(g.coloca(p(2, 3, 2), 1, [2.5, 4.0, 2.5], e(LAJE, 0)) && g.coloca(p(2, 4, 2), 1, [2.5, 4.5, 2.5], e(LAJE, 0))); assert_eq!(g.mundo.bloco(p(2, 4, 2)), e(LAJE_DUPLA, 0));
    }
    #[test]
    fn minerar_junta_item_e_gasta_a_ferramenta() {
        let mut g = plano(); g.posse.inv[0] = pilha(270, 0, 1); g.jogador.pitch = 90.0; passa(&mut g, 2); let c = Comandos { atacar: true, ..Default::default() }; let mut n = 0; while g.mundo.bloco(p(0, 3, 0)) != 0 { g.tick(&c, 0); n += 1; assert!(n < 60); } assert!((23..=24).contains(&n), "picareta de madeira: 1,15 s, deu {n}");
        assert_eq!(g.posse.inv[0].dano, 1); assert_eq!(g.soltos.len(), 1); passa(&mut g, 40); assert_eq!((g.soltos.len(), g.posse.inv[1]), (0, pilha(PEDREGULHO, 0, 1)));
        g.tick(&Comandos { largar: true, ..Default::default() }, 1); assert_eq!((g.soltos.len(), g.posse.inv[1]), (1, NADA));
        g.mundo.poe(p(5, 4, 5), e(BAU, 2)); g.posse.abre(Janela::Bau((5, 4, 5))); g.posse.manda(crate::inventario::Vaga::Mochila(0)); assert!(g.posse.inv[0].vazia()); let h = Jogo::abre(&g.texto_salvo()).unwrap(); assert_eq!(h.posse.cont, g.posse.cont); g.posse.fecha(); g.tira(p(5, 4, 5)); assert_eq!(g.soltos.iter().filter(|s| s.i.id == 270).count(), 1, "o baú derruba o que tinha");
    }
    #[test]
    fn cair_comer_morrer_e_renascer() {
        let mut g = plano(); g.vida.fome = 17; g.vida.sat = 0.0; g.jogador = Jogador::em([0.5, 14.0, 0.5]); passa(&mut g, 60); assert_eq!(g.vida.vida, 13.0, "queda de 10 blocos"); g.vida.fome = 10; g.vida.sat = 0.0; g.posse.inv[0] = pilha(297, 0, 2); for _ in 0..32 { g.tick(&Comandos { usar: true, ..Default::default() }, 0); } assert_eq!((g.vida.fome, g.posse.inv[0].n), (15, 1));
        g.jogador = Jogador::em([0.5, 60.0, 0.5]); passa(&mut g, 120); assert!(g.vida.morto && g.posse.inv[0].vazia()); g.nascer = [2.5, 4.0, 2.5]; g.renasce(); passa(&mut g, 2); assert_eq!((g.vida.vida, g.jogador.pos[0]), (20.0, 2.5));
    }
    #[test]
    fn horta_balde_cama_e_bancada() {
        let mut g = plano(); g.jogador.pos = [8.5, 4.0, 8.5]; g.mundo.poe(p(0, 3, 0), e(GRAMA, 0)); let mira = |g: &mut Jogo, q: BlockPos, i: Pilha| { g.posse.inv[0] = i; g.alvo = Some((q, 1, [f64::from(q.x) + 0.5, f64::from(q.y) + 1.0, f64::from(q.z) + 0.5])); g.usa(0) };
        assert!(mira(&mut g, p(0, 3, 0), pilha(290, 0, 1))); assert_eq!(id(g.mundo.bloco(p(0, 3, 0))), ARADA); assert!(mira(&mut g, p(0, 3, 0), pilha(295, 0, 1))); assert_eq!(g.mundo.bloco(p(0, 4, 0)), e(TRIGO, 0)); while meta(g.mundo.bloco(p(0, 4, 0))) < 7 { assert!(mira(&mut g, p(0, 4, 0), pilha(351, 15, 1))); }
        assert!(mira(&mut g, p(3, 3, 3), pilha(355, 0, 1))); assert_eq!((g.mundo.bloco(p(3, 4, 3)), g.mundo.bloco(p(3, 4, 4))), (e(CAMA, 0), e(CAMA, 8))); g.tira(p(3, 4, 4)); assert_eq!(g.mundo.bloco(p(3, 4, 3)), 0);
        g.mundo.poe(p(4, 4, 4), e(BANCADA, 0)); assert!(mira(&mut g, p(4, 4, 4), NADA)); assert_eq!(g.posse.janela, Some(Janela::Bancada)); g.posse.fecha();
        g.jogador = Jogador::em([-10.5, 4.0, -10.5]); g.jogador.pitch = 90.0; g.mundo.poe(p(-11, 3, -11), e(AGUA, 0)); g.posse.inv[0] = pilha(325, 0, 1); assert!(g.balde(0)); assert_eq!((g.posse.inv[0].id, g.mundo.bloco(p(-11, 3, -11))), (326, 0)); assert!(g.balde(0)); assert_eq!(g.posse.inv[0].id, 325);
        g.mundo.poe(p(-20, 3, 0), e(GRAMA, 0)); g.mundo.poe(p(-20, 4, 0), e(MUDA, 2)); g.cresce(p(-20, 4, 0), e(MUDA, 2)); assert_eq!(id(g.mundo.bloco(p(-20, 6, 0))), TRONCO); assert!(g.tem_tronco(p(-19, 7, 0)) && !g.tem_tronco(p(-19, 20, 0)));
    }
    #[test]
    fn agua_corre_sete_blocos_e_seca() {
        let mut g = plano(); g.jogador.pos = [30.5, 4.0, 30.5]; g.mundo.poe(p(0, 4, 0), e(AGUA, 0)); passa(&mut g, 60);
        assert_eq!((g.mundo.bloco(p(7, 4, 0)), g.mundo.bloco(p(8, 4, 0))), (e(AGUA_CORRE, 7), 0)); g.mundo.poe(p(0, 4, 0), 0); passa(&mut g, 120); for x in -8..9 { for z in -8..9 { assert_eq!(g.mundo.bloco(p(x, 4, z)), 0, "{x} {z}"); } }
    }
    #[test]
    fn areia_cai_tocha_solta_e_salvar_volta() {
        let mut g = plano(); g.mundo.poe(p(3, 9, 3), e(AREIA, 0)); g.mundo.poe(p(5, 4, 5), e(PEDRA, 0)); assert!(g.coloca(p(5, 4, 5), 5, [6.0, 4.5, 5.5], e(TOCHA, 5))); passa(&mut g, 3); assert_eq!((g.mundo.bloco(p(3, 4, 3)), g.mundo.bloco(p(3, 9, 3)), g.mundo.bloco(p(6, 4, 5))), (e(AREIA, 0), 0, e(TOCHA, 1)));
        g.tira(p(5, 4, 5)); passa(&mut g, 2); assert_eq!(g.mundo.bloco(p(6, 4, 5)), 0);
        let h = Jogo::abre(&g.texto_salvo()).unwrap(); assert_eq!((&h.mundo.mudancas, h.jogador.pos, h.tempo), (&g.mundo.mudancas, g.jogador.pos, g.tempo)); assert!(Jogo::abre("lixo").is_none() && Jogo::abre("semente 1\nc 0 0 zz:1").is_none());
    }
}
