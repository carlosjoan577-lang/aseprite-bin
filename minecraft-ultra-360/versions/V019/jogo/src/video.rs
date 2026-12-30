//! Configurações de vídeo, com os nomes e a ordem do menu do Java. Guardadas numa linha só do arquivo de ajustes.
use alloc::{format, string::{String, ToString}, vec::Vec};
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Video { /// Distância de renderização, em chunks
    pub distancia: i32, /// 0 como no Java, 1 suave, 2 densa, 3 desligada
    pub nevoa: u8, pub nuvens: bool, /// 0 todas, 1 reduzidas, 2 mínimas
    pub particulas: u8, /// 0 a 100; 50 é o padrão do Java
    pub brilho: u8, pub campo: u8, pub balanco: bool, pub folhas: bool, pub ceu: bool, pub suave: bool, /// Alcance de criaturas e itens, em % do normal
    pub entidades: u8, pub animar: bool, /// Quanto do quadro vai para o mundo: 0 pouco, 1 normal, 2 muito
    pub trabalho: u8, /// Terreno distante: até onde, em chunks, e detalhe de 0 a 2
    pub longe: u8, pub detalhe: u8, /// Ligado pelo mod a cada quadro; não é guardado
    pub ver_longe: bool, /// O visual do E-LITE; também vem dos mods
    pub shaders: bool, /// Jeito de desenhar, guardado fora daqui e lido ao abrir: 0 é o do Xbox 360, os outros são só para emuladores
    pub imagem: u8 }
