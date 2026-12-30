//! Corpo do jogador com a física por tick do Java: gravidade, atrito, pulo, nado, correnteza, posturas, escada, degrau, agachar na beirada e os blocos que mudam o passo.
#[allow(unused_imports)] // no PC quem responde é a biblioteca padrão
use crate::mat::Mat;
use crate::{blocos::*, mundo::{BlockPos, Mundo, floor_i32}};
use alloc::vec::Vec;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Jogador { pub pos: [f64; 3], pub antes: [f64; 3], pub vel: [f64; 3], pub yaw: f32, pub pitch: f32, pub agachado: bool, pub correndo: bool, pub pulando: bool, pub no_chao: bool, pub na_agua: bool, pub voando: bool, /// Quanto já caiu, e a queda que terminou neste tick
    pub queda: f64, pub bateu: f64, pub andou: f64, pub espera_pulo: u8, /// Ticks que restam para o segundo toque do voo, e se o pulo já estava apertado
    pub toque: u8, pub pulava: bool, /// Giro do tronco, atrasado em relação à cabeça: antes e agora
    pub tronco: [f32; 2], /// Fase e força do passo: antes e agora
    pub passo: [f32; 2], pub forca: [f32; 2], /// Nada deitado; falta de espaço ou nado encolhe o corpo, e `desce` é quanto o olho baixou: antes e agora
    pub nadando: bool, pub encolhe: f64, pub desce: [f64; 2], /// Quanto do nado aparece no corpo: antes e agora
    pub deita: [f32; 2], /// Parte da queda que o bloco de baixo deixa passar
    pub amorte: f64, pub poder: Poder }
/// O que os efeitos mudam no corpo: velocidade a mais, impulso do pulo a mais, queda lenta e nível de levitação.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Poder { pub veloz: f64, pub salto: f64, pub lento: bool, pub levita: f64, /// Passos Profundos de 0 a 1, velocidade agachado e ganho em areia e terra das almas
    pub fundo: f64, pub leve: f64, pub almas: f64 }
