//! Desenho das quatro telas.
use crate::{horizon::pad::{self, Button, PadState}, gpu_medida::Medida, gui::{ALT, Gui, LARG}, sessao::{AJUSTES, Pagina, Sessao, acao}};
use alloc::{format, string::String};
const FUNDO: u32 = 0x101418;
const PAINEL: u32 = 0x1B2229;
const CAIXA: u32 = 0x2A333C;
const CLARO: u32 = 0xE8EDF2;
const FRACO: u32 = 0x93A1AE;
const VERDE: u32 = 0x5BD18B;
const VERMELHO: u32 = 0xFF6B6B;
const AMARELO: u32 = 0xE8C15A;
const AZUL: u32 = 0x4FA8FF;
const ESCURO: u32 = 0x08131F;

/// Um teste da inicialização: 0 falhou, 1 passou, 2 aviso.
pub struct Teste { pub estado: u32, pub nome: String, pub detalhe: String }
pub fn nome(b: Button) -> &'static str {
    match b {
        Button::South => "A", Button::East => "B", Button::West => "X", Button::North => "Y", Button::LeftBumper => "LB", Button::RightBumper => "RB", Button::LeftTrigger => "LT", Button::RightTrigger => "RT", Button::Select => "BACK", Button::Start => "START",
        Button::LeftStick => "LS", Button::RightStick => "RS", Button::DPadUp => "CIMA", Button::DPadDown => "BAIXO", Button::DPadLeft => "ESQUERDA", Button::DPadRight => "DIREITA", _ => "",
    }
}
fn nome_acao(a: &str) -> &'static str {
    match a {
        "key.jump" => "Pular", "key.drop" => "Soltar item", "key.swapOffhand" => "Trocar de mão", "key.inventory" => "Inventário", pad::HOTBAR_PREVIOUS => "Item anterior", pad::HOTBAR_NEXT => "Próximo item", "key.use" => "Usar ou colocar", "key.attack" => "Atacar ou quebrar",
        "key.sprint" => "Correr", "key.sneak" => "Agachar", "key.togglePerspective" => "Mudar a visão", "key.pickItem" => "Pegar bloco", "key.chat" => "Conversa", pad::RADIAL => "Menu rápido", _ => "",
    }
}
pub fn desenha(s: &Sessao, testes: &[Teste], salvo: &str, g: &Medida, q: &mut Gui) {
    if s.pagina == Pagina::Mover { return mover(s, g, q); }
    q.ret(0, 0, LARG, ALT, FUNDO);
    q.texto(32, 16, true, CLARO, "Minecraft Ultra 360");
    q.direita(LARG - 32, 28, false, FRACO, "V007 - mundo e blocos");
    let mut x = 32;
    for (p, n) in Pagina::TODAS {
        let (l, on) = (11 * n.chars().count() as i32 + 32, p == s.pagina);
        q.ret(x, 68, l, 34, if on { AZUL } else { PAINEL });
        q.texto(x + 16, 74, false, if on { ESCURO } else { FRACO }, n);
        x += l + 8;
    }
    q.texto(x + 16, 74, false, FRACO, "START troca de tela");
    match s.pagina { Pagina::Controle => controle(s, q), Pagina::Mover => {} Pagina::Ajustes => ajustes(s, q), Pagina::Testes => mostra_testes(testes, q) }
    let m = &s.medida;
    q.texto(32, 684, false, FRACO, &format!("{:.0} quadros/s   {:.1} ms por quadro   {} ticks   {salvo}", m.fps, m.media_us as f32 / 1000.0, s.ticks / 20 * 20));
    q.direita(LARG - 32, 684, false, FRACO, "BACK + START sai");
    if s.pausado {
        q.ret(290, 290, 700, 130, AMARELO); q.ret(293, 293, 694, 124, PAINEL);
        q.texto(330, 312, true, CLARO, "Nenhum controle em uso");
        q.texto(330, 368, false, FRACO, "Ligue um controle e aperte qualquer botão.");
    }
}
fn analogico(q: &mut Gui, x: i32, y: i32, v: [f32; 2], zona: f32, n: &str) {
    const R: i32 = 90;
    q.ret(x, y, 2 * R, 2 * R, CAIXA);
    let z = (zona * R as f32) as i32;
    q.ret(x + R - z, y + R - z, 2 * z, 2 * z, 0x3A2F2F);
    q.ret(x + R, y, 1, 2 * R, PAINEL); q.ret(x, y + R, 2 * R, 1, PAINEL);
    let t = pad::radial(v, zona);
    q.ret(x + R + (v[0] * 84.0) as i32 - 6, y + R - (v[1] * 84.0) as i32 - 6, 12, 12, if t == [0.0; 2] { FRACO } else { AZUL });
    q.texto(x, y + 2 * R + 6, false, FRACO, n);
    q.texto(x, y + 2 * R + 30, false, CLARO, &format!("{:+.2} {:+.2}", t[0], t[1]));
}
fn controle(s: &Sessao, q: &mut Gui) {
    for i in 0..4 {
        let (x, on, dono) = (32 + i as i32 * 308, s.pads[i].is_some(), s.dono == Some(i));
        q.ret(x, 116, 292, 40, if dono { VERDE } else { PAINEL });
        q.texto(x + 14, 125, false, if dono { ESCURO } else if on { CLARO } else { FRACO }, &format!("{}  {}", i + 1, if dono { "jogando" } else if on { "ligado" } else { "desligado" }));
    }
    q.ret(32, 170, LARG - 64, 500, PAINEL);
    let p = s.dono.and_then(|d| s.pads[d]).unwrap_or_default();
    analogico(q, 56, 194, p.left, s.config.move_deadzone, "Esquerdo");
    analogico(q, 276, 194, p.right, s.config.look_deadzone, "Direito");
    for (i, n) in ["LT  motor forte", "RT  motor leve"].into_iter().enumerate() {
        let y = 474 + i as i32 * 62;
        q.texto(56, y, false, FRACO, n);
        q.ret(56, y + 26, 400, 16, CAIXA);
        q.ret(56, y + 26, (p.triggers[i] * 400.0) as i32, 16, if p.triggers[i] >= s.config.trigger_threshold { AZUL } else { FRACO });
        q.ret(56 + (s.config.trigger_threshold * 400.0) as i32, y + 22, 2, 24, AMARELO);
    }
    q.texto(56, 616, false, FRACO, "Os gatilhos fazem o controle vibrar.");
    for (i, b) in Button::ALL.into_iter().take(16).enumerate() {
        let (x, y) = (520 + (i as i32 / 8) * 360, 194 + (i as i32 % 8) * 56);
        let on = segura(&p, b, s.config.trigger_threshold);
        q.ret(x, y, 112, 40, if on { AZUL } else { CAIXA });
        q.texto(x + 12, y + 9, false, if on { ESCURO } else { CLARO }, nome(b));
        q.texto(x + 126, y + 9, false, if on { CLARO } else { FRACO }, if b == Button::Start { "Pausar" } else { nome_acao(acao(b)) });
    }
}
fn segura(p: &PadState, b: Button, limite: f32) -> bool { match b { Button::LeftTrigger => p.triggers[0] >= limite, Button::RightTrigger => p.triggers[1] >= limite, b => p.held(b) } }
/// Por cima da cena 3D: só a mira, a barra e as medidas.
fn mover(s: &Sessao, g: &Medida, q: &mut Gui) {
    let (j, m) = (&s.jogo.jogador, &s.medida);
    q.vidro(0, 0, LARG, 84, 0x90000000);
    q.texto(16, 8, false, CLARO, &format!("{:.0} quadros/s   {:.1} ms de processador   {:.1} ms de espera", m.fps, m.media_us as f32 / 1000.0, g.espera_us as f32 / 1000.0));
    q.texto(16, 32, false, FRACO, &format!("{} desenhos   {} vértices   {} palavras de comando", g.desenhos, g.vertices, g.comandos));
    let p = j.no_quadro(s.parcial());
    q.texto(16, 56, false, FRACO, &format!("x {:.1}  y {:.1}  z {:.1}   {}", p[0], p[1], p[2], crate::gerador::bioma(s.jogo.aqui().bioma).0));
    q.direita(LARG - 16, 8, false, FRACO, "START troca de tela");
    q.vidro(LARG / 2 - 12, ALT / 2 - 1, 24, 2, 0xC0FFFFFF); q.vidro(LARG / 2 - 1, ALT / 2 - 12, 2, 24, 0xC0FFFFFF);
    for i in 0..9 {
        let x = LARG / 2 - 9 * 24 + i * 48;
        q.vidro(x, ALT - 60, 46, 46, if i as usize == s.hotbar { 0xF0FFFFFF } else { 0x80000000 }); q.vidro(x + 3, ALT - 57, 40, 40, 0x80202020);
    }
}
fn ajustes(s: &Sessao, q: &mut Gui) {
    let c = &s.config;
    q.ret(32, 116, LARG - 64, 544, PAINEL);
    let (pc, sn) = (|v: f32| format!("{:.0}%", v * 100.0), |v: bool| String::from(if v { "Sim" } else { "Não" }));
    let v = [(pc(c.look_sensitivity * 2.0), Some(c.look_sensitivity)), (sn(c.invert_x), None), (sn(c.invert_y), None), (pc(c.move_deadzone), Some(c.move_deadzone)), (pc(c.look_deadzone), Some(c.look_deadzone)), (sn(c.vibration), None),
        (pc(c.vibration_strength), Some(c.vibration_strength)), (String::from(if c.toggle_sneak { "Apertar uma vez" } else { "Segurar" }), None), (String::from("Aperte A"), None)];
    for (i, (n, (v, barra))) in AJUSTES.into_iter().zip(v).enumerate() {
        let (y, on) = (132 + i as i32 * 50, i == s.selecao);
        if on { q.ret(44, y - 6, LARG - 88, 42, CAIXA); q.ret(44, y - 6, 4, 42, AZUL); }
        q.texto(64, y + 4, false, if on { CLARO } else { FRACO }, n);
        q.texto(560, y + 4, false, CLARO, &v);
        if let Some(b) = barra { q.ret(760, y + 10, 440, 8, FUNDO); q.ret(760, y + 10, (b * 440.0) as i32, 8, if on { AZUL } else { FRACO }); }
    }
    q.texto(64, 604, false, FRACO, "Direcional ou analógico esquerdo escolhe e muda. Tudo é salvo sozinho.");
}
fn mostra_testes(t: &[Teste], q: &mut Gui) {
    q.ret(32, 116, LARG - 64, 544, PAINEL);
    let falhas = t.iter().filter(|t| t.estado == 0).count();
    q.texto(48, 128, false, if falhas == 0 { VERDE } else { VERMELHO }, &if falhas == 0 { String::from("TUDO CERTO") } else { format!("{falhas} FALHARAM") });
    q.direita(LARG - 48, 128, false, FRACO, "A repete os testes");
    for (i, t) in t.iter().enumerate() {
        let y = 166 + i as i32 * 36;
        let (cor, n) = [(VERMELHO, "FALHOU"), (VERDE, "PASSOU"), (AMARELO, "AVISO")][t.estado.min(2) as usize];
        q.texto(48, y, false, cor, n); q.texto(140, y, false, CLARO, &t.nome); q.texto(400, y, false, FRACO, &t.detalhe);
    }
}