pub const PERTO: i32 = 3; pub const LONGE: i32 = 12;
impl Default for Video { fn default() -> Self { Self { distancia: 8, nevoa: 0, nuvens: true, particulas: 0, brilho: 50, campo: 70, balanco: true, folhas: true, ceu: true, suave: true, entidades: 100, animar: true, trabalho: 1, longe: 32, detalhe: 1, ver_longe: false, shaders: false, imagem: 0 } } }
/// As opções da tela de vídeo, pelo número de `linha`, na ordem em que aparecem.
pub const TELA: [usize; 14] = [18, 0, 2, 3, 1, 4, 5, 6, 7, 8, 9, 10, 19, 11];
/// Predefinições, da mais leve para a mais bonita. Mexem no que pesa; brilho, campo de visão e balanço são gosto de cada um e ficam como estão.
pub const PREDEFINICOES: [&str; 5] = ["Desempenho", "Equilibrado", "Qualidade", "Máximo", "Personalizado"];
impl Video {
    fn com(&self, p: usize) -> Self {
        let d = Self { brilho: self.brilho, campo: self.campo, balanco: self.balanco, trabalho: self.trabalho, ver_longe: self.ver_longe, shaders: self.shaders, imagem: self.imagem, ..Self::default() };
        match p { 0 => Self { distancia: 5, nuvens: false, particulas: 2, folhas: false, ceu: false, suave: false, entidades: 50, animar: false, longe: 32, detalhe: 0, ..d }, 2 => Self { distancia: 10, entidades: 150, longe: 64, detalhe: 2, ..d }, 3 => Self { distancia: LONGE, entidades: 200, longe: 128, detalhe: 2, ..d }, _ => d }
    }
    /// Qual predefinição está valendo; a última é a de quem mudou algo por conta própria.
    pub fn predefinicao(&self) -> usize { (0..4).find(|p| self.com(*p) == *self).unwrap_or(4) }
    pub fn le(n: &[f64]) -> Self {
        let p = Self::default(); let v = |i: usize, a: f64, b: f64, d: i32| n.get(i).map_or(d, |v| v.clamp(a, b) as i32); let s = |i: usize| v(i, 0.0, 1.0, 1) != 0;
        Self { distancia: v(0, PERTO.into(), LONGE.into(), p.distancia), nevoa: v(1, 0.0, 3.0, 0) as u8, nuvens: s(2), particulas: v(3, 0.0, 2.0, 0) as u8, brilho: v(4, 0.0, 100.0, 50) as u8, campo: v(5, 50.0, 110.0, 70) as u8, balanco: s(6), folhas: s(7), ceu: s(8), suave: s(9), entidades: (v(10, 50.0, 200.0, 100) / 25 * 25) as u8, animar: s(11), trabalho: v(12, 0.0, 2.0, 1) as u8, longe: (v(13, 16.0, 128.0, 32) / 8 * 8) as u8, detalhe: v(14, 0.0, 2.0, 1) as u8, ver_longe: false, shaders: false, imagem: 0 }
    }
    pub fn texto(&self) -> String { [self.distancia, self.nevoa.into(), self.nuvens.into(), self.particulas.into(), self.brilho.into(), self.campo.into(), self.balanco.into(), self.folhas.into(), self.ceu.into(), self.suave.into(), self.entidades.into(), self.animar.into(), self.trabalho.into(), self.longe.into(), self.detalhe.into()].iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" ") }
    /// Texto do botão e, nos que deslizam, onde está de 0 a 1.
    pub fn linha(&self, i: usize, medidas: bool) -> (String, Option<f32>) {
        let sn = |v: bool| if v { "sim" } else { "não" }; let de = |v: i32, a: i32, b: i32| Some((v - a) as f32 / (b - a) as f32);
        match i {
            0 => (format!("Dist. de renderização: {} chunks", self.distancia), de(self.distancia, PERTO, LONGE)),
            1 => (format!("Névoa: {}", ["padrão", "suave", "densa", "desligada"][usize::from(self.nevoa & 3)]), None),
            2 => (match self.brilho { 0 => "Brilho: escuro".into(), 100 => "Brilho: claro".into(), 50 => "Brilho: padrão".into(), v => format!("Brilho: +{v}%") }, de(self.brilho.into(), 0, 100)),
            3 => (match self.campo { 70 => "Campo de visão: normal".into(), 110 => "Campo de visão: máximo".into(), v => format!("Campo de visão: {v}") }, de(self.campo.into(), 50, 110)),
            4 => (format!("Nuvens: {}", sn(self.nuvens)), None), 5 => (format!("Partículas: {}", ["todas", "reduzidas", "mínimas"][usize::from(self.particulas.min(2))]), None),
            6 => (format!("Folhas: {}", if self.folhas { "detalhadas" } else { "rápidas" }), None), 7 => (format!("Balanço da visão: {}", sn(self.balanco)), None),
            8 => (format!("Céu em degradê: {}", sn(self.ceu)), None), 9 => (format!("Surgir aos poucos: {}", sn(self.suave)), None),
            10 => (format!("Mostrar desempenho: {}", sn(medidas)), None), 12 => (format!("Distância das criaturas: {}%", self.entidades), de(self.entidades.into(), 50, 200)), 13 => (format!("Animar texturas: {}", sn(self.animar)), None), 14 => (format!("Carregar o mundo: {}", ["devagar", "normal", "depressa"][usize::from(self.trabalho.min(2))]), None),
            16 => (format!("Alcance: {} chunks", self.longe), de(self.longe.into(), 16, 128)), 17 => (format!("Detalhe: {}", ["baixo", "médio", "alto"][usize::from(self.detalhe.min(2))]), None), 18 => (format!("Predefinição: {}", PREDEFINICOES[self.predefinicao()]), None), 19 => (format!("Imagem: {}", ["Xbox 360 (padrão)", "emulador 2", "emulador 3", "emulador 4", "emulador 5"][usize::from(self.imagem.min(4))]), None), _ => ("Restaurar padrão".into(), None),
        }
    }
    /// Um passo para mais ou para menos; quem não desliza dá a volta.
    pub fn muda(&mut self, i: usize, mais: bool) {
        let anda = |v: u8, n: u8| if mais { (v + 1) % n } else { (v + n - 1) % n }; let vai = |v: i32, p: i32, a: i32, b: i32| (v + if mais { p } else { -p }).clamp(a, b);
        match i { 0 => self.distancia = vai(self.distancia, 1, PERTO, LONGE), 1 => self.nevoa = anda(self.nevoa, 4), 2 => self.brilho = vai(self.brilho.into(), 5, 0, 100) as u8, 3 => self.campo = vai(self.campo.into(), 5, 50, 110) as u8, 4 => self.nuvens ^= true, 5 => self.particulas = anda(self.particulas, 3), 6 => self.folhas ^= true, 7 => self.balanco ^= true, 8 => self.ceu ^= true, 9 => self.suave ^= true, 11 => *self = Self { ver_longe: self.ver_longe, shaders: self.shaders, imagem: self.imagem, ..Self::default() }, 12 => self.entidades = vai(self.entidades.into(), 25, 50, 200) as u8, 13 => self.animar ^= true, 14 => self.trabalho = anda(self.trabalho, 3), 16 => self.longe = vai(self.longe.into(), 8, 16, 128) as u8, 17 => self.detalhe = anda(self.detalhe, 3), 18 => { let p = self.predefinicao(); *self = self.com(if p > 3 { if mais { 0 } else { 3 } } else if mais { (p + 1) % 4 } else { (p + 3) % 4 }); } 19 => self.imagem = anda(self.imagem, 5), _ => {} }
    }
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn predefinicoes_dao_a_volta_e_respeitam_o_gosto() {
        let mut v = Video { brilho: 80, campo: 90, imagem: 1, ..Video::default() }; assert_eq!(v.predefinicao(), 1); for p in [2, 3, 0, 1] { v.muda(18, true); assert_eq!(v.predefinicao(), p); assert_eq!((v.brilho, v.campo, v.imagem), (80, 90, 1)); } v.muda(18, false); assert_eq!((v.predefinicao(), v.distancia, v.nuvens), (0, 5, false)); v.muda(4, true); assert_eq!(v.predefinicao(), 4); v.muda(18, true); assert_eq!(v.predefinicao(), 0); v.muda(11, true); assert_eq!((v.predefinicao(), v.imagem), (1, 1));
        let mut t = TELA; t.sort_unstable(); assert!(t.windows(2).all(|p| p[0] < p[1]));
    }
    #[test]
    fn guarda_le_e_muda() {
        let mut v = Video::default(); assert_eq!(Video::le(&[]), v); for i in (0..10).chain([12, 13, 14, 16, 17]) { v.muda(i, true); } assert_ne!(v, Video::default()); let n: Vec<f64> = v.texto().split(' ').map(|v| v.parse().unwrap()).collect(); assert_eq!(Video::le(&n), v);
        for _ in 0..40 { v.muda(0, true); v.muda(3, false); } assert_eq!((v.distancia, v.campo), (LONGE, 50)); v.muda(11, true); assert_eq!(v, Video::default()); assert_eq!(Video::le(&[99.0, 9.0]).distancia, LONGE);
    }
}
