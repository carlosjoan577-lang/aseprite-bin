//! O que um item carrega além do número e do gasto: encantamentos, nome próprio e consertos. Conjuntos iguais dividem o mesmo índice, guardado em `Pilha::x`.
use crate::itens::{Itens, Pilha, Uso}; use crate::blocos::Ferramenta;
use alloc::{boxed::Box, string::{String, ToString}, vec::Vec};
use core::{ptr::null_mut, sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize, Ordering::{Acquire, Release}}};
/// Encantamento (posição em `ENC`) e nível, em ordem; nome dado na bigorna; quantas vezes passou por ela.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Extra { pub enc: Vec<(u8, u8)>, pub nome: String, pub consertos: u8 }
const MAX: usize = 8192;
static LISTA: [AtomicPtr<Extra>; MAX] = [const { AtomicPtr::new(null_mut()) }; MAX]; static QUANTOS: AtomicUsize = AtomicUsize::new(0); static FECHO: AtomicBool = AtomicBool::new(false);
pub fn de(x: u16) -> Option<&'static Extra> { if x == 0 { return None; } unsafe { LISTA.get(usize::from(x) - 1)?.load(Acquire).as_ref() } }
/// Índice do conjunto; vazio é 0. Lista cheia devolve `None`.
pub fn guarda(mut q: Extra) -> Option<u16> {
    q.enc.retain(|v| v.1 > 0); q.enc.sort(); if q == Extra::default() { return Some(0); }
    while FECHO.compare_exchange_weak(false, true, Acquire, Acquire).is_err() { core::hint::spin_loop(); }
    let n = QUANTOS.load(Acquire); let achou = (1..=n).find(|i| de(*i as u16) == Some(&q)).or_else(|| (n < MAX).then(|| { LISTA[n].store(Box::into_raw(Box::new(q)), Release); QUANTOS.store(n + 1, Release); n + 1 }));
    FECHO.store(false, Release); achou.map(|n| n as u16)
}
// quem recebe o encantamento
const ESP: u32 = 1; const MAC: u32 = 2; const PIC: u32 = 4; const PA: u32 = 8; const ENX: u32 = 16; const TES: u32 = 32; const ARC: u32 = 64; const CAB: u32 = 128; const PEI: u32 = 256; const PER: u32 = 512; const PES: u32 = 1024; const OUTRO: u32 = 2048;
/// Armas que ainda não existem aqui: tridente, besta, maça, lança e vara.
const FALTA: u32 = 4096;
const ROUPA: u32 = CAB | PEI | PER | PES; const MINA: u32 = PIC | PA | MAC | ENX; const GASTA: u32 = ESP | MINA | TES | ARC | ROUPA | OUTRO;
pub struct Enc { /// Nome no Java
    pub id: &'static str, pub nome: &'static str, pub max: u8, serve: u32, /// Os do mesmo grupo não ficam juntos
    grupo: u8 }
const fn q(id: &'static str, nome: &'static str, max: u8, serve: u32, grupo: u8) -> Enc { Enc { id, nome, max, serve, grupo } }
/// Só se acrescenta no fim: a posição vai para o mundo salvo.
pub const ENC: [Enc; 43] = [
    q("aqua_affinity", "Afinidade com a água", 1, CAB, 0), q("bane_of_arthropods", "Terror dos insetos", 5, ESP | MAC, 1), q("binding_curse", "Maldição da prisão", 1, ROUPA, 0), q("blast_protection", "Proteção contra explosão", 4, ROUPA, 2), q("breach", "Brecha", 4, FALTA, 1), q("channeling", "Canalizar", 1, FALTA, 0), q("density", "Densidade", 5, FALTA, 1), q("depth_strider", "Passada funda", 3, PES, 3), q("efficiency", "Eficiência", 5, MINA | TES, 0), q("feather_falling", "Queda de pena", 4, PES, 0),
    q("fire_aspect", "Lâmina em chamas", 2, ESP, 0), q("fire_protection", "Proteção contra fogo", 4, ROUPA, 2), q("flame", "Flecha em chamas", 1, ARC, 0), q("fortune", "Fortuna", 3, MINA, 4), q("frost_walker", "Passo gelado", 2, PES, 3), q("impaling", "Empalar", 5, FALTA, 1), q("infinity", "Infinito", 1, ARC, 5), q("knockback", "Empurrão", 2, ESP, 0), q("looting", "Pilhagem", 3, ESP, 0), q("loyalty", "Fidelidade", 3, FALTA, 0),
    q("luck_of_the_sea", "Sorte no mar", 3, FALTA, 0), q("lunge", "Investida", 3, FALTA, 0), q("lure", "Chamariz", 3, FALTA, 0), q("mending", "Reparo", 1, GASTA, 5), q("multishot", "Tiro triplo", 1, FALTA, 0), q("piercing", "Atravessar", 4, FALTA, 0), q("power", "Potência", 5, ARC, 0), q("projectile_protection", "Proteção contra projéteis", 4, ROUPA, 2), q("protection", "Proteção", 4, ROUPA, 2), q("punch", "Soco", 2, ARC, 0),
    q("quick_charge", "Recarga veloz", 3, FALTA, 0), q("respiration", "Fôlego", 3, CAB, 0), q("riptide", "Maré", 3, FALTA, 0), q("sharpness", "Fio", 5, ESP | MAC, 1), q("silk_touch", "Toque de seda", 1, MINA, 4), q("smite", "Castigo", 5, ESP | MAC, 1), q("soul_speed", "Pressa das almas", 3, PES, 0), q("sweeping_edge", "Golpe largo", 3, ESP, 0), q("swift_sneak", "Passo leve", 3, PER, 0), q("thorns", "Espinho", 3, ROUPA, 0), q("unbreaking", "Resistência", 3, GASTA, 0), q("vanishing_curse", "Maldição do sumiço", 1, GASTA, 0), q("wind_burst", "Rajada", 3, FALTA, 0)];
