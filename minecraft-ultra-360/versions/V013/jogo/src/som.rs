//! Sons: o jogo pede pelo nome, a mesa mistura as vozes em quadros de 256 amostras a 48 kHz. As gravações vêm de um pacote externo.
use crate::mundo::BlockPos;
use alloc::{string::String, vec::Vec};
#[derive(Clone, Debug)]
pub struct Pedido { pub nome: String, /// Nulo é som da tela, sem lugar
    pub pos: Option<[f64; 3]>, pub vol: f32, pub tom: f32 }
impl Pedido {
    pub fn novo(nome: &str, p: BlockPos, vol: f32, tom: f32) -> Self { Self { nome: nome.into(), pos: Some([f64::from(p.x) + 0.5, f64::from(p.y) + 0.5, f64::from(p.z) + 0.5]), vol, tom } }
    /// Nota do bloco musical: harpa, bumbo, caixa, chimbal ou baixo.
    pub fn nota(p: BlockPos, instrumento: u8, n: u8) -> Self { Self::novo(["nota_harpa", "nota_bumbo", "nota_caixa", "nota_chimbal", "nota_baixo"][instrumento.min(4) as usize], p, 1.0, libm::powf(2.0, (f32::from(n) - 12.0) / 12.0)) }
}
/// Gravação em IMA ADPCM de 4 bits, mono.
struct Faixa { nome: String, taxa: u32, n: u32, ini: usize, /// De que pacote
    b: usize }
struct Voz { f: usize, i: u32, fase: f32, passo: f32, vol: [f32; 2], est: (i32, i32), agora: f32, antes: f32 }
#[derive(Default)]
pub struct Mesa { faixas: Vec<Faixa>, dados: Vec<Vec<u8>>, vozes: Vec<Voz>, giro: u32, /// De 0 a 1
    pub volume: f32, pub volume_musica: f32, musica: Option<(Faixa, Vec<u8>, Voz)> }
