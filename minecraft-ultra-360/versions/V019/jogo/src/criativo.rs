//! O inventário do criativo como no Java: abas em cima e embaixo, grade de 9 por 5 com rolagem, busca e a aba de sobrevivência.
use crate::{blocos::*, inventario::Vaga, itens::*};
use alloc::{string::{String, ToString}, vec::Vec};
pub const BUSCA: u8 = 5; pub const SOBREVIVENCIA: u8 = 11; pub const ABAS: u8 = 12; /// Primeira aba dos mods e quantas o FNaF Universe traz
pub const ABA_MOD: u8 = 12; const DO_MOD: u8 = 4;
/// Quantas abas há agora.
pub fn abas() -> u8 { ABAS + if crate::fnaf::fnaf().is_some() { DO_MOD } else { 0 } }
/// Nome, item do desenho e coluna de uma aba. As dos mods ficam em pé, ao lado da janela.
pub fn aba(i: u8) -> (alloc::string::String, (u16, u16), i32) { match crate::fnaf::fnaf().filter(|_| i >= ABA_MOD) { Some(f) => { let n = usize::from(i - ABA_MOD).min(3); let d = crate::fnaf::catalogo().iter().find(|c| usize::from(c.0) == n).map_or((340, 0), |c| (c.1, c.2)); (f.abas[n].clone(), d, n as i32) } None => { let a = ABA[usize::from(i.min(11))]; (a.0.into(), a.1, a.2) } } }
/// Nome, item que ilustra, coluna; as seis primeiras ficam em cima.
pub const ABA: [(&str, (u16, u16), i32); 12] = [("Blocos de construção", (TIJOLOS, 0), 0), ("Blocos coloridos", (LA, 9), 1), ("Blocos naturais", (GRAMA, 0), 2), ("Blocos funcionais", (BANCADA, 0), 3), ("Blocos de redstone", (331, 0), 4), ("Buscar itens", (340, 0), 6),
    ("Ferramentas e utilidades", (278, 0), 0), ("Combate", (276, 0), 1), ("Comidas", (260, 0), 2), ("Ingredientes", (265, 0), 3), ("Ovos de geração", (383, 6), 4), ("Inventário de sobrevivência", (BAU, 0), 6)];