pub const LARGURA: f64 = 0.6;
pub const ALTURA: f64 = 1.8;
/// Quanto um bloco líquido enche, e para onde ele corre: das células mais cheias para as mais vazias, como no Java.
pub fn correnteza(m: &Mundo, p: BlockPos) -> [f64; 3] {
    let e = m.bloco(p); let igual = |a: Estado| if agua(e) { agua(a) } else { m.reg.de(a).forma == Forma::Liquido && id(a) / 2 == id(e) / 2 }; if !igual(e) { return [0.0; 3]; } let cheio = |a: Estado| f64::from(crate::malha::altura_liquido(a)); let eu = cheio(e); let mut v = [0.0; 3];
    for d in &DIR[2..] {
        let q = p.mais(*d); let a = m.bloco(q); let dif = if igual(a) { eu - cheio(a) } else if m.reg.solido(a) { 0.0 } else { let b = m.bloco(q.mais([0, -1, 0])); if igual(b) { eu - (cheio(b) - 8.0 / 9.0) } else { 0.0 } };
        v[0] += f64::from(d[0]) * dif; v[2] += f64::from(d[2]) * dif;
    }
    let normal = |v: [f64; 3]| { let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt(); if l < 1e-4 { [0.0; 3] } else { v.map(|k| k / l) } };
    if meta(e) & 8 != 0 && DIR[2..].iter().any(|d| { let q = p.mais(*d); m.reg.tapa(m.bloco(q)) || m.reg.tapa(m.bloco(q.mais([0, 1, 0]))) }) { v = normal(v); v[1] -= 6.0; } normal(v)
}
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
    pub fn olho_na_agua(&self, m: &Mundo) -> bool { let o = self.olho(1.0).map(crate::mundo::floor_i32); agua_id(id(m.bloco(BlockPos { x: o[0], y: o[1], z: o[2] }))) }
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
    pub fn olho(&self, parcial: f32) -> [f64; 3] { let mut p = self.no_quadro(parcial); p[1] += 1.62 - (self.desce[0] + (self.desce[1] - self.desce[0]) * f64::from(parcial)); p }
    pub fn altura(&self) -> f64 { ALTURA - self.encolhe }
    /// Agachado por vontade ou por falta de espaço, ou rastejando: anda devagar.
    pub fn curvado(&self) -> bool { !self.nadando && !self.voando && (self.agachado || self.encolhe > 0.0) }
    fn cabe(&self, m: &Mundo, alt: f64) -> bool { let (p, k) = (self.pos, 1e-4); let mut v = Vec::new(); m.solidos([p[0] - 0.3 + k, p[1] + k, p[2] - 0.3 + k], [p[0] + 0.3 - k, p[1] + alt - k, p[2] + 0.3 - k], &mut v); !v.iter().any(|b| (0..3).all(|i| { let (a, c) = if i == 1 { (p[1] + k, p[1] + alt - k) } else { (p[i] - 0.3 + k, p[i] + 0.3 - k) }; b[i] < c && b[i + 3] > a })) }
    /// Em pé, agachado ou deitado, conforme a vontade e o espaço.
    fn postura_do_corpo(&mut self, m: &Mundo) {
        self.nadando = self.correndo && !self.voando && (self.nadando && self.na_agua || self.olho_na_agua(m) && self.na_agua);
        let quer = if self.nadando { 0.6 } else if self.agachado && !self.voando { 1.5 } else { 1.8 }; let alt = if quer < 1.0 || self.cabe(m, quer) { quer } else if quer > 1.5 && self.cabe(m, 1.5) { 1.5 } else if self.cabe(m, 0.6) { 0.6 } else { quer };
        self.encolhe = ALTURA - alt; let desce = if alt < 1.0 { 1.22 } else if alt < 1.6 { 0.35 } else { 0.0 }; self.desce = [self.desce[1], self.desce[1] + (desce - self.desce[1]) * 0.5]; if (self.desce[1] - desce).abs() < 0.01 { self.desce[1] = desce; }
        self.deita = [self.deita[1], if alt < 1.0 { (self.deita[1] + 0.09).min(1.0) } else { (self.deita[1] - 0.09).max(0.0) }];
    }
    fn puxa(&mut self, m: &Mundo, lava: bool) {
        let c = self.caixa(); let (a, b) = ([c[0], c[1], c[2]].map(|v| floor_i32(v + 0.001)), [c[3], c[4], c[5]].map(|v| floor_i32(v - 0.001))); let (mut s, mut n) = ([0.0; 3], 0.0);
        for y in a[1]..=b[1] { for z in a[2]..=b[2] { for x in a[0]..=b[0] { let p = BlockPos { x, y, z }; let e = m.bloco(p); if matches!(id(e), LAVA | LAVA_CORRE) != lava || m.reg.de(e).forma != Forma::Liquido && !agua(e) { continue; } let f = correnteza(m, p); for i in 0..3 { s[i] += f[i]; } n += 1.0; } } }
        if n > 0.0 { let k = if lava { 0.002_333_333_333_333_333_5 } else { 0.014 } / n; for i in 0..3 { self.vel[i] += s[i] * k; } }
    }
    pub fn caixa(&self) -> [f64; 6] { let p = self.pos; [p[0] - 0.3, p[1], p[2] - 0.3, p[0] + 0.3, p[1] + self.altura(), p[2] + 0.3] }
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
        if !self.voando { self.vel[1] = crate::oceano::bolha(m, self.pos, self.vel[1]); if matches!(id(m.bloco(crate::bichos::bloco_em([self.pos[0], self.pos[1] + 0.2, self.pos[2]]))), BOLHAS | REDEMOINHO) { self.queda = 0.0; } }
        self.postura_do_corpo(m); let (y0, y1) = if self.encolhe > 1.0 { (0.1, 0.5) } else { (0.4, 1.4) };
        let agua = self.toca(m, y0, y1, |e| agua_id(id(e))); let lava = self.toca(m, y0, y1, |e| matches!(id(e), LAVA | LAVA_CORRE)); self.na_agua = agua; if !self.voando { self.puxa(m, false); self.puxa(m, true); }
        let pes = BlockPos { x: floor_i32(self.pos[0]), y: floor_i32(self.pos[1]), z: floor_i32(self.pos[2]) }; let escada = id(m.bloco(pes)) == ESCADA_MAO;
        let k = 0.98 * if self.curvado() { 0.3 + self.poder.leve as f32 } else { 1.0 }; let mel = |p: BlockPos| matches!(id(m.bloco(p)), 562); let preso: Option<[f64; 3]> = match id(m.bloco(pes)) { _ if self.voando => None, TEIA => Some([0.25, 0.05, 0.25]), 606 => Some([0.8, 0.75, 0.8]), _ => None }; let poder = self.poder;
        let piso = BlockPos { y: floor_i32(self.pos[1] - 0.500_001), ..pes }; let atrito: f64 = if self.no_chao { 0.91 * match id(m.bloco(piso)) { GELO | 174 => 0.98, 526 => 0.989, SLIME => 0.8, _ => 0.6 } } else { 0.91 };
        let corre = if self.correndo { 1.3 } else { 1.0 }; let fundo = poder.fundo * if self.no_chao { 1.0 } else { 0.5 }; let almas = poder.almas > 0.0 && matches!(id(m.bloco(piso)), AREIA_ALMAS | 557);
        let a = if self.voando { 0.05 * if self.correndo { 2.0 } else { 1.0 } } else if agua { 0.02 + (0.1 * (1.0 + poder.veloz) - 0.02) * fundo } else if lava { 0.02 } else if self.no_chao { 0.1 * corre * (1.0 + poder.veloz + if almas { poder.almas } else { 0.0 }) * if atrito > 0.61 { 0.216 / (atrito / 0.91 * atrito / 0.91 * atrito / 0.91) } else { 1.0 } } else { 0.02 * corre };
        self.espera_pulo = self.espera_pulo.saturating_sub(1);
        if self.voando { self.vel[1] += 0.15 * (f64::from(u8::from(self.pulando)) - f64::from(u8::from(self.agachado))); }
        else if (agua || lava) && self.pulando { self.vel[1] += 0.04; } else if agua && self.agachado { self.vel[1] -= 0.04; }
        else if self.pulando && self.no_chao && self.espera_pulo == 0 { let pulo = 0.42 * if mel(pes) || mel(piso) { 0.5 } else { 1.0 } + poder.salto; self.vel[1] = pulo; self.espera_pulo = 10; if self.correndo { let r = f64::from(self.yaw).to_radians(); self.vel[0] -= libm::sin(r) * 0.2; self.vel[2] += libm::cos(r) * 0.2; } }
        if !self.pulando { self.espera_pulo = 0; }
        if self.nadando { let y = -libm::sin(f64::from(self.pitch).to_radians()); let cima = BlockPos { y: floor_i32(self.pos[1] + 0.9), ..pes }; if y <= 0.0 || self.pulando || agua_id(id(m.bloco(cima))) { self.vel[1] += (y - self.vel[1]) * if y < -0.2 { 0.085 } else { 0.06 }; } }
        let (x, z) = (f64::from(mover[0] * k) * a, f64::from(mover[1] * k) * a); let r = f64::from(self.yaw).to_radians(); let (s, c) = (libm::sin(r), libm::cos(r));
        self.vel[0] += x * c - z * s; self.vel[2] += z * c + x * s;
        if escada && !self.voando { self.vel[0] = self.vel[0].clamp(-0.15, 0.15); self.vel[2] = self.vel[2].clamp(-0.15, 0.15); self.vel[1] = self.vel[1].max(if self.agachado { 0.0 } else { -0.15 }); self.queda = 0.0; }
        let mut d = self.vel; if let Some(k) = preso { d = core::array::from_fn(|i| d[i] * k[i]); self.vel = [0.0; 3]; self.queda = 0.0; }
        if self.agachado && self.no_chao && !self.voando { self.segura_na_beirada(m, &mut d); }
        let alt = self.altura(); let (r, chao) = move_caixa(m, &mut self.pos, LARGURA, alt, d, 0.6, self.no_chao);
        self.no_chao = chao; self.andou += (r[0] * r[0] + r[2] * r[2]).sqrt();
        if agua || self.voando { self.queda = 0.0; } else if chao { self.bateu = self.queda + (-r[1]).max(0.0); self.queda = 0.0; let q = self.pos; let b = m.bloco(BlockPos { x: floor_i32(q[0]), y: floor_i32(q[1] - 0.2), z: floor_i32(q[2]) }); self.amorte = match id(b) { SLIME if !self.agachado => 0.0, FENO | 562 => 0.2, _ if m.reg.de(b).forma == Forma::Cama => 0.5, _ => 1.0 }; } else if r[1] < 0.0 { self.queda -= r[1]; }
        let bate = r[0] != d[0] || r[2] != d[2];
        let caiu = self.vel[1]; for i in 0..3 { if r[i] != d[i] { self.vel[i] = 0.0; } }
        if chao && !self.agachado && !self.voando && !agua && caiu < 0.0 { let q = self.pos; let b = m.bloco(BlockPos { x: floor_i32(q[0]), y: floor_i32(q[1] - 0.2), z: floor_i32(q[2]) }); if id(b) == SLIME { if caiu < -0.1 { self.vel[1] = -caiu; self.no_chao = false; } let k = 0.4 + caiu.abs().min(1.0) * 0.2; if caiu.abs() < 0.1 { self.vel[0] *= k; self.vel[2] *= k; } } else if m.reg.de(b).forma == Forma::Cama && caiu < -0.1 { self.vel[1] = -caiu * 0.75; self.no_chao = false; } }
        if bate && (r[0] * r[0] + r[2] * r[2]) < 1e-4 { self.correndo = false; }
        if escada && bate && !self.voando { self.vel[1] = 0.2; }
        if self.voando { self.vel[1] *= 0.6; if chao { self.voando = false; } }
        else if agua || lava {
            let f = if lava { 0.5 } else { let f = if self.correndo { 0.9 } else { 0.8 }; f + (0.546 - f) * fundo }; self.vel = [self.vel[0] * f, self.vel[1] * if lava { 0.5 } else { 0.8 }, self.vel[2] * f]; if lava { self.vel[1] -= 0.02; } else if !self.correndo { let g = if poder.lento && self.vel[1] <= 0.0 { 0.01 } else { 0.08 } / 16.0; self.vel[1] = if self.vel[1] <= 0.0 && (self.vel[1] - 0.005).abs() >= 0.003 && (self.vel[1] - g).abs() < 0.003 { -0.003 } else { self.vel[1] - g }; }
            if bate { let p = self.pos; let (x, y, z) = (p[0] + self.vel[0], p[1] + 0.6 + self.vel[1], p[2] + self.vel[2]); let sobe = Jogador { pos: [x, y, z], ..*self }; if sobe.cabe(m, self.altura()) && !sobe.toca(m, 0.001, self.altura() - 0.001, |e| m.reg.de(e).forma == Forma::Liquido || crate::blocos::agua(e)) { self.vel[1] = 0.3; } }
            for i in 0..3 { if self.vel[i].abs() < 0.003 { self.vel[i] = 0.0; } } return; }
        else if poder.levita > 0.0 { self.vel[1] = (self.vel[1] + (0.05 * poder.levita - self.vel[1]) * 0.2) * 0.98; self.queda = 0.0; }
        else { if poder.lento { self.queda = 0.0; } self.vel[1] = (self.vel[1] - if poder.lento && self.vel[1] <= 0.0 { 0.01 } else { 0.08 }) * 0.98; if !self.no_chao && self.vel[1] < -0.08 && self.encosta_no_mel(m) { let v = self.vel; if v[1] < -0.13 { let k = -0.05 / v[1]; self.vel = [v[0] * k, -0.05, v[2] * k]; } else { self.vel[1] = -0.05; } self.queda = 0.0; } }
        let lerdo = |p: BlockPos| id(m.bloco(p)) == 562 || id(m.bloco(p)) == AREIA_ALMAS && poder.almas <= 0.0; let p = self.pos; let aqui = BlockPos { x: floor_i32(p[0]), y: floor_i32(p[1]), z: floor_i32(p[2]) }; let k = if !self.voando && (lerdo(aqui) || lerdo(BlockPos { y: floor_i32(p[1] - 0.500_001), ..aqui })) { 0.4 } else { 1.0 };
        self.vel[0] *= atrito * k; self.vel[2] *= atrito * k;
        for i in 0..3 { if self.vel[i].abs() < 0.003 { self.vel[i] = 0.0; } }
    }
    fn encosta_no_mel(&self, m: &Mundo) -> bool { let p = self.pos; let y = floor_i32(p[1] + 0.3); [[0.37, 0.0], [-0.37, 0.0], [0.0, 0.37], [0.0, -0.37]].iter().any(|d| id(m.bloco(BlockPos { x: floor_i32(p[0] + d[0]), y, z: floor_i32(p[2] + d[1]) })) == 562) }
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
    fn nada_deitado_rasteja_e_nao_levanta_sem_espaco() {
        let mut m = chao(); for x in -8..9 { for z in -2..40 { for y in 4..10 { m.poe(BlockPos { x, y, z }, e(AGUA, 0)); } } } let mut p = Jogador { pos: [0.5, 6.0, 0.5], antes: [0.5, 6.0, 0.5], ..Default::default() };
        let v = anda(&m, p, [0.0, 1.0], 60).blocos_por_segundo(); assert!((v - 1.96).abs() < 0.01, "{v}"); p.correndo = true; let q = anda(&m, p, [0.0, 1.0], 80); assert!(q.nadando && (q.altura() - 0.6).abs() < 1e-9 && (q.blocos_por_segundo() - 3.92).abs() < 0.05, "{} {}", q.blocos_por_segundo(), q.altura());
        let mut m = chao(); for x in -2..3 { for z in 2..9 { m.poe(BlockPos { x, y: 5, z }, e(PEDRA, 0)); } } let q = anda(&m, j(), [0.0, 1.0], 60); assert!(q.pos[2] < 1.71, "em pé não entra"); let t = anda(&m, Jogador { pos: [0.5, 4.0, 5.5], ..j() }, [0.0, 0.0], 5); assert!((t.altura() - 0.6).abs() < 1e-9, "rasteja num vão de um bloco"); assert!((t.olho(1.0)[1] - 4.4).abs() < 0.1);
        let mut m = chao(); m.poe(BlockPos { x: 0, y: 5, z: 0 }, e(LAJE, 8)); let t = anda(&m, j(), [0.0; 2], 9); assert!((t.altura() - 1.5).abs() < 1e-9 && (t.olho(1.0)[1] - 5.27).abs() < 1e-6, "{}", t.olho(1.0)[1]);
    }
    #[test]
    fn correnteza_leva_e_slime_quica() {
        let mut m = chao(); for x in -1..2 { for z in 0..8 { m.poe(BlockPos { x, y: 4, z }, e(AGUA_CORRE, z as u16)); m.poe(BlockPos { x, y: 5, z }, e(AGUA_CORRE, z as u16)); } } let q = anda(&m, Jogador { pos: [0.5, 4.0, 1.5], ..j() }, [0.0; 2], 40); assert!(q.pos[2] > 2.0, "{:?}", q.pos);
        let mut m = chao(); m.poe(BlockPos { x: 0, y: 3, z: 0 }, e(SLIME, 0)); let mut p = Jogador::em([0.5, 14.0, 0.5]); let (mut alto, mut bateu) = (0.0f64, false); for _ in 0..80 { p.tick([0.0; 2], &m); bateu |= p.bateu > 0.0; if bateu { alto = alto.max(p.pos[1]); } } assert!(alto > 9.0 && p.amorte == 0.0, "{alto}");
        for (b, v) in [(562u16, 2.508), (AREIA_ALMAS, 2.508), (SLIME, 3.04), (GELO, 4.157)] { let mut m = chao(); for x in -30..31 { for z in -30..31 { m.poe(BlockPos { x, y: 3, z }, e(b, 0)); } } let q = anda(&m, Jogador { no_chao: true, ..Jogador::em([0.5, 4.0, 0.5]) }, [0.0, 1.0], 90); std::println!("{b}: {} de {v}", q.blocos_por_segundo()); }
    }
    #[test]
    fn efeitos_mudam_o_passo_e_o_pulo() {
        let m = chao(); let q = anda(&m, Jogador { poder: Poder { veloz: 0.2, ..Default::default() }, ..j() }, [0.0, 1.0], 100); assert!((q.blocos_por_segundo() - 5.181).abs() < 0.01); let mut p = Jogador { pulando: true, poder: Poder { salto: 0.1, ..Default::default() }, ..j() }; let mut alto = 0.0f64; for _ in 0..14 { p.tick([0.0; 2], &m); alto = alto.max(p.pos[1] - 4.0); } assert!((alto - 1.836).abs() < 0.01, "{alto}");
        let mut p = Jogador { poder: Poder { lento: true, ..Default::default() }, ..Jogador::em([0.5, 14.0, 0.5]) }; let mut b = 0.0f64; for _ in 0..400 { p.tick([0.0; 2], &m); b = b.max(p.bateu); } assert!(p.no_chao && b < 0.5);
    }
    #[test]
    fn escada_sobe() { let mut m = chao(); for y in 4..12 { m.poe(BlockPos { x: 0, y, z: 1 }, e(PEDRA, 0)); m.poe(BlockPos { x: 0, y, z: 0 }, e(ESCADA_MAO, 2)); } assert!(anda(&m, j(), [0.0, 1.0], 60).pos[1] > 8.0); }
}
