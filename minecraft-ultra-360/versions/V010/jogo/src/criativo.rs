//! O inventário do criativo como no Java: abas em cima e embaixo, grade de 9 por 5 com rolagem, busca e a aba de sobrevivência.
use crate::{blocos::*, inventario::Vaga, itens::*};
use alloc::{string::{String, ToString}, vec::Vec};
pub const BUSCA: u8 = 5; pub const SOBREVIVENCIA: u8 = 10; pub const ABAS: u8 = 11;
/// Nome, item que ilustra, coluna; as seis primeiras ficam em cima.
pub const ABA: [(&str, (u16, u16), i32); 11] = [("Blocos de construção", (TIJOLOS, 0), 0), ("Blocos coloridos", (LA, 9), 1), ("Blocos naturais", (GRAMA, 0), 2), ("Blocos funcionais", (BANCADA, 0), 3), ("Blocos de redstone", (331, 0), 4), ("Buscar itens", (340, 0), 6),
    ("Ferramentas e utilidades", (278, 0), 0), ("Combate", (276, 0), 1), ("Comidas", (260, 0), 2), ("Ingredientes", (265, 0), 3), ("Inventário de sobrevivência", (BAU, 0), 6)];
/// `número:variante` ou `número:de-até`; o que ninguém lista entra em construção ou em ingredientes.
const LISTAS: [&str; 10] = ["17 5 53 85 126 17:1 5:1 134 126:1 17:2 5:2 135 126:2 17:3 5:3 126:3 162 5:4 126:4 162:1 5:5 126:5 500 502 524 525 1 44 4 67 44:3 48 98 109 44:5 98:1-3 1:1-6 505 506 507 508 509 510 511 24 128 44:1 24:1-2 179 45 108 44:4 168:0-2 112 215 121 206 201 513 514 515 516 517 155 156 44:7 155:1-2 41 42 57 133 22 173 518-521 529 522",
    "35:0-15 172 159:0-15 251:0-15 20 95:0-15", "2 3:2 3 3:1 523 82 13 12 12:1 24 179 79 174 526 80 78 1 505 1:1 1:3 1:5 510 511 512 49 528 216 16 15 14 73 21 129 56 87 88 121 516 17 17:1-3 162:0-1 500 18:0-3 161:0-1 501 6:0-5 504 39 40 31:1-2 32 37 38:0-10 503 175:0-5 338 111 81 295 86 103 170 527 213 19 30 7", "50 89 169 527 58 61 65 54 355 47 91 324 46", "331 152 324 54 61 47 46", "",
    "269 270 271 268 290 273 274 275 272 291 256 257 258 267 292 284 285 286 283 294 277 278 279 276 293 325 326 327 335 259 359 355", "268 272 267 283 276 271 275 258 286 279 298-301 306-317 46 332 344 261 262", "260 360 391 392 393 297 357 363 364 319 320 423 424 365 366 367 375 282 335", "263 263:1 264 388 265 266 351:4 351:15 280 281 287 288 289 318 334 336 337 339 340 348 331 352 353 296 295"];
/// Blocos que não existem como item.
const FORA: [u16; 14] = [AR, AGUA_CORRE, AGUA, LAVA_CORRE, LAVA, CAMA, LAJE_DUPLA, FOGO, TRIGO, ARADA, FORNALHA_ACESA, PORTA, CANA, 0xFFFF];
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
        let existe = |id: u16| itens.v.contains_key(&id) || eh_bloco(id) && id < FIM_BLOCOS && !FORA.contains(&id) && !r.de(e(id, 0)).nome.is_empty();
        self.abas = LISTAS.iter().map(|l| lista(l).into_iter().filter(|q| existe(q.0)).map(|(i, d)| p(i, d, 1)).collect()).collect();
        let resto: Vec<u16> = (1..FIM_BLOCOS).filter(|i| existe(*i) && !self.abas.iter().flatten().any(|q| q.id == *i)).collect(); for i in resto { self.abas[if eh_bloco(i) { 0 } else { 9 }].push(p(i, 0, 1)); }
        for n in 0..self.abas.len() { for k in 0..self.abas[n].len() { let i = self.abas[n][k]; if !self.nomes.iter().any(|q| q.0 == i) { self.nomes.push((i, simples(&itens.nome(i, r)))); } } } self.procura();
    }
    pub fn vai(&mut self, aba: u8) { self.aba = aba % ABAS; self.linha = 0; }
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
    if aba == SOBREVIVENCIA { for i in 0..4 { v.push((Vaga::Armadura(i), 54 + i as i32 / 2 * 54, 6 + i as i32 % 2 * 27)); } for i in 9..36 { let (x, y) = g(i - 9); v.push((Vaga::Mochila(i), 9 + x, 54 + y)); } v.push((Vaga::Lixo, 173, 112)); }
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
        for i in 1..FIM_BLOCOS { if s.itens.v.contains_key(&i) || eh_bloco(i) && !FORA.contains(&i) && !r.de(e(i, 0)).nome.is_empty() { assert!(s.cat.nomes.iter().any(|q| q.0.id == i), "falta {i}"); } } assert!(s.cat.nomes.len() > 300, "{}", s.cat.nomes.len());
        let mut nomes: Vec<&String> = s.cat.nomes.iter().map(|q| &q.1).collect(); nomes.sort(); let rep: Vec<_> = nomes.windows(2).filter(|w| w[0] == w[1]).map(|w| w[0].clone()).collect(); assert!(rep.is_empty(), "nomes repetidos: {rep:?}");
        for a in 0..ABAS { s.janela = Some(Janela::Criativo(a)); s.cat.vai(a); assert!(a == SOBREVIVENCIA || !s.cat.itens().is_empty()); }
    }
    #[test]
    fn busca_sem_acento_e_rolagem() {
        let (mut s, _) = com(); s.cat.vai(BUSCA); let todos = s.cat.itens().len(); for c in b"maca" { s.cat.tecla((c - b'a') as usize); } assert!(s.cat.itens().contains(&p(260, 0, 1)) && s.cat.itens().len() < 5); s.cat.tecla(27); assert_eq!(s.cat.busca, "mac"); s.cat.tecla(28); assert_eq!(s.cat.itens().len(), todos);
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
