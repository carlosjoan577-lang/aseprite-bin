//! Lista de desenho do quadro. A tela é dividida em blocos de 32x32 e só os que mudaram desde o quadro anterior são refeitos.
use alloc::{string::String, vec::Vec};
pub const LARG: i32 = 1280;
pub const ALT: i32 = 720;
const BL: i32 = 32;
const NX: usize = 40;
const NY: usize = 23;
/// Largura e altura de uma letra, pequena e grande (as de `tools/fonte.py`).
pub const LETRA: [(i32, i32); 2] = [(11, 22), (20, 41)];

pub trait Tela {
    /// Nada é desenhado fora deste retângulo até a próxima chamada.
    fn recorte(&mut self, x: i32, y: i32, l: i32, a: i32);
    fn ret(&mut self, x: i32, y: i32, l: i32, a: i32, cor: u32);
    fn texto(&mut self, x: i32, y: i32, grande: bool, cor: u32, s: &str);
}
#[derive(Clone, PartialEq, Debug)]
enum Cmd { Ret, Texto(bool, String) }
struct Item { r: [i32; 4], cor: u32, cmd: Cmd }
pub struct Quadro { itens: Vec<Item>, antes: Vec<u32>, agora: Vec<u32> }
impl Default for Quadro { fn default() -> Self { Self { itens: Vec::new(), antes: alloc::vec![0; NX * NY], agora: alloc::vec![0; NX * NY] } } }

fn soma(h: u32, v: u32) -> u32 { (h.rotate_left(5) ^ v).wrapping_mul(0x9E37_79B1) }
impl Quadro {
    fn poe(&mut self, r: [i32; 4], cor: u32, cmd: Cmd) {
        let [x, y, l, a] = r;
        let (x1, y1) = ((x + l).min(LARG), (y + a).min(ALT));
        if x.max(0) >= x1 || y.max(0) >= y1 { return; }
        let mut h = [x as u32, y as u32, l as u32, a as u32, cor].into_iter().fold(1, soma);
        if let Cmd::Texto(g, s) = &cmd { h = s.bytes().fold(soma(h, 2 + u32::from(*g)), |h, b| soma(h, u32::from(b))); }
        for j in y.max(0) / BL..=(y1 - 1) / BL { for i in x.max(0) / BL..=(x1 - 1) / BL { let c = &mut self.agora[j as usize * NX + i as usize]; *c = soma(*c, h); } }
        self.itens.push(Item { r, cor, cmd });
    }
    pub fn ret(&mut self, x: i32, y: i32, l: i32, a: i32, cor: u32) { self.poe([x, y, l, a], cor, Cmd::Ret); }
    /// Devolve o x logo depois da última letra.
    pub fn texto(&mut self, x: i32, y: i32, grande: bool, cor: u32, s: &str) -> i32 {
        let (l, a) = LETRA[usize::from(grande)];
        let w = l * s.chars().count() as i32;
        self.poe([x, y, w, a], cor, Cmd::Texto(grande, s.into()));
        x + w
    }
    pub fn direita(&mut self, x: i32, y: i32, grande: bool, cor: u32, s: &str) { self.texto(x - LETRA[usize::from(grande)].0 * s.chars().count() as i32, y, grande, cor, s); }
    /// Desenha o que mudou, esvazia a lista e devolve quantos blocos foram refeitos.
    pub fn fim(&mut self, t: &mut impl Tela) -> usize {
        let mut n = 0;
        for j in 0..NY {
            let muda = |q: &Self, i: usize| q.antes[j * NX + i] != q.agora[j * NX + i];
            let mut i = 0;
            while i < NX {
                if !muda(self, i) { i += 1; continue; }
                let ini = i;
                while i < NX && muda(self, i) { i += 1; }
                n += i - ini;
                let c = [ini as i32 * BL, j as i32 * BL, (i - ini) as i32 * BL, BL];
                t.recorte(c[0], c[1], c[2], c[3]);
                for it in &self.itens {
                    let [x, y, l, a] = it.r;
                    if x >= c[0] + c[2] || y >= c[1] + BL || x + l <= c[0] || y + a <= c[1] { continue; }
                    match &it.cmd { Cmd::Ret => t.ret(x, y, l, a, it.cor), Cmd::Texto(g, s) => t.texto(x, y, *g, it.cor, s) }
                }
            }
        }
        core::mem::swap(&mut self.antes, &mut self.agora);
        self.agora.fill(0);
        self.itens.clear();
        n
    }
}

#[cfg(test)]
pub mod testes {
    use super::*;
    /// Tela de memória: cada letra vira um padrão próprio, o bastante para notar qualquer bloco esquecido.
    pub struct Mem { pub p: Vec<u32>, c: [i32; 4] }
    impl Default for Mem { fn default() -> Self { Self { p: vec![0; (LARG * ALT) as usize], c: [0; 4] } } }
    impl Tela for Mem {
        fn recorte(&mut self, x: i32, y: i32, l: i32, a: i32) { self.c = [x, y, x + l, y + a]; }
        fn ret(&mut self, x: i32, y: i32, l: i32, a: i32, cor: u32) {
            for j in y.max(self.c[1])..(y + a).min(self.c[3]).min(ALT) { for i in x.max(self.c[0])..(x + l).min(self.c[2]).min(LARG) { self.p[(j * LARG + i) as usize] = cor; } }
        }
        fn texto(&mut self, x: i32, y: i32, g: bool, cor: u32, s: &str) {
            let (l, a) = LETRA[usize::from(g)];
            for (k, c) in s.chars().enumerate() { if c != ' ' { self.ret(x + k as i32 * l + 1, y + 2, l - 2, a - 4, cor ^ c as u32); } }
        }
    }
    #[test]
    fn so_o_que_mudou_e_igual_a_tela_inteira() {
        let (mut q, mut m, mut s) = (Quadro::default(), Mem::default(), 12345u32);
        let mut r = |n: i32| { s ^= s << 13; s ^= s >> 17; s ^= s << 5; (s % n as u32) as i32 };
        let mut cena: Vec<(i32, i32, i32, i32, u32, String)> = (0..40).map(|i| (r(1300) - 20, r(740) - 20, 1 + r(300), 1 + r(200), i, String::new())).collect();
        for _ in 0..60 {
            for _ in 0..3 { let i = r(40) as usize; cena[i] = (r(1300) - 20, r(740) - 20, 1 + r(300), 1 + r(200), r(1 << 24) as u32, if r(2) == 0 { "Aç ão".into() } else { String::new() }); }
            let monta = |q: &mut Quadro| { q.ret(0, 0, LARG, ALT, 7); for (x, y, l, a, c, t) in &cena { if t.is_empty() { q.ret(*x, *y, *l, *a, *c) } else { q.texto(*x, *y, a % 2 == 0, *c, t); } } };
            monta(&mut q); q.fim(&mut m);
            let (mut q2, mut m2) = (Quadro::default(), Mem::default());
            monta(&mut q2); q2.fim(&mut m2);
            assert!(m.p == m2.p);
        }
        let monta = |q: &mut Quadro| { q.ret(0, 0, LARG, ALT, 7); };
        monta(&mut q); q.fim(&mut m); monta(&mut q);
        assert_eq!(q.fim(&mut m), 0, "quadro igual não refaz nada");
    }
}
