//! Título, mundos, mods, conquistas, opções e pausa. O desenho segue a imagem pedida: sete botões, o boneco e as cerejeiras ao fundo.
use crate::{blocos::*, corpo::{self, Pose}, gui::{ALT, LARG, T_BLOCOS, T_LETRAS, Vert}, horizon::{pad::Button, sorte::{RandomSource, XoroshiroRandom}}, hud::{Tela, K, L}, itens::p, jogador::Jogador, jogo::{CRIATIVO, Jogo}, mat4::{UM, aplica, gira, vezes}, modelo, mundo::Chunk, sessao::{Pagina, Sessao}, skins::{self, Galeria, VISIVEIS}};
use alloc::{boxed::Box, format, string::{String, ToString}, vec, vec::Vec};
/// Folha do título e das peles.
pub const T_BICHOS: i32 = 4;
pub const FEITO_MONSTRO: u32 = 1 << 0;
/// Nome, descrição, item do desenho e o que dá a conquista quando aparece na mochila (0 vem de outro lugar).
pub const FEITOS: [(&str, &str, u16, &[u16]); 12] = [("Caçador de monstros", "Derrote um monstro", 276, &[]), ("Madeira!", "Pegue um tronco de árvore", 17, &[17, 162]), ("Mãos à obra", "Tenha uma bancada de trabalho", 58, &[58]), ("Hora de minerar", "Faça uma picareta de madeira", 270, &[270]), ("Ficando melhor", "Faça uma picareta de pedra", 274, &[274]), ("Assunto quente", "Tenha uma fornalha", 61, &[61]),
    ("Adquirindo ferragens", "Derreta um lingote de ferro", 265, &[265]), ("Padeiro", "Faça um pão", 297, &[297]), ("Diamantes!", "Consiga um diamante", 264, &[264]), ("Hora do combate", "Tenha uma espada", 268, &[268, 272, 267, 283, 276]), ("Cobrindo-se", "Vista uma peça de armadura", 307, &[]), ("Bons sonhos", "Durma em uma cama", 355, &[])];