/// Posições em `ENC`.
pub const AGUA_BOA: u8 = 0; pub const INSETOS: u8 = 1; pub const PRISAO: u8 = 2; pub const EXPLOSAO: u8 = 3; pub const FUNDO_MAR: u8 = 7; pub const EFICIENCIA: u8 = 8; pub const PENA: u8 = 9; pub const CHAMAS: u8 = 10; pub const FOGO: u8 = 11; pub const FLECHA_FOGO: u8 = 12; pub const FORTUNA: u8 = 13; pub const GELADO: u8 = 14; pub const INFINITO: u8 = 16; pub const EMPURRA: u8 = 17; pub const SAQUE: u8 = 18; pub const REPARO: u8 = 23; pub const POTENCIA: u8 = 26; pub const PROJETIL: u8 = 27; pub const PROTECAO: u8 = 28; pub const SOCO: u8 = 29; pub const FOLEGO: u8 = 31; pub const FIO: u8 = 33; pub const SEDA: u8 = 34; pub const CASTIGO: u8 = 35; pub const ALMAS: u8 = 36; pub const LARGO: u8 = 37; pub const LEVE: u8 = 38; pub const ESPINHO: u8 = 39; pub const DURA: u8 = 40; pub const SUMICO: u8 = 41;
pub const LIVRO: u16 = 403; pub const ESCUDO: u16 = 442;
/// Nomes oficiais dos encantamentos vêm no pacote de nomes com este número.
pub const NOME: u16 = 65533;
pub fn acha(id: &str) -> Option<u8> { let id = id.strip_prefix("minecraft:").unwrap_or(id); ENC.iter().position(|v| v.id == id).map(|n| n as u8) }
pub fn nome(n: u8) -> &'static str { crate::nomes::exato(NOME, n.into()).unwrap_or(ENC[usize::from(n)].nome) }
/// Nome com o nível em romanos, quando há mais de um.
pub fn escrito(n: u8, nivel: u8) -> String { let mut s = nome(n).to_string(); if ENC[usize::from(n)].max > 1 || nivel > 1 { s.push(' '); match nivel { 1..=10 => s += ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"][usize::from(nivel) - 1], n => s += &n.to_string() } } s }
pub fn maldicao(n: u8) -> bool { matches!(n, PRISAO | SUMICO) }
fn classe(t: &Itens, i: Pilha) -> u32 { match t.uso(i) { Uso::Ferr(f, ..) => match f { Ferramenta::Espada => ESP, Ferramenta::Machado => MAC, Ferramenta::Picareta => PIC, Ferramenta::Pa => PA, Ferramenta::Tesoura => TES, _ => if i.id == 261 { ARC } else { OUTRO } }, Uso::Enxada(_) => ENX, Uso::Arma(l, ..) => [CAB, PEI, PER, PES][usize::from(l.min(3))], _ => 0 } }
pub fn aceita(t: &Itens, i: Pilha, n: u8) -> bool { i.id == LIVRO || i.id == 340 || classe(t, i) & ENC[usize::from(n)].serve != 0 }
pub fn briga(a: u8, b: u8) -> bool { a != b && ENC[usize::from(a)].grupo != 0 && ENC[usize::from(a)].grupo == ENC[usize::from(b)].grupo }
impl Pilha {
    pub fn extra(self) -> Option<&'static Extra> { if self.vazia() { None } else { de(self.x) } }
    pub fn nivel(self, n: u8) -> u8 { self.extra().and_then(|q| q.enc.iter().find(|v| v.0 == n)).map_or(0, |v| v.1) }
    pub fn encantado(self) -> bool { self.extra().is_some_and(|q| !q.enc.is_empty()) }
    /// O mesmo item com outro conjunto; sem lugar na lista fica como estava.
    pub fn com_extra(self, q: Extra) -> Pilha { guarda(q).map_or(self, |x| Pilha { x, ..self }) }
    pub fn encanta(self, n: u8, nivel: u8) -> Pilha { let mut q = self.extra().cloned().unwrap_or_default(); q.enc.retain(|v| v.0 != n); q.enc.push((n, nivel)); self.com_extra(q) }
}
/// Para guardar em texto: `e33.5_40.3`, `c2` e o nome em hexadecimal, separados por `,`.
pub fn escreve(x: u16) -> String {
    let Some(q) = de(x) else { return String::new() }; let mut p: Vec<String> = Vec::new();
    if !q.enc.is_empty() { p.push("e".to_string() + &q.enc.iter().map(|v| alloc::format!("{}.{}", v.0, v.1)).collect::<Vec<_>>().join("_")); } if q.consertos > 0 { p.push(alloc::format!("c{}", q.consertos)); } if !q.nome.is_empty() { p.push("n".to_string() + &q.nome.bytes().map(|b| alloc::format!("{b:02x}")).collect::<String>()); } p.join(",")
}
pub fn le(t: &str) -> u16 {
    let mut q = Extra::default(); for p in t.split(',') { let Some(r) = p.get(1..) else { continue }; match p.as_bytes()[0] {
        b'e' => for v in r.split('_') { if let Some((a, b)) = v.split_once('.') && let (Ok(a), Ok(b)) = (a.parse::<u8>(), b.parse::<u8>()) && usize::from(a) < ENC.len() && !q.enc.iter().any(|v| v.0 == a) { q.enc.push((a, b)); } }, b'c' => q.consertos = r.parse().unwrap_or(0),
        b'n' if r.is_ascii() => { let b: Vec<u8> = (0..r.len() / 2).filter_map(|i| u8::from_str_radix(&r[i * 2..i * 2 + 2], 16).ok()).collect(); q.nome = String::from_utf8_lossy(&b).chars().take(50).collect(); } _ => {} } } guarda(q).unwrap_or(0)
}
#[cfg(test)]
mod testes {
    use super::*; use crate::itens::p;
    #[test]
    fn mesmo_conjunto_mesmo_indice_e_texto_volta_igual() {
        let a = p(276, 5, 1).encanta(FIO, 5).encanta(DURA, 3); let b = p(276, 5, 1).encanta(DURA, 3).encanta(FIO, 5); assert!(a.igual(b) && a.x > 0 && a.encantado()); assert!(!a.igual(p(276, 5, 1))); assert_eq!((a.nivel(FIO), a.nivel(SAQUE)), (5, 0)); assert_eq!(a.encanta(FIO, 0).encanta(DURA, 0).x, 0);
        let c = a.com_extra(Extra { nome: "Lâmina d'água".into(), consertos: 2, ..a.extra().unwrap().clone() }); assert_eq!(le(&escreve(c.x)), c.x); assert_eq!((le(""), le("z9,e99.1,e,nzz")), (0, 0)); assert_eq!(escrito(FIO, 5), "Fio V"); assert_eq!(escrito(SEDA, 1), "Toque de seda");
        let v = [c, crate::itens::NADA, p(1, 0, 64)]; let t = crate::itens::escreve(&v); let mut w = [crate::itens::NADA; 3]; crate::itens::le(&mut w, t.split_whitespace()); assert_eq!(v, w); crate::itens::le(&mut w, ["1:4:0:9"].into_iter()); assert_eq!(w[1], p(4, 0, 9), "mundo antigo");
    }
    #[test]
    fn quem_aceita_e_quem_briga() {
        for w in ENC.windows(2) { assert!(w[0].id < w[1].id); } for (n, v) in [(AGUA_BOA, "aqua_affinity"), (EXPLOSAO, "blast_protection"), (FUNDO_MAR, "depth_strider"), (CHAMAS, "fire_aspect"), (GELADO, "frost_walker"), (INFINITO, "infinity"), (REPARO, "mending"), (POTENCIA, "power"), (SOCO, "punch"), (FOLEGO, "respiration"), (CASTIGO, "smite"), (LARGO, "sweeping_edge"), (SUMICO, "vanishing_curse")] { assert_eq!(acha(v), Some(n)); }
        let t = Itens::novo(); let a = |i, n| aceita(&t, p(i, 0, 1), n); assert!(a(276, FIO) && a(279, FIO) && !a(278, FIO) && a(278, EFICIENCIA) && a(310, PROTECAO) && !a(310, PENA) && a(313, PENA) && a(261, INFINITO) && a(LIVRO, SAQUE) && !a(1, FIO) && a(293, FORTUNA));
        assert!(briga(FIO, CASTIGO) && briga(SEDA, FORTUNA) && briga(INFINITO, REPARO) && !briga(FIO, SAQUE) && !briga(FIO, FIO));
    }
}
