//! Comportamento dos mobs do pacote: metas por prioridade com travas, como no Java, combate entre criaturas, doma, montaria e quem nasce onde.
use crate::{vida::Causa, bichos::*, fnaf, blocos::*, itens::{Pilha, p as pilha}, jogador::move_caixa, jogo::{Comandos, Jogo}, mat4::{Mat4, direcao, escala, gira, move_por, vezes}, mobs::{self, Anima, C, Dados, ESCALA_PAREDE, Especie, Fase, MONTAVEL, Meta, NAO_QUEIMA, NC, QUEIMA_NO_SOL}, mundo::BlockPos, tex};
use alloc::{format, string::String, vec::Vec};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Alvo { #[default] Nada, Jogador, Bicho(u32) }
/// O que só os mobs do pacote usam.
/// O nado da lula do Java: um empurrão quando os tentáculos fecham e o corpo deitado na direção em que vai. Os pares são o tick de antes e o de agora.
#[derive(Clone, Copy, Debug, Default)]
pub struct Lula { tempo: f32, ritmo: f32, rumo: [f64; 3], forca: f64, giro: f32, pub tenta: [f32; 2], pub deita: [f32; 2], pub roda: [f32; 2] }
#[derive(Clone, Debug, Default)]
pub struct Extra {
    pub id: u32, pub var: u8, pub clima: u8, /// Tamanho do slime: 1, 2 ou 4
    pub tam: u8, pub dono: bool, pub senta: bool, pub bravo: u32, pub alvo: Alvo, /// Quem machucou por último e há quantos ticks
    pub por: Alvo, pub por_t: u32, ativas: u128, pub destino: Option<[f64; 3]>, pub acao: Acao, pub acao_t: u32, olha_t: u32, recarga: u32, rajada: u32, seco: u32, /// Quanto o cavalo já confia, de 0 a 100
    pub calma: u8, salta: bool, sem_ver: u32, pub picou: u32, some: bool, /// Bote em que está sentada
    pub bote: u32, /// Quanto andou desde o último som de passo
    pub passo: f32, pub lula: Lula,
}
impl Extra { pub fn filho(&self, o: &Self) -> Self { Self { var: self.var, clima: self.clima, dono: self.dono && o.dono, ..Self::default() } } }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Acao { #[default] Nada, Senta, Dorme, Finge, Coaxa, Ruge, Fareja, Cava, Conjura, Mira, Enrola, Come, /// Dos animatrônicos: no colo do jogador e rastejando num duto
    Susto, Duto }
#[derive(Clone, Copy, Debug)]
pub struct Visto { id: u32, tipo: Tipo, pos: [f64; 3], tam: (f64, f64), fam: u64, bebe: bool, dono: bool }
pub struct Golpe { pub em: u32, pub dano: f32, pub de: [f64; 3], pub quem: u32, pub forca: f64, pub sobe: f64 }
/// O que os mobs dividem entre si em cada tick.
#[derive(Default)]
pub struct Central { vistos: Vec<Visto>, pub golpes: Vec<Golpe>, ultimo: u32, pub montado: u32, pub cmd: Comandos, /// Quem bateu no jogador e em quem ele bateu, para os lobos
    agressor: (u32, u32), vitima: (u32, u32), pub desmonta: bool, /// Cadeira em que o jogador está; `montado` fica em `BANCO`
    banco: Option<BlockPos>, /// Animatrônico agarrado no jogador
    no_colo: u32 }
/// Número de montaria de quem está sentado num bloco.
pub const BANCO: u32 = u32::MAX; pub const BOTE: u32 = u32::MAX - 1;
const fn igual(a: &str, b: &str) -> bool { let (a, b) = (a.as_bytes(), b.as_bytes()); if a.len() != b.len() { return false; } let mut i = 0; while i < a.len() { if a[i] != b[i] { return false; } i += 1; } true }
/// Número de um mob pelo nome do Java, resolvido na compilação.
pub const fn mob(n: &str) -> Tipo { let mut i = 0; while i < mobs::NOMES.len() { if igual(mobs::NOMES[i], n) { return Tipo(i as u8); } i += 1; } panic!("mob que não existe") }
macro_rules! nomeia { ($($c:ident = $n:literal),* $(,)?) => { $(pub const $c: Tipo = mob($n);)* } }
nomeia! { RESSECADO_ZUMBI = "husk", MOLUSCO = "squid", MOLUSCO_BRILHA = "glow_squid", ALLAY = "allay", TATU = "armadillo", AXOLOTE = "axolotl", MORCEGO = "bat", ABELHA = "bee", BLAZE = "blaze", ATOLADO = "bogged", BRISA = "breeze", CAMELO = "camel", GATO = "cat", ARANHA_CAV = "cave_spider", GOLEM_COBRE = "copper_golem", RANGENTE = "creaking", GOLFINHO = "dolphin", BURRO = "donkey", AFOGADO = "drowned", ENDERMAN = "enderman", ENDERMITE = "endermite", INVOCADOR = "evoker", RAPOSA = "fox", SAPO = "frog", GHAST = "ghast", CABRA = "goat", GUARDIAO = "guardian", GHAST_FELIZ = "happy_ghast", HOGLIN = "hoglin", CAVALO = "horse", GOLEM_FERRO = "iron_golem", LHAMA = "llama", MAGMA = "magma_cube", VACOGUMELO = "mooshroom", MULA = "mule", JAGUATIRICA = "ocelot", PANDA = "panda", RESSECADO = "parched", PAPAGAIO = "parrot", FANTASMA = "phantom", PIGLIN = "piglin", PIGLIN_BRUTO = "piglin_brute", SAQUEADOR = "pillager", URSO = "polar_bear", BAIACU = "pufferfish", COELHO = "rabbit", DEVASTADOR = "ravager", SHULKER = "shulker", TRACA = "silverfish", SLIME = "slime", FAREJADOR = "sniffer", BONECO_NEVE = "snow_golem", ERRANTE = "stray", CAMINHANTE = "strider", CUBO_ENXOFRE = "sulfur_cube", TARTARUGA = "turtle", VEX = "vex", ALDEAO = "villager", VINDICADOR = "vindicator", GUARDA = "warden", BRUXA = "witch", ESQ_WITHER = "wither_skeleton", LOBO = "wolf", ZOGLIN = "zoglin", CAVALO_ZUMBI = "zombie_horse", CAVALO_ESQ = "skeleton_horse", ALDEAO_ZUMBI = "zombie_villager", PIGLIN_ZUMBI = "zombified_piglin", GIRINO = "tadpole", PEIXE_TROPICAL = "tropical_fish" }
/// Nome de cada um em português, na ordem de `mobs::NOMES`.
pub const NOMES: [&str; 85] = ["Ovelha", "Vaca", "Porco", "Galinha", "Zumbi", "Esqueleto", "Creeper", "Aranha", "Allay", "Tatu", "Axolote", "Morcego", "Abelha", "Blaze", "Atolado", "Brisa", "Camelo", "Camelo ressecado", "Gato", "Aranha das cavernas", "Bacalhau", "Golem de cobre", "Rangente", "Golfinho", "Burro", "Afogado", "Enderman", "Endermite", "Invocador", "Raposa", "Sapo", "Ghast", "Lula brilhante", "Cabra", "Guardião", "Ghast feliz", "Hoglin", "Cavalo", "Zumbi-múmia", "Golem de ferro", "Lhama", "Cubo de magma", "Vacogumelo", "Mula", "Náutilo", "Jaguatirica", "Panda", "Ressecado", "Papagaio", "Fantasma", "Piglin", "Piglin bruto", "Saqueador", "Urso-polar", "Baiacu vivo", "Coelho", "Devastador", "Salmão", "Shulker", "Traça", "Cavalo esqueleto", "Slime", "Farejador", "Golem de neve", "Lula", "Esqueleto errante", "Caminhante", "Cubo de enxofre", "Girino", "Peixe tropical vivo", "Tartaruga", "Vex", "Aldeão", "Vindicador", "Vendedor ambulante", "Warden", "Bruxa", "Esqueleto wither", "Lobo", "Zoglin", "Cavalo zumbi", "Náutilo zumbi", "Aldeão zumbi", "Piglin zumbi", "Queimado de gelo"];
// famílias, na ordem de FAMILIAS no empacotador
const JOGADOR: u64 = 1; const MONSTRO: u64 = 1 << 1; const VILA: u64 = 1 << 5; const FERRO: u64 = 1 << 6; const AXO: u64 = 1 << 17; const LULA: u64 = 1 << 19; const PIG: u64 = 1 << 24; const VIAJANTE: u64 = 1 << 28;
/// Acertos que os dados não trazem prontos: fase brava sem metas nem passo, lobo domado com 40 de vida e fantasma que voa.
pub fn ajusta(m: &mut mobs::Mobs) {
    for (n, e) in m.esp.iter_mut().enumerate() { let Some(c) = e.fases[0].clone() else { continue }; if let Some(f) = &mut e.fases[3] { if f.vel <= 0.0 { f.vel = c.vel; } if f.metas.is_empty() { f.metas = c.metas; } } if n == LOBO.0 as usize && let Some(f) = &mut e.fases[2] { f.vida = 40.0; } if n == FANTASMA.0 as usize { for f in e.fases.iter_mut().flatten() { f.meio = 2; f.no_ar = 0.25; } } }
}
/// Quem Julgamento e a Ruína dos Artrópodes ferem mais.
pub fn morto_vivo(t: Tipo) -> bool { matches!(mobs::NOMES.get(usize::from(t.0)), Some(&("zombie" | "skeleton" | "bogged" | "camel_husk" | "drowned" | "husk" | "parched" | "phantom" | "skeleton_horse" | "stray" | "wither_skeleton" | "zoglin" | "zombie_horse" | "zombie_nautilus" | "zombie_villager" | "zombified_piglin"))) }
pub fn inseto(t: Tipo) -> bool { matches!(mobs::NOMES.get(usize::from(t.0)), Some(&("spider" | "cave_spider" | "bee" | "endermite" | "silverfish"))) }
const MOVER: u8 = 1; const OLHAR: u8 = 2; const MIRAR: u8 = 4; const PULAR: u8 = 8;
/// O que cada meta ocupa enquanto está ativa.
fn trava(t: u8) -> u8 { match t { 0 | 31 => PULAR, 6 | 7 => OLHAR, 9 | 10 | 44 | 45 | 57 | 77 => MIRAR, 13 | 35 | 38 => MOVER | PULAR, 15 | 28 | 40 | 41 | 53 => MOVER | OLHAR | PULAR, 66 | 87 => OLHAR, 1 | 2 | 8 | 12 | 14 | 30 | 32 | 33 | 37 | 42 | 43 | 49..=51 | 58..=60 | 62..=64 | 67..=70 | 80 | 81 => MOVER | OLHAR, _ => MOVER } }
fn ataca_com(t: u8) -> bool { matches!(t, 8 | 12 | 30 | 32 | 37 | 42 | 43 | 49 | 50 | 51 | 60 | 62 | 63 | 64 | 70 | 81) }
struct Cena<'a> { esp: &'a Especie, f: &'a Fase, j: [f64; 3], d2: f64, aqui: BlockPos, claro: i32, agua: bool, podia: bool, na_mao: Pilha, alvo: Option<([f64; 3], (f64, f64))> }
fn d2(a: [f64; 3], b: [f64; 3]) -> f64 { (0..3).map(|i| (a[i] - b[i]) * (a[i] - b[i])).sum() }
fn plano(a: [f64; 3], b: [f64; 3]) -> f64 { (a[0] - b[0]) * (a[0] - b[0]) + (a[2] - b[2]) * (a[2] - b[2]) }
fn agua(e: Estado) -> bool { agua_id(id(e)) }
pub fn tem(l: &[(u16, u16)], i: Pilha) -> bool { !i.vazia() && l.iter().any(|q| q.0 == i.id && (q.1 == i.dano || q.1 == 0 && i.id != 349)) }
impl Bicho {
    /// Este usa a IA daqui; os animais de sempre e o creeper ficam com a deles.
    pub fn nova_ia(&self) -> bool { mobs::mobs().is_some() && !matches!(self.tipo.0, 0..=3 | 6) }
    pub fn fase<'a>(&self, e: &'a Especie) -> &'a Fase { let n = if self.cresce < 0 { 1 } else if self.x.dono { 2 } else if self.x.alvo != Alvo::Nada || self.x.bravo > 0 { 3 } else { 0 }; e.fases[n].as_ref().or(e.fases[0].as_ref()).expect("toda espécie tem a fase comum") }
    fn marca(&self, m: u32) -> bool { mobs::mobs().is_some_and(|k| self.fase(k.de(self.tipo)).tem(m)) }
    pub fn nao_queima(&self) -> bool { self.tipo.0 >= 8 && self.marca(NAO_QUEIMA) }
    pub fn queima_no_sol(&self) -> bool { matches!(self.tipo, Tipo::Zumbi | Tipo::Esqueleto) || self.tipo.0 >= 8 && self.marca(QUEIMA_NO_SOL) }
    pub fn sobe_parede(&self) -> bool { self.tipo == Tipo::Aranha || self.tipo.0 >= 8 && self.marca(ESCALA_PAREDE) }
    pub fn nao_cai(&self) -> bool { matches!(self.tipo, Tipo::Galinha | GATO | JAGUATIRICA | GOLEM_FERRO | BONECO_NEVE | MAGMA | BLAZE | SHULKER | BRISA | GOLEM_COBRE | RANGENTE) || self.tipo.0 >= 8 && mobs::mobs().is_some_and(|k| self.fase(k.de(self.tipo)).meio == 2) }
    pub fn gelatina(&self) -> bool { matches!(self.tipo, SLIME | MAGMA | CUBO_ENXOFRE) }
    /// Bichos de água, de céu e comuns somem de longe; os outros animais ficam.
    pub fn nada_na_agua(&self) -> bool { matches!(self.tipo, MOLUSCO | MOLUSCO_BRILHA) || self.tipo.0 >= 8 && mobs::mobs().and_then(|k| k.de(self.tipo).fases[0].as_ref()).is_some_and(|f| f.meio == 1) }
    pub fn passageiro(&self) -> bool { self.tipo.0 >= 8 && !self.x.dono && mobs::mobs().is_some_and(|k| { let f = k.de(self.tipo).fases[0].as_ref().unwrap(); f.meio == 1 || self.tipo == MORCEGO }) }
    /// O que aparece na mão.
    pub fn segura(&self) -> Option<Pilha> { Some(pilha(match self.tipo { Tipo::Esqueleto | ERRANTE | ATOLADO | RESSECADO | SAQUEADOR => 261, ESQ_WITHER => 272, VINDICADOR => 258, PIGLIN_ZUMBI | PIGLIN => 283, PIGLIN_BRUTO => 286, VEX => 267, _ => return None }, 0, 1)).filter(|_| self.cresce >= 0 && self.vida > 0.0) }
}
/// Quem o mob procura quando a meta não diz a família.
fn presas(b: &Bicho, claro: i32) -> u64 { match b.tipo {
    Tipo::Aranha | ARANHA_CAV => if claro < 12 || b.x.bravo > 0 { JOGADOR | FERRO } else { 0 }, BLAZE | BRISA | GHAST | FANTASMA | SHULKER | TRACA | VEX | ENDERMITE | RANGENTE => JOGADOR, SLIME | MAGMA => JOGADOR | FERRO,
    GUARDIAO => JOGADOR | LULA | AXO, ESQ_WITHER => JOGADOR | PIG | FERRO, INVOCADOR | VINDICADOR | SAQUEADOR => JOGADOR | VILA | FERRO | VIAJANTE, ZOGLIN | GUARDA => !0, GOLEM_FERRO => MONSTRO, _ => 0 } }