pub const FEITO_VESTIU: u32 = 1 << 10; pub const FEITO_DORMIU: u32 = 1 << 11;
/// Um mod que o jogo conhece. Só dá para ligar o que tem pacote na pasta do jogo.
pub struct Mod { pub nome: &'static str, pub para: &'static str, pub sobre: &'static str }
/// Bits de `Sessao::mods`.
pub const MOD_SODIO: u32 = 1 << 2; pub const MOD_LONGE: u32 = 1 << 3; pub const MOD_LUZ: u32 = 1 << 4;
pub const MODS: [Mod; 5] = [Mod { nome: "FNaF Universe", para: "Forge 1.12.2", sobre: "53 animatrônicos, 43 blocos e 2 itens" }, Mod { nome: "Bookworm", para: "Forge 1.12.2", sobre: "Biblioteca do FNaF Universe, no mesmo pacote" }, Mod { nome: "Sodium", para: "Menu", sobre: "Troca as Configurações de vídeo pelo menu do Sodium" }, Mod { nome: "Distant Horizons", para: "Motor próprio", sobre: "Mostra o terreno simplificado muito além dos chunks" }, Mod { nome: "E-LITE Shaders", para: "Shaders 5.1.5", sobre: "Sombras do sol, água com reflexo e vento" }];
const FRASES: [&str; 14] = ["Faça um mundo mais feliz!", "Feito do zero!", "Roda no Xbox 360!", "Agora com cerejeiras!", "Cuidado com o creeper!", "Cem por cento quadrado!", "Também tem mods!", "Não cave para baixo!", "Criado em Rust!", "Sem JVM!", "Vacas dão leite!", "Leve uma tocha!", "Diamantes lá no fundo!", "Bom dia, minerador!"];
/// Folha do menu, como `tools/pacote_menus.py` monta: painel das skins, abas trocadas, logotipo, botões e seta.
pub const T_MENU: i32 = 5; pub const T_INTRO: i32 = 6; /// Peles dos mobs do pacote
pub const T_MOBS: i32 = 7; pub const FOLHA_MENU: [f32; 2] = [1120.0, 816.0];
const PAINEL: [f32; 4] = [80.0, 18.0, 1120.0, 620.0];
pub const DIFICULDADES: [&str; 4] = ["Pacífico", "Fácil", "Normal", "Difícil"];
/// O que a lista de mundos mostra de cada um.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Resumo { pub criativo: bool, pub dias: u32, pub semente: i64 }
impl Resumo { /// Lê só o começo do mundo salvo, sem montar nada.
    pub fn le(t: &str) -> Option<Self> { let mut r = Self { criativo: false, dias: 0, semente: t.lines().next()?.strip_prefix("semente ")?.parse::<i64>().ok()? }; for l in t.lines().take(12) { if let Some(v) = l.strip_prefix("criativo ") { r.criativo = v == "1"; } if let Some(v) = l.strip_prefix("regras ") { r.dias = v.split(' ').nth(2).and_then(|v| v.parse().ok()).unwrap_or(0); } } Some(r) }
    pub fn de(j: &Jogo) -> Self { Self { criativo: j.criativo, dias: j.dias, semente: j.mundo.semente as i64 } } }
/// Pedido para quem guarda os arquivos.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pedido { Abre(usize), Cria { vaga: usize, semente: i64, criativo: bool, dificuldade: u8, trapacas: bool }, Apaga(usize), Volta }
/// O que se escolhe em cada página: texto e se pode ser usado.
pub fn linhas(s: &Sessao) -> Vec<(String, bool)> {
    let t = |v: &[&str]| v.iter().map(|v| (v.to_string(), true)).collect::<Vec<_>>();
    match s.pagina {
        Pagina::Titulo => t(&["Jogar", "Servidores", "Mods", "Conquistas", "Ajuda e Opções", "Amigos", "Sair do Jogo", "Skins"]),
        Pagina::Mundos => s.mundos.iter().enumerate().map(|(i, m)| (m.map_or_else(|| format!("Mundo {}: criar novo", i + 1), |m| format!("Mundo {}: {}, dia {}", i + 1, if m.criativo { "criativo" } else { "sobrevivência" }, m.dias + 1)), true)).collect(),
        Pagina::Criar => vec![("Criar mundo".into(), true), (format!("Modo de jogo: {}", if s.novo.0 { "Criativo" } else { "Sobrevivência" }), true), (format!("Dificuldade: {}", DIFICULDADES[s.novo.1 as usize & 3]), true), (format!("Semente: {}", s.novo.2), true), (format!("{}: {}", crate::chat::frase("selectWorld.allowCommands", &[]), if s.trapacas.unwrap_or(s.novo.0) { "sim" } else { "não" }), true)],
        Pagina::Apagar => t(&["Não, voltar", "Sim, apagar para sempre"]),
        Pagina::Mods => MODS.iter().enumerate().map(|(i, m)| (format!("{}: {}", m.nome, if !s.pacotes[i] { "falta o pacote" } else if s.mods >> i & 1 != 0 { "ligado" } else { "desligado" }), s.pacotes[i])).collect(),
        Pagina::Opcoes => { let mut v = t(&["Controles e câmera", "Teste do controle", "Testes do sistema", "Configurações de vídeo"]); if s.no_mundo { v.push((format!("Dificuldade: {}", DIFICULDADES[s.jogo.dificuldade as usize & 3]), true)); } v }
        Pagina::Pausa => t(&["Voltar ao jogo", "Conquistas", "Ajuda e Opções", if s.jogo.trapacas { "Permitir trapaças: sim" } else { "Permitir trapaças: não" }, "Salvar e sair para o título"]), Pagina::Skins => s.skins.lista().iter().map(|k| (k.nome.clone(), true)).collect(), Pagina::Video => crate::video::TELA.iter().map(|i| (s.video.linha(*i, s.medidas).0, true)).collect(), _ => Vec::new(),
    }
}
impl Sessao {
    /// Liga ou desliga um mod. O FNaF Universe precisa do Bookworm: ligar um traz o outro, desligar o Bookworm leva os dois.
    fn troca_mod(&mut self, i: usize) { self.mods = match (i, self.mods >> i & 1) { (0, 0) => self.mods | 3, (0, _) => self.mods & !1, (1, 0) => self.mods | 2, (1, _) => self.mods & !3, _ => self.mods ^ 1 << i }; self.eventos.push(format!("mods ligados: {}", MODS.iter().enumerate().filter(|m| self.mods >> m.0 & 1 != 0).map(|m| m.1.nome).collect::<Vec<_>>().join(", "))); }
    /// Põe a seta na skin em uso, se ela estiver nesta aba.
    fn acha_em_uso(&mut self) { let soma = self.skins.ativa.soma; self.selecao = self.skins.lista().iter().position(|k| k.soma == soma).unwrap_or(0); }
    pub fn clique(&mut self) { self.jogo.sons.push(crate::som::Pedido { nome: "clique".into(), pos: None, vol: 0.25, tom: 1.0 }); }
    pub fn vai(&mut self, p: Pagina) { if p != self.pagina { self.clique(); } self.solta(); if p != self.pagina { self.eventos.push(format!("tela {}", p.nome())); } self.pagina = p; self.selecao = 0; if p == Pagina::Mundos { self.selecao = self.mundos.iter().position(Option::is_some).unwrap_or(0); } if p == Pagina::Skins { self.skins.aba = 0; self.acha_em_uso(); if !self.skins.procurou { self.skins.procura(); } } }
    pub fn volta(&mut self) {
        let p = match self.pagina { Pagina::Titulo => return, Pagina::Pausa => Pagina::Mover, Pagina::Sodio => self.sodio.de, Pagina::Criar | Pagina::Apagar => Pagina::Mundos, Pagina::Ajustes | Pagina::Controle | Pagina::Testes | Pagina::Video => Pagina::Opcoes, _ if self.no_mundo => Pagina::Pausa, _ => Pagina::Titulo };
        let de = self.pagina; self.vai(p); let q = match (de, p) { (Pagina::Servidores, Pagina::Titulo) => 1, (Pagina::Mods, Pagina::Titulo) => 2, (Pagina::Conquistas, Pagina::Titulo) => 3, (Pagina::Opcoes, Pagina::Titulo) => 4, (Pagina::Amigos, Pagina::Titulo) => 5, (Pagina::Skins, Pagina::Titulo) => 7, (Pagina::Conquistas, _) => 1, (Pagina::Opcoes, _) => 2, (Pagina::Controle, _) => 1, (Pagina::Testes, _) => 2, (Pagina::Video, _) | (Pagina::Sodio, Pagina::Opcoes) => 3, (Pagina::Sodio, _) => if self.sodio.aba == crate::sodio::ABA_LONGE { 3 } else { 2 }, _ => return }; self.selecao = q;
    }
    /// Um botão numa página de menu.
    pub fn escolha(&mut self, b: Button) {
        let l = linhas(self); let n = l.len(); let pg = self.pagina;
        if pg == Pagina::Sodio { self.escolha_sodio(b); return; }
        // duas colunas, como no Java: o direcional anda entre os botões e LB e RB mudam o escolhido para menos e para mais
        if pg == Pagina::Video { let s = self.selecao; match b { Button::DPadUp => { self.selecao = (s + n - 2) % n; return; } Button::DPadDown => { self.selecao = (s + 2) % n; return; } Button::DPadLeft | Button::DPadRight => { self.selecao = s ^ 1; return; } Button::LeftBumper | Button::RightBumper => { self.muda_video(s, b == Button::RightBumper); return; } _ => {} } }
        match b {
            Button::LeftBumper | Button::RightBumper | Button::DPadLeft | Button::DPadRight if pg == Pagina::Skins => { self.skins.aba ^= 1; self.clique(); self.acha_em_uso(); } Button::North if pg == Pagina::Skins => self.skins.procura(),
            Button::West if pg == Pagina::Criar => { self.selecao = 3; self.quer_teclado = true; }
            Button::West if pg == Pagina::Mods && self.configura(self.selecao) => self.abre_sodio(Pagina::Mods, if self.selecao == 3 { crate::sodio::ABA_LONGE } else { 0 }),
            Button::DPadUp | Button::DPadDown if n > 0 => { let d = if b == Button::DPadDown { 1 } else { n - 1 }; self.selecao = (self.selecao.min(n - 1) + d) % n; } Button::DPadLeft | Button::DPadRight if pg == Pagina::Titulo => self.selecao = if self.selecao == 7 { 5 } else { 7 },
            Button::DPadLeft | Button::DPadRight if pg == Pagina::Criar && self.selecao == 3 => self.novo.2 = (self.novo.2 + if b == Button::DPadRight { 1 } else { -1 }).max(0), Button::East => self.volta(), Button::North if pg == Pagina::Mundos && self.mundos[self.selecao.min(2)].is_some() => { let v = self.selecao; self.vai(Pagina::Apagar); self.vaga_mundo = v; }
            Button::South if n > 0 && l[self.selecao.min(n - 1)].1 => self.aciona(self.selecao.min(n - 1)), _ => {}
        }
    }
    /// O mod está ligado e tem página de opções.
    fn configura(&self, i: usize) -> bool { (2..4).contains(&i) && self.mods >> i & 1 != 0 }
    fn muda_video(&mut self, i: usize, mais: bool) { let i = crate::video::TELA[i.min(13)]; if i == 10 { self.medidas ^= true; } else { self.video.muda(i, mais); } self.muda_depois(); }
    fn aciona(&mut self, i: usize) {
        match (self.pagina, i) {
            (Pagina::Titulo, 0) => self.vai(Pagina::Mundos), (Pagina::Titulo, 1) => self.vai(Pagina::Servidores), (Pagina::Titulo, 2) => self.vai(Pagina::Mods), (Pagina::Titulo, 3) | (Pagina::Pausa, 1) => self.vai(Pagina::Conquistas), (Pagina::Titulo, 4) | (Pagina::Pausa, 2) => self.vai(Pagina::Opcoes), (Pagina::Titulo, 5) => self.vai(Pagina::Amigos), (Pagina::Titulo, 6) => self.sair = true, (Pagina::Titulo, _) => self.vai(Pagina::Skins),
            (Pagina::Mundos, i) => { self.vaga_mundo = i; if self.mundos[i].is_some() { self.pedido = Some(Pedido::Abre(i)); } else { self.novo.2 = if self.aberturas == 1 && i == 0 { 360 } else { sorteia(self.ms) }; self.trapacas = None; self.vai(Pagina::Criar); } }
            (Pagina::Criar, 0) => self.pedido = Some(Pedido::Cria { vaga: self.vaga_mundo, semente: self.novo.2, criativo: self.novo.0, dificuldade: self.novo.1, trapacas: self.trapacas.unwrap_or(self.novo.0) }), (Pagina::Criar, 4) => self.trapacas = Some(!self.trapacas.unwrap_or(self.novo.0)), (Pagina::Criar, 1) => self.novo.0 ^= true, (Pagina::Criar, 2) => self.novo.1 = (self.novo.1 + 1) % 4, (Pagina::Criar, _) => self.novo.2 = (self.novo.2 * 31 + 17) % 1_000_000,
            (Pagina::Apagar, 1) => { self.pedido = Some(Pedido::Apaga(self.vaga_mundo)); self.mundos[self.vaga_mundo] = None; self.vai(Pagina::Mundos); } (Pagina::Apagar, _) => self.vai(Pagina::Mundos), (Pagina::Mods, i) => { self.troca_mod(i); self.clique(); self.muda_depois(); } (Pagina::Skins, i) => if self.skins.usa(i) { self.clique(); self.eventos.push(format!("skin em uso: {}", self.skins.ativa.nome)); }
            (Pagina::Opcoes, 0) => self.vai(Pagina::Ajustes), (Pagina::Opcoes, 1) => self.vai(Pagina::Controle), (Pagina::Opcoes, 2) => self.vai(Pagina::Testes), (Pagina::Opcoes, 3) => if self.mods & MOD_SODIO != 0 { self.abre_sodio(Pagina::Opcoes, 0) } else { self.vai(Pagina::Video) }, (Pagina::Video, i) => self.muda_video(i, true), (Pagina::Opcoes, _) => self.jogo.dificuldade = (self.jogo.dificuldade + 1) % 4,
            (Pagina::Pausa, 0) => self.vai(Pagina::Mover), (Pagina::Pausa, 3) => { self.jogo.trapacas ^= true; self.clique(); } (Pagina::Pausa, _) => self.pedido = Some(Pedido::Volta), _ => {}
        }
    }
    /// Entra num mundo aberto ou criado.
    pub fn entra(&mut self, j: Jogo) { self.jogo = j; self.escreve = None; self.no_mundo = true; self.feitos_vistos = self.jogo.feitos; self.vai(Pagina::Mover); }
    /// Volta ao título, com o cenário do menu ao fundo.
    pub fn sai_do_mundo(&mut self) { self.mundos[self.vaga_mundo] = Some(Resumo::de(&self.jogo)); self.jogo = cenario(); self.no_mundo = false; self.vai(Pagina::Titulo); }
}
/// O que foi digitado vira semente como no Java: número vale por si, palavra vale pelo `hashCode`, vazio é nada.
pub fn semente(t: &[u16]) -> Option<i64> { let s = String::from_utf16_lossy(t); let s = s.trim(); if s.is_empty() { None } else { Some(s.parse().unwrap_or_else(|_| i64::from(s.encode_utf16().fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(i32::from(c)))))) } }
pub fn sorteia(ms: i64) -> i64 { ms.wrapping_mul(2_654_435_761).rem_euclid(1_000_000) }
/// Faixa vermelha no alto, para o que não pode passar despercebido.
pub fn recado(t: &mut Tela, m: &str) { let l = t.l.largura(m) + 16.0; let x = libm::floorf((L - l) / 2.0); t.cheio(x, 6.0, l, 18.0, 0xE060_1010); t.cheio(x, 23.0, l, 1.0, 0xFFFF_5555); t.sombra(x + 8.0, 11.0, 0xFFFFFF, m); }
pub fn cria(semente: i64, criativo: bool, dificuldade: u8) -> Jogo { let mut j = Jogo::novo(semente as _); j.criativo = criativo; j.dificuldade = dificuldade; if criativo { for (i, (b, d)) in CRIATIVO.into_iter().enumerate() { j.posse.inv[i] = p(b, d, 1); } } j }
/// O campo de cerejeiras do título, montado à mão.
pub fn cenario() -> Jogo {
    const R: i32 = 7; let mut j = Jogo::novo(360); j.raio = 5; j.nascem = false; j.tempo = 3000; let mut s = XoroshiroRandom::new(1207); let n = |s: &mut XoroshiroRandom, k: u32| (s.next_int() as u32 % k) as i32;
    let alt = |x: i32, z: i32| 66 + libm::round(libm::sin(f64::from(x) * 0.07) * 2.2 + libm::cos(f64::from(z) * 0.09 + 1.0) * 2.0 + libm::sin(f64::from(x + z) * 0.031) * 3.0) as i32;
    let mut partes: Vec<Box<Chunk>> = Vec::new(); for cz in -R..=R { for cx in -R..=R { let mut c = Box::new(Chunk::novo(cx, cz)); for z in 0..16 { for x in 0..16 { let a = alt(cx * 16 + x, cz * 16 + z); for y in 0..=a { c.poe(x, y, z, if y == a { e(GRAMA, 0) } else if y > a - 4 { e(TERRA, 0) } else { e(PEDRA, 0) }); } match n(&mut s, 100) { k @ 0..14 => c.poe(x, a + 1, z, e(PETALAS, (k * 7 + x * 3 + z * 5) as u16 & 15)), 14..26 => c.poe(x, a + 1, z, e(CAPIM, 1)), 26 => c.poe(x, a + 1, z, e(FLOR, 8)), 27 => c.poe(x, a + 1, z, e(DENTE, 0)), _ => {} } } } partes.push(c); } }
    // as árvores entram antes de o mundo receber os pedaços: cada bloco posto depois refaria a luz
    let mut poe = |x: i32, y: i32, z: i32, b| { let (cx, cz) = ((x >> 4) + R, (z >> 4) + R); if !(0..=2 * R).contains(&cx) || !(0..=2 * R).contains(&cz) { return; } let c = &mut partes[(cz * (2 * R + 1) + cx) as usize]; if !matches!(id(c.bloco(x & 15, y, z & 15)), CEREJA_TRONCO | GRAMA | TERRA) { c.poe(x & 15, y, z & 15, b); } };
    for gz in -7..=7 { for gx in -7..=7 {
        let (x, z) = (gx * 13 + n(&mut s, 7) - 3, gz * 13 + n(&mut s, 7) - 3); if x * x + z * z < 90 || (x - 6).abs() < 9 && (0..26).contains(&z) { continue; } let y = alt(x, z) + 1; let h = 5 + n(&mut s, 3); for k in 0..h { poe(x, y + k, z, e(CEREJA_TRONCO, 0)); }
        for l in 0..2 + n(&mut s, 2) { let (dx, dz) = [(1, 0), (-1, 0), (0, 1), (0, -1)][((l + gx + gz) & 3) as usize]; let g = 3 + n(&mut s, 2); let b = h - 2 - l % 2; for k in 1..=g { poe(x + dx * k, y + b + k / 2, z + dz * k, e(CEREJA_TRONCO, if dx != 0 { 4 } else { 8 })); }
            let (mx, my, mz) = (x + dx * g, y + b + g / 2 + 1, z + dz * g); copa(&mut s, &mut poe, mx, my, mz, 4); }
        copa(&mut s, &mut poe, x, y + h, z, 4);
    } }
    for c in partes { j.mundo.recebe(c); } let y = f64::from(alt(0, 0)) + 1.0; j.jogador = Jogador { yaw: -20.0, pitch: 2.0, ..Jogador::em([0.5, y + 1.2, 0.5]) }; j.jogador.voando = true; j.vida.vida = 20.0; j
}
fn copa(s: &mut XoroshiroRandom, poe: &mut impl FnMut(i32, i32, i32, Estado), x: i32, y: i32, z: i32, r: i32) {
    for dy in -1..=3 { let q = r * r - dy.max(0) * dy.max(0) * 2 + 1; for dz in -r..=r { for dx in -r..=r { let d = dx * dx + dz * dz; if d <= q { poe(x + dx, y + dy, z + dz, e(CEREJA_FOLHAS, 0)); if dy == -1 && d > q - 7 { for k in 1..=(s.next_int() as u32 % 3) as i32 { poe(x + dx, y - 1 - k, z + dz, e(CEREJA_FOLHAS, 0)); } } } } } }
}
/// Corpo desenhado na interface, com os pés em (x, y) pontos da tela e `alt` pontos por bloco.
pub fn boneco(t: &mut Tela, p: &Pose, x: f32, y: f32, alt: f32, yaw: f32, pitch: f32) {
    let mut v: Vec<Vert> = Vec::new(); corpo::jogador(p, &UM, 0.0, 1.0, !0, &mut v); let m = vezes(&gira(0, pitch.to_radians()), &gira(1, yaw.to_radians()));
    let mut caixas: Vec<(f32, Vec<[Vert; 4]>)> = v.chunks_exact(24).map(|c| { let q: Vec<Vert> = c.iter().map(|v| { let r = aplica(&m, v.p); Vert { p: [r[0], r[1], r[2]], ..*v } }).collect(); let z = q.iter().map(|v| v.p[2]).sum::<f32>() / 24.0; (z, q.chunks_exact(4).filter(|q| modelo::frente(q)).map(|q| [q[0], q[1], q[2], q[3]]).collect()) }).collect();
    // as camadas por cima (cabelo, armadura) vêm depois na lista e a ordenação estável as mantém por cima
    caixas.sort_by(|a, b| libm::roundf(a.0 * 50.0).total_cmp(&libm::roundf(b.0 * 50.0))); t.g.quads(T_BICHOS, caixas.into_iter().flat_map(|c| c.1).flatten().map(|v| Vert { p: [x + v.p[0] * alt, y - v.p[1] * alt, 0.0], ..v }));
}
/// Botão em pontos da tela, com letras de 2 pontos por ponto do Java.
/// Pedaço da folha do menu, em pontos da tela.
fn arte(t: &mut Tela, r: [f32; 4], [u, v, l, a]: [f32; 4]) { let [fl, fa] = FOLHA_MENU; t.g.imagem(T_MENU, r, [u / fl, v / fa, (u + l) / fl, (v + a) / fa], !0); }
/// Botão do ZIP esticado sem deformar as pontas.
fn botao_novo(t: &mut Tela, [x, y, l, a]: [f32; 4], escolhido: bool) { let k = a / 20.0; let v = if escolhido { 723.0 } else { 702.0 }; let mut p = 0.0; let meio = (l / k - 20.0).max(0.0); arte(t, [x, y, 10.0 * k, a], [604.0, v, 10.0, 20.0]); while p < meio { let w = (meio - p).min(180.0); arte(t, [x + (10.0 + p) * k, y, w * k, a], [614.0, v, w, 20.0]); p += w; } arte(t, [x + l - 10.0 * k, y, 10.0 * k, a], [794.0, v, 10.0, 20.0]); }
fn botao(t: &mut Tela, [x, y, l, a]: [f32; 4], s: &str, escolhido: bool, pode: bool, novo: bool) {
    let bx = [x, y, l, a];
    let (x, y, l, a) = (x / K, y / K, l / K, a / K); let v = if !pode { 46.0 } else if escolhido { 86.0 } else { 66.0 }; let k = a / 20.0; let m = l / 2.0;
    if novo && pode { botao_novo(t, bx, escolhido); } else { for (px, u) in [(x, 0.0), (x + m, 200.0 - m / k)] { t.g.imagem(crate::gui::T_GUI, [px * K, y * K, m * K, a * K], [u / 512.0, v / 256.0, (u + m / k) / 512.0, (v + 20.0) / 256.0], if escolhido && pode { 0xFFC8_CCFF } else { !0 }); }
    if escolhido { t.cheio(x + 1.0, y + 1.0, l - 2.0, a - 2.0, 0x7080_88FF); } } let e = 2.0 / 3.0; let lt = t.l.largura(s) * e; t.maior(libm::roundf((x + (l - lt) / 2.0) * K) / K, libm::roundf((y + (a - 8.0 * e) / 2.0) * K) / K, if !pode { 0xA0A0A0 } else if escolhido { 0xFFFF55 } else { 0xFFFFFF }, s, e);
}
/// Bolinha verde com o A, vermelha com o B, e o que fazem.
pub fn ajuda(t: &mut Tela, itens: &[(&str, u32, &str)]) {
    let mut x = 52.0; for (b, c, s) in itens { for i in 0..17 { let d = i as f32 - 8.0; let w = libm::roundf(libm::sqrtf(17.5 * 17.5 - d * 2.0 * d * 2.0)); t.g.vidro((x + 17.0 - w) as i32, 649 + i * 2, (w * 2.0) as i32, 2, *c); } t.maior((x + 12.0) / K, 658.0 / K, 0xFFFFFF, b, 2.0 / 3.0); t.maior((x + 42.0) / K, 658.0 / K, 0xFFFFFF, s, 2.0 / 3.0); x += 60.0 + t.l.largura(s) * 2.0; }
}
const VERDE: u32 = 0xFF3A_8E22; const VERMELHO: u32 = 0xFFB0_2A20; const AMARELO: u32 = 0xFFC0_9A10;
pub fn desenha(t: &mut Tela, s: &Sessao) {
    let l = linhas(s); let meio = L / 2.0;
    if s.pagina == Pagina::Titulo {
        if s.arte { arte(t, [340.0, 46.0, 600.0, 113.0], [0.0, 702.0, 600.0, 113.0]); } else { t.g.imagem(T_BICHOS, [342.0, 50.0, 596.0, 112.0], [0.0, 0.0, 1.0, 96.0 / corpo::FOLHA], !0); }
        // frase inclinada, pulsando como no Java
        let f = FRASES[(s.aberturas as usize - 1) % FRASES.len()]; let ini = t.g.v.len(); let lt = t.l.largura(f); let pulo = 1.0 - (libm::sinf((s.ms % 1000) as f32 / 1000.0 * core::f32::consts::TAU) * 0.1).abs(); let k = pulo * (150.0 / lt).min(1.0) * 1.1; t.maior(-lt / 2.0, -4.0, 0xFFFF00, f, 1.0); let (sn, cs) = (libm::sinf(-0.3), libm::cosf(-0.3)); for v in &mut t.g.v[ini..] { let (x, y) = (v.p[0] * k, v.p[1] * k); v.p = [908.0 + x * cs - y * sn, 166.0 + x * sn + y * cs, 0.0]; }
        for (i, (n, pode)) in l.iter().enumerate() { let r = if i == 7 { [893.0, 498.0, 131.0, 43.0] } else { [407.0, 254.0 + 49.0 * i as f32, 464.0, 43.0] }; botao(t, r, n, s.selecao == i, *pode, s.arte); }
        let g = (s.ms % 9000) as f32 / 9000.0 * core::f32::consts::TAU; boneco(t, &Pose { pele: pele(s), tempo: s.ms as f32 / 50.0, cabeca: [libm::sinf(g) * 14.0, 4.0], ..Default::default() }, 957.0, 490.0, 134.0, -24.0, 8.0); ajuda(t, &[("A", VERDE, "Selecionar")]); return;
    }
    if s.pagina == Pagina::Skins { skins(t, s); return; } if s.pagina == Pagina::Sodio { crate::sodio::desenha(t, s); return; }
    t.cheio(0.0, 0.0, L + 1.0, ALT as f32 / K, 0x9010_1010); let tit = s.pagina.nome(); let ltit = t.l.largura(tit); t.maior(libm::floorf(meio - ltit), 14.0, 0xFFFFFF, tit, 2.0);
    match s.pagina {
        Pagina::Conquistas => {
            let tem = if s.no_mundo { s.jogo.feitos } else { 0 }; if !s.no_mundo { t.meio(meio, 38.0, 0xA0A0A0, "Entre em um mundo para ver o que já conseguiu nele"); }
            for (i, (n, d, item, _)) in FEITOS.iter().enumerate() { let (x, y) = (meio - 204.0 + (i % 2) as f32 * 208.0, 50.0 + (i / 2) as f32 * 26.0); let ok = tem >> i & 1 != 0; t.cheio(x, y, 200.0, 24.0, if ok { 0xC030_5A28 } else { 0xA020_2020 }); t.item(&s.jogo, x + 4.0, y + 4.0, p(*item, 0, 1)); t.sombra(x + 25.0, y + 3.0, if ok { 0xFFFF55 } else { 0xC0C0C0 }, n); t.sombra(x + 25.0, y + 13.0, if ok { 0xFFFFFF } else { 0x808080 }, d); }
        }
        Pagina::Servidores | Pagina::Amigos => { t.meio(meio, 100.0, 0xFFFFFF, "Jogar em rede ainda não foi feito."); t.meio(meio, 114.0, 0xA0A0A0, "O mundo, os itens e os mods vêm primeiro."); }
        Pagina::Ajustes => ajustes(t, s),
        Pagina::Video => { for (i, (n, _)) in l.iter().enumerate() { let r = [214.0 + 432.0 * (i % 2) as f32, 118.0 + 72.0 * (i / 2) as f32, 420.0, 56.0]; botao(t, r, n, s.selecao == i, true, s.arte); if let Some(b) = s.video.linha(crate::video::TELA[i], s.medidas).1 { let x = r[0] + 4.0 + b.clamp(0.0, 1.0) * (r[2] - 20.0); t.g.vidro(x as i32, r[1] as i32 + 3, 12, 50, 0x70FF_FFFF); } } ajuda(t, &[("A", VERDE, "Mudar"), ("<", 0xFF50_5050, "LB menos"), (">", 0xFF50_5050, "RB mais"), ("B", VERMELHO, "Voltar")]); return; }
        _ => {
            let y0 = if s.pagina == Pagina::Mods { 170.0 } else { 254.0 }; let passo = if s.pagina == Pagina::Mods { 92.0 } else { 52.0 };
            for (i, (n, pode)) in l.iter().enumerate() { let y = y0 + passo * i as f32; botao(t, [340.0, y, 600.0, 44.0], n, s.selecao == i, *pode, s.arte); if s.pagina == Pagina::Mods { t.meio(meio, (y + 52.0) / K, 0xA0A0A0, &format!("{}. {}.", MODS[i].para, MODS[i].sobre)); } }
            match s.pagina { Pagina::Mods => t.meio(meio, 40.0, 0xA0A0A0, "Os mods começam desligados. Escolha um e aperte A para ligar."), Pagina::Apagar => t.meio(meio, 60.0, 0xFF6060, &format!("Apagar o mundo {}? Não dá para desfazer.", s.vaga_mundo + 1)), Pagina::Criar => t.meio(meio, 60.0, 0xA0A0A0, "A troca cada opção. X abre o teclado para digitar a semente."), _ => {} }
        }
    }
    let y = [("A", VERDE, "Selecionar"), ("B", VERMELHO, "Voltar"), ("Y", AMARELO, "Apagar")]; let n = if s.pagina == Pagina::Mundos && s.mundos[s.selecao.min(2)].is_some() { 3 } else { 2 }; if s.pagina == Pagina::Criar { ajuda(t, &[("A", VERDE, "Selecionar"), ("X", 0xFF2A_5AB0, "Digitar a semente"), ("B", VERMELHO, "Voltar")]); return; }
    if s.pagina == Pagina::Mods { ajuda(t, &[("A", VERDE, "Ligar ou desligar"), ("B", VERMELHO, "Voltar"), ("X", 0xFF2A_5AB0, "Opções do mod")][..if s.configura(s.selecao) { 3 } else { 2 }]); return; } ajuda(t, if l.is_empty() && s.pagina != Pagina::Ajustes { &y[1..2] } else { &y[..n] }); let _ = (LARG, T_BLOCOS, T_LETRAS);
}
pub fn pele(s: &Sessao) -> u8 { skins::pele(0, s.skins.ativa.fino) }
/// Texto cortado para caber em `max` pontos da tela.
fn cabe<'a>(t: &Tela, s: &'a str, max: f32) -> &'a str { let mut n = s.len(); while n > 0 && (!s.is_char_boundary(n) || t.l.largura(&s[..n]) * 2.0 > max) { n -= 1; } &s[..n] }
/// Página das skins: abas, lista com o rosto de cada uma e o boneco sobre o cenário do menu.
fn skins(t: &mut Tela, s: &Sessao) {
    let g = &s.skins; let l = g.lista(); let [x0, y0, lp, ap] = PAINEL; let e = 2.0 / 3.0; let sel = s.selecao.min(l.len().saturating_sub(1));
    if s.arte { arte(t, [x0, y0, lp, 82.0], [0.0, if g.aba == 1 { 620.0 } else { 0.0 }, lp, 82.0]); arte(t, [x0, y0 + 82.0, lp, ap - 82.0], [0.0, 82.0, lp, ap - 82.0]); }
    else { t.cheio(x0 / K, (y0 + 80.0) / K, 736.0 / K, (ap - 80.0) / K, 0xFF70_7070); for i in 0..2 { t.cheio((x0 + 330.0 * i as f32) / K, (y0 + 12.0) / K, 320.0 / K, 68.0 / K, if g.aba == i { 0xFFC6_C6C6 } else { 0xFF90_9090 }); } }
    for (i, n) in ["Skins da galeria", "Skins de DLC"].into_iter().enumerate() { let meio = [246.0, 566.0][i]; let c = if g.aba == i { 0x202020 } else { 0x404040 }; let lt = t.l.largura(n) * 2.0; t.texto_de(libm::roundf(meio - lt / 2.0) / K, 58.0 / K, c, n, e); }
    let p = Galeria::primeira(sel, l.len());
    for (i, k) in l.iter().enumerate().skip(p).take(VISIVEIS) {
        let r = [116.0, 112.0 + 69.0 * (i - p) as f32, 672.0, 63.0]; let aqui = i == sel; botao(t, r, "", aqui, true, s.arte); let ym = r[1] + 31.0; let x = if aqui { if s.arte { arte(t, [r[0] + 10.0, ym - 20.0, 40.0, 40.0], [604.0, 744.0, 32.0, 32.0]); } else { t.maior((r[0] + 22.0) / K, (ym - 7.0) / K, 0xFFFFFF, ">", e); } 172.0 } else { 160.0 };
        let c = Galeria::casa(i); let (u, v) = ((c % 8 * 64) as f32, (corpo::SKINS + c / 8 * 64) as f32); for (du, sobra) in [(8.0, 0.0), (40.0, 2.0)] { t.g.imagem(T_BICHOS, [x - sobra, ym - 20.0 - sobra, 40.0 + sobra * 2.0, 40.0 + sobra * 2.0], [(u + du) / 512.0, (v + 8.0) / corpo::FOLHA, (u + du + 8.0) / 512.0, (v + 16.0) / corpo::FOLHA], !0); }
        let uso = k.soma == g.ativa.soma; let n = cabe(t, &k.nome, if uso { 430.0 } else { 540.0 }).to_string(); t.maior((x + 62.0) / K, (ym - 7.0) / K, if aqui { 0xFFFF55 } else { 0xFFFFFF }, &n, e); if uso { t.maior(686.0 / K, (ym - 7.0) / K, 0x80FF80, "em uso", e); }
    }
    if l.len() > VISIVEIS { let k = 480.0 / l.len() as f32; t.g.vidro(794, 112, 8, 480, 0x8000_0000); t.g.vidro(794, (112.0 + k * p as f32) as i32, 8, (k * VISIVEIS as f32) as i32, 0xFFE0_E0E0); }
    if l.is_empty() { for (i, n) in ["Nenhuma skin de DLC encontrada.", "Ponha pacotes .pck ou imagens numa pasta DLC."].into_iter().enumerate() { let lt = t.l.largura(n) * 2.0; t.maior((452.0 - lt / 2.0) / K, (300.0 + 34.0 * i as f32) / K, if i == 0 { 0xFFFFFF } else { 0xD0D0D0 }, n, e); } }
    let (casa, fino) = l.get(sel).map_or((0, g.ativa.fino), |k| (Galeria::casa(sel), k.fino)); let a = (s.ms % 9000) as f32 / 9000.0 * core::f32::consts::TAU;
    boneco(t, &Pose { pele: skins::pele(casa, fino), tempo: s.ms as f32 / 50.0, ..Default::default() }, 996.0, 528.0, 196.0, -10.0 + libm::sinf(a) * 40.0, 6.0);
    let nome = if s.perfil.is_empty() { "Jogador" } else { &s.perfil }; let k = (320.0 / (t.l.largura(nome) * K)).min(1.0); t.maior((996.0 - t.l.largura(nome) * K * k / 2.0) / K, 552.0 / K, 0xFFFFFF, nome, k);
    ajuda(t, &[("A", VERDE, "Usar"), ("B", VERMELHO, "Voltar"), ("Y", AMARELO, "Procurar de novo")]); let n = match g.procurando() { Some(p) => format!("Procurando skins: {p} pastas"), None => { let k = (s.ms / 3000) as usize % (g.recusas.len() + 1); if k > 0 { cabe(t, &g.recusas[k - 1], 620.0).to_string() } else { format!("LB e RB trocam de aba. {} skins", g.abas[0].len() + g.abas[1].len()) } } }; t.maior((1200.0 - t.l.largura(&n) * 2.0) / K, 658.0 / K, 0xE0E0E0, &n, e);
}
/// Uma tela da introdução: fundo branco e o logotipo no meio, aparecendo e sumindo.
pub fn intro(t: &mut Tela, [u, v, l, a]: [f32; 4], folha: [f32; 2], k: f32) { t.cheio(0.0, 0.0, L + 1.0, ALT as f32 / K, 0xFFFF_FFFF); t.g.imagem(T_INTRO, [libm::roundf((LARG as f32 - l) / 2.0), libm::roundf((ALT as f32 - a) / 2.0), l, a], [u / folha[0], v / folha[1], (u + l) / folha[0], (v + a) / folha[1]], !0); t.cheio(0.0, 0.0, L + 1.0, ALT as f32 / K, (((1.0 - k) * 255.0) as u32) << 24 | 0x00FF_FFFF); }
fn ajustes(t: &mut Tela, s: &Sessao) {
    let c = &s.config; let pc = |v: f32| format!("{:.0}%", v * 100.0); let sn = |v: bool| if v { "sim".to_string() } else { "não".to_string() };
    let v = [(pc(c.look_sensitivity * 2.0), Some(c.look_sensitivity)), (sn(c.invert_x), None), (sn(c.invert_y), None), (pc(c.move_deadzone), Some(c.move_deadzone / crate::horizon::pad::DEADZONE_MAX)), (pc(c.look_deadzone), Some(c.look_deadzone / crate::horizon::pad::DEADZONE_MAX)), (sn(c.vibration), None), (pc(c.vibration_strength), Some(c.vibration_strength)), (String::from(if c.toggle_sneak { "aperta uma vez" } else { "segura" }), None), (format!("{}%", s.claridade), Some(f32::from(s.claridade - 50) / 50.0)), (format!("{}%", s.volumes[0]), Some(f32::from(s.volumes[0]) / 100.0)), (format!("{}%", s.volumes[1]), Some(f32::from(s.volumes[1]) / 100.0)), (String::new(), None)];
    for (i, (n, (v, barra))) in crate::sessao::AJUSTES.into_iter().zip(v).enumerate() {
        let r = [290.0, 100.0 + 46.0 * i as f32, 700.0, 42.0]; botao(t, r, &if v.is_empty() { n.to_string() } else { format!("{n}: {v}") }, s.selecao == i, true, s.arte);
        if let Some(b) = barra { let x = r[0] + 4.0 + b.clamp(0.0, 1.0) * (r[2] - 20.0); t.g.vidro(x as i32, r[1] as i32 + 2, 12, 38, 0xB0FF_FFFF); }
    }
}
/// Aviso de conquista no canto, como no Java. `k` de 0 a 1 é o quanto já entrou na tela.
pub fn aviso(t: &mut Tela, j: &Jogo, i: usize, k: f32) { let (n, _, item, _) = FEITOS[i]; let x = L - 160.0 * k; t.cheio(x, 0.0, 160.0, 32.0, 0xFF00_0000); t.cheio(x + 1.0, 1.0, 158.0, 30.0, 0xFF55_5555); t.cheio(x + 2.0, 2.0, 156.0, 28.0, 0xFF21_2121); t.texto(x + 30.0, 7.0, 0xFFFF00, "Conquista obtida!"); t.texto(x + 30.0, 18.0, 0xFFFFFF, n); t.item(j, x + 8.0, 8.0, p(item, 0, 1)); }
#[cfg(test)]
mod testes {
    use super::*; use crate::{gui::Gui, hud::Letras};
    #[test]
    fn paginas_cabem_na_tela() {
        let l = Letras::de([6; 191]); let mut s = Sessao::nova(0, None); s.mundos[1] = Some(Resumo { criativo: false, dias: 3, semente: 9 });
        for p in Pagina::TODAS { for no_mundo in [false, true] { s.no_mundo = no_mundo; s.pagina = p; for k in 0..linhas(&s).len().max(1) * 2 { s.arte = k % 2 == 0; s.selecao = k / 2; let mut g = Gui::default(); desenha(&mut Tela { g: &mut g, l: &l }, &s); assert!(g.v.iter().all(|v| (-1.0..=1284.0).contains(&v.p[0]) && (-1.0..=722.0).contains(&v.p[1])), "{p:?}"); assert!(g.v.len() < 12_000); } } }
    }
    #[test]
    fn campo_do_titulo() {
        let j = cenario(); let mut n = [0; 3]; for c in j.mundo.todos() { for y in 60..90 { for k in 0..256 { match id(c.bloco(k & 15, y, k >> 4)) { CEREJA_TRONCO => n[0] += 1, CEREJA_FOLHAS => n[1] += 1, PETALAS => n[2] += 1, _ => {} } } } } assert!(n[0] > 500 && n[1] > 10_000 && n[2] > 1000, "{n:?}");
        let o = j.jogador.olho(1.0).map(crate::mundo::floor_i32); assert_eq!(j.mundo.bloco(crate::mundo::BlockPos { x: o[0], y: o[1], z: o[2] }), 0);
    }
}
