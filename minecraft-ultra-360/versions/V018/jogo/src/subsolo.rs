//! O que fica debaixo do chão, no esquema do Minecraft 1.18 em diante: ardósia, salões, túneis e pilares por ruído, cavernas e ravinas escavadas, lençóis de água e de lava, veios, minérios, os biomas do fundo, geodos e salas de monstros.
//! As medidas são as dos dados públicos do jogo; o código é nosso. Tudo sai da semente e da posição, e um chunk nunca lê o vizinho pronto.
use crate::{biomas::*, blocos::*, gerador::{Coluna, Gerador, MAR}, horizon::sorte::{RandomSource, XoroshiroRandom}, mundo::{Chunk, FUNDO, chave}, ruidos::Ruido};
use alloc::{collections::{BTreeMap, VecDeque}, rc::Rc, vec::Vec, vec};
use core::cell::RefCell;
/// Biomas do fundo. Dividem o mesmo espaço de números dos da superfície.
pub const EXUBERANTE: u8 = 200; pub const ESPELEOTEMAS: u8 = 201; pub const ESCURIDAO: u8 = 202; pub const ENXOFRE: u8 = 203; pub const CAVERNA_GELO: u8 = 204;
/// Abaixo daqui todo buraco é lava.
const LAVAS: i32 = -54; const SECO: i32 = -9999;
/// Pedaço oco: centro, raio de lado, raio de altura e até onde o piso é chato. Ravina quando o último número é menor que -1.
#[derive(Clone, Copy)]
struct Oco { p: [f32; 3], rh: f32, rv: f32, piso: f32 }
type Ocos = Rc<Vec<Oco>>;
pub struct Subsolo {
    queijo: Ruido, camada: Ruido, entrada: Ruido, fio: [Ruido; 2], fio_raro: Ruido, fio_grosso: Ruido, largo: Ruido, largo_muda: Ruido, largo_nivel: Ruido, largo_grosso: Ruido, aspero: Ruido, aspero_muda: Ruido, pilar: Ruido, pilar_raro: Ruido, pilar_grosso: Ruido, massa: Ruido, massa_grossa: Ruido, crista: [Ruido; 2],
    veio: Ruido, veio_lado: [Ruido; 2], veio_vao: Ruido, barreira: Ruido, cheia: Ruido, nivel: Ruido, lava: Ruido, faixa: Ruido, enxofre: Ruido, tufos: Ruido,
    /// Colunas de ruído nos cantos da grade de 4 blocos, que os chunks vizinhos repartem
    cantos: RefCell<BTreeMap<(i32, i32), Rc<Canto>>>, furos: RefCell<Option<(i32, i32, Furos)>>, escavados: RefCell<BTreeMap<(i32, i32), Ocos>>, por_chunk: RefCell<VecDeque<(i32, i32, Ocos)>>, alturas: RefCell<BTreeMap<(i32, i32), i32>>,
}
/// Vazios e túneis finos de 8 em 8 blocos, até acima do chão, e o ruído dos veios grandes.
struct Canto { vao: Vec<[f32; 2]>, veio: [f32; 15] }
/// Buracos de um chunk, um bit por bloco.
pub struct Furos { b: Vec<u32>, n: i32 }
impl Furos {
    fn novo(topo: i32) -> Self { let n = topo - FUNDO + 1; Self { b: vec![0; (n as usize * 256).div_ceil(32)], n } }
    fn marca(&mut self, x: i32, y: i32, z: i32) { let i = chave(x, y, z) as usize; self.b[i >> 5] |= 1 << (i & 31); }
}
fn liga(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
/// `v` passa de `a` a `b` e o resultado de `de` a `ate`, sem sair da faixa.
fn rampa(v: f32, a: f32, b: f32, de: f32, ate: f32) -> f32 { liga(de, ate, ((v - a) / (b - a)).clamp(0.0, 1.0)) }
fn um(r: &mut XoroshiroRandom) -> f32 { (r.next_int() as u32 >> 8) as f32 / 16_777_216.0 }
fn ate(r: &mut XoroshiroRandom, n: i32) -> i32 { ((r.next_int() as u32 >> 4) % n.max(1) as u32) as i32 }
fn grao3(x: i32, y: i32, z: i32, s: u32) -> u32 { let h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (z as u32).wrapping_mul(0x85EB_CA77) ^ (y as u32).wrapping_mul(0x27D4_EB2F).rotate_left(11) ^ s.wrapping_mul(0xC2B2_AE3D); let h = (h ^ h >> 15).wrapping_mul(0x2C1B_3C6D); let h = (h ^ h >> 12).wrapping_mul(0x297A_2D39); h ^ h >> 15 }
/// Pedra comum de qualquer profundidade, que veios e enfeites podem trocar.
fn rocha(b: Estado) -> bool { matches!(id(b), PEDRA | ARDOSIA | 510) }
fn liquido(b: Estado) -> bool { matches!(id(b), AGUA | LAVA) }
fn dentro(x: i32, z: i32) -> bool { (0..16).contains(&x) && (0..16).contains(&z) }
/// Estado de um lençol: até que altura vai, e se é lava.
#[derive(Clone, Copy, PartialEq)]
struct Lencol { ate: i32, lava: bool }
impl Lencol { fn em(self, y: i32) -> Estado { if y >= self.ate { 0 } else if self.lava { e(LAVA, 0) } else { e(AGUA, 0) } } }
impl Subsolo {
    pub fn novo(r: &mut XoroshiroRandom) -> Self {
        let mut n = |onda: f64, p: &[f32]| Ruido::simples(r, onda, p);
        Self {
            queijo: n(256.0, &[0.5, 1.0, 2.0, 1.0, 2.0, 1.0]), camada: n(256.0, &[1.0]), entrada: n(128.0, &[0.4, 0.5, 1.0]), fio: [n(128.0, &[1.0]), n(128.0, &[1.0])], fio_raro: n(2048.0, &[1.0]), fio_grosso: n(256.0, &[1.0]), largo: n(128.0, &[1.0]), largo_muda: n(2048.0, &[1.0]), largo_nivel: n(256.0, &[1.0]), largo_grosso: n(2048.0, &[1.0]), aspero: n(32.0, &[1.0]), aspero_muda: n(256.0, &[1.0]),
            pilar: n(128.0, &[1.0, 1.0]), pilar_raro: n(256.0, &[1.0]), pilar_grosso: n(256.0, &[1.0]), massa: n(256.0, &[1.0]), massa_grossa: n(256.0, &[1.0]), crista: [n(128.0, &[1.0]), n(128.0, &[1.0])], veio: n(256.0, &[1.0]), veio_lado: [n(128.0, &[1.0]), n(128.0, &[1.0])], veio_vao: n(32.0, &[1.0]), barreira: n(8.0, &[1.0]), cheia: n(128.0, &[1.0]), nivel: n(32.0, &[1.0]), lava: n(2.0, &[1.0]), faixa: n(16.0, &[1.0, 0.0, 1.0]), enxofre: n(320.0, &[1.0, 0.5]), tufos: n(18.0, &[1.0, 0.6]),
            cantos: RefCell::default(), furos: RefCell::default(), escavados: RefCell::default(), por_chunk: RefCell::default(), alturas: RefCell::default(),
        }
    }
    fn aspereza(&self, x: f64, y: f64, z: f64) -> f32 { (-0.05 - 0.05 * self.aspero_muda.em3(x, y, z)) * (self.aspero.em3(x, y, z).abs() - 0.4) }
    /// Bocas e túneis finos: a parte que também chega à superfície. Abaixo de zero é oco.
    fn bocas(&self, x: f64, y: f64, z: f64, aspero: f32) -> f32 {
        let boca = self.entrada.em3(x * 0.75, y * 0.5, z * 0.75) + 0.37 + rampa(y as f32, -10.0, 30.0, 0.3, 0.0); let v = self.fio_raro.em3(x * 2.0, y, z * 2.0); let k: f64 = if v < -0.5 { 0.75 } else if v < 0.0 { 1.0 } else if v < 0.5 { 1.5 } else { 2.0 };
        let a = self.fio[0].em3(x / k, y / k, z / k).abs() * k as f32; let g = 0.0765 + 0.0115 * self.fio_grosso.em3(x, y, z); if a - g + aspero >= boca { return boca; } boca.min(aspero + a.max(self.fio[1].em3(x / k, y / k, z / k).abs() * k as f32) - g)
    }
    /// Quanto de rocha há num ponto: negativo é oco. `falta`: blocos até a superfície. `nivel`: altura dos túneis largos nesta coluna.
    fn cheio(&self, x: f64, y: f64, z: f64, falta: f32, nivel: f32) -> f32 {
        let s = falta * 0.16; let aspero = self.aspereza(x, y, z); let boca = self.bocas(x, y, z, aspero); if s < 1.5625 { return 5.0 * boca; } let h = y as f32;
        let l = self.camada.em3(x, y * 8.0, z); let salao = 4.0 * l * l + (self.queijo.em3(x, y * 0.6667, z) + 0.27).clamp(-1.0, 1.0) + (1.5 - 0.64 * s).clamp(0.0, 0.5);
        let v = self.largo_muda.em3(x * 2.0, y, z * 2.0); let k: f64 = if v < -0.75 { 0.5 } else if v < -0.5 { 0.75 } else if v < 0.5 { 1.0 } else if v < 0.75 { 2.0 } else { 3.0 }; let t = -0.95 - 0.35 * self.largo_grosso.em3(x * 2.0, y, z * 2.0); let c = (8.0 * nivel - (h + 64.0) / 8.0 + 8.0).abs() + t;
        let largo = if c > 0.9 { 1.0 } else { (self.largo.em3(x / k, y / k, z / k).abs() * k as f32 + 0.083 * t).max(c * c * c) };
        let mut d = salao.min(boca).min(largo + aspero);
        if d < 0.4 { let g = 0.55 * self.pilar_grosso.em3(x, y, z) + 0.55; let p = (2.0 * self.pilar.em3(x * 25.0, y * 0.3, z * 25.0) - 1.0 - self.pilar_raro.em3(x, y, z)) * g * g * g; if p >= 0.03 { d = d.max(p); } }
        if h < -40.0 { liga(0.117_187_5, d, ((h + 64.0) / 24.0).clamp(0.0, 1.0)) } else { d }
    }
    /// Túneis de um bloco, finos como macarrão.
    fn macarrao(&self, x: f64, y: f64, z: f64) -> f32 { if self.massa.em3(x, y, z) < 0.0 { return 1.0; } let k = 2.6667; let a = self.crista[0].em3(x * k, y * k, z * k).abs(); -0.075 - 0.025 * self.massa_grossa.em3(x, y, z) + 1.5 * a.max(self.crista[1].em3(x * k, y * k, z * k).abs()) }
}
impl Gerador {
    /// Tudo que as cavernas e ravinas que nascem num chunk escavam, aqui ou nos vizinhos.
    fn escavado(&self, cx: i32, cz: i32) -> Ocos {
        if let Some(v) = self.sub.escavados.borrow().get(&(cx, cz)) { return v.clone(); }
        let mut v = Vec::new(); let em = |r: &mut XoroshiroRandom| (cx * 16) as f32 + ate(r, 16) as f32;
        for (sal, chance, topo) in [(31, 0.15, 180), (32, 0.07, 47)] {
            let mut r = self.sorte(cx, cz, sal); if um(&mut r) > chance { continue; } let n = ate(&mut r, 15) + 1; let n = ate(&mut r, n) + 1; let n = ate(&mut r, n);
            for _ in 0..n {
                let p = [em(&mut r), (-56 + ate(&mut r, topo + 57)) as f32, (cz * 16 + ate(&mut r, 16)) as f32]; let (h, a, piso) = (0.7 + um(&mut r) * 0.7, 0.8 + um(&mut r) * 0.5, -1.0 + um(&mut r) * 0.6); let mut tuneis = 1;
                if ate(&mut r, 4) == 0 { let raio = 1.0 + um(&mut r) * 6.0; let y = 0.1 + um(&mut r) * 0.8; v.push(Oco { p: [p[0] + 1.0, p[1], p[2]], rh: 1.5 + raio, rv: (1.5 + raio) * y, piso }); tuneis += ate(&mut r, 4); }
                for _ in 0..tuneis { let giro = um(&mut r) * core::f32::consts::TAU; let sobe = (um(&mut r) - 0.5) / 4.0; let mut g = um(&mut r) * 2.0 + um(&mut r); if ate(&mut r, 10) == 0 { g *= um(&mut r) * um(&mut r) * 3.0 + 1.0; } let n = 112 - ate(&mut r, 28); let mut s = r.fork(); tunel(&mut v, &mut s, p, [h, a, piso], g, giro, sobe, 0, n); }
            }
        }
        let mut r = self.sorte(cx, cz, 33);
        if um(&mut r) <= 0.01 {
            let mut p = [em(&mut r), (10 + ate(&mut r, 58)) as f32, (cz * 16 + ate(&mut r, 16)) as f32]; let (mut giro, mut sobe) = (um(&mut r) * core::f32::consts::TAU, (um(&mut r) - 0.5) * 0.25); let g = um(&mut r) * 2.0 + um(&mut r) * 4.0; let n = (112.0 * (0.75 + um(&mut r) * 0.25)) as i32; let (mut dg, mut ds) = (0.0, 0.0);
            for i in 0..n {
                let raio = 1.5 + libm::sinf(i as f32 * core::f32::consts::PI / n as f32) * g; let rh = raio * (0.75 + um(&mut r) * 0.25); let rv = raio * 3.0 * (0.75 + um(&mut r) * 0.25); let c = libm::cosf(sobe); p[0] += libm::cosf(giro) * c; p[1] += libm::sinf(sobe); p[2] += libm::sinf(giro) * c;
                sobe = sobe * 0.7 + ds * 0.05; giro += dg * 0.05; ds = ds * 0.8 + (um(&mut r) - um(&mut r)) * um(&mut r) * 2.0; dg = dg * 0.5 + (um(&mut r) - um(&mut r)) * um(&mut r) * 4.0; if ate(&mut r, 4) != 0 { v.push(Oco { p, rh, rv, piso: -2.0 }); }
            }
        }
        let v = Rc::new(v); let mut g = self.sub.escavados.borrow_mut(); if g.len() > 900 { g.retain(|p, _| (p.0 - cx).abs() < 14 && (p.1 - cz).abs() < 14); } g.insert((cx, cz), v.clone()); v
    }
    /// Os ocos que tocam este chunk.
    fn ocos(&self, cx: i32, cz: i32) -> Ocos {
        if let Some(v) = self.sub.por_chunk.borrow().iter().rev().find(|v| v.0 == cx && v.1 == cz) { return v.2.clone(); }
        let (x0, z0) = ((cx * 16) as f32, (cz * 16) as f32); let mut v = Vec::new(); for j in -8..=8 { for i in -8..=8 { for o in self.escavado(cx + i, cz + j).iter() { if o.p[0] + o.rh >= x0 && o.p[0] - o.rh <= x0 + 16.0 && o.p[2] + o.rh >= z0 && o.p[2] - o.rh <= z0 + 16.0 { v.push(*o); } } } }
        let v = Rc::new(v); let mut g = self.sub.por_chunk.borrow_mut(); if g.len() >= 64 { g.pop_front(); } g.push_back((cx, cz, v.clone())); v
    }
    /// O chão desta coluna caiu numa boca de caverna? Conta num ponto só, para árvores e para o começo do jogo.
    pub(crate) fn furado(&self, x: i32, y: i32, z: i32) -> bool {
        let p = [f64::from(x), f64::from(y), f64::from(z)]; if self.sub.bocas(p[0], p[1], p[2], self.sub.aspereza(p[0], p[1], p[2])) < 0.02 { return true; }
        self.ocos(x >> 4, z >> 4).iter().any(|o| o.tem(x, y, z))
    }
    /// Altura aproximada do chão no meio de um chunk, sem fazer o esboço.
    fn altura(&self, cx: i32, cz: i32) -> i32 {
        if let Some(h) = self.sub.alturas.borrow().get(&(cx, cz)) { return *h; } let h = relevo(&self.clima(cx * 16 + 8, cz * 16 + 8)).0 as i32;
        let mut g = self.sub.alturas.borrow_mut(); if g.len() > 1500 { g.retain(|p, _| (p.0 - cx).abs() < 18 && (p.1 - cz).abs() < 18); } g.insert((cx, cz), h); h
    }
    fn lencol(&self, [x, y, z]: [i32; 3]) -> Lencol {
        let geral = if y < LAVAS { Lencol { ate: LAVAS, lava: true } } else { Lencol { ate: MAR + 1, lava: false } }; let (cx, cz) = (x >> 4, z >> 4); let mut menor = i32::MAX; let mut molhado = false;
        for (i, j) in [(0, 0), (-2, -1), (-1, -1), (0, -1), (1, -1), (-3, 0), (-2, 0), (-1, 0), (1, 0), (-2, 1), (-1, 1), (0, 1), (1, 1)] {
            let h = self.altura(cx + i, cz + j); let p = h + 8; let aqui = (i, j) == (0, 0); if aqui && y - 12 > p { return geral; } let perto = y + 12 > p;
            if (perto || aqui) && p <= MAR { molhado |= aqui; if perto { return Lencol { ate: MAR + 1, lava: false }; } } menor = menor.min(h);
        }
        if geral.lava { return geral; } let q = [f64::from(x), f64::from(y), f64::from(z)]; let f = if molhado { rampa((menor + 8 - y) as f32, 0.0, 64.0, 1.0, 0.0) } else { 0.0 }; let g = self.sub.cheia.em3(q[0], q[1] * 0.67, q[2]).clamp(-1.0, 1.0);
        if g > liga(0.8, -0.3, f) { return geral; } if g <= liga(0.4, -0.8, f) { return Lencol { ate: SECO, lava: false }; }
        let (i, j, k) = (x >> 4, y.div_euclid(40), z >> 4); let n = (self.sub.nivel.em3(f64::from(i), f64::from(j) * 0.714, f64::from(k)) * 10.0 / 3.0) as i32 * 3; let ate = (j * 40 + 20 + n).min(menor);
        Lencol { ate, lava: ate <= -10 && self.sub.lava.em3(f64::from(x >> 6), f64::from(j), f64::from(z >> 6)).abs() > 0.3 }
    }
    /// Segunda parte de um chunk: acha os vazios. O que enche cada um fica para `cava`.
    pub fn fura(&self, c: &Chunk) { let f = self.acha_furos(c); *self.sub.furos.borrow_mut() = Some((c.x, c.z, f)); }
    pub fn cava(&self, c: &mut Chunk) { let f = self.sub.furos.borrow_mut().take().filter(|f| f.0 == c.x && f.1 == c.z).map_or_else(|| self.acha_furos(c), |f| f.2); let q = self.esboco(c.x, c.z); self.enche_furos(c, &f, &q.cols); }
    fn canto(&self, x: i32, z: i32, h: impl FnOnce() -> i32) -> Rc<Canto> {
        if let Some(k) = self.sub.cantos.borrow().get(&(x, z)) { return k.clone(); } let h = h(); let (xf, zf) = (f64::from(x), f64::from(z)); let nivel = self.sub.largo_nivel.em3(xf, 0.0, zf);
        let vao = (0..=(h + 12 - FUNDO).div_euclid(8)).map(|k| { let y = FUNDO + k * 8; let yf = f64::from(y); [self.sub.cheio(xf, yf, zf, (h - y) as f32, nivel), if y < -60 { 1.0 } else { self.sub.macarrao(xf, yf, zf) }] }).collect();
        let k = Rc::new(Canto { vao, veio: core::array::from_fn(|k| self.sub.veio.em3(xf * 1.5, f64::from(-60 + k as i32 * 8) * 1.5, zf * 1.5)) });
        let mut g = self.sub.cantos.borrow_mut(); if g.len() > 1600 { g.retain(|p, _| (p.0 - x).abs() < 96 && (p.1 - z).abs() < 96); if g.len() > 1400 { g.clear(); } } g.insert((x, z), k.clone()); k
    }
    fn acha_furos(&self, c: &Chunk) -> Furos {
        let q = self.esboco(c.x, c.z); let cols = &q.cols; let alto = cols.iter().map(|k| k.alt).max().unwrap_or(0); let mut f = Furos::novo(alto); let ny = ((alto - FUNDO) / 8 + 2) as usize; let (x0, z0) = (c.x * 16, c.z * 16);
        let mut g: Vec<[f32; 2]> = Vec::with_capacity(25 * ny); for i in 0..25i32 { let k = self.canto(x0 + i % 5 * 4, z0 + i / 5 * 4, || q.alt_canto(i as usize)); g.extend((0..ny).map(|n| k.vao.get(n).copied().unwrap_or([1.0; 2]))); }
        for cz in 0..4usize { for cx in 0..4usize { for cy in 0..ny - 1 {
            let q: [[f32; 2]; 8] = core::array::from_fn(|i| g[((cz + (i >> 1 & 1)) * 5 + cx + (i & 1)) * ny + cy + (i >> 2)]); let tem = [0, 1].map(|n| q.iter().any(|v| v[n] <= 0.0)); if tem == [false; 2] { continue; }
            for dz in 0..4usize { for dx in 0..4usize {
                let (tx, tz) = (dx as f32 / 4.0, dz as f32 / 4.0); let (x, z) = ((cx * 4 + dx) as i32, (cz * 4 + dz) as i32); let alt = cols[(z * 16 + x) as usize].alt; let l = |n: usize, b: usize| liga(liga(q[b][n], q[b + 1][n], tx), liga(q[b + 2][n], q[b + 3][n], tx), tz); let v = [[l(0, 0), l(0, 4)], [l(1, 0), l(1, 4)]];
                for dy in 0..8 { let y = FUNDO + cy as i32 * 8 + dy; if y > alt { break; } let t = dy as f32 / 8.0; if tem[0] && liga(v[0][0], v[0][1], t) <= 0.0 || tem[1] && liga(v[1][0], v[1][1], t) <= 0.0 { f.marca(x, y, z); } }
            } }
        } } }
        for o in self.ocos(c.x, c.z).iter() {
            let faixa = |p: f32, r: f32, a: i32| ((piso(p - r) - a).max(0), (piso(p + r) + 1 - a).min(15)); let ((xa, xb), (za, zb)) = (faixa(o.p[0], o.rh, x0), faixa(o.p[2], o.rh, z0));
            for z in za..=zb { for x in xa..=xb { let alt = cols[(z * 16 + x) as usize].alt; for y in piso(o.p[1] - o.rv).max(FUNDO + 5)..=(piso(o.p[1] + o.rv) + 1).min(alt) { if o.tem(x0 + x, y, z0 + z) { f.marca(x, y, z); } } } }
        }
        f
    }
    /// Ar, água ou lava em cada buraco, com paredes entre lençóis de níveis diferentes.
    fn enche_furos(&self, c: &mut Chunk, f: &Furos, cols: &[Coluna; 256]) {
        let (x0, z0) = (c.x * 16, c.z * 16); let ny = (f.n / 12 + 5) as usize; let g0 = [(x0 - 5) >> 4, (FUNDO + 1).div_euclid(12) - 1, (z0 - 5) >> 4]; let mut centros: Vec<Option<([i32; 3], Lencol)>> = vec![None; 9 * ny];
        for (n, w) in f.b.iter().enumerate() { let mut w = *w; while w != 0 {
            let i = n * 32 + w.trailing_zeros() as usize; w &= w - 1; let (x, y, z) = (i as i32 & 15, (i >> 8) as i32 + FUNDO, i as i32 >> 4 & 15); let k = cols[(z * 16 + x) as usize]; let velho = c.bloco(x, y, z); if velho == 0 || matches!(id(velho), MATRIZ | AGUA | GELO) { continue; }
            // nunca abre o fundo do mar nem a margem dele por baixo
            let raso = k.alt < MAR && y > k.alt - 5; let novo = if y < LAVAS { e(LAVA, 0) } else if y > MAR { 0 } else {
                let p = [x0 + x, y, z0 + z]; let (mut d, mut quem) = ([i32::MAX; 2], [0usize; 2]);
                let b = [(p[0] - 5) >> 4, (y + 1).div_euclid(12), (p[2] - 5) >> 4]; for j in 0..2 { for i in 0..2 { for v in -1..=1 {
                    let q = [b[0] + i, b[1] + v, b[2] + j]; let k = (((q[2] - g0[2]) * 3 + q[0] - g0[0]) as usize) * ny + (q[1] - g0[1]) as usize; let a = centros[k].get_or_insert_with(|| { let h = grao3(q[0], q[1], q[2], 77 ^ self.semente as u32); let a = [q[0] * 16 + (h % 10) as i32, q[1] * 12 + (h >> 8) as i32 % 9, q[2] * 16 + ((h >> 20) % 10) as i32]; (a, self.lencol(a)) }).0;
                    let l = (0..3).map(|i| (a[i] - p[i]) * (a[i] - p[i])).sum::<i32>(); if l < d[0] { d = [l, d[0]]; quem = [k, quem[0]]; } else if l < d[1] { d[1] = l; quem[1] = k; }
                } } }
                let [a, b] = quem.map(|k| centros[k].map_or(Lencol { ate: SECO, lava: false }, |v| v.1)); let junto = 1.0 - (d[1] - d[0]) as f32 / 25.0; let (ea, eb) = (a.em(y), b.em(y));
                if ea != 0 && y == LAVAS && !a.lava { continue; } if junto > 0.0 && a != b && junto * self.pressao(p, a, b, ea, eb) > 0.04 { continue; } ea
            };
            if raso && novo == 0 { continue; } c.poe(x, y, z, novo);
            if novo == 0 && y == k.alt { if id(c.bloco(x, y + 1, z)) == NEVE { c.poe(x, y + 1, z, 0); } }
        } }
        // o chão de uma boca aberta ao sol cobre-se de grama, como a escavação do jogo original faz
        for (i, k) in cols.iter().enumerate() { let (x, z) = (i as i32 & 15, i as i32 >> 4); if c.bloco(x, k.alt, z) != 0 { continue; } let Some(y) = (k.alt - 12..k.alt).rev().find(|y| c.bloco(x, *y, z) != 0) else { continue }; if c.bloco(x, y, z) == e(TERRA, 0) && !matches!(k.bioma, RIO | RIO_GELADO | DESERTO | PRAIA) { c.poe(x, y, z, e(GRAMA, 0)); } }
    }
    fn pressao(&self, p: [i32; 3], a: Lencol, b: Lencol, ea: Estado, eb: Estado) -> f32 {
        if ea != 0 && eb != 0 && ea != eb { return 2.0; } let j = (a.ate.max(-80) - b.ate.max(-80)).abs(); if j == 0 { return 0.0; } let k = p[1] as f32 + 0.5 - 0.5 * (a.ate.max(-80) + b.ate.max(-80)) as f32; let o = j as f32 / 2.0 - k.abs(); let q = if k > 0.0 { if o > 0.0 { o / 1.5 } else { o / 2.5 } } else { let o = o + 3.0; if o > 0.0 { o / 3.0 } else { o / 10.0 } };
        2.0 * (q + if q.abs() < 2.0 { self.sub.barreira.em3(f64::from(p[0]), f64::from(p[1]) * 0.5, f64::from(p[2])) } else { 0.0 })
    }
    /// Veios grandes: cobre com granito em cima, ferro com tufo embaixo.
    pub fn veios(&self, c: &mut Chunk) {
        let (x0, z0) = (c.x * 16, c.z * 16); let n = 15usize; let mut g = Vec::with_capacity(25 * n); let q = self.esboco(c.x, c.z); for i in 0..25 { g.extend(self.canto(x0 + i % 5 * 4, z0 + i / 5 * 4, || q.alt_canto(i as usize)).veio); }
        for cz in 0..4usize { for cx in 0..4usize { for cy in 0..n - 1 {
            let q: [f32; 8] = core::array::from_fn(|i| g[((cz + (i >> 1 & 1)) * 5 + cx + (i & 1)) * n + cy + (i >> 2)]); if q.iter().all(|v| v.abs() < 0.4) { continue; }
            for i in 0..128i32 {
                let (dx, dz, dy) = (i & 3, i >> 2 & 3, i >> 4); let (x, y, z) = (cx as i32 * 4 + dx, -60 + cy as i32 * 8 + dy, cz as i32 * 4 + dz); let (tx, ty, tz) = (dx as f32 / 4.0, dy as f32 / 8.0, dz as f32 / 4.0); let v = |b: usize| liga(liga(q[b], q[b + 1], tx), liga(q[b + 2], q[b + 3], tx), tz); let t = liga(v(0), v(4), ty);
                let (de, ate) = if t > 0.0 { (0, 50) } else { (-60, -8) }; if y < de || y > ate { continue; } let borda = rampa((y - de).min(ate - y) as f32, 0.0, 20.0, -0.2, 0.0); if t.abs() + borda < 0.4 || !rocha(c.bloco(x, y, z)) { continue; }
                let h = grao3(x0 + x, y, z0 + z, 41); if h & 1023 > 717 { continue; } let p = [f64::from(x0 + x), f64::from(y), f64::from(z0 + z)]; if self.sub.veio_lado.iter().any(|r| r.em3(p[0] * 4.0, p[1] * 4.0, p[2] * 4.0).abs() >= 0.08) { continue; }
                let rico = rampa(t.abs(), 0.4, 0.6, 0.1, 0.3); let b = if (h >> 10 & 1023) as f32 / 1024.0 < rico && self.sub.veio_vao.em3(p[0], p[1], p[2]) > -0.3 { let bruto = h >> 20 & 63 == 0; match (t > 0.0, bruto) { (true, true) => e(531, 0), (true, false) => e(534, 0), (false, true) => e(532, 0), (false, false) => e(536, 0) } } else if t > 0.0 { e(PEDRA, 1) } else { e(510, 0) }; c.poe(x, y, z, b);
            }
        } } }
    }
    /// Terceira parte: veios e minérios. Cada bolsa é refeita igual pelos chunks que ela alcança.
    pub fn minerios(&self, c: &mut Chunk, quais: core::ops::Range<usize>) {
        let topo = self.esboco(c.x, c.z).cols.iter().map(|k| k.alt).max().unwrap_or(0);
        for (n, m) in MINERIOS.iter().enumerate() { if m.de > topo || !quais.contains(&n) { continue; } for j in -1..=1 { for i in -1..=1 {
            let (cx, cz) = (c.x + i, c.z + j); let mut r = self.sorte(cx, cz, 100 + n as u64); if m.onde != 0 { let b = self.bioma_do_meio(cx, cz); let serve = match m.onde { 1 => matches!(b, ARIDO | ARIDO_MATA), 2 => matches!(b, VENTANIA | VENTANIA_FLORESTA | RECORTADO | CONGELADO | PEDREGOSO | ENCOSTA | ARVOREDO | CAMPINA | CEREJEIRAS), 3 => !self.gotejante(cx, cz), _ => self.gotejante(cx, cz) }; if !serve { continue; } }
            let vezes = if m.vezes < 0 { i32::from(ate(&mut r, -m.vezes) == 0) } else { m.vezes };
            for _ in 0..vezes { let mut s = r.fork(); let (x, z) = (i * 16 + ate(&mut s, 16), j * 16 + ate(&mut s, 16)); let l = m.ate - m.de; let y = m.de + if m.tri { ate(&mut s, l / 2 + 1) + ate(&mut s, l - l / 2 + 1) } else { ate(&mut s, l + 1) }; let folga = m.tam / 8 + 3; if y > topo + folga || y < FUNDO - folga || x + folga < 0 || x - folga > 15 || z + folga < 0 || z - folga > 15 { continue; } bolsa(c, &mut s, [x, y, z], m); }
        } } }
    }
    fn bioma_do_meio(&self, cx: i32, cz: i32) -> u8 { self.esboco(cx, cz).cols[136].bioma }
    fn gotejante(&self, cx: i32, cz: i32) -> bool { self.esboco(cx, cz).fundo[12][2] > 0.45 }
    /// Bioma do fundo num ponto, pela distância às faixas de clima de cada um; `None` é o da superfície.
    pub fn bioma_do_fundo(&self, x: i32, y: i32, z: i32) -> Option<u8> { let q = self.esboco(x >> 4, z >> 4); let (i, j) = (x & 15, z & 15); self.fundo(q.cols[(j * 16 + i) as usize].alt, q.clima_do_fundo(i as usize, j as usize), [x, y, z]) }
    fn fundo(&self, alt: i32, [t, u, c, e]: [f32; 4], p: [i32; 3]) -> Option<u8> {
        let d = (alt - p[1]) as f32 / 128.0; if d < 0.09 { return None; } let q = |v: f32| v * v; let fora = q((0.2 - d).max(d - 0.9).max(0.0)); let fora_d = q((1.1 - d).max(0.0)); let mut melhor = (q(d.min((1.0 - d).abs())), None);
        for (v, b) in [(q((0.7 - u).max(0.0)) + fora, EXUBERANTE), (q((0.8 - c).max(0.0)) + fora, ESPELEOTEMAS), (q((e + 0.375).max(0.0)) + fora_d, ESCURIDAO)] { if v < melhor.0 { melhor = (v, Some(b)); } }
        if melhor.1 != Some(ESCURIDAO) && d > 0.15 { let v = self.sub.enxofre.em2(f64::from(p[0]), f64::from(p[2])); if t < -0.45 && v < 0.05 { return Some(CAVERNA_GELO); } if v > 0.55 && t > -0.2 { return Some(ENXOFRE); } } melhor.1
    }
    /// Quarta parte: geodos, a cara de cada bioma do fundo, líquen e salas de monstros.
    /// Os geodos dos chunks em volta também chegam aqui.
    pub fn geodos(&self, c: &mut Chunk) { for j in -1..=1 { for i in -1..=1 { self.geodo(c, c.x + i, c.z + j); } } }
    pub fn enfeita_fundo(&self, c: &mut Chunk) {
        let q = self.esboco(c.x, c.z); let (x0, z0) = (c.x * 16, c.z * 16);
        // biomas em casas de 4x8x4
        let ny = ((q.cols.iter().map(|k| k.alt).max().unwrap_or(0) - FUNDO) / 8 + 1) as usize; let mut b = vec![0u8; 16 * ny]; let mut algum = false; for i in 0..16usize { let (x, z) = (i % 4 * 4 + 2, i / 4 * 4 + 2); let (alt, k) = (q.cols[z * 16 + x].alt, q.clima_do_fundo(x, z)); for y in 0..ny { if let Some(v) = self.fundo(alt, k, [x0 + x as i32, FUNDO + y as i32 * 8 + 4, z0 + z as i32]) { b[i * ny + y] = v; algum = true; } } }
        let bio = |x: i32, y: i32, z: i32| { let k = (z >> 2) * 4 + (x >> 2); if y < FUNDO { 0 } else { b.get(k as usize * ny + ((y - FUNDO) >> 3) as usize).copied().filter(|_| ((y - FUNDO) >> 3) < ny as i32).unwrap_or(0) } };
        if algum {
            // gelo e enxofre trocam a rocha inteira, em faixas
            for i in 0..16i32 { for y in 0..ny { let v = b[i as usize * ny + y]; if !matches!(v, ENXOFRE | CAVERNA_GELO) { continue; } for n in 0..128 { let (x, z, y) = (i % 4 * 4 + (n & 3), i / 4 * 4 + (n >> 2 & 3), FUNDO + y as i32 * 8 + (n >> 4)); if !rocha(c.bloco(x, y, z)) { continue; }
                let f = self.sub.faixa.em3(f64::from(x0 + x), f64::from(y), f64::from(z0 + z)); let t = if v == CAVERNA_GELO { match f { v if v > 0.7 || v < -0.6 => continue, v if v > 0.5 || (0.2..0.3).contains(&v) || v < -0.5 => e(511, 0), _ => e(174, 0) } } else if (0.0..0.4).contains(&f) { e(794, 0) } else if (-0.4..-0.1).contains(&f) || f >= 0.4 && f < 1.0 { e(CINABRIO, 0) } else { continue }; c.poe(x, y, z, t); } } }
            for i in 0..256i32 { let (x, z) = (i & 15, i >> 4); let alt = q.cols[i as usize].alt; let mut teto = alt + 1; let mut y = alt; while y > FUNDO + 1 { // vãos de cima para baixo
                if c.bloco(x, y, z) != 0 { teto = y; y -= 1; continue; } let mut lo = y; while lo > FUNDO + 1 && c.bloco(x, lo - 1, z) == 0 { lo -= 1; } self.vao(c, [x, z], lo, teto, teto <= alt, bio(x, lo, z), bio(x, teto, z)); y = lo - 1;
            } }
            self.colunas(c, &bio);
        }
        let mut r = self.sorte(c.x, c.z, 61);
        for _ in 0..104 + ate(&mut r, 54) { let p = [ate(&mut r, 16), FUNDO + ate(&mut r, 320), ate(&mut r, 16)]; let g = r.next_int() as u32; if c.bloco(p[0], p[1], p[2]) != 0 || p[1] > q.cols[(p[2] * 16 + p[0]) as usize].alt - 4 || bio(p[0], p[1], p[2]) == CAVERNA_GELO { continue; }
            // procura parede ou teto por perto
            let d = DIR[1 + (g as usize >> 3) % 5]; let mut a = p; for _ in 0..12 { let v = [a[0] + d[0], a[1] + d[1], a[2] + d[2]]; if !dentro(v[0], v[2]) || v[1] >= q.cols[(v[2] * 16 + v[0]) as usize].alt { break; } let b = c.bloco(v[0], v[1], v[2]); if b == 0 { a = v; continue; } if rocha(b) || matches!(id(b), 511 | 512) { let lado = |d: [i32; 3]| -> u16 { match d { [0, 1, 0] => 0, [0, 0, 1] => 1, [-1, 0, 0] => 2, [0, 0, -1] => 4, _ => 8 } }; c.poe(a[0], a[1], a[2], e(892, lado(d))); } break; }
        }
        self.salas(c, &mut r, &q.cols);
    }
    /// Enfeita o chão e o teto de um vão vazio, de `lo` até antes de `teto`. `coberto`: há rocha em cima.
    #[allow(clippy::too_many_arguments)]
    fn vao(&self, c: &mut Chunk, [x, z]: [i32; 2], lo: i32, teto: i32, coberto: bool, baixo: u8, cima: u8) {
        let (px, pz) = (c.x * 16 + x, c.z * 16 + z); let alto = teto - lo; let chao = c.bloco(x, lo - 1, z); let tufo = |y: i32| self.sub.tufos.em3(f64::from(px), f64::from(y), f64::from(pz)); let g = grao3(px, lo, pz, 51); let cem = |n: u32| (g >> n & 1023) as f32 / 1024.0;
        let troca = |c: &mut Chunk, de: i32, d: i32, n: i32, b: Estado| for k in 0..n { let v = c.bloco(x, de + d * k, z); if !rocha(v) && !matches!(id(v), 794 | 174 | 511) { break; } c.poe(x, de + d * k, z, b); }; let mut sobra = alto;
        if rocha(chao) || matches!(id(chao), 794 | 174 | 511 | CINABRIO) { match baixo {
            EXUBERANTE => { let t = tufo(lo); let poco = self.sub.tufos.em2(f64::from(px + 700), f64::from(pz - 300));
                if poco > 0.42 { troca(c, lo - 1, -1, 3, e(ARGILA, 0)); let cercado = (1..15).contains(&x) && (1..15).contains(&z) && poco > 0.5 && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|(i, j)| { let v = c.bloco(x + i, lo - 1, z + j); v != 0 && !self.eh_planta(v) }); if cercado { c.poe(x, lo - 1, z, e(AGUA, 0)); } if cem(0) < 0.12 && alto > 3 { let n = 1 + (g >> 12) as i32 % 3; let n = n.min(alto - 2); let l = (g >> 16) as u16 & 3; for k in 0..n { c.poe(x, lo - 1 + i32::from(!cercado) + k, z, e(895, l)); } c.poe(x, lo - 1 + i32::from(!cercado) + n, z, e(894, l)); sobra -= n + 1; } }
                else if t > -0.55 { troca(c, lo - 1, -1, 1 + (g >> 28 & 1) as i32, e(523, 0)); if cem(0) < 0.6 { let k = g >> 10 & 1023; let b = match k * 96 / 1024 { 0..4 => e(887, 0), 4..11 => e(886, 0), 11..36 => e(890, 0), 36..86 => e(CAPIM, 1), _ => if alto > 2 { c.poe(x, lo + 1, z, e(ALTA, 10)); e(ALTA, 2) } else { e(CAPIM, 1) } }; c.poe(x, lo, z, b); sobra -= 2; } } }
            ESPELEOTEMAS | ENXOFRE => { let t = tufo(lo); let n = if baixo == ENXOFRE { e(794, 0) } else { e(512, 0) }; if t > 0.0 { troca(c, lo - 1, -1, 2 + (g >> 29) as i32 % 3, n); if cem(0) < 0.15 + t * 0.55 { let h = (1 + ((g >> 10 & 7) as f32 * t * 1.3) as i32).min(6).min((alto - 1) / 2); self.agulha(c, x, lo, z, if baixo == ENXOFRE { 885 } else { 884 }, true, h); sobra -= h; } } }
            ESCURIDAO => { let t = tufo(lo); if t > -0.1 { troca(c, lo - 1, -1, 1, e(if g >> 10 & 255 == 0 { 807 } else { 570 }, 0)); } else if t > -0.25 && cem(0) < 0.5 { c.poe(x, lo, z, e(897, 0)); } }
            CAVERNA_GELO => { let t = tufo(lo); if t > 0.1 { c.poe(x, lo, z, e(NEVE, (((t - 0.1) * 8.0) as u16).min(3))); } else if cem(0) < 0.02 { c.poe(x, lo, z, e(556, 0)); } }
            _ => {}
        } }
        if !coberto || sobra < 2 { return; } let t = tufo(teto + 40); let topo = c.bloco(x, teto, z); if !rocha(topo) && !matches!(id(topo), 794 | 174 | 511 | CINABRIO) { return; } let h = grao3(px, teto, pz, 52); let cem = |n: u32| (h >> n & 1023) as f32 / 1024.0; let y = teto - 1;
        match cima {
            EXUBERANTE if t > -0.35 => { troca(c, teto, 1, 1 + (h >> 28 & 1) as i32, e(523, 0)); if c.bloco(x, y, z) != 0 { return; } let k = cem(0); if k < 0.09 { let n = match h >> 10 & 15 { 0 => 8 + (h >> 14 & 15) as i32, 1..5 => 4 + (h >> 14 & 7) as i32, _ => 1 + (h >> 14 & 3) as i32 }.min(sobra - 1); for i in 0..n { c.poe(x, y - i, z, e(if grao3(px, y - i, pz, 53) % 5 == 0 { 889 } else { 888 }, u16::from(i + 1 < n))); } } else if k < 0.1 { c.poe(x, y, z, e(891, 0)); } else if k < 0.13 { c.poe(x, teto, z, e(561, 0)); c.poe(x, y, z, e(893, 0)); } }
            ESPELEOTEMAS | ENXOFRE if t > 0.0 => { troca(c, teto, 1, 2 + (h >> 29) as i32 % 3, if cima == ENXOFRE { e(794, 0) } else { e(512, 0) }); if cem(0) < 0.2 + t * 0.6 { let n = (1 + ((h >> 10 & 7) as f32 * t * 1.5) as i32).min(7).min(sobra - 1); self.agulha(c, x, y, z, if cima == ENXOFRE { 885 } else { 884 }, false, n); } }
            ESCURIDAO if t > 0.15 => troca(c, teto, 1, 1, e(570, 0)), ESCURIDAO if t > 0.0 && cem(0) < 0.5 => c.poe(x, y, z, e(896, 0)),
            CAVERNA_GELO if t > 0.05 && cem(0) < 0.3 => { let n = (1 + (h >> 10 & 3) as i32 + (t * 3.0) as i32).min(5).min(sobra - 1); self.agulha(c, x, y, z, 603, false, n); } _ => {}
        }
    }
    fn eh_planta(&self, b: Estado) -> bool { matches!(id(b), 884..=899 | 543 | 556 | 603 | CAPIM | ALTA | NEVE) }
    /// Estalactite (para baixo) ou estalagmite (`sobe`) de `n` blocos, com a grossura certa em cada um.
    fn agulha(&self, c: &mut Chunk, x: i32, y: i32, z: i32, b: u16, sobe: bool, n: i32) { for i in 0..n { let k = n - 1 - i; let g = match k { 0 => 0, 1 => 1, _ if i == 0 => 3, _ => 2 }; c.poe(x, y + if sobe { i } else { -i }, z, e(b, g | u16::from(sobe) << 3)); } }
    /// Colunas grossas dos salões de espeleotema e de gelo.
    fn colunas(&self, c: &mut Chunk, bio: &impl Fn(i32, i32, i32) -> u8) {
        for j in -1..=1 { for i in -1..=1 { let mut r = self.sorte(c.x + i, c.z + j, 62); for _ in 0..28 {
            let (mx, my, mz) = (i * 16 + ate(&mut r, 16), FUNDO + 4 + ate(&mut r, 200), j * 16 + ate(&mut r, 16)); let raio = 3.0 + (um(&mut r) * 9.0 - 2.0).max(0.0); let k = 0.4 + um(&mut r) * 1.6; let cota = um(&mut r); let l = raio as i32; if mx + l < 0 || mx - l > 15 || mz + l < 0 || mz - l > 15 { continue; }
            for z in (mz - l).max(0)..=(mz + l).min(15) { for x in (mx - l).max(0)..=(mx + l).min(15) {
                let b = bio(x, my, z); let feito = match b { ESPELEOTEMAS => e(512, 0), CAVERNA_GELO => e(174, 0), _ => continue }; let d = libm::sqrtf(((x - mx) * (x - mx) + (z - mz) * (z - mz)) as f32); if d >= raio { continue; } let vago = |c: &Chunk, y: i32| { let v = c.bloco(x, y, z); v == 0 || self.eh_planta(v) }; if !vago(c, my) { continue; }
                let (mut lo, mut hi) = (my, my); while lo > FUNDO + 2 && vago(c, lo - 1) { lo -= 1; } while hi < my + 40 && vago(c, hi + 1) { hi += 1; } let alto = hi - lo + 1; if hi >= my + 40 || alto < 6 || raio > alto as f32 * 0.5 { continue; }
                let h = |k: f32| ((1.0 - d / raio) * (1.0 - d / raio) * raio * 2.2 * k) as i32; let (a, b) = (h(k).min(alto * if cota < 0.3 { 10 } else { 6 } / 10), if b == CAVERNA_GELO { 0 } else { h(k * 0.6).min(alto * 4 / 10) });
                for y in 0..a { c.poe(x, hi - y, z, feito); } for y in 0..b { if vago(c, lo + y) { c.poe(x, lo + y, z, feito); } } self.solta_pontas(c, x, z, lo + b, hi - a);
            } }
        } } }
    }
    /// Agulhas que perderam o apoio para uma coluna somem.
    fn solta_pontas(&self, c: &mut Chunk, x: i32, z: i32, lo: i32, hi: i32) { for (y, d) in [(lo, 1), (hi, -1)] { let mut y = y; while (lo..=hi).contains(&y) && self.eh_planta(c.bloco(x, y, z)) { c.poe(x, y, z, 0); y += d; } } }
    /// Bola oca de ametista, com casca de calcita e de basalto liso e quase sempre uma rachadura.
    fn geodo(&self, c: &mut Chunk, cx: i32, cz: i32) {
        let mut r = self.sorte(cx, cz, 63); if ate(&mut r, 24) != 0 { return; } let p = [(cx - c.x) * 16 + ate(&mut r, 16), -58 + ate(&mut r, 89), (cz - c.z) * 16 + ate(&mut r, 16)]; let n = 3 + ate(&mut r, 2); let quarto = n as f32 / 6.0;
        let pontos: Vec<([i32; 3], f32)> = (0..n).map(|_| ([p[0] + 4 + ate(&mut r, 3), p[1] + 4 + ate(&mut r, 3), p[2] + 4 + ate(&mut r, 3)], 1.0 + ate(&mut r, 2) as f32)).collect(); let lim = [1.7, 2.2, 3.2, 4.2].map(|v: f32| 1.0 / libm::sqrtf(v + quarto)); let racha = um(&mut r) < 0.95; let rl = 1.0 / libm::sqrtf(2.0 + um(&mut r) / 2.0 + if n > 3 { quarto } else { 0.0 }); let lado = ate(&mut r, 4); let fora = n * 2 + 1; let v = match lado { 0 => [fora, 7, 0], 1 => [0, 7, fora], 2 => [fora, 7, fora], _ => [0, 7, 0] }; let rx: Vec<[i32; 3]> = [7, 5, 1].iter().map(|h| [p[0] + v[0], p[1] + h, p[2] + v[2]]).collect();
        let (a, b) = ((p[0] - 4).max(0)..(p[0] + 16).min(16), (p[2] - 4).max(0)..(p[2] + 16).min(16)); if a.is_empty() || b.is_empty() { return; } let mut brota = Vec::new();
        for y in (p[1] - 4).max(FUNDO + 5)..p[1] + 16 { for z in b.clone() { for x in a.clone() {
            let velho = c.bloco(x, y, z); if id(velho) == MATRIZ { continue; } let dist = |q: &[i32; 3]| ((q[0] - x) * (q[0] - x) + (q[1] - y) * (q[1] - y) + (q[2] - z) * (q[2] - z)) as f32; let ruga = self.sub.tufos.em3(f64::from(c.x * 16 + x) * 2.0, f64::from(y) * 2.0, f64::from(c.z * 16 + z) * 2.0) * 0.05;
            let s: f32 = pontos.iter().map(|(q, o)| 1.0 / libm::sqrtf(dist(q) + o) + ruga).sum(); if s < lim[3] { continue; } let k: f32 = rx.iter().map(|q| 1.0 / libm::sqrtf(dist(q) + 2.0) + ruga).sum();
            if racha && k >= rl && s < lim[0] { if !liquido(velho) { c.poe(x, y, z, 0); } } else if s >= lim[0] { c.poe(x, y, z, 0); } else if s >= lim[1] { if grao3(c.x * 16 + x, y, c.z * 16 + z, 64) % 12 == 0 { c.poe(x, y, z, e(571, 0)); brota.push([x, y, z]); } else { c.poe(x, y, z, e(522, 0)); } } else if s >= lim[2] { c.poe(x, y, z, e(511, 0)); } else { c.poe(x, y, z, e(517, 0)); }
        } } }
        for q in brota { for (n, d) in DIR.iter().enumerate() { let v = [q[0] + d[0], q[1] + d[1], q[2] + d[2]]; let h = grao3(c.x * 16 + v[0], v[1], c.z * 16 + v[2], 65); if dentro(v[0], v[2]) && c.bloco(v[0], v[1], v[2]) == 0 && h % 100 < 60 { c.poe(v[0], v[1], v[2], apontando([898, 899, 543, 611][(h >> 8) as usize % 4], n)); } } }
    }
    /// Sala de pedregulho com um gerador de criaturas no meio e um ou dois baús, encostada numa caverna.
    fn salas(&self, c: &mut Chunk, r: &mut XoroshiroRandom, cols: &[Coluna; 256]) {
        for n in 0..14 {
            let (lx, lz) = (2 + ate(r, 2), 2 + ate(r, 2)); let (x, z) = (lx + 1 + ate(r, 14 - 2 * lx), lz + 1 + ate(r, 14 - 2 * lz)); let alt = cols[(z * 16 + x) as usize].alt; let y = if n < 10 { ate(r, (alt - 8).max(1)) } else { -58 + ate(r, 58) }; let g = r.next_int() as u32; if y > alt - 9 { continue; }
            let firme = |c: &Chunk, x: i32, y: i32, z: i32| { let v = c.bloco(x, y, z); v != 0 && !liquido(v) && !self.eh_planta(v) && id(v) != 892 }; let mut portas = 0; let mut serve = true;
            'olha: for i in -lx - 1..=lx + 1 { for j in -lz - 1..=lz + 1 { if !firme(c, x + i, y - 1, z + j) || !firme(c, x + i, y + 4, z + j) { serve = false; break 'olha; } if (i.abs() == lx + 1 || j.abs() == lz + 1) && !firme(c, x + i, y, z + j) && !firme(c, x + i, y + 1, z + j) { portas += 1; } } } if !serve || !(1..=5).contains(&portas) { continue; }
            for i in -lx - 1..=lx + 1 { for j in -lz - 1..=lz + 1 { for k in (-1..=3).rev() { let parede = i.abs() == lx + 1 || j.abs() == lz + 1 || k == -1; let q = (x + i, y + k, z + j); if !parede { c.poe(q.0, q.1, q.2, 0); } else if firme(c, q.0, q.1, q.2) { let musgo = k == -1 && grao3(q.0, q.1, q.2, g) % 4 != 0; c.poe(q.0, q.1, q.2, e(if musgo { MUSGO } else { PEDREGULHO }, 0)); } } } }
            for b in 0..2 { for t in 0..3 { let h = grao3(b, t, 0, g); let (i, j) = ((h % (2 * lx as u32 + 1)) as i32 - lx, ((h >> 8) % (2 * lz as u32 + 1)) as i32 - lz); if (i, j) == (0, 0) || c.bloco(x + i, y, z + j) != 0 { continue; } let par: Vec<u16> = [(0, -1, 0u16), (1, 0, 1), (0, 1, 2), (-1, 0, 3)].iter().filter(|v| firme(c, x + i + v.0, y, z + j + v.1)).map(|v| v.2).collect(); if par.len() == 1 { c.poe(x + i, y, z + j, e(BAU, par[0])); break; } } }
            c.poe(x, y, z, e(52, 0)); c.gaiolas.push([c.x * 16 + x, y, c.z * 16 + z]); if c.gaiolas.len() > 1 { return; }
        }
    }
}
const CINABRIO: u16 = 790;
impl Oco {
    fn tem(&self, x: i32, y: i32, z: i32) -> bool {
        let d = [(x as f32 + 0.5 - self.p[0]) / self.rh, (y as f32 - self.p[1]) / self.rv, (z as f32 + 0.5 - self.p[2]) / self.rh]; let lado = d[0] * d[0] + d[2] * d[2];
        // a parede da ravina é recortada em degraus, um fator por altura
        if self.piso < -1.0 { let h = grao3(y.div_euclid(2), 7, 1, 90); let k = 1.0 + (h & 255) as f32 / 255.0 * (h >> 8 & 255) as f32 / 255.0; lado * k * k + d[1] * d[1] / 6.0 < 1.0 && d[1] > -1.0 && d[1] < 1.0 } else { d[1] > self.piso && lado + d[1] * d[1] < 1.0 }
    }
}
#[allow(clippy::too_many_arguments)]
fn tunel(v: &mut Vec<Oco>, r: &mut XoroshiroRandom, mut p: [f32; 3], [h, a, piso]: [f32; 3], g: f32, mut giro: f32, mut sobe: f32, de: i32, n: i32) {
    let divide = ate(r, n / 2) + n / 4; let ingreme = ate(r, 6) == 0; let (mut dg, mut ds) = (0.0f32, 0.0f32);
    for i in de..n {
        let raio = 1.5 + libm::sinf(core::f32::consts::PI * i as f32 / n as f32) * g; let c = libm::cosf(sobe); p[0] += libm::cosf(giro) * c; p[1] += libm::sinf(sobe); p[2] += libm::sinf(giro) * c;
        sobe = sobe * if ingreme { 0.92 } else { 0.7 } + ds * 0.1; giro += dg * 0.1; ds = ds * 0.9 + (um(r) - um(r)) * um(r) * 2.0; dg = dg * 0.75 + (um(r) - um(r)) * um(r) * 4.0;
        if i == divide && g > 1.0 { for l in [-1.0, 1.0] { let mut s = r.fork(); let k = um(r) * 0.5 + 0.5; tunel(v, &mut s, p, [h, a, piso], k, giro + l * core::f32::consts::FRAC_PI_2, sobe / 3.0, i, n); } return; }
        if ate(r, 4) != 0 { v.push(Oco { p, rh: raio * h, rv: raio * a, piso }); }
    }
}
/// `vezes` negativo: uma chance em tantas. `onde`: 0 em todo lugar, 1 terras áridas, 2 montanhas, 3 fora do espeleotema, 4 só nele. `ar`: chance de sumir ao encostar no ar.
struct Minerio { b: Estado, funda: Estado, vezes: i32, tam: i32, de: i32, ate: i32, tri: bool, ar: f32, onde: u8 }
#[allow(clippy::too_many_arguments)]
const fn mn(b: Estado, funda: Estado, vezes: i32, tam: i32, de: i32, ate: i32, tri: bool, ar: f32, onde: u8) -> Minerio { Minerio { b, funda, vezes, tam, de, ate, tri, ar, onde } }
const fn par(b: u16, f: u16) -> (Estado, Estado) { (e(b, 0), e(f, 0)) }
const CARV: (Estado, Estado) = par(MIN_CARVAO, 535); const FERR: (Estado, Estado) = par(MIN_FERRO, 536); const COBR: (Estado, Estado) = par(534, 537); const OUR: (Estado, Estado) = par(MIN_OURO, 538); const RED: (Estado, Estado) = par(MIN_REDSTONE, 539); const LAP: (Estado, Estado) = par(MIN_LAPIS, 540); const DIA: (Estado, Estado) = par(MIN_DIAMANTE, 541); const ESM: (Estado, Estado) = par(MIN_ESMERALDA, 542);
const MINERIOS: [Minerio; 34] = [
    mn(e(TERRA, 0), e(TERRA, 0), 7, 33, 0, 160, false, 0.0, 0), mn(e(CASCALHO, 0), e(CASCALHO, 0), 14, 33, -64, 320, false, 0.0, 0),
    mn(e(PEDRA, 1), e(PEDRA, 1), 2, 64, 0, 60, false, 0.0, 0), mn(e(PEDRA, 1), e(PEDRA, 1), -6, 64, 64, 128, false, 0.0, 0), mn(e(PEDRA, 3), e(PEDRA, 3), 2, 64, 0, 60, false, 0.0, 0), mn(e(PEDRA, 3), e(PEDRA, 3), -6, 64, 64, 128, false, 0.0, 0), mn(e(PEDRA, 5), e(PEDRA, 5), 2, 64, 0, 60, false, 0.0, 0), mn(e(PEDRA, 5), e(PEDRA, 5), -6, 64, 64, 128, false, 0.0, 0), mn(e(510, 0), e(510, 0), 2, 64, -64, 0, false, 0.0, 0),
    mn(CARV.0, CARV.1, 30, 17, 136, 320, false, 0.0, 0), mn(CARV.0, CARV.1, 20, 17, 0, 192, true, 0.5, 0),
    mn(FERR.0, FERR.1, 90, 9, 80, 384, true, 0.0, 0), mn(FERR.0, FERR.1, 10, 9, -24, 56, true, 0.0, 0), mn(FERR.0, FERR.1, 10, 4, -64, 72, false, 0.0, 0),
    mn(OUR.0, OUR.1, 4, 9, -64, 32, true, 0.5, 0), mn(OUR.0, OUR.1, -2, 9, -64, -48, false, 0.5, 0), mn(OUR.0, OUR.1, 50, 9, 32, 256, false, 0.0, 1),
    mn(RED.0, RED.1, 4, 8, -64, 15, false, 0.0, 0), mn(RED.0, RED.1, 8, 8, -96, -32, true, 0.0, 0),
    mn(DIA.0, DIA.1, 7, 4, -144, 16, true, 0.5, 0), mn(DIA.0, DIA.1, 2, 8, -64, -4, false, 0.5, 0), mn(DIA.0, DIA.1, -9, 12, -144, 16, true, 0.7, 0), mn(DIA.0, DIA.1, 4, 8, -144, 16, true, 1.0, 0),
    mn(LAP.0, LAP.1, 2, 7, -32, 32, true, 0.0, 0), mn(LAP.0, LAP.1, 4, 7, -64, 64, false, 1.0, 0),
    mn(ESM.0, ESM.1, 100, 3, -16, 480, true, 0.0, 2), mn(COBR.0, COBR.1, 16, 10, -16, 112, true, 0.0, 3), mn(COBR.0, COBR.1, 16, 20, -16, 112, true, 0.0, 4),
    // reserva: mantém o sorteio de cada linha no lugar quando a tabela crescer
    mn(0, 0, 0, 0, 999, 999, false, 0.0, 0), mn(0, 0, 0, 0, 999, 999, false, 0.0, 0), mn(0, 0, 0, 0, 999, 999, false, 0.0, 0), mn(0, 0, 0, 0, 999, 999, false, 0.0, 0), mn(0, 0, 0, 0, 999, 999, false, 0.0, 0), mn(0, 0, 0, 0, 999, 999, false, 0.0, 0),
];
/// Uma bolsa: bolas ao longo de uma linha curta, mais gordas no meio.
fn bolsa(c: &mut Chunk, r: &mut XoroshiroRandom, p: [i32; 3], m: &Minerio) {
    let g = um(r) * core::f32::consts::PI; let k = m.tam as f32 / 8.0; let (sx, sz) = (libm::sinf(g) * k, libm::cosf(g) * k); let a = [p[0] as f32 + sx, (p[1] + ate(r, 3) - 2) as f32, p[2] as f32 + sz]; let b = [p[0] as f32 - sx, (p[1] + ate(r, 3) - 2) as f32, p[2] as f32 - sz]; let sal = r.next_int() as u32;
    // nas bolsas grandes as bolas vizinhas quase coincidem: vale uma a cada duas, com o maior dos dois sorteios
    let passo = if m.tam > 32 { 2 } else { 1 }; let mut ultima = [[0.0f32; 3], [-1.0; 3]]; let mut i = 0;
    while i < m.tam {
        let t = i as f32 / m.tam as f32; i += passo; let mut sorte = um(r); if passo == 2 { sorte = sorte.max(um(r)); }
        let raio = ((libm::sinf(core::f32::consts::PI * t) + 1.0) * sorte * m.tam as f32 / 16.0 + 1.0) / 2.0; let o: [f32; 3] = core::array::from_fn(|n| liga(a[n], b[n], t));
        if o[0] + raio < 0.0 || o[0] - raio > 16.0 || o[2] + raio < 0.0 || o[2] - raio > 16.0 { continue; }
        // bola toda dentro da anterior não muda nada
        let d = (0..3).map(|n| (o[n] - ultima[0][n]) * (o[n] - ultima[0][n])).sum::<f32>(); let q = ultima[1][0] - raio; if q > 0.0 && d < q * q { continue; } ultima = [o, [raio; 3]];
        let f = |n: usize, de: i32, ate: i32| (piso(o[n] - raio).max(de), piso(o[n] + raio).min(ate)); let r2 = raio * raio; let ((ya, yb), (za, zb), (xa, xb)) = (f(1, FUNDO + 1, 319), f(2, 0, 15), f(0, 0, 15));
        for y in ya..=yb { let s = ((y - FUNDO) >> 4) as usize; if s >= c.s.len() { break; } let dy = y as f32 + 0.5 - o[1]; let ry = r2 - dy * dy; if ry <= 0.0 { continue; } for z in za..=zb { let dz = z as f32 + 0.5 - o[2]; let rz = ry - dz * dz; if rz <= 0.0 { continue; } let l = chave(0, y, z) as usize & 4095; for x in xa..=xb {
            let dx = x as f32 + 0.5 - o[0]; if dx * dx >= rz { continue; } let v = c.s[s].b[l + x as usize]; let n = match id(v) { PEDRA => m.b, ARDOSIA | 510 => m.funda, _ => continue }; if n == v { continue; }
            if m.ar > 0.0 && (m.ar >= 1.0 || (grao3(x, y, z, sal) & 1023) as f32 / 1024.0 < m.ar) && DIR.iter().any(|d| dentro(x + d[0], z + d[2]) && c.bloco(x + d[0], y + d[1], z + d[2]) == 0) { continue; } c.s[s].b[l + x as usize] = n; // rocha por rocha: nada mais muda na seção
        } } }
    }
}
/// Arredonda para baixo sem passar pela biblioteca: o PowerPC do console converte direto.
fn piso(v: f32) -> i32 { let i = v as i32; i - i32::from(v < i as f32) }
#[cfg(test)]
mod testes {
    use super::*;
    use std::println;
    /// O chunk sai igual qualquer que seja a ordem em que o mundo é gerado, mesmo depois que as memórias internas trocaram de conteúdo.
    #[test]
    fn a_ordem_nao_muda_o_subsolo() {
        let g = Gerador::novo(77); let a = g.gera(27, 15); for i in 0..12 { g.gera(20 + i % 4 * 5, 10 + i); } let b = g.gera(27, 15); let mut o = Gerador::novo(77).gera(27, 15); assert!(a.s.iter().zip(&b.s).all(|(a, b)| a.b == b.b) && a.s.iter().zip(&o.s).all(|(a, b)| a.b == b.b)); o.poe(0, 0, 0, 77); assert_eq!(a.gaiolas, b.gaiolas);
    }
    /// Matriz só embaixo, ardósia no fundo, pedra em cima, e nenhum minério de pedra dentro da ardósia.
    #[test]
    fn camadas_do_subsolo() {
        let g = Gerador::novo(77); let (mut ard, mut ped, mut ar) = ([0u32; 2], [0u32; 2], 0); for i in 0..10 { let c = g.gera(i * 13 - 60, i * 7 - 30); for z in 0..16 { for x in 0..16 { assert_eq!(id(c.bloco(x, FUNDO, z)), 7); for y in FUNDO..60 { let b = id(c.bloco(x, y, z)); assert!(b != 7 || y < FUNDO + 5, "matriz em {y}"); let k = usize::from(y >= 0); if b == ARDOSIA { ard[k] += 1; assert!(y <= 40, "ardósia em {y}"); } if b == PEDRA { ped[k] += 1; } ar += u32::from(b == 0); } } } }
        assert!(ard[0] > 60_000 && ped[0] < ard[0] / 50 && ped[1] > ard[1] * 4 && ar > 5_000, "{ard:?} {ped:?} {ar}");
    }
    /// Quadro do subsolo em números: quanto é vazio, onde está cada minério, quais biomas aparecem e quanto custa cada parte.
    #[test] #[ignore = "medida"]
    fn medida() {
        let g = Gerador::novo(360); let mut vazio = [[0u32; 4]; 24]; let mut ores: BTreeMap<u16, [u32; 24]> = BTreeMap::new(); let mut t = [0u128; 13]; let mut bio: BTreeMap<u8, u32> = BTreeMap::new(); let mut gaiolas = 0; let n = 24;
        for cz in 0..n { for cx in 0..n { let (a, b) = (cx * 5 - 60, cz * 5 - 60); let i = std::time::Instant::now(); while !g.prepara(a, b) {} t[0] += i.elapsed().as_micros(); let i = std::time::Instant::now(); let mut c = g.chao(a, b); t[1] += i.elapsed().as_micros(); for k in 1..crate::gerador::PARTES { let i = std::time::Instant::now(); g.parte(&mut c, k); t[k as usize + 1] += i.elapsed().as_micros(); } gaiolas += c.gaiolas.len();
            let q = g.esboco(a, b); for i in 0..256 { let (x, z) = (i & 15, i >> 4); for y in FUNDO..=q.cols[i as usize].alt { let b = c.bloco(x, y, z); let s = ((y - FUNDO) >> 4) as usize; vazio[s][0] += 1; match id(b) { 0 => vazio[s][1] += 1, AGUA if y < q.cols[i as usize].alt => vazio[s][2] += 1, LAVA => vazio[s][3] += 1, _ => {} } if matches!(id(b), 14 | 15 | 16 | 21 | 56 | 73 | 129 | 534..=542 | 531 | 532 | 522 | 523 | 570 | 512 | 794 | 790 | 174 | 884 | 885 | 888 | 889 | 603 | 892 | 611 | 505 | 511 | 54) { ores.entry(id(b)).or_default()[s] += 1; } } if i % 85 == 0 { for y in (-60..60).step_by(8) { *bio.entry(g.bioma_do_fundo(a * 16 + x, y, b * 16 + z).unwrap_or(0)).or_default() += 1; } } } } }
        let k = n * n; println!("tempo por chunk em µs {:?} salas {gaiolas}/{k}", t.map(|v| v / k as u128)); for (s, v) in vazio.iter().enumerate() { if v[0] > 0 { println!("y {:4}: ar {:.1}% água {:.1}% lava {:.1}%", s as i32 * 16 - 64, v[1] as f32 * 100.0 / v[0] as f32, v[2] as f32 * 100.0 / v[0] as f32, v[3] as f32 * 100.0 / v[0] as f32); } } let r = Registro::novo(); for (b, v) in &ores { println!("{:5} {:30} {:.1}/chunk {:?}", b, r.de(e(*b, 0)).nome, v.iter().sum::<u32>() as f32 / k as f32, v.map(|v| v / k as u32)); } println!("{bio:?}");
    }
    /// Desenha cortes do mundo num arquivo PPM: `CORTE=pasta`.
    #[test] #[ignore = "figura"]
    fn corte() {
        let Ok(pasta) = std::env::var("CORTE") else { return }; let g = Gerador::novo(360); let lado = 40;
        for (nome, oz) in [("a", 0), ("b", 60), ("c", -130)] { let mut im = vec![0u8; lado * 16 * 220 * 3]; for cx in 0..lado { let c = g.gera(cx as i32 - 20, oz); for x in 0..16 { for y in -64..156 { let b = c.bloco(x, y, 8); let cor: [u8; 3] = match id(b) { 0 => if y > g.coluna((cx as i32 - 20) * 16 + x, oz * 16 + 8).alt { [150, 190, 255] } else { [20, 20, 26] }, AGUA => [40, 80, 220], LAVA => [255, 110, 10], PEDRA => [128, 128, 128], ARDOSIA => [78, 78, 84], 510 => [104, 110, 100], MATRIZ => [0, 0, 0], GRAMA => [90, 170, 60], TERRA => [134, 96, 67], CASCALHO => [136, 126, 126], 523 | 890 | 886 | 887 => [80, 120, 30], 888 | 889 => [230, 160, 40], 512 | 884 => [150, 110, 90], 570 | 896 | 897 => [0, 70, 80], 794 | 885 => [230, 220, 60], 790 => [200, 50, 40], 174 | 603 => [150, 200, 255], 522 | 571 | 611 => [170, 100, 220], 511 => [230, 230, 225], 517 => [50, 50, 55], ARGILA => [160, 166, 179], MIN_CARVAO | 535 => [40, 40, 40], MIN_FERRO | 536 | 532 => [216, 175, 147], 534 | 537 | 531 => [230, 120, 80], MIN_OURO | 538 => [250, 230, 60], MIN_REDSTONE | 539 => [255, 0, 0], MIN_DIAMANTE | 541 => [90, 240, 240], MIN_LAPIS | 540 => [30, 60, 200], PEDREGULHO | MUSGO => [100, 140, 100], 52 | BAU => [255, 0, 255], _ => [200, 200, 160] }; let i = ((155 - y) as usize * lado * 16 + cx * 16 + x as usize) * 3; im[i..i + 3].copy_from_slice(&cor); } } } let mut v = std::format!("P6 {} 220 255\n", lado * 16).into_bytes(); v.extend(im); std::fs::write(std::format!("{pasta}/{nome}.ppm"), v).unwrap(); }
    }
}
#[cfg(test)]
mod cenas {
    use super::*;
    /// Lugares para fotografar: chão de um vão alto de cada bioma do fundo, olhando para o lado mais longo.
    #[test] #[ignore = "procura"]
    fn acha_cenas() {
        let g = Gerador::novo(std::env::var("SEMENTE").ok().and_then(|v| v.parse().ok()).unwrap_or(77)); let mut melhor: BTreeMap<u8, Vec<(i32, [i32; 3], i32)>> = BTreeMap::new();
        for cz in -20..20 { for cx in -20..20 { let c = g.gera(cx * 3, cz * 3); for z in 4..12 { for x in 4..12 { let mut y = -58; while y < 50 { if c.bloco(x, y, z) != 0 || matches!(id(c.bloco(x, y - 1, z)), 0 | LAVA | AGUA) { y += 1; continue; } let alto = (0..30).take_while(|k| matches!(id(c.bloco(x, y + k, z)), 0 | 888 | 889 | 603)).count() as i32; if alto >= 5 && alto < 28 { let b = g.bioma_do_fundo(c.x * 16 + x, y, c.z * 16 + z).unwrap_or(0); let n = [((0, 1), 0), ((-1, 0), 90), ((0, -1), 180), ((1, 0), 270)].map(|((i, j), a)| ((1..12).take_while(|k| dentro(x + i * k, z + j * k) && c.bloco(x + i * k, y + 2, z + j * k) == 0).count() as i32, a)); let m = n.iter().max().unwrap(); melhor.entry(b).or_default().push((m.0 * 2 + alto.min(14) + n.iter().map(|n| n.0).sum::<i32>(), [c.x * 16 + x, y, c.z * 16 + z], m.1)); } y += alto.max(1); } } }
            for q in &c.gaiolas { melhor.entry(1).or_default().push((0, *q, 0)); } for y in -50..30 { if id(c.bloco(8, y, 8)) == 522 { melhor.entry(2).or_default().push((0, [c.x * 16 + 8, y, c.z * 16 + 8], 0)); break; } } } }
        for (b, v) in &mut melhor { v.sort_by_key(|v| -v.0); let mut q: Vec<_> = Vec::new(); for w in v.iter() { if q.iter().all(|(_, p, _): &(i32, [i32; 3], i32)| (p[0] - w.1[0]).abs() + (p[2] - w.1[2]).abs() > 60) { q.push(*w); } if q.len() > 3 { break; } } std::println!("{b} {q:?}"); }
    }
}
