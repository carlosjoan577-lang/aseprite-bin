//! Cores da hora para os shaders: o esquema "Realistic+" do E-LITE 5.1.5, de Entokito, feito sobre o MakeUp Ultra Fast de Javier Garduño (LGPL-3.0).
//! As contas de `day_blend.glsl`, `light_vertex.glsl`, `hi_sky.glsl`, `low_sky.glsl`, `mid_sky.glsl`, `current_sky_color.glsl`, `round_sun.glsl` e `tone_maps.glsl`, com os valores de fábrica dele, passadas para cá.
use core::f32::consts::{PI, TAU}; use crate::horizon::sorte::RandomSource;
pub type Cor = [f32; 3];
/// Quanto o caminho do sol pende para o sul.
const PENDE: f32 = 40.0 * PI / 180.0;
fn mix(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
fn suave(a: f32, b: f32, v: f32) -> f32 { let t = ((v - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
pub fn mistura(a: Cor, b: Cor, k: f32) -> Cor { core::array::from_fn(|i| mix(a[i], b[i], k)) }
fn vezes(a: Cor, k: f32) -> Cor { a.map(|v| v * k) }
fn por(a: Cor, b: Cor) -> Cor { core::array::from_fn(|i| a[i] * b[i]) }
fn mais(a: Cor, b: Cor) -> Cor { core::array::from_fn(|i| a[i] + b[i]) }
pub fn luma(c: Cor) -> f32 { c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722 }
fn satura(c: Cor, k: f32) -> Cor { let l = luma(c); c.map(|v| mix(l, v, k)) }
pub fn ponto(a: Cor, b: Cor) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
/// A hora, dividida em amanhecer ou anoitecer, dia e noite.
#[derive(Clone, Copy)]
struct Hora { m: f32, dia: f32, noite: f32, noite2: f32 }
impl Hora {
    fn nova(tempo: f32) -> Self {
        let m = tempo / 24000.0; let mut h = Self { m, dia: (1.25 - (m - 0.25) * (m - 0.25) * 20.0).clamp(0.0, 1.0), noite: (3.125 - (m - 0.75) * (m - 0.75) * 50.0).clamp(0.0, 1.0), noite2: 0.0 };
        h.noite2 = (h.noite - h.antigo(1.0, 0.0, 0.1)).clamp(0.0, 1.0); h
    }
    /// `dayBFlgcy`
    fn antigo(&self, por_: f32, dia: f32, noite: f32) -> f32 { mix(mix(por_, dia, self.dia), mix(por_, noite, (self.noite + 0.1).min(1.0)), suave(0.45, 0.52 + 40.0 / 600.0, self.m)) }
    /// `dayBF`
    fn n(&self, por_: f32, dia: f32, noite: f32) -> f32 { mix(mix(por_, dia, self.dia), mix(por_, noite, self.noite2), suave(0.45, 0.52 + 40.0 / 900.0, self.m)) }
    fn c(&self, por_: Cor, dia: Cor, noite: Cor) -> Cor { core::array::from_fn(|i| self.n(por_[i], dia[i], noite[i])) }
    /// `dayBlgcy`
    fn c_antigo(&self, por_: Cor, dia: Cor, noite: Cor) -> Cor { let f = |i: usize| mix(mix(por_[i], dia[i], self.dia), mix(por_[i], noite[i], self.noite), suave(0.45, 0.52 + 40.0 / 900.0, self.m)); core::array::from_fn(f) }
}
/// Tudo que o desenho precisa num quadro. As cores já levam a exposição.
#[derive(Clone, Copy, Debug)]
pub struct Paleta { /// Do sol ou da lua, o que estiver iluminando
    pub direta: Cor, pub ceu: Cor, pub minima: Cor, pub tocha: Cor, /// Horizonte longe do sol e perto dele, meio e alto do céu
    pub longe: Cor, pub perto: Cor, pub meio: Cor, pub alto: Cor, /// Clarão em volta do sol
    pub clarao: Cor, /// Para onde fica o sol, e para onde fica quem ilumina
    pub sol: Cor, pub luz: Cor, /// Força da luz direta: some quando o sol troca com a lua
    pub forca: f32, pub sol_na_agua: Cor }
/// O céu gira com esta matriz depois de girar com a hora.
pub fn pende() -> crate::mat4::Mat4 { crate::mat4::gira(0, PENDE) }
/// `tempo` de 0 a 24000 com fração, `chuva` de 0 a 1, `lua` de 0 a 7, `claro` de 0 a 1.
pub fn paleta(tempo: f32, chuva: f32, lua: u32, claro: f32) -> Paleta {
    let h = Hora::nova(tempo); let noite = 0.65 + 0.15 * (4.0 - lua as f32).abs(); let nt = |c: Cor| vezes(c, noite); let f = |v: f32| [v; 3];
    let a = tempo / 24000.0 * TAU; let sol = crate::mat4::aplica(&pende(), [libm::cosf(a), libm::sinf(a), 0.0]); let sol = [sol[0], sol[1], sol[2]];
    // de dia manda o sol; a troca para a lua leva meio minuto em cada ponta
    let troca = if (12485.0..13085.0).contains(&tempo) { 1.0 - (tempo - 12485.0) / 600.0 } else if (22915.0..23515.0).contains(&tempo) { (tempo - 22915.0) / 600.0 } else if (13085.0..22915.0).contains(&tempo) { 0.0 } else { 1.0 };
    let luz = if troca >= 0.5 { sol } else { sol.map(|v| -v) };
    let (z_por, z_dia, z_noite) = (vezes([0.12, 0.1475, 0.21], 1.333), vezes([0.21, 0.325, 0.65], 0.9), nt([0.0075, 0.015, 0.0275])); let (l_por, l_dia, l_noite) = (vezes([0.7, 0.35, 0.2], 0.5), vezes([0.9, 0.92, 0.95], 0.9), nt([0.005, 0.013, 0.0225])); let (m_por, m_dia, m_noite) = ([0.175, 0.225, 0.275], [0.3, 0.52, 0.9], nt([0.0275, 0.0325, 0.045]));
    const CHUVA_ALTO: Cor = [0.52, 0.61, 0.74]; const CHUVA_BAIXO: Cor = [0.498, 0.5804, 0.6863];
    let mut alto = h.c(por(satura(z_por, h.antigo(1.0, 1.0, 0.0)), h.c(f(1.0), f(1.0), f(0.25))), z_dia, satura(z_noite, 0.25)); alto = mistura(alto, vezes(por(CHUVA_ALTO, satura(alto, -0.01)), h.n(1.0, 0.9, h.n(1.75, 0.45, 1.25))), chuva);
    let mut puro_alto = h.c(satura(z_por, h.n(1.0, 1.0, 0.0)), z_dia, satura(z_noite, 0.5)); puro_alto = mistura(puro_alto, vezes(CHUVA_ALTO, luma(puro_alto)), chuva);
    let mut baixo = h.c(por(l_por, h.c(f(1.0), [1.0, 1.5, 1.0], [1.8, 1.25, 0.25])), l_dia, l_noite); baixo = mistura(baixo, vezes(CHUVA_BAIXO, luma(baixo) * h.n(0.5, 0.7, 0.75)), chuva);
    let mut puro_baixo = h.c(l_por, l_dia, l_noite); puro_baixo = mistura(puro_baixo, vezes(CHUVA_BAIXO, luma(puro_baixo) * h.n(1.0, 1.0, 1.5)), chuva);
    let mut puro_meio = h.c(satura(m_por, 0.5), m_dia, satura(m_noite, 0.0)); puro_meio = mistura(puro_meio, vezes(CHUVA_BAIXO, luma(puro_meio) * h.n(1.0, 0.66, 2.0)), chuva);
    // `current_sky_color`: o horizonte de costas para o sol e o de frente
    let longe = mais(mais(vezes(puro_baixo, h.n(0.1, 0.0, h.n(0.1, 0.0, 0.0))), vezes(puro_meio, 0.5 * h.n(mix(h.n(2.0, 2.5, 1.0), h.n(2.0, 2.0, 0.0), chuva), mix(1.0, 0.25, chuva), mix(h.n(0.0, 0.0, 2.0), 1.8, chuva)))), vezes(baixo, h.n(0.1, 1.0, 0.05)));
    let perto = vezes(baixo, h.antigo(2.0, 1.5, mix(1.25, h.n(1.0, 3.0, 1.5), chuva))); let meio = vezes(mais(puro_alto, puro_meio), h.antigo(h.n(0.5, 0.4, 0.2), mix(0.7, 0.2, chuva), mix(h.n(0.5, 0.0, 0.4), 0.4, chuva)));
    // luz direta e do céu
    let mut direta = h.c_antigo(vezes([0.75, 0.375, 0.2025], h.n(1.0, 1.4, 0.0)), vezes([1.075, 1.0, 0.95], 1.1), vezes(nt([0.02, 0.025, 0.04]), h.n(0.0, 1.0, 1.25))); direta = mistura(direta, vezes([0.425, 0.56, 0.79], luma(direta) * h.n(0.8, 1.0, 1.0)), chuva);
    let ceu = satura(mistura(vezes(por(alto, [0.666, 1.0, 1.0]), mix(h.n(3.0, 4.25, 3.0), h.n(10.0, 11.0, 8.0), chuva) * h.n(h.n(1.0, 1.0, 0.0), 1.0, 1.0) * 1.15 * 0.35), vezes(direta, h.n(1.0, 0.35, 4.0) * 0.35), 0.5), 0.53).map(|v| v.max(0.04));
    let minima = vezes(ceu, (0.05 + 0.16 * claro) / luma(ceu).max(0.001));
    let expo = h.n(1.5, 0.85, 3.5) * 1.1 * 1.25; let e = |c: Cor| vezes(c, expo); let v = |c: Cor| vezes(satura(c, 0.9), expo); let brilha = h.c_antigo([0.75, 0.45, 0.225], [1.0, 0.8, 0.5], f(0.0));
    Paleta { direta: vezes(e(direta), 1.0 - 0.55 * chuva), ceu: e(ceu), minima: vezes(minima, 1.17), tocha: e([0.281, 0.183, 0.128]), longe: v(longe), perto: v(perto), meio: v(meio), alto: v(alto), clarao: vezes(e(brilha), 1.0 - 0.9 * chuva), sol, luz, forca: (2.0 * troca - 1.0).abs(), sol_na_agua: vezes(e(direta), 8.0 * (1.0 - chuva)) }
}
/// Curva final: reta nos tons médios, depois encosta no branco devagar.
pub const CURVA: [f32; 4] = [0.532, -2.739, 0.468, 1.0];
pub fn revela(c: Cor) -> Cor { c.map(|v| if v < CURVA[0] { v.max(0.0) } else { CURVA[3] - CURVA[2] * libm::exp2f((v - CURVA[0]) * CURVA[1]) }) }
pub fn argb(c: Cor) -> u32 { let k = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u32; 0xFF00_0000 | k(c[0]) << 16 | k(c[1]) << 8 | k(c[2]) }
impl Paleta {
    /// O que o lado do sol soma ao horizonte; a mesma conta é feita no shader.
    pub fn soma(&self) -> Cor { core::array::from_fn(|i| self.perto[i] - self.longe[i] + self.clarao[i] * 0.3) }
    /// Cor do céu numa direção, antes de `revela`.
    pub fn em(&self, d: Cor) -> Cor {
        let s = (ponto(d, self.sol) * 0.5 + 0.5).clamp(0.0, 1.0); let s = s * s * s * s; let soma = self.soma(); let base: Cor = core::array::from_fn(|i| self.longe[i] + soma[i] * s); let y = d[1].max(0.0);
        let c = mistura(base, self.meio, suave(0.0, 0.42, y)); mistura(c, self.alto, suave(0.2, 0.95, y))
    }
    /// Sol em cada face, na ordem de `cena::SOMBRA`, depois as plantas paradas e as que balançam.
    pub fn faces(&self) -> [f32; 8] { let mut v = [0.0; 8]; for (f, v) in v.iter_mut().enumerate().take(6) { let n = self.luz[[1, 1, 2, 2, 0, 0][f]] * if f % 2 == 0 { -1.0 } else { 1.0 }; *v = (if n > 0.001 { n + 0.1 } else { 0.0 }).clamp(0.0, 1.0) * self.forca; } let p = (0.35 + 0.6 * self.luz[1].max(0.0)) * self.forca; v[6] = p; v[7] = p; v }
}
/// Quanto recuar cada face antes de comparar com o mapa, em blocos: um ponto do mapa pega um pedaço inclinado dela, e quanto mais deitado o sol, maior a diferença.
pub fn folgas(luz: Cor) -> [f32; 8] { let mut v = [0.12; 8]; for (f, v) in v.iter_mut().enumerate().take(6) { let n = (luz[[1, 1, 2, 2, 0, 0][f]] * if f % 2 == 0 { -1.0 } else { 1.0 }).clamp(0.05, 1.0); *v = (0.05 + 0.26 * libm::sqrtf(1.0 - n * n) / n).min(2.5); } v }
/// Desfaz a sombra que o vértice já traz e põe uma mais leve: quem separa os lados agora é o sol.
pub const CLAREZA: [f32; 8] = [0.72 / 0.5, 1.0, 0.92 / 0.8, 0.92 / 0.8, 0.84 / 0.6, 0.84 / 0.6, 1.0, 1.0];
pub const LADO: u32 = 1024; /// Meia largura do mapa de sombra e a fundura dele, em blocos
pub const RAIO: f32 = 72.0; pub const FUNDURA: f32 = 320.0;
/// Do mundo, em blocos a partir do meio do mapa, para o que o sol vê: -1 a 1 nos lados e 0 a 1 na fundura, crescendo para longe do sol.
pub fn do_sol(luz: Cor) -> crate::mat4::Mat4 {
    let n = |v: Cor| { let l = libm::sqrtf(ponto(v, v)).max(1e-6); v.map(|v| v / l) }; let x = n([-luz[2], 0.0, luz[0]]); let y = [luz[1] * x[2] - luz[2] * x[1], luz[2] * x[0] - luz[0] * x[2], luz[0] * x[1] - luz[1] * x[0]];
    let r = |v: Cor, k: f32, s: f32| [v[0] * k, v[1] * k, v[2] * k, s]; [r(x, 1.0 / RAIO, 0.0), r(y, 1.0 / RAIO, 0.0), r(luz, -1.0 / FUNDURA, 0.5), [0.0, 0.0, 0.0, 1.0]]
}
/// Desenho das ondas: a inclinação da água em x e z, emendando nas quatro bordas.
pub fn ondas(lado: usize) -> alloc::vec::Vec<u32> {
    let mut r = crate::horizon::sorte::XoroshiroRandom::new(0x5EED); let ondas: alloc::vec::Vec<[f32; 4]> = (0..26).map(|i| { let g = r.next_float() * TAU; let k = 1.0 + (i / 5) as f32 * 1.4 + r.next_float(); [libm::roundf(libm::cosf(g) * k), libm::roundf(libm::sinf(g) * k), r.next_float() * TAU, 1.0 / (1.0 + k * 0.6)] }).collect();
    (0..lado * lado).map(|i| { let (x, y) = ((i % lado) as f32 / lado as f32 * TAU, (i / lado) as f32 / lado as f32 * TAU); let mut s = [0.0f32; 2]; for o in &ondas { let c = libm::cosf(x * o[0] + y * o[1] + o[2]) * o[3]; let k = libm::sqrtf(o[0] * o[0] + o[1] * o[1]).max(1.0); s[0] += c * o[0] / k; s[1] += c * o[1] / k; } let q = |v: f32| ((v * 0.09 + 0.5).clamp(0.0, 1.0) * 255.0) as u32; 0xFF00_0000 | q(s[0]) << 16 | q(s[1]) << 8 }).collect()
}
#[cfg(test)]
mod testes {
    use super::*; use crate::mat4::aplica;
    #[test]
    fn dia_claro_noite_escura_e_sem_salto() {
        let l = |t: f32| { let p = paleta(t, 0.0, 0, 0.5); luma(p.direta) * p.forca + luma(p.ceu) }; assert!(l(6000.0) > 1.0 && l(18000.0) < 0.5 && l(18000.0) > 0.02, "{} {}", l(6000.0), l(18000.0));
        let p = |t: usize| paleta(t as f32, 0.0, 0, 0.5); for t in (0..24000).step_by(20) { let (a, b) = (p(t), p((t + 20) % 24000)); for (x, y) in [(a.ceu, b.ceu), (a.longe, b.longe), (a.perto, b.perto), (a.alto, b.alto), (vezes(a.direta, a.forca), vezes(b.direta, b.forca))] { for i in 0..3 { assert!(x[i].is_finite() && x[i] >= 0.0 && (x[i] - y[i]).abs() < 0.12, "{t} {x:?} {y:?}"); } } }
    }
    #[test]
    fn sol_nasce_no_leste_e_ilumina_as_faces_certas() { let p = paleta(3000.0, 0.0, 0, 0.5); let f = p.faces(); assert!(f[5] > 0.3 && f[4] == 0.0 && f[1] > 0.3 && f[0] == 0.0 && f[3] > f[2]); let n = paleta(18000.0, 0.0, 0, 0.5); assert!(n.luz[1] > 0.5 && n.sol[1] < -0.5); }
    #[test]
    fn mapa_do_sol_cobre_o_raio() {
        let p = paleta(4000.0, 0.0, 0, 0.5); let m = do_sol(p.luz); let c = aplica(&m, [0.0; 3]); assert_eq!([c[0], c[1], c[2]], [0.0, 0.0, 0.5]); let perto = aplica(&m, p.luz.map(|v| v * 10.0)); assert!(perto[0].abs() < 1e-5 && perto[1].abs() < 1e-5 && perto[2] < 0.5);
        for i in 0..100 { let g = i as f32; let d = [libm::cosf(g) * 60.0, 0.0, libm::sinf(g) * 60.0]; let q = aplica(&m, d); assert!(q[0].abs() < 1.0 && q[1].abs() < 1.0 && (0.0..1.0).contains(&q[2])); }
    }
    #[test]
    fn curva_nao_passa_do_branco_nem_salta() { let mut a = 0.0; for i in 0..400 { let v = revela([i as f32 / 100.0; 3])[0]; assert!(v >= a && v - a < 0.011 && v <= 1.0, "{i} {a} {v}"); a = v; } }
    #[test]
    fn ondas_emendam() { let v = ondas(64); let q = |x: usize, y: usize, s: u32| (v[(y % 64) * 64 + x % 64] >> s & 255) as i32; for i in 0..64 { for s in [8, 16] { assert!((q(63, i, s) - q(64, i, s)).abs() < 60); } } assert!((0..64).map(|i| q(i, 0, 8)).max() > (0..64).map(|i| q(i, 0, 8)).min().map(|v| v + 20)); }
}
