//! A tela do jogo como no Java: barra, corações, fome, experiência, janelas e itens. Medidas em pontos do Java, ampliadas 3 vezes.
use crate::{vida::ef, brilho, corpo, criativo, gui::{ALT, Gui, LARG, SOMADA, T_BLOCOS, T_GUI, Vert}, inventario::{Janela, Posse, Vaga}, itens::Pilha, jogo::Jogo, mat4::{aplica, gira, vezes}, menu, modelo};
use alloc::{format, string::{String, ToString}, vec::Vec};
pub const K: f32 = 3.0;
/// Largura e altura da tela em pontos do Java.
pub const L: f32 = LARG as f32 / K; pub const A: f32 = ALT as f32 / K;
/// Largura de cada letra, medida na folha.
pub struct Letras([u8; 191]);
fn indice(c: char) -> usize { match c as usize { v @ 32..=126 => v - 32, v @ 160..=255 => v - 65, _ => 31 } }
impl Letras {
    pub fn de(v: [u8; 191]) -> Self { Self(v) }
    pub fn nova(folha: &[u32]) -> Self { Self(core::array::from_fn(|i| { if i == 0 || i == 95 { return 4; } let (x, y) = (i % 16 * 8, 112 + i / 16 * 12); (0..8).rfind(|k| (0..12).any(|j| folha[(y + j) * 512 + x + k] >> 24 > 127)).map_or(4, |k| k as u8 + 2) })) }
    pub fn largura(&self, s: &str) -> f32 { s.chars().map(|c| f32::from(self.0[indice(c)])).sum::<f32>() - 1.0 }
}
pub struct Tela<'a> { pub g: &'a mut Gui, pub l: &'a Letras }
impl Tela<'_> {
    /// Pedaço da folha da interface.
    pub fn peca(&mut self, x: f32, y: f32, [u, v, l, a]: [f32; 4], c: u32) { self.g.imagem(T_GUI, [x * K, y * K, l * K, a * K], [u / 512.0, v / 256.0, (u + l) / 512.0, (v + a) / 256.0], c); }
    pub fn cheio(&mut self, x: f32, y: f32, l: f32, a: f32, c: u32) { self.g.vidro((x * K) as i32, (y * K) as i32, (l * K) as i32, (a * K) as i32, c); }
    fn letras(&mut self, x: f32, y: f32, c: u32, s: &str, k: f32) { let mut x = x; for ch in s.chars() { let i = indice(ch); if ch != ' ' { let (u, v) = ((i % 16 * 8) as f32, (112 + i / 16 * 12) as f32); self.g.imagem(T_GUI, [x * K, (y - 3.0 * k) * K, 8.0 * k * K, 12.0 * k * K], [u / 512.0, v / 256.0, (u + 8.0) / 512.0, (v + 12.0) / 256.0], c); } x += f32::from(self.l.0[i]) * k; } }
    pub fn texto(&mut self, x: f32, y: f32, c: u32, s: &str) { self.letras(x, y, c | 0xFF00_0000, s, 1.0); }
    pub fn texto_de(&mut self, x: f32, y: f32, c: u32, s: &str, k: f32) { self.letras(x, y, c | 0xFF00_0000, s, k); }
    pub fn sombra(&mut self, x: f32, y: f32, c: u32, s: &str) { self.maior(x, y, c, s, 1.0); }
    pub fn maior(&mut self, x: f32, y: f32, c: u32, s: &str, k: f32) { self.letras(x + k, y + k, 0xFF00_0000 | (c & 0x00FC_FCFC) >> 2, s, k); self.letras(x, y, c | 0xFF00_0000, s, k); }
    /// Com sombra e transparência: `a` já vem nos oito bits de cima.
    pub fn grande(&mut self, x: f32, y: f32, a: u32, c: u32, s: &str, k: f32) { self.letras(x + k, y + k, a | (c & 0x00FC_FCFC) >> 2, s, k); self.letras(x, y, a | c, s, k); }
    pub fn apagado(&mut self, x: f32, y: f32, a: u32, c: u32, s: &str) { self.grande(x, y, a, c, s, 1.0); }
    pub fn meio(&mut self, x: f32, y: f32, c: u32, s: &str) { let l = self.l.largura(s); self.sombra(libm::floorf(x - l / 2.0), y, c, s); }
    /// Botão do Java: 0 desligado, 1 normal, 2 escolhido.
    pub fn botao(&mut self, x: f32, y: f32, l: f32, tipo: usize, s: &str) { let v = 46.0 + 20.0 * tipo as f32; let m = l / 2.0; self.peca(x, y, [0.0, v, m, 20.0], !0); self.peca(x + m, y, [200.0 - m, v, m, 20.0], !0); self.meio(x + m, y + 6.0, [0xA0A0A0, 0xE0E0E0, 0xFFFFA0][tipo], s); }
    /// Desenho do item numa vaga de 16x16.
    pub fn item(&mut self, j: &Jogo, x: f32, y: f32, i: Pilha) {
        if i.vazia() { return; } let r = &j.mundo.reg;
        if i.id == crate::extras::ESCUDO { let mut v = Vec::new(); crate::coisas::escudo_na_vaga(x * K, y * K, K, &mut v); self.g.quads(crate::coisas::T_COISAS, v.into_iter()); return; }
        if modelo::plano(r, i) { let (t, c) = modelo::figura(r, &j.posse.itens, i); let (a, b) = (modelo::canto(t, [0.0, 0.0]), modelo::canto(t, [16.0, 16.0])); self.g.imagem(T_BLOCOS, [x * K, y * K, 16.0 * K, 16.0 * K], [a[0], a[1], b[0], b[1]], c); if brilho::tem(i) { let mut v = Vec::new(); brilho::na_tela(i, t, x * K, y * K, K, &mut v); self.g.quads(T_BLOCOS | SOMADA, v.into_iter()); } return; }
        cubo(self.g, r, modelo::estado(i), modelo::giro_vaga(r, i), x, y);
    }
    /// Quantidade e gasto por cima do item.
    pub fn conta(&mut self, p: &Posse, x: f32, y: f32, i: Pilha) {
        if i.vazia() { return; }
        if i.n > 1 { let s = i.n.to_string(); let l = self.l.largura(&s); self.sombra(x + 17.0 - l - 1.0, y + 9.0, 0xFFFFFF, &s); }
        let d = p.itens.dura(i); if d > 0 && i.dano > 0 { let k = 1.0 - f32::from(i.dano) / f32::from(d); self.cheio(x + 2.0, y + 13.0, 13.0, 2.0, 0xFF00_0000); let (r, g) = (((1.0 - k) * 2.0).min(1.0), (k * 2.0).min(1.0)); self.cheio(x + 2.0, y + 13.0, libm::roundf(13.0 * k), 1.0, 0xFF00_0000 | ((r * 255.0) as u32) << 16 | ((g * 255.0) as u32) << 8); }
    }
    fn vaga(&mut self, x: f32, y: f32, t: f32) { self.cheio(x, y, t, t, 0xFF8B_8B8B); self.cheio(x, y, t - 1.0, 1.0, 0xFF37_3737); self.cheio(x, y, 1.0, t - 1.0, 0xFF37_3737); self.cheio(x + 1.0, y + t - 1.0, t - 1.0, 1.0, !0); self.cheio(x + t - 1.0, y + 1.0, 1.0, t - 1.0, !0); }
    /// Aba do criativo: a escolhida se junta ao painel.
    fn aba(&mut self, x: f32, y: f32, cima: bool, escolhida: bool) {
        let (l, k) = (26.0, if escolhida { 0xFFC6_C6C6 } else { 0xFF8B_8B8B }); let (y, a) = if cima { (if escolhida { y } else { y + 2.0 }, if escolhida { 32.0 } else { 26.0 }) } else { (if escolhida { y } else { y + 4.0 }, if escolhida { 32.0 } else { 26.0 }) };
        let (b, f) = if cima { (y + 2.0, y + a) } else { (y, y + a - 2.0) }; let preto = 0xFF00_0000; self.cheio(x, b, l, f - b, preto); self.cheio(x + 2.0, y, l - 4.0, a, preto); self.cheio(x + 1.0, y + 1.0, l - 2.0, a - 2.0, preto);
        let (i, g) = if cima { (y + 1.0, a - 1.0) } else { (y, a - 1.0) }; self.cheio(x + 1.0, i + if cima { 1.0 } else { 0.0 }, l - 2.0, g - 1.0, k); if cima { self.cheio(x + 2.0, y + 1.0, l - 4.0, 2.0, !0); } else { self.cheio(x + 2.0, y + a - 3.0, l - 4.0, 2.0, 0xFF55_5555); }
        self.cheio(x + 1.0, i + 1.0, 2.0, g - 2.0, !0); self.cheio(x + l - 3.0, i + 1.0, 2.0, g - 2.0, 0xFF55_5555);
    }
    /// Fundo cinza das janelas, com a borda do Java.
    pub fn painel(&mut self, x: f32, y: f32, l: f32, a: f32) {
        self.cheio(x + 2.0, y, l - 5.0, a, 0xFF00_0000); self.cheio(x, y + 2.0, l, a - 5.0, 0xFF00_0000); self.cheio(x + 1.0, y + 1.0, l - 3.0, a - 3.0, 0xFF00_0000); self.cheio(x + 3.0, y + 3.0, l - 4.0, a - 4.0, 0xFF00_0000);
        self.cheio(x + 1.0, y + 2.0, l - 5.0, a - 6.0, !0); self.cheio(x + 2.0, y + 1.0, l - 6.0, 3.0, !0); self.cheio(x + 4.0, y + 3.0, l - 5.0, a - 5.0, 0xFF55_5555); self.cheio(x + 3.0, y + a - 4.0, l - 6.0, 3.0, 0xFF55_5555); self.cheio(x + 3.0, y + 3.0, l - 6.0, a - 6.0, 0xFFC6_C6C6); self.cheio(x + 3.0, y + 3.0, 1.0, 1.0, !0);
    }
}
/// Cubo visto como na mochila do Java: inclinado 30 graus e virado 225.
fn cubo(g: &mut Gui, r: &crate::blocos::Registro, s: crate::blocos::Estado, giro: f32, x: f32, y: f32) {
    let m = vezes(&gira(0, 30f32.to_radians()), &gira(1, giro.to_radians())); let mut v: Vec<Vert> = Vec::new(); modelo::bloco(r, s, &crate::mat4::move_por([-0.5; 3]), 1.0, &mut v);
    let mut faces: Vec<(f32, [Vert; 4])> = v.chunks_exact(4).filter_map(|q| { let p: [Vert; 4] = core::array::from_fn(|n| { let t = aplica(&m, q[n].p); Vert { p: [t[0], t[1], t[2]], ..q[n] } }); modelo::frente(&p).then(|| (p.iter().map(|p| p.p[2]).sum::<f32>(), p)) }).collect();
    faces.sort_by(|a, b| a.0.total_cmp(&b.0));
    g.quads(T_BLOCOS, faces.iter().flat_map(|f| f.1).map(|v| Vert { p: [(x + 8.0 + v.p[0] * 10.0) * K, (y + 8.0 - v.p[1] * 10.0) * K, 0.0], ..v }));
}
/// Barra, vida, fome, armadura, fôlego, experiência e o nome do item que acabou de ser escolhido (`nome` de 0 a 1).
pub fn jogo(t: &mut Tela, j: &Jogo, mao: usize, tick: u32, nome: f32) {
    let m = libm::floorf(L / 2.0); let v = &j.vida; let ic = 256.0;
    t.peca(m - 8.0, A / 2.0 - 8.0, [ic, 0.0, 16.0, 16.0], 0xE0FF_FFFF);
    t.peca(m - 91.0, A - 22.0, [0.0, 0.0, 182.0, 22.0], !0); t.peca(m - 92.0 + mao as f32 * 20.0, A - 23.0, [0.0, 22.0, 24.0, 22.0], !0);
    let o = j.posse.segunda; if !o.vazia() { t.peca(m - 120.0, A - 23.0, [24.0, 22.0, 29.0, 24.0], !0); t.item(j, m - 117.0, A - 19.0, o); t.conta(&j.posse, m - 117.0, A - 19.0, o); }
    for i in 0..9 { t.item(j, m - 88.0 + i as f32 * 20.0, A - 19.0, j.posse.inv[i]); } for i in 0..9 { t.conta(&j.posse, m - 88.0 + i as f32 * 20.0, A - 19.0, j.posse.inv[i]); }
    if !j.criativo {
        t.peca(m - 91.0, A - 29.0, [ic, 64.0, 182.0, 5.0], !0); let x = libm::floorf(v.xp * 183.0).min(182.0); if x > 0.0 { t.peca(m - 91.0, A - 29.0, [ic, 69.0, x, 5.0], !0); }
        if v.nivel > 0 { let s = v.nivel.to_string(); let x = libm::floorf(m - t.l.largura(&s) / 2.0); let y = A - 35.0; for (a, b) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] { t.texto(x + a, y + b, 0, &s); } t.texto(x, y, 0x80FF20, &s); }
        // o acaso do tremido muda a cada tick, como no Java
        let treme = |i: u32| (tick.wrapping_mul(312_871) ^ i.wrapping_mul(7_919)).wrapping_mul(0x9E37_79B9) >> 16; let vida = libm::ceilf(v.vida) as i32; let pisca = v.golpe > 0 && v.golpe / 3 % 2 == 1; let y = A - 39.0;
        for i in 0..10 { let x = m - 91.0 + i as f32 * 8.0; let y = y + if vida <= 4 { (treme(i as u32) % 2) as f32 } else { 0.0 }; t.peca(x, y, [ic + if pisca { 25.0 } else { 16.0 }, 0.0, 9.0, 9.0], !0); if i * 2 + 1 < vida { t.peca(x, y, [ic + 52.0, 0.0, 9.0, 9.0], !0); } else if i * 2 + 1 == vida { t.peca(x, y, [ic + 61.0, 0.0, 9.0, 9.0], !0); } }
        for i in 0..10 { let x = m + 82.0 - i as f32 * 8.0; let y = y + if v.sat <= 0.0 && tick % (v.fome as u32 * 3 + 1) == 0 { (treme(i as u32 + 40) % 3) as f32 - 1.0 } else { 0.0 }; t.peca(x, y, [ic + 16.0, 27.0, 9.0, 9.0], !0); if i * 2 + 1 < v.fome { t.peca(x, y, [ic + 52.0, 27.0, 9.0, 9.0], !0); } else if i * 2 + 1 == v.fome { t.peca(x, y, [ic + 61.0, 27.0, 9.0, 9.0], !0); } }
        let de = if v.tem(ef::VENENO) > 0 { 36.0 } else if v.tem(ef::DECOMPOE) > 0 { 72.0 } else { 0.0 }; if de > 0.0 { for i in 0..10 { let x = m - 91.0 + i as f32 * 8.0; if i * 2 + 1 <= vida { t.peca(x, y, [ic + de + if i * 2 + 1 < vida { 52.0 } else { 61.0 }, 0.0, 9.0, 9.0], !0); } } }
        let ouro = libm::ceilf(v.escudo) as i32; for i in 0..(ouro + 1) / 2 { let (x, y) = (m - 91.0 + (i % 10) as f32 * 8.0, y - 10.0 - (i / 10) as f32 * 10.0); t.peca(x, y, [ic + 16.0, 0.0, 9.0, 9.0], !0); t.peca(x, y, [ic + if i * 2 + 1 < ouro { 160.0 } else { 169.0 }, 0.0, 9.0, 9.0], !0); } let y = y - if ouro > 0 { ((ouro + 19) / 20) as f32 * 10.0 } else { 0.0 };
        let a = i32::from(j.posse.pontos()); if a > 0 { for i in 0..10 { t.peca(m - 91.0 + i as f32 * 8.0, y - 10.0, [ic + if i * 2 + 1 < a { 34.0 } else if i * 2 + 1 == a { 25.0 } else { 16.0 }, 9.0, 9.0, 9.0], !0); } }
        if v.ar < 300 { let n = (v.ar - 2).max(0) * 10 / 300 + 1; for i in 0..n.min(10) { t.peca(m + 82.0 - i as f32 * 8.0, y - 10.0, [ic + 16.0, 18.0, 9.0, 9.0], !0); } }
    }
    // efeitos no canto direito: os bons em cima, os ruins embaixo; piscam nos dez segundos finais
    let (mut bons, mut ruins) = (0.0, 0.0); for n in 0..ef::TODOS { let (resta, _) = j.vida.ef[n]; if resta <= 0 { continue; } let ruim = matches!(n, ef::LENTIDAO | ef::FADIGA | 6 | ef::NAUSEA | 14 | ef::FOME | ef::FRAQUEZA | ef::VENENO | ef::DECOMPOE | ef::LEVITA | 26 | 30 | 32); let k = if ruim { &mut ruins } else { &mut bons }; *k += 1.0; let (x, y) = (L - 25.0 * *k, if ruim { 27.0 } else { 1.0 });
        let a = if resta <= 200 { let u = 10.0 - (resta / 20) as f32; ((resta as f32 / 10.0 / 5.0 * 0.5).clamp(0.0, 0.5) + libm::cosf(resta as f32 * core::f32::consts::PI / 5.0) * (u / 10.0 * 0.25).clamp(0.0, 0.25)).clamp(0.0, 1.0) } else { 1.0 }; let mut p = |x: f32, y: f32, l: f32, u: f32, v: f32, c: u32| t.g.imagem(crate::clima::T_EFEITOS, [x * K, y * K, l * K, l * K], [u / 256.0, v / 128.0, (u + l) / 256.0, (v + l) / 128.0], c);
        p(x, y, 24.0, 0.0, 72.0, !0); p(x + 3.0, y + 3.0, 18.0, (n % 14 * 18) as f32, (n / 14 * 18) as f32, ((a * 255.0) as u32) << 24 | 0xFF_FFFF); }
    if let Some((s, resta)) = j.recado { let l = t.l.largura(s); if resta > 4 { t.sombra(libm::floorf(m - l / 2.0), A - 72.0, 0xFFFFFF, s); } }
    if j.dorme > 0 { t.cheio(0.0, 0.0, L + 1.0, A, ((j.dorme.min(100) * 220 / 100) << 24) | 0x10_1020); }
    let i = j.posse.inv[mao]; if nome > 0.0 && !i.vazia() { let s = j.posse.itens.nome(i, &j.mundo.reg); let l = t.l.largura(&s); if nome > 0.3 { t.sombra(libm::floorf(m - l / 2.0), A - 59.0, 0xFFFFFF, &s); } }
    if v.golpe > 4 { t.cheio(0.0, 0.0, L + 1.0, A, 0x30FF_0000); }
}
/// Onde a janela fica na tela.
pub fn origem(j: Janela) -> (f32, f32) { let (l, a) = j.tamanho(); (libm::floorf((L - l as f32) / 2.0), libm::floorf((A - a as f32) / 2.0)) }
pub fn janela(t: &mut Tela, j: &Jogo, vaga: usize, pose: &corpo::Pose) {
    let Some(w) = j.posse.janela else { return }; let (x, y) = origem(w); let (l, a) = w.tamanho(); let v = w.vagas(); let p = &j.posse;
    t.cheio(0.0, 0.0, L + 1.0, A, 0xC010_1010); if let Janela::Criativo(s) = w { for i in (0..criativo::abas()).filter(|i| *i != s) { aba(t, j, x, y, i, false); } if criativo::abas() > criativo::ABAS { let l = t.l.largura("Mods"); t.sombra(x - 1.0 - libm::floorf((LADO + l) / 2.0), y + 4.0, 0xFFFF55, "Mods"); } } t.painel(x, y, l as f32, a as f32);
    let titulo = 0x404040;
    match w {
        Janela::Criativo(s) => {
            aba(t, j, x, y, s, true); if s == criativo::BUSCA { t.texto(x + 8.0, y + 6.0, titulo, "Buscar"); t.cheio(x + 80.0, y + 4.0, 90.0, 12.0, 0xFF00_0000); t.sombra(x + 82.0, y + 6.0, 0xFFFFFF, &format!("{}_", p.cat.busca)); t.painel(x + 197.0, y + 12.0, 112.0, 94.0); } else if s != criativo::SOBREVIVENCIA { t.texto(x + 8.0, y + 6.0, titulo, &criativo::aba(s).0); }
            if s == criativo::SOBREVIVENCIA { t.cheio(x + 73.0, y + 6.0, 32.0, 43.0, 0xFF00_0000); } else {
                t.cheio(x + 174.0, y + 17.0, 14.0, 112.0, 0xFF8B_8B8B); t.cheio(x + 174.0, y + 17.0, 13.0, 1.0, 0xFF37_3737); t.cheio(x + 174.0, y + 17.0, 1.0, 111.0, 0xFF37_3737); t.cheio(x + 175.0, y + 128.0, 13.0, 1.0, !0); t.cheio(x + 187.0, y + 18.0, 1.0, 111.0, !0);
                let n = p.cat.sobra(); let k = y + 18.0 + if n == 0 { 0.0 } else { libm::floorf(95.0 * p.cat.linha as f32 / n as f32) }; let (c, r) = if n == 0 { (0xFF8B_8B8B, 0xFF76_7676) } else { (0xFFC6_C6C6, 0xFF8B_8B8B) }; t.cheio(x + 175.0, k, 12.0, 15.0, 0xFF55_5555); t.cheio(x + 175.0, k, 11.0, 14.0, !0); t.cheio(x + 176.0, k + 1.0, 10.0, 13.0, c); for q in 0..5 { t.cheio(x + 177.0, k + 3.0 + q as f32 * 2.0, 8.0, 1.0, r); }
            }
        }
        Janela::Mochila => { t.texto(x + 97.0, y + 6.0, titulo, "Fabricação"); t.cheio(x + 25.0, y + 7.0, 54.0, 72.0, 0xFF00_0000); t.peca(x + 134.0, y + 28.0, [216.0, 112.0, 17.0, 14.0], !0); }
        Janela::Bancada => { t.texto(x + 28.0, y + 6.0, titulo, "Fabricação"); t.texto(x + 8.0, y + 72.0, titulo, "Inventário"); t.peca(x + 90.0, y + 35.0, [128.0, 112.0, 22.0, 15.0], !0); }
        Janela::Fornalha(_) => {
            t.texto(x + libm::floorf((176.0 - t.l.largura("Fornalha")) / 2.0), y + 6.0, titulo, "Fornalha"); t.texto(x + 8.0, y + 72.0, titulo, "Inventário"); t.peca(x + 79.0, y + 35.0, [128.0, 112.0, 22.0, 15.0], !0); t.peca(x + 56.0, y + 36.0, [196.0, 112.0, 14.0, 14.0], !0);
            if let Some(c) = p.aberto() { if c.queima > 0 && c.total > 0 { let k = libm::ceilf(f32::from(c.queima) * 13.0 / f32::from(c.total)).min(13.0) + 1.0; t.peca(x + 56.0, y + 36.0 + 14.0 - k, [152.0, 126.0 - k, 14.0, k], !0); } let k = f32::from(c.assa) * 24.0 / 200.0; if k > 0.0 { t.peca(x + 79.0, y + 34.0, [168.0, 112.0, k, 17.0], !0); } }
        }
        Janela::Ejetor((a, b, c)) => { let n = if crate::blocos::id(j.mundo.bloco(crate::mundo::BlockPos { x: a, y: b, z: c })) == 158 { "Liberador" } else { "Ejetor" }; t.texto(x + libm::floorf((176.0 - t.l.largura(n)) / 2.0), y + 6.0, titulo, n); t.texto(x + 8.0, y + 72.0, titulo, "Inventário"); }
        Janela::Funil(_) => { t.texto(x + 8.0, y + 6.0, titulo, "Funil"); t.texto(x + 8.0, y + 39.0, titulo, "Inventário"); }
        Janela::Bau(_) => { t.texto(x + 8.0, y + 6.0, titulo, "Baú"); t.texto(x + 8.0, y + 74.0, titulo, "Inventário"); }
    }
    for (q, a, b) in &v { let (a, b) = (x + *a as f32, y + *b as f32); if *q == Vaga::Sai && w != Janela::Mochila || matches!((q, w), (Vaga::Cont(2), Janela::Fornalha(_))) { t.vaga(a - 5.0, b - 5.0, 26.0); } else { t.vaga(a - 1.0, b - 1.0, 18.0); } if let Vaga::Tecla(n) = q { t.cheio(a - 1.0, b - 1.0, 17.0, 17.0, 0xFF37_3737); t.cheio(a, b, 15.0, 15.0, 0xFF6E_6E6E); let s = criativo::letra(*n); let l = t.l.largura(&s); t.sombra(a + libm::floorf((15.0 - l) / 2.0), b + 4.0, 0xFFFFFF, &s); } if *q == Vaga::Lixo { for k in 0..10 { let k = k as f32; t.cheio(a + 3.0 + k, b + 3.0 + k, 1.0, 1.0, 0xFFA0_2020); t.cheio(a + 12.0 - k, b + 3.0 + k, 1.0, 1.0, 0xFFA0_2020); } } }
    if w == Janela::Mochila { menu::boneco(t, pose, (x + 52.0) * K, (y + 75.0) * K, 30.0 * K, 0.0, 6.0); }
    if w == Janela::Criativo(criativo::SOBREVIVENCIA) { menu::boneco(t, pose, (x + 89.0) * K, (y + 46.0) * K, 20.0 * K, 0.0, 6.0); }
    for (q, a, b) in &v { t.item(j, x + *a as f32, y + *b as f32, p.ve(*q)); }
    let e = v[vaga.min(v.len() - 1)]; let (ex, ey) = (x + e.1 as f32, y + e.2 as f32); t.cheio(ex, ey, 16.0, 16.0, 0x80FF_FFFF);
    for (q, a, b) in &v { t.conta(p, x + *a as f32, y + *b as f32, p.ve(*q)); }
    let i = p.ve(e.0);
    if !p.mao.vazia() { t.item(j, ex + 5.0, ey - 6.0, p.mao); t.conta(p, ex + 5.0, ey - 6.0, p.mao); }
    else if !i.vazia() { dica(t, ex + 12.0, ey - 4.0, &sobre(j, i)); }
    if let Janela::Criativo(a) = w { let s = if a == criativo::SOBREVIVENCIA { "LB / RB Abas    A Pegar    X Metade    Y Mover    B Fechar" } else { if criativo::abas() > criativo::ABAS { "LB / RB Abas   BACK Mods   A Pegar um   X Pegar 64   Y Na barra   B Fechar" } else { "LB / RB Abas    A Pegar um    X Pegar 64    Y Pôr na barra    B Fechar" } }; t.meio(L / 2.0, A - 12.0, 0xFFFFFF, s); return; }
    let s = if p.mao.vazia() { "A Pegar    X Metade    Y Mover    B Fechar" } else { "A Colocar    X Colocar um    B Fechar" }; t.meio(L / 2.0, A - 16.0, 0xFFFFFF, s);
}
/// Largura das abas dos mods, em pé do lado esquerdo da janela e sempre à vista.
const LADO: f32 = 32.0;
fn aba_mod(t: &mut Tela, x: f32, y: f32, escolhida: bool) {
    let (l, k) = if escolhida { (LADO + 1.0, 0xFFC6_C6C6) } else { (LADO - 3.0, 0xFF8B_8B8B) }; let x = if escolhida { x - LADO + 3.0 } else { x - LADO + 5.0 }; let preto = 0xFF00_0000; t.cheio(x + 2.0, y, l - 2.0, 26.0, preto); t.cheio(x, y + 2.0, l, 22.0, preto); t.cheio(x + 1.0, y + 1.0, l - 1.0, 24.0, preto);
    t.cheio(x + 1.0, y + 2.0, l - 1.0, 22.0, k); t.cheio(x + 2.0, y + 1.0, l - 2.0, 2.0, !0); t.cheio(x + 1.0, y + 2.0, 2.0, 21.0, !0); t.cheio(x + 2.0, y + 23.0, l - 2.0, 2.0, 0xFF55_5555);
}
fn aba(t: &mut Tela, j: &Jogo, x: f32, y: f32, i: u8, escolhida: bool) { let (_, (id, d), c) = criativo::aba(i); if i >= criativo::ABA_MOD { let y = y + 15.0 + c as f32 * 28.0; aba_mod(t, x, y, escolhida); t.item(j, x - 21.0 - if escolhida { 1.0 } else { 0.0 }, y + 5.0, crate::itens::p(id, d, 1)); return; } let cima = i <= criativo::BUSCA; let x = x + if c == 6 { 169.0 } else { c as f32 * 27.0 }; let y = if cima { y - 28.0 } else { y + 132.0 }; t.aba(x, y, cima, escolhida); t.item(j, x + 5.0, y + if cima { 9.0 } else { 7.0 }, crate::itens::p(id, d, 1)); }
/// Nome do item e, embaixo, os encantamentos: maldição em vermelho, o resto em cinza. Encantado tem o nome azul; nome da bigorna, inclinado no Java, fica igual.
fn sobre(j: &Jogo, i: Pilha) -> Vec<(u32, String)> { use crate::extras; let mut v = alloc::vec![(if i.id == extras::LIVRO { 0xFFFF55 } else if i.encantado() { 0x55FFFF } else { 0xFFFFFF }, j.posse.itens.nome(i, &j.mundo.reg))]; if let Some(q) = i.extra() { for (n, k) in &q.enc { v.push((if extras::maldicao(*n) { 0xFF5555 } else { 0xAAAAAA }, extras::escrito(*n, *k))); } } v }
/// Mensagens do chat: fechado mostra dez linhas que somem em dez segundos; aberto, vinte, com a caixa de escrever e as sugestões.
pub fn chat(t: &mut Tela, j: &Jogo, e: Option<&crate::chat::Escrita>, ms: i64) {
    use crate::chat::{LARGO, linhas}; let l = t.l; let larg = |s: &str| l.largura(s); let max = if e.is_some() { 20 } else { 10 }; let mut v: Vec<(crate::chat::Trechos, f32)> = Vec::new(); let rola = e.map_or(0, |e| e.rola);
    for f in j.chat.falas.iter().rev() { let k = if e.is_some() { 1.0 } else { j.chat.claro(f) }; if k <= 0.02 { break; } v.extend(linhas(&f.t, LARGO, &larg).into_iter().rev().map(|l| (l, k))); if v.len() >= max + rola { break; } }
    let rola = rola.min(v.len().saturating_sub(max)); let base = A - 40.0; for (n, (q, k)) in v.iter().skip(rola).take(max).enumerate() { let y = base - 9.0 * (n + 1) as f32; t.cheio(0.0, y, LARGO + 8.0, 9.0, ((k * 127.0) as u32) << 24); let mut x = 4.0; for (c, s) in q { let a = ((k * 255.0) as u32) << 24; t.apagado(x, y + 1.0, a, *c, s); x += l.largura(s) + 1.0; } }
    let Some(e) = e else { return }; t.cheio(2.0, A - 14.0, L - 4.0, 12.0, 0x8000_0000); let cabe = L - 14.0; let mut s = e.t.as_str(); while l.largura(s) > cabe { let mut c = s.chars(); c.next(); s = c.as_str(); } let cor = if e.t.starts_with('/') && !e.t.contains(' ') && e.sugere.is_empty() && !e.falta.is_empty() { 0xFF5555 } else { 0xE0E0E0 }; t.sombra(4.0, A - 12.0, cor, s); let x = 5.0 + l.largura(s).max(0.0) + if s.ends_with(' ') { 1.0 } else { 0.0 };
    // o que falta escrever, em cinza, depois da sugestão marcada
    let q = e.t.rsplit([' ', '/']).next().unwrap_or(""); let mut fim = x; if let Some(r) = e.sugere.get(e.sel).and_then(|v| v.strip_prefix(q)) { t.sombra(x, A - 12.0, 0x808080, r); fim += l.largura(r) + 5.0; } if !e.falta.is_empty() { t.sombra(fim, A - 12.0, 0x555555, &e.falta); } if ms / 300 % 2 == 0 { t.sombra(x, A - 12.0, 0xE0E0E0, "_"); }
    let n = e.sugere.len(); if n > 0 { let de = (e.sel / 10) * 10; let v = &e.sugere[de..(de + 10).min(n)]; let largo = v.iter().map(|s| l.largura(s)).fold(0.0, f32::max) + 3.0; let bx = (x - l.largura(q) - 1.0).clamp(2.0, L - largo - 4.0); let y = A - 15.0 - 12.0 * v.len() as f32; t.cheio(bx, y, largo, 12.0 * v.len() as f32, 0xD000_0000); for (i, s) in v.iter().enumerate() { t.sombra(bx + 1.0, y + 2.0 + 12.0 * i as f32, if de + i == e.sel { 0xFFFF00 } else { 0xAAAAAA }, s); } if n > 10 { t.sombra(bx + largo + 3.0, A - 25.0, 0x808080, &format!("{}/{n}", e.sel + 1)); } }
    t.meio(L / 2.0, A - 27.0 + if n > 0 { -A + 33.0 } else { 0.0 }, 0xC0C0C0, if n > 0 { "A Enviar  Y Completar  X Teclado  B Fechar" } else { "A Enviar  X Teclado  LB/RB Rolar  B Fechar" });
    if n > 0 { t.meio(L / 2.0, 16.0, 0xA0A0A0, "Cima/Baixo Escolher  Esquerda Apagar"); }
}
/// Texto grande do `/title` e o de cima da barra.
pub fn titulo(t: &mut Tela, j: &Jogo) {
    let q = &j.titulo; let k = (q.claro() * 255.0) as u32; let m = L / 2.0; let mut poe = |v: &crate::chat::Trechos, y: f32, z: f32, k: u32| { let larg: f32 = v.iter().map(|s| (t.l.largura(&s.1) + 1.0) * z).sum(); let mut x = libm::floorf(m - larg / 2.0); for (c, s) in v { t.grande(x, y, k << 24, *c, s, z); x += (t.l.largura(s) + 1.0) * z; } };
    if k > 8 && !q.grande.is_empty() { poe(&q.grande, A / 2.0 - 40.0, 4.0, k); poe(&q.baixo, A / 2.0 + 10.0, 2.0, k); } if let Some((v, r)) = &q.barra { poe(v, A - 72.0, 1.0, (r * 255 / 20).min(255)); }
}
/// Caixa roxa com o nome do item.
fn dica(t: &mut Tela, x: f32, y: f32, s: &[(u32, String)]) {
    let l = s.iter().map(|s| t.l.largura(&s.1)).fold(0.0, f32::max); let a = 8.0 + if s.len() > 1 { 2.0 + 10.0 * (s.len() - 1) as f32 } else { 0.0 }; let x = (x + 4.0).min(L - l - 6.0); let y = y.min(A - a - 6.0).max(6.0); let c = 0xF010_0010; t.cheio(x - 3.0, y - 4.0, l + 6.0, a + 8.0, c); t.cheio(x - 4.0, y - 3.0, l + 8.0, a + 6.0, c);
    for (p, b, u, w) in [(x - 3.0, y - 3.0, 1.0, a + 6.0), (x + l + 2.0, y - 3.0, 1.0, a + 6.0)] { t.cheio(p, b, u, w, 0x505A_00C8); } for (b, k) in [(y - 3.0, 0x5050_00FF), (y + a + 2.0, 0x5028_007F)] { t.cheio(x - 3.0, b, l + 6.0, 1.0, k); }
    for (n, (c, s)) in s.iter().enumerate() { t.sombra(x, y + if n > 0 { 2.0 } else { 0.0 } + 10.0 * n as f32, *c, s); }
}
pub fn morto(t: &mut Tela, j: &Jogo) { t.cheio(0.0, 0.0, L + 1.0, A, 0x9080_0000); let s = "Você morreu!"; let l = t.l.largura(s); t.maior(libm::floorf(L / 2.0 - l), 60.0, 0xFFFFFF, s, 2.0); t.meio(L / 2.0, 100.0, 0xFFFFFF, &format!("Nível: {}", j.vida.nivel)); if let Some(f) = j.chat.falas.last() { let s: String = f.t.iter().map(|t| t.1.as_str()).collect(); t.meio(L / 2.0, 85.0, 0xFFFFFF, &s); } t.botao(libm::floorf(L / 2.0 - 100.0), 130.0, 200.0, 2, "Renascer (A)"); }
pub fn carregando(t: &mut Tela, s: &str) { t.cheio(0.0, 0.0, L + 1.0, A, 0xFF20_1810); t.meio(L / 2.0, A / 2.0 - 4.0, 0xFFFFFF, s); }
pub fn nome_quanto(ms: i64) -> f32 { (1.0 - ms as f32 / 2000.0).clamp(0.0, 1.0) }
#[cfg(test)]
mod testes {
    use super::*; use crate::{blocos::*, itens::p};
    /// Desfaz `gui::cor`.
    fn cor_crua(c: u32) -> u32 { crate::gui::cor(c) }
    /// `TEX=texturas.bin SAI=pasta [FNAF=pacote]`: uma folha por aba da criativa, com o desenho que cada item tem na mochila.
    #[test]
    #[ignore]
    fn folha_dos_itens() {
        let le = |n: &str| std::env::var(n).ok().map(|c| std::fs::read(c).unwrap()); let d = le("TEX").unwrap(); let px: Vec<u32> = d[16..].chunks_exact(4).map(|c| u32::from_be_bytes([c[0], c[1], c[2], c[3]])).collect(); let mut atlas = px[..512 * crate::tex::ALTO].to_vec();
        if let Some(d) = le("FNAF") { let (m, ..) = crate::fnaf::abre(&d).unwrap(); for (n, f) in m.figuras.iter().enumerate() { let t = usize::from(crate::fnaf::celula(n as u16)); for y in 0..16 { atlas[(t / 32 * 16 + y) * 512 + t % 32 * 16..][..16].copy_from_slice(&f[y * 16..y * 16 + 16]); } } crate::mobs::guarda(crate::mobs::de_teste(|_, _| {})); crate::fnaf::guarda(m); }
        let gui = &px[512 * crate::tex::ALTO..][..512 * 256]; let l = Letras::nova(gui); let mut j = crate::jogo::testes::plano(); j.posse.abre_criativo(&j.mundo.reg); let sai = std::env::var("SAI").unwrap();
        for aba in 0..criativo::abas() { j.posse.cat.vai(aba); let it: Vec<Pilha> = j.posse.cat.itens().to_vec(); if it.is_empty() || aba == criativo::BUSCA { continue; }
            let (col, k) = (18usize, 20.0); let (lx, ay) = (col * 60, it.len().div_ceil(col) * 60); let mut o = alloc::vec![0xFF8B_8B8Bu32; lx * ay]; let mut nomes = alloc::string::String::new();
            for (n, i) in it.iter().enumerate() {
                let mut g = Gui::default(); Tela { g: &mut g, l: &l }.item(&j, (n % col) as f32 * k + 2.0, (n / col) as f32 * k + 2.0, *i); nomes += &format!("{} {}:{} {}\n", n + 1, i.id, i.dano, j.posse.itens.nome(*i, &j.mundo.reg));
                for q in g.v.chunks_exact(4) { for t in [[0, 1, 2], [0, 2, 3]] { let v = t.map(|t| q[t]); let e = |a: [f32; 3], b: [f32; 3], x: f32, y: f32| (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]); let s = e(v[0].p, v[1].p, v[2].p[0], v[2].p[1]); if s == 0.0 { continue; }
                    let lim = |e: usize| { let c = v.map(|v| v.p[e]); (c.iter().fold(9e9f32, |a, b| a.min(*b)).max(0.0) as usize, c.iter().fold(0f32, |a, b| a.max(*b)) as usize + 1) }; let (x, y) = (lim(0), lim(1)); for py in y.0..y.1.min(ay) { for px in x.0..x.1.min(lx) { let (fx, fy) = (px as f32 + 0.5, py as f32 + 0.5); let w = [e(v[1].p, v[2].p, fx, fy) / s, e(v[2].p, v[0].p, fx, fy) / s, e(v[0].p, v[1].p, fx, fy) / s]; if w.iter().any(|w| *w < -1e-4) { continue; }
                        let uv: [f32; 2] = core::array::from_fn(|i| (0..3).map(|n| w[n] * v[n].uv[i]).sum()); let p = atlas[((uv[1] * crate::tex::ALTO as f32) as usize).min(crate::tex::ALTO - 1) * 512 + ((uv[0] * 512.0) as usize).min(511)]; let a = p >> 24; if a < 20 { continue; }
                        let d = &mut o[py * lx + px]; let f = |s: u32| { let k = cor_crua(v[0].c) >> s & 255; let n = (p >> s & 255) * k / 255; ((n * a + (*d >> s & 255) * (255 - a)) / 255) << s }; *d = 0xFF00_0000 | f(16) | f(8) | f(0);
                    } } } }
            }
            let mut b = format!("P6 {lx} {ay} 255\n").into_bytes(); for p in o { b.extend(&p.to_be_bytes()[1..]); } std::fs::write(format!("{sai}/aba{aba:02}.ppm"), b).unwrap(); std::fs::write(format!("{sai}/aba{aba:02}.txt"), nomes).unwrap();
        }
    }
    #[test]
    fn tudo_cabe_na_tela() {
        let mut j = Jogo::novo(1); for i in 0..36 { j.posse.inv[i] = p([GRAMA, 270, ESCADA_MADEIRA, CERCA, TOCHA, LAJE][i % 6], 3 * u16::from(i % 6 == 1), if i % 6 == 1 { 1 } else { 64 }); } j.vida.nivel = 12; j.vida.ar = 100; j.vida.golpe = 9;
        let l = Letras([6; 191]); for w in [None, Some(Janela::Mochila), Some(Janela::Bancada), Some(Janela::Fornalha((0, 0, 0))), Some(Janela::Bau((0, 0, 0))), Some(Janela::Criativo(0)), Some(Janela::Criativo(5)), Some(Janela::Criativo(10))] {
            if let Some(w) = w { j.posse.abre(w); if let Janela::Criativo(a) = w { let r = Registro::novo(); j.posse.abre_criativo(&r); j.posse.troca_aba(a); } } let mut g = Gui::default(); let mut t = Tela { g: &mut g, l: &l }; jogo(&mut t, &j, 8, 77, 1.0); janela(&mut t, &j, 999, &Default::default());
            assert!(g.v.iter().all(|v| (-1.0..=1284.0).contains(&v.p[0]) && (-1.0..=721.0).contains(&v.p[1]) && v.uv.iter().all(|u| (0.0..=1.0).contains(u)))); assert!(g.v.len() < 12_000 && g.v.len() % 4 == 0, "{}", g.v.len());
        }
        // o cubo mostra três faces: a de cima clara, uma lateral média e outra escura
        let mut g = Gui::default(); cubo(&mut g, &j.mundo.reg, e(PEDRA, 0), 225.0, 0.0, 0.0); assert_eq!(g.v.len(), 12); let mut c: Vec<u32> = g.v.iter().step_by(4).map(|v| v.c & 255).collect(); c.sort_unstable(); assert_eq!(c, [153, 204, 255]);
    }
    #[test]
    fn itens_virados_como_no_java() {
        let j = Jogo::novo(1); let r = &j.mundo.reg; let faz = |id: u16| { let i = crate::itens::p(id, 0, 1); let mut g = Gui::default(); cubo(&mut g, r, modelo::estado(i), modelo::giro_vaga(r, i), 0.0, 0.0); g.v };
        let acha = |v: &[Vert], t: u16| -> Vec<f32> { v.chunks_exact(4).filter(|q| { let m = q.iter().fold([0.0; 2], |a, v| [a[0] + v.uv[0] * 128.0, a[1] + v.uv[1] * crate::tex::ALTO as f32 / 4.0]); (m[0] / 16.0) as u16 + (m[1] / 16.0) as u16 * 32 == t }).map(|q| q.iter().map(|v| v.p[0]).sum::<f32>() / 4.0 / K).collect() };
        // a frente fica na face da direita; o fecho do baú aparece
        for (id, t) in [(crate::blocos::FORNALHA, crate::tex::FORNALHA_FRENTE), (crate::blocos::BAU, crate::tex::BAU_FRENTE)] { let x = acha(&faz(id), t); assert_eq!(x.len(), 1); assert!(x[0] > 8.0); } assert_eq!(acha(&faz(crate::blocos::BAU), crate::tex::BAU_TRAVA).len(), 3);
        // escada: o ponto mais alto do desenho fica à esquerda e o degrau desce para a direita
        let v = faz(crate::blocos::ESCADA_MADEIRA); let alto = |d: bool| v.iter().filter(|v| (v.p[0] > 12.0 * K) == d).map(|v| v.p[1]).fold(f32::MAX, f32::min); assert!(alto(false) + 2.0 < alto(true));
    }
}
