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
65x3=A.A/AAA/A.A;A=280|324x3=AA/AA/AA;A=5:0|47=AAA/BBB/AAA;A=5;B=340|340=~AAAB;A=339;B=334|339x3=AAA;A=338|297=AAA;A=296|353=A;A=338|351:15x3=A;A=352
325=A.A/.A.;A=265|359=.A/A.;A=265|259=~AB;A=265;B=318|261=.AB/A.B/.AB;A=280;B=287|262x4=A/B/C;A=318;B=280;C=288|281x4=A.A/.A.;A=5|282=~ABC;A=39;B=40;C=281|46=ABA/BAB/ABA;A=289;B=12|35:0=AA/AA;A=287
502x4=A;A=500|41=AAA/AAA/AAA;A=266|42=AAA/AAA/AAA;A=265|57=AAA/AAA/AAA;A=264|133=AAA/AAA/AAA;A=388|22=AAA/AAA/AAA;A=351:4|152=AAA/AAA/AAA;A=331|173=AAA/AAA/AAA;A=263:0|170=AAA/AAA/AAA;A=296|103=AAA/AAA/AAA;A=360|80=AA/AA;A=332|82=AA/AA;A=337|89=AA/AA;A=348
266x9=A;A=41|265x9=A;A=42|264x9=A;A=57|388x9=A;A=133|351:4x9=A;A=22|331x9=A;A=152|263:0x9=A;A=173|296x9=A;A=170|24=AA/AA;A=12:0|45=AA/AA;A=336|98x4=AA/AA;A=1:0|91=A/B;A=86;B=50|98:1=~AB;A=98:0;B=106|48=~AB;A=4;B=106|1:1=~AB;A=1:3;B=4|1:3x2=AB/BA;A=4;B=155|1:5x2=~AB;A=1:3;B=4
44:0x6=AAA;A=1:0|44:1x6=AAA;A=24|44:3x6=AAA;A=4|44:4x6=AAA;A=45|44:5x6=AAA;A=98|44:7x6=AAA;A=155|126:0x6=AAA;A=5:0|126:1x6=AAA;A=5:1|126:2x6=AAA;A=5:2|126:3x6=AAA;A=5:3|126:4x6=AAA;A=5:4|126:5x6=AAA;A=5:5
53x4=A../AA./AAA;A=5:0|134x4=A../AA./AAA;A=5:1|135x4=A../AA./AAA;A=5:2|67x4=A../AA./AAA;A=4|108x4=A../AA./AAA;A=45|109x4=A../AA./AAA;A=98|128x4=A../AA./AAA;A=24|156x4=A../AA./AAA;A=155
23=AAA/ABA/ACA;A=4;B=261;C=331|158=AAA/A.A/ABA;A=4;B=331|25=AAA/ABA/AAA;A=5;B=331|27x6=A.A/ABA/ACA;A=266;B=280;C=331|28x6=A.A/ABA/ACA;A=265;B=70;C=331|66x16=A.A/ABA/A.A;A=265;B=280|157x6=ABA/ACA/ABA;A=265;B=280;C=76|29=A/B;A=341;B=33|33=AAA/BCB/BDB;A=5;B=4;C=265;D=331|69=A/B;A=280;B=4|70=AA;A=1:0|72=AA;A=5|147=AA;A=266|148=AA;A=265|77=~A;A=1:0|143=~A;A=5|76=A/B;A=331;B=280|123=.A./ABA/.A.;A=331;B=89|131x2=A/B/C;A=265;B=280;C=5
356=ABA/CCC;A=76;B=331;C=1:0|404=.A./ABA/CCC;A=76;B=406;C=1:0|151=AAA/BBB/CCC;A=20;B=406;C=126|154=A.A/ABA/.A.;A=265;B=54|146=~AB;A=54;B=131|218=AAA/BBC/AAA;A=4;B=331;C=406|165=AAA/AAA/AAA;A=341|341x9=A;A=165|598=.A./ABA/.A.;A=331;B=170|84=AAA/ABA/AAA;A=5;B=264|101x16=AAA/AAA;A=265|102x16=AAA/AAA;A=20|167=AA/AA;A=265
330x3=AA/AA/AA;A=265|427x3=AA/AA/AA;A=5:1|428x3=AA/AA/AA;A=5:2|429x3=AA/AA/AA;A=5:3|430x3=AA/AA/AA;A=5:4|431x3=AA/AA/AA;A=5:5|612x3=AA/AA/AA;A=502|613x3=AA/AA/AA;A=524|614x3=AA/AA/AA;A=525|615x3=AA/AA/AA;A=459|616x3=AA/AA/AA;A=575|96x2=AAA/AAA;A=5:0|617x2=AAA/AAA;A=5:1|618x2=AAA/AAA;A=5:2|619x2=AAA/AAA;A=5:3|620x2=AAA/AAA;A=5:4|621x2=AAA/AAA;A=5:5|622x2=AAA/AAA;A=502|623x2=AAA/AAA;A=524|624x2=AAA/AAA;A=525|625x2=AAA/AAA;A=459|626x2=AAA/AAA;A=575
354=AAA/BCB/DDD;A=335;B=353;C=344;D=296|116=.A./BCB/CCC;A=340;B=264;C=49|380=A.A/A.A/AAA;A=265|138=AAA/ABA/CCC;A=20;B=399;C=49|390=A.A/.A.;A=336|145=AAA/.B./BBB;A=42;B=265|198x4=A/B;A=369;B=433|202=A/A;A=205|201x4=AA/AA;A=433|112=AA/AA;A=405|215=AB/BA;A=405;B=372|155=AA/AA;A=406|168:0=AA/AA;A=409|168:1=AAA/AAA/AAA;A=409|168:2=AAA/ABA/AAA;A=409;B=351:0|169=ABA/BBB/ABA;A=409;B=410|213=AA/AA;A=378|214=AAA/AAA/AAA;A=372|216=AAA/AAA/AAA;A=351:15|351:15x9=A;A=216|44:6x6=AAA;A=112|155:2x2=A/A;A=155:0|155:1=A/A;A=44:7|24:1=A/A;A=44:1|24:2x4=AA/AA;A=24:0|1:2x4=AA/AA;A=1:1|1:4x4=AA/AA;A=1:3|1:6x4=AA/AA;A=1:5
371x9=A;A=266|266=AAA/AAA/AAA;A=371|452x9=A;A=265|265=AAA/AAA/AAA;A=452|531=AAA/AAA/AAA;A=460|532=AAA/AAA/AAA;A=461|533=AAA/AAA/AAA;A=462|460x9=A;A=531|461x9=A;A=532|462x9=A;A=533|518=AAA/AAA/AAA;A=459|459x9=A;A=518|519x4=AA/AA;A=518|521x4=AA/AA;A=520|566x4=AA/AA;A=564|567x4=AA/AA;A=565|568=A/A;A=681|569x4=.A./ABA/.C.;A=518;B=369;C=331|605x4=.A./A.A/.A.;A=518|463=~AAAABBBB;A=464;B=266|529=AAA/AAA/AAA;A=463|463x9=A;A=529|522=AA/AA;A=465|597=AAA/ABA/AAA;A=98:3;B=265
507x4=AA/AA;A=506|508x4=AA/AA;A=507|509x4=AA/AA;A=508|546=A/A;A=674|549x4=AA/AA;A=510|550x4=AA/AA;A=549|551=A/A;A=696|514x4=AA/AA;A=513|515x4=AA/AA;A=514|552=A/A;A=679|555x4=AA/AA;A=516|530x4=AA/AA;A=155:0|98:3=A/A;A=44:5|48=~AB;A=4;B=523|98:1=~AB;A=98:0;B=523|562=AA/AA;A=454|563=AA/AA;A=466|526=AAA/AAA/AAA;A=174|174=AAA/AAA/AAA;A=79
575x4=A;A=574|524x4=A;A=572|525x4=A;A=573|5:0x4=A;A=576|5:1x4=A;A=577|5:2x4=A;A=578|5:3x4=A;A=579|5:4x4=A;A=580|5:5x4=A;A=581|502x4=A;A=582|524x4=A;A=583|525x4=A;A=584|575x4=A;A=585
586=ABA/A.A/ABA;A=5;B=126|587=AAA/ABA/CCC;A=265;B=61;C=43:8|589=.A./ABA/.A.;A=17;B=61|591=AA/BB/BB;A=339;B=5|592=AA/BB/BB;A=318;B=5|593=AA/BB/BB;A=265;B=5|594=AA/BB;A=287;B=5|595=AAA/BBB/AAA;A=5;B=466|599=.A./ABA/CCC;A=280;B=263;C=17|600=AAA/ABA/AAA;A=452;B=50|601=AAA/ABA/AAA;A=452;B=602|602x4=A/B/C;A=263;B=280;C=557|602x4=A/B/C;A=263;B=280;C=88|604=A/B/A;A=452;B=265
322=AAA/ABA/AAA;A=266;B=260|396=AAA/ABA/AAA;A=371;B=391|382=AAA/ABA/AAA;A=371;B=360|400=~ABC;A=86;B=344;C=353|413=~ABCDE;A=412;B=281;C=391;D=393;E=39|413=~ABCDE;A=412;B=281;C=391;D=393;E=40|436=AAA/AAA/.B.;A=434;B=281|361x4=A;A=86|362=A;A=360|374x3=A.A/.A.;A=20|377x2=A;A=369|378=~AB;A=377;B=341|381=~AB;A=368;B=377|385x3=~ABC;A=289;B=377;C=263|353x3=~A;A=454|456=~ABCD;A=39;B=40;C=281;D=38|334=AA/AA;A=415
351:1=~A;A=38:0|351:1=~A;A=38:4|351:1=~A;A=434|351:11=~A;A=37:0|351:12=~A;A=38:1|351:13=~A;A=38:2|351:7=~A;A=38:3|351:14=~A;A=38:5|351:7=~A;A=38:6|351:9=~A;A=38:7|351:7=~A;A=38:8|351:4=~A;A=38:9|351:15=~A;A=38:10|351:9=~A;A=503|351:11x2=~A;A=175:0|351:13x2=~A;A=175:1|351:1x2=~A;A=175:4|351:9x2=~A;A=175:5|351:5x2=~AB;A=351:1;B=351:4|351:6x2=~AB;A=351:4;B=351:2|351:7x2=~AB;A=351:8;B=351:15|351:8x2=~AB;A=351:0;B=351:15|351:9x2=~AB;A=351:1;B=351:15|351:10x2=~AB;A=351:2;B=351:15|351:12x2=~AB;A=351:4;B=351:15|351:13x2=~AB;A=351:5;B=351:9|351:14x2=~AB;A=351:1;B=351:11|351:7x3=~ABB;A=351:0;B=351:15";
/// Material: número, item, espada, pá, picareta, machado, enxada, nível, velocidade, duração, nome
const MATERIAIS: [(u16, [u16; 5], u8, f32, u16, &str, u16); 7] = [(5, [268, 269, 270, 271, 290], 1, 2.0, 59, "madeira", tex::ESPADA_MADEIRA), (4, [272, 273, 274, 275, 291], 2, 4.0, 131, "pedra", tex::ESPADA_PEDRA), (265, [267, 256, 257, 258, 292], 3, 6.0, 250, "ferro", tex::ESPADA_FERRO), (266, [283, 284, 285, 286, 294], 1, 12.0, 32, "ouro", tex::ESPADA_OURO), (264, [276, 277, 278, 279, 293], 4, 8.0, 1561, "diamante", tex::ESPADA_DIAMANTE), (459, [477, 478, 479, 480, 481], 2, 5.0, 190, "cobre", tex::ESPADA_COBRE), (463, [468, 469, 470, 471, 472], 5, 9.0, 2031, "netherita", tex::ESPADA_NETHERITA)];
/// Material, primeiro número, pontos de cada peça, duração base, nome, textura do capacete
const ARMADURAS: [(u16, u16, [u8; 4], u16, &str, u16); 7] = [(334, 298, [1, 3, 2, 1], 5, "couro", tex::CAPACETE_COURO), (265, 306, [2, 6, 5, 2], 15, "ferro", tex::CAPACETE_FERRO), (264, 310, [3, 8, 6, 3], 33, "diamante", tex::CAPACETE_DIAMANTE), (266, 314, [2, 5, 3, 1], 7, "ouro", tex::CAPACETE_OURO), (0, 302, [2, 5, 4, 1], 15, "malha", tex::CAPACETE_MALHA), (459, 482, [2, 4, 3, 1], 11, "cobre", tex::CAPACETE_COBRE), (463, 473, [3, 8, 6, 3], 37, "netherita", tex::CAPACETE_NETHERITA)];
/// `número;nome;textura;pilha;uso`: comida `fome/saturação` ou bloco `=número`.
const MAIS: &str = "322;Maçã dourada;maca_dourada;64;4/1.2|396;Cenoura dourada;cenoura_dourada;64;6/1.2|394;Batata venenosa;batata_venenosa;64;2/0.3|434;Beterraba;beterraba;64;1/0.6|435;Sementes de beterraba;sementes_beterraba;64;=207|436;Sopa de beterraba;sopa_beterraba;1;6/0.6|411;Coelho cru;coelho_cru;64;3/0.3|412;Coelho assado;coelho_assado;64;5/0.6|413;Ensopado de coelho;ensopado_coelho;1;10/0.6|349;Bacalhau cru;bacalhau;64;2/0.1|350;Bacalhau assado;bacalhau_assado;64;5/0.6|455;Alga seca;alga_seca;64;1/0.3|457;Bagas doces;bagas_doces;64;2/0.1|458;Bagas luminosas;bagas_luminosas;64;2/0.1|432;Fruta do coro;fruta_coro;64;4/0.3|454;Frasco de mel;mel_frasco;16;6/0.1|456;Ensopado suspeito;ensopado_suspeito;1;6/0.6|400;Torta de abóbora;torta_abobora;64;8/0.3|354;Bolo;bolo_item;1;=92
361;Sementes de abóbora;sementes_abobora;64;=104|362;Sementes de melancia;sementes_melancia;64;=105|372;Verruga do Nether;verruga_item;64;=115|356;Repetidor de redstone;repetidor_item;64;=93|404;Comparador de redstone;comparador_item;64;=149|330;Porta de ferro;porta_ferro_item;64;=71|427;Porta de abeto;porta_abeto_item;64;=193|428;Porta de bétula;porta_betula_item;64;=194|429;Porta de selva;porta_selva_item;64;=195|430;Porta de acácia;porta_acacia_item;64;=196|431;Porta de carvalho escuro;porta_escuro_item;64;=197|380;Caldeirão;caldeirao_item;64;=118|390;Vaso de flor;vaso_item;64;=140
459;Lingote de cobre;cobre_lingote;64|460;Cobre bruto;cobre_cru;64|461;Ferro bruto;ferro_cru;64|462;Ouro bruto;ouro_cru;64|371;Pepita de ouro;pepita_ouro;64|452;Pepita de ferro;pepita_ferro;64|463;Lingote de netherita;netherita_lingote;64|464;Sucata de netherita;netherita_sucata;64|465;Fragmento de ametista;caco_ametista;64|406;Quartzo do Nether;quartzo_item;64|405;Tijolo do Nether;tijolo_nether_item;64|368;Pérola do Fim;perola;16|381;Olho do Fim;olho_ender;64|369;Vara de chama;vara_chama;64|377;Pó de chama;po_chama;64|370;Lágrima de ghast;lagrima;64|378;Creme de magma;creme_magma;64|341;Bola de slime;bola_slime;64|399;Estrela do Nether;estrela_nether;64|466;Favo de mel;favo_item;64|467;Fragmento de eco;eco;64|409;Fragmento de prismarinho;caco_prismarinho;64|410;Cristais de prismarinho;cristal_prismarinho;64|433;Fruta do coro estourada;fruta_coro_frita;64|415;Pele de coelho;couro_coelho;64|414;Pé de coelho;pe_coelho;64|374;Frasco de vidro;frasco;64|382;Melancia reluzente;melancia_reluzente;64|385;Carga de fogo;carga_fogo;64";
pub const CORANTES: [&str; 16] = ["Bolsa de tinta", "Corante vermelho", "Corante verde", "Corante marrom", "Lápis-lazúli", "Corante roxo", "Corante ciano", "Corante cinza-claro", "Corante cinza", "Corante rosa", "Corante lima", "Corante amarelo", "Corante azul-claro", "Corante magenta", "Corante laranja", "Farinha de osso"];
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
        for l in MAIS.split(['|', '\n']) { let c: Vec<&str> = l.split(';').collect(); let uso = match c.get(4) { None => Nada, Some(u) if u.starts_with('=') => Coloca(e(u[1..].parse().unwrap_or(0), 0)), Some(u) => { let (f, k) = u.split_once('/').unwrap_or(("0", "0")); Comida(f.parse().unwrap_or(0), k.parse().unwrap_or(0.0)) } }; i(c[0].parse().unwrap_or(0), c[1], crate::tabela::textura(c[2]).unwrap_or(tex::BRANCO), c[3].parse().unwrap_or(64), uso); }
        i(259, "Isqueiro", tex::ISQUEIRO, 1, Ferr(Ferramenta::Nenhuma, 0, 1.0, 64)); i(359, "Tesoura", tex::TESOURA, 1, Ferr(Ferramenta::Tesoura, 1, 5.0, 238)); i(261, "Arco", tex::ARCO, 1, Ferr(Ferramenta::Nenhuma, 0, 1.0, 384));
        let mut mais = String::new();
        for (m, ids, nivel, vel, dura, nome, t) in MATERIAIS { let passo = if matches!(m, 459 | 463) { 1 } else { 5 };
            for (k, (f, n)) in [(Ferramenta::Espada, "Espada"), (Ferramenta::Pa, "Pá"), (Ferramenta::Picareta, "Picareta"), (Ferramenta::Machado, "Machado")].into_iter().enumerate() { i(ids[k], &format!("{n} de {nome}"), t + k as u16 * passo, 1, Ferr(f, nivel, if f == Ferramenta::Espada { 1.5 } else { vel }, dura)); }
            i(ids[4], &format!("Enxada de {nome}"), t + 4 * passo, 1, Enxada(dura));
            for (id, r) in ids.into_iter().zip(["A/A/B", "A/B/B", "AAA/.B./.B.", "AA/AB/.B", "AA/.B/.B"]) { mais += &if m == 463 { format!("|{id}=~AB;A={};B=463", MATERIAIS[4].1[ids.iter().position(|v| *v == id).unwrap_or(0)]) } else { format!("|{id}={r};A={m};B=280") }; }
        }
        for (m, ini, pt, base, nome, t) in ARMADURAS { for (k, (n, r)) in [("Capacete", "AAA/A.A"), ("Peitoral", "A.A/AAA/AAA"), ("Calça", "AAA/A.A/A.A"), ("Botas", "A.A/A.A")].into_iter().enumerate() { i(ini + k as u16, &format!("{n} de {nome}"), t + k as u16 * if matches!(ini, 302 | 473 | 482) { 1 } else { 4 }, 1, Arma(k as u8, pt[k], base * [11, 16, 15, 13][k])); if m == 463 { mais += &format!("|{}=~AB;A={};B=463", ini + k as u16, 310 + k); } else if m > 0 { mais += &format!("|{}={r};A={m}", ini + k as u16); } } }
        let t = |b: Estado| if meta(b) > 0 || matches!(id(b), TABUAS | PEDRA | TIJ_PEDRA | ARENITO | PRISMARINHO) { format!("{}:{}", id(b), meta(b)) } else { id(b).to_string() };
        for (b, [escada, laje, muro]) in crate::tabela::cortes() { let b = t(b); for (n, q, r) in [(escada, 4, "A../AA./AAA"), (laje, 6, "AAA"), (muro, 6, "AAA/AAA")] { if n > 0 { mais += &format!("|{n}x{q}={r};A={b}"); } } }
        for (b, [cerca, portao]) in crate::tabela::cercas() { let b = t(b); if cerca == 113 { mais += "|113x6=AAA/AAA;A=112"; continue; } mais += &format!("|{cerca}x3=ABA/ABA;A={b};B=280|{portao}=BAB/BAB;A={b};B=280"); }
        for c in 0..16 { let q = 15 - c; mais += &format!("|355:{c}=AAA/BBB;A=35:{c};B=5|95:{c}x8=AAA/ABA/AAA;A=20;B=351:{q}|159:{c}x8=AAA/ABA/AAA;A=172;B=351:{q}|160:{c}x16=AAA/AAA;A=95:{c}|171:{c}x3=AA;A=35:{c}"); if c > 0 { mais += &format!("|35:{c}=~AB;A=35:0;B=351:{q}|355:{c}=~AB;A=355:0;B=351:{q}"); } }
        s.receitas = RECEITAS.split(['|', '\n']).chain(mais.split('|')).filter(|r| !r.is_empty()).filter_map(|t| { let r = Self::receita(t); debug_assert!(r.is_some(), "receita que não entendi: {t}"); r }).collect(); s
    }
    fn receita(t: &str) -> Option<Receita> {
        let (sai, resto) = t.split_once('=')?; let (sai, n) = sai.split_once('x').unwrap_or((sai, "1")); let s = le_item(sai)?; let mut v = resto.split(';'); let d = v.next()?;
        let nomes: Vec<(char, (u16, u16))> = v.filter_map(|q| { let (a, b) = q.split_once('=')?; Some((a.chars().next()?, le_item(b)?)) }).collect(); let (solta, d) = (d.starts_with('~'), d.trim_start_matches('~'));
        let c = d.chars().filter(|c| *c != '/').map(|c| if c == '.' { Some((0, 0)) } else { nomes.iter().find(|n| n.0 == c).map(|n| n.1) }).collect::<Option<Vec<_>>>()?;
        let a = d.split('/').count(); Some(Receita { l: c.len() / a, a, solta, c, sai: p(s.0, if s.1 == TODOS { 0 } else { s.1 }, n.parse().ok()?) })
    }
    pub fn max(&self, i: Pilha) -> u8 { self.v.get(&i.id).map_or(if i.id == CAMA { 1 } else { 64 }, |v| v.max) }
    pub fn uso(&self, i: Pilha) -> Uso { if i.vazia() { Uso::Nada } else if i.id == 355 { Uso::Coloca(e(if i.dano == 14 { CAMA } else { CAMAS + i.dano.min(15) }, 0)) } else if let Some(v) = self.v.get(&i.id) { v.uso } else if eh_bloco(i.id) { Uso::Coloca(e(i.id, i.dano & 15)) } else { Uso::Nada } }
    pub fn dura(&self, i: Pilha) -> u16 { match self.uso(i) { Uso::Ferr(_, _, _, d) | Uso::Enxada(d) | Uso::Arma(_, _, d) => d, _ => 0 } }
    pub fn textura(&self, i: Pilha) -> u16 { match (i.id, i.dano) { (263, 1) => tex::CARVAO_VEGETAL, (351, 15) => tex::PO_OSSO, (351, 4) | (355, 14) => self.v[&i.id].tex, (351, d @ 0..=14) => [tex::CORANTE_PRETO, tex::CORANTE_VERMELHO, tex::CORANTE_VERDE, tex::CORANTE_MARROM, 0, tex::CORANTE_ROXO, tex::CORANTE_CIANO, tex::CORANTE_CINZA_CLARO, tex::CORANTE_CINZA, tex::CORANTE_ROSA, tex::CORANTE_LIMA, tex::CORANTE_AMARELO, tex::CORANTE_AZUL_CLARO, tex::CORANTE_MAGENTA, tex::CORANTE_LARANJA][d as usize], (355, d) => tex::CAMA_BRANCO + if d < 14 { d } else { 14 }, (349, d @ 1..) => [tex::SALMAO, tex::PEIXE_TROPICAL, tex::BAIACU][(d as usize - 1).min(2)], (350, 1) => tex::SALMAO_ASSADO, _ => self.v.get(&i.id).map_or(tex::BRANCO, |v| v.tex) } }
    pub fn nome(&self, i: Pilha, r: &Registro) -> String {
        const M: [&str; 6] = ["carvalho", "abeto", "bétula", "selva", "acácia", "carvalho escuro"]; const C: [&str; 16] = ["branco", "laranja", "magenta", "azul-claro", "amarelo", "lima", "rosa", "cinza", "cinza-claro", "ciano", "roxo", "azul", "marrom", "verde", "vermelho", "preto"]; const CF: [&str; 16] = ["branca", "laranja", "magenta", "azul-clara", "amarela", "lima", "rosa", "cinza", "cinza-clara", "ciano", "roxa", "azul", "marrom", "verde", "vermelha", "preta"]; let d = i.dano as usize;
        match i.id {
            263 if d == 1 => "Carvão vegetal".into(), 351 => CORANTES[d.min(15)].into(), 355 => format!("Cama {}", CF[d & 15]), 160 => format!("Painel de vidro: {}", C[d & 15]), 171 => format!("Tapete: {}", C[d & 15]), 349 if d > 0 => ["Salmão cru", "Peixe tropical", "Baiacu"][(d - 1).min(2)].into(), 350 if d == 1 => "Salmão assado".into(), 322 if d == 1 => "Maçã dourada encantada".into(), 145 if d > 3 => ["Bigorna lascada", "Bigorna danificada"][(d / 4 - 1).min(1)].into(), ARENITO_V if d == 1 => "Arenito vermelho talhado".into(), ARENITO_V if d == 2 => "Arenito vermelho liso".into(), LAJE_DUPLA if d == 8 => "Pedra lisa".into(), 76 => "Tocha de redstone".into(), PEDRA => ["Pedra", "Granito", "Granito polido", "Diorito", "Diorito polido", "Andesito", "Andesito polido"][d.min(6)].into(),
            TABUAS => format!("Tábuas de {}", M[d.min(5)]), TRONCO => format!("Tronco de {}", M[d & 3]), TRONCO2 => format!("Tronco de {}", M[4 + (d & 1)]), FOLHAS => format!("Folhas de {}", M[d & 3]), FOLHAS2 => format!("Folhas de {}", M[4 + (d & 1)]), MUDA => format!("Muda de {}", M[d.min(5)]), LAJE_MADEIRA => format!("Laje de {}", M[(d & 7).min(5)]),
            LA => format!("Lã: {}", C[d & 15]), CONCRETO => format!("Concreto: {}", C[d & 15]), TERRACOTA => format!("Terracota: {}", C[d & 15]), CAPIM if d == 2 => "Samambaia".into(), AREIA if d == 1 => "Areia vermelha".into(),
            FLOR => ["Papoula", "Orquídea azul", "Allium", "Houstonia", "Tulipa vermelha", "Tulipa laranja", "Tulipa branca", "Tulipa rosa", "Margarida", "Centáurea", "Lírio-do-vale"][d.min(10)].into(), ALTA => ["Girassol", "Lilás", "Capim alto", "Samambaia alta", "Roseira", "Peônia"][(d & 7).min(5)].into(), TERRA if d == 1 => "Terra grossa".into(), TERRA if d == 2 => "Podzol".into(), VIDRO_COR => format!("Vidro: {}", C[d & 15]),
            ARENITO if d == 1 => "Arenito talhado".into(), ARENITO if d == 2 => "Arenito liso".into(), QUARTZO if d == 1 => "Quartzo talhado".into(), QUARTZO if d == 2 => "Pilar de quartzo".into(), PRISMARINHO => ["Prismarinho", "Tijolos de prismarinho", "Prismarinho escuro"][d.min(2)].into(), TIJ_PEDRA if d & 3 > 0 => ["", "Tijolos de pedra com musgo", "Tijolos de pedra rachados", "Tijolos de pedra talhados"][d & 3].into(), LAJE => match d & 7 { 1 => "Laje de arenito", 3 => "Laje de pedregulho", 4 => "Laje de tijolos", 5 => "Laje de tijolos de pedra", 6 => "Laje de tijolos do Nether", 7 => "Laje de quartzo", _ => "Laje de pedra" }.into(),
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
    Some(match i.id { 319 => (p(320, 0, 1), 0.35), 363 => (p(364, 0, 1), 0.35), 365 => (p(366, 0, 1), 0.35), 423 => (p(424, 0, 1), 0.35), 392 => (p(393, 0, 1), 0.35), MIN_FERRO => (p(265, 0, 1), 0.7), MIN_OURO => (p(266, 0, 1), 1.0), MIN_DIAMANTE => (p(264, 0, 1), 1.0), MIN_CARVAO => (p(263, 0, 1), 0.1), MIN_REDSTONE => (p(331, 0, 1), 0.7), MIN_LAPIS => (p(351, 4, 1), 0.2), MIN_ESMERALDA | 542 => (p(388, 0, 1), 1.0), 536 | 461 => (p(265, 0, 1), 0.7), 538 | 462 | 544 => (p(266, 0, 1), 1.0), 534 | 537 | 460 => (p(459, 0, 1), 0.7), 541 => (p(264, 0, 1), 1.0), 535 => (p(263, 0, 1), 0.1), 539 => (p(331, 0, 1), 0.7), 540 => (p(351, 4, 1), 0.2), 153 => (p(406, 0, 1), 0.2), 545 => (p(464, 0, 1), 2.0), 411 => (p(412, 0, 1), 0.35), 349 if i.dano < 2 => (p(350, i.dano, 1), 0.35), 432 => (p(433, 0, 1), 0.1), NETHERRACK => (p(405, 0, 1), 0.1), CACTO => (p(351, 2, 1), 1.0), TERRACOTA => (p(235 + i.dano.min(15), 0, 1), 0.1), PEDRA if i.dano == 0 => (p(LAJE_DUPLA, 8, 1), 0.1), 506 => (p(505, 0, 1), 0.1), 508 => (p(547, 0, 1), 0.1), 509 => (p(548, 0, 1), 0.1), 515 => (p(553, 0, 1), 0.1), 516 => (p(517, 0, 1), 0.1), ARENITO if i.dano == 0 => (p(ARENITO, 2, 1), 0.1), ARENITO_V if i.dano == 0 => (p(ARENITO_V, 2, 1), 0.1),
        AREIA => (p(VIDRO, 0, 1), 0.1), PEDREGULHO => (p(PEDRA, 0, 1), 0.1), 337 => (p(336, 0, 1), 0.3), ARGILA => (p(BARRO, 0, 1), 0.35), TRONCO | TRONCO2 | CEREJA_TRONCO | 574 | 576..=582 | 585 => (p(263, 1, 1), 0.15), TIJ_PEDRA if i.dano == 0 => (p(TIJ_PEDRA, 2, 1), 0.1), _ => return None })
}
/// Ticks que o combustível queima.
pub fn queima(i: Pilha) -> u16 {
    if i.vazia() { return 0; }
    match i.id { 369 => 2400, 455 => 0, 171 => 67, 72 | 143 => 300, 25 | 84 | 96 | 146 | 151 | 107 | 183..=192 | 136 | 163 | 164 | 574 | 575 | 576..=582 | 585 | 586 | 591..=594 | 617..=622 | 626 | 627 | 630 | 631 | 634 | 635 | 638 => 300, 427..=431 | 612 | 616 => 200, 670 | 673 => 150, 263 => 1600, 173 => 16000, 327 => 20000, 280 | MUDA | LA => 100, 268..=271 | 290 => 200, LAJE_MADEIRA => 150, TABUAS | TRONCO | TRONCO2 | CEREJA_TRONCO | CEREJA_TABUAS | BANCADA | BAU | CERCA | ESTANTE | ESCADA_MADEIRA | 134 | 135 | ESCADA_MAO | 261 => 300, 324 => 200, 281 => 100, _ => 0 }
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
        TRIGO => if m >= 7 { let mut v = um(296, 0); v.extend(n(295, 0, r(4))); v } else { um(295, 0) }, PORTA => um(324, 0), 71 => um(330, 0), 193..=197 => um(i + 234, 0), CAMA => um(355, 14), 723..=738 => um(355, i - CAMAS), FIO => um(331, 0), 93 | 94 => um(356, 0), 149 | 150 => um(404, 0), 75 => um(76, 0), 34 | 36 | 52 | 92 | 102 | 120 | 160 | 570 | 571 | 596 => Vec::new(),
        535 => um(263, 0), MIN_FERRO | 536 => um(461, 0), MIN_OURO | 538 => um(462, 0), 534 | 537 => n(460, 0, 2 + r(4)), 541 => um(264, 0), 542 => um(388, 0), 74 | 539 => n(331, 0, 4 + r(2)), 540 => n(351, 4, 4 + r(5)), 544 => n(371, 0, 2 + r(5)), 153 => um(406, 0), 104 => n(361, 0, r(3)), 105 => n(362, 0, r(3)), 115 => n(372, 0, if m >= 3 { 2 + r(3) } else { 1 }), 141 => n(391, 0, if m >= 7 { 1 + r(4) } else { 1 }), 142 => n(392, 0, if m >= 7 { 1 + r(4) } else { 1 }), 207 => { let mut v = n(435, 0, if m >= 3 { r(4) } else { 1 }); if m >= 3 { v.push(p(434, 0, 1)); } v } 606 => n(457, 0, if m >= 2 { m as u32 - 1 + r(2) } else { 0 }),
        106 => if tesoura { um(106, 0) } else { Vec::new() }, 110 | 208 => um(TERRA, 0), 559 | 560 => um(NETHERRACK, 0), 118 => um(380, 0), 140 => { let mut v = um(390, 0); if let Some(q) = crate::formas::VASO.get(m as usize).filter(|q| **q != 0) { v.push(p(id(*q), meta(*q), 1)); } v } 132 => um(287, 0), 124 => um(123, 0), 178 => um(151, 0), 588 | 590 => um(i - 1, 0), 99 | 100 => n(i - 60, 0, r(10).saturating_sub(7)), 611 => n(465, 0, 4), 599 => n(263, 1, 2), 145 => um(145, m & 12), CANA => um(338, 0), LAJE_DUPLA if m == 8 => um(i, 8), LAJE_DUPLA => n(LAJE, m & 7, 2), LAJE | LAJE_MADEIRA => um(i, m & 7), TRONCO => um(i, m & 3), TRONCO2 => um(i, m & 1), FORNALHA_ACESA => um(FORNALHA, 0),
        QUARTZO if m > 2 => um(QUARTZO, 2), ARENITO | ARENITO_V | 171 | QUARTZO | PRISMARINHO | LA | CONCRETO | TERRACOTA | FLOR | AREIA | TIJ_PEDRA | TABUAS | MUDA => um(i, m), _ => um(i, 0),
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
        let i = Itens::novo(); assert_eq!(i.receitas() > 550, true, "{}", i.receitas());
        for r in &i.receitas { assert_eq!(r.c.len(), r.l * r.a); for (id, _) in r.c.iter().chain([&(r.sai.id, 0)]) { assert!(*id == 0 || i.v.contains_key(id) || eh_bloco(*id), "{id}"); } }
        assert_eq!(i.monta(&g(&[(4, 17, 2)]), 3), p(5, 2, 4)); assert_eq!(i.monta(&g(&[(2, 5, 1), (5, 5, 3)]), 3), p(280, 0, 4)); assert_eq!(i.monta(&g(&[(0, 5, 0), (1, 5, 0), (2, 5, 0), (4, 280, 0), (7, 280, 0)]), 3), p(270, 0, 1));
        for v in [[0, 1, 3, 4, 7], [0, 1, 3, 4, 6]] { let m = if v[4] == 7 { [4, 7] } else { [3, 6] }; let mut q = NADA; for a in [v] { q = i.monta(&g(&a.map(|n| (n, if m.contains(&n) { 280 } else { 4 }, 0))), 3); } assert_eq!(q, p(275, 0, 1), "machado e o espelhado"); }
        assert_eq!(i.monta(&g(&[(8, 39, 0), (0, 281, 0), (5, 40, 0)]), 3), p(282, 0, 1)); assert_eq!(i.monta(&g(&[(0, 5, 0), (8, 5, 0)]), 3), NADA); assert_eq!(i.monta(&[p(263, 1, 5), NADA, p(280, 0, 2), NADA], 2), p(50, 0, 4)); assert_eq!(i.monta(&[NADA; 9], 3), NADA);
    }
    #[test]
    fn cada_bloco_solta_o_certo() {
        let r = Registro::novo(); let mut z = |_: u32| 1; let mao = (Ferramenta::Nenhuma, 0); let mut q = |s, f| queda(r.de(s), s, f, &mut z);
        assert_eq!(q(e(PEDRA, 0), mao), []); assert_eq!(q(e(PEDRA, 0), (Ferramenta::Picareta, 1)), [p(PEDREGULHO, 0, 1)]); assert_eq!(q(e(MIN_FERRO, 0), (Ferramenta::Picareta, 1)), []); assert_eq!(q(e(MIN_FERRO, 0), (Ferramenta::Picareta, 2)), [p(461, 0, 1)]);
        assert_eq!(q(e(GRAMA, 0), mao), [p(TERRA, 0, 1)]); assert_eq!(q(e(TRONCO, 10), mao), [p(TRONCO, 2, 1)]); assert_eq!(q(e(VIDRO, 0), mao), []); assert_eq!(q(e(TRIGO, 7), mao), [p(296, 0, 1), p(295, 0, 1)]); assert_eq!(q(e(OBSIDIANA, 0), (Ferramenta::Picareta, 3)), []);
        let i = Itens::novo(); for b in (0..FIM_BLOCOS).filter(|b| !r.de(e(*b, 0)).nome.is_empty()) { for m in 0..16 { for v in queda(r.de(e(b, m)), e(b, m), (Ferramenta::Picareta, 4), &mut |_| 0) { assert!(!i.nome(v, &r).is_empty(), "{b}:{m}"); assert!(eh_bloco(v.id) || i.v.contains_key(&v.id)); } } }
        let mut v = [NADA; 36]; v[3] = p(17, 2, 64); v[35] = p(270, 12, 1); let t = escreve(&v); let mut w = [NADA; 36]; le(&mut w, t.split(' ')); assert_eq!(v, w);
    }
}
