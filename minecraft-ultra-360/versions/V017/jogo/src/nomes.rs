//! Nomes trazidos por `ultra360_nomes.txt` (de `tools/pacote_nomes.py`). Sem o arquivo valem os nomes próprios do jogo.
use alloc::{boxed::Box, string::String, vec::Vec};
/// Números que não são de item: criaturas e recados.
pub const CRIATURA: u16 = 65534; pub const RECADO: u16 = 65535;
type Lista = Vec<(u16, u16, String)>;
/// Uma linha por nome: número, dano e o texto. Linha estragada fica de fora.
pub fn abre(v: &[u8]) -> Lista {
    let mut l: Lista = String::from_utf8_lossy(v).lines().filter_map(|l| { let mut p = l.trim_end().splitn(3, ' '); Some((p.next()?.parse().ok()?, p.next()?.parse().ok()?, p.next().filter(|n| !n.is_empty())?.into())) }).collect(); l.sort(); l.dedup_by_key(|n| (n.0, n.1)); l
}
#[cfg(not(test))]
static LISTA: core::sync::atomic::AtomicPtr<Lista> = core::sync::atomic::AtomicPtr::new(core::ptr::null_mut());
#[cfg(not(test))]
fn lista() -> Option<&'static Lista> { unsafe { LISTA.load(core::sync::atomic::Ordering::Acquire).as_ref() } }
/// Guarda até o fim do programa; só vale a primeira vez.
#[cfg(not(test))]
pub fn guarda(l: Lista) { use core::sync::atomic::Ordering::{AcqRel, Acquire}; let _ = LISTA.compare_exchange(core::ptr::null_mut(), Box::into_raw(Box::new(l)), AcqRel, Acquire); }
// cada teste tem a sua
#[cfg(test)]
std::thread_local! { static LISTA: core::cell::Cell<Option<&'static Lista>> = const { core::cell::Cell::new(None) }; }
#[cfg(test)]
fn lista() -> Option<&'static Lista> { LISTA.get() }
#[cfg(test)]
pub fn guarda(l: Lista) { LISTA.set(Some(Box::leak(Box::new(l)))); }
pub fn exato(id: u16, dano: u16) -> Option<&'static str> { let l = lista()?; l.binary_search_by_key(&(id, dano), |n| (n.0, n.1)).ok().map(|n| l[n].2.as_str()) }
/// Ferramenta gasta tem o nome da nova.
pub fn de(id: u16, dano: u16) -> Option<&'static str> { exato(id, dano).or_else(|| exato(id, 0).filter(|_| id != 383)) }
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn pacote_troca_os_nomes_e_linha_ruim_nao_atrapalha() {
        assert_eq!(de(276, 0), None); guarda(abre("383 4 Ovo A\n276 0 Espada B\r\n\n7 x Ruim\n9 0 \n65534 78 Lobo C\n65535 4 Recado D\n".as_bytes()));
        assert_eq!((de(276, 700), de(383, 4), de(383, 5), de(9, 0), de(7, 0)), (Some("Espada B"), Some("Ovo A"), None, None, None)); assert_eq!((crate::ia::LOBO.nome(), exato(RECADO, 4), exato(RECADO, 0)), ("Lobo C", Some("Recado D"), None));
        let r = crate::blocos::Registro::novo(); let s = crate::inventario::Posse::nova(); assert_eq!(s.itens.nome(crate::itens::p(276, 9, 1), &r), "Espada B");
    }
    #[test]
    fn as_chaves_cobrem_o_criativo() {
        let t = include_str!("../../tools/nomes.txt"); let tem: std::collections::BTreeSet<(u16, u16)> = t.lines().filter(|l| !l.starts_with('#')).map(|l| { let mut p = l.split(' '); (p.next().unwrap().parse().unwrap(), p.next().unwrap().parse().unwrap()) }).collect();
        let r = crate::blocos::Registro::novo(); let mut s = crate::inventario::Posse::nova(); s.abre_criativo(&r); let mut n = 0; for a in 0..crate::criativo::ABAS { s.cat.vai(a); for i in s.cat.itens() { n += 1; assert!(tem.contains(&(i.id, i.dano)) || i.id != 383 && tem.contains(&(i.id, 0)), "{}:{}", i.id, i.dano); } } assert!(n > 900, "{n}");
    }
}
