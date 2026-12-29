//! Estado do programa a cada quadro: quem controla, telas, ticks, vibração e quando salvar.
use crate::{config::PadSettings, horizon::pad::{self, Button, Edges, PadState, Pulse, Rumble}, horizon::relogio::Timer, jogador::Jogador};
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
pub enum Pagina { Controle, Mover, Ajustes, Testes }
impl Pagina {
    pub const TODAS: [(Pagina, &str); 4] = [(Pagina::Controle, "Controle"), (Pagina::Mover, "Movimento"), (Pagina::Ajustes, "Ajustes"), (Pagina::Testes, "Testes")];
    fn seguinte(self) -> Self { Self::TODAS[(self as usize + 1) % 4].0 }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Saida { pub sair: bool, pub salvar: bool, pub testar: bool }

#[derive(Default, Clone, Copy)]
pub struct Medida { pub fps: f32, pub pior_us: u32, pub media_us: u32, quadros: u32, desde: i64, pior: u32, soma: u32 }

pub struct Sessao {
    pub config: PadSettings,
    pub jogador: Jogador,
    pub pagina: Pagina,
    pub pads: [Option<PadState>; 4],
    pub dono: Option<usize>,
    pub pausado: bool,
    pub selecao: usize,
    pub hotbar: usize,
    pub aberturas: u32,
    pub ticks: u32,
    pub quadros: u32,
    pub ultima: Option<(Button, u32)>,
    pub medida: Medida,
    pub eventos: Vec<String>,
    pub motores: [Option<[u16; 2]>; 4],
    timer: Timer,
    edges: [Edges; 4],
    teclas: [bool; 4],
    pulso: Option<(Pulse, i64)>,
    repete: Option<(Button, i64)>,
    muda_em: Option<i64>,
    ms: i64,
}
pub const AJUSTES: [&str; 9] = ["Sensibilidade da câmera", "Inverter câmera na horizontal", "Inverter câmera na vertical", "Zona morta do analógico esquerdo", "Zona morta do analógico direito", "Vibração", "Força da vibração", "Agachar", "Restaurar padrões"];

impl Sessao {
    pub fn nova(ms: i64, salvo: Option<&str>) -> Self {
        let mut config = PadSettings::parse(salvo.unwrap_or(""));
        let mut jogador = Jogador { yaw: 180.0, ..Default::default() };
        let (mut aberturas, mut hotbar) = (0, 0);
        config.extra.retain(|(k, v)| {
            let Some(k) = k.strip_prefix("ultra.") else { return true };
            let n: Vec<f64> = v.split(' ').filter_map(|v| v.parse().ok()).filter(|v: &f64| v.is_finite()).collect();
            match (k, &n[..]) {
                ("aberturas", [a]) => aberturas = *a as u32,
                ("hotbar", [a]) => hotbar = (*a as usize).min(8),
                ("jogador", [x, z, yaw, pitch]) if x.abs() < 3e7 && z.abs() < 3e7 => { jogador.pos = [*x, *z]; jogador.antes = jogador.pos; jogador.olha(((*yaw - 180.0) as f32, *pitch as f32)); }
                _ => {}
            }
            false
        });
        Self {
            config, jogador, pagina: Pagina::Controle, pads: [None; 4], dono: None, pausado: true, selecao: 0, hotbar, aberturas: aberturas.saturating_add(1), ticks: 0, quadros: 0, ultima: None, medida: Medida { desde: ms, ..Default::default() },
            eventos: Vec::new(), motores: [None; 4], timer: Timer::new(20.0, ms), edges: Default::default(), teclas: [false; 4], pulso: None, repete: None, muda_em: None, ms,
        }
    }
    pub fn texto_salvo(&self) -> String {
        let j = &self.jogador;
        format!("{}ultra.aberturas:{}\nultra.hotbar:{}\nultra.jogador:{} {} {} {}\n", self.config.serialize(), self.aberturas, self.hotbar, j.pos[0], j.pos[1], j.yaw, j.pitch)
    }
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
        self.pausado = self.dono.is_none();
        self.timer.update_pause_state(self.pausado);
        let ticks = self.timer.advance_game_time(ms, |m| m).min(10);
        if let Some(p) = self.dono.and_then(|d| self.pads[d]) {
            if self.pagina == Pagina::Mover { let t = pad::look_delta(p.right, &self.config, segundos, false); self.jogador.olha(t); }
            for _ in 0..ticks { self.tick(&p); }
            self.menu(&p);
        }
        if self.muda_em.is_some_and(|t| ms >= t) { self.muda_em = None; s.salvar = true; }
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
    fn solta(&mut self) { self.repete = None; self.pulso = None; self.teclas = [false; 4]; self.jogador.correndo = false; }
    fn tick(&mut self, p: &PadState) {
        self.ticks += 1;
        let mover = if self.pagina == Pagina::Mover { pad::move_vector(p.left, self.config.move_deadzone) } else { None }.unwrap_or([0.0; 2]);
        self.teclas = pad::eight_direction_keys_held(mover, self.teclas);
        if !self.teclas[0] { self.jogador.correndo = false; }
        self.jogador.tick(mover);
    }
    fn botao(&mut self, b: Button, desce: bool, s: &mut Saida) {
        if desce { self.ultima = Some((b, self.quadros)); self.eventos.push(format!("botao {}", b.name())); }
        let ligado = |x: &Self, b| x.dono.is_some_and(|d| x.edges[d].is_held(b));
        if desce && matches!(b, Button::Start | Button::Select) && ligado(self, Button::Start) && ligado(self, Button::Select) { s.sair = true; return; }
        if desce && b == Button::Start {
            self.solta();
            self.pagina = self.pagina.seguinte();
            self.eventos.push(format!("tela {}", Pagina::TODAS[self.pagina as usize].1));
            s.salvar |= self.muda_em.take().is_some();
            return;
        }
        match self.pagina {
            Pagina::Controle => {}
            Pagina::Testes => s.testar |= desce && b == Button::South,
            Pagina::Ajustes => if desce && matches!(b, Button::South | Button::DPadUp | Button::DPadDown | Button::DPadLeft | Button::DPadRight) { self.ajusta(b); },
            Pagina::Mover => match acao(b) {
                "key.attack" if desce => self.vibra(Rumble::BlockBroken),
                "key.drop" if desce => self.vibra(Rumble::ItemStackSplit),
                "key.swapOffhand" if desce => self.vibra(Rumble::Totem),
                "key.sprint" if desce => self.jogador.correndo = !self.jogador.agachado,
                "key.sneak" => { if !self.config.toggle_sneak { self.jogador.agachado = desce; } else if desce { self.jogador.agachado ^= true; } self.jogador.correndo = false; }
                pad::HOTBAR_NEXT if desce => { self.hotbar = (self.hotbar + 1) % 9; self.muda_em = Some(self.ms + 1000); }
                pad::HOTBAR_PREVIOUS if desce => { self.hotbar = (self.hotbar + 8) % 9; self.muda_em = Some(self.ms + 1000); }
                _ => {}
            },
        }
    }
    /// Direcional ou analógico segurado nos ajustes: repete com a espera e o intervalo do Horizon.
    fn menu(&mut self, p: &PadState) {
        if self.pagina != Pagina::Ajustes { return; }
        let [x, y] = p.left;
        let seguro = if self.repete.is_some_and(|r| p.held(r.0)) { self.repete.map(|r| r.0) }
            else if let Some(b) = [Button::DPadUp, Button::DPadDown, Button::DPadLeft, Button::DPadRight].into_iter().find(|b| p.held(*b)) { Some(b) }
            else if x.abs().max(y.abs()) < 0.5 { None } else if x.abs() > y.abs() { Some(if x > 0.0 { Button::DPadRight } else { Button::DPadLeft }) } else { Some(if y > 0.0 { Button::DPadUp } else { Button::DPadDown }) };
        let Some(b) = seguro else { self.repete = None; return };
        let seg = |v: f32| (v * 1000.0) as i64;
        match self.repete {
            Some((a, t)) if a == b => if self.ms >= t { self.repete = Some((b, self.ms + seg(self.config.repeat_interval))); self.ajusta(b); },
            _ => { self.repete = Some((b, self.ms + seg(self.config.repeat_delay))); if !p.held(b) { self.ajusta(b); } } // o direcional já agiu ao descer
        }
    }
    fn ajusta(&mut self, b: Button) {
        let n = AJUSTES.len();
        match b { Button::DPadUp => { self.selecao = (self.selecao + n - 1) % n; return; } Button::DPadDown => { self.selecao = (self.selecao + 1) % n; return; } _ => {} }
        let antes = self.config.clone();
        let c = &mut self.config;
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
            _ => if b == Button::South { *c = PadSettings { extra: core::mem::take(&mut c.extra), ..Default::default() }; },
        }
        if *c != antes { self.muda_em = Some(self.ms + 1000); if self.selecao == 5 || self.selecao == 6 { self.vibra(Rumble::BlockBroken); } }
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
            while self.ms < fim { self.ms = (self.ms + 16).min(fim); let q = self.s.quadro(self.ms, &p, 0); s.salvar |= q.salvar; s.sair |= q.sair; s.testar |= q.testar; }
            self.so = s; s
        }
        fn um(&mut self, p: Option<Bruto>, ms: i64) -> Saida { self.passa([p, None, None, None], ms) }
        fn toca(&mut self, botoes: u16) -> Saida { let a = self.um(b(botoes), 48); let c = self.um(b(0), 48); Saida { sair: a.sair | c.sair, salvar: a.salvar | c.salvar, testar: a.testar | c.testar } }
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
        assert_eq!((t.s.dono, t.s.pagina), (Some(0), Pagina::Controle), "START em outro controle assume, sem trocar de tela");
    }
    #[test]
    fn telas_sair_e_testar() {
        let mut t = Sim::nova(None);
        t.um(b(0), 32);
        for p in [Pagina::Mover, Pagina::Ajustes, Pagina::Testes] { t.toca(0x10); assert_eq!(t.s.pagina, p); }
        assert!(t.toca(0x1000).testar);
        t.toca(0x10); assert_eq!(t.s.pagina, Pagina::Controle);
        assert!(!t.toca(0x1000).testar);
        t.um(b(0x20), 48);
        let s = t.um(b(0x30), 48);
        assert!(s.sair && s.salvar);
    }
    #[test]
    fn ajustes_repetem_e_salvam_uma_vez() {
        let mut t = Sim::nova(None);
        t.um(b(0), 32); t.toca(0x10); t.toca(0x10);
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
        t.toca(0); for _ in 0..7 { t.toca(2); } assert_eq!(t.s.selecao, 8);
        t.toca(0x1000); assert_eq!(t.s.config, PadSettings::default());
    }
    #[test]
    fn andar_olhar_e_guardar() {
        let mut t = Sim::nova(None);
        t.um(b(0), 32); t.toca(0x10);
        t.um(Some(Bruto { ly: 32767, ..Default::default() }), 3000);
        assert!((t.s.jogador.blocos_por_segundo() - 4.317).abs() < 0.01 && t.s.jogador.pos[1] < -10.0, "yaw 180 anda para o norte");
        t.um(Some(Bruto { rx: 32767, ..Default::default() }), 448);
        assert!((t.s.jogador.yaw - (180.0 + 200.0 * 0.448)).abs() < 0.5, "{}", t.s.jogador.yaw);
        t.toca(0x100); assert_eq!(t.s.hotbar, 8);
        let n = Sessao::nova(0, Some(&t.s.texto_salvo()));
        assert_eq!((n.jogador.pos, n.hotbar), (t.s.jogador.pos, 8));
        assert!((n.jogador.yaw - t.s.jogador.yaw).abs() < 1e-3);
        let r = Sessao::nova(0, Some("ultra.jogador:NaN 1 2 3\nultra.hotbar:99\nultra.aberturas:x\n"));
        assert_eq!((r.jogador.pos, r.hotbar, r.aberturas), ([0.0; 2], 8, 1));
    }
    #[test]
    fn vibracao_acaba_sozinha_e_respeita_o_ajuste() {
        let mut t = Sim::nova(None);
        let g = |rt| Some(Bruto { rt, ..Default::default() });
        t.um(g(255), 32); assert_eq!(t.s.motores[0], Some([0, 65535]), "tela do controle: o gatilho comanda");
        t.um(b(0), 32); assert_eq!(t.s.motores[0], Some([0, 0]));
        t.toca(0x10);
        t.um(g(255), 200); assert_eq!(t.s.motores[0], Some([(0.7f32 * 65535.0) as u16, (0.65f32 * 65535.0) as u16]));
        t.um(g(255), 200); assert_eq!(t.s.motores[0], Some([0, 0]));
        t.s.config.vibration = false; t.um(b(0), 32); t.um(g(255), 32); assert_eq!(t.s.motores[0], Some([0, 0]));
    }
}
