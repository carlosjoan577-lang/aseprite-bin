//! Corpo do jogador com a física por tick da 1.12.2: gravidade, atrito, pulo, água, escada, degrau e agachar na beirada.
#[allow(unused_imports)] // no PC quem responde é a biblioteca padrão
use crate::mat::Mat;
use crate::{blocos::*, mundo::{BlockPos, Mundo, floor_i32}};
use alloc::vec::Vec;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Jogador { pub pos: [f64; 3], pub antes: [f64; 3], pub vel: [f64; 3], pub yaw: f32, pub pitch: f32, pub agachado: bool, pub correndo: bool, pub pulando: bool, pub no_chao: bool, pub na_agua: bool, pub voando: bool, /// Quanto já caiu, e a queda que terminou neste tick
    pub queda: f64, pub bateu: f64, pub andou: f64, pub espera_pulo: u8, /// Ticks que restam para o segundo toque do voo, e se o pulo já estava apertado
    pub toque: u8, pub pulava: bool, /// Giro do tronco, atrasado em relação à cabeça: antes e agora
    pub tronco: [f32; 2], /// Fase e força do passo: antes e agora
    pub passo: [f32; 2], pub forca: [f32; 2] }
pub const LARGURA: f64 = 0.6;
pub const ALTURA: f64 = 1.8;
/// Move uma caixa parando nos blocos: primeiro na vertical, depois x e z. `degrau` sobe sozinho até essa altura.
pub fn move_caixa(m: &Mundo, pos: &mut [f64; 3], larg: f64, alt: f64, d: [f64; 3], degrau: f64, chao: bool) -> ([f64; 3], bool) {
    let caixa = |p: &[f64; 3]| [p[0] - larg / 2.0, p[1], p[2] - larg / 2.0, p[0] + larg / 2.0, p[1] + alt, p[2] + larg / 2.0];
    let c = caixa(pos); let mut v: Vec<[f64; 6]> = Vec::new();
    m.solidos(core::array::from_fn(|i| c[i] + d[i].min(0.0) - 0.01), core::array::from_fn(|i| c[i + 3] + d[i].max(0.0) + if i == 1 { degrau } else { 0.0 } + 0.01), &mut v);
    let corta = |c: &[f64; 6], e: usize, d: f64| v.iter().fold(d, |d, b| {
        let (i, j) = ((e + 1) % 3, (e + 2) % 3);
        if c[i + 3] <= b[i] + 1e-7 || c[i] >= b[i + 3] - 1e-7 || c[j + 3] <= b[j] + 1e-7 || c[j] >= b[j + 3] - 1e-7 { return d; }
        if d > 0.0 && c[e + 3] <= b[e] + 1e-7 { d.min(b[e] - c[e + 3]) } else if d < 0.0 && c[e] >= b[e + 3] - 1e-7 { d.max(b[e + 3] - c[e]) } else { d }
    });
    let anda = |mut c: [f64; 6], d: [f64; 3]| { let mut r = [0.0; 3]; for e in [1, 0, 2] { r[e] = corta(&c, e, d[e]); c[e] += r[e]; c[e + 3] += r[e]; } (c, r) };
    let (mut fim, mut r) = anda(c, d); let no_chao = d[1] < 0.0 && r[1] != d[1];
    if degrau > 0.0 && (chao || no_chao) && (r[0] != d[0] || r[2] != d[2]) {
        let (a, sobe) = anda(c, [0.0, degrau, 0.0]); let (b, lado) = anda(a, [d[0], 0.0, d[2]]); let (e, desce) = anda(b, [0.0, d[1].min(0.0) - sobe[1], 0.0]);
        if lado[0] * lado[0] + lado[2] * lado[2] > r[0] * r[0] + r[2] * r[2] + 1e-9 { fim = e; r = [lado[0], sobe[1] + desce[1], lado[2]]; }
    }
    *pos = [(fim[0] + fim[3]) / 2.0, fim[1], (fim[2] + fim[5]) / 2.0];
    (r, no_chao)
}
impl Jogador {
    pub fn olho_na_agua(&self, m: &Mundo) -> bool { let o = self.olho(1.0).map(crate::mundo::floor_i32); matches!(id(m.bloco(BlockPos { x: o[0], y: o[1], z: o[2] })), AGUA | AGUA_CORRE) }
    pub fn em(pos: [f64; 3]) -> Self { Self { pos, antes: pos, ..Default::default() } }
    /// O tronco persegue a direção do passo e a cabeça gira livre até o pescoço não deixar mais, como no Java.
    pub fn vira(&mut self, golpeando: bool) {
        let volta = |a: f32| { let a = (a + 180.0) % 360.0; if a < 0.0 { a + 180.0 } else { a - 180.0 } }; let (dx, dz) = (self.pos[0] - self.antes[0], self.pos[2] - self.antes[2]); let d2 = dx * dx + dz * dz; let mut meta = self.tronco[1]; self.tronco[0] = self.tronco[1];
        if d2 > 0.0025 { let anda = (libm::atan2(dz, dx) as f32).to_degrees() - 90.0; let f = volta(self.yaw - anda).abs(); meta = if f > 95.0 { anda - 180.0 } else { anda }; } if golpeando { meta = self.yaw; }
        let mut t = self.tronco[1] + volta(meta - self.tronco[1]) * 0.3; let f = volta(self.yaw - t).clamp(-75.0, 75.0); t = self.yaw - f; if f * f > 2500.0 { t += f * 0.2; } self.tronco[0] = t - volta(t - self.tronco[0]); self.tronco[1] = t;
        let v = ((d2.sqrt() * 4.0) as f32).min(1.0); self.forca = [self.forca[1], self.forca[1] + (v - self.forca[1]) * 0.4]; self.passo = [self.passo[1], self.passo[1] + self.forca[1]];
    }
    /// Giro do tronco neste quadro, da cabeça em relação a ele, fase e força do passo.
    pub fn postura(&self, parcial: f32) -> (f32, f32, f32, f32) { let l = |a: [f32; 2]| a[0] + (a[1] - a[0]) * parcial; let t = l(self.tronco); let c = (self.yaw - t + 180.0) % 360.0; (t, if c < 0.0 { c + 180.0 } else { c - 180.0 }, l(self.passo), l(self.forca)) }
    pub fn olho(&self, parcial: f32) -> [f64; 3] { let mut p = self.no_quadro(parcial); p[1] += if self.agachado { 1.54 } else { 1.62 }; p }
    pub fn caixa(&self) -> [f64; 6] { let p = self.pos; [p[0] - 0.3, p[1], p[2] - 0.3, p[0] + 0.3, p[1] + ALTURA, p[2] + 0.3] }
    fn toca(&self, m: &Mundo, y0: f64, y1: f64, f: impl Fn(Estado) -> bool) -> bool {
        let p = self.pos; for y in floor_i32(p[1] + y0)..=floor_i32(p[1] + y1) { for z in floor_i32(p[2] - 0.299)..=floor_i32(p[2] + 0.299) { for x in floor_i32(p[0] - 0.299)..=floor_i32(p[0] + 0.299) { if f(m.bloco(BlockPos { x, y, z })) { return true; } } } } false
    }
    /// Dois toques no pulo em até 7 ticks ligam ou desligam o voo do criativo, como no Java. Fora do criativo ninguém voa.
    pub fn voo(&mut self, pode: bool) {
        let tocou = self.pulando && !self.pulava; self.pulava = self.pulando; let resta = self.toque; self.toque = resta.saturating_sub(1);
        if !pode { self.voando = false; self.toque = 0; } else if tocou { if resta == 0 { self.toque = 7; } else { self.voando = !self.voando; self.toque = 0; if self.voando { self.vel[1] = 0.0; self.queda = 0.0; self.no_chao = false; } } }
    }
    /// `mover` é `[esquerda, frente]`, com tamanho de 0 a 1.
    pub fn tick(&mut self, mover: [f32; 2], m: &Mundo) {
        self.antes = self.pos; self.bateu = 0.0;
        if !m.carregado(BlockPos { x: floor_i32(self.pos[0]), y: 0, z: floor_i32(self.pos[2]) }) { return; }
        let agua = self.toca(m, 0.4, 1.4, |e| matches!(id(e), AGUA | AGUA_CORRE)); let lava = self.toca(m, 0.4, 1.4, |e| matches!(id(e), LAVA | LAVA_CORRE)); self.na_agua = agua;
        let pes = BlockPos { x: floor_i32(self.pos[0]), y: floor_i32(self.pos[1]), z: floor_i32(self.pos[2]) }; let escada = id(m.bloco(pes)) == ESCADA_MAO;
        let k = 0.98 * if self.agachado && !self.voando { 0.3 } else { 1.0 };
        let atrito: f64 = if self.no_chao { if matches!(id(m.bloco(pes.mais([0, -1, 0]))), GELO | 174 | 526) { 0.98 * 0.91 } else { 0.6 * 0.91 } } else { 0.91 };
        let corre = if self.correndo { 1.3 } else { 1.0 };
        let a = if self.voando { 0.05 * if self.correndo { 2.0 } else { 1.0 } } else if agua || lava { 0.02 } else if self.no_chao { 0.1 * corre * 0.162_771_36 / (atrito * atrito * atrito) } else { 0.02 * corre };
        self.espera_pulo = self.espera_pulo.saturating_sub(1);
        if self.voando { self.vel[1] += 0.15 * (f64::from(u8::from(self.pulando)) - f64::from(u8::from(self.agachado))); }
        else if self.pulando && (agua || lava) { self.vel[1] += 0.04; }
        else if self.pulando && self.no_chao && self.espera_pulo == 0 { self.vel[1] = 0.42; self.espera_pulo = 10; if self.correndo { let r = f64::from(self.yaw).to_radians(); self.vel[0] -= libm::sin(r) * 0.2; self.vel[2] += libm::cos(r) * 0.2; } }
        if !self.pulando { self.espera_pulo = 0; }
        let (x, z) = (f64::from(mover[0] * k) * a, f64::from(mover[1] * k) * a); let r = f64::from(self.yaw).to_radians(); let (s, c) = (libm::sin(r), libm::cos(r));
        self.vel[0] += x * c - z * s; self.vel[2] += z * c + x * s;
        if escada && !self.voando { self.vel[0] = self.vel[0].clamp(-0.15, 0.15); self.vel[2] = self.vel[2].clamp(-0.15, 0.15); self.vel[1] = self.vel[1].max(if self.agachado { 0.0 } else { -0.15 }); self.queda = 0.0; }
        if id(m.bloco(pes)) == TEIA { self.vel = [self.vel[0] * 0.25, self.vel[1] * 0.05, self.vel[2] * 0.25]; self.queda = 0.0; }
        let mut d = self.vel;
        if self.agachado && self.no_chao && !self.voando { self.segura_na_beirada(m, &mut d); }
        let (r, chao) = move_caixa(m, &mut self.pos, LARGURA, ALTURA, d, 0.6, self.no_chao);
        self.no_chao = chao; self.andou += (r[0] * r[0] + r[2] * r[2]).sqrt();
        if agua || self.voando { self.queda = 0.0; } else if chao { self.bateu = self.queda; self.queda = 0.0; } else if r[1] < 0.0 { self.queda -= r[1]; }
        let bate = r[0] != d[0] || r[2] != d[2];
        for i in 0..3 { if r[i] != d[i] { self.vel[i] = 0.0; } }
        if bate && (r[0] * r[0] + r[2] * r[2]) < 1e-4 { self.correndo = false; }
        if escada && bate && !self.voando { self.vel[1] = 0.2; }
        if self.voando { self.vel[1] *= 0.6; if chao { self.voando = false; } }
        else if agua || lava { let f = if agua { 0.8 } else { 0.5 }; self.vel = self.vel.map(|v| v * f); self.vel[1] -= 0.02; if bate { self.vel[1] = 0.3; } for i in 0..3 { if self.vel[i].abs() < 0.003 { self.vel[i] = 0.0; } } return; }
        else { self.vel[1] = (self.vel[1] - 0.08) * 0.98; }
        self.vel[0] *= atrito; self.vel[2] *= atrito;
        for i in 0..3 { if self.vel[i].abs() < 0.003 { self.vel[i] = 0.0; } }
    }
    fn segura_na_beirada(&self, m: &Mundo, d: &mut [f64; 3]) {
        let livre = |x: f64, z: f64| { let mut v = Vec::new(); let p = self.pos; m.solidos([p[0] + x - 0.3, p[1] - 0.6, p[2] + z - 0.3], [p[0] + x + 0.3, p[1], p[2] + z + 0.3], &mut v); v.is_empty() };
        let menos = |v: f64| if v.abs() < 0.05 { 0.0 } else { v - 0.05 * v.signum_() };
        while d[0] != 0.0 && livre(d[0], 0.0) { d[0] = menos(d[0]); }
        while d[2] != 0.0 && livre(0.0, d[2]) { d[2] = menos(d[2]); }
        while d[0] != 0.0 && d[2] != 0.0 && livre(d[0], d[2]) { d[0] = menos(d[0]); d[2] = menos(d[2]); }
    }
    pub fn olha(&mut self, (yaw, pitch): (f32, f32)) { self.yaw = (self.yaw + yaw) % 360.0; self.pitch = (self.pitch + pitch).clamp(-90.0, 90.0); }
    pub fn no_quadro(&self, parcial: f32) -> [f64; 3] { core::array::from_fn(|i| self.antes[i] + (self.pos[i] - self.antes[i]) * f64::from(parcial)) }
    pub fn blocos_por_segundo(&self) -> f64 { let d: [f64; 3] = core::array::from_fn(|i| self.pos[i] - self.antes[i]); (d[0] * d[0] + d[2] * d[2]).sqrt() * 20.0 }
}
trait Sinal { fn signum_(self) -> Self; }
impl Sinal for f64 { fn signum_(self) -> f64 { if self < 0.0 { -1.0 } else { 1.0 } } }
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn o_tronco_atrasa_e_a_cabeca_nao_passa_de_75_graus() {
        let mut j = Jogador::em([0.0; 3]); j.yaw = 40.0; for _ in 0..40 { j.vira(false); } assert_eq!(j.tronco[1], 0.0, "parado, só a cabeça vira"); j.yaw = 90.0; j.vira(false); assert!(j.tronco[1] > 10.0 && (j.yaw - j.tronco[1]) <= 75.0);
        for _ in 0..40 { j.antes = j.pos; j.pos[2] += 0.2; j.vira(false); } assert!((j.tronco[1] - 15.0).abs() < 26.0, "{}", j.tronco[1]); let (_, c, _, f) = j.postura(1.0); assert!(c > 30.0 && c <= 75.0 && f > 0.7);
        j.yaw = 0.0; for _ in 0..40 { j.antes = j.pos; j.pos[2] -= 0.2; j.vira(false); } assert!(j.tronco[1].abs() < 1.0, "de costas o tronco continua para a frente"); j.yaw = 60.0; for _ in 0..30 { j.antes = j.pos; j.vira(true); } assert!((j.tronco[1] - 60.0).abs() < 1.0);
    } use crate::mundo::Chunk;
    fn chao() -> Mundo { let mut m = Mundo::novo(0); for z in -4..4 { for x in -4..4 { let mut c = alloc::boxed::Box::new(Chunk::novo(x, z)); for k in 0..256 { c.poe(k & 15, 3, k >> 4, e(PEDRA, 0)); } m.recebe(c); } } m }
    fn j() -> Jogador { Jogador { no_chao: true, ..Jogador::em([0.5, 4.0, 0.5]) } }
    fn anda(m: &Mundo, mut j: Jogador, v: [f32; 2], n: u32) -> Jogador { for _ in 0..n { j.tick(v, m); } j }
    #[test]
    fn velocidades_do_minecraft() {
        let m = chao(); let v = |j, k| anda(&m, j, k, 100).blocos_por_segundo();
        for (a, b) in [(v(j(), [0.0, 1.0]), 4.317), (v(Jogador { correndo: true, ..j() }, [0.0, 1.0]), 5.612), (v(Jogador { agachado: true, ..j() }, [0.0, 1.0]), 1.295)] { assert!((a - b).abs() < 0.001, "{a} {b}"); }
        let p = anda(&m, j(), [0.0, 1.0], 30); assert!(p.pos[2] > 1.0 && (p.pos[0] - 0.5).abs() < 1e-9, "yaw 0 anda para o sul");
        let p = anda(&m, Jogador { yaw: 90.0, ..j() }, [0.0, 1.0], 30); assert!(p.pos[0] < 0.0);
    }
    #[test]
    fn pulo_sobe_um_bloco_e_um_quarto() { let m = chao(); let mut p = Jogador { pulando: true, ..j() }; let mut alto = 0.0f64; for _ in 0..12 { p.tick([0.0; 2], &m); alto = alto.max(p.pos[1] - 4.0); } assert!((alto - 1.2522).abs() < 0.001, "{alto}"); }
    #[test]
    fn parede_para_e_laje_sobe() {
        let mut m = chao(); for x in -3..4 { m.poe(BlockPos { x, y: 4, z: 3 }, e(LAJE, 0)); m.poe(BlockPos { x, y: 4, z: 6 }, e(PEDRA, 0)); m.poe(BlockPos { x, y: 5, z: 6 }, e(PEDRA, 0)); }
        let mut alto = 0.0f64; let mut p = j(); for _ in 0..80 { p.tick([0.0, 1.0], &m); alto = alto.max(p.pos[1]); } assert!((alto - 4.5).abs() < 1e-6, "{alto}"); assert!((p.pos[2] - 5.7).abs() < 1e-6, "{:?}", p.pos);
    }
    #[test]
    fn agachado_nao_cai_da_beirada() {
        let mut m = chao(); m.poe(BlockPos { x: 0, y: 20, z: 0 }, e(PEDRA, 0)); let s = Jogador { agachado: true, pos: [0.5, 21.0, 0.5], antes: [0.5, 21.0, 0.5], ..j() };
        let p = anda(&m, s, [0.3, 1.0], 100); assert_eq!(p.pos[1], 21.0); assert!(p.pos[2] > 1.0);
        let p = anda(&m, Jogador { agachado: false, ..s }, [0.0, 1.0], 100); assert_eq!(p.pos[1], 4.0);
    }
    #[test]
    fn queda_e_medida_e_agua_segura() {
        let mut m = chao(); let mut p = Jogador::em([0.5, 14.0, 0.5]); let mut b = 0.0f64; for _ in 0..60 { p.tick([0.0; 2], &m); b = b.max(p.bateu); } assert!((b - 10.0).abs() < 0.5, "{b}");
        m.poe(BlockPos { x: 0, y: 4, z: 0 }, e(AGUA, 0)); m.poe(BlockPos { x: 0, y: 5, z: 0 }, e(AGUA, 0)); let mut p = Jogador::em([0.5, 14.0, 0.5]); let mut b = 0.0f64; for _ in 0..90 { p.tick([0.0; 2], &m); b = b.max(p.bateu); } assert!(b < 1.0, "{b}");
    }
    #[test]
    fn escada_sobe() { let mut m = chao(); for y in 4..12 { m.poe(BlockPos { x: 0, y, z: 1 }, e(PEDRA, 0)); m.poe(BlockPos { x: 0, y, z: 0 }, e(ESCADA_MAO, 2)); } assert!(anda(&m, j(), [0.0, 1.0], 60).pos[1] > 8.0); }
}
