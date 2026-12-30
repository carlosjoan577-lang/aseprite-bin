//! Itens com os números da 1.12.2, receitas, fornalha, combustível e o que cada bloco solta.
use crate::{blocos::*, tex};
use alloc::{collections::BTreeMap, format, string::{String, ToString}, vec, vec::Vec};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pilha { pub id: u16, /// Variante do bloco ou gasto da ferramenta
    pub dano: u16, pub n: u8 }
pub const NADA: Pilha = Pilha { id: 0, dano: 0, n: 0 };
pub const fn p(id: u16, dano: u16, n: u8) -> Pilha { Pilha { id, dano, n } }
impl Pilha {
    pub fn vazia(self) -> bool { self.n == 0 || self.id == 0 }
    pub fn igual(self, o: Pilha) -> bool { !self.vazia() && self.id == o.id && self.dano == o.dano }
    pub fn com(self, n: u8) -> Pilha { if n == 0 { NADA } else { Pilha { n, ..self } } }
    pub fn tira(&mut self, n: u8) -> Pilha { let k = n.min(self.n); let r = self.com(k); *self = self.com(self.n - k); r }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Uso { Nada, Comida(u8, f32), /// Tipo, nível, velocidade, duração
    Ferr(Ferramenta, u8, f32, u16), Enxada(u16), /// Lugar (0 cabeça a 3 pés), pontos, duração
    Arma(u8, u8, u16), Coloca(Estado) }
#[derive(Clone, Debug)]
pub struct Item { pub nome: String, pub tex: u16, pub max: u8, pub uso: Uso }
struct Receita { l: usize, a: usize, solta: bool, c: Vec<(u16, u16)>, sai: Pilha }
pub struct Itens { pub v: BTreeMap<u16, Item>, receitas: Vec<Receita> }
/// Vale qualquer variante.
const TODOS: u16 = 0xFFFF;
/// `saída = linhas separadas por / ; letra=item`. Com `~` a ordem não importa.
const RECEITAS: &str = "
5:0x4=A;A=17:0|5:1x4=A;A=17:1|5:2x4=A;A=17:2|5:3x4=A;A=17:3|5:4x4=A;A=162:0|5:5x4=A;A=162:1|280x4=A/A;A=5|58=AA/AA;A=5|54=AAA/A.A/AAA;A=5|61=AAA/A.A/AAA;A=4|50x4=A/B;A=263;B=280
65x3=A.A/AAA/A.A;A=280|85x3=ABA/ABA;A=5:0;B=280|324x3=AA/AA/AA;A=5:0|355=AAA/BBB;A=35;B=5|47=AAA/BBB/AAA;A=5;B=340|340=~AAAB;A=339;B=334|339x3=AAA;A=338|297=AAA;A=296|353=A;A=338|351:15x3=A;A=352
325=A.A/.A.;A=265|359=.A/A.;A=265|259=~AB;A=265;B=318|261=.AB/A.B/.AB;A=280;B=287|262x4=A/B/C;A=318;B=280;C=288|281x4=A.A/.A.;A=5|282=~ABC;A=39;B=40;C=281|46=ABA/BAB/ABA;A=289;B=12|35:0=AA/AA;A=287|35:11=~AB;A=35:0;B=351:4
502x4=A;A=500|41=AAA/AAA/AAA;A=266|42=AAA/AAA/AAA;A=265|57=AAA/AAA/AAA;A=264|133=AAA/AAA/AAA;A=388|22=AAA/AAA/AAA;A=351:4|152=AAA/AAA/AAA;A=331|173=AAA/AAA/AAA;A=263:0|170=AAA/AAA/AAA;A=296|103=AAA/AAA/AAA;A=360|80=AA/AA;A=332|82=AA/AA;A=337|89=AA/AA;A=348
266x9=A;A=41|265x9=A;A=42|264x9=A;A=57|388x9=A;A=133|351:4x9=A;A=22|331x9=A;A=152|263:0x9=A;A=173|296x9=A;A=170|24=AA/AA;A=12:0|45=AA/AA;A=336|98x4=AA/AA;A=1:0|91=A/B;A=86;B=50|98:1=~AB;A=98:0;B=106|48=~AB;A=4;B=106|1:1=~AB;A=1:3;B=4|1:3x2=AB/BA;A=4;B=155|1:5x2=~AB;A=1:3;B=4
44:0x6=AAA;A=1:0|44:1x6=AAA;A=24|44:3x6=AAA;A=4|44:4x6=AAA;A=45|44:5x6=AAA;A=98|44:7x6=AAA;A=155|126:0x6=AAA;A=5:0|126:1x6=AAA;A=5:1|126:2x6=AAA;A=5:2|126:3x6=AAA;A=5:3|126:4x6=AAA;A=5:4|126:5x6=AAA;A=5:5
53x4=A../AA./AAA;A=5:0|134x4=A../AA./AAA;A=5:1|135x4=A../AA./AAA;A=5:2|67x4=A../AA./AAA;A=4|108x4=A../AA./AAA;A=45|109x4=A../AA./AAA;A=98|128x4=A../AA./AAA;A=24|156x4=A../AA./AAA;A=155";
/// Material: número, item, espada, pá, picareta, machado, enxada, nível, velocidade, duração, nome
const MATERIAIS: [(u16, [u16; 5], u8, f32, u16, &str, u16); 5] = [(5, [268, 269, 270, 271, 290], 1, 2.0, 59, "madeira", tex::ESPADA_MADEIRA), (4, [272, 273, 274, 275, 291], 2, 4.0, 131, "pedra", tex::ESPADA_PEDRA), (265, [267, 256, 257, 258, 292], 3, 6.0, 250, "ferro", tex::ESPADA_FERRO), (266, [283, 284, 285, 286, 294], 1, 12.0, 32, "ouro", tex::ESPADA_OURO), (264, [276, 277, 278, 279, 293], 4, 8.0, 1561, "diamante", tex::ESPADA_DIAMANTE)];
/// Material, primeiro número, pontos de cada peça, duração base, nome, textura do capacete
const ARMADURAS: [(u16, u16, [u8; 4], u16, &str, u16); 4] = [(334, 298, [1, 3, 2, 1], 5, "couro", tex::CAPACETE_COURO), (265, 306, [2, 6, 5, 2], 15, "ferro", tex::CAPACETE_FERRO), (264, 310, [3, 8, 6, 3], 33, "diamante", tex::CAPACETE_DIAMANTE), (266, 314, [2, 5, 3, 1], 7, "ouro", tex::CAPACETE_OURO)];
fn le_item(s: &str) -> Option<(u16, u16)> { match s.split_once(':') { Some((a, b)) => Some((a.parse().ok()?, b.parse().ok()?)), None => Some((s.parse().ok()?, TODOS)) } }
impl Itens {
    pub fn novo() -> Self {
        use Uso::*;
        let mut s = Self { v: BTreeMap::new(), receitas: Vec::new() };
        let mut i = |id: u16, nome: &str, tex: u16, max: u8, uso: Uso| { s.v.insert(id, Item { nome: nome.into(), tex, max, uso }); };
        for (id, n, t) in [(263, "Carvão", tex::CARVAO), (264, "Diamante", tex::DIAMANTE), (265, "Lingote de ferro", tex::LINGOTE_FERRO), (266, "Lingote de ouro", tex::LINGOTE_OURO), (280, "Graveto", tex::GRAVETO), (281, "Tigela", tex::TIGELA), (287, "Linha", tex::LINHA), (288, "Pena", tex::PENA), (289, "Pólvora", tex::POLVORA), (296, "Trigo", tex::TRIGO_ITEM), (318, "Sílex", tex::SILEX), (331, "Redstone", tex::REDSTONE),
            (334, "Couro", tex::COURO), (336, "Tijolo", tex::TIJOLO_ITEM), (337, "Argila", tex::BOLA_ARGILA), (339, "Papel", tex::PAPEL), (340, "Livro", tex::LIVRO), (348, "Pó de pedra luminosa", tex::PO_LUMINOSO), (351, "Lápis-lazúli", tex::LAPIS), (352, "Osso", tex::OSSO), (353, "Açúcar", tex::ACUCAR), (388, "Esmeralda", tex::ESMERALDA), (262, "Flecha", tex::FLECHA)] { i(id, n, t, 64, Nada); }
        for (id, n, t, m) in [(332, "Bola de neve", tex::BOLA_NEVE, 16), (344, "Ovo", tex::OVO, 16), (325, "Balde", tex::BALDE, 16), (326, "Balde de água", tex::BALDE_AGUA, 1), (327, "Balde de lava", tex::BALDE_LAVA, 1), (335, "Balde de leite", tex::BALDE_LEITE, 1)] { i(id, n, t, m, Nada); }
        for (id, n, t, f, k) in [(260, "Maçã", tex::MACA, 4, 0.3), (297, "Pão", tex::PAO, 5, 0.6), (319, "Costeleta de porco crua", tex::PORCO_CRU, 3, 0.3), (320, "Costeleta de porco assada", tex::PORCO_ASSADO, 8, 0.8), (357, "Biscoito", tex::BISCOITO, 2, 0.1), (360, "Fatia de melancia", tex::MELANCIA_FATIA, 2, 0.3), (363, "Bife cru", tex::BOI_CRU, 3, 0.3), (364, "Bife", tex::BOI_ASSADO, 8, 0.8), (365, "Frango cru", tex::FRANGO_CRU, 2, 0.3), (366, "Frango assado", tex::FRANGO_ASSADO, 6, 0.6),
            (367, "Carne podre", tex::CARNE_PODRE, 4, 0.1), (375, "Olho de aranha", tex::OLHO_ARANHA, 2, 0.8), (391, "Cenoura", tex::CENOURA, 3, 0.6), (392, "Batata", tex::BATATA, 1, 0.3), (393, "Batata assada", tex::BATATA_ASSADA, 5, 0.6), (423, "Carneiro cru", tex::CARNEIRO_CRU, 2, 0.3), (424, "Carneiro assado", tex::CARNEIRO_ASSADO, 6, 0.8)] { i(id, n, t, 64, Comida(f, k)); }
        i(282, "Ensopado de cogumelos", tex::ENSOPADO, 1, Comida(6, 0.6));
        i(295, "Sementes de trigo", tex::SEMENTES, 64, Coloca(e(TRIGO, 0))); i(324, "Porta de carvalho", tex::PORTA_ITEM, 64, Coloca(e(PORTA, 0))); i(338, "Cana-de-açúcar", tex::CANA_ITEM, 64, Coloca(e(CANA, 0))); i(355, "Cama", tex::CAMA_ITEM, 1, Coloca(e(CAMA, 0)));
        i(259, "Isqueiro", tex::ISQUEIRO, 1, Ferr(Ferramenta::Nenhuma, 0, 1.0, 64)); i(359, "Tesoura", tex::TESOURA, 1, Ferr(Ferramenta::Tesoura, 1, 5.0, 238)); i(261, "Arco", tex::ARCO, 1, Ferr(Ferramenta::Nenhuma, 0, 1.0, 384));
        let mut mais = String::new();
        for (m, ids, nivel, vel, dura, nome, t) in MATERIAIS {
            for (k, (f, n)) in [(Ferramenta::Espada, "Espada"), (Ferramenta::Pa, "Pá"), (Ferramenta::Picareta, "Picareta"), (Ferramenta::Machado, "Machado")].into_iter().enumerate() { i(ids[k], &format!("{n} de {nome}"), t + k as u16 * 5, 1, Ferr(f, nivel, if f == Ferramenta::Espada { 1.5 } else { vel }, dura)); }
            i(ids[4], &format!("Enxada de {nome}"), t + 20, 1, Enxada(dura));
            for (id, r) in ids.into_iter().zip(["A/A/B", "A/B/B", "AAA/.B./.B.", "AA/AB/.B", "AA/.B/.B"]) { mais += &format!("|{id}={r};A={m};B=280"); }
        }
        for (m, ini, pt, base, nome, t) in ARMADURAS { for (k, (n, r)) in [("Capacete", "AAA/A.A"), ("Peitoral", "A.A/AAA/AAA"), ("Calça", "AAA/A.A/A.A"), ("Botas", "A.A/A.A")].into_iter().enumerate() { i(ini + k as u16, &format!("{n} de {nome}"), t + k as u16 * 4, 1, Arma(k as u8, pt[k], base * [11, 16, 15, 13][k])); mais += &format!("|{}={r};A={m}", ini + k as u16); } }
        s.receitas = RECEITAS.split(['|', '\n']).chain(mais.split('|')).filter(|r| !r.is_empty()).filter_map(Self::receita).collect(); s
    }
    fn receita(t: &str) -> Option<Receita> {
        let (sai, resto) = t.split_once('=')?; let (sai, n) = sai.split_once('x').unwrap_or((sai, "1")); let s = le_item(sai)?; let mut v = resto.split(';'); let d = v.next()?;
        let nomes: Vec<(char, (u16, u16))> = v.filter_map(|q| { let (a, b) = q.split_once('=')?; Some((a.chars().next()?, le_item(b)?)) }).collect(); let (solta, d) = (d.starts_with('~'), d.trim_start_matches('~'));
        let c = d.chars().filter(|c| *c != '/').map(|c| if c == '.' { Some((0, 0)) } else { nomes.iter().find(|n| n.0 == c).map(|n| n.1) }).collect::<Option<Vec<_>>>()?;
        let a = d.split('/').count(); Some(Receita { l: c.len() / a, a, solta, c, sai: p(s.0, if s.1 == TODOS { 0 } else { s.1 }, n.parse().ok()?) })
    }
    pub fn max(&self, i: Pilha) -> u8 { self.v.get(&i.id).map_or(if i.id == CAMA { 1 } else { 64 }, |v| v.max) }
    pub fn uso(&self, i: Pilha) -> Uso { if i.vazia() { Uso::Nada } else if let Some(v) = self.v.get(&i.id) { v.uso } else if eh_bloco(i.id) { Uso::Coloca(e(i.id, i.dano & 15)) } else { Uso::Nada } }
    pub fn dura(&self, i: Pilha) -> u16 { match self.uso(i) { Uso::Ferr(_, _, _, d) | Uso::Enxada(d) | Uso::Arma(_, _, d) => d, _ => 0 } }
    pub fn textura(&self, i: Pilha) -> u16 { match (i.id, i.dano) { (263, 1) => tex::CARVAO_VEGETAL, (351, 15) => tex::PO_OSSO, _ => self.v.get(&i.id).map_or(tex::BRANCO, |v| v.tex) } }
    pub fn nome(&self, i: Pilha, r: &Registro) -> String {
        const M: [&str; 6] = ["carvalho", "abeto", "bétula", "selva", "acácia", "carvalho escuro"]; const C: [&str; 16] = ["branco", "laranja", "magenta", "azul-claro", "amarelo", "lima", "rosa", "cinza", "cinza-claro", "ciano", "roxo", "azul", "marrom", "verde", "vermelho", "preto"]; let d = i.dano as usize;
        match i.id {
            263 if d == 1 => "Carvão vegetal".into(), 351 if d == 15 => "Farinha de osso".into(), PEDRA => ["Pedra", "Granito", "Granito polido", "Diorito", "Diorito polido", "Andesito", "Andesito polido"][d.min(6)].into(),
            TABUAS => format!("Tábuas de {}", M[d.min(5)]), TRONCO => format!("Tronco de {}", M[d & 3]), TRONCO2 => format!("Tronco de {}", M[4 + (d & 1)]), FOLHAS => format!("Folhas de {}", M[d & 3]), FOLHAS2 => format!("Folhas de {}", M[4 + (d & 1)]), MUDA => format!("Muda de {}", M[d.min(5)]), LAJE_MADEIRA => format!("Laje de {}", M[(d & 7).min(5)]),
            LA => format!("Lã: {}", C[d & 15]), CONCRETO => format!("Concreto: {}", C[d & 15]), TERRACOTA => format!("Terracota: {}", C[d & 15]), CAPIM if d == 2 => "Samambaia".into(), AREIA if d == 1 => "Areia vermelha".into(),
            FLOR => ["Papoula", "Orquídea azul", "Allium", "Houstonia", "Tulipa vermelha", "Tulipa laranja", "Tulipa branca", "Tulipa rosa", "Margarida", "Centáurea", "Lírio-do-vale"][d.min(10)].into(), ALTA => ["Girassol", "Lilás", "Capim alto", "Samambaia alta", "Roseira", "Peônia"][(d & 7).min(5)].into(), TERRA if d == 1 => "Terra grossa".into(), TERRA if d == 2 => "Podzol".into(), VIDRO_COR => format!("Vidro: {}", C[d & 15]),
            ARENITO if d == 1 => "Arenito talhado".into(), ARENITO if d == 2 => "Arenito liso".into(), QUARTZO if d == 1 => "Quartzo talhado".into(), QUARTZO if d == 2 => "Pilar de quartzo".into(), PRISMARINHO => ["Prismarinho", "Tijolos de prismarinho", "Prismarinho escuro"][d.min(2)].into(), TIJ_PEDRA if d & 3 > 0 => ["", "Tijolos de pedra com musgo", "Tijolos de pedra rachados", "Tijolos de pedra talhados"][d & 3].into(), LAJE => match d & 7 { 1 => "Laje de arenito", 3 => "Laje de pedregulho", 4 => "Laje de tijolos", 5 => "Laje de tijolos de pedra", 7 => "Laje de quartzo", _ => "Laje de pedra" }.into(),
            id => self.v.get(&id).map_or_else(|| r.de(e(if eh_bloco(id) { id } else { 0 }, 0)).nome.clone(), |v| v.nome.clone()),
        }
    }
    /// O que sai da grade de `lado` x `lado`.
    pub fn monta(&self, g: &[Pilha], lado: usize) -> Pilha {
        let cheio = |x: usize, y: usize| !g[y * lado + x].vazia(); let col = |x| (0..lado).any(|y| cheio(x, y)); let lin = |y| (0..lado).any(|x| cheio(x, y));
        let Some(x0) = (0..lado).find(|x| col(*x)) else { return NADA }; let x1 = (0..lado).rfind(|x| col(*x)).unwrap_or(0); let y0 = (0..lado).find(|y| lin(*y)).unwrap_or(0); let y1 = (0..lado).rfind(|y| lin(*y)).unwrap_or(0); let (l, a) = (x1 - x0 + 1, y1 - y0 + 1);
        let serve = |c: (u16, u16), i: Pilha| if c.0 == 0 { i.vazia() } else { !i.vazia() && i.id == c.0 && (c.1 == TODOS || c.1 == i.dano) };
        let bate = |r: &&Receita| if r.solta {
            let mut resta: Vec<Pilha> = g[..lado * lado].iter().copied().filter(|i| !i.vazia()).collect(); resta.len() == r.c.len() && r.c.iter().all(|c| resta.iter().position(|i| serve(*c, *i)).map(|n| resta.swap_remove(n)).is_some())
        } else { r.l == l && r.a == a && [false, true].iter().any(|vira| (0..a).all(|y| (0..l).all(|x| serve(r.c[y * l + if *vira { l - 1 - x } else { x }], g[(y0 + y) * lado + x0 + x])))) };
        self.receitas.iter().find(bate).map_or(NADA, |r| r.sai)
    }
    pub fn receitas(&self) -> usize { self.receitas.len() }
}
/// Resultado da fornalha e a experiência.
pub fn assa(i: Pilha) -> Option<(Pilha, f32)> {
    Some(match i.id { 319 => (p(320, 0, 1), 0.35), 363 => (p(364, 0, 1), 0.35), 365 => (p(366, 0, 1), 0.35), 423 => (p(424, 0, 1), 0.35), 392 => (p(393, 0, 1), 0.35), MIN_FERRO => (p(265, 0, 1), 0.7), MIN_OURO => (p(266, 0, 1), 1.0), MIN_DIAMANTE => (p(264, 0, 1), 1.0), MIN_CARVAO => (p(263, 0, 1), 0.1), MIN_REDSTONE => (p(331, 0, 1), 0.7), MIN_LAPIS => (p(351, 4, 1), 0.2), MIN_ESMERALDA => (p(388, 0, 1), 1.0),
        AREIA => (p(VIDRO, 0, 1), 0.1), PEDREGULHO => (p(PEDRA, 0, 1), 0.1), 337 => (p(336, 0, 1), 0.3), ARGILA => (p(BARRO, 0, 1), 0.35), TRONCO | TRONCO2 | CEREJA_TRONCO => (p(263, 1, 1), 0.15), TIJ_PEDRA if i.dano == 0 => (p(TIJ_PEDRA, 2, 1), 0.1), _ => return None })
}
/// Ticks que o combustível queima.
pub fn queima(i: Pilha) -> u16 {
    if i.vazia() { return 0; }
    match i.id { 263 => 1600, 173 => 16000, 327 => 20000, 280 | MUDA | LA => 100, 268..=271 | 290 => 200, LAJE_MADEIRA => 150, TABUAS | TRONCO | TRONCO2 | CEREJA_TRONCO | CEREJA_TABUAS | BANCADA | BAU | CERCA | ESTANTE | ESCADA_MADEIRA | 134 | 135 | ESCADA_MAO | 261 => 300, 324 => 200, 281 => 100, _ => 0 }
}
/// O que o bloco solta quando é quebrado com esta ferramenta. `r` sorteia de 0 a n-1.
pub fn queda(b: &Bloco, s: Estado, f: (Ferramenta, u8), r: &mut impl FnMut(u32) -> u32) -> Vec<Pilha> {
    if !colhe(b, f) { return Vec::new(); }
    let (i, m) = (id(s), meta(s)); let um = |a, d| vec![p(a, d, 1)]; let tesoura = f.0 == Ferramenta::Tesoura; let n = |id, dano, n: u32| if n == 0 { Vec::new() } else { vec![p(id, dano, n as u8)] };
    match i {
        AR | MATRIZ | AGUA | AGUA_CORRE | LAVA | LAVA_CORRE | FOGO | VIDRO | GELO => Vec::new(), GRAMA | ARADA => um(TERRA, 0), PEDRA => if m == 0 { um(PEDREGULHO, 0) } else { um(PEDRA, m) },
        FOLHAS | FOLHAS2 => { let k = if i == FOLHAS { m & 3 } else { 4 + (m & 1) }; if tesoura { return um(i, if i == FOLHAS { m & 3 } else { m & 1 }); } let mut v = Vec::new(); if r(if k == 3 { 40 } else { 20 }) == 0 { v.push(p(MUDA, k, 1)); } if matches!(k, 0 | 5) && r(200) == 0 { v.push(p(260, 0, 1)); } v }
        CEREJA_FOLHAS => if tesoura { um(i, 0) } else if r(20) == 0 { um(MUDA_CEREJA, 0) } else { n(280, 0, u32::from(r(50) == 0)) }, VIDRO_COR => Vec::new(), ARDOSIA => um(506, 0), TERRA => um(TERRA, m & 1), PETALAS => um(PETALAS, 15),
        ALTA => match m & 7 { k @ (2 | 3) => if tesoura { n(CAPIM, k - 1, 2) } else if r(8) == 0 { um(295, 0) } else { Vec::new() }, k => um(ALTA, k) }, CEREJA_TRONCO | BASALTO | OSSO => um(i, 0),
        CAPIM => if tesoura { um(CAPIM, m) } else if r(8) == 0 { um(295, 0) } else { Vec::new() }, ARBUSTO => n(280, 0, r(3)), MIN_CARVAO => um(263, 0), MIN_DIAMANTE => um(264, 0), MIN_ESMERALDA => um(388, 0), MIN_LAPIS => n(351, 4, 4 + r(5)), MIN_REDSTONE => n(331, 0, 4 + r(2)),
        CASCALHO => if r(10) == 0 { um(318, 0) } else { um(CASCALHO, 0) }, ARGILA => n(337, 0, 4), LUMINOSA => n(348, 0, 2 + r(3)), MELANCIA => n(360, 0, 3 + r(5)), ESTANTE => n(340, 0, 3), NEVE => n(332, 0, u32::from(m & 7) + 1), BLOCO_NEVE => n(332, 0, 4), TEIA => if tesoura { um(TEIA, 0) } else { um(287, 0) },
        TRIGO => if m >= 7 { let mut v = um(296, 0); v.extend(n(295, 0, r(4))); v } else { um(295, 0) }, PORTA => um(324, 0), CAMA => um(355, 0), CANA => um(338, 0), LAJE_DUPLA => n(LAJE, m & 7, 2), LAJE | LAJE_MADEIRA => um(i, m & 7), TRONCO => um(i, m & 3), TRONCO2 => um(i, m & 1), FORNALHA_ACESA => um(FORNALHA, 0),
        ARENITO | QUARTZO | PRISMARINHO | LA | CONCRETO | TERRACOTA | FLOR | AREIA | TIJ_PEDRA | TABUAS | MUDA => um(i, m), _ => um(i, 0),
    }
}
/// A ferramenta certa faz o bloco soltar algo.
pub fn colhe(b: &Bloco, f: (Ferramenta, u8)) -> bool { b.nivel == 0 || b.ferramenta == f.0 && f.1 >= b.nivel }
/// Para guardar em texto.
pub fn escreve(v: &[Pilha]) -> String { v.iter().enumerate().filter(|(_, i)| !i.vazia()).map(|(n, i)| format!(" {n}:{}:{}:{}", i.id, i.dano, i.n)).collect::<Vec<_>>().concat().to_string() }
pub fn le<'a>(v: &mut [Pilha], t: impl Iterator<Item = &'a str>) { for q in t { let n: Vec<u16> = q.split(':').filter_map(|v| v.parse().ok()).collect(); if let [i, id, dano, n] = n[..] && let Some(x) = v.get_mut(i as usize) && n <= 64 { *x = p(id, dano, n as u8); } } }
#[cfg(test)]
mod testes {
    use super::*;
    fn g(t: &[(usize, u16, u16)]) -> [Pilha; 9] { let mut g = [NADA; 9]; for (n, id, d) in t { g[*n] = p(*id, *d, 1); } g }
    #[test]
    fn receitas_da_1_12() {
        let i = Itens::novo(); assert_eq!(i.receitas(), RECEITAS.matches('=').count() - RECEITAS.matches(';').count() + 25 + 16, "alguma receita não foi entendida");
        for r in &i.receitas { assert_eq!(r.c.len(), r.l * r.a); for (id, _) in r.c.iter().chain([&(r.sai.id, 0)]) { assert!(*id == 0 || i.v.contains_key(id) || eh_bloco(*id), "{id}"); } }
        assert_eq!(i.monta(&g(&[(4, 17, 2)]), 3), p(5, 2, 4)); assert_eq!(i.monta(&g(&[(2, 5, 1), (5, 5, 3)]), 3), p(280, 0, 4)); assert_eq!(i.monta(&g(&[(0, 5, 0), (1, 5, 0), (2, 5, 0), (4, 280, 0), (7, 280, 0)]), 3), p(270, 0, 1));
        for v in [[0, 1, 3, 4, 7], [0, 1, 3, 4, 6]] { let m = if v[4] == 7 { [4, 7] } else { [3, 6] }; let mut q = NADA; for a in [v] { q = i.monta(&g(&a.map(|n| (n, if m.contains(&n) { 280 } else { 4 }, 0))), 3); } assert_eq!(q, p(275, 0, 1), "machado e o espelhado"); }
        assert_eq!(i.monta(&g(&[(8, 39, 0), (0, 281, 0), (5, 40, 0)]), 3), p(282, 0, 1)); assert_eq!(i.monta(&g(&[(0, 5, 0), (8, 5, 0)]), 3), NADA); assert_eq!(i.monta(&[p(263, 1, 5), NADA, p(280, 0, 2), NADA], 2), p(50, 0, 4)); assert_eq!(i.monta(&[NADA; 9], 3), NADA);
    }
    #[test]
    fn cada_bloco_solta_o_certo() {
        let r = Registro::novo(); let mut z = |_: u32| 1; let mao = (Ferramenta::Nenhuma, 0); let mut q = |s, f| queda(r.de(s), s, f, &mut z);
        assert_eq!(q(e(PEDRA, 0), mao), []); assert_eq!(q(e(PEDRA, 0), (Ferramenta::Picareta, 1)), [p(PEDREGULHO, 0, 1)]); assert_eq!(q(e(MIN_FERRO, 0), (Ferramenta::Picareta, 1)), []); assert_eq!(q(e(MIN_FERRO, 0), (Ferramenta::Picareta, 2)), [p(MIN_FERRO, 0, 1)]);
        assert_eq!(q(e(GRAMA, 0), mao), [p(TERRA, 0, 1)]); assert_eq!(q(e(TRONCO, 10), mao), [p(TRONCO, 2, 1)]); assert_eq!(q(e(VIDRO, 0), mao), []); assert_eq!(q(e(TRIGO, 7), mao), [p(296, 0, 1), p(295, 0, 1)]); assert_eq!(q(e(OBSIDIANA, 0), (Ferramenta::Picareta, 3)), []);
        let i = Itens::novo(); for b in (0..FIM_BLOCOS).filter(|b| !r.de(e(*b, 0)).nome.is_empty()) { for m in 0..16 { for v in queda(r.de(e(b, m)), e(b, m), (Ferramenta::Picareta, 4), &mut |_| 0) { assert!(!i.nome(v, &r).is_empty(), "{b}:{m}"); assert!(eh_bloco(v.id) || i.v.contains_key(&v.id)); } } }
        let mut v = [NADA; 36]; v[3] = p(17, 2, 64); v[35] = p(270, 12, 1); let t = escreve(&v); let mut w = [NADA; 36]; le(&mut w, t.split(' ')); assert_eq!(v, w);
    }
}
