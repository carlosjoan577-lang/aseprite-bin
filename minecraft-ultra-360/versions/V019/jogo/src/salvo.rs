//! Arquivo salvo em duas vagas. Cada gravação vai para a vaga mais velha: se faltar energia no meio, a outra continua boa.
//! Formato (big-endian): "U360", versão, número de ordem, tamanho, CRC-32 de tudo menos ele mesmo, texto UTF-8.
use crate::jogo::Jogo;
use alloc::{collections::BTreeMap, string::{String, ToString}, vec::Vec};
const VERSAO: u32 = 1;
const CAB: usize = 20;
pub const MAX: usize = 1024 * 1024;

pub fn crc(partes: &[&[u8]]) -> u32 {
    !partes.iter().flat_map(|p| p.iter()).fold(!0u32, |c, b| (0..8).fold(c ^ u32::from(*b), |c, _| c >> 1 ^ (0xEDB8_8320 & (c & 1).wrapping_neg())))
}
pub fn grava(ordem: u32, texto: &str) -> Vec<u8> {
    let mut v = Vec::with_capacity(CAB + texto.len());
    v.extend_from_slice(b"U360");
    for n in [VERSAO, ordem, texto.len() as u32] { v.extend_from_slice(&n.to_be_bytes()); }
    let c = crc(&[&v, texto.as_bytes()]);
    v.extend_from_slice(&c.to_be_bytes());
    v.extend_from_slice(texto.as_bytes());
    v
}
pub fn le(d: &[u8]) -> Option<(u32, String)> {
    let n = |i: usize| d.get(i..i + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
    let (texto, soma) = (d.get(CAB..)?, n(16)?);
    if d.get(..4)? != b"U360" || n(4)? != VERSAO || n(12)? as usize != texto.len() || crc(&[&d[..16], texto]) != soma { return None; }
    Some((n(8)?, core::str::from_utf8(texto).ok()?.to_string()))
}

/// Onde as duas vagas ficam. No console são dois arquivos ao lado do XEX.
pub trait Disco {
    fn le(&mut self, vaga: usize) -> Option<Vec<u8>>;
    fn grava(&mut self, vaga: usize, dados: &[u8]) -> bool;
    fn max(&self) -> usize { MAX }
}
/// Maior arquivo de uma região: uns 400 mil blocos mudados em 128x128.
pub const MAX_REGIAO: usize = 4 * 1024 * 1024;
pub type Regioes = BTreeMap<(i32, i32), Salvo>;
/// Abre o mundo e os blocos de cada região. `None` se o arquivo principal não serve; a lista diz as regiões que não abriram.
pub fn abre_mundo<D: Disco, R: Disco>(d: &mut D, regiao: impl Fn((i32, i32)) -> R) -> (Salvo, Regioes, Option<Jogo>, Vec<(i32, i32)>) {
    let (a, t) = Salvo::abre(d); let (mut v, mut ruins) = (Regioes::new(), Vec::new()); let mut j = t.as_deref().and_then(Jogo::abre);
    if let Some(j) = &mut j { for r in j.mundo.gravadas.clone() { let (s, t) = Salvo::abre(&mut regiao(r)); if !t.is_some_and(|t| j.le_regiao(r, &t)) { ruins.push(r); } v.insert(r, s); } }
    (a, v, j, ruins)
}
/// Grava as regiões que mudaram e, só se todas ficaram boas, o arquivo principal. O que falhar tenta de novo na próxima vez.
pub fn grava_mundo<D: Disco, R: Disco>(s: &mut Salvo, v: &mut Regioes, j: &mut Jogo, d: &mut D, regiao: impl Fn((i32, i32)) -> R) -> bool {
    if j.marca == 0 { j.marca = crc(&[&s.ordem.to_be_bytes(), &j.mundo.semente.to_be_bytes(), &j.tempo_total.to_be_bytes()]) | 1; }
    for r in core::mem::take(&mut j.mundo.sujas) { let mut disco = regiao(r); let a = v.entry(r).or_insert_with(|| Salvo::abre(&mut disco).0); if a.grava(&mut disco, &j.texto_regiao(r)) { j.mundo.gravadas.insert(r); } else { j.mundo.sujas.insert(r); } }
    j.mundo.sujas.is_empty() && s.grava(d, &j.texto_sem_blocos())
}
#[derive(Default)]
pub struct Salvo { ordem: u32, vaga: usize }
impl Salvo {
    pub fn abre(d: &mut impl Disco) -> (Self, Option<String>) {
        let mut melhor: Option<(u32, usize, String)> = None;
        for vaga in 0..2 {
            if let Some((ordem, t)) = d.le(vaga).and_then(|b| le(&b)) && melhor.as_ref().is_none_or(|m| ordem > m.0) { melhor = Some((ordem, vaga, t)); }
        }
        match melhor { Some((ordem, vaga, t)) => (Self { ordem, vaga }, Some(t)), None => (Self { ordem: 0, vaga: 1 }, None) }
    }
    /// Grava na outra vaga e relê para conferir. Se falhar, a vaga boa não é tocada.
    pub fn grava(&mut self, d: &mut impl Disco, texto: &str) -> bool {
        let (b, vaga) = (grava(self.ordem + 1, texto), 1 - self.vaga);
        let ok = b.len() <= d.max() && d.grava(vaga, &b) && d.le(vaga).as_deref() == Some(&b[..]);
        if ok { *self = Self { ordem: self.ordem + 1, vaga }; }
        ok
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[derive(Default)]
    struct Mem { v: [Option<Vec<u8>>; 2], corta: Option<usize>, recusa: bool }
    impl Disco for Mem {
        fn le(&mut self, i: usize) -> Option<Vec<u8>> { self.v[i].clone() }
        fn grava(&mut self, i: usize, d: &[u8]) -> bool {
            if self.recusa { return false; }
            self.v[i] = Some(d[..self.corta.unwrap_or(d.len()).min(d.len())].to_vec());
            true
        }
    }
    #[test]
    fn crc_conhecido() { assert_eq!(crc(&[b"1234", b"56789"]), 0xCBF4_3926); }
    #[test]
    fn a_ultima_gravacao_vence_e_alterna_as_vagas() {
        let mut m = Mem::default();
        let (mut s, t) = Salvo::abre(&mut m);
        assert_eq!(t, None);
        for i in 0..5 { assert!(s.grava(&mut m, &format!("ação {i}"))); assert_eq!(Salvo::abre(&mut m).1, Some(format!("ação {i}"))); }
        assert!(m.v[0].is_some() && m.v[1].is_some());
    }
    #[test]
    fn queda_de_energia_em_qualquer_ponto_mantem_a_anterior() {
        let cheio = grava(2, "novo valor").len();
        for corta in 0..cheio {
            let mut m = Mem::default();
            let (mut s, _) = Salvo::abre(&mut m);
            assert!(s.grava(&mut m, "bom"));
            m.corta = Some(corta);
            assert!(!s.grava(&mut m, "novo valor"));
            assert_eq!(Salvo::abre(&mut m).1.as_deref(), Some("bom"), "corte em {corta}");
            m.corta = None;
            assert!(s.grava(&mut m, "novo valor"));
            assert_eq!(Salvo::abre(&mut m).1.as_deref(), Some("novo valor"));
        }
    }
    #[test]
    fn qualquer_bit_trocado_e_recusado() {
        let b = grava(7, "dados");
        for i in 0..b.len() * 8 { let mut c = b.clone(); c[i / 8] ^= 1 << (i % 8); assert_eq!(le(&c), None, "bit {i}"); }
        assert_eq!(le(&b), Some((7, "dados".into())));
    }
    /// O disco de verdade: um mapa de nome para conteúdo.
    #[derive(Clone, Default)]
    struct Pasta(std::rc::Rc<core::cell::RefCell<BTreeMap<(i32, i32, usize), Vec<u8>>>>, bool);
    struct Um(Pasta, (i32, i32));
    impl Disco for Um { fn le(&mut self, i: usize) -> Option<Vec<u8>> { self.0.0.borrow().get(&(self.1.0, self.1.1, i)).cloned() } fn grava(&mut self, i: usize, d: &[u8]) -> bool { if self.0.1 { return false; } self.0.0.borrow_mut().insert((self.1.0, self.1.1, i), d.to_vec()); true } fn max(&self) -> usize { MAX_REGIAO } }
    #[test]
    fn mundo_por_regioes() {
        let (mut p, mut m) = (Pasta::default(), Mem::default()); let mut j = Jogo::novo(7); let bota = |j: &mut Jogo, x: i32, z: i32, n: u16| { for i in 0..u32::from(n) { j.mundo.mudancas.entry((x, z)).or_default().insert(i, 16); } j.mundo.sujas.insert((x >> 3, z >> 3)); };
        // um arquivo antigo, com os blocos dentro, vira regiões na primeira gravação
        bota(&mut j, -1, 9, 50); bota(&mut j, 3, 3, 5); let velho = j.texto_salvo().replace("marca 0\n", ""); let (mut s, _) = Salvo::abre(&mut m); assert!(s.grava(&mut m, &velho)); let (mut s, mut v, j2, ruins) = abre_mundo(&mut m, |r| Um(p.clone(), r)); let mut j2 = j2.unwrap(); assert!(ruins.is_empty() && v.is_empty()); assert_eq!(j2.mundo.sujas.len(), 2);
        assert!(grava_mundo(&mut s, &mut v, &mut j2, &mut m, |r| Um(p.clone(), r))); assert_eq!(p.0.borrow().len(), 2); assert!(!Salvo::abre(&mut m).1.unwrap().contains("\nc ")); let (mut s, mut v, j3, _) = abre_mundo(&mut m, |r| Um(p.clone(), r)); let mut j3 = j3.unwrap(); assert_eq!(j3.mundo.mudancas, j.mundo.mudancas); assert!(j3.mundo.sujas.is_empty());
        // muda uma região: só o arquivo dela é escrito, e o mundo pode passar de 1 MB
        for x in 0..5 { bota(&mut j3, x, 1, 40_000); } assert!(j3.texto_salvo().len() > MAX); assert!(grava_mundo(&mut s, &mut v, &mut j3, &mut m, |r| Um(p.clone(), r))); assert_eq!(p.0.borrow().keys().filter(|k| (k.0, k.1) == (-1, 1)).count(), 1);
        // sem espaço: avisa, guarda o que falta e o disco continua abrindo
        bota(&mut j3, 100, 1, 3); p.1 = true; assert!(!grava_mundo(&mut s, &mut v, &mut j3, &mut m, |r| Um(p.clone(), r))); assert_eq!(j3.mundo.sujas.len(), 1); p.1 = false; assert!(grava_mundo(&mut s, &mut v, &mut j3, &mut m, |r| Um(p.clone(), r))); assert_eq!(abre_mundo(&mut m, |r| Um(p.clone(), r)).2.unwrap().mundo.mudancas, j3.mundo.mudancas);
        // arquivo de região de outro mundo não entra
        let mut o = Jogo::novo(9); o.marca = 5; assert!(!o.le_regiao((0, 0), &j3.texto_regiao((0, 0))));
    }
    #[test]
    fn pasta_so_de_leitura() {
        let mut m = Mem { recusa: true, ..Default::default() };
        let (mut s, _) = Salvo::abre(&mut m);
        assert!(!s.grava(&mut m, "x"));
    }
}