/// `número:variante` ou `número:de-até`; o que ninguém lista entra em construção ou em ingredientes.
const LISTAS: [&str; 11] = ["17 576 5 53 126 85 107 96 17:1 577 5:1 134 126:1 188 183 617 17:2 578 5:2 135 126:2 189 184 618 17:3 579 5:3 136 126:3 190 185 619 162 580 5:4 163 126:4 192 187 620 162:1 581 5:5 164 126:5 191 186 621 500 582 502 635 670 627 631 622 574 585 575 638 673 630 634 626 572 583 524 636 671 628 632 623 573 584 525 637 672 629 633 624 763 765 764 843 844 878 879 766 774 776 775 845 846 880 881 777 778 781 779 847 848 882 883 782 780 849 850 1 656 691 4 67 44:3 139 48 657 692 722 43:8 44 98 109 44:5 720 98:1-3 658 693 713 1:1 650 685 710 1:2 653 688 1:3 651 686 711 1:4 654 689 1:5 652 687 712 1:6 655 690 505 506 639 674 702 546 507 640 675 703 508 547 641 676 704 509 548 642 677 705 597 510 661 696 716 551 549 662 697 717 550 663 698 718 761 762 840-842 783 784 851-853 785 790 854-856 791 857-859 792 860-862 793 794 863-865 795 866-868 796 869-871 797 511 799 872-874 800 875-877 801 45 108 44:4 719 24 128 44:1 721 24:1-2 179 180 182 701 179:1-2 168 647 682 709 168:1 648 683 168:2 649 684 169 112 114 44:6 113 700 215 660 695 715 513 554 643 678 706 552 514 644 679 707 515 553 645 680 708 516 555 517 121 206 659 694 714 201 203 205 202 155 156 44:7 155:1-2 530 41 42 57 133 22 173 152 529 518 564 565 520 568 519 566 567 521 646 681 664 699 605 101 604 522 615 330 324 427-431",
    "35:0-15 171:0-15 172 159:0-15 251:0-15 235-250 20 95:0-15 102 160:0-15 355:0-15", "2 110 760 767-773 786 794 798 790 813-822 739 741 743-753 823-831 3:2 208 3 3:1 561 523 82 13 12 12:1 24 179 79 174 526 80 78 1 505 1:1 1:3 1:5 510 511 512 49 528 216 213 16 535 15 536 534 537 14 538 73 539 129 542 21 540 56 541 544 153 545 531 532 533 884-887 890 523 891-894 896 898 899 543 603 87 559 560 88 557 121 516 17 17:1-3 162:0-1 500 574 572 573 18:0-3 161:0-1 501 6:0-5 504 39 40 99 100 607 608 31:1-2 32 609 610 37 38:0-10 503 175:0-5 338 106 111 81 295 361 362 435 391 392 457 86 103 170 527 213 214 558 165 562 563 19 30 122 571 611 570 596 7", "50 602 787-789 76 600 601 89 169 527 198 138 599 58 61 587 589 65 54 586 355 47 91 116 145 25 84 594 591-593 595 380 390 154 120 52 324 46", "331 76 152 356 404 123 77 143 69 70 72 147 148 151 131 146 54 25 33 29 165 562 23 158 154 218 598 569 27 28 66 157 46 330 324 96 167 107 47", "",
    "269 270 271 268 290 273 274 275 272 291 478-480 477 481 256 257 258 267 292 284 285 286 283 294 277 278 279 276 293 469-471 468 472 325 326 327 335 333 490 444 491 445 492 446 493 447 494 448 495 486 496 487 497 488 450 489 451 259 385 359 351:15 368 381 27 28 66 157 355", "268 272 477 267 283 276 468 271 275 480 258 286 279 471 442 298-317 473-476 482-485 46 332 344 261 262", "260 322:0-1 360 457 458 432 391 396 392 393 394 434 455 363 364 319 320 423 424 365 366 411 412 349:0-3 350:0-1 297 357 354 400 367 375 282 436 413 456 335 454", "263 263:1 460-462 388 351:4 264 406 465 371 452 459 265 266 464 463 467 403 280 281 287 288 289 318 334 415 466 336 337 339 340 348 331 352 353 296 295 341 344 332 377 369 370 378 382 414 375 372 374 399 405 409 410 433 384 351:0-15", "383:0-84"];
