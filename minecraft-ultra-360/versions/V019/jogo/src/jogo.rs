//! A partida: carrega o mundo em volta do jogador, quebra e coloca blocos, hora do dia.
use crate::comandos::*;
use alloc::vec;
use crate::{extras::{AGUA_BOA, EFICIENCIA, ESCUDO, FORTUNA, GELADO, SEDA, SUMICO}, vida::ef, bichos::{Bicho, Tipo, Flecha, Pavio}, blocos::*, gerador::{PARTES, self, Coluna, Gerador}, horizon::sorte::{RandomSource, XoroshiroRandom}, inventario::{Cont, Janela, Posse}, natural::Caindo, particulas::Parte, redstone::{Agenda, Movel, tem_vagas}, som::Pedido, itens::{self, NADA, Pilha, Uso, p as pilha}, jogador::{Jogador, move_caixa}, mat4::direcao, menu, mundo::{BlockPos, FUNDO, Mundo, TETO, chave, floor_i32}, tex, vida::{Causa, Vida}};
use crate::oficina::{Feito, Oficina, Tarefa};
use alloc::{boxed::Box, collections::BTreeSet, sync::Arc, format, string::String, vec::Vec};
#[derive(Clone, Copy, Debug, Default)]
pub struct Comandos { pub mover: [f32; 2], pub pular: bool, pub atacar: bool, pub usar: bool, /// Soltar um item da mão
    pub largar: bool }
