//! Estado do programa a cada quadro: quem controla, telas, ticks, vibração e quando salvar.
use crate::{config::PadSettings, horizon::pad::{self, Button, Edges, PadState, Pulse, Rumble}, horizon::relogio::Timer, criativo::abas, inventario::{Janela, Vaga, anda}, jogo::{Comandos, Jogo}, menu::{self, Pedido, Resumo}, skins::Galeria, video::Video};
use alloc::{format, string::String, vec::Vec};

/// O controle como o Xbox entrega.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bruto { pub pacote: u32, pub botoes: u16, pub lt: u8, pub rt: u8, pub lx: i16, pub ly: i16, pub rx: i16, pub ry: i16 }
/// Bits do Xbox na ordem dos botões do Horizon.
const BITS: [(u16, Button); 14] = [(0x1000, Button::South), (0x2000, Button::East), (0x4000, Button::West), (0x8000, Button::North), (0x100, Button::LeftBumper), (0x200, Button::RightBumper), (0x20, Button::Select), (0x10, Button::Start),
    (0x40, Button::LeftStick), (0x80, Button::RightStick), (1, Button::DPadUp), (2, Button::DPadDown), (4, Button::DPadLeft), (8, Button::DPadRight)];
impl Bruto {
    pub fn estado(&self) -> PadState {
        let e = |v: i16| (f32::from(v) / 32767.0).max(-1.0);
        let mut s = PadState { left: [e(self.lx), e(self.ly)], right: [e(self.rx), e(self.ry)], triggers: [f32::from(self.lt) / 255.0, f32::from(self.rt) / 255.0], ..Default::default() };
        for (b, n) in BITS { s.set(n, self.botoes & b != 0); }
        s
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pagina { Titulo, Mundos, Criar, Apagar, Servidores, Mods, Conquistas, Opcoes, Amigos, Skins, Mover, Pausa, Controle, Ajustes, Testes, Video, Sodio }
impl Pagina {
    pub const TODAS: [Pagina; 17] = [Self::Titulo, Self::Mundos, Self::Criar, Self::Apagar, Self::Servidores, Self::Mods, Self::Conquistas, Self::Opcoes, Self::Amigos, Self::Skins, Self::Mover, Self::Pausa, Self::Controle, Self::Ajustes, Self::Testes, Self::Video, Self::Sodio];
    pub fn nome(self) -> &'static str { ["Título", "Escolha um mundo", "Criar mundo", "Apagar mundo", "Servidores", "Mods", "Conquistas", "Ajuda e Opções", "Amigos", "Skins", "Mundo", "Jogo pausado", "Teste do controle", "Controles e câmera", "Testes do sistema", "Configurações de vídeo", "Opções de vídeo do Sodium"][self as usize] }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Saida { pub sair: bool, pub salvar: bool, pub testar: bool, pub pedido: Option<Pedido> }

#[derive(Default, Clone, Copy)]
pub struct Medida { pub fps: f32, pub pior_us: u32, pub media_us: u32, quadros: u32, desde: i64, pior: u32, soma: u32 }

pub struct Sessao {
    pub config: PadSettings,
    pub jogo: Jogo,
    pub pagina: Pagina,
    pub pads: [Option<PadState>; 4],
    pub dono: Option<usize>,
    pub pausado: bool,
    pub selecao: usize,
    pub hotbar: usize,
    /// Vaga escolhida na janela aberta
    pub vaga: usize,
    rolou: i64,
    /// Claridade da cena, de 50 a 100; textos e janelas não mudam
    pub claridade: u8, pub video: Video,
    /// Volume dos sons e da música, em %
    pub volumes: [u8; 2],
    /// Medidas de desempenho por cima do jogo (BACK)
    pub medidas: bool,
    /// Quadro em que o item da mão mudou, para mostrar o nome
    pub trocou: i64,
    /// 0 primeira pessoa, 1 por trás, 2 de frente
    pub visao: u8,
    /// Há um mundo aberto; sem ele, `jogo` é o cenário do título
    pub no_mundo: bool,
    pub mundos: [Option<Resumo>; 3],
    pub vaga_mundo: usize,
    /// Mundo sendo criado: criativo, dificuldade, semente
    pub novo: (bool, u8, i64),
    /// Mods ligados, um bit por um
    pub mods: u32, /// Pacotes de mod achados na pasta do jogo
    pub pacotes: [bool; menu::MODS.len()], pub sodio: crate::sodio::Rascunho, /// Bytes: malhas usados e total, terreno distante usados e total, memória do jogo
    pub memoria: [u32; 5],
    /// A tela ainda mostra "Construindo o terreno": o mundo espera, para ninguém morrer sem ver.
    pub carregando: bool,
    pub skins: Galeria,
    /// A folha do menu do pacote está na GPU
    pub arte: bool,
    /// Nome do perfil do Xbox que está jogando
    pub perfil: String,
    /// Telas de abertura que ainda faltam e quando começou a atual
    pub intro: (u8, i64),
    pub sair: bool,
    pub pedido: Option<Pedido>,
    pub feitos_vistos: u32,
    /// Conquista na tela e quando apareceu
    pub aviso: Option<(usize, i64)>, /// Problema para mostrar no alto da tela por alguns segundos
    pub recado: Option<(String, i64)>, /// Pedido para abrir o teclado do Xbox
    pub quer_teclado: bool, /// Chat aberto
    pub escreve: Option<crate::chat::Escrita>, /// Trapaças do mundo sendo criado; sem escolha, valem no criativo
    pub trapacas: Option<bool>,
    segura_b: i64,
    largar: bool, /// O pulo foi apertado desde o último tick, mesmo que já solto
    pulou: bool,
    pub aberturas: u32,
    pub ticks: u32,
    pub quadros: u32,
    pub ultima: Option<(Button, u32)>,
    pub medida: Medida, /// Tempo médio de cada etapa do quadro em µs: jogo, mundo, telas, cena, fim; e o das linhas de trabalho por quadro
    pub fases: [u32; 6],
    pub eventos: Vec<String>,
    pub motores: [Option<[u16; 2]>; 4],
    timer: Timer,
    edges: [Edges; 4],
    teclas: [bool; 4],
    pulso: Option<(Pulse, i64)>,
    repete: Option<(Button, i64)>,
    muda_em: Option<i64>,
    pub ms: i64,
}
/// Duração de cada tela de abertura e do esmaecer, em ms.
pub const INTRO: i64 = 2600; pub const ESMAECE: i64 = 350;
pub const CLARIDADE: u8 = 90;
pub const AJUSTES: [&str; 12] = ["Sensibilidade da câmera", "Inverter câmera na horizontal", "Inverter câmera na vertical", "Zona morta do analógico esquerdo", "Zona morta do analógico direito", "Vibração", "Força da vibração", "Agachar", "Claridade da imagem", "Volume dos sons", "Volume da música", "Restaurar padrões"];

impl Sessao {
    pub fn nova(ms: i64, salvo: Option<&str>) -> Self {
        let mut config = PadSettings::parse(salvo.unwrap_or(""));
        let mut video = Video::default(); let (mut aberturas, mut hotbar, mut mods, mut medidas, mut claridade, mut volumes) = (0, 0, 0u32, false, CLARIDADE, [100u8; 2]);
        config.extra.retain(|(k, v)| {
            let Some(k) = k.strip_prefix("ultra.") else { return true };
            let n: Vec<f64> = v.split(' ').filter_map(|v| v.parse().ok()).filter(|v: &f64| v.is_finite()).collect();
            match (k, &n[..]) {
                ("aberturas", [a]) => aberturas = *a as u32,
                ("video", n) => video = Video::le(n), ("mods", [a]) => mods = *a as u32, ("pele", _) => {} ("claridade", [a]) => claridade = (*a as u8).clamp(50, 100), ("volumes", [a, b]) => volumes = [*a as u8, *b as u8].map(|v| v.min(100)), ("medidas", [a]) => medidas = *a == 1.0,
                ("hotbar", [a]) => hotbar = (*a as usize).min(8),
                _ => {}
            }
            false
        });
        Self {
            fases: [0; 6], config, jogo: if cfg!(test) { Jogo::novo(360) } else { menu::cenario() }, pagina: Pagina::Titulo, pads: [None; 4], dono: None, pausado: true, selecao: 0, hotbar, pacotes: [false, false, true, true, true], sodio: Default::default(), memoria: [0; 5], carregando: false, vaga: 0, rolou: 0, claridade, video, volumes, medidas, trocou: -9999, visao: 0, no_mundo: false, mundos: [None; 3], vaga_mundo: 0, novo: (false, 2, 0), mods, skins: Galeria::nova(), arte: false, perfil: String::new(), intro: (0, ms), sair: false, pedido: None, feitos_vistos: 0, aviso: None, recado: None, quer_teclado: false, escreve: None, trapacas: None, segura_b: 0, largar: false, pulou: false, aberturas: aberturas.saturating_add(1), ticks: 0, quadros: 0, ultima: None, medida: Medida { desde: ms, ..Default::default() },
            eventos: Vec::new(), motores: [None; 4], timer: Timer::new(20.0, ms), edges: Default::default(), teclas: [false; 4], pulso: None, repete: None, muda_em: None, ms,
        }
    }
    pub fn texto_salvo(&self) -> String {
        format!("{}ultra.aberturas:{}\nultra.hotbar:{}\nultra.mods:{}\nultra.medidas:{}\nultra.claridade:{}\nultra.volumes:{} {}\nultra.video:{}\n", self.config.serialize(), self.aberturas, self.hotbar, self.mods, u8::from(self.medidas), self.claridade, self.volumes[0], self.volumes[1], self.video.texto())
    }
    pub fn recado(&mut self, m: &str) { self.recado = Some((m.into(), self.ms)); }
    pub fn parcial(&self) -> f32 { self.timer.game_time_delta_partial_tick(false) }
    fn vibra(&mut self, r: Rumble) {
        if let Some(p) = r.pulse().filter(|_| self.config.vibration) { self.pulso = Some((p.scaled(self.config.vibration_strength, 0.0), self.ms + i64::from(p.millis))); }
    }

    /// Um quadro. `us` é quanto o quadro anterior levou para ser feito, sem contar a espera pela tela.
    pub fn quadro(&mut self, ms: i64, brutos: &[Option<Bruto>; 4], us: u32) -> Saida {
        let mut s = Saida::default();
        let segundos = (ms - self.ms).clamp(0, 250) as f32 / 1000.0;
        self.ms = ms;
        self.quadros += 1;
        self.mede(ms, us);
        for i in 0..4 {
            let novo = brutos[i].map(|b| b.estado());
            if novo.is_some() != self.pads[i].is_some() { self.eventos.push(format!("controle {} {}", i + 1, if novo.is_some() { "ligado" } else { "desligado" })); }
            self.pads[i] = novo;
            let mudou = match &novo { Some(p) => self.edges[i].update(p, self.config.trigger_threshold), None => { self.edges[i].release_all(); Vec::new() } };
            if novo.is_none() && self.dono == Some(i) { self.dono = None; self.solta(); s.salvar |= self.muda_em.take().is_some(); }
            // sem dono, qualquer botão assume; na primeira vez basta estar ligado. Com dono, outro controle assume com START.
            let assume = match self.dono { None => novo.is_some() && (self.quadros == 1 || mudou.iter().any(|m| m.1)), Some(d) => d != i && mudou.contains(&(Button::Start, true)) };
            if assume { self.solta(); self.dono = Some(i); self.eventos.push(format!("jogador no controle {}", i + 1)); continue; }
            if self.dono != Some(i) { continue; }
            for (b, desce) in mudou { self.botao(b, desce, &mut s); }
        }
        if self.intro.0 > 0 && ms - self.intro.1 >= INTRO { self.intro = (self.intro.0 - 1, ms); }
        self.pausado = self.dono.is_none();
        self.timer.update_pause_state(self.pausado);
        let ticks = self.timer.advance_game_time(ms, |m| m).min(10);
        if let Some(p) = self.dono.and_then(|d| self.pads[d]) {
            if self.jogando() { let t = pad::look_delta(p.right, &self.config, segundos, false); self.jogo.jogador.olha(t); }
            for _ in 0..ticks { self.tick(&p); }
            // na página do teste, B é um botão testado: precisa ser segurado para voltar
            if self.pagina == Pagina::Controle && p.held(Button::East) { if self.segura_b == 0 { self.segura_b = ms; } else if ms - self.segura_b > 700 { self.volta(); } } else { self.segura_b = 0; }
            if self.intro.0 == 0 { self.menu(&p); }
        }
        if self.muda_em.is_some_and(|t| ms >= t) { self.muda_em = None; s.salvar = true; }
        s.pedido = self.pedido.take(); s.sair |= core::mem::take(&mut self.sair);
        if self.no_mundo { let novos = self.jogo.feitos & !self.feitos_vistos; if self.aviso.is_some_and(|a| ms - a.1 > 5000) { self.aviso = None; } if novos != 0 && self.aviso.is_none() { let i = novos.trailing_zeros() as usize; self.feitos_vistos |= 1 << i; if i < menu::FEITOS.len() { self.aviso = Some((i, ms)); self.eventos.push(format!("conquista {i}")); } } } else { self.aviso = None; if self.pagina != Pagina::Testes { self.jogo.tempo_total = (ms / 50) as _; self.jogo.jogador.yaw = -20.0 + libm::sinf((ms % 120_000) as f32 / 120_000.0 * core::f32::consts::TAU) * 35.0; } }
        if s.sair { s.salvar = true; self.solta(); self.dono = None; }
        self.motores();
        s
    }
    fn mede(&mut self, ms: i64, us: u32) {
        let m = &mut self.medida;
        m.quadros += 1; m.pior = m.pior.max(us); m.soma = m.soma.saturating_add(us);
        if ms - m.desde >= 1000 {
            *m = Medida { fps: m.quadros as f32 * 1000.0 / (ms - m.desde) as f32, pior_us: m.pior, media_us: m.soma / m.quadros, desde: ms, ..Default::default() };
        }
    }
    pub fn solta(&mut self) { self.repete = None; self.pulso = None; self.teclas = [false; 4]; self.jogo.jogador.correndo = false; self.jogo.solta_correr(); }
    /// Andando no mundo, sem janela aberta e vivo.
    fn jogando(&self) -> bool { self.pagina == Pagina::Mover && self.escreve.is_none() && self.jogo.posse.janela.is_none() && self.jogo.vigia.is_none() && !self.jogo.vida.morto }
    fn escolhe(&mut self, n: usize) { self.hotbar = n; self.muda_em = Some(self.ms + 1000); self.trocou = self.ms; }
    /// Botões com uma janela aberta: A pega tudo, X metade, Y manda para o outro lado, B fecha.
    fn janela(&mut self, b: Button) {
        let Some(j) = self.jogo.posse.janela else { return }; let v = j.vagas(); let q = v[self.vaga.min(v.len() - 1)].0;
        if let Janela::Criativo(a) = j { match (b, q) {
            // a ordem é a que se vê: de cima, da esquerda para a direita, e depois embaixo
            (Button::LeftBumper | Button::RightBumper, _) => { let n = if b == Button::RightBumper { 1 } else { abas() - 1 }; self.jogo.posse.troca_aba((a + n) % abas()); self.vaga = self.jogo.posse.janela.map_or(0, |j| j.comeco(self.hotbar)); return; }
            // BACK vai direto para as abas dos mods e volta delas
            (Button::Select, _) if abas() > crate::criativo::ABAS => { self.jogo.posse.troca_aba(if a < crate::criativo::ABA_MOD { crate::criativo::ABA_MOD } else { 0 }); self.vaga = self.jogo.posse.janela.map_or(0, |j| j.comeco(self.hotbar)); return; }
            (Button::DPadDown, Vaga::Cat(36..)) if self.jogo.posse.cat.rola(1) => return, (Button::DPadUp, Vaga::Cat(0..9)) if self.jogo.posse.cat.rola(-1) => return, _ => {}
        } }
        match b {
            Button::South => self.jogo.posse.clica(q, false), Button::West => self.jogo.posse.clica(q, true), Button::North => self.jogo.posse.manda(q),
            Button::East => for i in self.jogo.posse.fecha() { self.jogo.joga(i); },
            Button::DPadUp => self.vaga = anda(&v, self.vaga, 0, -1), Button::DPadDown => self.vaga = anda(&v, self.vaga, 0, 1), Button::DPadLeft => self.vaga = anda(&v, self.vaga, -1, 0), Button::DPadRight => self.vaga = anda(&v, self.vaga, 1, 0), _ => {}
        }
    }
    pub fn abre_chat(&mut self, t: &str) { self.solta(); if !self.config.toggle_sneak { self.jogo.jogador.agachado = false; } self.escreve = Some(crate::chat::Escrita::nova(t, &self.jogo)); }
    /// Botões com o chat aberto: A envia, X abre o teclado, Y aceita a sugestão, B fecha.
    fn no_chat(&mut self, b: Button) {
        let Some(e) = &mut self.escreve else { return }; let n = e.sugere.len(); let j = &self.jogo; match b {
            Button::South => { let t = core::mem::take(&mut e.t); self.escreve = None; self.jogo.escreveu(&t); if self.jogo.vida.morto { self.jogo.vigia = None; } } Button::East => self.escreve = None, Button::West => self.quer_teclado = true, Button::North => e.completa(j),
            Button::DPadUp if n > 0 => e.sel = (e.sel + n - 1) % n, Button::DPadDown if n > 0 => e.sel = (e.sel + 1) % n, Button::DPadUp => e.historico(j, 1), Button::DPadDown => e.historico(j, -1), Button::DPadLeft => e.apaga(j), Button::DPadRight => if e.t.chars().count() < crate::chat::LETRAS && !e.t.ends_with(' ') { e.t.push(' '); e.olha(j); },
            Button::LeftBumper => e.rola += 5, Button::RightBumper => e.rola = e.rola.saturating_sub(5), _ => {} }
    }
    /// O texto que volta do teclado do Xbox vai para o chat aberto ou para a semente do mundo.
    pub fn digitou(&mut self, t: &[u16]) { if let Some(e) = &mut self.escreve { e.t = String::from_utf16_lossy(t).chars().filter(|c| !c.is_control()).take(crate::chat::LETRAS).collect(); e.olha(&self.jogo); } else { self.novo.2 = menu::semente(t).unwrap_or_else(|| menu::sorteia(self.ms)); } }
    fn tick(&mut self, p: &PadState) {
        self.ticks += 1;
        let pulou = core::mem::take(&mut self.pulou); let mover = if self.jogando() { pad::move_vector(p.left, self.config.move_deadzone) } else { None }.unwrap_or([0.0; 2]);
        self.teclas = pad::eight_direction_keys_held(mover, self.teclas);
        if self.carregando { self.largar = Default::default(); } else if self.pagina == Pagina::Mover {
            let l = self.config.trigger_threshold;
            let antes = self.jogo.vida.vida;
            self.jogo.tick(&Comandos { mover, pular: self.escreve.is_none() && p.held(Button::South) || pulou, atacar: self.escreve.is_none() && p.triggers[1] >= l, usar: self.escreve.is_none() && p.triggers[0] >= l, largar: core::mem::take(&mut self.largar) }, self.hotbar);
            if self.jogo.vida.vida < antes { self.jogo.vigia = None; self.vibra(Rumble::Hurt(antes - self.jogo.vida.vida)); }
            if !core::mem::take(&mut self.jogo.quebrados).is_empty() { self.vibra(Rumble::BlockBroken); }
            if let Some((d, r)) = self.jogo.estrondo.take() { self.vibra(Rumble::Explosion { distance: d, radius: r }); }
        }
    }
    fn botao(&mut self, b: Button, desce: bool, s: &mut Saida) {
        if desce { self.ultima = Some((b, self.quadros)); self.eventos.push(format!("botao {}", b.name())); }
        if self.intro.0 > 0 { if desce && matches!(b, Button::South | Button::Start | Button::East) { self.intro = (self.intro.0 - 1, self.ms); } return; }
        let ligado = |x: &Self, b| x.dono.is_some_and(|d| x.edges[d].is_held(b));
        if desce && matches!(b, Button::Start | Button::Select) && ligado(self, Button::Start) && ligado(self, Button::Select) { s.sair = true; return; }
        if desce && b == Button::Start {
            match self.pagina { Pagina::Mover => if self.escreve.is_some() { self.escreve = None; } else if self.jogo.vigia.is_some() { self.jogo.vigia = None; } else if self.jogo.posse.janela.is_some() { self.janela(Button::East); } else { self.vai(Pagina::Pausa); }, Pagina::Pausa => self.vai(Pagina::Mover), Pagina::Titulo => {} _ => self.volta() }
            s.salvar |= self.muda_em.take().is_some();
            return;
        }
        match self.pagina {
            Pagina::Controle => {}
            Pagina::Testes => if desce && b == Button::East { self.volta(); } else { s.testar |= desce && b == Button::South; },
            Pagina::Ajustes => if desce && b == Button::East { self.volta(); } else if desce && matches!(b, Button::South | Button::DPadUp | Button::DPadDown | Button::DPadLeft | Button::DPadRight) { self.ajusta(b); },
            Pagina::Mover if self.escreve.is_some() => if desce { self.no_chat(b); },
            Pagina::Mover if self.jogo.vida.morto => if desce && b == Button::South { self.jogo.renasce(); },
            // tablet das câmeras: só troca de câmera ou guarda
            Pagina::Mover if self.jogo.vigia.is_some() => if desce { match b { Button::LeftBumper | Button::DPadLeft => self.jogo.troca_camera(-1), Button::RightBumper | Button::DPadRight => self.jogo.troca_camera(1), Button::East => self.jogo.vigia = None, _ => {} } },
            Pagina::Mover if self.jogo.posse.janela.is_some() => if desce { self.janela(b); },
            Pagina::Mover => match acao(b) {
                "key.inventory" if desce => { if self.jogo.abre_o_meu_bote() {} else if self.jogo.criativo { let j = &mut self.jogo; j.posse.abre_criativo(&j.mundo.reg); } else { self.jogo.posse.abre(Janela::Mochila); } self.jogo.jogador.correndo = false; }
                "key.jump" => self.pulou |= desce,
                "key.chat" if desce => self.abre_chat(""), pad::RADIAL if desce => self.abre_chat("/"),
                "key.togglePerspective" if desce => self.visao = (self.visao + 1) % 3,
                "key.drop" if desce => { self.largar = true; self.vibra(Rumble::ItemStackSplit); }
                "key.swapOffhand" if desce => { self.jogo.troca_maos(self.hotbar); self.trocou = self.ms; }
                "key.sprint" => if desce { self.jogo.aperta_correr(); } else { self.jogo.solta_correr(); },
                "key.sneak" => { if !self.config.toggle_sneak || self.jogo.jogador.voando { self.jogo.jogador.agachado = desce; } else if desce { self.jogo.jogador.agachado ^= true; } self.jogo.jogador.correndo = false; }
                pad::HOTBAR_NEXT if desce => { self.escolhe((self.hotbar + 1) % 9); }
                pad::HOTBAR_PREVIOUS if desce => { self.escolhe((self.hotbar + 8) % 9); }
                _ => {}
            },
            _ => if desce { self.escolha(b); },
        }
    }
    pub fn muda_depois(&mut self) { self.muda_em = Some(self.ms + 1000); }
    /// Direcional ou analógico segurado nos ajustes: repete com a espera e o intervalo do Horizon.
    fn menu(&mut self, p: &PadState) {
        let aberta = self.pagina == Pagina::Mover && (self.jogo.posse.janela.is_some() || self.escreve.is_some()); if self.escreve.is_none() && self.jogo.posse.janela.is_none() { self.vaga = usize::MAX; } if !aberta { self.vaga = usize::MAX; if matches!(self.pagina, Pagina::Mover | Pagina::Controle | Pagina::Testes) { return; } }
        if let Some(j) = self.jogo.posse.janela.filter(|_| self.vaga == usize::MAX) { self.vaga = j.comeco(self.hotbar); }
        // o analógico da direita rola a grade do criativo
        if let Some(e) = self.escreve.as_mut().filter(|_| p.right[1].abs() > 0.4 && self.ms >= self.rolou) { self.rolou = self.ms + 90; e.rola = if p.right[1] > 0.0 { e.rola + 1 } else { e.rola.saturating_sub(1) }; }
        if aberta && self.jogo.posse.janela.is_some() && p.right[1].abs() > 0.4 && self.ms >= self.rolou { self.rolou = self.ms + 90; self.jogo.posse.cat.rola(if p.right[1] > 0.0 { -1 } else { 1 }); }
        let [x, y] = p.left;
        let seguro = if self.repete.is_some_and(|r| p.held(r.0)) { self.repete.map(|r| r.0) }
            else if let Some(b) = [Button::DPadUp, Button::DPadDown, Button::DPadLeft, Button::DPadRight].into_iter().find(|b| p.held(*b)) { Some(b) }
            else if x.abs().max(y.abs()) < 0.5 { None } else if x.abs() > y.abs() { Some(if x > 0.0 { Button::DPadRight } else { Button::DPadLeft }) } else { Some(if y > 0.0 { Button::DPadUp } else { Button::DPadDown }) };
        let Some(b) = seguro else { self.repete = None; return };
        let seg = |v: f32| (v * 1000.0) as i64;
        match self.repete {
            Some((a, t)) if a == b => if self.ms >= t { self.repete = Some((b, self.ms + seg(self.config.repeat_interval))); self.passo(b); },
            _ => { self.repete = Some((b, self.ms + seg(self.config.repeat_delay))); if !p.held(b) { self.passo(b); } } // o direcional já agiu ao descer
        }
    }
    fn passo(&mut self, b: Button) { match self.pagina { Pagina::Ajustes => self.ajusta(b), Pagina::Mover if self.escreve.is_some() => self.no_chat(b), Pagina::Mover => self.janela(b), _ => self.escolha(b) } }
    fn ajusta(&mut self, b: Button) {
        let n = AJUSTES.len();
        match b { Button::DPadUp => { self.selecao = (self.selecao + n - 1) % n; return; } Button::DPadDown => { self.selecao = (self.selecao + 1) % n; return; } _ => {} }
        let antes = self.config.clone();
        let (c, luz) = (&mut self.config, self.claridade);
        let passo = |v: f32, tam: f32, max: f32| { let k = if b == Button::DPadLeft { -1.0 } else { 1.0 }; (libm::roundf(v / tam + k) * tam * 1000.0 + 0.5).max(0.0) as u32 as f32 / 1000.0 }.min(max);
        match self.selecao {
            0 => c.look_sensitivity = passo(c.look_sensitivity, 0.05, 1.0),
            1 => c.invert_x ^= true,
            2 => c.invert_y ^= true,
            3 => c.move_deadzone = passo(c.move_deadzone, 0.01, pad::DEADZONE_MAX),
            4 => c.look_deadzone = passo(c.look_deadzone, 0.01, pad::DEADZONE_MAX),
            5 => c.vibration ^= true,
            6 => c.vibration_strength = passo(c.vibration_strength, 0.05, 1.0),
            7 => c.toggle_sneak ^= true,
            8 => self.claridade = if b == Button::DPadLeft { luz.saturating_sub(5).max(50) } else { (luz + 5).min(100) },
            n @ (9 | 10) => { let v = &mut self.volumes[n - 9]; *v = if b == Button::DPadLeft { v.saturating_sub(5) } else { (*v + 5).min(100) }; self.muda_em = Some(self.ms + 1000); }
            _ => if b == Button::South { self.claridade = CLARIDADE; self.volumes = [100; 2]; self.muda_em = Some(self.ms + 1000); *c = PadSettings { extra: core::mem::take(&mut c.extra), ..Default::default() }; },
        }
        if self.claridade != luz { self.muda_em = Some(self.ms + 1000); }
        if self.config != antes { self.muda_em = Some(self.ms + 1000); if self.selecao == 5 || self.selecao == 6 { self.vibra(Rumble::BlockBroken); } }
    }
    /// Força de cada motor agora. Na tela do controle, os gatilhos comandam os motores direto.
    fn motores(&mut self) {
        if self.pulso.is_some_and(|p| self.ms >= p.1) { self.pulso = None; }
        let forca = match (self.dono.and_then(|d| self.pads[d]), self.pulso) {
            (Some(p), _) if self.pagina == Pagina::Controle && self.config.vibration => { let p = Pulse { strong: p.triggers[0], weak: p.triggers[1], triggers: [0.0; 2], millis: 0 }.scaled(self.config.vibration_strength, 0.0); [p.strong, p.weak] }
            (_, Some((p, _))) => [p.strong, p.weak],
            _ => [0.0; 2],
        }.map(|v| (v * 65535.0) as u16);
        for i in 0..4 { self.motores[i] = self.pads[i].map(|_| if self.dono == Some(i) { forca } else { [0; 2] }); }
    }
}
/// A ação que o botão faz no jogo, pela tabela padrão do Horizon.
pub fn acao(b: Button) -> &'static str { pad::ACTIONS.iter().find(|a| a.1 == Some(b)).map_or("", |a| a.0) }

#[cfg(test)]
mod testes {
    use super::*;
    fn b(botoes: u16) -> Option<Bruto> { Some(Bruto { botoes, ..Default::default() }) }
    struct Sim { s: Sessao, ms: i64, so: Saida }
    impl Sim {
        fn nova(t: Option<&str>) -> Self { Self { s: Sessao::nova(1000, t), ms: 1000, so: Saida::default() } }
        fn passa(&mut self, p: [Option<Bruto>; 4], ms: i64) -> Saida {
            let (fim, mut s) = (self.ms + ms, Saida::default());
            while self.ms < fim { self.ms = (self.ms + 16).min(fim); let q = self.s.quadro(self.ms, &p, 0); s.salvar |= q.salvar; s.sair |= q.sair; s.testar |= q.testar; s.pedido = q.pedido.or(s.pedido); }
            self.so = s; s
        }
        /// Sessão já dentro de um mundo novo.
        fn dentro() -> Self { let mut t = Self::nova(None); t.um(b(0), 32); t.s.entra(Jogo::novo(360)); t }
        fn um(&mut self, p: Option<Bruto>, ms: i64) -> Saida { self.passa([p, None, None, None], ms) }
        fn toca(&mut self, botoes: u16) -> Saida { let a = self.um(b(botoes), 48); let c = self.um(b(0), 48); Saida { sair: a.sair | c.sair, salvar: a.salvar | c.salvar, testar: a.testar | c.testar, pedido: a.pedido.or(c.pedido) } }
    }
    #[test]
    fn vinte_ticks_por_segundo_em_qualquer_taxa_de_quadros() {
        for quadro in [1, 7, 16, 17, 33, 50, 120, 400] {
            let (mut s, mut ms) = (Sessao::nova(0, None), 0);
            while ms < 20_000 { ms += quadro; s.quadro(ms, &[b(0), None, None, None], 0); }
            assert!((i64::from(s.ticks) - ms / 50).abs() <= 1, "{quadro} ms: {} ticks em {ms}", s.ticks);
        }
        let mut s = Sessao::nova(0, None);
        s.quadro(5000, &[b(0), None, None, None], 0);
        assert_eq!(s.ticks, 10, "uma travada longa não dispara centenas de ticks");
    }
    #[test]
    fn botoes_do_xbox() {
        for (bit, n) in BITS { let e = Bruto { botoes: bit, ..Default::default() }.estado(); assert!(e.held(n)); assert_eq!(e.buttons.count_ones(), 1); }
        let e = Bruto { lx: -32768, ly: 32767, lt: 255, ..Default::default() }.estado();
        assert_eq!((e.left, e.triggers), ([-1.0, 1.0], [1.0, 0.0]));
    }
    #[test]
    fn desligar_pausa_e_outro_controle_assume() {
        let mut t = Sim::nova(None);
        t.um(b(0), 500);
        assert_eq!((t.s.dono, t.s.pausado), (Some(0), false));
        let n = t.s.ticks;
        t.um(None, 1000);
        assert_eq!((t.s.dono, t.s.pausado, t.s.ticks, t.s.motores), (None, true, n, [None; 4]));
        t.passa([None, None, b(0), None], 500);
        assert_eq!(t.s.dono, None, "ligado, mas ninguém apertou");
        t.passa([None, None, b(0x1000), None], 32);
        assert_eq!((t.s.dono, t.s.pausado), (Some(2), false));
        t.passa([b(0x10), None, b(0), None], 32);
        assert_eq!((t.s.dono, t.s.pagina), (Some(0), Pagina::Titulo), "START em outro controle assume, sem trocar de tela");
    }
    #[test]
    fn menu_leva_ao_mundo_e_volta() {
        let mut t = Sim::nova(None); t.um(b(0), 32); assert_eq!(t.s.pagina, Pagina::Titulo); t.toca(0x2000); t.toca(0x10); assert_eq!(t.s.pagina, Pagina::Titulo, "B e START não fazem nada no título");
        t.toca(0x1000); assert_eq!(t.s.pagina, Pagina::Mundos); t.toca(2); t.toca(0x1000); assert_eq!((t.s.pagina, t.s.vaga_mundo), (Pagina::Criar, 1)); t.toca(2); t.toca(0x1000); assert!(t.s.novo.0); t.toca(1); t.s.novo.2 = 77;
        let Some(Pedido::Cria { vaga: 1, semente: 77, criativo: true, dificuldade: 2, trapacas: true }) = t.toca(0x1000).pedido else { panic!() }; t.s.entra(menu::cria(77, true, 2)); t.s.jogo.raio = 1; while t.s.jogo.carrega() {} t.um(b(0), 200); assert_eq!((t.s.pagina, t.s.no_mundo), (Pagina::Mover, true));
        t.toca(0x10); assert_eq!(t.s.pagina, Pagina::Pausa); let n = t.s.jogo.tempo; t.um(b(0), 500); assert_eq!(t.s.jogo.tempo, n, "pausado não anda"); t.toca(0x2000); assert_eq!(t.s.pagina, Pagina::Mover); t.um(b(0), 200); assert!(t.s.jogo.tempo > n);
        t.toca(0x10); t.toca(1); assert_eq!(t.toca(0x1000).pedido, Some(Pedido::Volta)); let guardado = t.s.jogo.texto_salvo(); t.s.sai_do_mundo(); assert_eq!((t.s.pagina, t.s.no_mundo, t.s.mundos[1].map(|m| (m.criativo, m.semente))), (Pagina::Titulo, false, Some((true, 77)))); assert_eq!(menu::Resumo::le(&guardado), t.s.mundos[1]); assert_eq!(menu::Resumo::le("apagado"), None);
        t.toca(0x1000); assert_eq!(t.s.selecao, 1); assert_eq!(t.toca(0x1000).pedido, Some(Pedido::Abre(1))); t.toca(0x8000); assert_eq!(t.s.pagina, Pagina::Apagar); t.toca(0x1000); assert!(t.s.mundos[1].is_some(), "o primeiro A não apaga"); t.toca(0x8000); t.toca(2); assert_eq!(t.toca(0x1000).pedido, Some(Pedido::Apaga(1))); assert!(t.s.mundos[1].is_none());
        t.toca(0x2000); for _ in 0..6 { t.toca(2); } let s = t.toca(0x1000); assert!(s.sair && s.salvar);
    }
    #[test]
    fn o_mundo_espera_a_tela_de_carregar() { let mut t = Sim::nova(None); t.um(b(0), 32); t.s.entra(Jogo::novo(360)); t.s.pagina = Pagina::Mover; t.s.carregando = true; let n = t.s.jogo.tempo_total; t.um(b(0), 1000); assert_eq!(t.s.jogo.tempo_total, n); t.s.carregando = false; while t.s.jogo.carrega() {} t.um(b(0), 1000); assert!(t.s.jogo.tempo_total > n); }
    #[test]
    fn mods_desligados_e_guardados() {
        let mut t = Sim::nova(None); t.um(b(0), 32); assert_eq!(t.s.mods, 0); t.toca(2); t.toca(2); t.toca(0x1000); assert_eq!(t.s.pagina, Pagina::Mods); t.toca(0x1000); assert_eq!(t.s.mods, 0, "mod sem pacote não liga"); t.s.pacotes = [true; 5]; t.toca(0x1000); assert_eq!(t.s.mods, 3, "o FNaF traz o Bookworm"); t.toca(0x1000); assert_eq!(t.s.mods, 2); t.toca(0x1000); t.toca(2); t.toca(0x1000); assert_eq!(t.s.mods, 0, "sem Bookworm não há FNaF");
        t.s.mods = 1; t.toca(0x2000); assert_eq!((t.s.pagina, t.s.selecao), (Pagina::Titulo, 2)); t.toca(8); assert_eq!(t.s.selecao, 7); let mut b2 = t.s.skins.ativa.clone(); b2.nome = "b.png".into(); b2.soma = 9; t.s.skins.abas[0].push(b2); t.toca(0x1000); t.toca(2); t.toca(0x1000); assert!(t.s.skins.muda); assert_eq!(t.s.skins.ativa.nome, "b.png"); t.toca(4); assert_eq!((t.s.skins.aba, menu::linhas(&t.s).len()), (1, 0)); t.toca(0x1000); t.toca(0x100); assert_eq!((t.s.skins.aba, t.s.selecao), (0, 1)); let n = Sessao::nova(0, Some(&t.s.texto_salvo())); assert_eq!(n.mods, 1);
    }
    #[test]
    fn telas_sair_e_testar() {
        let mut t = Sim::nova(None); t.um(b(0), 32); t.s.vai(Pagina::Opcoes); t.toca(2); t.toca(2); t.toca(0x1000); assert_eq!(t.s.pagina, Pagina::Testes); assert!(t.toca(0x1000).testar); t.toca(0x2000); assert_eq!((t.s.pagina, t.s.selecao), (Pagina::Opcoes, 2));
        t.toca(1); t.toca(0x1000); assert_eq!(t.s.pagina, Pagina::Controle); assert!(!t.toca(0x1000).testar); t.toca(0x2000); assert_eq!(t.s.pagina, Pagina::Controle, "um toque em B só acende o B"); t.um(b(0x2000), 900); assert_eq!(t.s.pagina, Pagina::Opcoes); t.um(b(0), 48);
        t.um(b(0x20), 48); let s = t.um(b(0x30), 48); assert!(s.sair && s.salvar);
    }
    #[test]
    fn chat_abre_completa_e_envia() {
        let mut t = Sim::dentro(); t.s.jogo.nascem = false; t.s.jogo.trapacas = true; t.s.jogo.raio = 1; while t.s.jogo.carrega() {} t.um(b(0), 200); t.toca(8); assert_eq!(t.s.escreve.as_ref().map(|e| e.t.as_str()), Some("/")); let y = t.s.jogo.jogador.pos;
        t.s.digitou(&"/gamemode c".encode_utf16().collect::<Vec<_>>()); t.toca(0x8000); assert_eq!(t.s.escreve.as_ref().unwrap().t, "/gamemode creative "); t.toca(4); t.toca(8); assert_eq!(t.s.escreve.as_ref().unwrap().t, "/gamemode "); t.toca(0x8000); t.toca(0x1000); assert!(t.s.escreve.is_none() && t.s.jogo.criativo); assert!((t.s.jogo.jogador.pos[0] - y[0]).abs() < 0.01 && t.s.jogo.chat.falas.len() == 1);
        t.toca(1); t.toca(1); assert_eq!(t.s.escreve.as_ref().unwrap().t.trim(), "/gamemode creative"); t.toca(0x2000); assert!(t.s.escreve.is_none()); t.toca(1); t.toca(0x4000); assert!(core::mem::take(&mut t.s.quer_teclado)); t.toca(0x10); assert!(t.s.escreve.is_none() && t.s.pagina == Pagina::Mover);
    }
    #[test]
    fn conquista_avisa_uma_vez() { let mut t = Sim::dentro(); t.s.jogo.nascem = false; t.s.jogo.feitos |= 1 << 1; t.um(b(0), 100); assert_eq!(t.s.aviso.map(|a| a.0), Some(1)); t.um(b(0), 5200); assert_eq!(t.s.aviso, None); }
    #[test]
    fn ajustes_repetem_e_salvam_uma_vez() {
        let mut t = Sim::nova(None);
        t.um(b(0), 32); t.s.vai(Pagina::Ajustes);
        t.toca(8);
        assert!((t.s.config.look_sensitivity - 0.55).abs() < 1e-6, "{}", t.s.config.look_sensitivity);
        assert!(!t.so.salvar);
        assert!(t.um(b(0), 1500).salvar && !t.um(b(0), 1500).salvar);
        t.um(b(8), 340); assert!((t.s.config.look_sensitivity - 0.6).abs() < 1e-6);
        t.um(b(8), 200); assert!(t.s.config.look_sensitivity > 0.69);
        t.um(b(8), 3000); assert_eq!(t.s.config.look_sensitivity, 1.0);
        t.um(b(4), 9000); assert_eq!(t.s.config.look_sensitivity, 0.0);
        t.um(Some(Bruto { ly: -32768, ..Default::default() }), 32); assert_eq!(t.s.selecao, 1);
        let salvo = t.s.texto_salvo();
        let n = Sessao::nova(0, Some(&salvo));
        assert_eq!((n.config, n.aberturas), (t.s.config.clone(), 2));
        t.toca(0); for _ in 0..8 { t.toca(2); } t.toca(4); t.toca(4); assert_eq!((t.s.selecao, t.s.volumes), (9, [90, 100])); let n = Sessao::nova(0, Some(&t.s.texto_salvo())); assert_eq!(n.volumes, [90, 100]); for _ in 0..2 { t.toca(2); } assert_eq!(t.s.selecao, 11);
        t.toca(0x1000); assert_eq!((t.s.config.clone(), t.s.volumes), (PadSettings::default(), [100; 2]));
    }
    #[test]
    fn olhar_e_guardar() {
        let mut t = Sim::dentro();
        t.um(Some(Bruto { rx: 32767, ..Default::default() }), 448);
        assert!((t.s.jogo.jogador.yaw - (180.0 + 200.0 * 0.448)).abs() < 0.5, "{}", t.s.jogo.jogador.yaw);
        t.toca(0x100); assert_eq!(t.s.hotbar, 8);
        let r = Sessao::nova(0, Some("ultra.hotbar:99\nultra.aberturas:x\n"));
        assert_eq!((r.hotbar, r.aberturas), (8, 1));
    }
    #[test]
    fn janela_da_mochila_pelo_controle() {
        use crate::itens::p; let mut t = Sim::dentro(); for z in -2..=2 { for x in -2..=2 { let c = t.s.jogo.chunk_atual(); let g = t.s.jogo.ger.gera(c.0 + x, c.1 + z); t.s.jogo.mundo.recebe(g); } } t.s.jogo.posse.inv[0] = p(17, 0, 3);
        t.toca(0x8000); assert!(t.s.jogo.posse.janela.is_some()); t.um(b(0), 32); t.toca(0x1000); assert_eq!(t.s.jogo.posse.mao, p(17, 0, 3)); let yaw = t.s.jogo.jogador.yaw; t.um(Some(Bruto { rx: 32767, ..Default::default() }), 200); assert_eq!(t.s.jogo.jogador.yaw, yaw, "a câmera para");
        t.toca(1); t.toca(0x4000); assert_eq!((t.s.jogo.posse.mao.n, t.s.jogo.posse.inv[27].n), (2, 1)); t.um(Some(Bruto { lx: 32767, ..Default::default() }), 40); t.um(b(0), 32); t.toca(0x1000); assert_eq!(t.s.jogo.posse.inv[28].n, 2); t.toca(0x8000); assert!(t.s.jogo.posse.inv[0].n == 2); t.toca(0x2000); assert!(t.s.jogo.posse.janela.is_none());
        for n in [1, 2, 0] { t.toca(0x20); assert_eq!(t.s.visao, n); }
    }
    #[test]
    fn vibracao_acaba_sozinha_e_respeita_o_ajuste() {
        let mut t = Sim::nova(None);
        let g = |rt| Some(Bruto { rt, ..Default::default() }); t.um(b(0), 32); t.s.vai(Pagina::Controle);
        t.um(g(255), 32); assert_eq!(t.s.motores[0], Some([0, 65535]), "tela do controle: o gatilho comanda");
        t.um(b(0), 32); assert_eq!(t.s.motores[0], Some([0, 0]));
        t.s.entra(Jogo::novo(360)); t.um(b(0), 32);
        t.s.vibra(Rumble::BlockBroken); t.um(b(0), 32); assert_eq!(t.s.motores[0], Some([(0.7f32 * 65535.0) as u16, (0.65f32 * 65535.0) as u16]));
        t.um(g(255), 400); assert_eq!(t.s.motores[0], Some([0, 0]));
        t.s.config.vibration = false; t.um(b(0), 32); t.um(g(255), 32); assert_eq!(t.s.motores[0], Some([0, 0]));
    }
}
