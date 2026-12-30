//! Forma de cada bloco que não é cubo simples: caixas para bater e mirar, e quadrados para desenhar, com as medidas dos modelos do Java.
#[allow(unused_imports)]
use crate::mat::Mat;
use crate::{blocos::*, cena::CANTOS, modelo::uv_de, tex};
use alloc::vec::Vec;
/// Estado do vizinho a esta distância do bloco.
pub type Olha<'a> = &'a dyn Fn([i32; 3]) -> Estado;
pub const SO: Olha<'static> = &|_| 0;
#[derive(Clone, Copy, Debug)]
pub struct Quad { pub v: [[f32; 3]; 4], pub uv: [[f32; 2]; 4], pub t: u16, /// Face do cubo para onde aponta, para a sombra
    pub f: usize, /// Encosta na beira do bloco: some se o vizinho tapa
    pub beira: bool, pub cor: u32 }
/// Quartos de volta em x e depois em y, como `x` e `y` dos blockstates do Java.
pub type Giro = (u8, u8);
/// Do norte para baixo, cima, norte, sul, oeste, leste.
pub const DO_NORTE: [Giro; 6] = [(1, 0), (3, 0), (0, 0), (0, 2), (0, 3), (0, 1)];
/// De cima para baixo, cima, norte, sul, oeste, leste.
pub const DE_CIMA: [Giro; 6] = [(2, 0), (0, 0), (1, 0), (1, 2), (1, 3), (1, 1)];
pub fn gira(g: Giro, p: [f32; 3]) -> [f32; 3] { let [x, mut y, mut z] = p.map(|v| v - 8.0); for _ in 0..g.0 { (y, z) = (z, -y); } let mut x = x; for _ in 0..g.1 { (x, z) = (-z, x); } [x + 8.0, y + 8.0, z + 8.0] }
pub fn gira_face(g: Giro, f: usize) -> usize { let d = DIR[f].map(|v| v as f32 * 8.0 + 8.0); let q = gira(g, d); DIR.iter().position(|d| (0..3).all(|i| (d[i] as f32 * 8.0 + 8.0 - q[i]).abs() < 0.1)).unwrap_or(f) }
/// Face do desenho original que aparece em `f`, e o canto da textura em cada canto do mundo.
pub fn cubo_girado(g: Giro, f: usize) -> (usize, [[i32; 2]; 4]) {
    let c = (0..6).find(|c| gira_face(g, *c) == f).unwrap_or(f); let w = CANTOS[f].map(|v| v.map(|a| a as f32 * 16.0)); let o = CANTOS[c].map(|v| gira(g, v.map(|a| a as f32 * 16.0)));
    (c, w.map(|w| { let n = o.iter().position(|o| (0..3).all(|i| (o[i] - w[i]).abs() < 0.1)).unwrap_or(0); crate::cena::UV[n] }))
}
struct Monta { q: Vec<Quad>, g: Giro }
impl Monta {
    fn face(&mut self, a: [f32; 3], b: [f32; 3], f: usize, t: u16, uv: [f32; 4], torce: Option<(usize, f32, [f32; 3])>, cor: u32) {
        if t == NENHUMA { return; }
        let v = CANTOS[f].map(|c| { let mut p: [f32; 3] = core::array::from_fn(|i| if c[i] == 0 { a[i] } else { b[i] }); if let Some((e, ang, o)) = torce { let (i, j) = ((e + 1) % 3, (e + 2) % 3); let (s, c) = (libm::sinf(ang.to_radians()), libm::cosf(ang.to_radians())); let (x, y) = (p[i] - o[i], p[j] - o[j]); p[i] = o[i] + x * c - y * s; p[j] = o[j] + x * s + y * c; } gira(self.g, p) });
        let e = [1, 1, 2, 2, 0, 0][f]; let beira = torce.is_none() && if f % 2 == 0 { a[e] <= 0.0 } else { b[e] >= 16.0 };
        self.q.push(Quad { v, uv: crate::cena::UV.map(|u| [uv[u[0] as usize * 2], uv[u[1] as usize * 2 + 1]]), t, f: gira_face(self.g, f), beira, cor });
    }
    /// Caixa com a parte da textura que cai em cada face. `t` por face na ordem do cubo.
    fn cx(&mut self, a: [f32; 3], b: [f32; 3], t: [u16; 6]) { for f in 0..6 { let uv = auto(f, a, b); self.face(a, b, f, t[f], uv, None, !0); } }
    /// Só as quatro faces de lado e o topo, com pedaços escolhidos da textura.
    fn pino(&mut self, a: [f32; 3], b: [f32; 3], t: u16, lado: [f32; 4], topo: [f32; 4], torce: Option<(usize, f32, [f32; 3])>) { for f in 0..6 { self.face(a, b, f, t, if f < 2 { topo } else { lado }, torce, !0); } }
    /// Duas folhas em xis, como as plantas.
    fn cruz(&mut self, t: u16, a: f32, b: f32) { let v = [0.0, 16.0 - b, 16.0, 16.0 - a]; for g in [45.0, -45.0] { self.folha([0.0, a, 8.0], [16.0, b, 8.0], 2, t, v, Some((1, g, [8.0; 3])), !0); } }
    /// Folha sem espessura, vista dos dois lados.
    fn folha(&mut self, a: [f32; 3], b: [f32; 3], eixo: usize, t: u16, uv: [f32; 4], torce: Option<(usize, f32, [f32; 3])>, cor: u32) { let f = [4, 0, 2][eixo]; let vira = |uv: [f32; 4]| [uv[2], uv[1], uv[0], uv[3]]; self.face(a, b, f + 1, t, if eixo == 0 { vira(uv) } else { uv }, torce, cor); let baixo = [uv[0], uv[3], uv[2], uv[1]]; self.face(a, b, f, t, match eixo { 1 => baixo, 0 => uv, _ => vira(uv) }, torce, cor); }
}
fn auto(f: usize, a: [f32; 3], b: [f32; 3]) -> [f32; 4] { uv_de(f, a.map(|v| (v * 16.0) as i32), b.map(|v| (v * 16.0) as i32), 256).map(|v| v as f32 / 16.0) }
const T: [f32; 4] = [0.0, 0.0, 16.0, 16.0];
/// Vermelho do fio para cada força, a conta do Java.
pub fn cor_fio(p: u16) -> u32 { let f = f32::from(p) / 15.0; let r = f * 0.6 + if p > 0 { 0.4 } else { 0.3 }; let g = (f * f * 0.7 - 0.5).max(0.0); let b = (f * f * 0.6 - 0.7).max(0.0); let c = |v: f32| (v * 255.0) as u32; 0xFF00_0000 | c(r) << 16 | c(g) << 8 | c(b) }
/// O fio liga neste bloco vindo da direção `d` (norte, sul, oeste, leste).
pub fn aceita_fio(r: &Registro, e: Estado, d: usize) -> bool {
    match id(e) { FIO => true, 93 | 94 => { let f = eixo_rele(e); f == d || f == d ^ 1 } 218 => (meta(e) & 7) as usize == d ^ 1 ^ 1, 23 | 158 | 29 | 33 | 123 | 124 | 25 | 154 => false, _ => { let _ = r; emite(e) } }
}
/// Blocos que dão força.
pub fn emite(e: Estado) -> bool { matches!(id(e), FIO | 69 | 70 | 72 | 75 | 76 | 77 | 93 | 94 | 131 | 143 | 146 | 147 | 148 | 149 | 150 | 151 | 152 | 178 | 218 | 28 | 598) }
/// Face para onde o repetidor e o comparador recebem.
pub fn eixo_rele(e: Estado) -> usize { [3, 4, 2, 5][(meta(e) & 3) as usize] }
/// Ligações do fio nos quatro lados (norte, sul, oeste, leste): 0 nada, 1 de lado, 2 subindo.
pub fn liga_fio(r: &Registro, olha: Olha) -> [u8; 4] {
    let acima = r.conduz(olha([0, 1, 0])); core::array::from_fn(|i| { let d = DIR[i + 2]; let v = olha(d); if aceita_fio(r, v, i + 2) { return 1; } if !acima && r.firme(v, 1) && id(olha([d[0], 1, d[2]])) == FIO { return 2; } if !r.conduz(v) && id(olha([d[0], -1, d[2]])) == FIO { return 1; } 0 })
}
/// Lados em que cerca, painel ou muro se ligam.
pub fn liga(r: &Registro, e: Estado, olha: Olha) -> [bool; 4] {
    let f = r.de(e).forma; core::array::from_fn(|i| { let v = olha(DIR[i + 2]); let g = r.de(v).forma; let cheio = r.tapa(v) && !matches!(id(v), ABOBORA | ABOBORA_ACESA | MELANCIA);
        match f { Forma::Cerca => cheio || g == Forma::Cerca && (matches!(id(v), 113) == matches!(id(e), 113)) || g == Forma::Portao && portao_de_lado(v, i), Forma::Painel => cheio || matches!(g, Forma::Painel | Forma::Muro) || matches!(id(v), VIDRO | VIDRO_COR), _ => cheio || matches!(g, Forma::Muro | Forma::Painel) || g == Forma::Portao && portao_de_lado(v, i) } })
}
fn portao_de_lado(v: Estado, i: usize) -> bool { (meta(v) & 1 == 0) == (i > 1) }
/// Canto da escada: 0 reta, 1 e 2 para fora (esquerda, direita), 3 e 4 para dentro.
fn canto(r: &Registro, e: Estado, olha: Olha) -> u8 {
    let esc = |v: Estado| r.de(v).forma == Forma::Escada; let lado = |v: Estado| [5, 4, 3, 2][(meta(v) & 3) as usize]; let f = lado(e); let esq = |f: usize| [0, 0, 4, 5, 3, 2][f];
    let outra = |d: usize| { let v = olha(DIR[d]); !esc(v) || lado(v) != f || (v ^ e) & 4 != 0 };
    let v = olha(DIR[f]); if esc(v) && (v ^ e) & 4 == 0 { let g = lado(v); if g / 2 != f / 2 && outra(g ^ 1) { return if g == esq(f) { 1 } else { 2 }; } }
    let v = olha(DIR[f ^ 1]); if esc(v) && (v ^ e) & 4 == 0 { let g = lado(v); if g / 2 != f / 2 && outra(g) { return if g == esq(f) { 3 } else { 4 }; } } 0
}
/// Lado em que a folha da porta está encostada: 0 oeste, 1 norte, 2 leste, 3 sul.
pub fn lado_porta(e: Estado, outra: Estado) -> u16 { let (baixo, cima) = if meta(e) & 8 != 0 { (meta(outra), meta(e)) } else { (meta(e), meta(outra)) }; (baixo & 3) + if baixo & 4 != 0 { if cima & 1 != 0 { 3 } else { 1 } } else { 0 } & 3 }
/// Botão e alavanca: 0 teto, 1 leste, 2 oeste, 3 sul, 4 norte, 5 chão. Devolve o giro do modelo do chão.
fn preso(m: u16) -> Giro { match m & 7 { 0 | 7 => (2, 0), 1 => (1, 1), 2 => (1, 3), 3 => (1, 2), 4 => (1, 0), _ => (0, 0) } }
impl Registro {
    /// Bloco cheio que leva força de redstone de uma face para outra.
    pub fn conduz(&self, e: Estado) -> bool { self.tapa(e) && !matches!(id(e), 152 | 218 | LUMINOSA | LANTERNA | 527) }
    /// A face `f` segura tocha, fio, alavanca.
    pub fn firme(&self, e: Estado, f: usize) -> bool { let m = meta(e); match self.de(e).forma { Forma::Cubo => !crate::gerador::eh_folha(e), Forma::Laje => f == usize::from(m & 8 != 0), Forma::Escada => f < 2 && f == usize::from(m & 4 != 0), Forma::Funil => f == 1, Forma::Pistao => m & 8 == 0 || (m & 7) as usize == f ^ 1, _ => false } }
    /// Quartos de volta de um cubo que tem frente ou eixo.
    pub fn giro(&self, e: Estado) -> Giro {
        let (b, m) = (self.de(e), meta(e)); let eixo = |m: u16| match m >> 2 { 1 => (1, 1), 2 => (1, 0), _ => (0, 0) }; if b.pilar { return eixo(m); }
        match id(e) { 218 => DO_NORTE[(m & 7).min(5) as usize], TRONCO | TRONCO2 | CEREJA_TRONCO | FENO | BASALTO | OSSO => eixo(m), QUARTZO if m == 3 => (1, 1), QUARTZO if m == 4 => (1, 0), i if (235..=250).contains(&i) => (0, (m & 3) as u8), _ => (0, 0) }
    }
    /// As caixas em que se bate (`bate`) ou que se mira. Só os blocos dos mods têm umas diferentes das outras, e só elas passam da célula.
    pub fn medidas(&self, e: Estado, bate: bool, olha: Olha, f: &mut dyn FnMut([i16; 3], [i16; 3])) { if self.de(e).forma != Forma::Outra { self.caixas(e, olha, &mut |a, b| f(a.map(i16::from), b.map(i16::from))); } else if let Some(c) = crate::fnaf::caixas(e) { if bate { for [a, b] in &c.1 { f(*a, *b); } } else { f(c.0[0], c.0[1]); } } }
    /// Caixas do bloco em 1/16 dentro da célula, para colisão, mira e desenho.
    pub fn caixas(&self, e: Estado, olha: Olha, f: &mut dyn FnMut([u8; 3], [u8; 3])) {
        let m = meta(e); let mut girada = |g: Giro, a: [u8; 3], b: [u8; 3]| { let (p, q) = (gira(g, a.map(f32::from)), gira(g, b.map(f32::from))); f(core::array::from_fn(|i| p[i].min(q[i]) as u8), core::array::from_fn(|i| p[i].max(q[i]) as u8)); };
        match self.de(e).forma {
            Forma::Pistao => { if m & 8 != 0 { girada(DE_CIMA[(m & 7).min(5) as usize], [0; 3], [16, 12, 16]); } else { f([0; 3], [16; 3]); } return; }
            Forma::Cabeca => { let g = DE_CIMA[(m & 7).min(5) as usize]; girada(g, [0, 12, 0], [16; 3]); girada(g, [6, 0, 6], [10, 12, 10]); return; }
            Forma::Haste => { girada(DE_CIMA[(m & 7).min(5) as usize], [6, 0, 6], [10, 16, 10]); return; } Forma::Corrente => { girada(match m >> 2 { 1 => (1, 1), 2 => (1, 0), _ => (0, 0) }, [6, 0, 6], [10, 16, 10]); return; }
            Forma::Botao => { girada(preso(m), [5, 0, 6], [11, if m & 8 != 0 { 1 } else { 2 }, 10]); return; } Forma::Alavanca => { let g = preso(m); girada(g, [5, 0, 4], [11, 10, 12]); return; }
            Forma::Portao => { girada((0, (m & 3) as u8), [0, 0, 6], [16, 16, 10]); return; }
            Forma::Gancho => { girada((0, [2, 3, 0, 1][(m & 3) as usize]), [5, 0, 10], [11, 10, 16]); return; } Forma::Bigorna => { girada((0, (m & 1) as u8), [2, 0, 0], [14, 16, 16]); return; }
            _ => {}
        }
        match self.de(e).forma {
            Forma::Outra => { if let Some(([a, b], _)) = crate::fnaf::caixas(e) { f(a.map(|v| v.clamp(0, 15) as u8), b.map(|v| v.clamp(1, 32) as u8)); } }
            Forma::Cubo | Forma::Farol => f([0; 3], [16; 3]),
            Forma::Laje => if m & 8 != 0 { f([0, 8, 0], [16; 3]) } else { f([0; 3], [16, 8, 16]) },
            Forma::Escada => {
                let (a, b) = if m & 4 != 0 { (8, 0) } else { (0, 8) }; f([0, a, 0], [16, a + 8, 16]); let lado = [5usize, 4, 3, 2][(m & 3) as usize]; let k = canto(self, e, olha); let esq = [0, 0, 4, 5, 3, 2][lado];
                let meia = |d: usize| match d { 2 => ([0, 16], [0, 8]), 3 => ([0, 16], [8, 16]), 4 => ([0, 8], [0, 16]), _ => ([8, 16], [0u8, 16u8]) }; let (x, z) = meia(lado); let g = if k == 1 || k == 3 { esq } else { esq ^ 1 }; let (i, j) = meia(g);
                if k == 1 || k == 2 { f([x[0].max(i[0]), b, z[0].max(j[0])], [x[1].min(i[1]), b + 8, z[1].min(j[1])]); } else { f([x[0], b, z[0]], [x[1], b + 8, z[1]]); if k > 2 { let (x, _) = if lado > 3 { (if lado == 5 { [0, 8] } else { [8, 16] }, 0) } else { (i, 0) }; let z = if lado > 3 { j } else if lado == 3 { [0, 8] } else { [8, 16] }; f([x[0], b, z[0]], [x[1], b + 8, z[1]]); } }
            }
            Forma::Bau => f([1, 0, 1], [15, 14, 15]), Forma::Arada => f([0; 3], [16, 15, 16]), Forma::Cacto => f([1, 0, 1], [15, 16, 15]), Forma::Cama => f([0; 3], [16, 9, 16]), Forma::Camada => f([0; 3], [16, 2 + 2 * (m & 7) as u8, 16]),
            Forma::Chao => f([0; 3], [16, if id(e) == NENUFAR { 1 } else { 3 }, 16]), Forma::Plantacao => f([0; 3], [16, match id(e) { TRIGO | 141 | 142 => 2 + 2 * (m & 7) as u8, _ => 5 + 3 * (m & 3) as u8 }, 16]), Forma::Cruz => { // largura e altura do Java, no meio da célula
                let (l, h) = match id(e) { DENTE | FLOR | 823..=827 => (6, 10), 39 | 40 => (6, 6), 607 | 608 => (8, 9), 611 => (10, 7), MUDA | 504 => (12, 12), 830 => (12, 10), 831 => (14, 16), 829 | 30 | ALTA => (16, if id(e) == 829 { 13 } else { 16 }), 83 | 828 => (12, 16), 606 => if m == 0 { (10, 8) } else { (14, 16) }, 104 | 105 => (2, 2 + 2 * (m & 7) as u8), _ => (12, 13) };
                match id(e) { 893 => f([2, 10, 2], [14, 16, 14]), 888 | 889 => f([1, 0, 1], [15, 16, 15]), _ => f([8 - l / 2, 0, 8 - l / 2], [8 + l / 2, h, 8 + l / 2]) } } Forma::Fogo => f([0; 3], [16, 1, 16]),
            Forma::Cerca | Forma::Painel | Forma::Muro => { let k = liga(self, e, olha); let (a, b, alto) = match self.de(e).forma { Forma::Cerca => (6, 10, 16), Forma::Painel => (7, 9, 16), _ => { let reto = k == [true, true, false, false] || k == [false, false, true, true]; if reto && olha([0, 1, 0]) == 0 { (5, 11, 14) } else { (4, 12, 16) } } }; f([a, 0, a], [b, alto, b]); let (a, b, h) = if self.de(e).forma == Forma::Muro { (5, 11, 14) } else { (a, b, alto) }; for (i, v) in k.into_iter().enumerate() { if v { match i { 0 => f([a, 0, 0], [b, h, a]), 1 => f([a, 0, b], [b, h, 16]), 2 => f([0, 0, a], [a, h, b]), _ => f([b, 0, a], [16, h, b]) } } } }
            Forma::Tocha => match m { 1 => f([0, 3, 5], [5, 13, 11]), 2 => f([11, 3, 5], [16, 13, 11]), 3 => f([5, 3, 0], [11, 13, 5]), 4 => f([5, 3, 11], [11, 13, 16]), _ => f([6, 0, 6], [10, 10, 10]) },
            Forma::EscadaMao => match m { 2 => f([0, 0, 13], [16; 3]), 3 => f([0; 3], [16, 16, 3]), 4 => f([13, 0, 0], [16; 3]), _ => f([0; 3], [3, 16, 16]) },
            Forma::Porta => match lado_porta(e, olha([0, if m & 8 != 0 { -1 } else { 1 }, 0])) & 3 { 0 => f([0; 3], [3, 16, 16]), 1 => f([0; 3], [16, 16, 3]), 2 => f([13, 0, 0], [16; 3]), _ => f([0, 0, 13], [16; 3]) },
            Forma::Alcapao => if m & 4 != 0 { match m & 3 { 0 => f([0, 0, 13], [16; 3]), 1 => f([0; 3], [16, 16, 3]), 2 => f([13, 0, 0], [16; 3]), _ => f([0; 3], [3, 16, 16]) } } else if m & 8 != 0 { f([0, 13, 0], [16; 3]) } else { f([0; 3], [16, 3, 16]) },
            Forma::Espeto if pontudo(id(e)) => { let k = (m & 7).min(4) as usize; let l = [5u8, 4, 3, 2, 5][k]; let (a, b) = match (k, m & 8 != 0) { (0, true) => (0, 11), (0, false) => (5, 16), _ => (0, 16) }; f([l, a, l], [16 - l, b, 16 - l]); }
            Forma::Espeto => { let (l, h) = match id(e) { 898 => (4u8, 3u8), 899 => (3, 4), 543 => (3, 5), 556 => (3, 12), _ => (3, 7) }; let d = aponta(e); let i = [1, 1, 2, 2, 0, 0][d]; let (mut a, mut b) = ([l; 3], [16 - l; 3]); if d & 1 != 0 { a[i] = 0; b[i] = h; } else { a[i] = 16 - h; b[i] = 16; } f(a, b); }
            Forma::Azaleia => { f([0, 8, 0], [16; 3]); f([6, 0, 6], [10, 8, 10]); } Forma::Esporo => f([2, 13, 2], [14, 16, 14]), Forma::Gota => f([0, 11, 0], [16, 15, 16]),
            Forma::Tapete | Forma::Fio => f([0; 3], [16, 1, 16]), Forma::Rele => f([0; 3], [16, 2, 16]), Forma::Placa => f([1, 0, 1], [15, 1, 15]), Forma::Trilho => f([0; 3], [16, if (2..6).contains(&if id(e) == 66 { m } else { m & 7 }) { 8 } else { 2 }, 16]), Forma::Linha => f([0, 1, 0], [16, 3, 16]),
            Forma::Funil => { f([0, 10, 0], [16; 3]); f([4, 4, 4], [12, 10, 12]); if m & 7 < 2 { f([6, 0, 6], [10, 4, 10]); } } Forma::Caldeirao => { f([0; 3], [16, 5, 16]); f([0; 3], [2, 16, 16]); f([14, 0, 0], [16; 3]); f([0; 3], [16, 16, 2]); f([0, 0, 14], [16; 3]); }
            Forma::Leque => f([2, 0, 2], [14, 4, 14]), Forma::Pepino => match id(e) { 743 => f([6, 0, 6], [10, 6, 10]), 755 => f([3, 0, 3], [13, 6, 13]), 756 => f([2, 0, 2], [14, 6, 14]), _ => f([2, 0, 2], [14, 7, 14]) },
            Forma::Bolo => f([1 + 2 * (m & 7).min(6) as u8, 0, 1], [15, 8, 15]), Forma::Sensor => f([0; 3], [16, 6, 16]), Forma::Moldura => f([0; 3], [16, 13, 16]), Forma::Vaso => f([5, 0, 5], [11, 6, 11]), Forma::Fogueira => f([0; 3], [16, 7, 16]), Forma::Encanta => f([0; 3], [16, 12, 16]), Forma::Ovo => f([1, 0, 1], [15, 16, 15]),
            Forma::Lampiao => if m & 1 != 0 { f([5, 1, 5], [11, 10, 11]) } else { f([5, 0, 5], [11, 9, 11]) },
            Forma::Vinha => { if m & 1 != 0 { f([0, 0, 15], [16; 3]); } if m & 2 != 0 { f([0; 3], [1, 16, 16]); } if m & 4 != 0 { f([0; 3], [16, 16, 1]); } if m & 8 != 0 { f([15, 0, 0], [16; 3]); } if m & 15 == 0 { f([0, 15, 0], [16; 3]); } }
            _ => {}
        }
    }
    /// Desenho de tudo que não é cubo, planta, líquido ou tocha. As partes sem `cor` própria usam branco.
    pub fn modelo(&self, e: Estado, olha: Olha) -> Vec<Quad> {
        let (b, m) = (self.de(e), meta(e)); let mut q = Monta { q: Vec::new(), g: (0, 0) }; let t6: [u16; 6] = core::array::from_fn(|f| self.textura(e, f)); let t = t6[2]; let k = m & 7; let k6 = k.min(5) as usize;
        match b.forma {
            Forma::Cerca => { let v = liga(self, e, olha); q.cx([6.0, 0.0, 6.0], [10.0, 16.0, 10.0], t6); for (i, v) in v.into_iter().enumerate() { if v { for h in [6.0, 12.0] { let (a, z) = match i { 0 => ([7.0, h, 0.0], [9.0, h + 3.0, 6.0]), 1 => ([7.0, h, 10.0], [9.0, h + 3.0, 16.0]), 2 => ([0.0, h, 7.0], [6.0, h + 3.0, 9.0]), _ => ([10.0, h, 7.0], [16.0, h + 3.0, 9.0]) }; q.cx(a, z, t6); } } } }
            Forma::Muro => { let v = liga(self, e, olha); let reto = (v == [true, true, false, false] || v == [false, false, true, true]) && olha([0, 1, 0]) == 0; if !reto { q.cx([4.0, 0.0, 4.0], [12.0, 16.0, 12.0], t6); } let h = if reto { 13.0 } else { 14.0 }; let c = if reto { 8.0 } else { 4.0 }; for (i, v) in v.into_iter().enumerate() { if v { let (a, z) = match i { 0 => ([5.0, 0.0, 0.0], [11.0, h, c]), 1 => ([5.0, 0.0, 16.0 - c], [11.0, h, 16.0]), 2 => ([0.0, 0.0, 5.0], [c, h, 11.0]), _ => ([16.0 - c, 0.0, 5.0], [16.0, h, 11.0]) }; q.cx(a, z, t6); } } }
            Forma::Painel => {
                let v = liga(self, e, olha); let so = v == [false; 4]; let topo = if id(e) == 102 { tex::PAINEL_TOPO } else { t };
                if id(e) == 101 { if so || !(v[0] || v[1]) && v[2] != v[3] { q.folha([8.0, 0.0, 7.0], [8.0, 16.0, 9.0], 0, t, [7.0, 0.0, 9.0, 16.0], None, !0); } if so || !(v[2] || v[3]) && v[0] != v[1] { q.folha([7.0, 0.0, 8.0], [9.0, 16.0, 8.0], 2, t, [7.0, 0.0, 9.0, 16.0], None, !0); } for (i, v) in v.into_iter().enumerate() { if v { match i { 0 => q.folha([8.0, 0.0, 0.0], [8.0, 16.0, 8.0], 0, t, [0.0, 0.0, 8.0, 16.0], None, !0), 1 => q.folha([8.0, 0.0, 8.0], [8.0, 16.0, 16.0], 0, t, [8.0, 0.0, 16.0, 16.0], None, !0), 2 => q.folha([0.0, 0.0, 8.0], [8.0, 16.0, 8.0], 2, t, [0.0, 0.0, 8.0, 16.0], None, !0), _ => q.folha([8.0, 0.0, 8.0], [16.0, 16.0, 8.0], 2, t, [8.0, 0.0, 16.0, 16.0], None, !0) } } } }
                else { let c = [topo, topo, t, t, t, t]; let mut poste = [topo, topo, topo, topo, topo, topo]; for i in 0..4 { if v[i] { poste[i + 2] = NENHUMA; } } q.cx([7.0, 0.0, 7.0], [9.0, 16.0, 9.0], poste); for (i, v) in v.into_iter().enumerate() { if v { let (a, z) = match i { 0 => ([7.0, 0.0, 0.0], [9.0, 16.0, 7.0]), 1 => ([7.0, 0.0, 9.0], [9.0, 16.0, 16.0]), 2 => ([0.0, 0.0, 7.0], [7.0, 16.0, 9.0]), _ => ([9.0, 0.0, 7.0], [16.0, 16.0, 9.0]) }; let mut c = c; c[2 + (i ^ 1)] = NENHUMA; if r_igual(olha(DIR[i + 2]), e) { c[2 + i] = NENHUMA; } else { c[2 + i] = topo; } q.cx(a, z, c); } } }
            }
            Forma::Portao => { q.g = (0, (m & 3) as u8); q.cx([0.0, 5.0, 7.0], [2.0, 16.0, 9.0], t6); q.cx([14.0, 5.0, 7.0], [16.0, 16.0, 9.0], t6); if m & 4 == 0 { q.cx([6.0, 6.0, 7.0], [10.0, 15.0, 9.0], t6); for h in [6.0, 12.0] { q.cx([2.0, h, 7.0], [6.0, h + 3.0, 9.0], t6); q.cx([10.0, h, 7.0], [14.0, h + 3.0, 9.0], t6); } } else { for x in [0.0, 14.0] { q.cx([x, 6.0, 13.0], [x + 2.0, 15.0, 15.0], t6); for h in [6.0, 12.0] { q.cx([x, h, 9.0], [x + 2.0, h + 3.0, 13.0], t6); } } } }
            Forma::Botao => { q.g = preso(m); q.cx([5.0, 0.0, 6.0], [11.0, if m & 8 != 0 { 1.0 } else { 2.0 }, 10.0], t6); }
            Forma::Placa => q.cx([1.0, 0.0, 1.0], [15.0, if m != 0 { 0.5 } else { 1.0 }, 15.0], t6), Forma::Tapete => q.cx([0.0; 3], [16.0, 1.0, 16.0], t6),
            Forma::Alavanca => { q.g = preso(m); if matches!(k, 6 | 0) { q.g.1 = 1; } q.cx([5.0, 0.0, 4.0], [11.0, 3.0, 12.0], [tex::PEDREGULHO; 6]); q.pino([7.0, 1.0, 7.0], [9.0, 11.0, 9.0], t, [7.0, 6.0, 9.0, 16.0], [7.0, 6.0, 9.0, 8.0], Some((0, if m & 8 != 0 { 45.0 } else { -45.0 }, [8.0, 1.0, 8.0]))); }
            Forma::Fio => {
                let v = liga_fio(self, olha); let c = cor_fio(m); let n = v.iter().filter(|v| **v > 0).count(); let y = 0.25; let p = |q: &mut Monta, a: [f32; 2], b: [f32; 2], t, uv| q.face([a[0], y, a[1]], [b[0], y, b[1]], 1, t, uv, None, c);
                if n > 0 && v[2] == 0 && v[3] == 0 { q.g = (0, 1); p(&mut q, [0.0, 0.0], [16.0, 16.0], tex::FIO_LINHA, T); q.g = (0, 0); } else if n > 0 && v[0] == 0 && v[1] == 0 { p(&mut q, [0.0, 0.0], [16.0, 16.0], tex::FIO_LINHA, T); }
                else { let a = if v[2] > 0 || n == 0 { 0.0 } else { 5.0 }; let b = if v[3] > 0 || n == 0 { 16.0 } else { 11.0 }; let i = if v[0] > 0 || n == 0 { 0.0 } else { 5.0 }; let j = if v[1] > 0 || n == 0 { 16.0 } else { 11.0 }; p(&mut q, [a, i], [b, j], tex::FIO_CRUZ, [a, i, b, j]); }
                for (i, v) in v.into_iter().enumerate() { if v == 2 { q.g = (0, [0, 2, 3, 1][i]); q.face([0.0, 0.0, 0.25], [16.0, 16.0, 0.25], 3, tex::FIO_LINHA, T, None, c); let n = q.q.len() - 1; q.q[n].uv.rotate_left(1); } } q.g = (0, 0);
            }
            Forma::Rele => {
                q.g = (0, (m & 3) as u8); q.cx([0.0; 3], [16.0, 2.0, 16.0], [tex::LAJE_TOPO, t6[1], tex::LAJE_TOPO, tex::LAJE_TOPO, tex::LAJE_TOPO, tex::LAJE_TOPO]); let on = matches!(id(e), 94 | 150) || id(e) == 149 && m & 8 != 0; let tc = |on| if on { tex::TOCHA_REDSTONE } else { tex::TOCHA_APAGADA };
                let mut p = |x: f32, z: f32, h: f32, on: bool| q.pino([x, 2.0, z], [x + 2.0, 2.0 + h, z + 2.0], tc(on), [7.0, 6.0, 9.0, 6.0 + h], [7.0, 6.0, 9.0, 8.0], None);
                if id(e) < 100 { p(7.0, 2.0, 5.0, on); p(7.0, 6.0 + 2.0 * f32::from(m >> 2), 5.0, on); } else { p(4.0, 11.0, 5.0, on); p(10.0, 11.0, 5.0, on); p(7.0, 2.0, 3.0, m & 4 != 0); }
            }
            Forma::Trilho => { let mm = if id(e) == 66 { m } else { k }; let sobe = (2..6).contains(&mm); q.g = (0, match mm { 1 => 1, 2 => 1, 3 => 3, 5 => 2, 7 => 1, 8 => 2, 9 => 3, _ => 0 }); q.folha([0.0, 1.0, 0.0], [16.0, 1.0, 16.0], 1, t, T, None, !0); if sobe { let g = q.g; for a in &mut q.q { for v in &mut a.v { let c = gira((0, (4 - g.1) % 4), *v); v[1] = if c[2] < 8.0 { 16.0 } else { 0.8 }; } } } }
            Forma::Pistao => { q.g = DE_CIMA[k6]; let l = [t6[2]; 4]; if m & 8 != 0 { q.cx([0.0; 3], [16.0, 12.0, 16.0], [tex::PISTAO_BASE, tex::PISTAO_DENTRO, l[0], l[0], l[0], l[0]]); haste_pistao(&mut q, 12.0, 16.0); } else { q.cx([0.0; 3], [16.0; 3], [tex::PISTAO_BASE, if id(e) == 29 { tex::PISTAO_GRUDE } else { tex::PISTAO_TOPO }, l[0], l[0], l[0], l[0]]); } }
            Forma::Cabeca => { q.g = DE_CIMA[k6]; let l = tex::PISTAO_LADO; q.cx([0.0, 12.0, 0.0], [16.0; 3], [tex::PISTAO_TOPO, if m & 8 != 0 { tex::PISTAO_GRUDE } else { tex::PISTAO_TOPO }, l, l, l, l]); haste_pistao(&mut q, 0.0, 12.0); }
            Forma::Funil => { let (o, d) = (tex::FUNIL_FORA, tex::FUNIL_DENTRO); let c = [o, tex::FUNIL_TOPO, o, o, o, o]; q.cx([0.0, 10.0, 0.0], [16.0, 11.0, 16.0], [o, d, o, o, o, o]); q.cx([0.0, 11.0, 0.0], [2.0, 16.0, 16.0], c); q.cx([14.0, 11.0, 0.0], [16.0; 3], c); q.cx([2.0, 11.0, 0.0], [14.0, 16.0, 2.0], c); q.cx([2.0, 11.0, 14.0], [14.0, 16.0, 16.0], c); q.cx([4.0, 4.0, 4.0], [12.0, 10.0, 12.0], [o; 6]); match k { 2..=5 => { q.g = DO_NORTE[k as usize]; q.cx([6.0, 4.0, 0.0], [10.0, 8.0, 4.0], [o; 6]); } _ => q.cx([6.0, 0.0, 6.0], [10.0, 4.0, 10.0], [o; 6]) } }
            Forma::Caldeirao => { let (l, tp, d) = (t6[2], t6[1], t6[0]); let c = [d, tp, l, l, l, l]; q.cx([0.0, 3.0, 0.0], [2.0, 16.0, 16.0], c); q.cx([14.0, 3.0, 0.0], [16.0; 3], c); q.cx([2.0, 3.0, 0.0], [14.0, 16.0, 2.0], c); q.cx([2.0, 3.0, 14.0], [14.0, 16.0, 16.0], c); q.cx([2.0, 3.0, 2.0], [14.0, 4.0, 14.0], [d; 6]); for (x, z) in [(0.0, 0.0), (12.0, 0.0), (0.0, 12.0), (12.0, 12.0)] { q.cx([x, 0.0, z], [x + 4.0, 3.0, z + 4.0], c); } if m & 3 > 0 { let y = 6.0 + 3.0 * f32::from(m & 3); q.face([2.0, y, 2.0], [14.0, y, 14.0], 1, tex::AGUA, [2.0, 2.0, 14.0, 14.0], None, 0xFF3F_76E4); } }
            Forma::Bolo => { let x = 1.0 + 2.0 * f32::from(k.min(6)); q.cx([x, 0.0, 1.0], [15.0, 8.0, 15.0], [t6[0], t6[1], t, t, if k > 0 { tex::BOLO_DENTRO } else { t }, t]); }
            Forma::Azaleia => { q.cruz(t6[0], 0.0, 16.0); q.folha([0.0, 15.98, 0.0], [16.0, 15.98, 16.0], 1, t6[1], T, None, !0); for (i, p) in [(2usize, 0.02), (2, 15.98), (0, 0.02), (0, 15.98)] { let (mut a, mut b) = ([0.0, 5.0, 0.0], [16.0; 3]); a[i] = p; b[i] = p; q.folha(a, b, i, t, [0.0, 0.0, 16.0, 11.0], None, !0); } }
            Forma::Esporo => { q.folha([1.0, 15.9, 1.0], [15.0, 15.9, 15.0], 1, t6[0], [1.0, 1.0, 15.0, 15.0], None, !0); for n in 0..4u8 { q.g = (0, n); q.folha([0.0, 15.7, -8.0], [16.0, 15.7, 8.0], 1, t, T, Some((0, -22.5, [8.0, 16.0, 8.0])), !0); } }
            Forma::Gota => { q.g = (0, k6 as u8 & 3); q.cruz(t6[0], 0.0, 15.0); q.folha([0.0, 15.0, 0.0], [16.0, 15.0, 16.0], 1, t6[1], T, None, !0); for (i, p) in [(2usize, 0.02), (0, 0.02), (0, 15.98)] { let (mut a, mut b) = ([0.0, 11.0, 0.0], [16.0, 15.0, 16.0]); a[i] = p; b[i] = p; q.folha(a, b, i, t, [0.0, 0.0, 16.0, 4.0], None, !0); } }
            Forma::Vinha => { let c = if id(e) == 106 { 0xFF48_B518 } else { !0 }; if m & 1 != 0 { q.folha([0.0, 0.0, 15.2], [16.0, 16.0, 15.2], 2, t, T, None, c); } if m & 2 != 0 { q.folha([0.8, 0.0, 0.0], [0.8, 16.0, 16.0], 0, t, T, None, c); } if m & 4 != 0 { q.folha([0.0, 0.0, 0.8], [16.0, 16.0, 0.8], 2, t, T, None, c); } if m & 8 != 0 { q.folha([15.2, 0.0, 0.0], [15.2, 16.0, 16.0], 0, t, T, None, c); } if m & 15 == 0 { q.folha([0.0, 15.2, 0.0], [16.0, 15.2, 16.0], 1, t, T, None, c); } }
            Forma::Lampiao => { let y = f32::from(m & 1); q.pino([5.0, y, 5.0], [11.0, y + 7.0, 11.0], t, [0.0, 2.0, 6.0, 9.0], [0.0, 9.0, 6.0, 15.0], None); q.pino([6.0, y + 7.0, 6.0], [10.0, y + 9.0, 10.0], t, [1.0, 0.0, 5.0, 2.0], [1.0, 10.0, 5.0, 14.0], None); let y0 = y + 9.0; let y1 = if y > 0.0 { 16.0 } else { 11.0 }; let v = [11.0, 1.0, 14.0, 1.0 + (y1 - y0).min(5.0)]; q.folha([6.5, y0, 8.0], [9.5, y1, 8.0], 2, t, v, Some((1, 45.0, [8.0; 3])), !0); q.folha([8.0, y0, 6.5], [8.0, y1, 9.5], 0, t, v, Some((1, 45.0, [8.0; 3])), !0); }
            Forma::Corrente => { q.g = match m >> 2 { 1 => (1, 1), 2 => (1, 0), _ => (0, 0) }; let o = Some((1, 45.0, [8.0; 3])); q.folha([6.5, 0.0, 8.0], [9.5, 16.0, 8.0], 2, t, [0.0, 0.0, 3.0, 16.0], o, !0); q.folha([8.0, 0.0, 6.5], [8.0, 16.0, 9.5], 0, t, [3.0, 0.0, 6.0, 16.0], o, !0); }
            Forma::Gancho => { q.g = (0, [2, 3, 0, 1][(m & 3) as usize]); let on = m & 8 != 0; q.cx([6.0, 1.0, 14.0], [10.0, 9.0, 16.0], [tex::TABUAS_CARVALHO; 6]); q.pino([7.4, 5.2, 10.0], [8.8, 6.8, 14.0], t, [7.0, 9.0, 9.0, 11.0], [7.0, 9.0, 9.0, 14.0], Some((0, if on { 45.0 } else if m & 4 != 0 { 20.0 } else { -45.0 }, [8.0, 6.0, 14.0]))); q.pino([6.2, 4.2, 6.7], [9.8, 5.0, 10.3], t, [5.0, 3.0, 11.0, 4.0], [5.0, 3.0, 11.0, 9.0], None); }
            Forma::Linha => { let v: [bool; 4] = core::array::from_fn(|i| { let v = olha(DIR[i + 2]); id(v) == id(e) || id(v) == 131 && [3, 4, 2, 5][(meta(v) & 3) as usize] == (i + 2) ^ 1 }); let n = v.iter().filter(|v| **v).count(); for (i, v) in v.into_iter().enumerate() { if v || n == 0 && i < 2 || n == 1 { let on = v || n == 0 || [1, 0, 3, 2][i] == [0, 1, 2, 3].into_iter().find(|j| liga_linha(e, olha, *j)).unwrap_or(9); if !on { continue; } q.g = (0, [0, 2, 3, 1][i]); q.folha([7.75, 1.5, 0.0], [8.25, 1.5, 8.0], 1, t, [0.0, 0.0, 16.0, 2.0], None, !0); let n = q.q.len(); for a in &mut q.q[n - 2..] { a.uv.rotate_left(1); } } } }
            Forma::Sensor => q.cx([0.0; 3], [16.0, 6.0, 16.0], if id(e) == 178 { [t6[0], tex::SENSOR_TOPO, t, t, t, t] } else { t6 }),
            Forma::Bigorna => { q.g = (0, (m & 3) as u8); let (l, c) = ([t; 6], [t, t6[1], t, t, t, t]); q.cx([2.0, 0.0, 2.0], [14.0, 4.0, 14.0], l); q.cx([4.0, 4.0, 3.0], [12.0, 5.0, 13.0], l); q.cx([6.0, 5.0, 4.0], [10.0, 10.0, 12.0], l); q.cx([3.0, 10.0, 0.0], [13.0, 16.0, 16.0], c); }
            Forma::Moldura => { q.cx([0.0; 3], [16.0, 13.0, 16.0], t6); if m & 4 != 0 { q.cx([4.0, 13.0, 4.0], [12.0, 16.0, 12.0], [tex::PRISMARINHO_ESCURO; 6]); } }
            Forma::Vaso => { q.cx([5.0, 0.0, 5.0], [11.0, 6.0, 6.0], t6); q.cx([5.0, 0.0, 10.0], [11.0, 6.0, 11.0], t6); q.cx([5.0, 0.0, 6.0], [6.0, 6.0, 10.0], t6); q.cx([10.0, 0.0, 6.0], [11.0, 6.0, 10.0], t6); q.cx([6.0, 0.0, 6.0], [10.0, 4.0, 10.0], [tex::TERRA; 6]); if m > 0 { let s = VASO[m as usize]; let (x, c) = (self.textura(s, 2), crate::modelo::tinta(self, s, 2)); if id(s) == CACTO { q.cx([6.0, 4.0, 6.0], [10.0, 16.0, 10.0], [x; 6]); } else { let o = Some((1, 45.0, [8.0; 3])); q.folha([2.6, 4.0, 8.0], [13.4, 16.0, 8.0], 2, x, T, o, c); q.folha([8.0, 4.0, 2.6], [8.0, 16.0, 13.4], 0, x, T, o, c); } } }
            Forma::Fogueira => { let (l, a) = (tex::FOGUEIRA_LENHA, tex::FOGUEIRA_ACESA); let lado = |q: &mut Monta, p: [f32; 3], z: [f32; 3], t: [u16; 6], x: bool| for f in 0..6 { let ponta = if x { f > 3 } else { f == 2 || f == 3 }; let uv = if ponta { [0.0, 4.0, 4.0, 8.0] } else { [0.0, 0.0, 16.0, 4.0] }; q.face(p, z, f, t[f], uv, None, !0); if !x && f < 2 { let n = q.q.len() - 1; q.q[n].uv.rotate_left(1); } };
                lado(&mut q, [1.0, 0.0, 0.0], [5.0, 4.0, 16.0], [l, l, l, l, l, a], false); lado(&mut q, [11.0, 0.0, 0.0], [15.0, 4.0, 16.0], [l, l, l, l, a, l], false); lado(&mut q, [0.0, 3.0, 11.0], [16.0, 7.0, 15.0], [a, l, a, l, l, l], true); lado(&mut q, [0.0, 3.0, 1.0], [16.0, 7.0, 5.0], [a, l, l, a, l, l], true); q.cx([5.0, 0.0, 0.0], [11.0, 1.0, 16.0], [NENHUMA, a, NENHUMA, NENHUMA, NENHUMA, NENHUMA]);
                let o = Some((1, 45.0, [8.0; 3])); q.folha([0.8, 1.0, 8.0], [15.2, 16.0, 8.0], 2, tex::FOGUEIRA_FOGO, T, o, !0); q.folha([8.0, 1.0, 0.8], [8.0, 16.0, 15.2], 0, tex::FOGUEIRA_FOGO, T, o, !0); }
            Forma::Haste => { q.g = DE_CIMA[k6]; q.pino([6.0, 0.0, 6.0], [10.0, 1.0, 10.0], t, [2.0, 6.0, 6.0, 7.0], [2.0, 2.0, 6.0, 6.0], None); q.pino([7.0, 1.0, 7.0], [9.0, 16.0, 9.0], t, [0.0, 0.0, 2.0, 15.0], [2.0, 0.0, 4.0, 2.0], None); }
            Forma::Encanta => q.cx([0.0; 3], [16.0, 12.0, 16.0], t6), Forma::Farol => { q.cx([2.0, 0.1, 2.0], [14.0, 3.0, 14.0], [t6[0]; 6]); q.cx([3.0, 3.0, 3.0], [13.0, 14.0, 13.0], [t6[1]; 6]); q.cx([0.0; 3], [16.0; 3], [t6[2]; 6]); }
            // quatro folhas que saem do meio, inclinadas 22,5 graus; a base do desenho fica no centro
            Forma::Leque => for (eixo, d) in [(0usize, 1.0f32), (0, -1.0), (2, 1.0), (2, -1.0)] {
                let (a, b) = if d > 0.0 { (8.0, 24.0) } else { (-8.0, 8.0) }; let mut p = [0.0; 3]; let mut w = [16.0, 0.0, 16.0]; p[eixo] = a; w[eixo] = b; let (g, o) = if eixo == 0 { (2, 22.5 * d) } else { (0, -22.5 * d) }; q.folha(p, w, 1, t, T, Some((g, o, [8.0, 0.0, 8.0])), !0);
                let n = q.q.len(); for a in &mut q.q[n - 2..] { for k in 0..4 { let l = (a.v[k][eixo] - 8.0).abs() / libm::cosf(0.392_699_08); a.uv[k] = [a.v[k][2 - eixo], 16.0 - l]; } }
            },
            Forma::Pepino => {
                const P: [&[[f32; 3]]; 4] = [&[[6.0, 6.0, 6.0]], &[[3.0, 6.0, 3.0], [8.0, 4.0, 8.0]], &[[6.0, 6.0, 9.0], [2.0, 4.0, 2.0], [8.0, 6.0, 4.0]], &[[2.0, 6.0, 2.0], [9.0, 4.0, 10.0], [9.0, 6.0, 2.0], [2.0, 7.0, 8.0]]];
                for [x, h, z] in P[PEPINOS.iter().position(|p| *p == id(e)).unwrap_or(0)] { let (x, h, z) = (*x, *h, *z); let (a, b) = ([x, 0.0, z], [x + 4.0, h, z + 4.0]); for (f, u) in [[8.0, 1.0, 12.0], [4.0, 1.0, 8.0], [4.0, 5.0, 8.0], [0.0, 5.0, 4.0], [8.0, 5.0, 12.0], [12.0, 5.0, 16.0]].into_iter().enumerate() { q.face(a, b, f, t, [u[0], u[1], u[2], if f < 2 { 5.0 } else { 5.0 + h }], None, !0); }
                    q.face([x, h - 0.05, z], [x + 4.0, h - 0.05, z + 4.0], 1, t, [8.0, 1.0, 12.0, 5.0], None, !0); let (cx, cz) = (x + 2.0, z + 2.0); let (y0, y1) = (h - 0.8, h + 2.7); let g = Some((1, 45.0, [cx, 0.0, cz])); q.folha([cx - 0.5, y0, cz], [cx + 0.5, y1, cz], 2, t, [1.0, 0.0, 3.0, 5.0], g, !0); q.folha([cx, y0, cz - 0.5], [cx, y1, cz + 0.5], 0, t, [13.0, 0.0, 15.0, 5.0], g, !0); }
            }
            Forma::Ovo => for (r, y0, y1) in [(2.0, 15.0, 16.0), (3.0, 13.0, 15.0), (5.0, 11.0, 13.0), (6.0, 8.0, 11.0), (7.0, 3.0, 8.0), (6.0, 1.0, 3.0), (5.0, 0.0, 1.0)] { q.cx([8.0 - r, y0, 8.0 - r], [8.0 + r, y1, 8.0 + r], [t; 6]); },
            Forma::Cama => { let c = m & 8 != 0; let i = if c { 3 } else { 0 }; let p = |n: u16| t6[1] + n; q.g = (0, [1, 2, 3, 0][(m & 3) as usize]); q.face([0.0, 3.0, 0.0], [16.0, 9.0, 16.0], 0, tex::TABUAS_CARVALHO, T, None, !0); let (tp, fim, lado) = (p(i), p(1 + i), p(2 + i)); q.face([0.0; 3], [16.0, 9.0, 16.0], 1, tp, T, None, !0); q.face([0.0; 3], [16.0, 9.0, 16.0], 3, lado, [0.0, 7.0, 16.0, 16.0], None, !0); q.face([0.0; 3], [16.0, 9.0, 16.0], 2, lado, [16.0, 7.0, 0.0, 16.0], None, !0); q.face([0.0; 3], [16.0, 9.0, 16.0], if c { 5 } else { 4 }, fim, [0.0, 7.0, 16.0, 16.0], None, !0); }
            Forma::Alcapao => self.caixas(e, olha, &mut |a, z| { let (a, z) = (a.map(f32::from), z.map(f32::from)); for f in 0..6 { let ax = [1, 1, 2, 2, 0, 0][f]; let uv = if z[ax] - a[ax] > 3.5 { let u = auto(f, a, z); if u[2] - u[0] < 3.5 { [0.0, u[1], 3.0, u[3]] } else { [u[0], 0.0, u[2], 3.0] } } else { T }; q.face(a, z, f, t, uv, None, !0); } }),
            Forma::Fogo => { for (n, x) in [(tex::FOGO, 0.0f32), (tex::FOGO_1, 1.0)] { let _ = x; let s = n == tex::FOGO; for (e, z, a) in [(2, 8.8, -22.5), (2, 7.2, 22.5), (0, 8.8, 22.5), (0, 7.2, -22.5)] { if (e == 2) != s { continue; } let o = Some((if e == 2 { 0 } else { 2 }, if e == 2 { -a } else { -a }, [8.0, 8.0, 8.0])); if e == 2 { q.folha([0.0, 0.0, z], [16.0, 22.4, z], 2, n, T, o, !0); } else { q.folha([z, 0.0, 0.0], [z, 22.4, 16.0], 0, n, T, o, !0); } } }
                q.folha([0.0, 0.0, 0.1], [16.0, 22.4, 0.1], 2, tex::FOGO, T, None, !0); q.folha([0.0, 0.0, 15.9], [16.0, 22.4, 15.9], 2, tex::FOGO, T, None, !0); q.folha([0.1, 0.0, 0.0], [0.1, 22.4, 16.0], 0, tex::FOGO_1, T, None, !0); q.folha([15.9, 0.0, 0.0], [15.9, 22.4, 16.0], 0, tex::FOGO_1, T, None, !0); }
            Forma::Movendo => {}
            _ => { self.caixas(e, olha, &mut |a, z| q.cx(a.map(f32::from), z.map(f32::from), t6)); if let Some((a, z)) = self.trava(e) { q.cx(a.map(f32::from), z.map(f32::from), [tex::BAU_TRAVA; 6]); } }
        } q.q
    }
}
fn r_igual(a: Estado, b: Estado) -> bool { id(a) == id(b) }
fn liga_linha(e: Estado, olha: Olha, i: usize) -> bool { let v = olha(DIR[i + 2]); id(v) == id(e) || id(v) == 131 && [3, 4, 2, 5][(meta(v) & 3) as usize] == (i + 2) ^ 1 }
fn haste_pistao(q: &mut Monta, y0: f32, y1: f32) { for f in 2..6 { q.face([6.0, y0, 6.0], [10.0, y1, 10.0], f, tex::PISTAO_LADO, [0.0, 0.0, y1 - y0, 4.0], None, !0); let n = q.q.len() - 1; q.q[n].uv = { let u = q.q[n].uv; [u[1], u[2], u[3], u[0]] }; } }
/// O que está plantado no vaso, pela variante da 1.7.
pub const VASO: [Estado; 16] = [0, e(FLOR, 0), e(DENTE, 0), e(MUDA, 0), e(MUDA, 1), e(MUDA, 2), e(MUDA, 3), e(COG_VERMELHO, 0), e(COG_MARROM, 0), e(CACTO, 0), e(ARBUSTO, 0), e(CAPIM, 2), e(MUDA, 4), e(MUDA, 5), e(FLOR, 1), e(FLOR, 2)];
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn cama_tem_pes_e_cabeceira() {
        let r = Registro::novo(); for b in [CAMA, CAMAS, CAMAS + 15] { let base = r.de(e(b, 0)).tex[1]; let v = |m: u16| r.modelo(e(b, m), &|_| 0).into_iter().map(|q| q.t).collect::<Vec<_>>(); for m in 0..4 { let (pes, cab) = (v(m), v(m | 8)); assert!((0..3).all(|i| pes.contains(&(base + i)) && !pes.contains(&(base + 3 + i))), "{b} {m}"); assert!((3..6).all(|i| cab.contains(&(base + i)) && !cab.contains(&(base + i - 3))), "{b} {m}"); } }
    }
    #[test]
    fn giros_como_no_java() {
        assert_eq!((0..6).map(|i| gira_face(DO_NORTE[i], 2)).collect::<Vec<_>>(), [0, 1, 2, 3, 4, 5]); assert_eq!((0..6).map(|i| gira_face(DE_CIMA[i], 1)).collect::<Vec<_>>(), [0, 1, 2, 3, 4, 5]); assert_eq!(cubo_girado((0, 0), 2), (2, crate::cena::UV));
        let r = Registro::novo(); for i in 0..6u16 { let q = r.modelo(e(33, i), SO); let c = q.iter().find(|q| q.t == tex::PISTAO_TOPO).unwrap(); assert_eq!(c.f, i as usize); }
    }
    #[test]
    fn faces_viradas_para_fora() {
        // o lado visível de cada quadrado aponta para a face que ele declara
        let r = Registro::novo(); for b in 1..r.blocos.len() as u16 { for v in 0..16 { for q in r.modelo(e(b, v), SO) { let a: [f32; 3] = core::array::from_fn(|i| q.v[1][i] - q.v[0][i]); let c: [f32; 3] = core::array::from_fn(|i| q.v[2][i] - q.v[1][i]); let n = [a[1] * c[2] - a[2] * c[1], a[2] * c[0] - a[0] * c[2], a[0] * c[1] - a[1] * c[0]]; let p: f32 = (0..3).map(|i| n[i] * DIR[q.f][i] as f32).sum(); assert!(p > 0.0, "{b}:{v} {q:?}"); } } }
    }
    #[test]
    fn ligacoes() {
        let r = Registro::novo(); let olha = |d: [i32; 3]| match d { [0, 0, -1] => e(CERCA, 0), [1, 0, 0] => e(PEDRA, 0), _ => 0 }; assert_eq!(liga(&r, e(CERCA, 0), &olha), [true, false, false, true]);
        let olha = |d: [i32; 3]| match d { [0, 0, -1] => e(FIO, 0), [1, 0, 0] => e(PEDRA, 0), [1, 1, 0] => e(FIO, 3), [-1, -1, 0] => e(FIO, 1), _ => 0 }; assert_eq!(liga_fio(&r, &olha), [1, 0, 1, 2]); assert_eq!(cor_fio(0), 0xFF4C_0000); assert_eq!(cor_fio(15) >> 16 & 255, 255);
        // escada para leste com outra atrás virada para o norte: canto para dentro
        let olha = |d: [i32; 3]| if d == [-1, 0, 0] { e(53, 3) } else { 0 }; let mut n = 0; r.caixas(e(53, 0), &olha, &mut |_, _| n += 1); assert_eq!(n, 3); let olha = |d: [i32; 3]| if d == [1, 0, 0] { e(53, 3) } else { 0 }; let mut v = Vec::new(); r.caixas(e(53, 0), &olha, &mut |a, b| v.push((a, b))); assert_eq!(v[1], ([8, 8, 0], [16, 16, 8]));
    }
}