/// Blocos que não existem como item: os do mundo e os que têm um item próprio.
fn fora(i: u16) -> bool { matches!(i, AR | AGUA_CORRE | AGUA | LAVA_CORRE | LAVA | CAMA | FOGO | TRIGO | ARADA | FORNALHA_ACESA | PORTA | CANA | 34 | 36 | FIO | 71 | 74 | 75 | 92 | 93 | 94 | 104 | 105 | 115 | 118 | 124 | 132 | 140 | 141 | 142 | 149 | 150 | 178 | 193..=197 | 207 | 588 | 590 | 606 | 723..=738 | 888 | 889 | 895 | 897 | GELO_FINO | ALGA_PE | GRAMA_MAR_ALTA | 754..=758) }
fn lista(t: &str) -> Vec<(u16, u16)> {
    let mut v = Vec::new(); let faixa = |s: &str| -> (u16, u16) { let (a, b) = s.split_once('-').unwrap_or((s, s)); (a.parse().unwrap_or(0), b.parse().unwrap_or(0)) };
    for q in t.split(' ').filter(|q| !q.is_empty()) { if let Some((i, m)) = q.split_once(':') { let (a, b) = faixa(m); for m in a..=b { v.push((i.parse().unwrap_or(0), m)); } } else { let (a, b) = faixa(q); for i in a..=b { v.push((i, 0)); } } } v
}
/// Minúsculas sem acento, para a busca achar "maca" em "Maçã".
pub fn simples(s: &str) -> String { s.chars().map(|c| match c.to_ascii_lowercase() { 'á' | 'à' | 'â' | 'ã' | 'Á' | 'À' | 'Â' | 'Ã' => 'a', 'é' | 'ê' | 'É' | 'Ê' => 'e', 'í' | 'Í' => 'i', 'ó' | 'ô' | 'õ' | 'Ó' | 'Ô' | 'Õ' => 'o', 'ú' | 'ü' | 'Ú' => 'u', 'ç' | 'Ç' => 'c', c => c }).collect() }
#[derive(Default)]
pub struct Catalogo { abas: Vec<Vec<Pilha>>, nomes: Vec<(Pilha, String)>, achados: Vec<Pilha>, pub busca: String, pub linha: usize, pub aba: u8 }
impl Catalogo {
    pub fn monta(&mut self, itens: &Itens, r: &Registro) {
        if !self.abas.is_empty() { return; }
        let existe = |id: u16| itens.v.contains_key(&id) || eh_bloco(id) && id < FIM_BLOCOS && !fora(id) && !r.de(e(id, 0)).nome.is_empty();
        self.abas = LISTAS.iter().map(|l| lista(l).into_iter().filter(|q| existe(q.0) && (q.0 != 383 || q.1 < 8 || crate::mobs::mobs().is_some())).map(|(i, d)| p(i, d, 1)).collect()).collect();
        if abas() > ABAS { self.abas.push(Vec::new()); for n in 0..DO_MOD { self.abas.push(crate::fnaf::catalogo().into_iter().filter(|c| c.0 == n).map(|c| p(c.1, c.2, 1)).collect()); } }
        let resto: Vec<u16> = (1..FIM_BLOCOS).filter(|i| existe(*i) && !self.abas.iter().flatten().any(|q| q.id == *i)).collect(); for i in resto { self.abas[if eh_bloco(i) { 0 } else { 9 }].push(p(i, 0, 1)); }
        for n in 0..self.abas.len() { for k in 0..self.abas[n].len() { let i = self.abas[n][k]; if !self.nomes.iter().any(|q| q.0 == i) { self.nomes.push((i, simples(&itens.nome(i, r)))); } } } self.procura();
    }
    pub fn vai(&mut self, aba: u8) { self.aba = aba % abas(); self.linha = 0; }
    pub fn itens(&self) -> &[Pilha] { if self.aba == BUSCA { &self.achados } else { self.abas.get(self.aba as usize).map_or(&[], |v| v) } }
    /// Quantas linhas ainda há para rolar.
    pub fn sobra(&self) -> usize { self.itens().len().div_ceil(9).saturating_sub(5) }
    pub fn rola(&mut self, n: i32) -> bool { let antes = self.linha; self.linha = self.linha.saturating_add_signed(n as isize).min(self.sobra()); self.linha != antes }
    pub fn ve(&self, n: usize) -> Pilha { self.itens().get(self.linha * 9 + n).copied().unwrap_or(NADA) }
    fn procura(&mut self) { self.linha = 0; self.achados = self.nomes.iter().filter(|q| q.1.contains(&self.busca)).map(|q| q.0).collect(); }
    /// Tecla da busca: de A a Z, espaço, apaga uma, limpa.
    pub fn tecla(&mut self, n: usize) { match n { 0..26 => if self.busca.len() < 14 { self.busca.push((b'a' + n as u8) as char); }, 26 => if self.busca.len() < 14 && !self.busca.is_empty() { self.busca.push(' '); }, 27 => { self.busca.pop(); } _ => self.busca.clear() } self.procura(); }
}
pub fn letra(n: usize) -> String { match n { 0..26 => ((b'A' + n as u8) as char).to_string(), 26 => "_".into(), 27 => "<".into(), _ => "«".into() } }
/// Lugares de cada aba, dentro da janela de 195 por 136.
pub fn vagas(aba: u8) -> Vec<(Vaga, i32, i32)> {
    let mut v = Vec::new(); let g = |i: usize| (i as i32 % 9 * 18, i as i32 / 9 * 18);
    if aba == SOBREVIVENCIA { for i in 0..4 { v.push((Vaga::Armadura(i), 54 + i as i32 / 2 * 54, 6 + i as i32 % 2 * 27)); } for i in 9..36 { let (x, y) = g(i - 9); v.push((Vaga::Mochila(i), 9 + x, 54 + y)); } v.push((Vaga::Segunda, 35, 20)); v.push((Vaga::Lixo, 173, 112)); }
    else { for i in 0..45 { let (x, y) = g(i); v.push((Vaga::Cat(i), 9 + x, 18 + y)); } if aba == BUSCA { for i in 0..29 { v.push((Vaga::Tecla(i), 203 + i as i32 % 6 * 17, 18 + i as i32 / 6 * 17)); } } }
    for i in 0..9 { v.push((Vaga::Mochila(i), 9 + g(i).0, 112)); } v
}
#[cfg(test)]
mod testes {
    use super::*; use crate::inventario::{Janela, Posse};
    fn com() -> (Posse, Registro) { let r = Registro::novo(); let mut s = Posse::nova(); s.abre_criativo(&r); (s, r) }
    #[test]
    fn tudo_que_existe_esta_no_catalogo() {
        let (mut s, r) = com(); for l in LISTAS { for (i, _) in lista(l) { assert!(s.itens.v.contains_key(&i) || !r.de(e(i, 0)).nome.is_empty(), "a lista cita {i}, que não existe"); } }
        for i in 1..FIM_BLOCOS { if s.itens.v.contains_key(&i) || eh_bloco(i) && !fora(i) && !r.de(e(i, 0)).nome.is_empty() { assert!(s.cat.nomes.iter().any(|q| q.0.id == i), "falta {i}"); } } assert!(s.cat.nomes.len() > 300, "{}", s.cat.nomes.len());
        let mut nomes: Vec<&String> = s.cat.nomes.iter().map(|q| &q.1).collect(); nomes.sort(); let rep: Vec<_> = nomes.windows(2).filter(|w| w[0] == w[1]).map(|w| w[0].clone()).collect(); assert!(rep.is_empty(), "nomes repetidos: {rep:?}");
        for a in 0..ABAS { s.janela = Some(Janela::Criativo(a)); s.cat.vai(a); assert!(a == SOBREVIVENCIA || !s.cat.itens().is_empty()); }
    }
    #[test]
    fn busca_sem_acento_e_rolagem() {
        let (mut s, _) = com(); s.cat.vai(BUSCA); let todos = s.cat.itens().len(); for c in b"maca" { s.cat.tecla((c - b'a') as usize); } assert!(s.cat.itens().contains(&p(260, 0, 1)) && s.cat.itens().len() < 7); s.cat.tecla(27); assert_eq!(s.cat.busca, "mac"); s.cat.tecla(28); assert_eq!(s.cat.itens().len(), todos);
        assert!(s.cat.rola(9999)); assert_eq!(s.cat.linha, s.cat.sobra()); assert!(!s.cat.rola(1) && !s.cat.ve(0).vazia()); s.cat.tecla(25); assert_eq!(s.cat.linha, 0);
    }
    #[test]
    fn cliques_do_criativo() {
        let (mut s, r) = com(); let v = |s: &mut Posse, a| { s.troca_aba(a); }; v(&mut s, 0); let i = s.ve(Vaga::Cat(0)); s.clica(Vaga::Cat(0), false); assert_eq!(s.mao, i); s.clica(Vaga::Cat(0), false); assert_eq!(s.mao.n, 2); s.clica(Vaga::Mochila(3), false); assert_eq!(s.inv[3], i.com(2));
        s.clica(Vaga::Cat(1), true); assert_eq!(s.mao.n, 64); s.clica(Vaga::Cat(0), false); assert!(s.mao.vazia(), "outro item por cima joga fora"); s.manda(Vaga::Cat(1)); assert_eq!(s.inv[0], s.ve(Vaga::Cat(1)).com(64)); s.manda(Vaga::Mochila(0)); assert!(s.inv[0].vazia());
        s.inv = [p(1, 0, 64); 36]; s.manda(Vaga::Cat(1)); assert_eq!(s.inv[8].id, s.ve(Vaga::Cat(1)).id, "barra cheia troca a última"); v(&mut s, SOBREVIVENCIA); s.clica(Vaga::Mochila(20), false); s.clica(Vaga::Lixo, false); assert!(s.mao.vazia() && s.inv[20].vazia()); s.manda(Vaga::Lixo); assert!(s.inv.iter().all(|i| i.vazia()));
        s.inv[12] = p(310, 0, 1); s.manda(Vaga::Mochila(12)); assert_eq!(s.armadura[0].id, 310); s.fecha(); s.abre_criativo(&r); assert_eq!(s.janela, Some(Janela::Criativo(SOBREVIVENCIA)), "lembra da aba");
    }
}
