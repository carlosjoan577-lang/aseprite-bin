//! Corpos de criaturas e do jogador: caixas com a textura dobrada como no Java, medidas em 1/16 com y para baixo.
use crate::{bichos::{Bicho, Tipo, volta}, cena::{CANTOS, SOMBRA}, gui::{Vert, cor}, itens::Pilha, mat4::{Mat4, escala, gira, move_por, vezes, aplica}, modelo::escurece};
use alloc::vec::Vec;
/// Peles na folha: 8 por linha, 64x32 cada, abaixo do título.
pub const PELE: u8 = 0; pub const TOPO: f32 = 96.0; pub const ARMADURAS: u8 = 11; pub const PELES: u8 = 21; pub const N_PELES: u8 = 4; pub const FLECHA: u8 = 29;
/// Altura da folha na GPU: as peles do pacote em cima e 32 casas de 64x64 para skins embaixo.
pub const FOLHA: f32 = 512.0; pub const SKINS: usize = 256; pub const SKIN: u8 = 128; pub const FINO: u8 = 64;
#[derive(Clone, Copy)]
struct Peca { pele: u8, uv: [f32; 2], de: [f32; 3], tam: [f32; 3], infla: f32, pivo: [f32; 3], rot: [f32; 3], espelho: bool, cor: u32 }
const fn pc(uv: [f32; 2], de: [f32; 3], tam: [f32; 3], pivo: [f32; 3]) -> Peca { Peca { pele: 0, uv, de, tam, infla: 0.0, pivo, rot: [0.0; 3], espelho: false, cor: !0 } }
/// O que muda de um quadro para outro.
#[derive(Clone, Copy, Debug)]
pub struct Pose { pub anda: f32, pub quanto: f32, /// Cabeça em relação ao corpo, em graus
    pub cabeca: [f32; 2], pub tempo: f32, /// Golpe de 0 a 1
    pub golpe: f32, pub agachado: bool, pub sentado: bool, pub segura: bool, pub mira: bool, pub armadura: [Pilha; 4], pub pele: u8, /// Quanto está deitado nadando, de 0 a 1
    pub nado: f32 }