/// Item solto no chão.
#[derive(Clone, Copy, Debug)]
pub struct Solto { pub pos: [f64; 3], pub antes: [f64; 3], pub vel: [f64; 3], pub i: Pilha, pub idade: u32, espera: u8 }
pub struct Jogo {
    pub mundo: Mundo, pub ger: Gerador, pub jogador: Jogador, pub tempo: u32, pub raio: i32, pub criativo: bool, /// Partículas: 0 todas, 1 reduzidas, 2 mínimas
    pub poupa: u8, /// Diz de que mundo é cada arquivo de região
    pub marca: u32, /// Tablet das câmeras aberto
    pub vigia: Option<crate::vigia::Vigia>,
    pub alvo: Option<(BlockPos, usize, [f64; 3])>, /// Bloco sendo quebrado e quanto já foi, de 0 a 1
    pub quebra: Option<(BlockPos, f32)>, pub espera: u8, usa_espera: u8, pub sumiram: Vec<(i32, i32)>, /// Blocos quebrados neste quadro, para vibrar e soltar itens
    pub quebrados: Vec<(BlockPos, Estado)>, ordem: Vec<(i32, i32)>, pronto: bool,
    pub posse: Posse, pub vida: Vida, pub soltos: Vec<Solto>, pub sorte: XoroshiroRandom, pub nascer: [f64; 3], 
    pub bichos: Vec<Bicho>, pub flechas: Vec<Flecha>, pub pavios: Vec<Pavio>, pub partes: Vec<Parte>, pub molhado: bool, pub vista: u16, enfeite: XoroshiroRandom, /// Chunks que já receberam animais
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
    pub murchas: Vec<BlockPos>, pub agenda: Agenda, /// Pistões que vão abrir ou fechar, blocos a caminho e tochas que piscaram demais
    pub eventos: Vec<BlockPos>, pub moveis: Vec<Movel>, pub queimas: Vec<(BlockPos, u32)>, pub caindo: Vec<Caindo>, pub nascidos: Vec<Bicho>, pub ia: crate::ia::Central, /// Linhas de mobs do pacote quando ele não está: voltam para o salvo como vieram
    pub sem_corpo: Vec<String>, pub clima: crate::clima::Clima, pub orbes: Vec<crate::clima::Orbe>, pub pega_orbe: u8, /// Ticks na cama, onde estava antes de deitar e ticks desde o último sono
    pub dorme: u32, pub levanta: [f64; 3], pub acordado: u32, /// Texto acima da barra e quantos ticks faltam
    pub recado: Option<(&'static str, u32)>, /// Quem bateu por último e quando; nível de Saque do golpe que está sendo dado
    pub quem: Option<(Tipo, u32)>, pub saque: u32, /// Espera de um segundo da pérola e da fruta do coro
    pub espera_perola: u8, pub sons: Vec<Pedido>, /// Multiplicador do campo de visão, antes e agora
    pub fov: [f32; 2], /// Botão de correr apertado; a mão esquerda é que está em uso
    pub quer_correr: bool, corre_apertado: bool, xp_antes: (u32, f32), pub esquerda: bool, arco: bool, /// Escudo levantado e ticks até poder levantar de novo
    pub botes: Vec<crate::bote::Bote>, pub escudo: bool, pub escudo_espera: u8, mao_atual: usize, janela_antes: Option<Janela>, passo_som: f64,
    obra: Option<(Box<crate::mundo::Chunk>, u8)>, /// Linhas de trabalho, quando existem, e os chunks pedidos a elas
    pub oficina: Option<Arc<Oficina>>, pedidos: BTreeSet<(i32, i32)>, tudo_em: Option<(i32, i32, i32)>, /// Conversa, texto grande na tela, regras do jogo e se os comandos valem
    pub chat: crate::chat::Chat, pub titulo: crate::comandos::Titulo, pub regra: Regras, pub trapacas: bool, /// Perfil do Xbox de quem joga
    pub nome: String, /// A morte de agora já foi tratada
    morreu: bool,
}
/// Mochila do modo criativo.
pub const CRIATIVO: [(u16, u16); 9] = [(GRAMA, 0), (PEDREGULHO, 0), (TABUAS, 0), (TRONCO, 0), (VIDRO, 0), (TOCHA, 0), (LAJE, 0), (ESCADA_MADEIRA, 0), (278, 0)];
/// Grossura de um pedaço de estalactite pelo que vem depois dele, na direção da ponta.
pub fn grossura(m: &Mundo, p: BlockPos, b: Estado) -> Estado {
    let d = if b & 8 != 0 { 1 } else { -1 }; let em = |k: i32| m.bloco(p.mais([0, k, 0])); let meu = |v: Estado| id(v) == id(b) && v & 8 == b & 8; let v = em(d);
    let g = if id(v) == id(b) && !meu(v) { 4 } else if !meu(v) { 0 } else if v & 7 == 0 || v & 7 == 4 { 1 } else if meu(em(-d)) { 2 } else { 3 }; b & !7 | g
}
/// Itens que não são sementes nem blocos mas viram um no chão: pó de redstone, linha, cenoura, batata e bagas.
fn planta(i: Pilha) -> Option<Estado> { Some(e(match i.id { 331 => FIO, 287 => 132, 391 => 141, 392 => 142, 457 => 606, 458 => 888, _ => return None }, 0)) }
impl Jogo {
    /// Vaga da barra que está na mão neste tick.
    pub fn mao_da_vez(&self) -> usize { self.mao_atual }
    pub fn novo(semente: i64) -> Self {
        let ger = Gerador::novo(semente); let p = ger.comeco(); let c = ger.coluna(p[0], p[1]); let nascer = [f64::from(p[0]) + 0.5, f64::from(c.alt) + 1.0, f64::from(p[1]) + 0.5];
        Self { chat: Default::default(), titulo: Default::default(), regra: Regras::default(), trapacas: false, nome: String::new(), morreu: false, botes: Vec::new(), mundo: Mundo::novo(semente), molhado: false, vista: 0, enfeite: XoroshiroRandom::new(7), ger, jogador: Jogador { yaw: 180.0, ..Jogador::em(nascer) }, tempo: 1000, raio: 6, criativo: false, poupa: 0, marca: 0, vigia: None, alvo: None, quebra: None, espera: 0, usa_espera: 0, sumiram: Vec::new(), quebrados: Vec::new(), ordem: Vec::new(), pronto: false, posse: Posse::nova(), vida: Vida::default(), soltos: Vec::new(), sorte: XoroshiroRandom::new(semente ^ 0x5EED), nascer, bichos: Vec::new(), flechas: Vec::new(), pavios: Vec::new(), partes: Vec::new(), povoados: BTreeSet::new(), dificuldade: 2, nascem: true, carga: 100, estrondo: None, feitos: 0, dias: 0, comendo: 0, golpe: 6, tempo_total: 0, atacava: false, bateu: false, obra: None, oficina: None, pedidos: BTreeSet::new(), tudo_em: None, murchas: Vec::new(), agenda: Agenda::default(), eventos: Vec::new(), moveis: Vec::new(), queimas: Vec::new(), caindo: Vec::new(), nascidos: Vec::new(), ia: Default::default(), sem_corpo: Vec::new(), clima: Default::default(), orbes: Vec::new(), pega_orbe: 0, dorme: 0, levanta: nascer, acordado: 0, recado: None, quem: None, saque: 0, espera_perola: 0, sons: Vec::new(), fov: [1.0; 2], quer_correr: false, corre_apertado: false, xp_antes: (0, 0.0), esquerda: false, arco: false, escudo: false, escudo_espera: 0, mao_atual: 0, janela_antes: None, passo_som: 0.0 }
    }
    pub fn raio(&mut self, r: i32) { self.raio = r.clamp(3, 12); self.ordem.clear(); self.tudo_em = None; }
    pub fn chunk_atual(&self) -> (i32, i32) { (floor_i32(self.jogador.pos[0]) >> 4, floor_i32(self.jogador.pos[2]) >> 4) }
    pub fn aqui(&self) -> Coluna { self.ger.coluna(floor_i32(self.jogador.pos[0]), floor_i32(self.jogador.pos[2])) }
    /// Um passo do carregamento: gera ou ilumina o chunk mais perto que falta. Falso se não há nada a fazer.
    pub fn carrega(&mut self) -> bool {
        let r = self.raio + 2; let (cx, cz) = self.chunk_atual();
        if self.ordem.is_empty() { for z in -r..=r { for x in -r..=r { if x * x + z * z <= r * r + 1 { self.ordem.push((x, z)); } } } self.ordem.sort_by_key(|(x, z)| x * x + z * z); }
        for i in 0..self.ordem.len() {
            let (dx, dz) = self.ordem[i]; let (x, z) = (cx + dx, cz + dz);
            match self.mundo.chunk(x, z) {
                None => { if let Some(v) = self.despeja(x, z) { self.sumiram.push(v); } if let Some((mut c, n)) = self.obra.take_if(|c| c.0.x == x && c.0.z == z) { self.ger.parte(&mut c, n); if n + 1 < PARTES { self.obra = Some((c, n + 1)); } else { self.mundo.recebe(c); } } else if self.ger.prepara(x, z) { self.obra = Some((self.ger.chao(x, z), 1)); } return true; }
                Some(c) => if !c.iluminado && self.mundo.vizinhos(x, z, |_| true) { self.mundo.ilumina(x, z); return true; }
            }
        }
        let longe: Vec<(i32, i32)> = self.mundo.todos().filter(|c| (c.x - cx).abs().max((c.z - cz).abs()) > r + 2).map(|c| (c.x, c.z)).collect();
        for (x, z) in longe { self.mundo.solta(x, z); self.sumiram.push((x, z)); }
        false
    }
    /// O mesmo que `carrega`, com as linhas de trabalho gerando. Volta logo: verdadeiro enquanto falta algo.
    pub fn carrega_fora(&mut self, tem_tempo: &mut impl FnMut() -> bool) -> bool {
        let Some(of) = self.oficina.clone() else { return false }; let r = self.raio + 2; let (cx, cz) = self.chunk_atual(); while let Some(Feito::Chunk(c)) = of.recebe(0) { let k = (c.x, c.z); self.pedidos.remove(&k); if (k.0 - cx).abs().max((k.1 - cz).abs()) > r + 2 { continue; } if let Some(v) = self.despeja(k.0, k.1) { self.sumiram.push(v); } self.mundo.aceita(c); self.tudo_em = None; }
        if self.tudo_em == Some((cx, cz, r)) { return false; }
        if self.ordem.is_empty() { for z in -r..=r { for x in -r..=r { if x * x + z * z <= r * r + 1 { self.ordem.push((x, z)); } } } self.ordem.sort_by_key(|(x, z)| x * x + z * z); }
        let mut falta = false; for i in 0..self.ordem.len() {
            let (dx, dz) = self.ordem[i]; let (x, z) = (cx + dx, cz + dz);
            match self.mundo.chunk(x, z) {
                None => { falta = true; if !self.pedidos.contains(&(x, z)) { if !of.cabe(0) { break; } let mut muda = crate::oficina::Mudancas::new(); if let Some(m) = self.mundo.mudancas.get(&(x, z)) { muda.insert((x, z), m.clone()); } self.pedidos.insert((x, z)); of.pede(Tarefa::Chunk { semente: self.mundo.semente, c: (x, z), muda }, false); } }
                Some(c) => if !c.iluminado && self.mundo.vizinhos(x, z, |_| true) { if !tem_tempo() { return true; } self.mundo.ilumina(x, z); }
            }
        }
        if falta { return true; } self.tudo_em = Some((cx, cz, r));
        let longe: Vec<(i32, i32)> = self.mundo.todos().filter(|c| (c.x - cx).abs().max((c.z - cz).abs()) > r + 2).map(|c| (c.x, c.z)).collect(); for (x, z) in longe { self.mundo.solta(x, z); self.sumiram.push((x, z)); }
        false
    }
    /// A vaga do chunk pode estar com outro, de 32 chunks atrás.
    fn despeja(&mut self, x: i32, z: i32) -> Option<(i32, i32)> { let v = self.mundo.todos().find(|c| (c.x - x) % 32 == 0 && (c.z - z) % 32 == 0).map(|c| (c.x, c.z))?; self.mundo.solta(v.0, v.1); Some(v) }
    /// O que está a até `r` chunks já foi gerado, iluminado e virou malha: dá para entrar no mundo enquanto o resto chega.
    pub fn entorno_pronto(&self, r: i32) -> bool { let r = r.min(self.raio); let (cx, cz) = self.chunk_atual(); (-r..=r).all(|z| (-r..=r).all(|x| x * x + z * z > r * r || self.mundo.chunk(cx + x, cz + z).is_some_and(|c| c.iluminado && c.sujo | c.fazendo == 0))) }
    /// O chão debaixo do jogador já existe.
    pub fn pronto(&mut self) -> bool {
        if self.pronto { return true; }
        let (x, z) = self.chunk_atual(); if !self.mundo.vizinhos(x, z, |c| c.iluminado) { return false; }
        // sobe se nasceu dentro de algo (árvore, por exemplo)
        for _ in 0..400 { let c = self.jogador.caixa(); let mut v = Vec::new(); self.mundo.solidos([c[0], c[1] + 0.001, c[2]], [c[3], c[4], c[5]], &mut v); if v.is_empty() { break; } self.jogador.pos[1] = libm::floor(self.jogador.pos[1]) + 1.0; self.jogador.antes = self.jogador.pos; }
        self.pronto = true; true
    }
    fn confere_feitos(&mut self) { if self.criativo { return; } let tem = |v: &[u16]| self.posse.inv.iter().any(|i| !i.vazia() && v.contains(&i.id)); let mut f = self.feitos; for (i, q) in menu::FEITOS.iter().enumerate() { if tem(q.3) { f |= 1 << i; } } if self.posse.armadura.iter().any(|i| !i.vazia()) { f |= menu::FEITO_VESTIU; } self.feitos = f; }
    fn ferramenta(&self, mao: usize) -> (Ferramenta, u8, f32) { match self.posse.itens.uso(self.posse.inv[mao]) { Uso::Ferr(f, n, v, _) => (f, n, v), _ => (Ferramenta::Nenhuma, 0, 1.0) } }
    /// Velocidade da enxada da mão nos blocos dela; 1 com outra coisa.
    fn enxada(&self, mao: usize) -> f32 { match self.posse.inv[mao].id { 290 => 2.0, 291 => 4.0, 292 => 6.0, 293 => 8.0, 294 => 12.0, 481 => 5.0, 472 => 9.0, _ => 1.0 } }
    /// Quanto o bloco quebra por tick com o que está na mão.
    fn ganho(&self, e: Estado, mao: usize) -> f32 {
        let b = self.mundo.reg.de(e); if b.dureza < 0.0 { return 0.0; } if b.dureza == 0.0 || self.criativo { return 1.0; } let (f, n, vel) = self.ferramenta(mao);
        let serve = f == b.ferramenta && f != Ferramenta::Nenhuma; let folha = gerador::eh_folha(e); let vel = if matches!(f, Ferramenta::Espada | Ferramenta::Tesoura) && id(e) == TEIA || f == Ferramenta::Tesoura && folha { 15.0 } else if f == Ferramenta::Tesoura && id(e) == LA { 5.0 } else if f == Ferramenta::Espada && (folha || matches!(id(e), ABOBORA | MELANCIA | 106 | 892)) { 1.5 } else if folha || matches!(id(e), FENO | 523 | 570 | 598 | 214 | 558 | 527 | 19 | 786 | 807 | 812 | 890 | 896 | 897) { self.enxada(mao) } else if serve { vel } else { 1.0 };
        let v = &self.vida; let ef_ = f32::from(self.posse.inv[mao].nivel(EFICIENCIA)); let vel = if vel > 1.0 && ef_ > 0.0 { vel + ef_ * ef_ + 1.0 } else { vel }; let vel = vel * (1.0 + 0.2 * v.tem(ef::PRESSA).max(v.tem(ef::CONDUTO)) as f32) * [1.0, 0.3, 0.09, 0.0027, 0.00081][v.tem(ef::FADIGA).min(4) as usize];
        let mut v = vel / b.dureza / if itens::colhe(b, (f, n)) { 30.0 } else { 100.0 }; if !self.jogador.no_chao { v /= 5.0; } if self.jogador.olho_na_agua(&self.mundo) && self.posse.armadura[0].nivel(AGUA_BOA) == 0 { v /= 5.0; } v
    }
    pub fn acaso(&mut self, n: u32) -> u32 { (self.sorte.next_int() as u32) % n.max(1) }
    pub fn quebrado(&mut self) -> f64 { f64::from(self.acaso(1000)) / 1000.0 }
    /// Gasta a ferramenta da mão.
    pub fn gasta(&mut self, mao: usize, n: u16) { let i = self.posse.inv[mao]; let d = self.posse.itens.dura(i); if d > 0 && !self.criativo { let v = self.gasto(i, n); self.posse.inv[mao] = v; if v.vazia() { let q = self.jogador.olho(1.0); self.toca_em("quebra", q, 0.8); } } }
    pub fn consome(&mut self, mao: usize) { if !self.criativo { self.posse.inv[mao].tira(1); } }
    pub fn solta_item(&mut self, pos: [f64; 3], vel: [f64; 3], i: Pilha, espera: u8) { if i.vazia() { return; } if self.soltos.len() >= 256 { self.soltos.remove(0); } self.soltos.push(Solto { pos, antes: pos, vel, i, idade: 0, espera }); }
    /// Item que sai de um bloco quebrado.
    pub fn espirra(&mut self, p: BlockPos, i: Pilha) { let mut a = || self.quebrado() * 0.5 + 0.25; let d = [a(), a(), a()]; let mut v = || (self.quebrado() - 0.5) * 0.2; let w = [v(), 0.2, v()]; self.solta_item([f64::from(p.x) + d[0], f64::from(p.y) + d[1] - 0.125, f64::from(p.z) + d[2]], w, i, 10); }
    /// O jogador joga um item para a frente.
    pub fn joga(&mut self, i: Pilha) { let o = self.jogador.olho(1.0); let d = direcao(self.jogador.yaw, self.jogador.pitch).map(|v| f64::from(v) * 0.3); self.solta_item([o[0], o[1] - 0.3, o[2]], [d[0], d[1] + 0.1, d[2]], i, 40); self.golpe = 0; }
    pub fn machuca(&mut self, dano: f32, corpo: bool, causa: Causa) { let a = (self.posse.pontos(), self.posse.dureza()); let antes = self.vida.vida; if (!self.criativo || matches!(causa, Causa::Vazio | Causa::Comando)) && self.vida.fere(dano, a, corpo, causa) && corpo { for i in 0..4 { let q = self.posse.armadura[i]; let d = self.posse.itens.dura(q); if d > 0 { let n = ((dano / 4.0) as u16).max(1); self.posse.armadura[i] = self.gasto(q, n); } } } if self.vida.vida < antes { let q = self.jogador.pos; self.toca_em("dor", q, 0.8); } }
    /// Cada folha na lista tem a mesma chance por tick de um bloco qualquer: três em 4096.
    fn murcham(&mut self) {
        let n = self.murchas.len() as u32 * 3; let vezes = n / 4096 + u32::from(self.acaso(4096) < n % 4096);
        for _ in 0..vezes { if self.murchas.is_empty() { return; } let k = self.acaso(self.murchas.len() as u32) as usize; let p = self.murchas[k]; if !self.mundo.carregado(p) { continue; } self.murchas.swap_remove(k); let b = self.mundo.bloco(p); if gerador::eh_folha(b) && b & 4 == 0 && !self.tem_tronco(p) { self.arranca(p, (Ferramenta::Nenhuma, 0)); self.quebrados.pop(); } }
    }
    pub fn tick(&mut self, c: &Comandos, mao: usize) {
        self.chat.relogio += 1; if !self.pronto() { return; } self.mao_atual = mao; if self.posse.janela != self.janela_antes { if let Some(j) = self.janela_antes { self.fechou(j); } self.janela_antes = self.posse.janela; }
        let parado = Comandos::default(); if self.vida.morto { self.vigia = None; } let sai = c.pular || c.atacar; let c = if self.vida.morto || self.dorme > 0 || self.posse.janela.is_some() || self.vigia.is_some() { &parado } else { c }; self.sono(sai); self.recado = self.recado.filter(|r| r.1 > 1).map(|r| (r.0, r.1 - 1)); self.espera_perola = self.espera_perola.saturating_sub(1); self.vida.dificuldade = self.dificuldade; self.vida.poupa = [(QUEDA, 1), (FOGO_FERE, 2), (AFOGA, 4), (CURA, 8)].iter().filter(|r| !self.regra.liga(r.0)).fold(0, |a, r| a | r.1);
        self.tempo_total += 1; self.titulo.tick(); if self.regra.liga(HORA) { self.tempo = (self.tempo + 1) % 24000; if self.tempo == 0 { self.dias += 1; } } if self.tempo_total % 20 == 0 { self.confere_feitos(); } self.corrida(c);
        let (chao, andou) = (self.jogador.no_chao, self.jogador.andou); self.jogador.pulando = c.pular; { let v = &self.vida; let t = |n| f64::from(v.tem(n)); self.jogador.poder = crate::jogador::Poder { veloz: (1.0 + 0.2 * t(ef::VELOCIDADE)) * (1.0 - 0.15 * t(ef::LENTIDAO)).max(0.0) - 1.0, salto: 0.1 * t(ef::SUPERSALTO), lento: v.tem(ef::QUEDA_LENTA) > 0, levita: t(ef::LEVITA), ..self.poder_do_corpo() }; } self.protege(); self.jogador.voo(self.criativo && !self.vida.morto); self.ia.cmd = *c; if self.ia.montado != 0 { if core::mem::take(&mut self.jogador.agachado) { self.ia.desmonta = true; } self.jogador.antes = self.jogador.pos; } else if self.dorme > 0 { } else if !self.vida.morto { self.jogador.tick(if self.comendo > 0 { c.mover.map(|v| v * 0.2) } else { c.mover }, &self.mundo); }
        self.congela(); self.jogador.vira(self.golpe < 6); self.corpo(chao, andou); self.passos();
        let o = self.jogador.olho(1.0); let d = direcao(self.jogador.yaw, self.jogador.pitch).map(f64::from); self.alvo = if self.vigia.is_some() { None } else { self.mundo.mira(o, d, if self.criativo { 5.0 } else { 4.5 }) };
        self.espera = self.espera.saturating_sub(1); self.usa_espera = self.usa_espera.saturating_sub(1); self.golpe = (self.golpe + 1).min(6);
        self.carga = self.carga.saturating_add(1); if c.atacar && !self.atacava && self.golpeia(mao) { self.golpe = 0; self.bateu = true; } if !c.atacar { self.bateu = false; }
        if c.atacar && self.golpe >= 6 && (self.alvo.is_some() && self.espera == 0 || !self.atacava) { self.golpe = 0; } self.atacava = c.atacar;
        match (c.atacar, self.alvo) {
            (true, Some((p, _, _))) if self.espera == 0 && !self.bateu => {
                let e = self.mundo.bloco(p); let g = self.ganho(e, mao); let v = self.quebra.filter(|q| q.0 == p).map_or(0.0, |q| q.1) + g;
                if v >= 1.0 && g > 0.0 { self.quebra = None; self.espera = if g >= 1.0 && !self.criativo { 0 } else { 5 }; self.minera(p, mao); } else { self.quebra = Some((p, v)); if let Some((_, f, _)) = self.alvo { self.arranha(p, f); } }
            }
            (true, Some(_)) => {} _ => self.quebra = None,
        }
        if c.largar { let i = self.posse.inv[mao].tira(1); if !i.vazia() { self.joga(i); } }
        self.usando(c.usar, mao); self.visao();
        self.vizinhanca(); self.agenda_tick(); self.vizinhanca(); self.eventos_tick(); self.vizinhanca(); self.moveis_tick(); self.funis_tick(); self.pisadas(); self.vizinhanca(); self.caindo_tick(); self.itens_no_chao(); self.natureza(); self.clima_tick(); self.orbes_tick(); self.murcham(); self.bichos_tick(mao); self.confere_morte(); if self.vida.morto && self.regra.liga(JA_VOLTA) { self.renasce(); return; } self.botes_tick();
        for ((x, y, z), acesa) in { let m = &self.mundo; self.posse.fornalhas(|(x, y, z)| id(m.bloco(BlockPos { x, y, z }))) } { let q = BlockPos { x, y, z }; let b = self.mundo.bloco(q); let par = match id(b) { FORNALHA | FORNALHA_ACESA => FORNALHA, i @ 587..=590 => i - (i - 587) % 2, _ => continue }; self.mundo.poe(q, e(par + u16::from(acesa), meta(b))); self.mexeu(q); }
        let xp = core::mem::take(&mut self.posse.xp); if xp > 0.0 { self.vida.ganha(xp); }
        let xp = (self.vida.nivel, self.vida.xp); if xp != self.xp_antes { let q = self.jogador.olho(1.0); if xp.0 > self.xp_antes.0 && xp.0 % 5 == 0 { self.toca_em("nivel", q, 0.7); } else if xp > self.xp_antes { self.toca_em("xp", q, 0.1); } self.xp_antes = xp; } self.ambiente(); core::mem::swap(&mut self.sorte, &mut self.enfeite); self.enfeita(); core::mem::swap(&mut self.sorte, &mut self.enfeite); self.vista = if self.jogador.olho_na_agua(&self.mundo) { (self.vista + 1).min(600) } else { self.vista.saturating_sub(10) };
    }
    /// Correr só vale andando para a frente; o botão apertado parado espera o primeiro passo.
    fn corrida(&mut self, c: &Comandos) {
        let (x, y) = (c.mover[0].abs(), c.mover[1]); let frente = y >= 0.5 && y >= x * 0.95; self.quer_correr |= self.corre_apertado; let pode = (self.vida.fome > 6 || self.criativo) && (!self.jogador.curvado() || self.jogador.na_agua) && self.comendo == 0; let j = &mut self.jogador;
        if j.correndo { if !frente || !pode { j.correndo = false; self.quer_correr = false; } } else if self.quer_correr && frente && pode { j.correndo = true; }
    }
    pub fn aperta_correr(&mut self) { self.corre_apertado = true; self.quer_correr = true; }
    pub fn solta_correr(&mut self) { self.corre_apertado = false; if !self.jogador.correndo { self.quer_correr = false; } }
    /// Campo de visão como no Java: meio caminho por tick até o alvo.
    fn visao(&mut self) {
        let mut f = if self.jogador.voando { 1.1 } else { 1.0 }; if self.jogador.correndo { f *= 1.15; } if self.puxando() { let k = (self.comendo as f32 / 20.0).min(1.0); f *= 1.0 - k * k * 0.15; }
        self.fov = [self.fov[1], (self.fov[1] + (f - self.fov[1]) * 0.5).clamp(0.1, 1.5)];
    }
    pub fn campo(&self, parcial: f32) -> f32 { self.fov[0] + (self.fov[1] - self.fov[0]) * parcial }
    pub fn na_mao(&self, mao: usize) -> Pilha { if self.esquerda { self.posse.segunda } else { self.posse.inv[mao] } }
    fn puxando(&self) -> bool { self.comendo > 0 && self.arco }
    /// Desenho do arco: solto ou um dos três quadros da corda.
    pub fn quadro_arco(&self) -> Option<u16> { self.puxando().then(|| if self.comendo >= 18 { tex::ARCO_2 } else if self.comendo > 13 { tex::ARCO_1 } else { tex::ARCO_0 }) }
    pub fn troca_maos(&mut self, mao: usize) { core::mem::swap(&mut self.posse.inv[mao], &mut self.posse.segunda); self.comendo = 0; self.arco = false; }
    /// Gatilho de usar: primeiro a mão direita e, se ela não fez nada, a esquerda.
    fn usando(&mut self, aperta: bool, mao: usize) {
        self.escudo = false; self.escudo_espera = self.escudo_espera.saturating_sub(1); if !aperta { if self.puxando() { let t = self.comendo; let e = self.esquerda; self.com_mao(e, mao, |s| { s.atira(mao, t); true }); } self.usa_espera = 0; self.comendo = 0; self.arco = false; self.esquerda = false; return; }
        let livre = self.usa_espera == 0; for lado in [false, true] {
            if self.comendo > 0 && self.esquerda != lado { continue; }
            let fez = self.com_mao(lado, mao, |s| { if s.posse.inv[mao].id == 261 { if s.criativo || s.posse.inv.iter().chain([&s.posse.segunda]).any(|i| i.id == 262 && !i.vazia()) { s.comendo += 1; s.arco = true; return true; } return false; } if s.posse.inv[mao].id == ESCUDO { if s.escudo_espera > 0 { s.comendo = 0; return false; } if s.comendo == 0 && let Some((p, _, _)) = s.alvo && s.abre_algo(p, true) { return s.usa(mao); } s.comendo += 1; s.escudo = true; return true; } if s.come(mao) { return true; } if livre && s.usa(mao) { s.golpe = 0; return true; } false });
            if fez { self.esquerda = lado; break; } if self.comendo == 0 { self.esquerda = false; }
        }
        if livre { self.usa_espera = 4; }
    }
    /// Faz algo como se o item da mão esquerda estivesse na direita.
    fn com_mao(&mut self, esquerda: bool, mao: usize, f: impl FnOnce(&mut Self) -> bool) -> bool { if !esquerda { return f(self); } if self.posse.segunda.vazia() { return false; } core::mem::swap(&mut self.posse.inv[mao], &mut self.posse.segunda); let r = f(self); core::mem::swap(&mut self.posse.inv[mao], &mut self.posse.segunda); r }
    pub fn abre_som(&mut self, p: BlockPos, abriu: bool) { self.toca(if abriu { "porta_abre" } else { "porta_fecha" }, p); }
    /// Um baú que nasceu com o mundo ganha o recheio na primeira vez que alguém mexe nele: o das salas de monstros do Java, com os itens que existem aqui.
    fn recheio(&mut self, p: BlockPos) {
        let b = self.mundo.bloco(p); let l = (p.x, p.y, p.z); if id(b) != BAU || self.posse.cont.contains_key(&l) || !self.mundo.intocado(p) { return; } self.mundo.fixa(p);
        const RAROS: [(u16, u32, u32); 3] = [(322, 60, 1), (264, 15, 1), (340, 10, 1)]; const UTEIS: [(u16, u32, u32); 10] = [(265, 10, 4), (266, 5, 4), (297, 20, 1), (296, 20, 4), (325, 10, 1), (331, 15, 4), (263, 15, 4), (362, 10, 4), (361, 10, 4), (435, 10, 4)]; const RESTOS: [(u16, u32, u32); 4] = [(352, 10, 8), (289, 10, 8), (367, 10, 8), (287, 10, 8)];
        let mut r = self.ger.sorte(p.x, p.z, 200 ^ p.y as u32 as u64); let mut n = |k: u32| (r.next_int() as u32 >> 4) % k.max(1); let mut v = vec![crate::itens::NADA; 27];
        for (t, vezes) in [(&RAROS[..], 1 + n(3)), (&UTEIS[..], 1 + n(4)), (&RESTOS[..], 3)] { for _ in 0..vezes { let mut k = n(t.iter().map(|i| i.1).sum()); let Some(i) = t.iter().find(|i| if k < i.1 { true } else { k -= i.1; false }) else { continue }; let q = 1 + n(i.2); let mut a = n(27) as usize; while !v[a].vazia() { a = (a + 1) % 27; } v[a] = pilha(i.0, 0, q as u8); } }
        self.posse.cont.insert(l, Cont { v, ..Default::default() });
    }
    /// Fogo, lava e cavernas perto do jogador, sorteados como no Java.
    fn ambiente(&mut self) {
        let o = self.jogador.olho(1.0).map(floor_i32); for _ in 0..100 { let p = BlockPos { x: o[0] + self.acaso(17) as i32 - 8, y: o[1] + self.acaso(17) as i32 - 8, z: o[2] + self.acaso(17) as i32 - 8 }; match id(self.mundo.bloco(p)) { FOGO => if self.acaso(24) == 0 { self.toca("fogo", p); }, LAVA | LAVA_CORRE if self.mundo.bloco(p.mais([0, 1, 0])) == 0 => { if self.acaso(100) == 0 { self.toca("lava_pop", p); } if self.acaso(200) == 0 { self.toca("lava", p); } } _ => {} } }
        if self.tempo_total % 20 == 0 && self.acaso(300) == 0 { let q = BlockPos { x: o[0], y: o[1], z: o[2] }; let l = self.mundo.luz(q); if l & 15 == 0 && u32::from(l >> 4) <= self.acaso(8) { let q = self.jogador.olho(1.0); self.toca_em("caverna", q, 0.7); } }
    }
    pub fn toca(&mut self, nome: &str, p: BlockPos) { if self.sons.len() < 64 { let t = 0.95 + self.quebrado() as f32 * 0.1; self.sons.push(Pedido::novo(nome, p, 0.7, t)); } }
    pub fn toca_em(&mut self, nome: &str, q: [f64; 3], vol: f32) { if self.sons.len() < 64 { let t = 0.9 + self.quebrado() as f32 * 0.2; self.sons.push(Pedido { nome: nome.into(), pos: Some(q), vol, tom: t }); } }
    /// Quebrar ou colocar um bloco.
    pub fn som_bloco(&mut self, p: BlockPos, b: Estado, poe: bool) { let s = self.mundo.reg.de(b).som; if self.sons.len() < 64 { self.sons.push(Pedido::novo(&(if s == Som::Vidro && !poe { "vidro".into() } else { format!("bloco_{}", nome_som(s)) }), p, 1.0, 0.8)); } }
    fn passos(&mut self) { let j = self.jogador; if j.andou - self.passo_som < 1.7 { return; } self.passo_som = j.andou; if !j.no_chao || j.agachado { if j.na_agua { self.toca_em("nada", j.pos, 0.25); } return; } let q = BlockPos { x: floor_i32(j.pos[0]), y: floor_i32(j.pos[1] - 0.2), z: floor_i32(j.pos[2]) }; let b = self.mundo.bloco(q); if b == 0 { return; } let n = format!("passo_{}", nome_som(self.mundo.reg.de(b).som)); self.toca_em(&n, j.pos, 0.15); }
    /// Queda, fogo, lava, cacto, água na cabeça e cansaço.
    fn corpo(&mut self, chao: bool, andou: f64) {
        let vivo = !self.vida.morto; let j = self.jogador; let d = (j.andou - andou) as f32; if self.criativo { self.vida.ar = 300; return; }
        if j.correndo { self.vida.cansaco += 0.1 * d; } else if j.na_agua { self.vida.cansaco += 0.01 * d; } if chao && !j.no_chao && j.vel[1] > 0.0 { self.vida.cansaco += if j.correndo { 0.2 } else { 0.05 }; }
        if j.bateu > 0.0 {
            let p = BlockPos { x: floor_i32(j.pos[0]), y: floor_i32(j.pos[1] - 0.2), z: floor_i32(j.pos[2]) }; let b = self.mundo.bloco(p); let livra = 3.0 + f64::from(self.vida.tem(ef::SUPERSALTO)); if id(b) == ARADA && self.quebrado() < j.bateu - 0.5 { self.mundo.poe(p, e(TERRA, 0)); }
            let d = if id(b) == 884 && meta(b) & 8 != 0 { libm::floor(2.0 * j.bateu - 1.0) } else if j.amorte == 0.5 { libm::floor(j.bateu * 0.5 - livra + 1e-6) } else { libm::floor((j.bateu - livra + 1e-6) * j.amorte) }; if d >= 1.0 { self.toca_em(if d > 4.0 { "queda_grande" } else { "queda" }, j.pos, 0.6); self.machuca(d as f32, false, if id(b) == 884 { Causa::Espeto } else { Causa::Queda }); }
        }
        let c = j.caixa(); let (mut lava, mut fogo, mut cacto, mut baga, mut quente) = (false, false, false, false, j.no_chao && !j.agachado && id(self.mundo.bloco(BlockPos { x: floor_i32(j.pos[0]), y: floor_i32(j.pos[1] - 0.2), z: floor_i32(j.pos[2]) })) == 213); let mexe = (0..3).any(|i| (j.pos[i] - j.antes[i]).abs() >= 0.003); let a = [c[0] - 0.01, c[1], c[2] - 0.01].map(floor_i32); let b = [c[3] + 0.01, c[4], c[5] + 0.01].map(floor_i32);
        for y in a[1]..=b[1] { for z in a[2]..=b[2] { for x in a[0]..=b[0] { match id(self.mundo.bloco(BlockPos { x, y, z })) { LAVA | LAVA_CORRE => lava = true, FOGO => fogo = true, CACTO => { cacto = true; baga = false; } b @ 606 if meta(self.mundo.bloco(BlockPos { x, y, z })) > 0 && mexe => { let _ = b; baga |= !cacto; cacto = true; } 599 => quente = true, _ => {} } } } }
        let salvo = self.vida.tem(ef::SEM_FOGO) > 0; if lava && !salvo { self.machuca(4.0, true, Causa::Lava); self.queima_por(300); } else if fogo && !salvo { self.machuca(1.0, true, Causa::Fogo); self.queima_por(160); } else if quente && !salvo && !self.posse.armadura[3].encantado_com(GELADO) { self.machuca(1.0, true, Causa::Magma); } if cacto { self.machuca(1.0, true, if baga { Causa::Baga } else { Causa::Cacto }); }
        let cabeca = j.olho(1.0).map(floor_i32); let cabeca = BlockPos { x: cabeca[0], y: cabeca[1], z: cabeca[2] }; if j.na_agua || self.chove_em(cabeca) { self.vida.fogo = 0; } if self.dorme == 0 && self.mundo.carregado(cabeca) && self.mundo.reg.tapa(self.mundo.bloco(cabeca)) { self.machuca(1.0, false, Causa::Sufoca); } if j.pos[1] < -128.0 { self.machuca(4.0, false, Causa::Vazio); }
        let o = j.olho(1.0).map(floor_i32); let bolhas = matches!(id(self.mundo.bloco(BlockPos { x: o[0], y: o[1], z: o[2] })), BOLHAS | REDEMOINHO); let molhada = !bolhas && agua_id(id(self.mundo.bloco(BlockPos { x: o[0], y: o[1], z: o[2] })));
        { let qual = |m: &Mundo, p: [f64; 3]| match id(m.bloco(crate::bichos::bloco_em(p))) { BOLHAS => 1, REDEMOINHO => 2, _ => 0 }; let (a, b) = (qual(&self.mundo, j.antes), qual(&self.mundo, j.pos)); if b != 0 && a != b { self.toca_em(if b == 1 { "bolha_sobe" } else { "bolha_desce" }, j.pos, 0.7); } }
        self.vida.tick(molhada); if vivo { self.confere_morte(); }
    }
    /// Trata a morte uma vez só, de onde quer que ela tenha vindo.
    pub(crate) fn confere_morte(&mut self) { if !self.vida.morto || self.morreu { return; } self.morreu = true; if self.regra.liga(DIZ_MORTE) { let t = self.frase_da_morte(); self.chat.diz(crate::chat::BRANCO, t); } if !self.regra.liga(GUARDA) { self.morre(); } else { for i in self.posse.fecha() { self.joga(i); } self.jogador.correndo = false; } }
    fn morre(&mut self) { let mut v = self.posse.fecha(); v.extend(core::mem::replace(&mut self.posse.inv, [NADA; 36])); v.extend(core::mem::replace(&mut self.posse.armadura, [NADA; 4])); v.push(core::mem::take(&mut self.posse.segunda)); v.retain(|i| !i.encantado_com(SUMICO)); let q = self.jogador.pos.map(floor_i32); for i in v { self.espirra(BlockPos { x: q[0], y: q[1] + 1, z: q[2] }, i); } let n = (self.vida.nivel * 7).min(100); let q = self.jogador.pos; self.espalha_xp([q[0], q[1] + 0.5, q[2]], n); (self.vida.nivel, self.vida.xp) = (0, 0.0); self.jogador.correndo = false; }
    /// Não espera o tick: o lugar novo ainda vai ser gerado.
    pub(crate) fn espera_mundo(&mut self) { self.pronto = false; }
    pub fn renasce(&mut self) { self.morreu = false; self.vida = Vida { nivel: self.vida.nivel, xp: self.vida.xp, ..Vida::default() }; self.jogador = Jogador { yaw: self.jogador.yaw, ..Jogador::em(self.nascer) }; self.pronto = false; }
    /// O jogador quebra o bloco: solta o item, gasta a ferramenta e dá experiência.
    fn minera(&mut self, p: BlockPos, mao: usize) {
        let e = self.mundo.bloco(p); let (f, n, _) = self.ferramenta(mao); let colheu = itens::colhe(self.mundo.reg.de(e), (f, n));
        if !self.criativo { self.vida.cansaco += 0.005; if self.mundo.reg.de(e).dureza > 0.0 { self.gasta(mao, if f == Ferramenta::Espada { 2 } else { 1 }); } }
        let (seda, sorte) = (self.posse.inv[mao].nivel(SEDA) > 0, self.posse.inv[mao].nivel(FORTUNA)); if colheu && !self.criativo && !seda { let x = match id(e) { MIN_CARVAO | 535 => self.acaso(3), MIN_DIAMANTE | MIN_ESMERALDA | 541 | 542 => 3 + self.acaso(5), MIN_LAPIS | 540 | 153 => 2 + self.acaso(4), 544 => self.acaso(2), 52 => 15 + self.acaso(29), MIN_REDSTONE | 74 | 539 => 1 + self.acaso(5), _ => 0 }; self.espalha_xp([f64::from(p.x) + 0.5, f64::from(p.y) + 0.5, f64::from(p.z) + 0.5], x); }
        self.som_bloco(p, e, false); if self.criativo { self.tira(p); } else { self.arranca_com(p, (f, n), seda, sorte); }
        if id(e) == GELO && !seda && !self.criativo && self.mundo.bloco(p.mais([0, -1, 0])) != 0 { self.mundo.poe(p, 9 << 4); }
    }
    /// Tira o bloco e espalha o que ele solta.
    pub fn arranca(&mut self, p: BlockPos, f: (Ferramenta, u8)) { self.arranca_com(p, f, false, 0); }
    fn arranca_com(&mut self, p: BlockPos, f: (Ferramenta, u8), seda: bool, sorte: u8) { let e = self.mundo.bloco(p); let mut s = core::mem::replace(&mut self.sorte, XoroshiroRandom::new(0)); let v = crate::combate::queda(self.mundo.reg.de(e), e, f, (seda, sorte.into()), &mut |n| s.next_int() as u32 % n.max(1)); self.sorte = s; self.tira(p); if !self.regra.liga(SOLTA_BLOCO) { return; } for i in v { self.espirra(p, i); } }
    pub fn tira(&mut self, p: BlockPos) {
        let e = self.mundo.bloco(p); self.quebrados.push((p, e)); self.pedacos(p, e, 4);
        let forma = self.mundo.reg.de(e).forma; if forma == Forma::Porta { let q = p.mais([0, if e & 8 != 0 { -1 } else { 1 }, 0]); if id(self.mundo.bloco(q)) == id(e) { self.mundo.poe(q, 0); } }
        if forma == Forma::Cama { let d = DIR[[3, 4, 2, 5][(e & 3) as usize]]; let k = if e & 8 != 0 { -1 } else { 1 }; let q = p.mais([d[0] * k, 0, d[2] * k]); if id(self.mundo.bloco(q)) == id(e) { self.mundo.poe(q, 0); } }
        if id(e) == 34 { let q = p.mais(DIR[((e & 7) as usize ^ 1).min(5)]); if matches!(id(self.mundo.bloco(q)), 29 | 33) { self.arranca(q, (Ferramenta::Picareta, 4)); self.quebrados.pop(); } } if matches!(id(e), 29 | 33) && e & 8 != 0 { let q = p.mais(DIR[(e & 7).min(5) as usize]); if matches!(id(self.mundo.bloco(q)), 34) { self.mundo.poe(q, 0); } }
        self.recheio(p); if let Some(c) = self.posse.cont.remove(&(p.x, p.y, p.z)) { for i in c.v { self.espirra(p, i); } }
        if id(e) == ALTA { let q = p.mais([0, if e & 8 != 0 { -1 } else { 1 }, 0]); if id(self.mundo.bloco(q)) == ALTA { self.mundo.poe(q, 0); } }
        self.mundo.poe(p, if planta_do_mar(id(e)) { crate::blocos::e(AGUA, 0) } else { 0 }); if gerador::eh_tronco(e) || gerador::eh_folha(e) { self.murcha(p, if gerador::eh_tronco(e) { 6 } else { 1 }); }
    }
    /// Folhas ligadas a este lugar passam a conferir se ainda têm tronco.
    fn murcha(&mut self, p: BlockPos, passos: u8) { let mut v = Vec::new(); self.folhas(p, passos, &mut |q, b| { if gerador::eh_folha(b) && b & 4 == 0 { v.push(q); } false }); for q in v { if self.murchas.len() < 4096 && !self.murchas.contains(&q) { self.murchas.push(q); } } }
    /// Caminha de folha em folha a partir de `p`; para quando `f` responde verdadeiro.
    fn folhas(&self, p: BlockPos, passos: u8, f: &mut impl FnMut(BlockPos, Estado) -> bool) -> bool { let mut vistos = BTreeSet::from([p]); let mut agora = alloc::vec![p]; for _ in 0..passos { let mut prox = Vec::new(); for q in agora { for d in DIR { let a = q.mais(d); if !vistos.insert(a) { continue; } let b = self.mundo.bloco(a); if f(a, b) { return true; } if gerador::eh_folha(b) { prox.push(a); } } } agora = prox; } false }
    /// Come segurando o gatilho por 32 ticks.
    fn come(&mut self, mao: usize) -> bool {
        let i = self.posse.inv[mao]; if self.comendo == 0 && let (Some(b), Some((p, 1, _))) = (planta(i), self.alvo) && self.mundo.bloco(p.mais([0, 1, 0])) == 0 && self.apoio(p.mais([0, 1, 0]), b) { return false; } let uso = if i.id == 335 { Uso::Comida(0, 0.0) } else { self.posse.itens.uso(i) }; let (Uso::Comida(f, s), true) = (uso, (self.vida.fome < 20 || matches!(i.id, 322 | 432 | 454 | 335)) && !self.criativo && !(i.id == 432 && self.espera_perola > 0)) else { self.comendo = 0; return false };
        if self.comendo == 0 && let Some((p, _, _)) = self.alvo && self.abre_algo(p, true) { return true; }
        self.comendo += 1; if self.comendo % 4 == 0 && self.comendo > 6 { let q = self.jogador.olho(1.0); self.toca_em(if matches!(i.id, 335 | 454) { "bebe" } else { "come" }, q, 0.4); let d = direcao(self.jogador.yaw, self.jogador.pitch).map(f64::from); let i = self.posse.inv[mao]; self.migalhas(i, [q[0] + d[0] * 0.5, q[1] - 0.15 + d[1] * 0.5, q[2] + d[2] * 0.5], [d[0], 1.0, d[2]], 5); }
        if self.comendo >= match i.id { 455 => 16, 454 => 40, _ => 32 } { self.comendo = 0; self.vida.come(f, s); let q = self.jogador.olho(1.0); self.toca_em("arroto", q, 0.4); let resto = i.com(i.n - 1); self.posse.inv[mao] = match i.id { 282 | 413 | 436 | 456 => pilha(281, 0, 1), 335 => pilha(325, 0, 1), 454 => { if !resto.vazia() { let v = self.posse.guarda(pilha(374, 0, 1)); if !v.vazia() { self.joga(v); } resto } else { pilha(374, 0, 1) } } _ => resto };
            let sorte = self.acaso(10); let v = &mut self.vida; match i.id {
                367 if sorte < 8 => v.da(ef::FOME, 600, 0), 365 if sorte < 3 => v.da(ef::FOME, 600, 0), 375 => v.da(ef::VENENO, 100, 0), 394 if sorte < 6 => v.da(ef::VENENO, 100, 0), 349 if i.dano == 3 => { v.da(ef::VENENO, 1200, 1); v.da(ef::FOME, 300, 2); v.da(ef::NAUSEA, 300, 0); }
                322 => { v.da(ef::REGENERA, if i.dano == 1 { 400 } else { 100 }, 1); v.da(ef::ABSORVE, 2400, if i.dano == 1 { 3 } else { 0 }); if i.dano == 1 { v.da(ef::RESISTE, 6000, 0); v.da(ef::SEM_FOGO, 6000, 0); } } 454 => v.ef[ef::VENENO] = (0, 0), 335 => v.limpa(), 432 => { self.espera_perola = 20; self.fruta_coro(); } _ => {}
            }
        } true
    }
    /// A fruta do coro leva para um lugar qualquer por perto.
    fn fruta_coro(&mut self) { for _ in 0..16 { let q = self.jogador.pos; let p = BlockPos { x: floor_i32(q[0]) + self.acaso(17) as i32 - 8, y: (floor_i32(q[1]) + self.acaso(17) as i32 - 8).clamp(FUNDO + 1, TETO - 6), z: floor_i32(q[2]) + self.acaso(17) as i32 - 8 }; if !self.mundo.carregado(p) { continue; } let Some(y) = (0..16).map(|k| p.y - k).find(|y| *y > 0 && self.mundo.reg.solido(self.mundo.bloco(BlockPos { y: y - 1, ..p }))) else { continue }; let a = BlockPos { y, ..p }; if self.mundo.bloco(a) != 0 || self.mundo.bloco(a.mais([0, 1, 0])) != 0 { continue; } self.jogador.pos = [f64::from(a.x) + 0.5, f64::from(a.y), f64::from(a.z) + 0.5]; self.jogador.antes = self.jogador.pos; self.jogador.queda = 0.0; let q = self.jogador.pos; self.toca_em("teleporte", q, 0.8); return; } }
    /// Porta, bancada, fornalha, baú e cama. Com `so_ve` apenas diz se o bloco responde.
    fn abre_algo(&mut self, p: BlockPos, so_ve: bool) -> bool {
        let e = self.mundo.bloco(p); let forma = self.mundo.reg.de(e).forma; if self.jogador.agachado && !(self.posse.segunda.vazia() && self.posse.inv[self.mao_atual].vazia()) { return false; } if self.redstone_usa(p, e, so_ve) { return true; }
        if crate::fnaf::movel_de(e).is_some_and(|m| m.senta) { if self.ia.montado != 0 || self.mundo.bloco(p.mais([0, 1, 0])) != 0 { return false; } if !so_ve { self.senta_em(p); } return true; }
        if id(e) == crate::vigia::CAMERA && crate::fnaf::fnaf().is_some() { return so_ve || self.abre_vigia(Some(p)); }
        // colher as bagas sem quebrar a planta
        if id(e) == 889 || id(e) == 606 && meta(e) >= 2 { if so_ve { return true; } let (item, n) = if id(e) == 889 { (458, 1) } else { (457, meta(e) as u8 - 1 + self.acaso(2) as u8) }; self.mundo.poe(p, if id(e) == 889 { e & 15 | 888 << 4 } else { e & !15 | 1 }); self.toca("folha", p); self.solta_item([f64::from(p.x) + 0.5, f64::from(p.y) + 0.4, f64::from(p.z) + 0.5], [0.0, 0.1, 0.0], pilha(item, 0, n), 10); return true; }
        let vagas = tem_vagas(e); let madeira = !matches!(id(e), 71 | 167); let come = forma == Forma::Bolo && self.vida.fome < 20 && !self.criativo; if !(matches!(forma, Forma::Porta | Forma::Alcapao | Forma::Portao) && madeira || forma == Forma::Cama || come || vagas > 0 || matches!(id(e), BANCADA)) { return false; } if so_ve { return true; } let l = (p.x, p.y, p.z);
        match forma {
            Forma::Porta => { let q = if e & 8 != 0 { p.mais([0, -1, 0]) } else { p }; let b = self.mundo.bloco(q); if id(b) == id(e) { self.mundo.poe(q, b ^ 4); self.abre_som(p, b & 4 == 0); } } Forma::Alcapao => { self.mundo.poe(p, e ^ 4); self.abre_som(p, e & 4 == 0); }
            Forma::Portao => { let olha = ((floor_i32(f64::from(self.jogador.yaw) / 90.0 + 0.5)) & 3) as u16; let mut n = e ^ 4; if n & 4 != 0 && (n & 3) == olha ^ 2 { n = n & !3 | olha; } self.mundo.poe(p, n); self.abre_som(p, n & 4 != 0); }
            Forma::Bolo => { self.vida.come(2, 0.1); self.mundo.poe(p, if meta(e) >= 6 { 0 } else { e + 1 }); let q = self.jogador.olho(1.0); self.toca_em("come", q, 0.5); }
            Forma::Cama => self.deita(p),
            _ if id(e) == BANCADA => self.posse.abre(Janela::Bancada), _ => { if matches!(id(e), BAU | 146) { if self.mundo.reg.tapa(self.mundo.bloco(p.mais([0, 1, 0]))) { return true; } self.recheio(p); self.toca("bau_abre", p); } self.posse.abre(match vagas { 3 => Janela::Fornalha(l), 5 => Janela::Funil(l), 9 => Janela::Ejetor(l), _ => Janela::Bau(l) }); if id(e) == 146 { self.mundo.dados.insert(p, 1); self.mundo.toca(p, e); } }
        } true
    }
    /// A janela fechou: o baú com armadilha para de dar força e os comparadores conferem.
    pub fn fechou(&mut self, j: Janela) { if let Janela::Bau(l) | Janela::Ejetor(l) | Janela::Funil(l) | Janela::Fornalha(l) = j { let p = BlockPos { x: l.0, y: l.1, z: l.2 }; let b = self.mundo.bloco(p); if id(b) == 146 { self.mundo.dados.remove(&p); self.mundo.toca(p, b); } if matches!(id(b), BAU | 146) { self.toca("bau_fecha", p); } self.mexeu(p); } }
    /// Usa o que está na mão. Verdadeiro se algo aconteceu.
    fn usa(&mut self, mao: usize) -> bool {
        let i = self.posse.inv[mao]; let o = self.jogador.olho(1.0); let d = direcao(self.jogador.yaw, self.jogador.pitch).map(f64::from); if let Some(n) = self.bicho_mirado(o, d, 3.0) { return self.trata(n, mao); } if let Some((n, _)) = self.bote_mirado(o, d, 3.0) { return self.usa_bote(n); }
        if let Some((p, _, _)) = self.alvo && self.abre_algo(p, false) { return true; }
        if crate::bote::item(i.id).is_some() { return self.poe_bote(mao, o, d); }
        if i.id == crate::vigia::TABLET { return self.abre_vigia(None); } if matches!(i.id, 325..=327) { return self.balde(mao); }
        if i.id == 383 { let Some((p, f, _)) = self.alvo else { return false }; let q = if self.mundo.reg.solido(self.mundo.bloco(p)) { p.mais(DIR[f]) } else { p }; if usize::from(i.dano) >= crate::mobs::NOMES.len() && crate::fnaf::criatura(crate::bichos::Tipo(i.dano.min(255) as u8)).is_none() { return false; } self.atende_ovo(crate::bichos::Tipo(i.dano as u8), [f64::from(q.x) + 0.5, f64::from(q.y), f64::from(q.z) + 0.5], false); self.consome(mao); return true; }
        if i.id == NENUFAR { let Some((p, _, _)) = self.mundo.mira_em(o, d, 4.5, true) else { return false }; let q = p.mais([0, 1, 0]); if id(self.mundo.bloco(p)) != AGUA || self.mundo.bloco(q) != 0 { return false; } self.mundo.poe(q, e(NENUFAR, 0)); self.consome(mao); return true; }
        if i.id == 384 { self.consome(mao); let d = direcao(self.jogador.yaw, self.jogador.pitch - 20.0).map(f64::from); self.lanca([o[0], o[1] - 0.1, o[2]], d, 0.7, 1.0, 0.0, true, 384); self.toca_em("lanca", o, 0.5); return true; }
        if matches!(i.id, 332 | 344 | 368) { if i.id == 368 { if self.espera_perola > 0 { return false; } self.espera_perola = 20; } let v = d; self.consome(mao); self.lanca([o[0], o[1] - 0.1, o[2]], v, 1.5, 1.0, 0.0, true, i.id); self.toca_em("lanca", o, 0.5); return true; }
        let Some((p, f, h)) = self.alvo else { return false }; let b = self.mundo.bloco(p); let cima = p.mais([0, 1, 0]);
        let vago = self.mundo.bloco(cima) == 0; let machado = matches!(self.posse.itens.uso(i), Uso::Ferr(Ferramenta::Machado, ..)); let pa = matches!(self.posse.itens.uso(i), Uso::Ferr(Ferramenta::Pa, ..));
        match planta(i).map_or_else(|| self.posse.itens.uso(i), Uso::Coloca) {
            Uso::Enxada(_) if f != 0 && matches!(id(b), GRAMA | TERRA | 208) && vago => { self.mundo.poe(p, if b == e(TERRA, 1) { e(TERRA, 0) } else { e(ARADA, 0) }); self.som_bloco(p, e(CASCALHO, 0), true); self.gasta(mao, 1); true }
            _ if pa && f != 0 && matches!(id(b), GRAMA | TERRA) && vago => { self.mundo.poe(p, e(208, 0)); self.som_bloco(p, b, true); self.gasta(mao, 1); true }
            _ if machado && let Some(n) = descasca(b) => { self.mundo.poe(p, n); self.som_bloco(p, b, true); self.gasta(mao, 1); true }
            _ if matches!(i.id, 259 | 385) => { if id(b) == TNT { self.acende(p, 80); } else if id(b) == 599 { return false; } else { let q = p.mais(DIR[f]); if self.mundo.bloco(q) != 0 { return false; } self.mundo.poe(q, e(FOGO, 0)); } self.toca("isqueiro", p); if i.id == 259 { self.gasta(mao, 1); } else { self.consome(mao); } true }
            _ if i.id == 351 && i.dano == 15 => { if self.aduba(p) { self.consome(mao); true } else { false } }
            _ if id(b) == 118 && matches!(i.id, 325 | 326) => { let n = meta(b); let (n, vira) = match i.id { 326 if n < 3 => (3, pilha(325, 0, 1)), 325 if n == 3 => (0, pilha(326, 0, 1)), _ => return false }; self.mundo.poe(p, e(118, n)); if !self.criativo { self.posse.inv[mao].tira(1); if self.posse.inv[mao].vazia() { self.posse.inv[mao] = vira; } else { let r = self.posse.guarda(vira); self.joga(r); } } true }
            _ if id(b) == 140 && meta(b) == 0 && let Some(k) = crate::formas::VASO.iter().skip(1).position(|v| *v == e(if eh_bloco(i.id) { i.id } else { 0 }, i.dano)) => { self.mundo.poe(p, e(140, k as u16 + 1)); self.consome(mao); true }
            _ if id(b) == 120 && meta(b) & 4 == 0 && i.id == 381 => { self.mundo.poe(p, b | 4); self.consome(mao); true }
            Uso::Coloca(b) => { if self.mundo.reg.de(b).nome.is_empty() { return false; } if self.mundo.reg.de(b).forma == Forma::Cama { return self.poe_cama(p, f, mao, b); } let antes = self.mundo.avisos.len(); if self.coloca(p, f, h, b) { if let Some((q, _)) = self.mundo.avisos.get(antes).copied() { self.som_bloco(q, b, true); if matches!(id(b), 86 | 91) { self.golem(q); } } self.consome(mao); true } else { false } }
            _ => false,
        }
    }
    fn poe_cama(&mut self, alvo: BlockPos, f: usize, mao: usize, cama: Estado) -> bool {
        let p = if self.mundo.reg.cede(self.mundo.bloco(alvo)) { alvo } else { alvo.mais(DIR[f]) }; let k = ((floor_i32(f64::from(self.jogador.yaw) / 90.0 + 0.5)) & 3) as u16; let q = p.mais(DIR[[3, 4, 2, 5][k as usize]]); let m = &self.mundo;
        if [p, q].iter().any(|p| !m.reg.cede(m.bloco(*p)) || !m.reg.tapa(m.bloco(p.mais([0, -1, 0])))) { return false; } self.mundo.poe(p, e(id(cama), k)); self.mundo.poe(q, e(id(cama), k | 8)); self.som_bloco(p, e(TABUAS, 0), true); self.consome(mao); true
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
            match id(m.bloco(aqui)) { BOLHAS => s.vel[1] = (s.vel[1] + 0.06).min(0.7), REDEMOINHO => s.vel[1] = (s.vel[1] - 0.03).max(-0.3), i if agua_id(i) => s.vel[1] = (s.vel[1] + 0.02).min(0.06), LAVA | LAVA_CORRE | FOGO => { s.i = NADA; continue; } _ => s.vel[1] -= 0.04 }
            let d = s.vel; let (r, chao) = move_caixa(m, &mut s.pos, 0.25, 0.25, d, 0.0, false); for i in 0..3 { if r[i] != d[i] { s.vel[i] = 0.0; } } let a = if chao { 0.6 * 0.98 } else { 0.98 }; s.vel = [s.vel[0] * a, s.vel[1] * 0.98, s.vel[2] * a];
            if s.idade >= 6000 || s.pos[1] < -128.0 { s.i = NADA; }
            if s.idade % 25 == 0 { let (i, pos) = (s.i, s.pos); let max = self.posse.itens.max(i); if let Some(o) = (0..k).find(|o| v[*o].i.igual(i) && v[*o].i.n + i.n <= max && (0..3).all(|e| (v[*o].pos[e] - pos[e]).abs() < 0.6)) { v[o].i.n += i.n; v[k].i = NADA; continue; } }
            let s = &mut v[k]; if s.espera == 0 && !self.vida.morto && !s.i.vazia() && s.pos[0] > j[0] - 1.0 && s.pos[0] < j[3] + 1.0 && s.pos[2] > j[2] - 1.0 && s.pos[2] < j[5] + 1.0 && s.pos[1] > j[1] - 0.6 && s.pos[1] < j[4] + 0.5 { let n = s.i.n; s.i = self.posse.guarda(s.i); if s.i.n != n || s.i.vazia() { let q = s.pos; self.toca_em("pega", q, 0.2); if let Some(p) = self.sons.last_mut() { p.tom *= 1.6; } } }
        }
        v.retain(|s| !s.i.vazia()); v.append(&mut self.soltos); self.soltos = v;
    }
    /// Muda vira árvore; quatro juntas de abeto, selva ou carvalho escuro viram a grande.
    pub fn cresce(&mut self, p: BlockPos, b: Estado) {
        let especie = if id(b) == MUDA { meta(b) & 7 } else { 8 }; let igual = |m: &Mundo, q: BlockPos| { let a = m.bloco(q); id(a) == id(b) && (id(b) == MUDA_CEREJA || meta(a) & 7 == especie) }; let sorte = self.acaso(10);
        let quina = matches!(especie, 1 | 3 | 5).then(|| [(0, 0), (-1, 0), (0, -1), (-1, -1)].into_iter().map(|(x, z)| p.mais([x, 0, z])).find(|q| [(0, 0), (1, 0), (0, 1), (1, 1)].iter().all(|(x, z)| igual(&self.mundo, q.mais([*x, 0, *z]))))).flatten();
        let (p, tipo) = match (especie, quina) { (1, Some(q)) => (q, gerador::ABETO_GIGANTE), (3, Some(q)) => (q, gerador::SELVA_GIGANTE), (5, Some(q)) => (q, gerador::ESCURO), (5, None) => return, (1, _) => (p, gerador::ABETO), (2, _) => (p, gerador::BETULA), (3, _) => (p, gerador::DA_SELVA), (4, _) => (p, gerador::ACACIA), (8, _) => (p, gerador::CEREJEIRA), _ => (p, if sorte == 0 { gerador::CARVALHO_GRANDE } else { gerador::CARVALHO }) };
        if (1..6).any(|y| { let a = self.mundo.bloco(p.mais([0, y, 0])); a != 0 && !gerador::eh_folha(a) }) { return; } for (x, z) in [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter().take(if quina.is_some() { 4 } else { 1 }) { self.mundo.poe(p.mais([x, 0, z]), 0); }
        let mut s = core::mem::replace(&mut self.sorte, XoroshiroRandom::new(0)); gerador::planta(&mut self.mundo, p.x, p.y, p.z, tipo, &mut s); self.sorte = s;
    }
    /// Três sorteios por seção a cada tick, como na 1.12.2: plantas crescem, grama se espalha, folha sem tronco cai.
    fn natureza(&mut self) {
        let (cx, cz) = self.chunk_atual(); let r = self.raio.min(4); let mut v = Vec::new();
        for z in cz - r..=cz + r { for x in cx - r..=cx + r { let n = self.mundo.chunk(x, z).filter(|c| c.iluminado).map_or(0, |c| c.s.len()); for y in 0..n { if self.mundo.chunk(x, z).is_none_or(|c| c.s[y].cheios == 0) { continue; } for _ in 0..self.regra.0[CRESCE].min(64) { let k = self.sorte.next_int(); let p = BlockPos { x: x * 16 + (k & 15), y: y as i32 * 16 + FUNDO + (k >> 4 & 15), z: z * 16 + (k >> 8 & 15) }; let b = self.mundo.bloco(p); if matches!(id(b), TRIGO | MUDA | MUDA_CEREJA | GRAMA | ARADA | CANA | CACTO | 141 | 142 | 207 | 606 | 104 | 105 | 115 | 106 | 110 | 74 | ALGA) { v.push((p, b)); } } } } }
        for (p, b) in v {
            let cima = p.mais([0, 1, 0]); let luz = |m: &Mundo, p| { let l = m.luz(p); (l >> 4).max(l & 15) };
            match id(b) {
                TRIGO | 141 | 142 | 104 | 105 if meta(b) < 7 && luz(&self.mundo, p) >= 9 => { let n = self.fertil(p); if self.acaso(n) == 0 { self.mundo.poe(p, b + 1); } }
                207 if meta(b) < 3 && luz(&self.mundo, p) >= 9 => { let n = self.fertil(p); if self.acaso(3) > 0 && self.acaso(n) == 0 { self.mundo.poe(p, b + 1); } } 606 if meta(b) < 3 && luz(&self.mundo, p) >= 9 => if self.acaso(5) == 0 { self.mundo.poe(p, b + 1); }, 115 if meta(b) < 3 => if self.acaso(10) == 0 { self.mundo.poe(p, b + 1); },
                i @ (104 | 105) if meta(b) == 7 && self.acaso(8) == 0 => { let fruta = if i == 104 { ABOBORA } else { MELANCIA }; if DIR[2..].iter().any(|d| id(self.mundo.bloco(p.mais(*d))) == fruta) { continue; } let d = 2 + self.acaso(4) as usize; let q = p.mais(DIR[d]); if self.mundo.bloco(q) == 0 && matches!(id(self.mundo.bloco(q.mais([0, -1, 0]))), GRAMA | TERRA | ARADA) { self.mundo.poe(q, e(fruta, 0)); } }
                106 if self.acaso(4) == 0 => { let q = p.mais([0, -1, 0]); if self.mundo.bloco(q) == 0 && meta(b) != 0 { self.mundo.poe(q, b); } } 110 => if self.mundo.reg.opaco(self.mundo.bloco(cima)) >= 3 { self.mundo.poe(p, e(TERRA, 0)); }, 74 => { self.mundo.poe(p, e(MIN_REDSTONE, 0)); }
                ALGA => if meta(b) < 15 && self.mundo.bloco(cima) == e(AGUA, 0) && self.acaso(100) < 14 { self.mundo.poe(cima, b + 1); },
                MUDA | MUDA_CEREJA if luz(&self.mundo, p) >= 9 && self.acaso(7) == 0 => if b & 8 == 0 { self.mundo.poe(p, b | 8); } else { self.cresce(p, b); },
                GRAMA => if self.mundo.reg.opaco(self.mundo.bloco(cima)) >= 3 { self.mundo.poe(p, e(TERRA, 0)); } else if luz(&self.mundo, cima) >= 9 { for _ in 0..4 { let q = p.mais([self.acaso(3) as i32 - 1, self.acaso(5) as i32 - 3, self.acaso(3) as i32 - 1]); let a = q.mais([0, 1, 0]); if self.mundo.bloco(q) == e(TERRA, 0) && luz(&self.mundo, a) >= 4 && self.mundo.reg.opaco(self.mundo.bloco(a)) < 3 { self.mundo.poe(q, e(GRAMA, 0)); } } },
                ARADA => { let mut agua = false; for y in 0..2 { for z in -4..=4 { for x in -4..=4 { agua |= agua_id(id(self.mundo.bloco(p.mais([x, y, z])))); } } } if agua || self.chove_em(cima) { self.mundo.poe(p, e(ARADA, 7)); } else if meta(b) > 0 { self.mundo.poe(p, b - 1); } else if !matches!(id(self.mundo.bloco(cima)), TRIGO | 141 | 142 | 104 | 105 | 207) { self.mundo.poe(p, e(TERRA, 0)); } }
                CANA | CACTO if self.mundo.bloco(cima) == 0 && (1..3).any(|y| id(self.mundo.bloco(p.mais([0, -y, 0]))) != id(b)) => if meta(b) == 15 { self.mundo.poe(p, e(id(b), 0)); self.mundo.poe(cima, e(id(b), 0)); } else { self.mundo.poe(p, b + 1); },
                _ => {}
            }
        }
    }
    /// Uma chance em quantas de a plantação crescer: conta a terra arada em volta, e cai pela metade com a mesma planta ao lado em cruz.
    fn fertil(&self, p: BlockPos) -> u32 {
        let m = &self.mundo; let mut v = 1.0f32; for z in -1..=1 { for x in -1..=1 { let b = m.bloco(p.mais([x, -1, z])); if id(b) == ARADA { let k = if meta(b) > 0 { 3.0 } else { 1.0 }; v += if x == 0 && z == 0 { k } else { k / 4.0 }; } } }
        let eu = id(m.bloco(p)); let em = |x, z| id(m.bloco(p.mais([x, 0, z]))) == eu; let (we, ns) = (em(-1, 0) || em(1, 0), em(0, -1) || em(0, 1)); if we && ns || em(-1, -1) || em(1, -1) || em(-1, 1) || em(1, 1) { v /= 2.0; } (25.0 / v) as u32 + 1
    }
    /// Há um tronco a até 6 passos, andando por folhas.
    fn tem_tronco(&self, p: BlockPos) -> bool { self.folhas(p, 6, &mut |q, b| gerador::eh_tronco(b) || !self.mundo.carregado(q)) }
    /// Coloca um bloco na face mirada, virado como no Minecraft.
    pub fn coloca(&mut self, alvo: BlockPos, f: usize, h: [f64; 3], novo: Estado) -> bool {
        if novo == 0 { return false; }
        let (m, velho) = (&self.mundo, self.mundo.bloco(alvo)); let fr = h[1] - f64::from(alvo.y);
        if m.reg.de(novo).forma == Forma::Laje && id(velho) == id(novo) && (velho ^ novo) & 7 == 0 && (f == 1 && velho & 8 == 0 || f == 0 && velho & 8 != 0) { let cheio = match id(novo) { LAJE => e(LAJE_DUPLA, novo & 7), LAJE_MADEIRA => e(TABUAS, novo & 7), _ => m.reg.de(novo).base }; return self.mundo.poe(alvo, cheio); }
        // num bloco que passa da célula, o novo vai para onde o olhar tocou
        let p = if m.reg.cede(velho) { alvo } else if crate::fnaf::largo(velho) { let q: [i32; 3] = core::array::from_fn(|i| floor_i32(h[i] + f64::from(DIR[f][i]) * 0.01)); BlockPos { x: q[0], y: q[1], z: q[2] } } else { alvo.mais(DIR[f]) }; if !(FUNDO..TETO).contains(&p.y) || !m.reg.cede(m.bloco(p)) { return false; }
        let frente = ((floor_i32(f64::from(self.jogador.yaw) / 90.0 + 0.5)) & 3) as usize; // 0 sul, 1 oeste, 2 norte, 3 leste
        if planta_do_mar(id(novo)) { let p = if m.reg.cede(velho) { alvo } else { alvo.mais(DIR[f]) }; if let Some(k) = PEPINOS.iter().position(|v| *v == id(velho)) && id(novo) == PEPINOS[0] { return k < 3 && self.mundo.poe(alvo, e(PEPINOS[k + 1], 0)); } if m.bloco(p) != e(AGUA, 0) || !self.apoio(p, novo) { return false; } let k = self.acaso(12) as u16; return self.mundo.poe(p, if id(novo) == ALGA { e(ALGA, k) } else { novo }); }
        let olhando = if self.jogador.pitch > 45.0 { 0 } else if self.jogador.pitch < -45.0 { 1 } else { [3, 4, 2, 5][frente] }; let seis = (olhando ^ 1) as u16; let tras = frente as u16 ^ 2; let segura = |g: usize| m.reg.firme(m.bloco(p.mais(DIR[g])), g ^ 1);
        let alto = f == 0 || f > 1 && fr > 0.5; let firme = |d: [i32; 3]| m.reg.tapa(m.bloco(p.mais(d)));
        let n = match m.reg.de(novo).forma {
            Forma::Escada => (novo & !7) | [2, 1, 3, 0][frente] | if alto { 4 } else { 0 }, Forma::Laje => novo & !8 | if alto { 8 } else { 0 },
            Forma::Tocha => { let v = match f { 1 if segura(0) || matches!(m.reg.de(m.bloco(p.mais([0, -1, 0]))).forma, Forma::Cerca | Forma::Muro) => 5, 2 if firme([0, 0, 1]) => 4, 3 if firme([0, 0, -1]) => 3, 4 if firme([1, 0, 0]) => 2, 5 if firme([-1, 0, 0]) => 1, _ => return false }; novo & !15 | v }
            Forma::EscadaMao => if f > 1 && firme(DIR[f ^ 1]) { novo & !15 | f as u16 } else { return false },
            Forma::Bau => novo & !15 | [2, 5, 3, 4][frente], Forma::Porta => { if !firme([0, -1, 0]) || !m.reg.cede(m.bloco(p.mais([0, 1, 0]))) { return false; } novo & !15 | [1, 2, 3, 0][frente] }
            Forma::Cruz if id(novo) == ALTA => { if !matches!(id(m.bloco(p.mais([0, -1, 0]))), GRAMA | TERRA) || !m.reg.cede(m.bloco(p.mais([0, 1, 0]))) { return false; } novo & !8 }
            Forma::Espeto if pontudo(id(novo)) => { let v = if f == 0 { [novo & !15, novo & !15 | 8] } else { [novo & !15 | 8, novo & !15] }; let Some(n) = v.into_iter().find(|n| self.apoio(p, *n)) else { return false }; grossura(m, p, n) }
            Forma::Espeto => { let n = apontando(id(novo), f); if !self.apoio(p, n) { return false; } n }
            Forma::Vinha if id(novo) == 896 && f == 1 => { if !segura(0) { return false; } e(897, 0) } Forma::Vinha if id(novo) != 106 && f == 0 => { if !segura(1) { return false; } novo & !15 }
            Forma::Gota => { if !self.apoio(p, novo) { return false; } novo & !15 | tras } Forma::Azaleia | Forma::Esporo => { if !self.apoio(p, novo) { return false; } novo }
            Forma::Cruz | Forma::Plantacao => { if !self.apoio(p, novo) { return false; } novo } Forma::Cacto | Forma::Camada | Forma::Chao => { if !self.apoio(p, novo) { return false; } novo }
            Forma::Alcapao => if f > 1 { novo & !15 | f as u16 - 2 | if fr > 0.5 { 8 } else { 0 } } else { novo & !15 | [0, 3, 1, 2][frente] | if f == 0 { 8 } else { 0 } }, Forma::Portao => novo & !15 | frente as u16,
            Forma::Botao => { if !segura(f ^ 1) { return false; } novo & !15 | [0, 5, 4, 3, 2, 1][f] } Forma::Alavanca => { if !segura(f ^ 1) { return false; } novo & !15 | match f { 0 => if frente % 2 == 0 { 7 } else { 0 }, 1 => if frente % 2 == 0 { 5 } else { 6 }, _ => [0, 0, 4, 3, 2, 1][f] } }
            Forma::Rele => { if !self.apoio(p, novo) { return false; } novo & !15 | tras } Forma::Pistao => novo & !15 | seis, Forma::Haste => novo & !15 | f as u16, Forma::Corrente => novo & !15 | [0, 0, 8, 8, 4, 4][f], Forma::Funil => novo & !15 | if f < 2 { 0 } else { f as u16 ^ 1 }, Forma::Bigorna => novo & !15 | (frente as u16 + 1) & 3, Forma::Moldura => novo & !15 | tras,
            Forma::Gancho => { if f < 2 || !segura(f ^ 1) { return false; } novo & !15 | [0, 0, 2, 0, 1, 3][f] } Forma::Vinha => { if f < 2 || !segura(f ^ 1) { return false; } novo & !15 | [0, 0, 1, 4, 8, 2][f] } Forma::Lampiao => if f == 0 { novo & !15 | 1 } else if self.apoio(p, novo & !15) { novo & !15 } else { return false },
            Forma::Placa | Forma::Fio | Forma::Trilho | Forma::Tapete => { if !self.apoio(p, novo) { return false; } novo }
            Forma::Cubo => match id(novo) { i if m.reg.de(novo).pilar => e(i, [0, 0, 8, 8, 4, 4][f]), 23 | 158 => novo & !15 | seis, 218 => novo & !15 | olhando as u16, i if m.reg.de(novo).frente != NENHUMA => e(i, if i == 586 { 1 } else { [2, 5, 3, 4][frente] }), 235..=250 => novo & !15 | tras, QUARTZO if meta(novo) == 2 => e(QUARTZO, [2, 2, 4, 4, 3, 3][f]), FOLHAS | FOLHAS2 | CEREJA_FOLHAS | 767..=773 => novo | 4, TRONCO | TRONCO2 | CEREJA_TRONCO | FENO | BASALTO | OSSO => novo & !12 | [0, 0, 8, 8, 4, 4][f], FORNALHA => novo & !15 | [2, 5, 3, 4][frente], ABOBORA | ABOBORA_ACESA => novo & !15 | [2, 3, 0, 1][frente], _ => novo }, Forma::Outra => novo & !15 | tras, _ => novo,
        };
        let c = self.jogador.caixa(); let mut bate = false;
        if m.reg.solido(n) { m.reg.medidas(n, true, &|d| m.bloco(p.mais(d)), &mut |a, b| { let k = |i: usize, v: i16| f64::from([p.x, p.y, p.z][i]) + f64::from(v) / 16.0; bate |= (0..3).all(|i| k(i, a[i]) < c[i + 3] - 1e-6 && k(i, b[i]) > c[i] + 1e-6); }); }
        if bate { return false; }
        let dobra = if m.reg.de(n).forma == Forma::Porta { let d = [3, 4, 2, 5][frente]; let (dir, esq) = ([4, 2, 5, 3][frente], [5, 3, 4, 2][frente]); let conta = |g: usize| [0, 1].iter().filter(|y| m.reg.tapa(m.bloco(p.mais([DIR[g][0], **y, DIR[g][2]])))).count(); let tem = |g: usize| [0, 1].iter().any(|y| id(m.bloco(p.mais([DIR[g][0], *y, DIR[g][2]]))) == id(n)); let (i, j) = (conta(esq), conta(dir)); let (a, b) = (tem(esq), tem(dir)); let q = [h[0] - f64::from(p.x), h[2] - f64::from(p.z)]; let batida = match d { 4 => q[1] < 0.5, 5 => q[1] > 0.5, 2 => q[0] > 0.5, _ => q[0] < 0.5 }; if (!a || b) && j <= i { if b && !a || j < i { false } else { batida } } else { true } } else { false };
        self.mundo.poe(p, n); if self.mundo.reg.de(n).forma == Forma::Porta { self.mundo.poe(p.mais([0, 1, 0]), e(id(n), 8 | u16::from(dobra))); } if self.mundo.reg.de(n).forma == Forma::Trilho { self.trilho(p, true); } if matches!(id(n), 151 | 178) { self.pede(p, 1, 0); } if id(n) == ALTA { self.mundo.poe(p.mais([0, 1, 0]), n | 8); } true
    }
    /// O bloco pode ficar neste lugar.
    pub fn apoio(&self, p: BlockPos, b: Estado) -> bool {
        let m = &self.mundo; let a = m.bloco(p.mais([0, -1, 0]));
        let presa = |d: usize| { let v = m.bloco(p.mais(DIR[d])); m.reg.firme(v, d ^ 1) || id(v) == 36 };
        match m.reg.de(b).forma { Forma::Porta => return if b & 8 != 0 { id(a) == id(b) } else { m.reg.firme(a, 1) }, Forma::Fio | Forma::Rele | Forma::Placa | Forma::Trilho => return presa(0) || matches!(id(a), LUMINOSA | 154) || m.reg.de(b).forma == Forma::Placa && m.reg.de(a).forma == Forma::Cerca, Forma::Tapete | Forma::Bolo => return a != 0, Forma::Lampiao => return if b & 1 != 0 { m.bloco(p.mais([0, 1, 0])) != 0 } else { m.reg.solido(a) }, Forma::Gancho => return presa([2, 5, 3, 4][(meta(b) & 3) as usize]), Forma::Botao | Forma::Alavanca => return presa([1, 4, 5, 2, 3, 0, 0, 1][(meta(b) & 7) as usize]), Forma::Vinha => return m.bloco(p.mais([0, 1, 0])) >> 4 == 106 || [(1, 3), (2, 4), (4, 2), (8, 5)].iter().any(|(k, d)| b & k != 0 && m.reg.firme(m.bloco(p.mais(DIR[*d])), d ^ 1)) || meta(b) == 0 && presa(1), Forma::Tocha => { let d = [0, 4, 5, 2, 3, 0][(meta(b) as usize).min(5)]; return presa(d) || d == 0 && matches!(m.reg.de(a).forma, Forma::Cerca | Forma::Muro); } _ => {} }
        let teto = || { let v = m.bloco(p.mais([0, 1, 0])); m.reg.firme(v, 0) }; let igual = |d: i32| id(m.bloco(p.mais([0, d, 0]))) == id(b);
        match id(b) {
            i @ (739..=753 | 755..=757) => { let abaixo = matches!(id(a), ALGA | ALGA_PE); match i { ALGA | ALGA_PE if abaixo => true, GRAMA_MAR_ALTA if b & 8 != 0 => id(a) == i, _ => m.reg.firme(a, 1) && id(a) != 213 && (i != GRAMA_MAR_ALTA || id(m.bloco(p.mais([0, 1, 0]))) == i) } }
            884 | 885 | 603 => { let sobe = b & 8 != 0; let d = if sobe { -1 } else { 1 }; let v = m.bloco(p.mais([0, d, 0])); (id(b) != 603 || !sobe) && (if sobe { m.reg.firme(v, 1) } else { teto() } || id(v) == id(b) && v & 8 == b & 8) }
            898 | 899 | 543 | 556 | 611 => presa(aponta(b) ^ 1), 888 | 889 => teto() || matches!(id(m.bloco(p.mais([0, 1, 0]))), 888 | 889), 891 | 893 => teto(), 897 => presa(0), 886 | 887 => matches!(id(a), GRAMA | TERRA | ARADA | ARGILA | 523 | 561), 894 | 895 => igual(-1) || matches!(id(a), GRAMA | TERRA | ARADA | ARGILA | 523 | 561 | 895),
            141 | 142 | 104 | 105 | 207 => id(a) == ARADA, 115 => matches!(id(a), AREIA_ALMAS | 557), 606 => matches!(id(a), GRAMA | TERRA | ARADA), 607..=610 => matches!(id(a), GRAMA | TERRA | ARADA | 559 | 560 | 110 | 557),
            830 | 831 => matches!(id(a), GRAMA | TERRA | AREIA | BARRO | TERRACOTA), CAPIM | DENTE | FLOR | MUDA | MUDA_CEREJA | PETALAS | 823..=829 => matches!(id(a), GRAMA | TERRA | ARADA | 523 | 561), ALTA => if b & 8 != 0 { id(a) == ALTA } else { matches!(id(a), GRAMA | TERRA) && id(m.bloco(p.mais([0, 1, 0]))) == ALTA }, NENUFAR => matches!(id(a), AGUA | GELO), TRIGO => id(a) == ARADA, ARBUSTO => matches!(id(a), AREIA | BARRO | TERRACOTA | TERRA), COG_MARROM | COG_VERMELHO | NEVE => m.reg.firme(a, 1) || gerador::eh_folha(a),
            CANA => id(a) == CANA || matches!(id(a), GRAMA | TERRA | AREIA) && DIR[2..].iter().any(|d| agua_id(id(m.bloco(p.mais([d[0], -1, d[2]]))))), CACTO => matches!(id(a), CACTO | AREIA) && DIR[2..].iter().all(|d| !m.reg.solido(m.bloco(p.mais(*d)))),
            ESCADA_MAO => m.reg.tapa(m.bloco(p.mais(DIR[(meta(b) as usize ^ 1).min(5)]))),
            _ => true,
        }
    }
    /// Consequências das trocas de bloco: planta sem chão cai, areia desce, água corre.
    /// Repete até ninguém mais mudar, com um teto por tick.
    fn vizinhanca(&mut self) {
        let mut resta = 6000; let mut visto: BTreeSet<BlockPos> = BTreeSet::new();
        while resta > 0 && !(self.mundo.avisos.is_empty() && self.mundo.toques.is_empty()) {
            let mut quem: Vec<BlockPos> = Vec::new(); visto.clear(); let mut junta = |q: BlockPos| if visto.insert(q) { quem.push(q); };
            for (p, velho) in core::mem::take(&mut self.mundo.avisos) {
                let novo = self.mundo.bloco(p); self.observa(p); if novo != 0 { junta(p); } let forca = crate::formas::emite(velho) || crate::formas::emite(novo) || self.mundo.reg.conduz(velho) != self.mundo.reg.conduz(novo);
                for d in DIR { let q = p.mais(d); junta(q); if forca && self.mundo.reg.conduz(self.mundo.bloco(q)) { for d in DIR { junta(q.mais(d)); } } } if forca { for y in [-1, 1] { for d in &DIR[2..] { junta(p.mais([d[0], y, d[2]])); } } junta(p.mais([0, -2, 0])); }
                if tem_vagas(novo) > 0 && matches!(id(novo), 154 | 23 | 158) && id(velho) != id(novo) { self.contem(p); }
            }
            for p in core::mem::take(&mut self.mundo.toques) { for d in DIR { let q = p.mais(d); junta(q); if self.mundo.reg.conduz(self.mundo.bloco(q)) { for d in DIR { junta(q.mais(d)); } } } }
            for q in quem {
                resta -= 1; let b = self.mundo.bloco(q); if b == 0 || !self.mundo.carregado(q) { continue; }
                match id(b) { AREIA | CASCALHO | 122 | 145 => self.pede(q, 2, 0), AGUA | AGUA_CORRE | LAVA | LAVA_CORRE => self.liquido_avisa(q, b), 739..=758 | 813..=817 | 213 | AREIA_ALMAS => if self.mar_avisa(q, b) { continue; }, FOGO => { self.pede(q, 30, 0); continue; } 151 | 178 => { self.pede(q, 20, 0); continue; } _ => {} }
                if !self.apoio(q, b) { self.arranca(q, (Ferramenta::Picareta, 4)); self.quebrados.pop(); continue; }
                // estalactites e trepadeiras mudam de grossura conforme o que vem depois
                if pontudo(id(b)) { let n = grossura(&self.mundo, q, b); if n != b { self.mundo.poe(q, n); } continue; } if matches!(id(b), 888 | 889) { let n = b & !1 | u16::from(matches!(id(self.mundo.bloco(q.mais([0, -1, 0]))), 888 | 889)); if n != b { self.mundo.poe(q, n); } continue; }
                self.redstone_avisa(q, b); if self.mundo.reg.de(b).forma == Forma::Trilho { self.trilho(q, false); }
            }
        }
    }
    /// Força do céu de 0,2 (noite) a 1 e cor do céu.
    pub fn ceu(&self, parcial: f32) -> (f32, u32) {
        let a = ((self.tempo as f32 + parcial) / 24000.0 - 0.25) * core::f32::consts::TAU; let k = (libm::cosf(a) * 2.0 + 0.5).clamp(0.0, 1.0); let (chuva, trovao) = self.clima.quanto(parcial);
        let mut c = [16, 8, 0].map(|s| (0x78A7FFu32 >> s & 255) as f32 * k); for (q, claro) in [(chuva, 0.6), (trovao, 0.2)] { if q > 0.0 { let cinza = (c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11) * claro; c = c.map(|v| v * (1.0 - q * 0.75) + cinza * q * 0.75); } } let k = k * (1.0 - chuva * 5.0 / 16.0) * (1.0 - trovao * 5.0 / 16.0);
        if self.clima.clarao > 0 { let f = 0.45; c = [c[0] * (1.0 - f) + 204.0 * f, c[1] * (1.0 - f) + 204.0 * f, c[2] * (1.0 - f) + 255.0 * f]; } let c = c.map(|v| v as u32); (0.2 + 0.8 * k, 0xFF00_0000 | c[0] << 16 | c[1] << 8 | c[2])
    }
    /// Tudo menos os blocos: jogador, criaturas, baús e a lista das regiões que têm arquivo próprio.
    pub fn texto_sem_blocos(&self) -> String {
        let j = &self.jogador; let mut s = format!("semente {}\ngerador 3\nmarca {}\njogador {} {} {} {} {}\ntempo {}\ncriativo {}\n", self.mundo.semente, self.marca, j.pos[0], j.pos[1], j.pos[2], j.yaw, j.pitch, self.tempo, u8::from(self.criativo));
        if j.voando { s += "voando\n"; } let v = &self.vida; s += &format!("vida {} {} {} {} {} {}\nnascer {} {} {}\nmochila{}\narmadura{}\n", v.vida, v.fome, v.sat, v.nivel, v.xp, u8::from(v.morto), self.nascer[0], self.nascer[1], self.nascer[2], itens::escreve(&self.posse.inv), itens::escreve(&self.posse.armadura));
        s += &format!("regras {} {} {}\n", self.dificuldade, self.feitos, self.dias); for b in self.bichos.iter().filter(|b| b.vida > 0.0).take(400) { s += "bicho "; s += &b.texto(); s.push('\n'); } for b in &self.sem_corpo { s += &format!("bicho {b}\n"); } if !self.murchas.is_empty() { s += "murchas"; for p in &self.murchas { s += &format!(" {} {} {}", p.x, p.y, p.z); } s.push('\n'); } s += "povoados"; for (x, z) in &self.povoados { s += &format!(" {x} {z}"); } s.push('\n');
        if !self.posse.segunda.vazia() { s += &format!("segunda{}\n", itens::escreve(&[self.posse.segunda])); } for (k, (p, i)) in &self.agenda.v { s += &format!("agenda {} {} {} {} {i} {}\n", k.0.saturating_sub(self.tempo_total), p.x, p.y, p.z, k.1); } if !self.mundo.dados.is_empty() { s += "dados"; for (p, v) in &self.mundo.dados { s += &format!(" {} {} {} {v}", p.x, p.y, p.z); } s.push('\n'); }
        s += &format!("trapacas {}\n", u8::from(self.trapacas)); s += &self.regra.texto(); s += &self.texto_dos_botes(); for c in &self.caindo { s += &format!("caindo {} {} {} {}\n", c.pos[0], c.pos[1], c.pos[2], c.e); }
        for ((x, y, z), c) in &self.posse.cont { s += &format!("cont {x} {y} {z} {} {} {} {} {}{}\n", c.v.len(), c.queima, c.total, c.assa, c.xp, itens::escreve(&c.v)); }
        let c = &self.clima; s += &format!("clima {} {} {} {}\nacordado {}\n", u8::from(c.chove), u8::from(c.troveja), c.falta[0], c.falta[1], self.acordado); if self.vida.ef.iter().any(|v| v.0 > 0) { s += "efeitos"; for (n, v) in self.vida.ef.iter().enumerate() { if v.0 > 0 { s += &format!(" {n} {} {}", v.0, v.1); } } s.push('\n'); s += &format!("dourados {}\n", self.vida.escudo); } if !self.orbes.is_empty() { s += "orbes"; for o in &self.orbes { s += &format!(" {} {} {} {}", o.pos[0], o.pos[1], o.pos[2], o.valor); } s.push('\n'); }
        if !self.mundo.gravadas.is_empty() { s += "regioes"; for (x, z) in &self.mundo.gravadas { s += &format!(" {x} {z}"); } s.push('\n'); } s
    }
    /// Os blocos mudados de um chunk. Quem está sendo empurrado é salvo já no destino.
    fn linha_de_blocos(&self, (x, z): (&i32, &i32), m: &alloc::collections::BTreeMap<u32, Estado>, s: &mut String) { s.push_str(&format!("d {x} {z}")); for (p, e) in m { let mut e = *e; if id(e) == 36 { e = self.moveis.iter().find(|q| (q.p.x >> 4, q.p.z >> 4) == (*x, *z) && chave(q.p.x, q.p.y, q.p.z) == *p).map_or(0, |q| q.e); } s.push_str(&format!(" {p:x}:{e:x}")); } s.push('\n'); }
    /// O mundo inteiro num texto só.
    pub fn texto_salvo(&self) -> String { let mut s = self.texto_sem_blocos(); for ((x, z), m) in &self.mundo.mudancas { self.linha_de_blocos((x, z), m, &mut s); } s }
    /// Só os blocos de uma região de 8x8 chunks, com a marca do mundo a que pertence.
    pub fn texto_regiao(&self, (rx, rz): (i32, i32)) -> String { let mut s = format!("regiao {} {rx} {rz}\n", self.marca); for x in rx * 8..rx * 8 + 8 { for ((_, z), m) in self.mundo.mudancas.range((x, rz * 8)..(x, rz * 8 + 8)) { self.linha_de_blocos((&x, z), m, &mut s); } } s }
    /// Falso se o texto é de outro mundo ou está estragado.
    pub fn le_regiao(&mut self, r: (i32, i32), t: &str) -> bool { let mut l = t.lines(); if l.next() != Some(&format!("regiao {} {} {}", self.marca, r.0, r.1)) { return false; } l.all(|l| l.split_once(' ').is_some_and(|(k, l)| matches!(k, "c" | "d") && self.le_blocos(l.split(' '), k == "c").is_some())) }
    /// `antigo`: a altura contava do zero, quando o mundo não tinha nada abaixo dele.
    fn le_blocos<'a>(&mut self, mut p: impl Iterator<Item = &'a str>, antigo: bool) -> Option<()> { let k = (p.next()?.parse().ok()?, p.next()?.parse().ok()?); let m = self.mundo.mudancas.entry(k).or_default(); for v in p { let (a, b) = v.split_once(':')?; m.insert(u32::from_str_radix(a, 16).ok()? + if antigo { chave(0, 0, 0) } else { 0 }, u16::from_str_radix(b, 16).ok()?); } Some(())
    }
    pub fn abre(t: &str) -> Option<Self> {
        let mut l = t.lines(); let mut g = Self::novo(l.next()?.strip_prefix("semente ")?.parse().ok()?); let (novo, comeco) = (["\ngerador 2\n", "\ngerador 3\n"].iter().any(|v| t.contains(v)), g.jogador);
        for l in l {
            let mut p = l.split(' '); let nome = p.next()?;
            match nome {
                "jogador" => { let v: Vec<f64> = p.filter_map(|v| v.parse().ok()).filter(|v: &f64| v.is_finite()).collect(); if let [x, y, z, a, b] = v[..] && x.abs() < 3e7 && z.abs() < 3e7 && (-64.0..512.0).contains(&y) { g.jogador = Jogador::em([x, y, z]); g.jogador.olha((a as f32, b as f32)); g.pronto = false; } }
                "voando" => g.jogador.voando = g.criativo, "tempo" => g.tempo = p.next()?.parse::<u32>().ok()? % 24000, "criativo" => g.criativo = p.next()? == "1",
                "c" | "d" => { let x: i32 = l.split(' ').nth(1)?.parse().ok()?; let z: i32 = l.split(' ').nth(2)?.parse().ok()?; g.mundo.sujas.insert((x >> 3, z >> 3)); g.le_blocos(p, nome == "c")?; }
                "marca" => g.marca = p.next()?.parse().ok()?, "regioes" => { let v: Vec<i32> = p.filter_map(|v| v.parse().ok()).collect(); g.mundo.gravadas.extend(v.chunks_exact(2).map(|v| (v[0], v[1]))); }
                "vida" => { let v: Vec<f32> = p.filter_map(|v| v.parse().ok()).filter(|v: &f32| v.is_finite()).collect(); if let [a, b, c, n, x, m] = v[..] { g.vida = Vida { vida: a.clamp(0.0, 20.0), fome: b.clamp(0.0, 20.0) as i32, sat: c.clamp(0.0, 20.0), nivel: n.clamp(0.0, 30000.0) as u32, xp: x.clamp(0.0, 1.0), morto: m == 1.0, ..Vida::default() }; g.morreu = g.vida.morto; } }
                "regras" => { let v: Vec<u32> = p.filter_map(|v| v.parse().ok()).collect(); if let [a, b, c] = v[..] { g.dificuldade = a.min(3) as u8; g.feitos = b; g.dias = c; } }
                "bicho" => { let r = l.strip_prefix("bicho ").unwrap_or(""); match Bicho::le(p) { Some(b) => g.bichos.push(b), None if r.split(' ').next().and_then(|v| v.parse::<u8>().ok()).is_some_and(|t| t >= 8) && g.sem_corpo.len() < 400 => g.sem_corpo.push(r.into()), None => {} } } "povoados" => { let v: Vec<i32> = p.filter_map(|v| v.parse().ok()).collect(); g.povoados.extend(v.chunks_exact(2).map(|v| (v[0], v[1]))); }
                "nascer" => { let v: Vec<f64> = p.filter_map(|v| v.parse().ok()).filter(|v: &f64| v.is_finite() && v.abs() < 3e7).collect(); if let [x, y, z] = v[..] { g.nascer = [x, y, z]; } }
                "murchas" => { let v: Vec<i32> = p.filter_map(|v| v.parse().ok()).collect(); g.murchas.extend(v.chunks_exact(3).take(4096).map(|v| BlockPos { x: v[0], y: v[1], z: v[2] })); }
                "segunda" => { let mut v = [NADA]; itens::le(&mut v, p); g.posse.segunda = v[0]; } "caindo" => { let v: Vec<f64> = p.filter_map(|v| v.parse().ok()).filter(|v: &f64| v.is_finite() && v.abs() < 3e7).collect(); if let [x, y, z, b] = v[..] { g.caindo.push(Caindo { pos: [x, y, z], antes: [x, y, z], vel: 0.0, e: b as Estado }); } }
                "agenda" => { let v: Vec<i32> = p.filter_map(|v| v.parse().ok()).collect(); if let [t, x, y, z, i, pr] = v[..] { g.agenda.pede(0, BlockPos { x, y, z }, i as u16, t.clamp(1, 1200) as u32, pr as i8); } } "dados" => { let v: Vec<i32> = p.filter_map(|v| v.parse().ok()).collect(); for v in v.chunks_exact(4) { g.mundo.dados.insert(BlockPos { x: v[0], y: v[1], z: v[2] }, v[3] as u8); } }
                "clima" => { let v: Vec<u32> = p.filter_map(|v| v.parse().ok()).collect(); if let [a, b, x, y] = v[..] { let k = |l| if l { [1.0; 2] } else { [0.0; 2] }; g.clima = crate::clima::Clima { chove: a == 1, troveja: b == 1, falta: [x.min(200_000), y.min(200_000)], chuva: k(a == 1), trovao: k(b == 1), ..Default::default() }; } }
                "acordado" => g.acordado = p.next()?.parse().ok()?, "efeitos" => { let v: Vec<i32> = p.filter_map(|v| v.parse().ok()).collect(); for v in v.chunks_exact(3) { if (0..ef::TODOS as i32).contains(&v[0]) { g.vida.ef[v[0] as usize] = (v[1].max(0), v[2].clamp(0, 9) as u8); } } } "dourados" => g.vida.escudo = p.next()?.parse::<f32>().ok()?.clamp(0.0, 40.0),
                "orbes" => { let v: Vec<f64> = p.filter_map(|v| v.parse().ok()).filter(|v: &f64| v.is_finite() && v.abs() < 3e7).collect(); for v in v.chunks_exact(4).take(200) { let q = [v[0], v[1], v[2]]; g.orbes.push(crate::clima::Orbe { pos: q, antes: q, vel: [0.0; 3], valor: v[3].clamp(1.0, 60000.0) as u16, idade: 0 }); } }
                "mochila" => itens::le(&mut g.posse.inv, p), "armadura" => itens::le(&mut g.posse.armadura, p),
                "trapacas" => g.trapacas = p.next()? == "1", "regra" => { let n = p.next()?; g.regra.le(n, p.next()?.parse().ok()?); }
                "bote" => g.le_bote(p)?,
                "cont" => { let mut n = || p.next()?.parse::<i32>().ok(); let l = (n()?, n()?, n()?); let t = n()?; if !matches!(t, 3 | 5 | 9 | 27) { return None; } let k = [n()?, n()?, n()?].map(|v| v.clamp(0, 65535) as u16); let xp: f32 = p.next()?.parse().ok()?; let mut c = Cont { v: alloc::vec![NADA; t as usize], queima: k[0], total: k[1], assa: k[2], xp }; itens::le(&mut c.v, p); g.posse.cont.insert(l, c); }
                _ => {}
            }
        }
        // mundo salvo antes do relevo novo: as construções ficam, mas o jogador volta para um chão que existe
        if !novo { g.jogador = comeco; g.nascer = comeco.pos; g.povoados.clear(); } Some(g)
    }
}
fn nome_som(s: Som) -> &'static str { ["pedra", "madeira", "cascalho", "grama", "areia", "la", "pedra", "metal", "neve"][s as usize] }
/// Tronco sem casca, com o mesmo eixo.
fn descasca(b: Estado) -> Option<Estado> { let m = meta(b) & 12; Some(match id(b) { TRONCO => e(576 + (meta(b) & 3), m), TRONCO2 => e(580 + (meta(b) & 1), m), CEREJA_TRONCO => e(582, m), 572 | 573 => e(id(b) + 11, m), 574 => e(585, m), 763 | 774 => e(id(b) + 2, m), 778 => e(781, m), _ => return None }) }
pub fn textura_racha(v: f32) -> u16 { tex::RACHA_0 + (v * 10.0).clamp(0.0, 9.0) as u16 }
#[cfg(test)]
pub mod testes {
    use super::*; use crate::mundo::Chunk; use alloc::boxed::Box;
    pub fn plano() -> Jogo { let mut g = Jogo::novo(1); for z in -3..=3 { for x in -3..=3 { let mut c = Box::new(Chunk::novo(x, z)); for y in 0..4 { for k in 0..256 { c.poe(k & 15, y, k >> 4, e(PEDRA, 0)); } } g.mundo.recebe(c); } } for z in -2..=2 { for x in -2..=2 { g.mundo.ilumina(x, z); } } g.jogador = Jogador::em([0.5, 4.0, 0.5]); g }
    pub fn p(x: i32, y: i32, z: i32) -> BlockPos { BlockPos { x, y, z } }
    pub fn passa(g: &mut Jogo, n: u32) { for _ in 0..n { g.tick(&Comandos::default(), 0); } }
    /// Sala de monstros: a gaiola fica no meio, o baú ganha o recheio uma vez só e continua vazio depois de esvaziado e salvo.
    #[test]
    fn bau_da_sala_enche_uma_vez() {
        let mut j = Jogo::novo(77); j.nascem = false; j.raio = 3; j.jogador.pos = [-522.5, 9.0, -948.5]; while j.carrega() {} let (cx, cz) = j.chunk_atual(); let g = (-2..=2).flat_map(|z| (-2..=2).map(move |x| (cx + x, cz + z))).filter_map(|(x, z)| j.mundo.chunk(x, z)?.gaiolas.first().copied()).next().unwrap(); assert_eq!(id(j.mundo.bloco(BlockPos { x: g[0], y: g[1], z: g[2] })), 52);
        let b = (-4..=4).flat_map(|z| (-4..=4).map(move |x| BlockPos { x: g[0] + x, y: g[1], z: g[2] + z })).find(|p| id(j.mundo.bloco(*p)) == BAU).unwrap(); let l = (b.x, b.y, b.z);
        j.recheio(b); let c = j.posse.cont.get_mut(&l).unwrap(); assert!(c.v.iter().filter(|i| !i.vazia()).count() >= 3); for i in &mut c.v { *i = crate::itens::NADA; } j.recheio(b); assert!(j.posse.cont[&l].v.iter().all(|i| i.vazia()));
        let mut h = Jogo::abre(&j.texto_salvo()).unwrap(); h.raio = 3; while h.carrega() {} h.recheio(b); assert!(h.posse.cont.get(&l).is_none_or(|c| c.v.iter().all(|i| i.vazia())));
    }
    #[test]
    fn dois_toques_no_pulo_ligam_e_desligam_o_voo() {
        let toca = |g: &mut Jogo, v: &[bool]| for p in v { g.tick(&Comandos { pular: *p, ..Comandos::default() }, 0); }; let mut g = plano(); passa(&mut g, 20); toca(&mut g, &[true, false, true, false]); assert!(!g.jogador.voando, "na sobrevivência não voa");
        g.criativo = true; passa(&mut g, 30); toca(&mut g, &[true, false]); passa(&mut g, 12); toca(&mut g, &[true, false]); assert!(!g.jogador.voando, "devagar demais"); passa(&mut g, 30); toca(&mut g, &[true, false, true]); assert!(g.jogador.voando); toca(&mut g, &[true; 20]); let alto = g.jogador.pos[1]; assert!(alto > 8.0, "{alto}");
        passa(&mut g, 10); let y = g.jogador.pos[1]; passa(&mut g, 40); assert!((g.jogador.pos[1] - y).abs() < 0.05, "parado no ar"); assert!(Jogo::abre(&g.texto_salvo()).unwrap().jogador.voando);
        toca(&mut g, &[true, false, true, false]); assert!(!g.jogador.voando); passa(&mut g, 60); assert!(g.jogador.no_chao); passa(&mut g, 10); toca(&mut g, &[true, false, true]); assert!(g.jogador.voando); g.jogador.agachado = true; passa(&mut g, 40); assert!(!g.jogador.voando, "tocar o chão desliga");
    }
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
        g.mundo.poe(p(3, 3, 5), e(AGUA, 0)); g.jogador.olha((0.0, 0.0)); let velho = g.texto_salvo().replace("gerador 3\n", ""); let h = Jogo::abre(&velho).unwrap(); assert_eq!(h.jogador.pos, h.nascer, "mundo do relevo antigo volta ao começo"); assert_eq!(h.mundo.mudancas, g.mundo.mudancas);
    }
    #[test] #[ignore]
    fn medidas_do_carregamento() {
        use crate::{malha::{Perto, Saida}, mundo::{FUNDO, SECOES}}; let t = std::time::Instant::now; for s in [360i64, 972_370] { let mut g = Jogo::novo(s); g.raio(8); let (mut a, mut b, mut c, mut d, mut n, mut m, mut v) = (0.0, 0.0, 0.0, 0.0, 0, 0, 0); let r = 7;
            for z in -r..=r { for x in -r..=r { let i = t(); let q = g.ger.gera(x, z); a += i.elapsed().as_secs_f64(); let i = t(); g.mundo.recebe(q); b += i.elapsed().as_secs_f64(); n += 1; } }
            let mut l = 0; let mut e = 0.0; for z in 1 - r..r { for x in 1 - r..r { let i = t(); g.mundo.ilumina(x, z); e += i.elapsed().as_secs_f64(); l += 1; } }
            let (mut p, mut o) = (Perto::novo(), Saida::default()); for z in 2 - r..r - 1 { for x in 2 - r..r - 1 { for y in 0..SECOES as i32 { let i = t(); if !p.copia(&g.mundo, x, y, z) { continue; } c += i.elapsed().as_secs_f64(); let i = t(); p.passagens(&g.mundo.reg); p.monta(&g.mundo.reg, BlockPos { x: x * 16, y: y * 16 + FUNDO, z: z * 16 }, &mut o); d += i.elapsed().as_secs_f64(); m += 1; v += o.solido.len() + o.recorte.len() + o.miolo.len() + o.agua.len(); } } }
            let k = |s: f64, n: i32| s * 1e6 / f64::from(n); std::eprintln!("semente {s}: gera {:.0} us, recebe {:.0}, ilumina {:.0} por chunk; copia {:.0}, monta {:.0} por secao, {} secoes por chunk, {} vertices", k(a, n), k(b, n), k(e, l), k(c, m), k(d, m), m / ((2 * r - 3) * (2 * r - 3)), v); }
    }
    /// `LUGAR="semente x y z"` escolhe onde; sem ela, mar, floresta e neve.
    #[test] #[ignore]
    fn medidas_do_tick() {
        let l: Vec<[i64; 4]> = match std::env::var("LUGAR") { Ok(t) => std::vec![core::array::from_fn(|i| t.split(' ').nth(i).unwrap().parse().unwrap())], _ => std::vec![[972_370, 240, 66, 296], [360, -688, 90, 656], [360, 1544, 80, -184]] };
        for [s, x, y, z] in l { let mut g = Jogo::novo(s); g.criativo = true; g.jogador.pos = [x as f64, y as f64, z as f64]; g.raio(6); while g.carrega() {} passa(&mut g, 200); let t = std::time::Instant::now(); let mut pior = 0u128; for _ in 0..1000 { let i = std::time::Instant::now(); passa(&mut g, 1); pior = pior.max(i.elapsed().as_micros()); } std::println!("{s} {x} {z}: {} us por tick, pior {pior}, {} bichos", t.elapsed().as_micros() / 1000, g.bichos.len()); }
    }
    #[test]
    fn carrega_o_mundo_e_o_jogador_pisa_no_chao() {
        let mut g = Jogo::novo(360); g.raio(3); let mut n = 0; while g.carrega() { n += 1; assert!(n < 2000); // trava contra laço sem fim: cada chunk leva PARTES passos
         }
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
        assert!(mira(&mut g, p(3, 3, 3), pilha(355, 14, 1))); assert_eq!((g.mundo.bloco(p(3, 4, 3)), g.mundo.bloco(p(3, 4, 4))), (e(CAMA, 0), e(CAMA, 8))); g.tira(p(3, 4, 4)); assert_eq!(g.mundo.bloco(p(3, 4, 3)), 0);
        g.mundo.poe(p(4, 4, 4), e(BANCADA, 0)); assert!(mira(&mut g, p(4, 4, 4), NADA)); assert_eq!(g.posse.janela, Some(Janela::Bancada)); g.posse.fecha();
        g.jogador = Jogador::em([-10.5, 4.0, -10.5]); g.jogador.pitch = 90.0; g.mundo.poe(p(-11, 3, -11), e(AGUA, 0)); g.posse.inv[0] = pilha(325, 0, 1); assert!(g.balde(0)); assert_eq!((g.posse.inv[0].id, g.mundo.bloco(p(-11, 3, -11))), (326, 0)); assert!(g.balde(0)); assert_eq!(g.posse.inv[0].id, 325);
        g.mundo.poe(p(-20, 3, 0), e(GRAMA, 0)); g.mundo.poe(p(-20, 4, 0), e(MUDA, 2)); g.cresce(p(-20, 4, 0), e(MUDA, 2)); assert_eq!(id(g.mundo.bloco(p(-20, 6, 0))), TRONCO); assert!(g.tem_tronco(p(-19, 7, 0)) && !g.tem_tronco(p(-19, 20, 0)));
    }
    #[test]
    fn areia_cai_tocha_solta_e_salvar_volta() {
        let mut g = plano(); g.mundo.poe(p(3, 9, 3), e(AREIA, 0)); g.mundo.poe(p(5, 4, 5), e(PEDRA, 0)); assert!(g.coloca(p(5, 4, 5), 5, [6.0, 4.5, 5.5], e(TOCHA, 5))); passa(&mut g, 40); assert_eq!((g.mundo.bloco(p(3, 4, 3)), g.mundo.bloco(p(3, 9, 3)), g.mundo.bloco(p(6, 4, 5))), (e(AREIA, 0), 0, e(TOCHA, 1)));
        g.tira(p(5, 4, 5)); passa(&mut g, 2); assert_eq!(g.mundo.bloco(p(6, 4, 5)), 0);
        let h = Jogo::abre(&g.texto_salvo()).unwrap(); assert_eq!((&h.mundo.mudancas, h.jogador.pos, h.tempo), (&g.mundo.mudancas, g.jogador.pos, g.tempo)); assert!(Jogo::abre("lixo").is_none() && Jogo::abre("semente 1\nc 0 0 zz:1").is_none());
    }
    #[test]
    fn corrida_e_campo_de_visao_suaves() {
        let mut g = plano(); let anda = |v: f32| Comandos { mover: [0.0, v], ..Default::default() }; passa(&mut g, 5); g.quer_correr = true; for _ in 0..20 { g.tick(&anda(0.0), 0); } assert!(!g.jogador.correndo && g.campo(1.0) == 1.0, "parado não muda o campo de visão");
        let mut maior = 0.0f32; let mut antes = g.campo(0.0); for _ in 0..30 { g.tick(&anda(1.0), 0); assert_eq!(g.campo(0.0), antes); antes = g.campo(1.0); maior = maior.max(g.fov[1] - g.fov[0]); } assert!(g.jogador.correndo && (g.campo(1.0) - 1.15).abs() < 1e-3); assert!(maior <= 0.0751, "nunca salta: {maior}");
        for _ in 0..30 { g.tick(&anda(0.0), 0); } assert!(!g.jogador.correndo && (g.campo(1.0) - 1.0).abs() < 1e-3); g.tick(&anda(1.0), 0); assert!(!g.jogador.correndo, "parou, tem que apertar de novo");
    }
    #[test]
    fn arco_puxa_em_tres_quadros_aproxima_e_atira() {
        let mut g = plano(); passa(&mut g, 3); g.posse.inv[0] = pilha(261, 0, 1); let puxa = Comandos { usar: true, ..Default::default() }; g.tick(&puxa, 0); assert_eq!(g.quadro_arco(), None, "sem flecha não puxa"); g.posse.inv[9] = pilha(262, 0, 2); g.tick(&Comandos::default(), 0);
        let mut quadros = Vec::new(); for _ in 0..30 { g.tick(&puxa, 0); let q = g.quadro_arco().unwrap(); if quadros.last() != Some(&q) { quadros.push(q); } } assert_eq!(quadros, [tex::ARCO_0, tex::ARCO_1, tex::ARCO_2]); assert!((g.campo(1.0) - 0.85).abs() < 1e-3, "{}", g.campo(1.0));
        g.tick(&Comandos::default(), 0); assert_eq!((g.flechas.len(), g.posse.inv[9].n, g.quadro_arco()), (1, 1, None)); assert!(g.flechas[0].critica && g.sons.iter().any(|s| s.nome == "arco")); for _ in 0..20 { g.tick(&Comandos::default(), 0); } assert!((g.campo(1.0) - 1.0).abs() < 1e-3);
        // com o arco na mão esquerda funciona igual
        g.posse.inv[0] = NADA; g.posse.segunda = pilha(261, 0, 1); for _ in 0..25 { g.tick(&puxa, 0); } assert!(g.esquerda && g.quadro_arco().is_some()); g.tick(&Comandos::default(), 0); assert_eq!(g.posse.inv[9], NADA); assert_eq!(g.posse.segunda, pilha(261, 2 - 1, 1));
    }
    #[test]
    fn segunda_mao_troca_coloca_e_salva() {
        let mut g = plano(); passa(&mut g, 3); g.posse.inv[2] = pilha(50, 0, 5); g.troca_maos(2); assert_eq!((g.posse.inv[2], g.posse.segunda), (NADA, pilha(50, 0, 5))); g.posse.inv[2] = pilha(270, 0, 1); g.jogador.pitch = 60.0; passa(&mut g, 1); g.tick(&Comandos { usar: true, ..Default::default() }, 2); assert_eq!((g.posse.inv[2], g.posse.segunda.n), (pilha(270, 0, 1), 4), "picareta numa mão, tocha na outra"); let h = Jogo::abre(&g.texto_salvo()).unwrap(); assert_eq!(h.posse.segunda, g.posse.segunda);
    }
    #[test]
    fn todo_bloco_do_catalogo_pode_ser_colocado_e_tirado() {
        let mut g = plano(); g.criativo = true; g.jogador.pos = [30.5, 4.0, 30.5]; passa(&mut g, 2); let r = Registro::novo(); g.posse.abre_criativo(&r); g.posse.troca_aba(crate::criativo::BUSCA); let itens: Vec<Pilha> = g.posse.cat.itens().to_vec(); g.posse.fecha(); let mut n = 0; assert!(itens.len() > 700, "{}", itens.len());
        for i in itens {
            if !matches!(i.id, 0..256 | 500..) { assert_ne!(g.posse.itens.textura(i), tex::BRANCO, "{i:?} sem desenho"); } if crate::modelo::plano(&r, i) { assert_ne!(crate::modelo::figura(&r, &g.posse.itens, i).0, tex::BRANCO, "{i:?}"); }
            let Uso::Coloca(b) = g.posse.itens.uso(i) else { continue }; let chao = match id(b) { TRIGO | 141 | 142 | 207 | 104 | 105 => e(ARADA, 7), 115 => e(AREIA_ALMAS, 0), CACTO | CANA | ARBUSTO => e(AREIA, 0), _ => e(GRAMA, 0) }; g.mundo.poe(p(0, 3, 0), chao); if id(b) == CANA { g.mundo.poe(p(1, 3, 0), e(AGUA, 0)); }
            for q in [p(0, 4, 0), p(0, 5, 0), p(1, 4, 0)] { g.mundo.poe(q, 0); } if planta_do_mar(id(b)) { g.mundo.poe(p(0, 4, 0), e(AGUA, 0)); } let lado = matches!(id(b), 65 | 106 | 131 | NENUFAR); if lado { if id(b) == NENUFAR { continue; } g.mundo.poe(p(0, 4, 1), e(PEDRA, 0)); }
            let preso = matches!(id(b), 888 | 891 | 892 | 893 | 603); if preso { g.mundo.poe(p(0, 5, 0), e(PEDRA, 0)); }
            let ok = if g.mundo.reg.de(b).forma == Forma::Cama { true } else if preso { g.coloca(p(0, 5, 0), 0, [0.5, 5.0, 0.5], b) } else if lado { g.coloca(p(0, 4, 1), 2, [0.5, 4.5, 1.0], b) } else { g.coloca(p(0, 3, 0), 1, [0.5, 4.0, 0.5], b) }; assert!(ok, "{i:?} {}", g.posse.itens.nome(i, &r)); if g.mundo.reg.de(b).forma != Forma::Cama { passa(&mut g, 1); assert_ne!(g.mundo.bloco(p(0, 4, 0)), 0, "{i:?} {} caiu", g.posse.itens.nome(i, &r)); }
            g.mundo.poe(p(0, 4, 0), 0); if lado { g.mundo.poe(p(0, 4, 1), 0); } if id(b) == CANA { g.mundo.poe(p(1, 3, 0), e(GRAMA, 0)); } g.pavios.clear(); passa(&mut g, 1); g.soltos.clear(); n += 1;
        } assert!(n > 450, "{n}");
    }
}
