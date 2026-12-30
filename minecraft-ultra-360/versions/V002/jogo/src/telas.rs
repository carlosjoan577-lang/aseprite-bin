//! Desenho das quatro telas da V002.
use crate::{horizon::pad::{self, Button, PadState}, quadro::{ALT, LARG, Quadro}, sessao::{AJUSTES, Pagina, Sessao, acao}};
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
pub fn desenha(s: &Sessao, testes: &[Teste], salvo: &str, q: &mut Quadro) {
    q.ret(0, 0, LARG, ALT, FUNDO);
    q.texto(32, 16, true, CLARO, "Minecraft Ultra 360");
    q.direita(LARG - 32, 28, false, FRACO, "V002 - plataforma e controle");
    let mut x = 32;
    for (p, n) in Pagina::TODAS {
        let (l, on) = (11 * n.chars().count() as i32 + 32, p == s.pagina);
        q.ret(x, 68, l, 34, if on { AZUL } else { PAINEL });
        q.texto(x + 16, 74, false, if on { ESCURO } else { FRACO }, n);
        x += l + 8;
    }
    q.texto(x + 16, 74, false, FRACO, "START troca de tela");
    match s.pagina { Pagina::Controle => controle(s, q), Pagina::Mover => mover(s, q), Pagina::Ajustes => ajustes(s, q), Pagina::Testes => mostra_testes(testes, q) }
    let m = &s.medida;
    q.texto(32, 684, false, FRACO, &format!("{:.0} quadros/s   {:.1} ms por quadro   {} ticks   {salvo}", m.fps, m.media_us as f32 / 1000.0, s.ticks / 20 * 20));
    q.direita(LARG - 32, 684, false, FRACO, "BACK + START sai");
    if s.pausado {
        q.ret(290, 290, 700, 130, AMARELO); q.ret(293, 293, 694, 124, PAINEL);
        q.texto(330, 312, true, CLARO, "Nenhum controle em uso");
        q.texto(330, 368, false, FRACO, "Ligue um controle e aperte qualquer botão.");
    }
}
fn analogico(q: &mut Quadro, x: i32, y: i32, v: [f32; 2], zona: f32, n: &str) {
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
fn controle(s: &Sessao, q: &mut Quadro) {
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
#[allow(non_snake_case)]
fn mover(s: &Sessao, q: &mut Quadro) {
    let (X, Y, L, A, B) = (32, 116, 736, 544, 32i32);
    let (j, pos) = (&s.jogador, s.jogador.no_quadro(s.parcial()));
    // chão visto de cima, norte para cima; cada quadrado é um bloco
    let canto = [pos[0] * f64::from(B) - f64::from(L / 2), pos[1] * f64::from(B) - f64::from(A / 2)].map(|v| libm::floor(v) as i64);
    let (bx, bz) = (canto[0].div_euclid(B.into()), canto[1].div_euclid(B.into()));
    for i in 0..=(L / B) as i64 { for k in 0..=(A / B) as i64 {
        let (cx, cz) = (bx + i, bz + k);
        let h = (cx.wrapping_mul(374_761_393) ^ cz.wrapping_mul(668_265_263)).wrapping_mul(1_274_126_177) >> 16 & 3;
        let cor = if cx.rem_euclid(16) == 0 || cz.rem_euclid(16) == 0 { 0x3C6E34 } else { [0x4C8A3F, 0x508F43, 0x488439, 0x4A8740][h as usize] };
        let (x, y) = ((cx * i64::from(B) - canto[0]) as i32, (cz * i64::from(B) - canto[1]) as i32);
        let (x0, y0, x1, y1) = (x.max(0), y.max(0), (x + B - 1).min(L), (y + B - 1).min(A));
        if x1 > x0 && y1 > y0 { q.ret(X + x0, Y + y0, x1 - x0, y1 - y0, cor); }
    } }
    let r = j.yaw.to_radians();
    let (dx, dz) = (-libm::sinf(r), libm::cosf(r));
    let (cx, cy) = (X + L / 2, Y + A / 2);
    for i in 2..7 { let (d, t) = (i as f32 * 8.0, 8 - i); q.ret(cx + (dx * d) as i32 - t / 2, cy + (dz * d) as i32 - t / 2, t, t, CLARO); }
    let t = if j.agachado { 12 } else { 18 };
    q.ret(cx - t / 2, cy - t / 2, t, t, if j.correndo { AMARELO } else { AZUL });
    q.ret(784, 116, 464, 544, PAINEL);
    let direcao = ["sul", "oeste", "norte", "leste"][(libm::floorf(j.yaw / 90.0 + 0.5) as i32).rem_euclid(4) as usize];
    let estado = if j.agachado { "agachado" } else if j.correndo { "correndo" } else { "normal" };
    let ultima = s.ultima.filter(|u| s.quadros - u.1 < 90).map_or(String::new(), |u| format!("{}: {}", nome(u.0), nome_acao(acao(u.0))));
    for (i, (n, v)) in [("Posição", format!("{:.2}  {:.2}", pos[0], pos[1])), ("Olhando para", format!("{direcao}  {:.0} graus", (j.yaw + 540.0) % 360.0)), ("Altura do olhar", format!("{:.0} graus", 0.0 - j.pitch)),
        ("Velocidade", format!("{:.2} blocos/s", j.blocos_por_segundo())), ("Estado", estado.into()), ("Botão", ultima)].into_iter().enumerate() {
        q.texto(804, 134 + i as i32 * 34, false, FRACO, n);
        q.texto(990, 134 + i as i32 * 34, false, CLARO, &v);
    }
    for i in 0..9 {
        let x = 804 + i * 47;
        q.ret(x, 356, 43, 43, if i as usize == s.hotbar { CLARO } else { CAIXA }); q.ret(x + 3, 359, 37, 37, PAINEL);
        q.texto(x + 16, 367, false, if i as usize == s.hotbar { CLARO } else { FRACO }, &format!("{}", i + 1));
    }
    for (i, l) in ["Analógico esquerdo anda", "Analógico direito olha", "LS corre     RS agacha", "LB e RB trocam o item", "RT vibra como quebrar bloco", "BAIXO vibra fraco, X vibra longo"].into_iter().enumerate() { q.texto(804, 430 + i as i32 * 34, false, FRACO, l); }
}
fn ajustes(s: &Sessao, q: &mut Quadro) {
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
fn mostra_testes(t: &[Teste], q: &mut Quadro) {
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