impl Default for Pose { fn default() -> Self { Self { anda: 0.0, quanto: 0.0, cabeca: [0.0; 2], tempo: 0.0, golpe: 0.0, agachado: false, sentado: false, segura: false, mira: false, armadura: [crate::itens::NADA; 4], pele: PELE, nado: 0.0 } } }
fn caixa(p: &Peca, m: &Mat4, luz: f32, cor_: u32, v: &mut Vec<Vert>) {
    let m = vezes(m, &vezes(&move_por(p.pivo), &vezes(&gira(2, p.rot[2]), &vezes(&gira(1, p.rot[1]), &gira(0, p.rot[0]))))); let [dx, dy, dz] = p.tam; let base = if p.pele & SKIN != 0 { [(p.pele % 8) as f32 * 64.0, (SKINS + usize::from(p.pele % 32 / 8) * 64) as f32] } else { [(p.pele % 8) as f32 * 64.0, TOPO + (p.pele / 8) as f32 * 32.0] };
    for (f, c) in CANTOS.iter().enumerate() {
        // y para baixo: a face de cima do corpo é a de menor y
        let g = if p.espelho && f > 3 { 9 - f } else { f }; let (u, w, l, a) = match g { 0 => (dz, 0.0, dx, dz), 1 => (dz + dx, 0.0, dx, dz), 2 => (dz, dz, dx, dy), 3 => (dz + dx + dz, dz, dx, dy), 4 => (0.0, dz, dz, dy), _ => (dz + dx, dz, dz, dy) };
        let s = SOMBRA[[1, 0, 2, 3, 4, 5][f]].max(0.55) * luz;
        for q in c {
            let [x, y, z] = q.map(|v| v as f32); let mut s1 = match f { 3 => 1.0 - x, 4 => 1.0 - z, 5 => z, _ => x }; if p.espelho { s1 = 1.0 - s1; } let t = if f < 2 { 1.0 - z } else { y };
            let k: [f32; 3] = core::array::from_fn(|i| p.de[i] - p.infla + q[i] as f32 * (p.tam[i] + 2.0 * p.infla)); let r = aplica(&m, k); let e = 0.02; let (tu, tv) = (base[0] + p.uv[0] + u + (s1 * l).clamp(e, l - e), base[1] + p.uv[1] + w + (t * a).clamp(e, a - e));
            v.push(Vert { p: [r[0], r[1], r[2]], uv: [tu / 512.0, tv / FOLHA], c: cor(escurece(crate::corpo::mistura(p.cor, cor_), s)) });
        }
    }
}
pub fn mistura(a: u32, b: u32) -> u32 { let f = |s: u32| ((a >> s & 255) * (b >> s & 255) / 255) << s; 0xFF00_0000 | f(16) | f(8) | f(0) }
const CORES_LA: [u32; 16] = [0xE9ECEC, 0xF07613, 0xBD44B3, 0x3AAFD9, 0xF8C627, 0x70B919, 0xED8DAC, 0x3E4447, 0x8E8E86, 0x158991, 0x792AAC, 0x35399D, 0x724728, 0x546D1B, 0xA12722, 0x141519];
fn gente(p: &Pose, magro: bool) -> Vec<Peca> {
    let (s, c) = (libm::sinf(p.anda * 0.6662), libm::cosf(p.anda * 0.6662)); let _ = s; let q = p.quanto; let cab = [p.cabeca[1].to_radians(), p.cabeca[0].to_radians(), 0.0]; let pi = core::f32::consts::PI;
    let mut b = [-c * 2.0 * q * 0.5, c * 2.0 * q * 0.5]; let mut by = [0.0, 0.0]; let mut bz = [libm::cosf(p.tempo * 0.09) * 0.05 + 0.05, -libm::cosf(p.tempo * 0.09) * 0.05 - 0.05]; let mut corpo = 0.0; if p.segura { b[0] = b[0] * 0.5 - pi / 10.0; } b[0] += libm::sinf(p.tempo * 0.067) * 0.05; b[1] -= libm::sinf(p.tempo * 0.067) * 0.05;
    if p.golpe > 0.0 { corpo = libm::sinf(libm::sqrtf(p.golpe) * pi * 2.0) * 0.2; by = [corpo * 2.0, corpo]; b[1] += corpo; let f = 1.0 - (1.0 - p.golpe) * (1.0 - p.golpe) * (1.0 - p.golpe) * (1.0 - p.golpe); b[0] -= libm::sinf(f * pi) * 1.2 + libm::sinf(p.golpe * pi) * -(cab[0] - 0.7) * 0.75; bz[0] += libm::sinf(p.golpe * pi) * -0.4; }
    if p.mira { b = [-pi / 2.0 + cab[0]; 2]; by = [-0.1 + cab[1], 0.5 + cab[1]]; }
    let (mut cy, mut cx, mut pz, mut py) = (0.0, 0.0, 0.0, 12.0); if p.agachado { cx = 0.5; b[0] += 0.4; b[1] += 0.4; pz = 4.0; py = 9.0; cy = 1.0; }
    // nado: braçada de 26 passos (abre, puxa e volta) e pernas em batida curta
    let n = p.nado; let mut pernas = [c * 1.4 * q, -c * 1.4 * q]; let mut cab = cab; if n > 0.0 {
        let f = libm::fmodf(p.anda, 26.0); let arco = |v: f32| (v * v - 65.0 * v) / -714.0; let (x, e, d) = if f < 14.0 { (0.0, pi + 1.870_796_4 * arco(f), pi - 1.870_796_4 * arco(f)) } else if f < 22.0 { let k = (f - 14.0) / 8.0; (pi / 2.0 * k, 5.012_389 - 1.870_796_4 * k, 1.270_796_3 + 1.870_796_4 * k) } else { (pi / 2.0 * (1.0 - (f - 22.0) / 4.0), pi, pi) };
        let m = |a: f32, b: f32| a + (b - a) * n; if p.golpe <= 0.0 { b[0] = m(b[0], x); by[0] = m(by[0], pi); bz[0] = m(bz[0], d); } b[1] = m(b[1], x); by[1] = m(by[1], pi); bz[1] = m(bz[1], e); let r = p.anda * 0.333_333_34; pernas = [m(pernas[0], 0.3 * libm::cosf(r)), m(pernas[1], -0.3 * libm::cosf(r))]; cab[0] = m(cab[0], -pi / 4.0);
    }
    let l = if magro { 2.0 } else { 4.0 }; let pivo = [[-5.0 * libm::cosf(corpo), 2.0, libm::sinf(corpo) * 5.0], [5.0 * libm::cosf(corpo), 2.0, -libm::sinf(corpo) * 5.0]];
    let mut v = alloc::vec![
        Peca { rot: cab, ..pc([0.0, 0.0], [-4.0, -8.0, -4.0], [8.0; 3], [0.0, cy, 0.0]) }, Peca { rot: [cx, corpo, 0.0], ..pc([16.0, 16.0], [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0], [0.0; 3]) },
        Peca { rot: [b[0], by[0], bz[0]], ..pc([40.0, 16.0], if magro { [-1.0, -2.0, -1.0] } else { [-3.0, -2.0, -2.0] }, [l, 12.0, l], pivo[0]) }, Peca { rot: [b[1], by[1], bz[1]], espelho: true, ..pc([40.0, 16.0], if magro { [-1.0, -2.0, -1.0] } else { [-1.0, -2.0, -2.0] }, [l, 12.0, l], pivo[1]) },
        Peca { rot: [pernas[0], 0.0, 0.0], ..pc([0.0, 16.0], if magro { [-1.0, 0.0, -1.0] } else { [-2.0, 0.0, -2.0] }, [l, 12.0, l], [-if magro { 2.0 } else { 1.9 }, py, pz]) }, Peca { rot: [pernas[1], 0.0, 0.0], espelho: true, ..pc([0.0, 16.0], if magro { [-1.0, 0.0, -1.0] } else { [-2.0, 0.0, -2.0] }, [l, 12.0, l], [if magro { 2.0 } else { 1.9 }, py, pz]) }];
    if p.sentado { v[4].rot = [-1.413_716_7, 0.314_159_3, 0.078_539_8]; v[5].rot = [-1.413_716_7, -0.314_159_3, -0.078_539_8]; v[2].rot[0] -= 0.628; v[3].rot[0] -= 0.628; } if !magro { v.push(Peca { infla: 0.5, uv: [32.0, 0.0], ..v[0] }); } v
}
/// Peças da armadura por cima do corpo: capacete, peitoral, calça e botas.
fn veste(p: &Pose, v: &mut Vec<Peca>) {
    let base: Vec<Peca> = v[..6].to_vec();
    for (n, i) in p.armadura.iter().enumerate() { if i.vazia() { continue; } let k = match i.id { 298..=301 => 0, 302..=305 => 1, 306..=309 => 2, 310..=313 => 4, 314..=317 => 3, 473..=476 => 7, 482..=485 => 8, _ => continue }; let camada = u8::from(n == 2); let c = if k == 0 { 0xFFA0_6540 } else { !0 };
        for (j, uv) in match n { 0 => &[(0usize, [0.0f32, 0.0f32])][..], 1 => &[(1, [16.0, 16.0]), (2, [40.0, 16.0]), (3, [40.0, 16.0])], 2 => &[(1, [16.0, 16.0]), (4, [0.0, 16.0]), (5, [0.0, 16.0])], _ => &[(4, [0.0, 16.0]), (5, [0.0, 16.0])] } { v.push(Peca { pele: ARMADURAS + k * 2 + camada, uv: *uv, infla: if n == 2 { 0.5 } else { 1.0 }, cor: c, ..base[*j] }); }
    }
}
fn quatro(alt: f32, z: [f32; 2], x: f32, p: &Pose) -> Vec<Peca> { let c = libm::cosf(p.anda * 0.6662) * 1.4 * p.quanto; [(-x, z[0], c), (x, z[0], -c), (-x, z[1], -c), (x, z[1], c)].into_iter().map(|(x, z, r)| Peca { rot: [r, 0.0, 0.0], ..pc([0.0, 16.0], [-2.0, 0.0, -2.0], [4.0, alt, 4.0], [x, 24.0 - alt, z]) }).collect() }
fn pecas(b: &Bicho, p: &Pose) -> Vec<Peca> {
    let cab = [p.cabeca[1].to_radians(), p.cabeca[0].to_radians(), 0.0]; let deita = [core::f32::consts::FRAC_PI_2, 0.0, 0.0]; let mut v;
    match b.tipo {
        Tipo::Porco => { v = quatro(6.0, [7.0, -5.0], 3.0, p); v.push(Peca { rot: deita, ..pc([28.0, 8.0], [-5.0, -10.0, -7.0], [10.0, 16.0, 8.0], [0.0, 11.0, 2.0]) }); for q in [pc([0.0, 0.0], [-4.0, -4.0, -8.0], [8.0; 3], [0.0, 12.0, -6.0]), pc([16.0, 16.0], [-2.0, 0.0, -9.0], [4.0, 3.0, 1.0], [0.0, 12.0, -6.0])] { v.push(Peca { rot: cab, ..q }); } }
        Tipo::Vaca => { v = quatro(12.0, [7.0, -6.0], 4.0, p); for q in [pc([18.0, 4.0], [-6.0, -10.0, -7.0], [12.0, 18.0, 10.0], [0.0, 5.0, 2.0]), pc([52.0, 0.0], [-2.0, 2.0, -8.0], [4.0, 6.0, 1.0], [0.0, 5.0, 2.0])] { v.push(Peca { rot: deita, ..q }); } for q in [pc([0.0, 0.0], [-4.0, -4.0, -6.0], [8.0, 8.0, 6.0], [0.0, 4.0, -8.0]), pc([22.0, 0.0], [-5.0, -5.0, -4.0], [1.0, 3.0, 1.0], [0.0, 4.0, -8.0]), pc([22.0, 0.0], [4.0, -5.0, -4.0], [1.0, 3.0, 1.0], [0.0, 4.0, -8.0])] { v.push(Peca { rot: cab, ..q }); } }
        Tipo::Ovelha => {
            v = quatro(12.0, [7.0, -5.0], 3.0, p); let lisa: Vec<Peca> = v.iter().map(|q| Peca { tam: [4.0, 6.0, 4.0], infla: 0.5, ..*q }).collect(); v.push(Peca { rot: deita, ..pc([28.0, 8.0], [-4.0, -10.0, -7.0], [8.0, 16.0, 6.0], [0.0, 5.0, 2.0]) }); v.push(Peca { rot: cab, ..pc([0.0, 0.0], [-3.0, -4.0, -6.0], [6.0, 6.0, 8.0], [0.0, 6.0, -8.0]) });
            if !b.tosada { let mut l = lisa; l.push(Peca { rot: deita, infla: 1.75, ..pc([28.0, 8.0], [-4.0, -10.0, -7.0], [8.0, 16.0, 6.0], [0.0, 5.0, 2.0]) }); l.push(Peca { rot: cab, infla: 0.6, ..pc([0.0, 0.0], [-3.0, -4.0, -4.0], [6.0; 3], [0.0, 6.0, -8.0]) }); v.extend(l.into_iter().map(|q| Peca { pele: 1, cor: 0xFF00_0000 | CORES_LA[b.cor as usize & 15], ..q })); }
        }
        Tipo::Galinha => {
            let c = libm::cosf(p.anda * 0.6662) * 1.4 * p.quanto; let asa = if b.no_chao { 0.0 } else { libm::sinf(p.tempo) * 0.5 + 1.0 }; v = alloc::vec![Peca { rot: deita, ..pc([0.0, 9.0], [-3.0, -4.0, -3.0], [6.0, 8.0, 6.0], [0.0, 16.0, 0.0]) }, Peca { rot: [c, 0.0, 0.0], ..pc([26.0, 0.0], [-1.0, 0.0, -3.0], [3.0, 5.0, 3.0], [-2.0, 19.0, 1.0]) }, Peca { rot: [-c, 0.0, 0.0], ..pc([26.0, 0.0], [-1.0, 0.0, -3.0], [3.0, 5.0, 3.0], [1.0, 19.0, 1.0]) },
                Peca { rot: [0.0, 0.0, asa], ..pc([24.0, 13.0], [0.0, 0.0, -3.0], [1.0, 4.0, 6.0], [-4.0, 13.0, 0.0]) }, Peca { rot: [0.0, 0.0, -asa], ..pc([24.0, 13.0], [-1.0, 0.0, -3.0], [1.0, 4.0, 6.0], [4.0, 13.0, 0.0]) }];
            for q in [pc([0.0, 0.0], [-2.0, -6.0, -2.0], [4.0, 6.0, 3.0], [0.0, 15.0, -4.0]), pc([14.0, 0.0], [-2.0, -4.0, -4.0], [4.0, 2.0, 2.0], [0.0, 15.0, -4.0]), pc([14.0, 4.0], [-1.0, -2.0, -3.0], [2.0, 2.0, 2.0], [0.0, 15.0, -4.0])] { v.push(Peca { rot: cab, ..q }); }
        }
        Tipo::Creeper => { let c = libm::cosf(p.anda * 0.6662) * 1.4 * p.quanto; v = [(-2.0, 4.0, c), (2.0, 4.0, -c), (-2.0, -4.0, -c), (2.0, -4.0, c)].into_iter().map(|(x, z, r)| Peca { rot: [r, 0.0, 0.0], ..pc([0.0, 16.0], [-2.0, 0.0, -2.0], [4.0, 6.0, 4.0], [x, 18.0, z]) }).collect(); v.push(pc([16.0, 16.0], [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0], [0.0, 6.0, 0.0])); v.push(Peca { rot: cab, ..pc([0.0, 0.0], [-4.0, -8.0, -4.0], [8.0; 3], [0.0, 6.0, 0.0]) }); }
        Tipo::Aranha => {
            v = alloc::vec![Peca { rot: cab, ..pc([32.0, 4.0], [-4.0, -4.0, -8.0], [8.0; 3], [0.0, 15.0, -3.0]) }, pc([0.0, 0.0], [-3.0; 3], [6.0; 3], [0.0, 15.0, 0.0]), pc([0.0, 12.0], [-5.0, -4.0, -6.0], [10.0, 8.0, 12.0], [0.0, 15.0, 9.0])]; let pi = core::f32::consts::PI; let a = p.anda * 0.6662;
            for i in 0..4 { let f = i as f32; let (y, z) = ([pi / 4.0, pi / 8.0, -pi / 8.0, -pi / 4.0][i], [pi / 4.0, 0.581_194_64, 0.581_194_64, pi / 4.0][i]); let fase = [0.0, pi, pi / 2.0, pi * 1.5][i]; let (dy, dz) = (-(libm::cosf(a * 2.0 + fase) * 0.4) * p.quanto, (libm::sinf(a + fase) * 0.4).abs() * p.quanto);
                v.push(Peca { rot: [0.0, y + dy, -z + dz], ..pc([18.0, 0.0], [-15.0, -1.0, -1.0], [16.0, 2.0, 2.0], [-4.0, 15.0, 2.0 - f]) }); v.push(Peca { rot: [0.0, -y - dy, z - dz], ..pc([18.0, 0.0], [-1.0, -1.0, -1.0], [16.0, 2.0, 2.0], [4.0, 15.0, 2.0 - f]) }); }
        }
        _ => { v = gente(&Pose { mira: p.mira, golpe: 0.0, ..*p }, b.tipo == Tipo::Esqueleto); if b.tipo == Tipo::Zumbi { let g = libm::sinf(p.golpe * core::f32::consts::PI); for (n, q) in v[2..4].iter_mut().enumerate() { let s = if n == 0 { 1.0 } else { -1.0 }; q.rot = [-core::f32::consts::FRAC_PI_2 + g * 1.2 - libm::sinf((1.0 - (1.0 - p.golpe) * (1.0 - p.golpe)) * core::f32::consts::PI) * 0.4 + s * libm::sinf(p.tempo * 0.067) * 0.05, -s * (0.1 - g * 0.6), s * (libm::cosf(p.tempo * 0.09) * 0.05 + 0.05)]; } } }
    }
    let pele = [2, 3, 4, 5, 6, 7, 8, 9][b.tipo.0 as usize]; for q in &mut v { q.pele = if q.pele == 1 { 1 } else if b.tipo == Tipo::Ovelha { 2 } else { pele }; } v
}
/// Do corpo (1/16, y para baixo, frente em -z) para o mundo, com os pés na origem.
fn base(yaw: f32, tam: f32) -> Mat4 { let k = tam / 16.0; vezes(&gira(1, (180.0 - yaw).to_radians()), &vezes(&escala([-k, -k, k]), &move_por([0.0, -24.0, 0.0]))) }
/// Criatura com os pés em `pes`, relativos à câmera. Devolve o braço direito, para o que ela segura.
pub fn bicho(b: &Bicho, pes: [f32; 3], parcial: f32, luz: f32, v: &mut Vec<Vert>) -> Mat4 {
    let yaw = b.yaw_antes + volta(b.yaw - b.yaw_antes) * parcial; let vivo = b.vida > 0.0; let cab = if vivo { [volta(b.olha[0] - yaw).clamp(-75.0, 75.0), b.olha[1].clamp(-40.0, 40.0)] } else { [0.0; 2] };
    let p = Pose { anda: b.anda - b.quanto * (1.0 - parcial), quanto: b.quanto, cabeca: cab, tempo: b.idade as f32 + parcial, golpe: if b.braco > 0 && b.tipo == Tipo::Zumbi { ((6 - b.braco.min(6)) as f32 + parcial) / 6.0 } else { 0.0 }, mira: b.tipo == Tipo::Esqueleto, ..Default::default() };
    let mut tam = if b.cresce < 0 { 0.5 } else { 1.0 }; let mut c = if b.golpe > 0 || !vivo { 0xFFFF_7070 } else { !0 }; if b.pavio > 0 { let f = b.pavio as f32 / 30.0; tam *= 1.0 + f * f * 0.25; if b.pavio / 4 % 2 == 1 { c = 0xFFFF_FFFF; } }
    let cai = if vivo { 0.0 } else { libm::sqrtf(((b.morte as f32 + parcial - 1.0) / 20.0 * 1.6).clamp(0.0, 1.0)) * core::f32::consts::FRAC_PI_2 }; let luz = if b.pavio > 0 && b.pavio / 4 % 2 == 1 { 1.6 } else { luz };
    let m = vezes(&move_por(pes), &vezes(&base(yaw, tam), &vezes(&move_por([0.0, 24.0, 0.0]), &vezes(&gira(2, cai), &move_por([0.0, -24.0, 0.0]))))); let ps = pecas(b, &p); for q in &ps { caixa(q, &m, luz, c, v); }
    if b.tipo == Tipo::Aranha { caixa(&Peca { pele: 10, infla: 0.02, ..ps[0] }, &m, 1.4, !0, v); } braco(&m, &ps)
}
fn braco(m: &Mat4, ps: &[Peca]) -> Mat4 { let Some(q) = ps.get(2) else { return *m }; vezes(m, &vezes(&move_por(q.pivo), &vezes(&gira(2, q.rot[2]), &vezes(&gira(1, q.rot[1]), &gira(0, q.rot[0]))))) }
/// Posições de item dos modelos do Java.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Jeito { Bloco, Item, Ferramenta, Arco, /// Só a mão: quem desenha tem as próprias medidas
    Mao }