const PASSOS: [i32; 89] = [7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767];
fn decifra((v, k): (i32, i32), n: u8) -> (i32, i32) { let s = PASSOS[k as usize]; let mut d = s >> 3; if n & 1 != 0 { d += s >> 2; } if n & 2 != 0 { d += s >> 1; } if n & 4 != 0 { d += s; } let v = (v + if n & 8 != 0 { -d } else { d }).clamp(-32768, 32767); (v, (k + [-1, -1, -1, -1, 2, 4, 6, 8][(n & 7) as usize]).clamp(0, 88)) }
impl Mesa {
    /// Lê "U3S1", quantidade e, por som, nome de 24 letras, taxa, amostras e início; depois os dados.
    pub fn abre(d: Vec<u8>) -> Option<Self> {
        let u = |i: usize| d.get(i..i + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]])); if d.get(..4)? != b"U3S1" { return None; } let n = u(4)? as usize; if n > 4096 { return None; } let mut f = Vec::new();
        for i in 0..n { let o = 8 + i * 36; let nome = d.get(o..o + 24)?; let nome = String::from_utf8(nome.iter().copied().take_while(|c| *c != 0).collect()).ok()?; let (taxa, q, ini) = (u(o + 24)?, u(o + 28)?, u(o + 32)? as usize); if !(4000..=48000).contains(&taxa) || ini.checked_add(q as usize / 2 + 1)? > d.len() + 1 { return None; } f.push(Faixa { nome, taxa, n: q, ini, b: 0 }); }
        Some(Self { faixas: f, dados: alloc::vec![d], vozes: Vec::new(), giro: 0, volume: 1.0, volume_musica: 1.0, musica: None })
    }
    /// Acrescenta outro pacote de sons, como o de um mod.
    pub fn junta(&mut self, d: Vec<u8>) -> bool { let Some(m) = Self::abre(d) else { return false }; let b = self.dados.len(); self.faixas.extend(m.faixas.into_iter().map(|f| Faixa { b, ..f })); self.dados.extend(m.dados); true }
    pub fn sons(&self) -> usize { self.faixas.len() }
    /// Uma das gravações com este nome (`nome` ou `nome.1`, `nome.2`...).
    fn acha(&mut self, nome: &str) -> Option<usize> { let v: Vec<usize> = self.faixas.iter().enumerate().filter(|(_, f)| f.nome.strip_prefix(nome).is_some_and(|r| r.is_empty() || r.starts_with('.'))).map(|f| f.0).collect(); if v.is_empty() { return None; } self.giro = self.giro.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); Some(v[(self.giro >> 16) as usize % v.len()]) }
    /// `ouvido` é onde está a cabeça e `yaw` para onde olha.
    pub fn toca(&mut self, p: &Pedido, ouvido: [f64; 3], yaw: f32) {
        let Some(f) = self.acha(&p.nome) else { return }; let mut vol = [p.vol; 2];
        if let Some(q) = p.pos { let d: [f32; 3] = core::array::from_fn(|i| (q[i] - ouvido[i]) as f32); let l = libm::sqrtf(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]); let alcance = 16.0 * p.vol.max(1.0); let k = p.vol.min(1.0) * (1.0 - l / alcance).max(0.0); if k <= 0.0 { return; } let a = yaw.to_radians(); let lado = if l > 0.5 { (-d[0] * libm::cosf(a) - d[2] * libm::sinf(a)) / l } else { 0.0 }; vol = [k * (1.0 - lado.max(0.0) * 0.7), k * (1.0 + lado.min(0.0) * 0.7)]; }
        if self.vozes.len() >= 24 { self.vozes.remove(0); } let v = self.voz(f, p.tom, vol); self.vozes.push(v);
    }
    fn voz(&self, f: usize, tom: f32, vol: [f32; 2]) -> Voz { Voz { f, i: 0, fase: 1.0, passo: self.faixas[f].taxa as f32 / 48000.0 * tom.clamp(0.4, 2.1), vol, est: (0, 0), agora: 0.0, antes: 0.0 } }
    /// Uma música inteira: "U3M1", taxa, amostras e os dados.
    pub fn musica(&mut self, d: Option<Vec<u8>>) -> bool {
        self.musica = d.and_then(|d| { let u = |i: usize| d.get(i..i + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]])); if d.get(..4)? != b"U3M1" { return None; } let (taxa, n) = (u(4)?, u(8)?); if !(4000..=48000).contains(&taxa) || (n as usize).div_ceil(2) > d.len() - 12 { return None; }
            Some((Faixa { nome: String::new(), taxa, n, ini: 12, b: 0 }, d, Voz { f: 0, i: 0, fase: 1.0, passo: taxa as f32 / 48000.0, vol: [1.0; 2], est: (0, 0), agora: 0.0, antes: 0.0 })) }); self.musica.is_some()
    }
    pub fn tocando(&self) -> bool { self.musica.is_some() }
    pub fn vozes(&self) -> usize { self.vozes.len() }
    /// Soma tudo em esquerda e direita.
    pub fn mistura(&mut self, e: &mut [f32], d: &mut [f32]) {
        e.fill(0.0); d.fill(0.0); let (fs, dados, g) = (&self.faixas, &self.dados, self.volume);
        self.vozes.retain_mut(|v| soma(&fs[v.f], &dados[fs[v.f].b], v, g, e, d)); let g = self.volume_musica * 0.6; if self.musica.as_mut().is_some_and(|(f, dados, v)| !soma(f, dados, v, g, e, d)) { self.musica = None; } for v in e.iter_mut().chain(d.iter_mut()) { *v = v.clamp(-1.0, 1.0); }
    }
}
/// Soma uma voz às duas saídas; falso quando a gravação acaba.
fn soma(f: &Faixa, dados: &[u8], v: &mut Voz, g: f32, e: &mut [f32], d: &mut [f32]) -> bool {
    let vol = v.vol.map(|k| k * g); for (a, b) in e.iter_mut().zip(d.iter_mut()) { while v.fase >= 1.0 { if v.i >= f.n { return false; } let c = dados.get(f.ini + v.i as usize / 2).copied().unwrap_or(0); v.est = decifra(v.est, if v.i & 1 == 0 { c & 15 } else { c >> 4 }); v.i += 1; v.fase -= 1.0; v.antes = v.agora; v.agora = v.est.0 as f32 * (1.0 / 32768.0); } let s = v.antes + (v.agora - v.antes) * v.fase; *a += s * vol[0]; *b += s * vol[1]; v.fase += v.passo; } true
}
/// Escolha da próxima música e do silêncio entre elas, nos tempos do Java.
#[derive(Default)]
pub struct Maestro { espera: u32, tipo: u8, ultima: u32, comecou: bool }
impl Maestro {
    /// Um tick. `tipo`: 0 menu, 1 sobrevivência, 2 criativo. Diz que faixa começar; `parar` avisa que a atual não serve mais.
    pub fn tick(&mut self, tipo: u8, tocando: bool, total: u32, r: u32) -> (bool, Option<u32>) {
        let (a, z) = [(20, 600), (12000, 24000), (1200, 3600)][tipo as usize % 3]; let sorte = |a: u32, z: u32| a + r % (z - a + 1); if !self.comecou { self.comecou = true; self.espera = 100; self.tipo = tipo; self.ultima = total; }
        let parar = tipo != self.tipo && (tipo == 0 || self.tipo == 0); if parar { self.espera = sorte(0, a / 2); } self.tipo = tipo; if tocando && !parar { self.espera = sorte(a, z); return (false, None); } self.espera = self.espera.min(z); if self.espera > 0 { self.espera -= 1; return (parar, None); } if total == 0 { return (parar, None); }
        let mut n = (r >> 8) % total; if n == self.ultima && total > 1 { n = (n + 1) % total; } self.ultima = n; self.espera = z; (parar, Some(n))
    }
}
#[cfg(test)]
mod testes {
    use super::*;
    fn cifra(v: &[i16]) -> Vec<u8> { let mut e = (0, 0); let mut o = alloc::vec![0u8; v.len().div_ceil(2)]; for (i, a) in v.iter().enumerate() { let n = (0..16u8).min_by_key(|n| (decifra(e, *n).0 - i32::from(*a)).abs()).unwrap(); e = decifra(e, n); o[i / 2] |= n << (i % 2 * 4); } o }
    fn pacote() -> Vec<u8> { let onda: Vec<i16> = (0..2400).map(|i| (libm::sinf(i as f32 * 0.1) * 12000.0) as i16).collect(); let c = cifra(&onda); let mut d = b"U3S1".to_vec(); d.extend(2u32.to_be_bytes()); for (k, n) in ["bip.1", "bip.2"].into_iter().enumerate() { let mut m = n.as_bytes().to_vec(); m.resize(24, 0); d.extend(m); for v in [24000u32, 2400, (8 + 72 + k * c.len()) as u32] { d.extend(v.to_be_bytes()); } } d.extend(&c); d.extend(&c); d }
    #[test]
    fn musica_toca_ate_o_fim_e_o_maestro_espera() {
        let onda: Vec<i16> = (0..2400).map(|i| (libm::sinf(i as f32 * 0.1) * 12000.0) as i16).collect(); let mut d = b"U3M1".to_vec(); d.extend(24000u32.to_be_bytes()); d.extend(2400u32.to_be_bytes()); d.extend(cifra(&onda)); let mut m = Mesa::abre(pacote()).unwrap(); assert!(!m.musica(Some(d[..900].to_vec())) && !m.musica(Some(alloc::vec![0; 5]))); assert!(m.musica(Some(d)));
        let (mut e, mut o) = ([0.0; 256], [0.0; 256]); m.mistura(&mut e, &mut o); assert!(e.iter().any(|v| v.abs() > 0.1) && e == o); m.volume_musica = 0.0; m.mistura(&mut e, &mut o); assert!(e.iter().all(|v| *v == 0.0) && m.tocando()); for _ in 0..20 { m.mistura(&mut e, &mut o); } assert!(!m.tocando());
        let mut k = Maestro::default(); let n = (0..200).position(|i| k.tick(0, false, 12, i * 977).1.is_some()).unwrap(); assert_eq!(n, 100); assert_eq!(k.tick(0, true, 12, 5), (false, None)); assert!(k.tick(1, true, 12, 5).0, "sair do menu troca a música"); assert!(!k.tick(2, true, 12, 5).0);
        k.tick(1, true, 12, 0); assert!((0..12000).all(|_| k.tick(1, false, 12, 0).1.is_none()) && k.tick(1, false, 12, 0).1.is_some(), "dez minutos de silêncio");
    }
    #[test]
    fn mistura_com_lado_distancia_e_fim() {
        let mut m = Mesa::abre(pacote()).unwrap(); let (mut e, mut d) = ([0.0; 256], [0.0; 256]); let soma = |v: &[f32]| v.iter().map(|v| v.abs()).sum::<f32>(); m.toca(&Pedido { nome: "bip".into(), pos: None, vol: 1.0, tom: 1.0 }, [0.0; 3], 0.0); m.mistura(&mut e, &mut d); assert!(soma(&e) > 30.0 && e == d); for _ in 0..20 { m.mistura(&mut e, &mut d); } assert_eq!(m.vozes(), 0, "acabou");
        // olhando para o sul, o leste fica à esquerda
        m.toca(&Pedido { nome: "bip".into(), pos: Some([4.0, 0.0, 0.0]), vol: 1.0, tom: 1.0 }, [0.0; 3], 0.0); m.mistura(&mut e, &mut d); assert!(soma(&e) > soma(&d) * 2.0); m.toca(&Pedido { nome: "bip".into(), pos: Some([40.0, 0.0, 0.0]), vol: 1.0, tom: 1.0 }, [0.0; 3], 0.0); assert_eq!(m.vozes(), 1); m.toca(&Pedido { nome: "nada".into(), pos: None, vol: 1.0, tom: 1.0 }, [0.0; 3], 0.0); assert_eq!(m.vozes(), 1);
        assert!(Mesa::abre(alloc::vec![1, 2, 3]).is_none()); let mut p = pacote(); p.truncate(500); assert!(Mesa::abre(p).is_none());
    }
}
