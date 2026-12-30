//! Configurações de vídeo com a cara do menu do Sodium: páginas em cima, lista à esquerda, explicação à direita. Nada muda até Aplicar.
//! O desenho e os textos foram refeitos; do mod vem só a ideia da tela.
use crate::{horizon::pad::Button, hud::{K, Tela}, menu, sessao::{Pagina, Sessao}, video::Video};
use alloc::{format, string::String, vec, vec::Vec};
/// O que está sendo mexido e ainda não vale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rascunho { pub v: Video, pub medidas: bool, pub aba: usize, /// Da lista; depois dela vêm os três botões
    pub foco: usize, /// Página para onde B volta
    pub de: Pagina }
impl Default for Rascunho { fn default() -> Self { Self { v: Video::default(), medidas: false, aba: 0, foco: 0, de: Pagina::Opcoes } } }
pub const ABA_LONGE: usize = 4;
const ABAS: [&str; 5] = ["Geral", "Qualidade", "Desempenho", "Avançado", "Distant Horizons"];
/// Opções de cada página, em grupos, pelo número de `Video::linha`.
const GRUPOS: [&[&[usize]]; 5] = [&[&[18], &[0], &[2, 3], &[7]], &[&[1, 8, 4], &[6, 5], &[12]], &[&[9, 14], &[13]], &[&[10, 19], &[11]], &[&[16, 17]]];
fn abas(s: &Sessao) -> usize { if s.mods & menu::MOD_LONGE != 0 { 5 } else { 4 } }
fn opcoes(aba: usize) -> Vec<usize> { GRUPOS[aba].iter().flat_map(|g| g.iter().copied()).collect() }
/// Explicação e impacto: 0 nenhum, 1 baixo, 2 médio, 3 alto, 4 varia.
fn dica(i: usize) -> (&'static str, u8) {
    match i {
        18 => ("Ajusta tudo de uma vez. Desempenho deixa o jogo mais leve, Equilibrado é o de fábrica, Qualidade e Máximo desenham mais longe e com mais detalhe. Brilho, campo de visão e balanço não mudam.", 4),
        19 => ("Como as imagens são mandadas para a placa de vídeo. No console, deixe em Xbox 360. Os outros só servem se um emulador mostrar a tela preta. Vale na próxima vez que o jogo abrir.", 0),
        0 => ("Até que distância o mundo é desenhado bloco por bloco. Cada chunk a mais custa memória e tempo; para ver longe gastando pouco, ligue o Distant Horizons na aba Mods.", 3),
        1 => ("Onde a neblina começa. Padrão é a do Java: só o fim da distância. Densa esconde mais; desligada mostra a borda do mundo carregado.", 1),
        2 => ("Clareia os lugares escuros, como cavernas e a noite. Não muda a luz de verdade: os monstros nascem do mesmo jeito.", 0),
        3 => ("Abertura da câmera. Valores maiores mostram mais dos lados e fazem desenhar mais chunks de uma vez.", 1),
        4 => ("Mostra as nuvens no céu.", 1), 5 => ("Quantas partículas aparecem ao quebrar blocos, no fogo, na água e nas árvores.", 1),
        6 => ("Ligada, desenha também as folhas de dentro das copas que estão perto. Desligada, só as de fora.", 2),
        7 => ("A câmera balança com os passos e a mão acompanha.", 0), 8 => ("O céu passa do azul de cima para a cor da neblina no horizonte. Desligado, fica de uma cor só.", 0),
        9 => ("Os chunks novos aparecem aos poucos, saindo da neblina, em vez de surgir de repente.", 0), 10 => ("Mostra quadros por segundo, tempo de cada quadro, desenhos e vértices no canto da tela.", 0),
        11 => ("Volta todas as opções de vídeo ao que vêm de fábrica. Só vale depois de Aplicar.", 4), 12 => ("Até que distância criaturas, itens e móveis de mods são desenhados, em relação ao normal.", 2),
        13 => ("Água, lava, fogo e outras texturas se mexem. Desligado, ficam paradas e nada é reenviado para a placa de vídeo.", 1),
        14 => ("Quanto do tempo de cada quadro vai para gerar e montar chunks. Muito carrega o mundo mais depressa e pode baixar os quadros por segundo ao andar.", 2),
        16 => ("Até onde o terreno simplificado aparece, depois dos chunks de verdade. Ele é montado aos poucos, do mais perto para o mais longe.", 2),
        17 => ("Tamanho das peças do terreno distante. Alta mantém as peças de 2 blocos até mais longe; baixa passa logo para as de 4 e 8.", 2), _ => ("", 0),
    }
}
fn largura(t: &Tela, s: &str) -> f32 { t.l.largura(s) * 2.0 }
fn diz(t: &mut Tela, x: f32, y: f32, c: u32, s: &str) { t.texto_de(x / K, y / K, c, s, 2.0 / 3.0); }
fn caixa(t: &mut Tela, [x, y, l, a]: [f32; 4], c: u32) { t.g.vidro(x as i32, y as i32, l as i32, a as i32, c); }
fn borda(t: &mut Tela, [x, y, l, a]: [f32; 4], c: u32) { caixa(t, [x, y, l, 2.0], c); caixa(t, [x, y + a - 2.0, l, 2.0], c); caixa(t, [x, y, 2.0, a], c); caixa(t, [x + l - 2.0, y, 2.0, a], c); }
/// Quebra em linhas que cabem em `l` pontos.
fn quebra(t: &Tela, s: &str, l: f32) -> Vec<String> { let mut v = vec![String::new()]; for p in s.split(' ') { let u = v.last_mut().unwrap(); let n = if u.is_empty() { p.into() } else { format!("{u} {p}") }; if largura(t, &n) > l && !u.is_empty() { v.push(p.into()); } else { *u = n; } } v }
const VERDE: u32 = 0xFF94_E4D3; const FUNDO: u32 = 0x9000_0000; const FOCO: u32 = 0xE000_0000; const BOTOES: [&str; 3] = ["Desfazer", "Aplicar", "Concluir"];
impl Sessao {
    pub fn abre_sodio(&mut self, de: Pagina, aba: usize) { self.vai(Pagina::Sodio); self.sodio = Rascunho { v: self.video, medidas: self.medidas, aba, foco: 0, de }; }
    pub fn mudou_sodio(&self) -> bool { self.sodio.v != self.video || self.sodio.medidas != self.medidas }
    fn aplica_sodio(&mut self) { self.video = self.sodio.v; self.medidas = self.sodio.medidas; self.muda_depois(); }
    pub fn escolha_sodio(&mut self, b: Button) {
        let n = abas(self); let ops = opcoes(self.sodio.aba); let mudou = self.mudou_sodio(); let r = &mut self.sodio; let f = r.foco; let q = ops.len();
        match b {
            Button::LeftBumper | Button::RightBumper => { r.aba = (r.aba + if b == Button::RightBumper { 1 } else { n - 1 }) % n; r.foco = 0; self.clique(); }
            Button::DPadUp => r.foco = if f >= q { q - 1 } else if f == 0 { q + 2 } else { f - 1 }, Button::DPadDown => r.foco = if f >= q { 0 } else if f + 1 == q { q + 2 } else { f + 1 },
            Button::DPadLeft | Button::DPadRight if f >= q => r.foco = q + (f - q + if b == Button::DPadRight { 1 } else { 2 }) % 3,
            Button::DPadLeft | Button::DPadRight | Button::South if f < q => { let mais = b != Button::DPadLeft; if ops[f] == 10 { r.medidas ^= true; } else if ops[f] != 11 || b == Button::South { r.v.muda(ops[f], mais); } if b == Button::South { self.clique(); } }
            Button::South => match f - q { 0 if mudou => { r.v = self.video; r.medidas = self.medidas; self.clique(); } 1 if mudou => { self.aplica_sodio(); self.clique(); } 2 => { if mudou { self.aplica_sodio(); } self.volta(); } _ => {} },
            Button::West if mudou => { self.aplica_sodio(); self.clique(); } Button::North if mudou => { r.v = self.video; r.medidas = self.medidas; self.clique(); } Button::East => self.volta(), _ => {}
        }
    }
}
pub fn desenha(t: &mut Tela, s: &Sessao) {
    let r = &s.sodio; caixa(t, [0.0, 0.0, 1280.0, 720.0], 0x7008_0808); let mut x = 80.0;
    for (i, n) in ABAS.iter().enumerate().take(abas(s)) { let l = largura(t, n) + 32.0; let e = [x, 36.0, l, 36.0]; caixa(t, e, if i == r.aba { FOCO } else { FUNDO }); diz(t, x + 16.0, 47.0, 0xFFFFFF, n); if i == r.aba { caixa(t, [x, 70.0, l, 2.0], VERDE); } x += l + 12.0; }
    let ops = opcoes(r.aba); let (mut y, mut n) = (92.0, 0);
    for g in GRUPOS[r.aba] {
        for &i in *g {
            let foco = r.foco == n; let e = [80.0, y, 560.0, 36.0]; caixa(t, e, if foco { FOCO } else { FUNDO }); let (texto, barra) = r.v.linha(i, r.medidas); let (nome, valor) = texto.split_once(": ").unwrap_or((&texto, ""));
            // o que ainda não foi aplicado fica em itálico no Sodium; aqui, com um asterisco e em amarelo
            let antes = s.video.linha(i, s.medidas).0; let novo = antes != texto && i != 11; diz(t, 92.0, y + 11.0, if novo { 0xFFE080 } else { 0xFFFFFF }, &if novo { format!("{nome} *") } else { nome.into() });
            match (valor, barra) {
                ("sim" | "não", _) => { let c = [606.0, y + 8.0, 20.0, 20.0]; borda(t, c, if valor == "sim" { VERDE } else { 0xFFFF_FFFF }); if valor == "sim" { caixa(t, [610.0, y + 12.0, 12.0, 12.0], VERDE); } }
                (_, Some(b)) => { let b = b.clamp(0.0, 1.0); let (x, l) = (446.0, 180.0); let lv = largura(t, valor); if foco { caixa(t, [x, y + 17.0, l, 2.0], 0xFFFF_FFFF); caixa(t, [x + b * (l - 8.0), y + 8.0, 8.0, 20.0], 0xFFFF_FFFF); diz(t, x - 12.0 - lv, y + 11.0, 0xFFFFFF, valor); } else { diz(t, 626.0 - lv, y + 11.0, 0xFFFFFF, valor); } }
                _ => { let v = if i == 11 { "A" } else { valor }; let l = largura(t, v); diz(t, 626.0 - l, y + 11.0, 0xFFFFFF, v); }
            }
            if foco { borda(t, e, 0xFFFF_FFFF); } y += 36.0; n += 1;
        }
        y += 8.0;
    }
    if r.aba == 3 { let m = &s.memoria; for (i, l) in [format!("Memória das malhas: {} de {} MB", m[0] >> 20, m[1] >> 20), format!("Terreno distante: {} de {} MB", m[2] >> 20, m[3] >> 20), format!("Memória do jogo: {} MB", m[4] >> 20)].iter().enumerate() { diz(t, 92.0, y + 12.0 + 24.0 * i as f32, 0xA0A0A0, l); } }
    if let Some(&i) = ops.get(r.foco) {
        let (d, imp) = dica(i); let nome = r.v.linha(i, r.medidas).0; let nome = nome.split(": ").next().unwrap_or(""); let ls = quebra(t, d, 516.0); let alto = 24.0 * ls.len() as f32 + 76.0; let e = [664.0, 92.0, 536.0, alto]; caixa(t, e, FOCO); caixa(t, [664.0, 92.0, 2.0, alto], VERDE);
        diz(t, 680.0, 104.0, 0xFFFFFF, nome); for (k, l) in ls.iter().enumerate() { diz(t, 680.0, 134.0 + 24.0 * k as f32, 0xC8C8C8, l); }
        let (p, c) = [("nenhum", 0x80FF80), ("baixo", 0x55FF55), ("médio", 0xFFFF55), ("alto", 0xFFAA00), ("varia", 0xFFFFFF)][usize::from(imp)]; let a = "Impacto no desempenho: "; let y = 92.0 + alto - 28.0; diz(t, 680.0, y, 0x909090, a); let l = t.l.largura(a) * 2.0 + 2.0; diz(t, 680.0 + l, y, c, p);
    }
    let mudou = s.mudou_sodio(); for (i, b) in BOTOES.iter().enumerate() { let pode = mudou || i == 2; let e = [780.0 + 144.0 * i as f32, 590.0, 132.0, 40.0]; let foco = r.foco == ops.len() + i; caixa(t, e, if foco { FOCO } else { FUNDO }); let l = largura(t, b); diz(t, e[0] + (132.0 - l) / 2.0, 603.0, if pode { 0xFFFFFF } else { 0x707070 }, b); if foco { borda(t, e, 0xFFFF_FFFF); } else if pode && i == 1 { caixa(t, [e[0], 628.0, 132.0, 2.0], VERDE); } }
    menu::ajuda(t, &[("A", 0xFF3A_8E22, "Mudar"), ("X", 0xFF2A_5AB0, "Aplicar"), ("Y", 0xFFC0_9A10, "Desfazer"), ("B", 0xFFB0_2A20, "Voltar"), ("<", 0xFF50_5050, "LB e RB: página")]);
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn so_vale_ao_aplicar() {
        let mut s = Sessao::nova(0, None); s.mods = menu::MOD_SODIO; s.vai(Pagina::Opcoes); s.selecao = 3; s.escolha(Button::South); assert_eq!(s.pagina, Pagina::Sodio); let d = s.video.distancia;
        s.escolha(Button::DPadDown); s.escolha(Button::DPadRight); assert_eq!((s.video.distancia, s.sodio.v.distancia), (d, d + 1)); s.escolha(Button::North); assert!(!s.mudou_sodio()); s.escolha(Button::DPadRight); s.escolha(Button::West); assert_eq!(s.video.distancia, d + 1);
        // sair com B joga fora o que não foi aplicado
        s.escolha(Button::DPadRight); s.escolha(Button::East); assert_eq!((s.pagina, s.selecao, s.video.distancia), (Pagina::Opcoes, 3, d + 1));
        // três voltas para a direita param nas páginas que existem, e a do terreno distante só com o mod
        s.escolha(Button::South); for _ in 0..4 { s.escolha(Button::RightBumper); } assert_eq!(s.sodio.aba, 0); s.mods |= menu::MOD_LONGE; for _ in 0..4 { s.escolha(Button::RightBumper); } assert_eq!(s.sodio.aba, ABA_LONGE); s.escolha(Button::DPadLeft); s.escolha(Button::DPadUp); assert_eq!(s.sodio.foco, 4); s.escolha(Button::South); assert_eq!((s.pagina, s.video.longe), (Pagina::Opcoes, 24));
    }
    #[test]
    fn semente_digitada_como_no_java() { let f = |s: &str| menu::semente(&s.encode_utf16().collect::<Vec<_>>()); assert_eq!((f(" -42 "), f("Glacier"), f("Olá"), f("  ")), (Some(-42), Some(1_772_835_215), Some(79492), None)); }
    #[test]
    fn toda_opcao_tem_nome_e_explicacao() { let v = Video::default(); for i in GRUPOS.iter().flat_map(|g| g.iter()).flat_map(|g| g.iter()) { assert!(!v.linha(*i, false).0.is_empty() && dica(*i).0.len() > 20, "{i}"); } }
}