/// Item na mão de um corpo: do espaço do item (0 a 1) para o do braço.
pub fn na_mao(b: &Mat4, jeito: Jeito, esquerda: bool) -> Mat4 {
    let g = |e, a: f32| gira(e, a.to_radians()); let m = vezes(b, &vezes(&escala([16.0; 3]), &vezes(&g(0, -90.0), &vezes(&g(1, 180.0), &move_por([if esquerda { -1.0 } else { 1.0 } / 16.0, 0.125, -0.625])))));
    let d = match jeito { Jeito::Mao => return m, Jeito::Bloco => vezes(&move_por([0.0, 2.5 / 16.0, 0.0]), &vezes(&g(0, 75.0), &vezes(&g(1, 45.0), &escala([0.375; 3])))), Jeito::Ferramenta => vezes(&move_por([0.0, 4.0 / 16.0, 0.5 / 16.0]), &vezes(&g(1, -90.0), &vezes(&g(2, 55.0), &escala([0.85; 3])))), Jeito::Arco => vezes(&move_por([if esquerda { 1.0 } else { -1.0 } / 16.0, -2.0 / 16.0, 2.5 / 16.0]), &vezes(&g(0, -80.0), &vezes(&g(1, if esquerda { 280.0 } else { 260.0 }), &vezes(&g(2, -40.0), &escala([0.9; 3]))))), Jeito::Item => vezes(&move_por([0.0, 3.0 / 16.0, 1.0 / 16.0]), &escala([0.55; 3])) }; vezes(&m, &vezes(&d, &move_por([-0.5; 3])))
}
/// Do corpo antigo para o de skin 64x64: lado esquerdo próprio, braços finos se for o caso e a segunda camada.
fn moderna(mut v: Vec<Peca>, pele: u8) -> Vec<Peca> {
    v.truncate(6); for (i, uv) in [(3, [32.0, 48.0]), (5, [16.0, 48.0])] { v[i].uv = uv; v[i].espelho = false; } if pele & FINO != 0 { for (i, x) in [(2, -2.0), (3, -1.0)] { v[i].tam[0] = 3.0; v[i].de[0] = x; } }
    for (i, uv, infla) in [(0, [32.0, 0.0], 0.5), (1, [16.0, 32.0], 0.25), (2, [40.0, 32.0], 0.25), (3, [48.0, 48.0], 0.25), (4, [0.0, 32.0], 0.25), (5, [0.0, 48.0], 0.25)] { v.push(Peca { uv, infla, ..v[i] }); } v
}
/// O jogador, com a pele e a armadura. Devolve o braço direito e o esquerdo.
/// Tomba o corpo em volta dos pés: 1 deita de bruços na direção de `yaw`, -1 deita de costas com a cabeça para trás.
pub fn deitado(yaw: f32, quanto: f32, nada: bool) -> Mat4 {
    let r = yaw.to_radians(); let f = [-libm::sinf(r), 0.0, libm::cosf(r)]; let a = quanto * core::f32::consts::FRAC_PI_2; let (s, c) = (libm::sinf(a), libm::cosf(a)); let l = [f[2], 0.0, -f[0]]; // `l` é o eixo de um lado ao outro
    let img = |v: [f32; 3]| { let (y, z, x) = (v[1], v[0] * f[0] + v[2] * f[2], v[0] * l[0] + v[2] * l[2]); let (y, z) = (y * c - z * s, y * s + z * c); [l[0] * x + f[0] * z, y, l[2] * x + f[2] * z] }; let (x, y, z) = (img([1.0, 0.0, 0.0]), img([0.0, 1.0, 0.0]), img([0.0, 0.0, 1.0]));
    let mut m = crate::mat4::UM; for i in 0..3 { m[i][0] = x[i]; m[i][1] = y[i]; m[i][2] = z[i]; } let q = quanto.abs(); let recua = if quanto < 0.0 { 1.5 } else { -0.9 }; for i in 0..3 { m[i][3] = f[i] * recua * q; } m[1][3] += q * if quanto < 0.0 { 0.125 } else if nada { 0.3 } else { 0.15 }; m
}
pub fn jogador(p: &Pose, m: &Mat4, yaw: f32, luz: f32, c: u32, v: &mut Vec<Vert>) -> [Mat4; 2] { let m = vezes(m, &base(yaw, 0.9375)); let mut ps = gente(p, false); let mut roupa = ps.clone(); veste(p, &mut roupa); if p.pele & SKIN != 0 { ps = moderna(ps, p.pele); } for q in &mut ps { q.pele = p.pele; } ps.extend_from_slice(&roupa[7..]); for q in &ps { caixa(q, &m, luz, c, v); } [braco(&m, &ps), braco(&m, &ps[1..])] }
/// Flecha como a do Java: quatro lâminas cruzadas ao longo de z e a pena atrás. `m` põe a ponta para +z.
pub fn flecha(m: &Mat4, luz: f32, v: &mut Vec<Vert>) {
    let k = 0.05625; let b = [(FLECHA % 8) as f32 * 64.0, TOPO + (FLECHA / 8) as f32 * 32.0]; let c = cor(escurece(!0, luz)); let m = vezes(m, &vezes(&gira(2, core::f32::consts::FRAC_PI_4), &vezes(&escala([k; 3]), &move_por([0.0, 0.0, -4.0]))));
    let mut face = |p: [[f32; 3]; 4], uv: [f32; 4]| for ordem in [[0, 1, 2, 3], [3, 2, 1, 0]] { for n in ordem { let q = aplica(&m, p[n]); let e = 0.03; let u = [[uv[0] + e, uv[1] + e], [uv[2] - e, uv[1] + e], [uv[2] - e, uv[3] - e], [uv[0] + e, uv[3] - e]][n]; v.push(Vert { p: [q[0], q[1], q[2]], uv: [(b[0] + u[0]) / 512.0, (b[1] + u[1]) / FOLHA], c }); } };
    face([[-2.0, -2.0, -7.0], [2.0, -2.0, -7.0], [2.0, 2.0, -7.0], [-2.0, 2.0, -7.0]], [0.0, 5.0, 5.0, 10.0]); face([[-2.0, 0.0, -8.0], [-2.0, 0.0, 8.0], [2.0, 0.0, 8.0], [2.0, 0.0, -8.0]], [0.0, 0.0, 16.0, 5.0]); face([[0.0, -2.0, -8.0], [0.0, -2.0, 8.0], [0.0, 2.0, 8.0], [0.0, 2.0, -8.0]], [0.0, 0.0, 16.0, 5.0]);
}
/// Só o braço direito, para a primeira pessoa.
pub fn braco_solto(pele: u8, m: &Mat4, luz: f32, v: &mut Vec<Vert>) {
    let (x, l) = if pele & SKIN != 0 && pele & FINO != 0 { (-2.0, 3.0) } else { (-3.0, 4.0) }; let b = Peca { pele, rot: [0.0, 0.0, 0.1], ..pc([40.0, 16.0], [x, -2.0, -2.0], [l, 12.0, 4.0], [-5.0, 2.0, 0.0]) }; caixa(&b, m, luz, !0, v); if pele & SKIN != 0 { caixa(&Peca { uv: [40.0, 32.0], infla: 0.25, ..b }, m, luz, !0, v); }
}
#[cfg(test)]
mod testes {
    use super::*; use crate::{bichos::{TIPOS, novo}, mat4::UM};
    #[test]
    fn corpos_fecham_e_olham_para_a_frente() {
        for t in TIPOS {
            let b = novo(t, [0.0; 3], 0.0); let mut v = Vec::new(); bicho(&b, [0.0; 3], 1.0, 1.0, &mut v); assert!(v.len() % 24 == 0); let (l, a, _, _) = t.medidas(); let alto = v.iter().map(|v| v.p[1]).fold(0.0f32, f32::max); let baixo = v.iter().map(|v| v.p[1]).fold(9.0f32, f32::min); assert!(baixo > -0.08 && baixo < 0.1, "{t:?} {baixo}"); assert!((f64::from(alto) - a).abs() < 0.35, "{t:?} {alto}"); let _ = l;
            assert!(v.iter().all(|v| (0.0..512.0).contains(&(v.uv[0] * 512.0)) && (TOPO..256.0).contains(&(v.uv[1] * FOLHA))));
            // toda face aponta para fora da própria caixa
            for c in v.chunks_exact(24) { let meio: [f32; 3] = core::array::from_fn(|i| c.iter().map(|v| v.p[i]).sum::<f32>() / 24.0); for q in c.chunks_exact(4) { let d = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]]; let (e, f) = (d(q[1].p, q[0].p), d(q[2].p, q[0].p)); let n = [e[1] * f[2] - e[2] * f[1], e[2] * f[0] - e[0] * f[2], e[0] * f[1] - e[1] * f[0]]; let k = d(core::array::from_fn(|i| (q[0].p[i] + q[2].p[i]) / 2.0), meio); assert!(n[0] * k[0] + n[1] * k[1] + n[2] * k[2] > 0.0, "{t:?}"); } }
        }
        // yaw 0 olha para +z: o focinho do porco fica à frente; yaw 90 olha para -x
        let mut v = Vec::new(); bicho(&novo(Tipo::Porco, [0.0; 3], 0.0), [0.0; 3], 1.0, 1.0, &mut v); assert!(v.iter().map(|v| v.p[2]).fold(0.0f32, f32::max) > 0.9); v.clear(); bicho(&novo(Tipo::Porco, [0.0; 3], 90.0), [0.0; 3], 1.0, 1.0, &mut v); assert!(v.iter().map(|v| v.p[0]).fold(0.0f32, f32::min) < -0.9);
        // o rosto (uv 8,8 da pele) está na frente do jogador, e o braço direito à direita dele
        let mut v = Vec::new(); jogador(&Pose::default(), &UM, 0.0, 1.0, !0, &mut v); assert_eq!(v.len(), 7 * 24); let f = &v[8..12]; assert!(f.iter().all(|q| q.p[2] > 0.2 && (8.0..=16.0).contains(&(q.uv[0] * 512.0)))); assert!(v[48..72].iter().map(|q| q.p[0]).sum::<f32>() < 0.0);
        let p = Pose { armadura: [crate::itens::p(306, 0, 1), crate::itens::p(311, 0, 1), crate::itens::NADA, crate::itens::p(301, 0, 1)], ..Default::default() }; v.clear(); jogador(&p, &UM, 0.0, 1.0, !0, &mut v); assert_eq!(v.len(), (7 + 1 + 3 + 2) * 24);
        // skin: seis partes e seis camadas, tudo dentro da casa dela; a armadura continua por cima
        let mut xs = Vec::new(); for pele in [SKIN | 9, SKIN | FINO | 9] { v.clear(); jogador(&Pose { pele, ..p }, &UM, 0.0, 1.0, !0, &mut v); assert_eq!(v.len(), (12 + 1 + 3 + 2) * 24); assert!(v[..12 * 24].iter().all(|q| (64.0..=128.0).contains(&(q.uv[0] * 512.0)) && (320.0..=384.0).contains(&(q.uv[1] * FOLHA)))); xs.push(v[48..72].iter().map(|q| q.p[0]).fold(0.0f32, f32::min)); } assert!((xs[1] - xs[0] - 0.9375 / 16.0).abs() < 0.01, "braço fino: {xs:?}");
    }
}
