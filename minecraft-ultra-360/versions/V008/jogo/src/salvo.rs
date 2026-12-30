//! Arquivo salvo em duas vagas. Cada gravação vai para a vaga mais velha: se faltar energia no meio, a outra continua boa.
//! Formato (big-endian): "U360", versão, número de ordem, tamanho, CRC-32 de tudo menos ele mesmo, texto UTF-8.
use alloc::{string::{String, ToString}, vec::Vec};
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
        let ok = b.len() <= MAX && d.grava(vaga, &b) && d.le(vaga).as_deref() == Some(&b[..]);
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
    #[test]
    fn pasta_so_de_leitura() {
        let mut m = Mem { recusa: true, ..Default::default() };
        let (mut s, _) = Salvo::abre(&mut m);
        assert!(!s.grava(&mut m, "x"));
    }
}