impl Jogo {
    /// Antes dos mobs pensarem: dá número a quem não tem e tira o retrato de todos.
    pub fn ve_todos(&mut self, v: &mut [Bicho]) {
        for b in v.iter_mut() { if b.x.id == 0 { self.ia.ultimo += 1; b.x.id = self.ia.ultimo; } } self.ia.vistos.clear(); let Some(m) = mobs::mobs() else { return };
        self.ia.vistos.extend(v.iter().filter(|b| b.vida > 0.0).map(|b| Visto { id: b.x.id, tipo: b.tipo, pos: b.pos, tam: b.tamanho(), fam: b.fase(m.de(b.tipo)).familia & !JOGADOR, bebe: b.cresce < 0, dono: b.x.dono }));
        if let Some(b) = v.iter().find(|b| b.x.id == self.ia.montado && b.vida > 0.0) { if self.vida.morto || core::mem::take(&mut self.ia.desmonta) { let p = b.pos; self.desce(p); } } else if self.ia.montado == BOTE {} else if self.ia.montado != 0 { match self.ia.banco.filter(|_| self.ia.montado == BANCO) {
            Some(p) => if self.vida.morto || core::mem::take(&mut self.ia.desmonta) || !fnaf::movel_de(self.mundo.bloco(p)).is_some_and(|m| m.senta) { self.ia.banco = None; self.desce([f64::from(p.x) + 0.5, f64::from(p.y), f64::from(p.z) + 0.5]); }
            None => self.ia.montado = 0,
        } }
        if self.ia.no_colo != 0 && !v.iter().any(|b| b.x.id == self.ia.no_colo && b.vida > 0.0) { self.ia.no_colo = 0; }
        self.ia.agressor.1 += 1; self.ia.vitima.1 += 1;
    }
    fn desce(&mut self, p: [f64; 3]) { self.ia.montado = 0; let j = &mut self.jogador; j.vel = [0.0; 3]; j.queda = 0.0; j.pos = [p[0] + 1.2, p[1] + 0.1, p[2]]; if self.mundo.reg.solido(self.mundo.bloco(bloco_em(j.pos))) || self.mundo.reg.solido(self.mundo.bloco(bloco_em([j.pos[0], j.pos[1] + 1.0, j.pos[2]]))) { j.pos = [p[0], p[1] + 0.5, p[2]]; } j.antes = j.pos; }
    /// Depois de todos: os golpes de uns nos outros.
    pub fn golpes_de_bichos(&mut self) { for g in core::mem::take(&mut self.ia.golpes) { if let Some(n) = self.bichos.iter().position(|b| b.x.id == g.em) && self.fere_por(n, g.dano, Some((g.de, g.forca)), false, g.quem) && g.sobe > 0.0 { self.bichos[n].vel[1] = g.sobe; } } }
    pub fn novo_id(&mut self) -> u32 { self.ia.ultimo += 1; self.ia.ultimo }
    pub fn anota_agressor(&mut self, id: u32) { if let Some(b) = self.bichos.iter().find(|b| b.x.id == id && id > 0) { self.quem = Some((b.tipo, self.tempo_total)); } self.ia.agressor = (id, 0); }
    pub fn anota_vitima(&mut self, id: u32) { self.ia.vitima = (id, 0); }
    /// Variante, clima, tamanho e filhote de quem acabou de aparecer.
    pub fn enfeita_bicho(&mut self, b: &mut Bicho) {
        let Some(m) = mobs::mobs() else { return }; let e = m.de(b.tipo); let q = bloco_em(b.pos); let bio = self.mundo.chunk(q.x >> 4, q.z >> 4).map_or(1, |c| c.bioma[((q.z & 15) << 4 | q.x & 15) as usize]); b.x.clima = m.biomas.get(&bio).map_or(1, |v| v.0); let clima = b.x.clima;
        let n = e.variantes.min(200); b.x.var = match b.tipo {
            RAPOSA => u8::from(matches!(bio, 12 | 26 | 30 | 178)), SAPO => [0, 0, 2, 1][clima as usize & 3], COELHO => match bio { 12 | 26 | 30 | 178..=181 => if self.acaso(5) == 0 { 3 } else { 1 }, 2 => 4, _ => [0, 0, 0, 0, 0, 2, 2, 2, 5, 5][self.acaso(10) as usize] }, LOBO => match bio { 4 | 132 => 8, 30 => 1, 32 => 3, 23 => 4, 35 | 36 | 163 => 6, 37 | 38 => 7, 178 => 5, 27 | 155 => 2, _ => 0 },
            AXOLOTE => if self.acaso(1200) == 0 { 4 } else { self.acaso(4) as u8 }, SHULKER => 16, VACOGUMELO | GOLEM_COBRE => 0, PANDA => { let r = self.acaso(16); [0, 0, 0, 0, 0, 1, 2, 3, 5, 5, 5, 5, 5, 6, 4, 0][r as usize] } ALDEAO | ALDEAO_ZUMBI => (match bio { 2 => 1, 21 | 23 => 2, 35 | 36 | 163 => 3, 12 | 26 | 30 | 178..=181 => 4, 6 => 5, 5 | 32 => 6, _ => 0 }) | (self.acaso(14) as u8) << 4,
            CAVALO => self.acaso(7) as u8 | (self.acaso(5) as u8) << 4, PEIXE_TROPICAL => self.acaso(12) as u8, _ => self.acaso(n) as u8 };
        if b.gelatina() { b.x.tam = 1 << self.acaso(3); } b.vida = b.vida_cheia(); if b.cresce == 0 && b.tipo.0 >= 4 && b.tipo != Tipo::Creeper && e.fases[1].is_some() && self.acaso(20) == 0 { b.cresce = -24000; b.vida = b.vida_cheia(); }
    }
    pub fn atende_ovo(&mut self, t: Tipo, p: [f64; 3], bebe: bool) { if mobs::mobs().is_none() && t.0 >= 8 { return; } self.cria(t, p); if let Some(b) = self.bichos.last_mut() { b.cresce = if bebe { -24000 } else { 0 }; b.x.calma = 0; b.vida = b.vida_cheia(); b.longe_zero(); } }
    fn alvo_de(&self, b: &Bicho, podia: bool) -> Option<([f64; 3], (f64, f64))> { match b.x.alvo { Alvo::Nada => None, Alvo::Jogador => podia.then_some((self.jogador.pos, (0.6, 1.8))), Alvo::Bicho(n) => self.ia.vistos.iter().find(|v| v.id == n).map(|v| (v.pos, v.tam)) } }
    /// Um tick de um mob do pacote. Falso se ele some.
    pub fn pensa(&mut self, b: &mut Bicho, mao: usize) -> bool {
        let Some(m) = mobs::mobs() else { return true }; let esp = m.de(b.tipo); let aqui = bloco_em(b.pos); let l = self.mundo.luz(aqui); let claro = i32::from(l >> 4).max(i32::from(l & 15) - self.escuro()); let podia = !self.vida.morto && !self.criativo && self.dificuldade > 0; let j = self.jogador.pos;
        let molhado = agua(self.mundo.bloco(bloco_em([b.pos[0], b.pos[1] + b.tamanho().1 * 0.4, b.pos[2]]))); let x = &mut b.x; x.por_t = x.por_t.saturating_add(1); x.bravo = x.bravo.saturating_sub(1); x.recarga = x.recarga.saturating_sub(1); if x.acao_t > 0 { x.acao_t -= 1; if x.acao_t == 0 { x.acao = Acao::Nada; } } x.salta = false;
        if x.picou > 0 { x.picou += 1; if x.picou > 1200 { b.vida = 0.0; b.morte = 1; return true; } }
        // o alvo que morreu, fugiu ou não pode mais ser atacado
        let f = b.fase(esp); let longe = f64::from(f.alcance.max(16.0)) * 1.3; let alvo = self.alvo_de(b, podia).filter(|a| d2(a.0, b.pos) < longe * longe); if alvo.is_none() { b.x.alvo = Alvo::Nada; }
        if let Some(a) = alvo { if b.idade % 5 == 0 { let v = ve(&self.mundo, b.olho(), [a.0[0], a.0[1] + a.1.1 * 0.85, a.0[2]]); b.x.sem_ver = if v { 0 } else { b.x.sem_ver + 5 }; b.ve = v; if b.x.sem_ver > 200 { b.x.alvo = Alvo::Nada; } } } else { b.x.sem_ver = 0; b.ve = false; }
        let c = Cena { esp, f, j, d2: d2(b.pos, j), aqui, claro, agua: molhado, podia, na_mao: self.posse.inv[mao], alvo: alvo.filter(|_| b.x.alvo != Alvo::Nada) };
        if self.especial(b, &c) { return !b.x.some; }
        if b.x.id == self.ia.montado { self.guia(b, &c); return true; }
        let (mut presa, mut novas) = (0u8, 0u128); if matches!(b.x.acao, Acao::Dorme | Acao::Finge | Acao::Ruge | Acao::Cava | Acao::Conjura | Acao::Enrola | Acao::Senta) || b.x.senta { presa = MOVER | OLHAR | PULAR; b.caminho.clear(); b.x.destino = None; }
        if c.alvo.is_some() && !f.metas.iter().any(|k| ataca_com(k.tipo)) && presa == 0 && self.ataca(b, &c, 1.0) { presa |= MOVER | OLHAR; }
        if !f.metas.iter().any(|k| k.tipo == 10) && b.x.alvo == Alvo::Nada { let q = presas(b, claro); if q != 0 { self.procura_alvo(b, q, 0, f64::from(f.alcance.max(16.0)), &c); } }
        for (i, k) in f.metas.iter().enumerate() { let t = trava(k.tipo); if presa & t != 0 { continue; } if self.meta(b, &c, k, b.x.ativas >> i & 1 == 1) { presa |= t; novas |= 1 << i; } }
        if presa & MOVER == 0 { b.caminho.clear(); b.x.destino = None; } b.x.ativas = novas;
        if b.tipo == SHULKER { b.caminho.clear(); b.x.destino = None; if b.x.por != Alvo::Nada && b.x.por_t == 1 && self.acaso(4) == 0 { self.teleporta(b, 8); } } self.anda_mob(b, &c); true
    }
    /// O que só uma espécie faz. Verdadeiro se já cuidou de tudo neste tick.
    /// O jogador senta no bloco `p`: meio bloco acima do chão dele, menos a altura de quem senta.
    pub fn senta_em(&mut self, p: BlockPos) { self.ia.banco = Some(p); self.ia.montado = BANCO; self.ia.desmonta = false; let j = &mut self.jogador; j.agachado = false; j.pos = [f64::from(p.x) + 0.5, f64::from(p.y) + 0.15, f64::from(p.z) + 0.5]; j.antes = j.pos; j.vel = [0.0; 3]; j.queda = 0.0; j.no_chao = true; }
    /// Regras do `EntityAnimatronic`: de dia ficam parados, no duto rastejam devagar e o que dá susto agarra o jogador a menos de três blocos. Verdadeiro se o tick dele já acabou.
    fn animatronico(&mut self, b: &mut Bicho, c: &Cena, k: &fnaf::Criatura) -> bool {
        if self.mundo.bloco(c.aqui.mais([0, 1, 0])) != 0 { b.x.acao = Acao::Duto; b.x.acao_t = 2; } if k.marcas & fnaf::ANIMATRONICO == 0 { return false; }
        if self.escuro() < 4 { if self.ia.no_colo == b.x.id { self.ia.no_colo = 0; } b.x.alvo = Alvo::Nada; b.x.ativas = 0; b.x.destino = None; b.caminho.clear(); self.fisica(b, 0.0); return true; }
        if k.marcas & fnaf::SUSTO == 0 { return false; } if !c.podia { if self.ia.no_colo == b.x.id { self.ia.no_colo = 0; } return false; }
        if self.ia.no_colo == 0 && c.d2 < 9.0 { self.ia.no_colo = b.x.id; let q = b.pos; self.toca_em(&fnaf::som_chamado("mob.tormented.scream"), q, 1.0); } if self.ia.no_colo != b.x.id { return false; }
        let g = self.jogador.postura(1.0).0; let a = 0.2213 - f64::from(g).to_radians(); b.pos = [c.j[0] + 0.4 * libm::sin(a), c.j[1] + 1.4, c.j[2] + 0.4 * libm::cos(a)]; b.vel = [0.0; 3]; b.yaw = g; b.olha = [g, 0.0]; b.queda = 0.0; b.caminho.clear(); b.x.acao = Acao::Susto; b.x.acao_t = 2; true
    }
    /// O tick da lula. Dentro da água ela não segue caminho: sorteia uma direção de vez em quando e foge de quem bateu nela.
    fn lula(&mut self, b: &mut Bicho, c: &Cena) {
        use core::f32::consts::PI; let mut l = b.x.lula; if l.ritmo == 0.0 { l.ritmo = 0.2 / (self.quebrado() as f32 + 1.0); l.tempo = self.quebrado() as f32 * PI; }
        (l.tenta[0], l.deita[0], l.roda[0]) = (l.tenta[1], l.deita[1], l.roda[1]); l.tempo += l.ritmo; if l.tempo > PI * 2.0 { l.tempo -= PI * 2.0; if self.acaso(10) == 0 { l.ritmo = 0.2 / (self.quebrado() as f32 + 1.0); } }
        b.caminho.clear(); b.x.destino = None;
        if c.agua {
            if b.x.por != Alvo::Nada && b.x.por_t < 60 { let d = [b.pos[0] - c.j[0], b.pos[1] - c.j[1], b.pos[2] - c.j[2]]; let m = libm::sqrt(c.d2).max(0.1); l.rumo = d.map(|v| v / m * 0.35); } else if self.acaso(50) == 0 || l.rumo == [0.0; 3] { let a = self.quebrado() * core::f64::consts::TAU; l.rumo = [libm::cos(a) * 0.2, self.quebrado() * 0.2 - 0.1, libm::sin(a) * 0.2]; }
            if l.tempo < PI { let f = l.tempo / PI; l.tenta[1] = libm::sinf(f * f * PI) * PI * 0.25; if f > 0.75 { l.forca = 1.0; l.giro = 1.0; } else { l.giro *= 0.8; } } else { l.tenta[1] = 0.0; l.forca *= 0.9; l.giro *= 0.99; }
            b.vel = l.rumo.map(|v| v * l.forca); if b.vel[1] > 0.0 && !agua(self.mundo.bloco(bloco_em([b.pos[0], b.pos[1] + b.tamanho().1 + 0.2, b.pos[2]]))) { b.vel[1] = 0.0; l.rumo[1] = -l.rumo[1]; }
            let v = b.vel; let h = libm::sqrt(v[0] * v[0] + v[2] * v[2]); if h > 1e-6 { let r = -(libm::atan2(v[0], v[2]).to_degrees()) as f32; b.yaw += volta(r - b.yaw) * 0.1; } l.roda[1] += PI * l.giro * 1.5; l.deita[1] += (-(libm::atan2(h, v[1]).to_degrees()) as f32 * if h + v[1].abs() > 1e-6 { 1.0 } else { 0.0 } - l.deita[1]) * 0.1; b.olha = [b.yaw, 0.0];
            let (w, a) = b.tamanho(); let g = move_caixa(&self.mundo, &mut b.pos, w, a, v, 0.0, false); let r = g.0; if (0..3).any(|i| r[i] != v[i]) { l.rumo = core::array::from_fn(|i| if r[i] != v[i] { -l.rumo[i] } else { l.rumo[i] }); } b.no_chao = g.1; b.queda = 0.0;
        } else { l.tenta[1] = libm::sinf(l.tempo).abs() * PI * 0.25; l.deita[1] += (-90.0 - l.deita[1]) * 0.02; b.vel[0] = 0.0; b.vel[2] = 0.0; self.fisica(b, 0.0); }
        b.x.lula = l;
    }
    fn especial(&mut self, b: &mut Bicho, c: &Cena) -> bool {
        if let Some(k) = fnaf::criatura(b.tipo) { return self.animatronico(b, c, k); }
        match b.tipo {
            ENDERMAN => {
                if c.agua && b.idade % 20 == 0 { self.dano_simples(b, 1.0); if self.teleporta(b, 32) { b.x.alvo = Alvo::Nada; } }
                if b.x.por != Alvo::Nada && b.x.por_t == 1 && self.acaso(2) == 0 || c.alvo.is_none() && c.claro >= 14 && self.acaso(600) == 0 { self.teleporta(b, 32); }
                // olhar nos olhos dele
                if c.podia && c.alvo.is_none() && c.d2 < 4096.0 && self.encarado(b) { b.x.alvo = Alvo::Jogador; b.x.bravo = 600; self.som_mob(b, "_raiva"); }
                if let Some(a) = c.alvo && b.idade % 20 == 0 && self.acaso(5) == 0 && plano(a.0, b.pos) > 100.0 { let q = b.pos; b.pos = [a.0[0] + self.acaso(7) as f64 - 3.0, a.0[1], a.0[2] + self.acaso(7) as f64 - 3.0]; if !self.pousa(b, q) { b.pos = q; } }
            }
            RANGENTE => if c.podia && c.d2 < 1024.0 && self.encarado(b) { b.caminho.clear(); b.pressa = 0.0; self.fisica(b, 0.0); return true; },
            BONECO_NEVE => { if c.agua || b.x.clima == 2 && b.idade % 20 == 0 { self.dano_simples(b, 1.0); } if b.x.clima != 2 && b.no_chao && self.mundo.bloco(c.aqui) == 0 && self.mundo.reg.tapa(self.mundo.bloco(c.aqui.mais([0, -1, 0]))) && self.mundo.reg.de(e(78, 0)).nome.len() > 1 { self.mundo.poe(c.aqui, e(78, 0)); } }
            BAIACU => if c.podia && c.d2 < 2.25 && b.x.recarga == 0 { b.x.recarga = 20; self.golpe_no_jogador(b, 2.0); },
            VEX => if b.idade > 1200 && b.idade % 20 == 0 { self.dano_simples(b, 1.0); }, GIRINO => if b.idade > 24000 { b.tipo = SAPO; b.vida = b.vida_cheia(); b.cresce = 0; },
            _ => {}
        }
        if matches!(b.tipo, MOLUSCO | MOLUSCO_BRILHA) { if c.agua { b.x.seco = 0; } else { b.x.seco += 1; if b.x.seco > 300 && b.x.seco % 20 == 0 { self.dano_simples(b, 1.0); } } self.lula(b, c); return true; }
        // peixe fora da água se debate e depois perde o ar
        if c.f.meio == 1 { if c.agua { b.x.seco = 0; } else { b.x.seco += 1; if b.x.seco > 300 && b.x.seco % 20 == 0 { self.dano_simples(b, 1.0); } if b.no_chao && self.acaso(8) == 0 { b.vel = [(self.quebrado() - 0.5) * 0.2, 0.4, (self.quebrado() - 0.5) * 0.2]; b.yaw += self.acaso(120) as f32 - 60.0; } self.fisica(b, 0.0); return true; } } false
    }
    /// O jogador está olhando para a cabeça dele, com nada no meio.
    fn encarado(&self, b: &Bicho) -> bool { if self.vida.morto { return false; } let o = self.jogador.olho(1.0); let h = b.olho(); let d = direcao(self.jogador.yaw, self.jogador.pitch).map(f64::from); let l = libm::sqrt(d2(o, h)).max(0.1); (0..3).map(|i| (h[i] - o[i]) / l * d[i]).sum::<f64>() > if b.tipo == RANGENTE { 0.6 } else { 1.0 - 0.025 / l } && ve(&self.mundo, o, h) }
    fn pousa(&mut self, b: &mut Bicho, de: [f64; 3]) -> bool {
        let q = bloco_em(b.pos); if !self.mundo.carregado(q) { return false; } let Some(q) = (-8..9).map(|y| q.mais([0, -y, 0])).find(|q| serve(&self.mundo, *q) && !agua(self.mundo.bloco(*q)) && !self.mundo.reg.solido(self.mundo.bloco(q.mais([0, 2, 0])))) else { return false };
        b.pos = [f64::from(q.x) + 0.5, f64::from(q.y), f64::from(q.z) + 0.5]; b.antes = b.pos; b.vel = [0.0; 3]; b.caminho.clear(); let l = b.tamanho(); self.nuvem(de, l.0 * 2.0, l.1, 16); self.nuvem(b.pos, l.0 * 2.0, l.1, 16); self.toca_em("teleporte", b.pos, 1.0); true
    }
    pub fn teleporta(&mut self, b: &mut Bicho, r: u32) -> bool { let q = b.pos; for _ in 0..16 { let mut v = || f64::from(self.acaso(2 * r + 1)) - f64::from(r); let (x, z) = (v(), v()); b.pos = [q[0] + x, q[1] + 4.0, q[2] + z]; if self.pousa(b, q) { return true; } } b.pos = q; false }
    fn som_mob(&mut self, b: &Bicho, fim: &str) { self.sons_bicho(b.tipo, fim, b.pos, b.cresce < 0 || b.gelatina() && b.x.tam < 2); }
    fn procura_alvo(&mut self, b: &mut Bicho, sim: u64, nao: u64, raio: f64, c: &Cena) -> bool {
        if (b.idade + b.x.id) % 10 != 0 { return false; } let o = b.olho(); let mut melhor = (raio * raio, Alvo::Nada);
        let ouro = b.tipo == PIGLIN && self.posse.armadura.iter().any(|i| (314..=317).contains(&i.id)); if sim & JOGADOR != 0 && c.podia && !ouro && !b.x.dono && c.d2 < melhor.0 && ve(&self.mundo, o, self.jogador.olho(1.0)) { melhor = (c.d2, Alvo::Jogador); }
        for v in &self.ia.vistos { if v.id == b.x.id || v.tipo == b.tipo || v.dono && b.x.dono || sim & v.fam == 0 && sim != !0 || nao & v.fam != 0 || b.tipo == GOLEM_FERRO && v.tipo == Tipo::Creeper { continue; } let d = d2(v.pos, b.pos); if d < melhor.0 && ve(&self.mundo, o, [v.pos[0], v.pos[1] + v.tam.1 * 0.8, v.pos[2]]) { melhor = (d, Alvo::Bicho(v.id)); } }
        if melhor.1 != Alvo::Nada { b.x.alvo = melhor.1; b.caminho.clear(); if b.tipo == GUARDA { b.x.acao = Acao::Ruge; b.x.acao_t = 84; self.som_mob(b, "_raiva"); } } melhor.1 != Alvo::Nada
    }
    /// Manda andar, nadar ou voar até um ponto.
    fn vai(&mut self, b: &mut Bicho, p: [f64; 3], v: f32, c: &Cena) { b.pressa = f64::from(v); if solto(c) { b.x.destino = Some(p); } else { b.x.destino = None; let n = b.idade.wrapping_add(b.x.id); if n % 12 == 0 || b.caminho.is_empty() && n % 4 == 0 { b.caminho = caminho_de(&self.mundo, c.aqui, bloco_em(p), 160, b.tamanho().1 < 1.0); if b.caminho.is_empty() { b.caminho.push(bloco_em(p)); } } } }
    fn parado(b: &Bicho) -> bool { b.caminho.is_empty() && b.x.destino.is_none() }
    /// Um passeio: ponto sorteado no chão, na água ou no ar.
    fn passeio(&mut self, b: &mut Bicho, c: &Cena, r: u32, alto: u32, v: f32) -> bool {
        b.pressa = f64::from(v); if !solto(c) { self.passeia(b, r.clamp(2, 12)); b.pressa = f64::from(v); return !b.caminho.is_empty(); }
        for _ in 0..8 { let mut s = |r: u32| self.acaso(2 * r + 1) as i32 - r as i32; let p = c.aqui.mais([s(r), s(alto), s(r)]); let k = self.mundo.bloco(p); let bom = if c.f.meio == 2 { !self.mundo.reg.solido(k) && !agua(k) && (1..if matches!(b.tipo, GHAST | GHAST_FELIZ) { 30 } else { 9 }).any(|y| self.mundo.bloco(p.mais([0, -y, 0])) != 0) } else { agua(k) }; if bom && self.mundo.carregado(p) { b.x.destino = Some([f64::from(p.x) + 0.5, f64::from(p.y) + 0.3, f64::from(p.z) + 0.5]); return true; } } false
    }
    /// Corre para longe de um ponto.
    fn foge(&mut self, b: &mut Bicho, c: &Cena, de: [f64; 3], v: f32) -> bool { if !Self::parado(b) && b.idade % 20 != 0 { b.pressa = f64::from(v); return true; } let (x, z) = (b.pos[0] - de[0], b.pos[2] - de[2]); let l = libm::sqrt(x * x + z * z).max(0.1); let g = (self.quebrado() - 0.5) * 6.0; let p = [b.pos[0] + x / l * 9.0 - z / l * g, b.pos[1], b.pos[2] + z / l * 9.0 + x / l * g];
        if solto(c) { let p = [p[0], b.pos[1] + self.quebrado() * 4.0 - 2.0, p[2]]; b.x.destino = Some(p); b.pressa = f64::from(v); return true; } let q = bloco_em(p); if let Some(q) = [0, 1, -1, 2, -2, 3, -3].into_iter().map(|y| q.mais([0, y, 0])).find(|q| serve(&self.mundo, *q)) { b.caminho = caminho(&self.mundo, c.aqui, q, 120); b.pressa = f64::from(v); } else if b.caminho.is_empty() { self.passeia(b, 8); b.pressa = f64::from(v); } !Self::parado(b) }
    fn olha_para(b: &mut Bicho, p: [f64; 3]) { let o = b.olho(); b.olha = [rumo(b.pos, p), -(libm::atan2(p[1] - o[1], libm::sqrt(plano(o, p)).max(0.01)).to_degrees()) as f32]; }
    fn chance(&mut self, k: f32) -> bool { self.quebrado() < f64::from(k) }
    /// Uma meta. Verdadeiro enquanto continua ativa.
    fn meta(&mut self, b: &mut Bicho, c: &Cena, k: &Meta, ativa: bool) -> bool {
        match k.tipo {
            0 | 31 => c.f.meio != 1 && (agua_id(id(self.mundo.bloco(bloco_em([b.pos[0], b.pos[1] + 0.3, b.pos[2]])))) || matches!(id(self.mundo.bloco(bloco_em([b.pos[0], b.pos[1] + 0.3, b.pos[2]]))), LAVA | LAVA_CORRE)),
            1 => { if b.tipo == TATU && b.medo > 0 { b.x.acao = Acao::Enrola; b.x.acao_t = 80; return true; } if b.medo == 0 && b.fogo == 0 { return false; } if Self::parado(b) { self.passeio(b, c, 5, 3, k.v.max(1.2)); } b.pressa = f64::from(k.v.max(1.2)); true }
            2 => { if self.vida.morto || !tem(&k.itens, c.na_mao) || c.d2 > f64::from(k.d * k.d) { return false; } let o = self.jogador.olho(1.0); Self::olha_para(b, o); if c.d2 < 6.25 { b.caminho.clear(); b.x.destino = None; } else { self.vai(b, c.j, k.v, c); } true }
            3 => { if b.amor == 0 { return false; } let Some(p) = self.ia.vistos.iter().filter(|v| v.tipo == b.tipo && v.id != b.x.id && !v.bebe && d2(v.pos, b.pos) < 64.0).map(|v| v.pos).min_by(|x, y| d2(*x, b.pos).total_cmp(&d2(*y, b.pos))) else { return false }; self.vai(b, p, k.v, c); true }
            4 => { if b.cresce >= 0 { return false; } self.atras_do_pai(b, c, k.v) }
            5 | 16..=21 | 25 | 55 | 74 | 79 => { let nada = matches!(k.tipo, 16..=18 | 25); if nada && !c.agua || c.f.meio == 1 && !nada { return false; } if ativa && !Self::parado(b) { b.pressa = f64::from(k.v); return true; } let um_em = if solto(c) { 10 } else { (k.a as u32).clamp(20, 240) }; if b.cresce < 0 && self.atras_do_pai(b, c, 1.1) { return true; } self.acaso(um_em) == 0 && self.passeio(b, c, (k.d as u32).clamp(3, 16), (k.b as u32).clamp(1, 7), if k.v > 0.0 { k.v } else { 1.0 }) }
            6 | 87 => { if b.x.olha_t == 0 || !ativa { if self.vida.morto || c.d2 > f64::from(k.d * k.d) || !self.chance(k.a.clamp(0.005, 0.1)) { return false; } b.x.olha_t = 40 + self.acaso(40); } b.x.olha_t -= 1; let o = self.jogador.olho(1.0); Self::olha_para(b, o); true }
            7 => { if b.x.olha_t == 0 || !ativa { if self.acaso(50) != 0 { return false; } b.x.olha_t = 20 + self.acaso(20); b.olha = [b.yaw + self.acaso(180) as f32 - 90.0, 0.0]; } b.x.olha_t -= 1; true }
            9 => { if b.x.por_t > 2 || b.x.por == Alvo::Nada || b.x.por == Alvo::Jogador && (!c.podia || b.x.dono) { return false; } b.x.alvo = b.x.por; b.x.bravo = 400; true }
            10 => { if b.x.alvo != Alvo::Nada { return true; } let q = if k.sim != 0 { k.sim } else { presas(b, c.claro) }; if q == 0 || b.x.dono && b.x.senta || b.tipo == URSO && b.cresce < 0 { return false; } let q = if b.tipo == URSO && self.ia.vistos.iter().any(|v| v.tipo == URSO && v.bebe && d2(v.pos, b.pos) < 144.0) { q | JOGADOR } else { q }; self.procura_alvo(b, q, k.nao, f64::from(k.d.max(8.0)), c) }
            11 => { if b.x.dono { return false; } let r = f64::from(k.d * k.d); let p = if (k.sim & JOGADOR != 0) && c.podia && !self.jogador.agachado && c.d2 < r { Some(c.j) } else { self.ia.vistos.iter().filter(|v| k.sim & v.fam != 0 && k.nao & v.fam == 0 && v.tipo != b.tipo && d2(v.pos, b.pos) < r).map(|v| v.pos).min_by(|x, y| d2(*x, b.pos).total_cmp(&d2(*y, b.pos))) }; let Some(p) = p else { return ativa && !Self::parado(b) }; if !ativa { b.caminho.clear(); b.x.destino = None; } self.foge(b, c, p, k.a.max(k.v)) }
            8 | 12 | 30 | 32 | 37 | 42 | 43 | 49..=51 | 60 | 62..=64 | 70 | 81 => c.alvo.is_some() && self.ataca(b, c, k.v),
            13 => { let Some(a) = c.alvo else { return false }; let d = plano(a.0, b.pos); if !b.no_chao || !(4.0..16.0).contains(&d) || self.acaso(5) != 0 { return false; } let l = libm::sqrt(d); b.vel = [(a.0[0] - b.pos[0]) / l * 0.4 + b.vel[0] * 0.2, f64::from(k.a.max(0.3)), (a.0[2] - b.pos[2]) / l * 0.4 + b.vel[2] * 0.2]; true }
            14 | 80 => { if !b.x.dono || b.x.senta || b.x.id == self.ia.montado { return false; } if c.d2 > 144.0 { let q = b.pos; for _ in 0..10 { b.pos = [c.j[0] + self.acaso(7) as f64 - 3.0, c.j[1], c.j[2] + self.acaso(7) as f64 - 3.0]; if d2(b.pos, c.j) > 4.0 && self.pousa_quieto(b) { return true; } } b.pos = q; } let perto = f64::from(k.a.max(2.0)); let longe = if ativa { perto * perto } else { f64::from(k.d.clamp(4.0, 10.0)).powi_2() }; if c.d2 < longe { return false; } self.vai(b, c.j, k.v, c); let o = self.jogador.olho(1.0); Self::olha_para(b, o); true }
            15 => b.x.senta,
            22 => { if !(ativa && !Self::parado(b)) { let q = self.mundo.luz(c.aqui) & 15; if q < 15 || c.claro < 12 || c.agua || b.idade % 20 != 0 { return false; } for _ in 0..10 { let p = c.aqui.mais([self.acaso(21) as i32 - 10, self.acaso(7) as i32 - 3, self.acaso(21) as i32 - 10]); if self.mundo.carregado(p) && self.mundo.luz(p) & 15 < 13 && serve(&self.mundo, p) { b.caminho = caminho(&self.mundo, c.aqui, p, 160); b.pressa = f64::from(k.v); return true; } } return false; } true }
            23 | 24 => { let quer = k.tipo == 23; if ativa && !Self::parado(b) { return true; } if quer == c.agua || self.acaso(if quer { 40 } else { 400 }) != 0 { return false; } for _ in 0..12 { let p = c.aqui.mais([self.acaso(17) as i32 - 8, self.acaso(7) as i32 - 4, self.acaso(17) as i32 - 8]); if !self.mundo.carregado(p) || agua(self.mundo.bloco(p)) != quer || !quer && !serve(&self.mundo, p) { continue; } let q = [f64::from(p.x) + 0.5, f64::from(p.y), f64::from(p.z) + 0.5]; if solto(c) { b.x.destino = Some(q); } else { b.caminho = caminho(&self.mundo, c.aqui, p, 160); } b.pressa = f64::from(k.v.max(1.0)); return !Self::parado(b); } false }
            26 => { if b.medo == 0 { return false; } if Self::parado(b) { let p = c.j; self.foge(b, c, p, 1.8); if b.medo > 90 { for _ in 0..6 { self.fumaca(b.pos, 0.6, 0.6, 1, 2.5); } } } b.pressa = 1.8; true }
            28 => { self.pula_mole(b, c); true }
            33 => { if b.x.recarga > 0 || b.cresce < 0 { return false; } if !ativa { if self.acaso(600) != 0 { return false; } let Some(v) = self.ia.vistos.iter().find(|v| v.tipo != CABRA && (9.0..60.0).contains(&d2(v.pos, b.pos))).map(|v| v.id) else { return false }; b.x.alvo = Alvo::Bicho(v); return true; } let Some(a) = c.alvo else { return false }; self.vai(b, a.0, k.v, c); if d2(a.0, b.pos) < 3.0 { self.bate(b, 2.0, f64::from(k.a) * 0.5, 0.2); b.x.alvo = Alvo::Nada; b.x.recarga = 600; return false; } true }
            35 => { if !c.agua || self.mundo.bloco(c.aqui.mais([0, 2, 0])) != 0 || self.acaso(60) != 0 { return false; } let r = f64::from(b.yaw).to_radians(); b.vel = [-libm::sin(r) * 0.6, 0.7, libm::cos(r) * 0.6]; true }
            36 => { if c.alvo.is_some() { if b.x.rajada >= 200 { return false; } b.x.rajada += 1; } let g = f64::from(b.idade % 200) / 200.0 * core::f64::consts::TAU; let p = c.alvo.map_or(b.pos, |a| a.0); let alto = if c.alvo.is_some() { c.j[1] + 18.0 } else { b.pos[1] }; b.x.destino = Some([p[0] + libm::cos(g) * 9.0, alto, p[2] + libm::sin(g) * 9.0]); b.pressa = 1.0; true }
            38 => { if !b.no_chao || self.acaso(200) != 0 { return false; } let r = f64::from(b.yaw).to_radians(); let f = if b.tipo == CABRA { 0.7 } else { 0.5 }; b.vel = [-libm::sin(r) * f, 0.6, libm::cos(r) * f]; true }
            39 => { if ativa && !Self::parado(b) { return true; } if self.acaso(200) != 0 { return false; } let Some(p) = self.ia.vistos.iter().find(|v| v.tipo != b.tipo && d2(v.pos, b.pos) < 256.0).map(|v| v.pos) else { return false }; self.vai(b, [p[0], p[1] + 1.0, p[2]], k.v, c); true }
            40 | 53 => { if b.x.acao != Acao::Nada { return true; } let dorme = k.tipo == 53 || b.tipo == RAPOSA; if self.acaso(1200) != 0 || c.agua || !b.no_chao || dorme && (c.d2 < 144.0 || c.claro < 9) { return false; } b.x.acao = if dorme { Acao::Dorme } else { Acao::Senta }; b.x.acao_t = 200 + self.acaso(300); true }
            41 => { if b.x.acao == Acao::Finge { return true; } if !c.agua || b.x.por_t > 1 || b.vida > c.f.vida * 0.5 || self.acaso(3) != 0 { return false; } b.x.acao = Acao::Finge; b.x.acao_t = 200; b.vida = (b.vida + 4.0).min(c.f.vida); b.x.alvo = Alvo::Nada; true }
            44 => { let (n, t) = self.ia.agressor; if !b.x.dono || b.x.senta || t > 100 || n == b.x.id { return false; } b.x.alvo = Alvo::Bicho(n); true }
            45 => { let (n, t) = self.ia.vitima; if !b.x.dono || b.x.senta || t > 100 || n == b.x.id || self.ia.vistos.iter().any(|v| v.id == n && v.dono) { return false; } b.x.alvo = Alvo::Bicho(n); true }
            58 | 59 | 68 | 69 => { if b.x.acao != Acao::Nada { return true; } if self.acaso(if k.tipo == 59 { 300 } else { 1600 }) != 0 || !b.no_chao || k.tipo == 69 && (c.alvo.is_some() || b.idade < 1200) { return false; } let (a, t) = match k.tipo { 58 => (Acao::Cava, 160), 59 => (Acao::Coaxa, 60), 68 => (Acao::Fareja, 83), _ => { b.x.some = true; (Acao::Cava, 100) } }; b.x.acao = a; b.x.acao_t = t; true }
            66 => { if c.d2 > 64.0 || !matches!(c.na_mao.id, 319 | 320 | 352 | 363..=367 | 423 | 424 | 411 | 412) { return false; } let o = self.jogador.olho(1.0); Self::olha_para(b, o); true }
            78 => { let Some(a) = c.alvo else { return false }; self.vai(b, a.0, k.v, c); true }
            86 => { if !c.agua || (b.idade / 600) % 2 == 0 && !ativa || self.mundo.bloco(c.aqui.mais([0, 1, 0])) == 0 { return false; } b.x.destino = Some([b.pos[0], b.pos[1] + 4.0, b.pos[2]]); b.pressa = 1.0; true }
            _ => false,
        }
    }
    fn pousa_quieto(&mut self, b: &mut Bicho) -> bool { let q = bloco_em(b.pos); let Some(q) = [0, 1, -1, 2, -2].into_iter().map(|y| q.mais([0, y, 0])).find(|q| serve(&self.mundo, *q)) else { return false }; b.pos = [f64::from(q.x) + 0.5, f64::from(q.y), f64::from(q.z) + 0.5]; b.antes = b.pos; b.caminho.clear(); b.x.destino = None; true }
    fn atras_do_pai(&mut self, b: &mut Bicho, c: &Cena, v: f32) -> bool { let Some(p) = self.ia.vistos.iter().filter(|v| v.tipo == b.tipo && !v.bebe && d2(v.pos, b.pos) < 256.0).map(|v| v.pos).min_by(|x, y| d2(*x, b.pos).total_cmp(&d2(*y, b.pos))) else { return false }; if d2(p, b.pos) < 9.0 { return false; } self.vai(b, p, v, c); true }
    fn golpe_no_jogador(&mut self, b: &Bicho, dano: f32) { self.anota_agressor(b.x.id); let antes = self.vida.vida; let seguro = self.atinge(dano, b.pos, Causa::Golpe); self.quem = Some((b.tipo, self.tempo_total)); if seguro { self.ia.golpes.push(Golpe { em: b.x.id, dano: 0.0, de: self.jogador.pos, quem: 0, forca: 0.5, sobe: 0.0 }); if matches!(b.tipo, VINDICADOR | PIGLIN_BRUTO | GUARDA) { self.baixa_escudo(); } } else if self.vida.vida < antes { self.deixa_efeito(b.tipo); self.espinha(b.x.id); } }
    /// Golpe corpo a corpo em quem é o alvo.
    fn bate(&mut self, b: &mut Bicho, dano: f32, forca: f64, sobe: f64) { b.braco = 6; match b.x.alvo { Alvo::Jogador => { self.golpe_no_jogador(b, dano); if sobe > 0.0 && !self.criativo { self.jogador.vel[1] = self.jogador.vel[1].max(sobe); } } Alvo::Bicho(n) => self.ia.golpes.push(Golpe { em: n, dano, de: b.pos, quem: b.x.id, forca, sobe }), Alvo::Nada => {} } }
    fn dispara(&mut self, b: &mut Bicho, a: ([f64; 3], (f64, f64)), i: u16, forca: f64, erro: f64, dano: f64, arco: f64) { let o = b.olho(); let h = libm::sqrt(plano(o, a.0)); self.lanca(o, [a.0[0] - o[0], a.0[1] + a.1.1 * 0.4 - o[1] + h * arco, a.0[2] - o[2]], forca, erro, dano, false, i); if let Some(f) = self.flechas.last_mut() { f.de = b.x.id; } b.braco = 10; }
    /// Persegue e ataca do jeito de cada espécie.
    fn ataca(&mut self, b: &mut Bicho, c: &Cena, v: f32) -> bool {
        let Some(a) = c.alvo else { return false }; let v = if v > 0.0 { v } else { 1.0 }; let d = d2(a.0, b.pos); let dificil = self.dificuldade == 3; Self::olha_para(b, [a.0[0], a.0[1] + a.1.1 * 0.8, a.0[2]]); let forte = match b.tipo { VINDICADOR | PIGLIN_BRUTO => 13.0, VEX => 9.0, ESQ_WITHER | PIGLIN => 8.0, FANTASMA => 2.0, _ if c.f.ataque > 0.0 => c.f.ataque, _ => 3.0 };
        if fnaf::criatura(b.tipo).is_some() { // acerta quando as caixas, com 0,9 de folga, se tocam; o dano não passa por armadura nem dificuldade
            self.vai(b, a.0, v, c); let (l, h) = b.tamanho(); let r = (l + a.1.0) / 2.0 + 0.9; let p = b.pos; if (a.0[0] - p[0]).abs() < r && (a.0[2] - p[2]).abs() < r && a.0[1] < p[1] + h + 0.9 && a.0[1] + a.1.1 > p[1] - 0.9 && b.x.recarga == 0 {
                b.x.recarga = 20; b.braco = 6; let dano = c.f.ataque; if dano > 0.0 { match b.x.alvo { Alvo::Jogador => { self.anota_agressor(b.x.id); self.machuca(dano, false, Causa::Golpe); self.quem = Some((b.tipo, self.tempo_total)); } _ => self.bate(b, dano, 0.0, 0.0) } }
            } return true;
        }
        // de longe: (alcance, ticks entre um e outro)
        let tiro = match b.tipo { Tipo::Esqueleto | ERRANTE => Some((15.0, if dificil { 20 } else { 40 })), ATOLADO | RESSECADO => Some((15.0, if dificil { 50 } else { 70 })), SAQUEADOR => Some((8.0, 50)), PIGLIN if b.x.id % 2 == 0 => Some((8.0, 50)), BLAZE => Some((40.0, 6)), GHAST => Some((64.0, 60)), BRUXA => Some((10.0, 60)), BONECO_NEVE => Some((10.0, 20)), LHAMA => Some((20.0, 40)), BRISA => Some((16.0, 50)), SHULKER => Some((16.0, 50)), GUARDIAO => Some((15.0, 80)), INVOCADOR => Some((12.0, 100)), _ => None };
        if let Some((r, t)) = tiro {
            let perto = d < r * r; if b.tipo == BLAZE && d < 4.0 && b.x.recarga == 0 { b.x.recarga = 20; self.bate(b, 6.0, 0.4, 0.0); return true; }
            if !perto || !b.ve { if b.tipo != SHULKER { self.vai(b, a.0, v, c); } b.x.acao = Acao::Nada; return true; }
            // perto demais, recua; no meio, anda de lado
            if b.tipo == GUARDIAO { b.x.destino = None; } else if c.f.meio == 2 { if Self::parado(b) { self.passeio(b, c, 8, 4, 1.0); } } else if d < 16.0 && !matches!(b.tipo, SHULKER | INVOCADOR | GUARDIAO | BONECO_NEVE) { self.foge(b, c, a.0, 1.0); } else if b.tipo != SHULKER && Self::parado(b) && self.acaso(30) == 0 { self.passeia(b, 3); } else if b.idade % 40 == 0 { b.caminho.clear(); }
            b.yaw = gira_ate(b.yaw, b.olha[0], 20.0); if b.x.recarga > 0 { if b.x.recarga <= 20 && b.x.acao == Acao::Nada { b.x.acao = Acao::Mira; b.x.acao_t = 22; } if b.tipo == GUARDIAO { self.raio_do_guardiao(b, a.0); } return true; } b.x.recarga = t;
            match b.tipo {
                Tipo::Esqueleto | ERRANTE | ATOLADO | RESSECADO => { self.dispara(b, a, 262, 1.6, 14.0 - f64::from(self.dificuldade) * 4.0, 2.0, 0.2); self.toca_em("arco", b.pos, 1.0); } SAQUEADOR | PIGLIN => { self.dispara(b, a, 262, 1.6, 6.0, 2.4, 0.2); self.toca_em("arco", b.pos, 1.0); }
                BLAZE => { b.x.rajada += 1; if b.x.rajada > 3 { b.x.rajada = 0; b.x.recarga = 100; b.x.acao = Acao::Nada; return true; } if b.x.rajada == 1 { b.x.acao = Acao::Mira; b.x.acao_t = 90; b.x.recarga = 60; return true; } self.dispara(b, a, 385, 0.9, 8.0, 5.0, 0.0); self.toca_em("fogo", b.pos, 1.0); }
                GHAST => { self.dispara(b, a, 385, 0.9, 0.0, 6.0, 0.0); if let Some(f) = self.flechas.last_mut() { f.critica = true; } self.som_mob(b, "_raiva"); } BRUXA => { if b.vida < 16.0 && self.acaso(3) == 0 { b.vida = (b.vida + 4.0).min(c.f.vida); self.coracoes(b.pos); return true; } self.dispara(b, a, 374, 0.75, 8.0, 0.0, 0.2); self.toca_em("lanca", b.pos, 0.6); }
                BONECO_NEVE => { self.dispara(b, a, 332, 1.6, 12.0, 0.0, 0.2); self.toca_em("lanca", b.pos, 0.6); } LHAMA => { self.dispara(b, a, 332, 1.5, 10.0, 1.0, 0.2); if let Alvo::Jogador = b.x.alvo { b.x.alvo = Alvo::Nada; b.x.bravo = 0; } } BRISA => { self.dispara(b, a, 332, 1.2, 5.0, 1.0, 0.0); if b.no_chao { let l = libm::sqrt(d).max(0.1); let s = if self.acaso(2) == 0 { 1.0 } else { -1.0 }; b.vel = [-(a.0[2] - b.pos[2]) / l * 0.6 * s, 0.8, (a.0[0] - b.pos[0]) / l * 0.6 * s]; } }
                SHULKER => { self.dispara(b, a, 332, 0.4, 0.0, 4.0, 0.0); if let Some(f) = self.flechas.last_mut() { f.critica = true; } } GUARDIAO => { let q = if dificil { 8.0 } else { 6.0 }; self.bate(b, q, 0.1, 0.0); b.x.recarga = 100; }
                _ => { b.x.acao = Acao::Conjura; b.x.acao_t = 40; self.som_mob(b, "_raiva"); let quantos = self.ia.vistos.iter().filter(|v| v.tipo == VEX && d2(v.pos, b.pos) < 256.0).count(); if quantos < 3 && self.acaso(3) == 0 { b.x.recarga = 340; for _ in 0..3 { let mut n = novo(VEX, [b.pos[0] + self.quebrado() * 2.0 - 1.0, b.pos[1] + 1.0, b.pos[2] + self.quebrado() * 2.0 - 1.0], b.yaw); n.x.alvo = b.x.alvo; self.nascidos.push(n); } } else { self.bate(b, 6.0, 0.1, 0.3); self.nuvem(a.0, 1.0, 0.5, 8); } }
            }
            return true;
        }
        if b.tipo == FANTASMA { if b.x.rajada < 200 { return false; } b.x.destino = Some([a.0[0], a.0[1] + a.1.1 * 0.5, a.0[2]]); b.pressa = 2.2; b.x.rajada += 1; if d < 3.0 { self.bate(b, forte, 0.4, 0.0); b.x.rajada = 1; } else if b.x.por_t < 2 || b.x.rajada > 320 { b.x.rajada = 1; } return true; }
        if b.gelatina() { return false; } if b.tipo == Tipo::Creeper { return false; }
        if b.tipo == GUARDA && b.x.recarga == 0 && (9.0..225.0).contains(&d) && b.x.sem_ver == 0 { b.x.rajada += 1; if b.x.rajada > 60 { b.x.rajada = 0; b.x.recarga = 40; self.bate(b, 10.0, 0.6, 0.3); self.som_mob(b, "_raiva"); let (o, l) = (b.olho(), libm::sqrt(d)); for n in 1..(l as i32).max(2) { let k = f64::from(n) / l; self.nuvem([o[0] + (a.0[0] - o[0]) * k, o[1] + (a.0[1] + 1.0 - o[1]) * k, o[2] + (a.0[2] - o[2]) * k], 0.1, 0.1, 1); } return true; } }
        let l = b.tamanho().0; let alcance = (l * 2.0) * (l * 2.0) + a.1.0; if d < alcance.max(1.2) && (b.pos[1] - a.0[1]).abs() < b.tamanho().1.max(a.1.1) + 0.5 {
            if b.x.recarga == 0 { b.x.recarga = if b.tipo == GUARDA { 18 } else { 20 }; let forte = if b.tipo == GUARDA { 30.0 } else { forte }; match b.tipo { GOLEM_FERRO => { let n = 7.5 + self.acaso(15) as f32; self.bate(b, n, 0.2, 0.4); } DEVASTADOR | HOGLIN | ZOGLIN => self.bate(b, forte, 0.9, 0.4), SAPO => { self.bate(b, 99.0, 0.0, 0.0); b.x.alvo = Alvo::Nada; } ABELHA => { self.bate(b, forte.max(2.0), 0.3, 0.0); b.x.picou = 1; b.x.alvo = Alvo::Nada; b.x.bravo = 0; } _ => self.bate(b, forte, 0.4, 0.0) } }
            b.caminho.clear(); b.x.destino = None; b.yaw = gira_ate(b.yaw, b.olha[0], 20.0); return true;
        }
        if b.tipo == ABELHA && b.x.picou > 0 { return false; } let alto = if c.f.meio == 2 { a.1.1 * 0.5 } else { 0.0 }; self.vai(b, [a.0[0], a.0[1] + alto, a.0[2]], v, c); true
    }
    fn raio_do_guardiao(&mut self, b: &Bicho, p: [f64; 3]) { if b.idade % 3 == 0 { let o = b.olho(); let l = libm::sqrt(d2(o, p)).max(1.0); for n in 0..l as i32 { let k = f64::from(n) / l; self.golpes([o[0] + (p[0] - o[0]) * k, o[1] + (p[1] + 1.0 - o[1]) * k, o[2] + (p[2] - o[2]) * k], 0.05, 0.05, 1, tex::S_CRITICAL_HIT); } } }
    /// Slime, cubo de magma e de enxofre: só andam aos pulos.
    fn pula_mole(&mut self, b: &mut Bicho, c: &Cena) {
        let t = b.x.tam.max(1); if let Some(a) = c.alvo { b.yaw = gira_ate(b.yaw, rumo(b.pos, a.0), 10.0); let toque = f64::from(t) * 0.3 + 0.5; if (t > 1 || b.tipo == MAGMA) && b.x.recarga == 0 && plano(a.0, b.pos) < toque * toque && (a.0[1] - b.pos[1]).abs() < b.tamanho().1 + 0.5 && b.tipo != CUBO_ENXOFRE { b.x.recarga = 10; self.bate(b, f32::from(t) + if b.tipo == MAGMA { 2.0 } else { 0.0 }, 0.3, 0.0); } } else if self.acaso(70) == 0 { b.yaw += self.acaso(180) as f32 - 90.0; } b.olha = [b.yaw, 0.0]; b.pressa = 1.0;
        if b.no_chao { if b.x.rajada > 0 { b.x.rajada -= 1; } else { let n = 10 + self.acaso(20); b.x.rajada = if c.alvo.is_some() { n / 3 } else { n } * if b.tipo == MAGMA { 4 } else { 1 }; b.vel[1] = 0.42 + if b.tipo == MAGMA { f64::from(t) * 0.1 } else { 0.0 }; b.x.salta = true; self.som_mob(b, "_pulo"); } }
    }
    /// Leva o corpo até o próximo ponto e cuida da física de quem nada ou voa.
    fn anda_mob(&mut self, b: &mut Bicho, c: &Cena) {
        if b.gelatina() { let anda = !b.no_chao || b.x.salta; if anda && !c.agua { let r = f64::from(b.yaw).to_radians(); let v = f64::from(c.f.vel.max(0.2)) * 0.6; b.vel[0] = -libm::sin(r) * v; b.vel[2] = libm::cos(r) * v; } self.fisica(b, 0.0); return; }
        if solto(c) { self.nada_ou_voa(b, c); return; } b.x.destino = None; let mut frente = 0.0;
        if let Some(&p) = b.caminho.first() {
            let q = [f64::from(p.x) + 0.5, f64::from(p.y), f64::from(p.z) + 0.5]; let folga = (b.tamanho().0 * 0.4).max(0.35); if plano(q, b.pos) < folga * folga && (b.pos[1] - q[1]).abs() < 1.3 { b.caminho.remove(0); b.preso = 0; }
            else { b.yaw = gira_ate(b.yaw, rumo(b.pos, q), 30.0); frente = 1.0; b.preso += 1; if b.preso > 60 { b.caminho.clear(); b.preso = 0; } if c.alvo.is_none() && b.x.olha_t == 0 { b.olha = [b.yaw, 0.0]; } if q[1] > b.pos[1] + 0.6 && plano(q, b.pos) < 2.0 && b.no_chao { b.vel[1] = 0.42; } }
        }
        let d = volta(b.olha[0] - b.yaw); if d.abs() > 75.0 { b.yaw += d - 75.0 * d.signum(); } if frente == 0.0 && d.abs() > 10.0 && b.idade % 40 < 10 { b.yaw = gira_ate(b.yaw, b.olha[0], 10.0); } if b.tipo == COELHO && frente > 0.0 && b.no_chao && b.vel[1] <= 0.0 { b.vel[1] = 0.3; } self.fisica(b, frente);
    }
    fn nada_ou_voa(&mut self, b: &mut Bicho, c: &Cena) {
        let voa = c.f.meio == 2; let v = f64::from(if voa { if c.f.no_ar > 0.0 { c.f.no_ar } else { c.f.vel } } else if c.f.na_agua > 0.0 { c.f.na_agua } else { c.f.vel * 0.5 }.clamp(0.02, 0.6)) * b.pressa.clamp(0.3, 3.0);
        if let Some(p) = b.x.destino { let q = [p[0] - b.pos[0], p[1] - b.pos[1], p[2] - b.pos[2]]; let l = libm::sqrt(d2(p, b.pos)); if l < 0.6 { b.x.destino = None; } else { for i in 0..3 { b.vel[i] += q[i] / l * v * 0.11; } b.yaw = gira_ate(b.yaw, rumo(b.pos, p), 12.0); if c.alvo.is_none() && b.x.olha_t == 0 { b.olha = [b.yaw, if b.tipo.0 >= 8 { -(libm::atan2(q[1], libm::sqrt(plano(p, b.pos)).max(0.01)).to_degrees()) as f32 } else { 0.0 }]; } b.preso += 1; if b.preso > 160 { b.preso = 0; b.x.destino = None; } } } else { b.preso = 0; }
        self.leva_solto(b, voa);
    }
    /// Movimento sem peso: água ou ar.
    fn leva_solto(&mut self, b: &mut Bicho, voa: bool) {
        let (l, a) = b.tamanho(); let d = b.vel; let (r, chao) = if b.tipo == VEX { for i in 0..3 { b.pos[i] += d[i]; } (d, false) } else { move_caixa(&self.mundo, &mut b.pos, l, a, d, 0.0, false) }; let bate = (0..3).any(|i| r[i] != d[i]); for i in 0..3 { if r[i] != d[i] { b.vel[i] = 0.0; } } b.vel = b.vel.map(|v| v * 0.9); if bate { if voa && (r[0] != d[0] || r[2] != d[2]) { b.vel[1] += 0.08; } else { b.x.destino = None; } } b.no_chao = chao; b.queda = 0.0;
        // na tona quem nada não passa da água
        if !voa && !agua(self.mundo.bloco(bloco_em([b.pos[0], b.pos[1] + a * 0.7, b.pos[2]]))) && b.vel[1] > 0.0 && b.vel[1] < 0.3 { b.vel[1] = 0.0; }
        let (x, z) = (b.pos[0] - b.antes[0], b.pos[2] - b.antes[2]); let w = (libm::sqrt(x * x + z * z) as f32 * 4.0).min(1.0); b.quanto += (w - b.quanto) * 0.4; b.anda += b.quanto;
    }
    /// O jogador montado manda no animal.
    fn guia(&mut self, b: &mut Bicho, c: &Cena) {
        let m = self.ia.cmd; b.x.alvo = Alvo::Nada; b.caminho.clear(); b.x.destino = None;
        if matches!(b.tipo, CAVALO | BURRO | MULA | LHAMA | CAVALO_ZUMBI) && !b.x.dono { // ainda selvagem: corre à toa e decide se aceita
            if b.caminho.is_empty() && b.idade % 10 == 0 { self.passeia(b, 6); } b.pressa = 1.4; b.x.rajada += 1; if b.x.rajada > 50 { b.x.rajada = 0; if self.acaso(100) < u32::from(b.x.calma) { b.x.dono = true; self.coracoes(b.pos); } else { b.x.calma = (b.x.calma + 5).min(100); self.fumaca(b.pos, 1.0, 1.5, 6, 1.0); let p = b.pos; self.desce(p); self.som_mob(b, "_raiva"); return; } } b.yaw += self.acaso(21) as f32 - 10.0; self.fisica(b, 0.6);
        } else {
            b.yaw = self.jogador.yaw; b.olha = [b.yaw, self.jogador.pitch.clamp(-40.0, 40.0)]; let f = f64::from(m.mover[1]).clamp(-0.4, 1.0); b.pressa = 1.0;
            if solto(c) { let d = direcao(self.jogador.yaw, if c.f.meio == 2 { self.jogador.pitch } else { self.jogador.pitch }); let v = f64::from(if c.f.meio == 2 { c.f.no_ar.max(0.15) } else { c.f.na_agua.max(0.15) }) * 0.25; for i in 0..3 { b.vel[i] += f64::from(d[i]) * f * v; } if m.pular { b.vel[1] += v; } self.leva_solto(b, c.f.meio == 2); }
            else { let agora = if b.tipo == CAMINHANTE && matches!(id(self.mundo.bloco(c.aqui)), LAVA | LAVA_CORRE) { b.vel[1] = 0.1; 1.0 } else { 1.0 }; if m.pular && b.no_chao { b.vel[1] = match b.tipo { CAVALO | CAVALO_ESQ | CAVALO_ZUMBI => 0.65, BURRO | MULA => 0.5, _ => 0.42 }; } b.pressa = agora; self.fisica(b, f); }
        }
        let alto = b.tamanho().1 * if b.tipo == GHAST_FELIZ { 1.0 } else { 0.78 }; let j = &mut self.jogador; j.antes = j.pos; j.pos = [b.pos[0], b.pos[1] + alto - 0.45, b.pos[2]]; if b.tipo == GHAST_FELIZ { j.pos[1] = b.pos[1] + alto; } j.vel = [0.0; 3]; j.queda = 0.0; j.no_chao = true;
    }
    /// Item da mão em um mob do pacote.
    pub fn trata_mob(&mut self, n: usize, mao: usize) -> bool {
        let Some(m) = mobs::mobs() else { return false }; let i = self.posse.inv[mao]; let b = &mut self.bichos[n]; let esp = m.de(b.tipo); let f = b.fase(esp).clone(); let q = b.pos; let cheio = b.vida_cheia(); let pose = !i.vazia();
        if i.id == 383 && i.dano == u16::from(b.tipo.0) && esp.fases[1].is_some() { let t = b.tipo; self.atende_ovo(t, q, true); self.consome(mao); return true; }
        if i.id == 383 { return false; }
        // doma
        if !b.x.dono && b.cresce >= 0 && tem(&f.doma, i) && b.x.alvo == Alvo::Nada { let deu = self.chance(f.chance.clamp(0.1, 1.0)); let b = &mut self.bichos[n]; if deu { b.x.dono = true; b.x.senta = !matches!(b.tipo, PAPAGAIO); b.vida = b.vida_cheia(); b.caminho.clear(); b.x.bravo = 0; self.coracoes(q); } else { self.fumaca(q, 0.6, 0.8, 5, 1.0); } self.consome(mao); return true; }
        if b.x.dono && b.vida < cheio && pose && (tem(&f.cria, i) || matches!(b.tipo, LOBO | GATO) && b.tipo.comida(i)) { b.vida = (b.vida + 4.0).min(cheio); self.coracoes(q); self.consome(mao); return true; }
        if matches!(b.tipo, CAVALO | BURRO | MULA | LHAMA) && !b.x.dono && matches!(i.id, 260 | 296 | 353 | 170) { b.x.calma = (b.x.calma + if i.id == 260 { 6 } else { 5 }).min(100); if b.x.calma >= 100 { b.x.dono = true; } self.coracoes(q); self.consome(mao); return true; }
        if b.tipo.comida(i) && (b.x.dono || b.cresce < 0 || !matches!(b.tipo, LOBO | GATO | CAVALO | BURRO | LHAMA)) { if b.cresce < 0 { b.cresce = (b.cresce + b.cresce.abs() / 10).min(0); } else if b.cresce == 0 && b.amor == 0 && esp.fases[1].is_some() { b.amor = 600; } else { return false; } self.consome(mao); self.coracoes(q); return true; }
        match (b.tipo, i.id) {
            (VACOGUMELO, 359) if b.cresce >= 0 => { let c = if b.x.var == 1 { 39 } else { 40 }; b.tipo = Tipo::Vaca; b.x.var = 0; self.toca_em("tosa", q, 1.0); self.solta_item([q[0], q[1] + 1.0, q[2]], [0.0, 0.2, 0.0], pilha(c, 0, 5), 10); self.gasta(mao, 1); return true; }
            (VACOGUMELO, 281) if b.cresce >= 0 => { self.troca_por(mao, pilha(282, 0, 1)); return true; } (VACOGUMELO | CABRA, 325) if b.cresce >= 0 => { self.troca_por(mao, pilha(335, 0, 1)); return true; }
            (GOLEM_FERRO, 265) if b.vida < cheio => { b.vida = (b.vida + 25.0).min(cheio); self.consome(mao); return true; } _ => {}
        }
        if b.x.dono && matches!(b.tipo, LOBO | GATO | PAPAGAIO) { b.x.senta = !b.x.senta; b.caminho.clear(); b.x.destino = None; b.x.alvo = Alvo::Nada; return true; }
        let monta = f.tem(MONTAVEL) || esp.fases[2].as_ref().is_some_and(|f| f.tem(MONTAVEL)) || matches!(b.tipo, CAVALO | BURRO | MULA | CAMELO | CAVALO_ESQ | CAVALO_ZUMBI | GHAST_FELIZ | CAMINHANTE);
        if monta && b.cresce >= 0 && b.vida > 0.0 && !matches!(b.tipo, DEVASTADOR | HOGLIN | ZOGLIN | Tipo::Galinha | Tipo::Aranha) && !b.tipo.hostil() { b.x.senta = false; b.x.rajada = 0; b.x.acao = Acao::Nada; self.ia.montado = b.x.id; self.ia.desmonta = false; self.jogador.agachado = false; self.jogador.voando = false; return true; } false
    }
    fn troca_por(&mut self, mao: usize, c: Pilha) { if self.criativo { return; } self.posse.inv[mao].tira(1); if self.posse.inv[mao].vazia() { self.posse.inv[mao] = c; } else { let r = self.posse.guarda(c); if !r.vazia() { self.joga(r); } } }
    /// Slimes maiores viram menores quando somem.
    pub fn divide(&mut self, b: &Bicho) { if !b.gelatina() || b.x.tam < 2 { return; } for i in 0..2 + self.acaso(3) { let l = f64::from(b.x.tam) / 4.0; let mut n = novo(b.tipo, [b.pos[0] + (f64::from(i % 2) - 0.5) * l, b.pos[1] + 0.5, b.pos[2] + (f64::from(i / 2) - 0.5) * l], self.acaso(360) as f32); n.x.tam = b.x.tam / 2; n.vida = n.vida_cheia(); self.nascidos.push(n); } }
    /// Quatro blocos de ferro ou dois de neve com uma abóbora em cima viram golem.
    pub fn golem(&mut self, p: BlockPos) {
        if mobs::mobs().is_none() { return; } let em = |g: &Self, d: [i32; 3]| id(g.mundo.bloco(p.mais(d))); let (a, b) = (em(self, [0, -1, 0]), em(self, [0, -2, 0])); let pes = [f64::from(p.x) + 0.5, f64::from(p.y) - 2.0, f64::from(p.z) + 0.5];
        if a == 80 && b == 80 { for y in 0..3 { self.tira(p.mais([0, -y, 0])); } self.cria(BONECO_NEVE, pes); } else if a == 42 && b == 42 { for d in [[1, 0, 0], [0, 0, 1]] { let (x, y) = ([d[0], -1, d[2]], [-d[0], -1, -d[2]]); if em(self, x) == 42 && em(self, y) == 42 { for q in [[0; 3], [0, -1, 0], [0, -2, 0], x, y] { self.tira(p.mais(q)); } self.cria(GOLEM_FERRO, pes); return; } } }
    }
    /// Quem nasce sozinho, pela lista do bioma. Falso sem o pacote.
    pub fn nasce_pacote(&mut self) -> bool {
        let Some(m) = mobs::mobs() else { return false }; let (cx, cz) = self.chunk_atual(); let j = self.jogador.pos; let r = self.raio.min(7); let mut n = [0u32; 7]; for b in &self.bichos { let c = if b.tipo.hostil() { 1 } else if b.tipo == MORCEGO { 2 } else if b.tipo == AXOLOTE { 6 } else if b.passageiro() { 4 } else if d2(b.pos, j) < 9216.0 { 0 } else { continue }; n[c] += 1; }
        for x in -r..=r { for z in -r..=r { let (x, z) = (cx + x, cz + z); if self.povoados.contains(&(x, z)) || !self.mundo.chunk(x, z).is_some_and(|c| c.iluminado) { continue; } self.povoados.insert((x, z)); if self.acaso(10) == 0 { self.leva_grupo(m, 0, x, z); } } }
        let em = |g: &mut Self, r: i32| (cx + g.acaso(2 * r as u32 + 1) as i32 - r, cz + g.acaso(2 * r as u32 + 1) as i32 - r);
        if self.tempo_total % 400 == 0 && n[0] < 10 { let (x, z) = em(self, 4); self.leva_grupo(m, 0, x, z); } if self.tempo_total % 4 == 0 { for (c, max) in [(3, 4), (4, 14), (5, 14), (6, 3)] { let q = if c == 3 || c == 5 { n[4] } else { n[c as usize] }; if q < max { let (x, z) = em(self, r); self.leva_grupo(m, c, x, z); } } if n[2] < 5 { let (x, z) = em(self, r); self.leva_grupo(m, 2, x, z); } }
        if self.dificuldade > 0 && self.regra.liga(crate::comandos::MONSTROS) && n[1] < self.maximo_de_maus() { for _ in 0..6 { let (x, z) = em(self, r); self.leva_grupo(m, 1, x, z); }
            // fantasmas: depois de três dias sem dormir, a céu aberto
            if self.acordado >= 72000 && self.tempo_total % 1200 == 0 && self.escuro() > 8 && self.mundo.luz(bloco_em(self.jogador.olho(1.0))) & 15 == 15 && self.acaso(self.acordado) >= 72000 { for _ in 0..1 + self.acaso(u32::from(self.dificuldade) + 1) { let p = [j[0] + self.acaso(21) as f64 - 10.0, j[1] + 20.0 + self.acaso(14) as f64, j[2] + self.acaso(21) as f64 - 10.0]; self.cria(FANTASMA, p); } } }
        true
    }
    /// Na escuridão profunda nada nasce sozinho.
    pub fn pode_monstro(&self, p: BlockPos) -> bool { p.y > 40 || self.ger.bioma_do_fundo(p.x, p.y, p.z) != Some(crate::subsolo::ESCURIDAO) }
    /// Geradores de criaturas das salas: a menos de 16 blocos do jogador, soltam até quatro por vez.
    pub fn gaiolas_tick(&mut self) {
        if self.tempo_total % 10 != 0 || !self.nascem { return; } let (cx, cz) = self.chunk_atual(); let mut l: Vec<[i32; 3]> = Vec::new(); for z in -1..=1 { for x in -1..=1 { if let Some(c) = self.mundo.chunk(cx + x, cz + z) { l.extend(&c.gaiolas); } } }
        for g in l {
            let p = BlockPos { x: g[0], y: g[1], z: g[2] }; let c = [f64::from(g[0]) + 0.5, f64::from(g[1]) + 0.5, f64::from(g[2]) + 0.5]; if id(self.mundo.bloco(p)) != 52 || d2(c, self.jogador.pos) > 256.0 { continue; }
            let q = core::array::from_fn(|i| c[i] + f64::from(self.acaso(100)) * 0.012 - 0.6); self.chama(q);
            if self.dificuldade == 0 || self.acaso(50) != 0 { continue; } let t = match (g[0] ^ g[1] * 7 ^ g[2] * 3) & 3 { 0 | 1 => Tipo::Zumbi, 2 => Tipo::Esqueleto, _ => Tipo::Aranha }; if self.bichos.iter().filter(|b| b.tipo == t && d2(b.pos, c) < 81.0).count() >= 6 { continue; }
            for _ in 0..4 { let q = BlockPos { x: g[0] + self.acaso(9) as i32 - 4, y: g[1] + self.acaso(3) as i32 - 1, z: g[2] + self.acaso(9) as i32 - 4 }; if self.mundo.carregado(q) && serve(&self.mundo, q) && !agua(self.mundo.bloco(q)) && self.mundo.luz(q) >> 4 == 0 && i32::from(self.mundo.luz(q) & 15) - self.escuro() <= 7 { self.cria(t, [f64::from(q.x) + 0.5, f64::from(q.y), f64::from(q.z) + 0.5]); } }
        }
    }
    fn leva_grupo(&mut self, m: &mobs::Mobs, classe: u8, cx: i32, cz: i32) {
        let Some(k) = self.mundo.chunk(cx, cz).filter(|c| c.iluminado) else { return }; let teto = k.s.len() as i32 * 16; let bio = k.bioma[136]; 
        if classe == 6 { // axolotes só nas cavernas exuberantes
            let (x, z) = (cx * 16 + self.acaso(16) as i32, cz * 16 + self.acaso(16) as i32); let y = crate::mundo::FUNDO + 1 + self.acaso(127) as i32; if self.ger.bioma_do_fundo(x, y, z) != Some(crate::subsolo::EXUBERANTE) { return; }
            for _ in 0..4 { let p = BlockPos { x: x + self.acaso(5) as i32 - 2, y, z: z + self.acaso(5) as i32 - 2 }; if self.mundo.carregado(p) && agua(self.mundo.bloco(p)) { self.cria(AXOLOTE, [f64::from(p.x) + 0.5, f64::from(p.y), f64::from(p.z) + 0.5]); } } return;
        }
        let Some((_, l)) = m.biomas.get(&bio) else { return }; let tot: u32 = l.iter().filter(|q| q.classe == classe).map(|q| q.peso).sum(); if tot == 0 || teto == 0 { return; } let mut r = self.acaso(tot); let Some(q) = l.iter().filter(|q| q.classe == classe).find(|q| if r < q.peso { true } else { r -= q.peso; false }).copied() else { return };
        let t = Tipo(q.mob); let quantos = u32::from(q.de) + self.acaso(u32::from(q.a.saturating_sub(q.de)) + 1); let (mut x, mut z) = (cx * 16 + self.acaso(16) as i32, cz * 16 + self.acaso(16) as i32); let y = crate::mundo::FUNDO + 1 + self.acaso(teto as u32) as i32; let mut feitos = 0;
        for _ in 0..quantos * 3 { if feitos >= quantos.min(8) { break; }
            let p = BlockPos { x, y, z }; x += self.acaso(6) as i32 - self.acaso(6) as i32; z += self.acaso(6) as i32 - self.acaso(6) as i32; if !self.mundo.carregado(p) { continue; } let g = &self.mundo;
            let p = if classe == 0 { let Some(y) = (1..200).rev().find(|y| g.reg.solido(g.bloco(BlockPos { y: *y, ..p }))) else { continue }; BlockPos { y: y + 1, ..p } } else { p }; let b = g.bloco(p); let chao = g.bloco(p.mais([0, -1, 0])); let l = g.luz(p); let (ceu, bloco) = (i32::from(l & 15), i32::from(l >> 4)); let c = [f64::from(p.x) + 0.5, f64::from(p.y), f64::from(p.z) + 0.5];
            let perto = d2(c, self.jogador.pos); let molhado = agua(b) && agua(g.bloco(p.mais([0, 1, 0]))); let bom = match classe {
                0 => serve(g, p) && !agua(b) && bloco.max(ceu) > 8 && (t != TARTARUGA || p.y < crate::gerador::MAR + 4 && id(chao) == AREIA) && match t { COELHO | URSO | CABRA | TARTARUGA | RAPOSA | LOBO => g.reg.tapa(chao) || id(chao) == AREIA, _ => id(chao) == GRAMA || g.reg.tapa(chao) && !matches!(id(chao), PEDRA | AREIA) },
                1 => { if perto < 576.0 || bloco > 0 || !self.pode_monstro(p) { continue; } let escuro = ceu <= self.acaso(32) as i32 && ceu - self.escuro() <= self.acaso(8) as i32; let g = &self.mundo; escuro && if t == AFOGADO { molhado && if bio == crate::biomas::RIO || bio == crate::biomas::RIO_GELADO { self.acaso(15) == 0 } else { p.y < 58 && self.acaso(40) == 0 } } else { serve(g, p) && !agua(b) && g.reg.tapa(chao) && id(chao) != MATRIZ && (t != SLIME || (bio == 6 && p.y > 50 && p.y < 70 || p.y < 40 && (cx.wrapping_mul(4_987_142) ^ cz.wrapping_mul(389_711)).rem_euclid(10) == 3)) } }
                2 => p.y < 63 && b == 0 && bloco.max(ceu) <= 4 && perto > 256.0, 5 => molhado && p.y < 30 && bloco.max(ceu) == 0, 6 => molhado && p.y < 63, _ => { let faixa = if mobs::NOMES.get(usize::from(t.0)) == Some(&"nautilus") { 38..=58 } else { 50..=63 }; faixa.contains(&p.y) && agua(b) && agua(g.bloco(p.mais([0, 1, 0]))) && agua(chao) && perto > 576.0 } };
            if bom { let t = if t == Tipo::Aranha || t == Tipo::Zumbi || t == Tipo::Esqueleto || t == Tipo::Creeper || t.0 < 8 || m.esp.len() > t.0 as usize { t } else { continue }; self.cria(t, c); feitos += 1; }
        }
    }
}
trait Quadrado { fn powi_2(self) -> f64; }
impl Quadrado for f64 { fn powi_2(self) -> f64 { self * self } }
/// Está no meio onde se move sem peso.
fn solto(c: &Cena) -> bool { let _ = c.esp; c.f.meio == 2 || c.agua && matches!(c.f.meio, 1 | 3) }
/// Este sai com o modelo do pacote. Os de sempre com desenho próprio ficam com o deles.
pub fn com_modelo(b: &Bicho) -> bool { mobs::mobs().is_some() && (b.tipo.0 >= 8 || matches!(b.tipo, Tipo::Vaca | Tipo::Porco | Tipo::Galinha) || b.cresce < 0 && matches!(b.tipo, Tipo::Ovelha | Tipo::Zumbi)) }
/// Malha animada de um mob do pacote com os pés em `pes`. Devolve a mão.
#[allow(clippy::too_many_arguments)]
pub fn desenha(b: &Bicho, est: &mut Anima, montado: bool, pes: [f32; 3], parcial: f32, luz: f32, minimo: f32, v: &mut Vec<crate::gui::Vert>, claro: &mut Vec<crate::gui::Vert>) -> Option<Mat4> {
    let m = mobs::mobs()?; let e = m.de(b.tipo); let f = b.fase(e); let yaw = b.yaw_antes + volta(b.yaw - b.yaw_antes) * parcial; let vivo = b.vida > 0.0; let mut q: Dados = [0.0; NC]; let mut poe = |c: C, v: f32| q[c as usize] = v; let sim = |b: bool| if b { 1.0 } else { 0.0 };
    let t = (b.idade as f32 + parcial) / 20.0; let passo = d2(b.pos, b.antes); let vel = libm::sqrt(passo) as f32 * 20.0; let raiva = b.x.alvo != Alvo::Nada || b.x.bravo > 0; let anda = b.quanto > 0.05; let a = b.x.acao; let nada = f.meio == 1 || f.meio == 3 && b.molhado;
    poe(C::LifeTime, t); poe(C::TimeStamp, b.idade as f32); poe(C::ModifiedDistanceMoved, b.anda - b.quanto * (1.0 - parcial)); poe(C::ModifiedMoveSpeed, b.quanto); poe(C::WalkDistance, b.anda * 0.25); poe(C::GroundSpeed, vel); poe(C::VerticalSpeed, ((b.pos[1] - b.antes[1]) * 20.0) as f32); poe(C::FrameAlpha, parcial);
    if vivo { let (x, y) = (b.olha[1].clamp(-40.0, 40.0), volta(b.olha[0] - yaw).clamp(-75.0, 75.0)); poe(C::TargetXRotation, x); poe(C::TargetYRotation, y); poe(C::HeadXRotation, x); poe(C::HeadYRotation, y); if solto_de(f, b) { poe(C::BodyXRotation, x); } } poe(C::BodyYRotation, yaw);
    poe(C::IsBaby, sim(b.cresce < 0)); poe(C::IsOnGround, sim(b.no_chao)); poe(C::IsInWater, sim(b.molhado)); poe(C::IsInWaterOrRain, sim(b.molhado)); poe(C::IsSwimming, sim(nada)); poe(C::SwimAmount, sim(nada && b.molhado)); poe(C::IsAngry, sim(raiva)); poe(C::IsTamed, sim(b.x.dono)); poe(C::HasTarget, sim(b.x.alvo != Alvo::Nada)); poe(C::IsMoving, sim(anda)); poe(C::IsSprinting, sim(anda && b.pressa > 1.25)); poe(C::IsJumping, sim(!b.no_chao && b.vel[1] > 0.0)); poe(C::IsAlive, sim(vivo)); poe(C::Health, b.vida); poe(C::HurtTime, b.golpe as f32); poe(C::IsOnFire, sim(b.fogo > 0)); poe(C::DeathTicks, b.morte as f32); poe(C::ModelScale, 1.0); poe(C::DistanceFromCamera, libm::sqrtf(pes.iter().map(|v| v * v).sum()));
    let senta = b.x.senta || a == Acao::Senta; poe(C::IsSitting, sim(senta)); poe(C::SitAmount, sim(senta)); poe(C::IsSleeping, sim(a == Acao::Dorme)); poe(C::LieAmount, sim(a == Acao::Dorme)); poe(C::IsPlayingDead, sim(a == Acao::Finge)); poe(C::IsCroaking, sim(a == Acao::Coaxa)); poe(C::IsRoaring, sim(a == Acao::Ruge)); poe(C::IsSniffing, sim(a == Acao::Fareja)); poe(C::IsDigging, sim(a == Acao::Cava)); poe(C::IsCasting, sim(a == Acao::Conjura)); poe(C::IsEating, sim(a == Acao::Come)); poe(C::IsCharging, sim(a == Acao::Mira || b.tipo == VEX && raiva)); poe(C::FacingTargetToRangeAttack, sim(b.ve && b.segura().is_some_and(|i| i.id == 261))); poe(C::IsAttacking, sim(b.braco > 0)); poe(C::IsDelayedAttacking, sim(b.braco > 0)); poe(C::IsUsingItem, sim(a == Acao::Mira)); poe(C::IsResting, 0.0); poe(C::IsGrazing, 0.0); poe(C::IsSaddled, sim(montado)); poe(C::TailAngle, if b.x.dono { 55.0 - (1.0 - (b.vida / b.vida_cheia()).min(1.0)) * 80.0 } else { 0.0 });
    let l = &b.x.lula; let entre = |v: [f32; 2]| v[0] + (v[1] - v[0]) * parcial; poe(C::Tentaculo, entre(l.tenta).to_degrees()); poe(C::Segura, sim(b.segura().is_some())); poe(C::Mira, sim(a == Acao::Mira)); poe(C::GolemBate, if b.braco > 0 { b.braco as f32 * 10.0 / 6.0 } else { 0.0 }); poe(C::NadoPeixe, t * if b.molhado { 22.9 } else { 38.0 }); poe(C::Asa, if b.no_chao { 0.0 } else { (libm::sinf(t * 30.0) + 1.0) * 57.3 });
    let var = f32::from(b.x.var); match b.tipo { SLIME | MAGMA | CUBO_ENXOFRE => { poe(C::Variant, f32::from(b.x.tam.max(1))); let s = if b.no_chao { -0.1 } else { 0.5 }; poe(C::CurrentSquishValue, s); poe(C::PreviousSquishValue, s); } CAVALO => { poe(C::Variant, f32::from(b.x.var & 15)); poe(C::MarkVariant, f32::from(b.x.var >> 4)); } ALDEAO | ALDEAO_ZUMBI => { poe(C::MarkVariant, f32::from(b.x.var & 15)); poe(C::Variant, f32::from(b.x.var >> 4)); poe(C::SkinId, (b.x.id % 6) as f32); } _ => { poe(C::Variant, var); if b.tipo.0 < 4 { poe(C::MarkVariant, f32::from(b.x.clima.max(1))); } } }
    if b.tipo == TATU { poe(C::Propriedade, if a == Acao::Enrola { 5.0 } else { 4.0 }); } if b.tipo == Tipo::Ovelha { poe(C::IsSheared, sim(b.tosada)); }
    let golpe = if b.braco > 0 { ((6 - b.braco.min(6)) as f32 + parcial) / 6.0 } else { 0.0 }; let estado = if b.tipo.0 >= fnaf::CRIATURAS { match a { Acao::Susto => 1.0, Acao::Duto => 2.0, _ => 0.0 } } else if senta { 2.0 } else if a == Acao::Dorme { 4.0 } else if anda && b.pressa > 1.25 { 1.0 } else { 3.0 }; let cai = if vivo { 0.0 } else { libm::sqrtf(((b.morte as f32 + parcial - 1.0) / 20.0 * 1.6).clamp(0.0, 1.0)) * core::f32::consts::FRAC_PI_2 }; let tinge = if b.golpe > 0 || !vivo { 0xFFFF_7070 } else { !0 }; let k = f.escala.max(0.05) / 16.0;
    if matches!(b.tipo, MOLUSCO | MOLUSCO_BRILHA) {
        // gira pelo meio do corpo, como no Java, em vez de pelos pés
        let (deita, roda) = (entre(l.deita).to_radians(), entre(l.roda).to_radians()); let sobe = if b.cresce < 0 { -17.8 } else { -13.3 };
        return mobs::desenha(m.fonte(b.tipo, minimo), &mut q, est, [golpe, estado], |s| vezes(&move_por([pes[0], pes[1] + if b.cresce < 0 { 0.25 } else { 0.5 }, pes[2]]), &vezes(&gira(1, (180.0 - yaw).to_radians()), &vezes(&gira(2, cai), &vezes(&gira(0, deita), &vezes(&gira(1, roda), &vezes(&escala([-k * s[0], -k * s[1], k * s[2]]), &move_por([0.0, sobe, -1.8]))))))), luz, tinge, v, claro);
    }
    mobs::desenha(m.fonte(b.tipo, minimo), &mut q, est, [golpe, estado], |s| vezes(&move_por(pes), &vezes(&gira(1, (180.0 - yaw).to_radians()), &vezes(&gira(2, cai), &vezes(&escala([-k * s[0], -k * s[1], k * s[2]]), &move_por([0.0, -24.0, 0.0]))))), luz, tinge, v, claro)
}
fn solto_de(f: &Fase, b: &Bicho) -> bool { f.meio == 2 || b.molhado && matches!(f.meio, 1 | 3) }
/// Campos a mais na linha salva: variante, clima, tamanho, dono, sentado, calma.
pub fn texto(x: &Extra) -> String { format!("{} {} {} {} {} {}", x.var, x.clima, x.tam, u8::from(x.dono), u8::from(x.senta), x.calma) }
pub fn le(v: &[f64]) -> Extra { Extra { var: v[0] as u8, clima: (v[1] as u8).min(3), tam: (v[2] as u8).min(8), dono: v[3] == 1.0, senta: v[4] == 1.0, calma: (v[5] as u8).min(100), ..Default::default() } }
#[cfg(test)]
mod testes {
    use super::*; use crate::{jogo::testes::{passa, plano}, mobs::{de_teste, guarda}};
    fn meta(tipo: u8, v: f32, d: f32, a: f32, sim: u64) -> Meta { Meta { tipo, v, d, a, sim, ..Default::default() } }
    /// Pacote inventado, com números próprios.
    fn pacote() { guarda(de_teste(|n, e| { let f = e.fases[0].as_mut().unwrap(); match n {
        "wolf" => { f.vida = 8.0; f.vel = 0.3; f.doma = vec![(352, 0)]; f.chance = 1.0; f.metas = vec![meta(15, 1.0, 0.0, 0.0, 0), meta(44, 1.0, 16.0, 0.0, 0), meta(45, 1.0, 16.0, 0.0, 0), meta(9, 1.0, 16.0, 0.0, 0), meta(8, 1.2, 0.0, 0.0, 0), meta(14, 1.2, 10.0, 2.0, 0)]; let mut d = f.clone(); d.vida = 40.0; e.fases[2] = Some(d); }
        "horse" => { f.larg = 1.4; f.alt = 1.6; f.vida = 20.0; f.marcas = MONTAVEL; } "slime" => { f.larg = 0.52; f.alt = 0.52; f.familia = MONSTRO; f.metas = vec![meta(28, 1.0, 0.0, 0.0, 0)]; }
        "enderman" => { f.alt = 2.9; f.vida = 40.0; f.familia = MONSTRO; f.metas = vec![meta(8, 1.0, 0.0, 0.0, 0)]; } "cod" => { f.meio = 1; f.na_agua = 0.1; f.metas = vec![meta(16, 1.0, 8.0, 0.0, 0)]; } "blaze" => { f.familia = MONSTRO; f.meio = 0; f.marcas = NAO_QUEIMA; f.alcance = 40.0; f.metas = vec![meta(12, 1.0, 16.0, 0.0, 0)]; }
        "iron_golem" => { f.larg = 1.4; f.alt = 2.9; f.vida = 100.0; f.firme = 1.0; f.metas = vec![meta(8, 1.0, 0.0, 0.0, 0), meta(10, 1.0, 16.0, 0.0, 0)]; } "bee" => { f.meio = 2; f.no_ar = 0.15; f.metas = vec![meta(21, 1.0, 8.0, 0.0, 0)]; } _ => {} } })); }
    fn com(t: Tipo, q: [f64; 3]) -> Jogo { pacote(); let mut g = plano(); g.tempo = 18000; g.nascem = false; g.atende_ovo(t, q, false); g }
    #[test]
    fn nomes_batem_com_a_lista() { assert_eq!((LOBO.0 as usize, mobs::NOMES[LOBO.0 as usize]), (78, "wolf")); for (n, p) in [(ENDERMAN, "Enderman"), (LOBO, "Lobo"), (ALDEAO, "Aldeão"), (CAMINHANTE, "Caminhante"), (TRACA, "Traça"), (Tipo(84), "Queimado de gelo"), (PEIXE_TROPICAL, "Peixe tropical vivo"), (ZOGLIN, "Zoglin"), (BURRO, "Burro")] { assert_eq!(n.nome(), p); } }
    #[test]
    fn lobo_domado_senta_segue_e_defende() {
        let mut g = com(LOBO, [3.5, 4.0, 0.5]); g.posse.inv[0] = pilha(352, 0, 5); assert!(g.trata(0, 0)); let b = &g.bichos[0]; assert!(b.x.dono && b.x.senta && b.vida == 40.0, "{:?}", b.x); assert_eq!(g.posse.inv[0].n, 4);
        g.jogador.pos = [15.5, 4.0, 0.5]; passa(&mut g, 60); assert!(g.bichos[0].pos[0] < 5.0, "sentado fica"); g.posse.inv[0] = Pilha::default(); assert!(g.trata(0, 0)); passa(&mut g, 120); assert!(d2(g.bichos[0].pos, g.jogador.pos) < 25.0, "de pé segue: {:?}", g.bichos[0].pos);
        g.jogador.pos = [40.5, 4.0, 0.5]; passa(&mut g, 3); assert!(d2(g.bichos[0].pos, g.jogador.pos) < 40.0, "longe demais vem num pulo: {:?}", g.bichos[0].pos);
        let p = g.jogador.pos; g.cria(Tipo::Zumbi, [p[0] + 4.0, 4.0, p[2]]); passa(&mut g, 1); let n = g.bichos.iter().position(|b| b.tipo == Tipo::Zumbi).unwrap(); g.fere(n, 1.0, None, true); let v = g.bichos[n].vida; passa(&mut g, 100); assert!(g.bichos.iter().find(|b| b.tipo == Tipo::Zumbi).is_none_or(|b| b.vida < v), "o lobo ajuda");
    }
    #[test]
    fn lula_nada_deitada_e_bate_os_tentaculos() {
        let mut g = com(MOLUSCO, [6.5, 1.5, 0.5]); for x in -4..18 { for z in -10..10 { for y in 1..4 { g.mundo.poe(BlockPos { x, y, z }, e(AGUA, 0)); } } }
        let ini = g.bichos[0].pos; let (mut abre, mut deita, mut anda) = (0.0f32, 0.0f32, 0.0f64); for _ in 0..400 { passa(&mut g, 1); let b = &g.bichos[0]; let l = &b.x.lula; abre = abre.max(l.tenta[1]); deita = deita.min(l.deita[1]); anda = anda.max(d2(b.pos, ini)); assert!((0.0..0.79).contains(&l.tenta[1]) && (-181.0..=0.0).contains(&l.deita[1])); assert!(b.vida > 0.0 && b.pos[1] < 4.0, "{:?}", b.pos); }
        assert!(abre > 0.7 && deita < -30.0 && anda > 1.0, "{abre} {deita} {anda}");
        // em terra não anda, só bate os tentáculos e perde o ar
        let mut g = com(MOLUSCO, [6.5, 4.0, 0.5]); let p = g.bichos[0].pos; passa(&mut g, 100); let b = &g.bichos[0]; assert!((b.pos[0], b.pos[2]) == (p[0], p[2]) && b.x.lula.deita[1] < -60.0);
    }
    #[test]
    fn enderman_olhado_ataca_e_foge_da_flecha() {
        let mut g = com(ENDERMAN, [6.5, 4.0, 0.5]); g.jogador.yaw = 0.0; passa(&mut g, 40); assert_eq!(g.bichos[0].x.alvo, Alvo::Nada); let (o, h) = (g.jogador.olho(1.0), g.bichos[0].olho()); g.jogador.yaw = rumo(o, h); g.jogador.pitch = -(libm::atan2(h[1] - o[1], libm::sqrt(plano_d(o, h))).to_degrees()) as f32; passa(&mut g, 1); assert_eq!(g.bichos[0].x.alvo, Alvo::Jogador);
        g.jogador.yaw = 0.0; let q = g.bichos[0].pos; let v = g.bichos[0].vida; g.lanca([q[0] - 2.0, q[1] + 1.0, q[2]], [1.0, 0.0, 0.0], 2.0, 0.0, 2.0, true, 262); passa(&mut g, 3); assert!(g.bichos[0].vida == v && d2(g.bichos[0].pos, q) > 1.0);
    }
    fn plano_d(a: [f64; 3], b: [f64; 3]) -> f64 { super::plano(a, b) }
    #[test]
    fn slime_pula_e_se_divide() {
        let mut g = com(SLIME, [6.5, 4.0, 0.5]); g.bichos[0].x.tam = 4; g.bichos[0].vida = g.bichos[0].vida_cheia(); assert_eq!(g.bichos[0].vida, 16.0); assert!((g.bichos[0].tamanho().0 - 2.08).abs() < 0.01); let mut alto = 0.0f64; for _ in 0..80 { passa(&mut g, 1); alto = alto.max(g.bichos[0].pos[1]); } assert!(alto > 4.5);
        g.fere(0, 99.0, None, false); passa(&mut g, 25); assert!((2..=4).contains(&g.bichos.len()) && g.bichos.iter().all(|b| b.tipo == SLIME && b.x.tam == 2), "{}", g.bichos.len());
    }
    #[test]
    fn cavalo_leva_o_jogador() {
        let mut g = com(CAVALO, [2.5, 4.0, 0.5]); g.bichos[0].x.dono = true; g.posse.inv[0] = Pilha::default(); assert!(g.trata(0, 0)); passa(&mut g, 1); assert!(g.ia.montado != 0 && g.jogador.pos[1] > 4.5); g.jogador.yaw = -90.0; let x = g.bichos[0].pos[0]; for _ in 0..40 { g.tick(&Comandos { mover: [0.0, 1.0], ..Default::default() }, 0); } assert!(g.bichos[0].pos[0] > x + 3.0 && (g.jogador.pos[0] - g.bichos[0].pos[0]).abs() < 0.01, "{:?}", g.bichos[0].pos);
        g.jogador.agachado = true; passa(&mut g, 2); assert!(g.ia.montado == 0 && g.jogador.pos[1] < 5.0, "{:?}", g.jogador.pos);
    }
    #[test]
    fn blaze_atira_fogo_e_golem_bate_em_zumbi() {
        let mut g = com(BLAZE, [8.5, 4.0, 0.5]); let mut n = 0; while g.vida.vida == 20.0 { passa(&mut g, 1); n += 1; assert!(n < 400); } assert!(g.vida.fogo > 0);
        let mut g = com(GOLEM_FERRO, [20.5, 4.0, 0.5]); g.cria(Tipo::Zumbi, [23.5, 4.0, 0.5]); for _ in 0..400 { passa(&mut g, 1); } assert!(!g.bichos.iter().any(|b| b.tipo == Tipo::Zumbi) && g.bichos[0].tipo == GOLEM_FERRO);
    }
    #[test]
    fn peixe_seca_e_abelha_voa() {
        let mut g = com(tipo("cod"), [4.5, 4.0, 0.5]); for _ in 0..700 { passa(&mut g, 1); } assert!(g.bichos.is_empty()); let mut g = com(ABELHA, [4.5, 6.0, 0.5]); let mut m = 0.0f64; for _ in 0..200 { passa(&mut g, 1); m = m.max(g.bichos[0].pos[1]); } assert!(m > 6.0 && g.bichos[0].vida == 10.0);
    }
    fn tipo(n: &str) -> Tipo { Tipo(mobs::NOMES.iter().position(|v| *v == n).unwrap() as u8) }
    #[test]
    fn salvo_guarda_mob_e_aceita_o_antigo() {
        let mut g = com(LOBO, [3.5, 4.0, 0.5]); g.bichos[0].x.dono = true; g.bichos[0].x.var = 3; g.bichos[0].vida = 33.0; let t = g.texto_salvo(); let h = Jogo::abre(&t).unwrap(); let b = &h.bichos[0]; assert_eq!((b.tipo, b.x.dono, b.x.var, b.vida), (LOBO, true, 3, 33.0)); let b = Bicho::le("4 1.5 4 2.5 90 12 0 0 0".split(' ')).unwrap(); assert_eq!((b.tipo, b.vida), (Tipo::Zumbi, 12.0));
        let sem = std::thread::spawn(move || { let h = Jogo::abre(&t).unwrap(); assert!(h.bichos.is_empty()); (h.texto_salvo(), t) }).join().unwrap(); let l = |s: &str| s.lines().find(|l| l.starts_with("bicho")).unwrap().to_string(); assert_eq!(l(&sem.0), l(&sem.1), "sem o pacote o lobo não se perde");
    }
    #[test]
    fn neve_e_abobora_fazem_golem() { pacote(); let mut g = plano(); g.nascem = false; for y in 4..6 { g.mundo.poe(BlockPos { x: 3, y, z: 3 }, e(80, 0)); } let p = BlockPos { x: 3, y: 6, z: 3 }; g.mundo.poe(p, e(86, 0)); g.golem(p); assert!(g.bichos[0].tipo == BONECO_NEVE && g.mundo.bloco(p) == 0); }
    #[test]
    fn mostra_fases() { let (Ok(a), Ok(q)) = (std::env::var("MOBS_PACOTE"), std::env::var("MOBS_FASE")) else { return }; let d = std::fs::read(a).unwrap(); let (m, ..) = mobs::abre(&d).unwrap(); for n in q.split(',') { let e = &m.esp[tipo(n).0 as usize]; for (i, f) in e.fases.iter().enumerate() { if let Some(f) = f { std::println!("{n} {i}: meio {} vel {} agua {} ar {} vida {} alcance {} larg {} alt {} marcas {:x} jeito {} fam {:x} metas {:?}", f.meio, f.vel, f.na_agua, f.no_ar, f.vida, f.alcance, f.larg, f.alt, f.marcas, f.jeito, f.familia, f.metas.iter().map(|m| (m.tipo, m.v, m.sim)).collect::<Vec<_>>()); } } } }
    /// Com o pacote do jogador em `MOBS_PACOTE`: cada mob vive um minuto perto do jogador, de um zumbi e de uma ovelha.
    #[test]
    fn todos_do_pacote_vivem() {
        let Ok(a) = std::env::var("MOBS_PACOTE") else { return }; let d = std::fs::read(a).unwrap(); let q: Vec<_> = (0..4).map(|k| { let d = d.clone(); std::thread::spawn(move || { let (mut m, ..) = mobs::abre(&d).unwrap(); ajusta(&mut m); guarda(m); let mut s = String::new(); for n in (k..85u8).step_by(4) {
            let t = Tipo(n); let mut g = plano(); g.nascem = false; g.tempo = 18000; let f = mobs::mobs().unwrap().esp[n as usize].fases[0].as_ref().unwrap(); if f.meio == 1 { for x in 2..14 { for z in -6..6 { for y in 0..4 { g.mundo.poe(BlockPos { x, y, z }, e(AGUA, 0)); } } } } let y = if f.meio == 1 { 1.5 } else { 4.0 }; g.atende_ovo(t, [6.5, y, 0.5], false); let ini = g.bichos[0].pos; if std::env::var("MOBS_SO").is_err() { g.cria(Tipo::Zumbi, [13.5, 4.0, 5.5]); g.cria(Tipo::Ovelha, [9.5, 4.0, -7.5]); } let (mut longe, mut tiros, mut dano, mut est, mut maior) = (0.0f64, 0, 0.0, Anima::default(), (0.0f32, 0));
            for i in 0..1200 { passa(&mut g, 1); tiros += g.flechas.iter().filter(|f| f.idade == 1).count(); dano += 20.0 - g.vida.vida; g.vida.vida = 20.0; g.jogador.pos = [0.5, 4.0, 0.5]; g.jogador.vel = [0.0; 3]; if let Some(b) = g.bichos.iter().find(|b| b.tipo == t && b.vida > 0.0) { assert!(b.pos.iter().chain(&b.vel).all(|v| v.is_finite())); longe = longe.max(d2(b.pos, ini)); if i % 3 == 0 && com_modelo(b) { let (mut v, mut w) = (Vec::new(), Vec::new()); desenha(b, &mut est, false, [0.0, 0.0, -5.0], 0.5, 1.0, 0.0, &mut v, &mut w); assert!(v.len() + w.len() > 0 || b.tipo == ENDERMAN, "{} sem malha", t.nome()); let k = v.iter().chain(&w).flat_map(|v| [v.p[0].abs(), v.p[1].abs(), (v.p[2] + 5.0).abs()]).fold(0.0f32, f32::max); if k > maior.0 { maior = (k, i); } } } }
            s += &format!("{:<20} andou {:5.1} tiros {:3} dano {:4.0} vivos {} {} alcance {:.1} em {}\n", t.nome(), libm::sqrt(longe), tiros, dano, g.bichos.iter().filter(|b| b.tipo == t).count(), g.bichos.len(), maior.0, maior.1); } s }) }).collect(); let mut r = String::new(); for t in q { r += &t.join().unwrap(); } if let Ok(f) = std::env::var("MOBS_RELATORIO") { std::fs::write(f, r).unwrap(); }
    }
}
