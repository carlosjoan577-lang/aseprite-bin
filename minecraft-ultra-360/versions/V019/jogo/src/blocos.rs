//! Tabela de blocos. O estado é `número << 4 | variante`, com os números da 1.12.2, para os mods Forge encaixarem sem tradução.
use crate::{formas, tex};
use alloc::{string::String, vec::Vec};
pub type Estado = u16;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Forma { Ar, Cubo, Cruz, Liquido, Laje, Escada, Tocha, EscadaMao, Porta, Cerca, Camada, Cama, Bau, Cacto, Plantacao, Arada, Fogo, /// Enfeite deitado no chão
    Chao, Painel, Muro, Portao, Alcapao, Tapete, Fio, Rele, Alavanca, Botao, Placa, Trilho, Pistao, Cabeca, Movendo, Funil, Caldeirao, Bolo, Vinha, Lampiao, Corrente, Gancho, Linha, Sensor, Bigorna, Moldura, Vaso, Fogueira, Haste, Encanta, Farol, Ovo, /// Aponta para um lado: cristais, estalactites, pingentes
    Espeto, Azaleia, Esporo, Gota, /// Desenhada por um mod
    Outra, /// Leque de coral no chão e pepinos-do-mar
    Leque, Pepino }
/// Estalactite, espinho de enxofre e pingente de gelo: o estado diz a grossura (0 ponta, 1, 2 meio, 3 base, 4 pontas unidas) e, no bit 3, se sobe do chão.
pub fn pontudo(i: u16) -> bool { matches!(i, 884 | 885 | 603) }
const ESTALACTITE: [[u16; 5]; 2] = [[tex::ESPELEO_BAIXO_0, tex::ESPELEO_BAIXO_1, tex::ESPELEO_BAIXO_2, tex::ESPELEO_BAIXO_3, tex::ESPELEO_BAIXO_4], [tex::ESPELEO_CIMA_0, tex::ESPELEO_CIMA_1, tex::ESPELEO_CIMA_2, tex::ESPELEO_CIMA_3, tex::ESPELEO_CIMA_4]];
const ESPINHO: [[u16; 5]; 2] = [[tex::ESPINHO_BAIXO_0, tex::ESPINHO_BAIXO_1, tex::ESPINHO_BAIXO_2, tex::ESPINHO_BAIXO_3, tex::ESPINHO_BAIXO_4], [tex::ESPINHO_CIMA_0, tex::ESPINHO_CIMA_1, tex::ESPINHO_CIMA_2, tex::ESPINHO_CIMA_3, tex::ESPINHO_CIMA_4]];
/// Para onde um cristal aponta, na ordem de `DIR`. O estado zero é para cima, como sai da mão e dos mundos antigos.
pub fn aponta(e: Estado) -> usize { [1, 0, 2, 3, 4, 5, 1, 1][(meta(e) & 7) as usize] }
pub fn apontando(i: u16, d: usize) -> Estado { e(i, [1, 0, 2, 3, 4, 5][d]) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ferramenta { Nenhuma, Picareta, Machado, Pa, Espada, Tesoura }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tinta { Nao, Grama, Folha, Agua, Talo, Fio }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Som { Pedra, Madeira, Terra, Grama, Areia, La, Vidro, Metal, Neve }
#[derive(Clone, Debug)]
pub struct Bloco {
    pub nome: String, pub forma: Forma,
    /// Baixo, cima, norte, sul, oeste, leste.
    pub tex: [u16; 6],
    /// Menor que zero não quebra.
    pub dureza: f32, pub ferramenta: Ferramenta, /// 0 mão, 1 madeira, 2 pedra, 3 ferro, 4 diamante
    pub nivel: u8, pub luz: u8, pub opaco: u8, pub transparente: bool, pub tinta: Tinta, pub som: Som,
    /// Tronco e pilar deitam; `frente` é a textura do lado para onde olha; `icone`, a figura do item
    pub pilar: bool, pub frente: u16, pub icone: u16, /// De que bloco é feito, nas escadas, lajes e muros
    pub base: Estado,
}
pub const NENHUMA: u16 = 0xFFFF;
impl Bloco { pub fn vazio() -> Self { Bloco { nome: String::new(), forma: Forma::Ar, tex: [0; 6], dureza: 0.0, ferramenta: Ferramenta::Nenhuma, nivel: 0, luz: 0, opaco: 0, transparente: false, tinta: Tinta::Nao, som: Som::Pedra, pilar: false, frente: NENHUMA, icone: NENHUMA, base: 0 } } }
pub const AR: u16 = 0; pub const PEDRA: u16 = 1; pub const GRAMA: u16 = 2; pub const TERRA: u16 = 3; pub const PEDREGULHO: u16 = 4; pub const TABUAS: u16 = 5; pub const MUDA: u16 = 6; pub const MATRIZ: u16 = 7;
pub const AGUA_CORRE: u16 = 8; pub const AGUA: u16 = 9; pub const LAVA_CORRE: u16 = 10; pub const LAVA: u16 = 11; pub const AREIA: u16 = 12; pub const CASCALHO: u16 = 13; pub const MIN_OURO: u16 = 14; pub const MIN_FERRO: u16 = 15; pub const MIN_CARVAO: u16 = 16;
pub const TRONCO: u16 = 17; pub const FOLHAS: u16 = 18; pub const VIDRO: u16 = 20; pub const MIN_LAPIS: u16 = 21; pub const ARENITO: u16 = 24; pub const CAMA: u16 = 26; pub const TEIA: u16 = 30; pub const CAPIM: u16 = 31; pub const ARBUSTO: u16 = 32; pub const LA: u16 = 35;
pub const DENTE: u16 = 37; pub const FLOR: u16 = 38; pub const COG_MARROM: u16 = 39; pub const COG_VERMELHO: u16 = 40; pub const LAJE_DUPLA: u16 = 43; pub const LAJE: u16 = 44; pub const TIJOLOS: u16 = 45; pub const TNT: u16 = 46; pub const ESTANTE: u16 = 47; pub const MUSGO: u16 = 48; pub const OBSIDIANA: u16 = 49;
pub const TOCHA: u16 = 50; pub const FOGO: u16 = 51; pub const ESCADA_MADEIRA: u16 = 53; pub const BAU: u16 = 54; pub const MIN_DIAMANTE: u16 = 56; pub const BANCADA: u16 = 58; pub const TRIGO: u16 = 59; pub const ARADA: u16 = 60; pub const FORNALHA: u16 = 61; pub const FORNALHA_ACESA: u16 = 62;
pub const PORTA: u16 = 64; pub const ESCADA_MAO: u16 = 65; pub const ESCADA_PEDRA: u16 = 67; pub const MIN_REDSTONE: u16 = 73; pub const NEVE: u16 = 78; pub const GELO: u16 = 79; pub const BLOCO_NEVE: u16 = 80; pub const CACTO: u16 = 81; pub const ARGILA: u16 = 82; pub const CANA: u16 = 83; pub const CERCA: u16 = 85;
pub const ABOBORA: u16 = 86; pub const NETHERRACK: u16 = 87; pub const AREIA_ALMAS: u16 = 88; pub const LUMINOSA: u16 = 89; pub const ABOBORA_ACESA: u16 = 91; pub const TIJ_PEDRA: u16 = 98; pub const MELANCIA: u16 = 103; pub const PEDRA_FIM: u16 = 121; pub const LAJE_MADEIRA: u16 = 126; pub const MIN_ESMERALDA: u16 = 129;
pub const QUARTZO: u16 = 155; pub const TERRACOTA: u16 = 159; pub const FOLHAS2: u16 = 161; pub const TRONCO2: u16 = 162; pub const LANTERNA: u16 = 169; pub const FENO: u16 = 170; pub const BARRO: u16 = 172; pub const CONCRETO: u16 = 251;
/// Blocos que a 1.12.2 não tem ficam a partir de 500; os números de 256 a 499 são dos itens dela.
pub const GELO_FINO: u16 = 212; pub const CEREJA_TRONCO: u16 = 500; pub const CEREJA_FOLHAS: u16 = 501; pub const CEREJA_TABUAS: u16 = 502; pub const PETALAS: u16 = 503; pub const MUDA_CEREJA: u16 = 504; pub const ARDOSIA: u16 = 505; pub const FIM_BLOCOS: u16 = 960; pub const FIO: u16 = 55; /// Camas por cor: 723 branca a 738 preta; a vermelha é a 26
pub const CAMAS: u16 = 723;
pub const NENUFAR: u16 = 111; pub const VIDRO_COR: u16 = 95; pub const ARENITO_V: u16 = 179; pub const PRISMARINHO: u16 = 168; pub const BASALTO: u16 = 516; pub const OSSO: u16 = 216; pub const SLIME: u16 = 165; /// Planta de dois andares; 8 na variante é a metade de cima
pub const ALTA: u16 = 175;
pub const fn eh_bloco(id: u16) -> bool { id < 256 || id >= 500 && id < 4096 }
pub const fn e(id: u16, meta: u16) -> Estado { id << 4 | meta }
pub const fn id(e: Estado) -> u16 { e >> 4 }
/// Plantas do mar: ocupam o bloco junto com a água, que continua lá quando elas saem.
pub const ALGA: u16 = 739; pub const ALGA_PE: u16 = 740; pub const GRAMA_MAR: u16 = 741; pub const GRAMA_MAR_ALTA: u16 = 742; pub const CORAL: u16 = 744; pub const LEQUE: u16 = 749; /// Colunas de bolhas que sobem e que puxam
pub const BOLHAS: u16 = 754; pub const REDEMOINHO: u16 = 758; /// De um a quatro pepinos-do-mar
pub const PEPINOS: [u16; 4] = [743, 755, 756, 757]; pub const PEPINO: u16 = 743;
pub const fn planta_do_mar(i: u16) -> bool { matches!(i, 739..=753 | 755..=757) }
/// Tem água neste bloco, sozinha ou com uma planta do mar.
pub const fn agua_id(i: u16) -> bool { matches!(i, AGUA | AGUA_CORRE | 739..=758) }
pub const fn agua(b: Estado) -> bool { agua_id(id(b)) }
/// A água que há com a planta, para as contas de nível.
pub const fn liquido(b: Estado) -> Estado { if matches!(id(b), 739..=758) { e(AGUA, 0) } else { b } }
pub const fn meta(e: Estado) -> u16 { e & 15 }

pub struct Registro { pub blocos: Vec<Bloco>, /// Cópias compactas para a luz e a malha: opacidade | luz << 4 | cubo cheio << 8
    pub rapido: Vec<u16> }
/// Direções da 1.12.2: baixo, cima, norte, sul, oeste, leste.
pub const DIR: [[i32; 3]; 6] = [[0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]];
pub const LAS: [u16; 16] = [tex::LA_BRANCO, tex::LA_LARANJA, tex::LA_MAGENTA, tex::LA_AZUL_CLARO, tex::LA_AMARELO, tex::LA_LIMA, tex::LA_ROSA, tex::LA_CINZA, tex::LA_CINZA_CLARO, tex::LA_CIANO, tex::LA_ROXO, tex::LA_AZUL, tex::LA_MARROM, tex::LA_VERDE, tex::LA_VERMELHO, tex::LA_PRETO];
const VIDROS: [u16; 16] = [tex::VIDRO_BRANCO, tex::VIDRO_LARANJA, tex::VIDRO_MAGENTA, tex::VIDRO_AZUL_CLARO, tex::VIDRO_AMARELO, tex::VIDRO_LIMA, tex::VIDRO_ROSA, tex::VIDRO_CINZA, tex::VIDRO_CINZA_CLARO, tex::VIDRO_CIANO, tex::VIDRO_ROXO, tex::VIDRO_AZUL, tex::VIDRO_MARROM, tex::VIDRO_VERDE, tex::VIDRO_VERMELHO, tex::VIDRO_PRETO];
const MADEIRAS: [[u16; 4]; 6] = [[tex::TABUAS_CARVALHO, tex::TRONCO_CARVALHO, tex::TRONCO_TOPO_CARVALHO, tex::FOLHAS_CARVALHO], [tex::TABUAS_ABETO, tex::TRONCO_ABETO, tex::TRONCO_TOPO_ABETO, tex::FOLHAS_ABETO], [tex::TABUAS_BETULA, tex::TRONCO_BETULA, tex::TRONCO_TOPO_BETULA, tex::FOLHAS_BETULA],
    [tex::TABUAS_SELVA, tex::TRONCO_SELVA, tex::TRONCO_TOPO_SELVA, tex::FOLHAS_SELVA], [tex::TABUAS_ACACIA, tex::TRONCO_ACACIA, tex::TRONCO_TOPO_ACACIA, tex::FOLHAS_ACACIA], [tex::TABUAS_ESCURO, tex::TRONCO_ESCURO, tex::TRONCO_TOPO_ESCURO, tex::FOLHAS_ESCURO]];

impl Registro {
    pub fn novo() -> Self {
        use {Ferramenta::*, Forma::*, Som as S, tex as t};
        let vazio = Bloco::vazio;
        let mut r = Self { blocos: (0..FIM_BLOCOS).map(|_| vazio()).collect(), rapido: Vec::new() };
        let mut b = |id: u16, nome: &str, forma, tex: [u16; 6], dureza, ferramenta, nivel, som| { r.blocos[id as usize] = Bloco { nome: nome.into(), forma, tex, dureza, ferramenta, nivel, som, opaco: if forma == Cubo { 15 } else { 0 }, ..vazio() }; };
        let u = |a: u16| [a; 6];
        let tl = |c: u16, l: u16| [c, c, l, l, l, l];
        for (id, n, x, d, f, k, s) in [
            (PEDRA, "Pedra", t::PEDRA, 1.5, Picareta, 1, S::Pedra), (TERRA, "Terra", t::TERRA, 0.5, Pa, 0, S::Terra), (PEDREGULHO, "Pedregulho", t::PEDREGULHO, 2.0, Picareta, 1, S::Pedra), (TABUAS, "Tábuas", t::TABUAS_CARVALHO, 2.0, Machado, 0, S::Madeira),
            (MATRIZ, "Rocha matriz", t::ROCHA_MATRIZ, -1.0, Nenhuma, 0, S::Pedra), (AREIA, "Areia", t::AREIA, 0.5, Pa, 0, S::Areia), (CASCALHO, "Cascalho", t::CASCALHO, 0.6, Pa, 0, S::Terra), (MIN_OURO, "Minério de ouro", t::MINERIO_OURO, 3.0, Picareta, 3, S::Pedra),
            (MIN_FERRO, "Minério de ferro", t::MINERIO_FERRO, 3.0, Picareta, 2, S::Pedra), (MIN_CARVAO, "Minério de carvão", t::MINERIO_CARVAO, 3.0, Picareta, 1, S::Pedra), (MIN_LAPIS, "Minério de lápis-lazúli", t::MINERIO_LAPIS, 3.0, Picareta, 2, S::Pedra), (22, "Bloco de lápis-lazúli", t::BLOCO_LAPIS, 3.0, Picareta, 2, S::Pedra),
            (LA, "Lã", t::LA_BRANCO, 0.8, Tesoura, 0, S::La), (41, "Bloco de ouro", t::BLOCO_OURO, 3.0, Picareta, 3, S::Metal), (42, "Bloco de ferro", t::BLOCO_FERRO, 5.0, Picareta, 2, S::Metal), (TIJOLOS, "Tijolos", t::TIJOLOS, 2.0, Picareta, 1, S::Pedra), (MUSGO, "Pedregulho com musgo", t::PEDREGULHO_MUSGO, 2.0, Picareta, 1, S::Pedra),
            (OBSIDIANA, "Obsidiana", t::OBSIDIANA, 50.0, Picareta, 4, S::Pedra), (MIN_DIAMANTE, "Minério de diamante", t::MINERIO_DIAMANTE, 3.0, Picareta, 3, S::Pedra), (57, "Bloco de diamante", t::BLOCO_DIAMANTE, 5.0, Picareta, 3, S::Metal), (MIN_REDSTONE, "Minério de redstone", t::MINERIO_REDSTONE, 3.0, Picareta, 3, S::Pedra),
            (BLOCO_NEVE, "Bloco de neve", t::NEVE, 0.2, Pa, 1, S::Neve), (ARGILA, "Bloco de argila", t::ARGILA, 0.6, Pa, 0, S::Terra), (NETHERRACK, "Netherrack", t::NETHERRACK, 0.4, Picareta, 1, S::Pedra), (AREIA_ALMAS, "Areia das almas", t::AREIA_ALMAS, 0.5, Pa, 0, S::Areia), (LUMINOSA, "Pedra luminosa", t::PEDRA_LUMINOSA, 0.3, Nenhuma, 0, S::Vidro),
            (TIJ_PEDRA, "Tijolos de pedra", t::TIJOLOS_PEDRA, 1.5, Picareta, 1, S::Pedra), (PEDRA_FIM, "Pedra do Fim", t::PEDRA_FIM, 3.0, Picareta, 1, S::Pedra), (MIN_ESMERALDA, "Minério de esmeralda", t::MINERIO_ESMERALDA, 3.0, Picareta, 3, S::Pedra), (133, "Bloco de esmeralda", t::BLOCO_ESMERALDA, 5.0, Picareta, 3, S::Metal),
            (152, "Bloco de redstone", t::BLOCO_REDSTONE, 5.0, Picareta, 1, S::Metal), (QUARTZO, "Bloco de quartzo", t::QUARTZO, 0.8, Picareta, 1, S::Pedra), (TERRACOTA, "Terracota colorida", t::TERRACOTA_BRANCO, 1.25, Picareta, 1, S::Pedra), (LANTERNA, "Lanterna do mar", t::LANTERNA_MAR, 0.3, Nenhuma, 0, S::Vidro), (BARRO, "Terracota", t::TERRACOTA, 1.25, Picareta, 1, S::Pedra),
            (173, "Bloco de carvão", t::BLOCO_CARVAO, 5.0, Picareta, 1, S::Pedra), (174, "Gelo compacto", t::GELO_COMPACTO, 0.5, Picareta, 0, S::Vidro), (CONCRETO, "Concreto", t::CONCRETO_BRANCO, 1.8, Picareta, 1, S::Pedra), (LAJE_DUPLA, "Laje dupla", t::LAJE_TOPO, 2.0, Picareta, 1, S::Pedra)] { b(id, n, Cubo, u(x), d, f, k, s); }
        for (id, n, x, d, f, k, s) in [
            (GRAMA, "Grama", [t::TERRA, t::GRAMA_CIMA, t::GRAMA_LADO, t::GRAMA_LADO, t::GRAMA_LADO, t::GRAMA_LADO], 0.6, Pa, 0, S::Grama), (TRONCO, "Tronco", tl(t::TRONCO_TOPO_CARVALHO, t::TRONCO_CARVALHO), 2.0, Machado, 0, S::Madeira), (TRONCO2, "Tronco", tl(t::TRONCO_TOPO_ACACIA, t::TRONCO_ACACIA), 2.0, Machado, 0, S::Madeira),
            (ARENITO, "Arenito", [t::ARENITO_BASE, t::ARENITO_TOPO, t::ARENITO, t::ARENITO, t::ARENITO, t::ARENITO], 0.8, Picareta, 1, S::Pedra), (TNT, "TNT", [t::TNT_BASE, t::TNT_TOPO, t::TNT_LADO, t::TNT_LADO, t::TNT_LADO, t::TNT_LADO], 0.0, Nenhuma, 0, S::Grama), (ESTANTE, "Estante", tl(t::TABUAS_CARVALHO, t::ESTANTE), 1.5, Machado, 0, S::Madeira),
            (BANCADA, "Bancada de trabalho", [t::TABUAS_CARVALHO, t::BANCADA_TOPO, t::BANCADA_LADO, t::BANCADA_LADO, t::BANCADA_LADO, t::BANCADA_LADO], 2.5, Machado, 0, S::Madeira), (FORNALHA, "Fornalha", tl(t::FORNALHA_TOPO, t::FORNALHA_LADO), 3.5, Picareta, 1, S::Pedra), (FORNALHA_ACESA, "Fornalha", tl(t::FORNALHA_TOPO, t::FORNALHA_LADO), 3.5, Picareta, 1, S::Pedra),
            (ABOBORA, "Abóbora", tl(t::ABOBORA_TOPO, t::ABOBORA_LADO), 1.0, Machado, 0, S::Madeira), (ABOBORA_ACESA, "Lanterna de abóbora", tl(t::ABOBORA_TOPO, t::ABOBORA_LADO), 1.0, Machado, 0, S::Madeira), (MELANCIA, "Melancia", tl(t::MELANCIA_TOPO, t::MELANCIA_LADO), 1.0, Machado, 0, S::Madeira), (FENO, "Fardo de feno", tl(t::FENO_TOPO, t::FENO_LADO), 0.5, Nenhuma, 0, S::Grama),
            (FOLHAS, "Folhas", u(t::FOLHAS_CARVALHO), 0.2, Tesoura, 0, S::Grama), (FOLHAS2, "Folhas", u(t::FOLHAS_ACACIA), 0.2, Tesoura, 0, S::Grama), (VIDRO, "Vidro", u(t::VIDRO), 0.3, Nenhuma, 0, S::Vidro), (GELO, "Gelo", u(t::GELO), 0.5, Picareta, 0, S::Vidro)] { b(id, n, Cubo, x, d, f, k, s); }
        for (id, n, x) in [(MUDA, "Muda", t::MUDA_CARVALHO), (CAPIM, "Capim", t::CAPIM), (ARBUSTO, "Arbusto seco", t::ARBUSTO_SECO), (DENTE, "Dente-de-leão", t::DENTE_DE_LEAO), (FLOR, "Papoula", t::PAPOULA), (COG_MARROM, "Cogumelo marrom", t::COGUMELO_MARROM), (COG_VERMELHO, "Cogumelo vermelho", t::COGUMELO_VERMELHO), (CANA, "Cana-de-açúcar", t::CANA)] { b(id, n, Cruz, u(x), 0.0, Nenhuma, 0, S::Grama); }
        for (id, n, x, d, f, k, s) in [
            (19, "Esponja", t::ESPONJA, 0.6, Nenhuma, 0, S::Grama), (112, "Tijolos do Nether", t::TIJOLOS_NETHER, 2.0, Picareta, 1, S::Pedra), (PRISMARINHO, "Prismarinho", t::PRISMARINHO, 1.5, Picareta, 1, S::Pedra), (201, "Púrpura", t::PURPURA, 1.5, Picareta, 1, S::Pedra), (206, "Tijolos do Fim", t::TIJOLOS_FIM, 0.8, Picareta, 1, S::Pedra), (213, "Magma", t::MAGMA, 0.5, Picareta, 1, S::Pedra), (214, "Bloco de verrugas", t::VERRUGA, 1.0, Nenhuma, 0, S::Madeira), (215, "Tijolos vermelhos do Nether", t::TIJOLOS_NETHER_VERMELHOS, 2.0, Picareta, 1, S::Pedra),
            (ARDOSIA, "Ardósia profunda", t::ARDOSIA, 3.0, Picareta, 1, S::Pedra), (506, "Pedregulho de ardósia", t::ARDOSIA_PEDREGULHO, 3.5, Picareta, 1, S::Pedra), (507, "Ardósia polida", t::ARDOSIA_POLIDA, 3.5, Picareta, 1, S::Pedra), (508, "Tijolos de ardósia", t::ARDOSIA_TIJOLOS, 3.5, Picareta, 1, S::Pedra), (509, "Ladrilhos de ardósia", t::ARDOSIA_LADRILHOS, 3.5, Picareta, 1, S::Pedra), (510, "Tufo", t::TUFO, 1.5, Picareta, 1, S::Pedra), (511, "Calcita", t::CALCITA, 0.75, Picareta, 1, S::Pedra), (512, "Espeleotema", t::ESPELEOTEMA, 1.5, Picareta, 1, S::Pedra),
            (513, "Pedra-negra", t::PEDRA_NEGRA, 1.5, Picareta, 1, S::Pedra), (514, "Pedra-negra polida", t::PEDRA_NEGRA_POLIDA, 2.0, Picareta, 1, S::Pedra), (515, "Tijolos de pedra-negra", t::PEDRA_NEGRA_TIJOLOS, 1.5, Picareta, 1, S::Pedra), (517, "Basalto liso", t::BASALTO_LISO, 1.25, Picareta, 1, S::Pedra), (518, "Bloco de cobre", t::COBRE, 3.0, Picareta, 2, S::Metal), (519, "Cobre cortado", t::COBRE_CORTADO, 3.0, Picareta, 2, S::Metal), (520, "Cobre oxidado", t::COBRE_OXIDADO, 3.0, Picareta, 2, S::Metal), (521, "Cobre cortado oxidado", t::COBRE_OXIDADO_CORTADO, 3.0, Picareta, 2, S::Metal),
            (522, "Bloco de ametista", t::AMETISTA, 1.5, Picareta, 1, S::Vidro), (523, "Bloco de musgo", t::MUSGO, 0.1, Nenhuma, 0, S::Grama), (524, "Tábuas carmesins", t::TABUAS_CARMESIM, 2.0, Machado, 0, S::Madeira), (525, "Tábuas distorcidas", t::TABUAS_DISTORCIDAS, 2.0, Machado, 0, S::Madeira), (526, "Gelo azul", t::GELO_AZUL, 2.8, Picareta, 0, S::Vidro), (527, "Cogumelo-luz", t::COGUMELO_LUZ, 1.0, Nenhuma, 0, S::Madeira), (528, "Obsidiana chorona", t::OBSIDIANA_CHORONA, 50.0, Picareta, 4, S::Pedra), (529, "Bloco de netherita", t::NETHERITA, 50.0, Picareta, 4, S::Metal), (530, "Tijolos de quartzo", t::QUARTZO_TIJOLOS, 0.8, Picareta, 1, S::Pedra)] { b(id, n, Cubo, u(x), d, f, k, s); }
        b(VIDRO_COR, "Vidro colorido", Cubo, u(t::VIDRO_BRANCO), 0.3, Nenhuma, 0, S::Vidro); b(OSSO, "Bloco de osso", Cubo, tl(t::OSSO_TOPO, t::OSSO_LADO), 2.0, Picareta, 1, S::Pedra); b(BASALTO, "Basalto", Cubo, tl(t::BASALTO_TOPO, t::BASALTO_LADO), 1.25, Picareta, 1, S::Pedra); b(ARENITO_V, "Arenito vermelho", Cubo, [t::ARENITO_VERMELHO_BASE, t::ARENITO_VERMELHO_TOPO, t::ARENITO_VERMELHO, t::ARENITO_VERMELHO, t::ARENITO_VERMELHO, t::ARENITO_VERMELHO], 0.8, Picareta, 1, S::Pedra);
        b(ALTA, "Capim alto", Cruz, u(t::CAPIM_ALTO), 0.0, Nenhuma, 0, S::Grama); b(NENUFAR, "Vitória-régia", Chao, u(t::NENUFAR), 0.0, Nenhuma, 0, S::Grama); b(MUDA_CEREJA, "Muda de cerejeira", Cruz, u(t::MUDA_CEREJEIRA), 0.0, Nenhuma, 0, S::Grama);
        b(TEIA, "Teia", Cruz, u(t::TEIA), 4.0, Espada, 0, S::Pedra);
        for (id, n, x) in [(AGUA_CORRE, "Água", t::AGUA), (AGUA, "Água", t::AGUA), (LAVA_CORRE, "Lava", t::LAVA), (LAVA, "Lava", t::LAVA), (BOLHAS, "Coluna de bolhas", t::AGUA), (REDEMOINHO, "Coluna de bolhas", t::AGUA)] { b(id, n, Liquido, u(x), -1.0, Nenhuma, 0, S::Pedra); }
        b(LAJE, "Laje de pedra", Laje, tl(t::LAJE_TOPO, t::LAJE_LADO), 2.0, Picareta, 1, S::Pedra); b(LAJE_MADEIRA, "Laje de madeira", Laje, u(t::TABUAS_CARVALHO), 2.0, Machado, 0, S::Madeira);
        for (id, n, x, f, k, s) in [(ESCADA_MADEIRA, "Escada de carvalho", u(t::TABUAS_CARVALHO), Machado, 0, S::Madeira), (ESCADA_PEDRA, "Escada de pedregulho", u(t::PEDREGULHO), Picareta, 1, S::Pedra), (108, "Escada de tijolos", u(t::TIJOLOS), Picareta, 1, S::Pedra), (109, "Escada de tijolos de pedra", u(t::TIJOLOS_PEDRA), Picareta, 1, S::Pedra),
            (128, "Escada de arenito", tl(t::ARENITO_TOPO, t::ARENITO), Picareta, 1, S::Pedra), (134, "Escada de abeto", u(t::TABUAS_ABETO), Machado, 0, S::Madeira), (135, "Escada de bétula", u(t::TABUAS_BETULA), Machado, 0, S::Madeira), (156, "Escada de quartzo", u(t::QUARTZO), Picareta, 1, S::Pedra)] { b(id, n, Escada, x, 2.0, f, k, s); }
        b(TOCHA, "Tocha", Tocha, u(t::TOCHA), 0.0, Nenhuma, 0, S::Madeira); b(FOGO, "Fogo", Fogo, u(t::FOGO), 0.0, Nenhuma, 0, S::La); b(BAU, "Baú", Bau, [t::BAU_BASE, t::BAU_TOPO, t::BAU_LADO, t::BAU_LADO, t::BAU_LADO, t::BAU_LADO], 2.5, Machado, 0, S::Madeira); b(TRIGO, "Trigo", Plantacao, u(t::TRIGO_0), 0.0, Nenhuma, 0, S::Grama);
        b(ARADA, "Terra arada", Arada, [t::TERRA, t::TERRA_ARADA, t::TERRA, t::TERRA, t::TERRA, t::TERRA], 0.6, Pa, 0, S::Terra); b(PORTA, "Porta de carvalho", Porta, [t::PORTA_BAIXO, t::PORTA_CIMA, t::PORTA_BAIXO, t::PORTA_BAIXO, t::PORTA_BAIXO, t::PORTA_BAIXO], 3.0, Machado, 0, S::Madeira); b(ESCADA_MAO, "Escada de mão", EscadaMao, u(t::ESCADA_MAO), 0.4, Machado, 0, S::Madeira);
        b(NEVE, "Neve", Camada, u(t::NEVE), 0.1, Pa, 1, S::Neve); b(CACTO, "Cacto", Cacto, tl(t::CACTO_TOPO, t::CACTO_LADO), 0.4, Nenhuma, 0, S::La); b(CERCA, "Cerca de carvalho", Cerca, u(t::TABUAS_CARVALHO), 2.0, Machado, 0, S::Madeira); b(CAMA, "Cama", Cama, [t::TABUAS_CARVALHO, t::CAMA_TOPO, t::CAMA_LADO, t::CAMA_LADO, t::CAMA_LADO, t::CAMA_LADO], 0.2, Nenhuma, 0, S::La);
        b(CEREJA_TRONCO, "Tronco de cerejeira", Cubo, tl(t::TRONCO_TOPO_CEREJEIRA, t::TRONCO_CEREJEIRA), 2.0, Machado, 0, S::Madeira); b(CEREJA_FOLHAS, "Folhas de cerejeira", Cubo, u(t::FOLHAS_CEREJEIRA), 0.2, Tesoura, 0, S::Grama); b(CEREJA_TABUAS, "Tábuas de cerejeira", Cubo, u(t::TABUAS_CEREJEIRA), 2.0, Machado, 0, S::Madeira); b(PETALAS, "Pétalas rosas", Chao, u(t::PETALAS_15), 0.0, Nenhuma, 0, S::Grama);
        let m = &mut r.blocos;
        for (id, l) in [(LAVA, 15), (LAVA_CORRE, 15), (TOCHA, 14), (FOGO, 15), (LUMINOSA, 15), (ABOBORA_ACESA, 15), (LANTERNA, 15), (FORNALHA_ACESA, 13), (527, 15), (213, 3), (528, 10)] { m[id as usize].luz = l; }
        for (id, o) in [(FOLHAS, 1), (FOLHAS2, 1), (CEREJA_FOLHAS, 1), (AGUA, 1), (AGUA_CORRE, 1), (GELO, 3), (VIDRO, 0), (TEIA, 1), (VIDRO_COR, 0)] { m[id as usize].opaco = o; }
        for id in [AGUA, AGUA_CORRE, GELO, VIDRO_COR, BOLHAS, REDEMOINHO] { m[id as usize].transparente = true; }
        for (id, x) in [(GRAMA, Tinta::Grama), (CAPIM, Tinta::Grama), (CANA, Tinta::Grama), (ALTA, Tinta::Grama), (NENUFAR, Tinta::Folha), (FOLHAS, Tinta::Folha), (FOLHAS2, Tinta::Folha), (AGUA, Tinta::Agua), (AGUA_CORRE, Tinta::Agua), (BOLHAS, Tinta::Agua), (REDEMOINHO, Tinta::Agua)] { m[id as usize].tinta = x; }
        crate::tabela::poe(&mut r); crate::fnaf::poe(&mut r); r.atualiza(); r
    }
    /// Depois de registrar blocos de mod.
    pub fn atualiza(&mut self) { self.rapido = self.blocos.iter().map(|b| u16::from(b.opaco) | u16::from(b.luz) << 4 | u16::from(b.forma == Forma::Cubo && b.opaco == 15) << 8 | u16::from(b.forma == Forma::Cubo && b.opaco > 0) << 9).collect(); }
    pub fn de(&self, e: Estado) -> &Bloco { self.blocos.get(id(e) as usize).unwrap_or(&self.blocos[0]) }
    fn r(&self, e: Estado) -> u16 { self.rapido.get(id(e) as usize).copied().unwrap_or(0) }
    pub fn opaco(&self, e: Estado) -> u8 { (self.r(e) & 15) as u8 }
    pub fn luz(&self, e: Estado) -> u8 { (self.r(e) >> 4 & 15) as u8 }
    /// Cubo inteiro que tapa a face do vizinho.
    pub fn tapa(&self, e: Estado) -> bool { self.r(e) & 0x100 != 0 }
    pub fn solido(&self, e: Estado) -> bool { id(e) == NENUFAR || match self.de(e).forma { Forma::Portao => meta(e) & 4 == 0, Forma::Espeto => pontudo(id(e)), Forma::Leque | Forma::Pepino | Forma::Esporo | Forma::Ar | Forma::Cruz | Forma::Liquido | Forma::Tocha | Forma::EscadaMao | Forma::Camada | Forma::Plantacao | Forma::Fogo | Forma::Chao | Forma::Fio | Forma::Alavanca | Forma::Botao | Forma::Placa | Forma::Trilho | Forma::Vinha | Forma::Gancho | Forma::Linha => false, Forma::Outra => crate::fnaf::caixas(e).is_some_and(|c| !c.1.is_empty()), _ => true } }
    /// Faz sombra nos cantos e na face que encosta: todo cubo inteiro, menos vidro (regra do Java).
    pub fn escurece(&self, e: Estado) -> bool { self.r(e) & 0x200 != 0 }
    /// Um bloco novo pode ocupar este lugar.
    pub fn cede(&self, e: Estado) -> bool { matches!(self.de(e).forma, Forma::Ar | Forma::Liquido | Forma::Fogo) || matches!(id(e), CAPIM | ARBUSTO | 106 | GRAMA_MAR | GRAMA_MAR_ALTA) || id(e) == ALTA && matches!(meta(e) & 7, 2 | 3) || id(e) == NEVE && meta(e) == 0 }
    pub fn textura(&self, e: Estado, face: usize) -> u16 {
        let (b, m) = (self.de(e), meta(e) as usize);
        if b.base != 0 { return self.textura(b.base, face); } if b.forma == Forma::Porta { return b.tex[m >> 3]; } if b.pilar { return b.tex[formas::cubo_girado(self.giro(e), face).0]; } if b.frente != NENHUMA && face == m & 7 { return if face < 2 { match b.frente { tex::EJETOR_FRENTE => tex::EJETOR_CIMA, tex::LIBERADOR_FRENTE => tex::LIBERADOR_CIMA, f => f } } else { b.frente }; }
        match id(e) {
            218 => { let f = formas::cubo_girado(self.giro(e), face).0; match f { 0 | 1 => tex::OBSERVADOR_TOPO, 2 => tex::OBSERVADOR_FRENTE, 3 => if m & 8 != 0 { tex::OBSERVADOR_ACESO } else { tex::OBSERVADOR_TRAS }, _ => tex::OBSERVADOR_LADO } } 23 | 158 if m & 7 < 2 => tex::FORNALHA_TOPO,
            160 => VIDROS[m], 171 => LAS[m], 27 if m & 8 != 0 => tex::TRILHO_ELETRICO_ON, 28 if m & 8 != 0 => tex::TRILHO_DETECTOR_ON, 157 if m & 8 != 0 => tex::TRILHO_ATIVADOR_ON, 66 if m > 5 => tex::TRILHO_CURVA, 149 if m & 8 != 0 => tex::COMPARADOR_ON,
            GRAMA_MAR_ALTA if m & 8 != 0 => tex::GRAMA_MAR_CIMA, 884 => ESTALACTITE[m >> 3 & 1][(m & 7).min(4)], 885 => ESPINHO[m >> 3 & 1][(m & 7).min(4)], 603 => [tex::PINGENTE_0, tex::PINGENTE_1, tex::PINGENTE_2, tex::PINGENTE_3, tex::PINGENTE_0][(m & 7).min(4)], 888 if m & 1 != 0 => tex::TREPA_CORPO, 889 if m & 1 != 0 => tex::TREPA_CORPO_BAGAS,
            115 => tex::VERRUGA_0 + [0, 1, 1, 2][m & 3], 141 => tex::CENOURAS_0 + [0, 0, 1, 1, 2, 2, 2, 3][m & 7], 142 => tex::BATATAS_0 + [0, 0, 1, 1, 2, 2, 2, 3][m & 7], 207 => tex::BETERRABAS_0 + (m & 3) as u16, 606 => tex::BAGAS_0 + (m & 3) as u16, 99 | 100 if m == 0 => tex::COG_DENTRO, 99 | 100 if m == 10 || m == 15 => if m == 10 && face < 2 { tex::COG_DENTRO } else { tex::COG_TALO },
            569 => [tex::BULBO, tex::BULBO_ACESO, tex::BULBO_ON, tex::BULBO_ACESO_ON][m & 3], QUARTZO if face < 2 && m > 0 && m < 3 => if m == 1 { tex::QUARTZO_TALHADO_TOPO } else { tex::QUARTZO_PILAR_TOPO }, QUARTZO if m > 2 => if formas::cubo_girado(self.giro(e), face).0 < 2 { tex::QUARTZO_PILAR_TOPO } else { tex::QUARTZO_PILAR }, ARENITO_V if m == 2 && face > 1 => tex::ARENITO_VERMELHO_LISO,
            FENO | BASALTO | OSSO => b.tex[formas::cubo_girado(self.giro(e), face).0],
            PEDRA => [tex::PEDRA, tex::GRANITO, tex::GRANITO_POLIDO, tex::DIORITO, tex::DIORITO_POLIDO, tex::ANDESITO, tex::ANDESITO_POLIDO][m.min(6)],
            TABUAS => MADEIRAS[m.min(5)][0], LAJE_MADEIRA => MADEIRAS[(m & 7).min(5)][0], FOLHAS => MADEIRAS[m & 3][3], FOLHAS2 => MADEIRAS[4 + (m & 1)][3],
            i @ (TRONCO | TRONCO2) => { let k = MADEIRAS[if i == TRONCO { m & 3 } else { 4 + (m & 1) }]; let eixo = [1, 0, 2, 3][m >> 2]; k[if [1, 1, 2, 2, 0, 0][face] == eixo { 2 } else { 1 }] }
            CEREJA_TRONCO => if [1, 1, 2, 2, 0, 0][face] == [1, 0, 2, 3][m >> 2] { tex::TRONCO_TOPO_CEREJEIRA } else { tex::TRONCO_CEREJEIRA },
            PETALAS => tex::PETALAS_0 + m as u16, LA => LAS[m], CONCRETO => LAS[m] + 1, TERRACOTA => LAS[m] + 2, AREIA if m == 1 => tex::AREIA_VERMELHA, TIJ_PEDRA => [tex::TIJOLOS_PEDRA, tex::TIJOLOS_PEDRA_MUSGO, tex::TIJOLOS_PEDRA_RACHADOS, tex::TIJOLOS_PEDRA_TALHADOS][m & 3],
            CAPIM if m == 2 => tex::SAMAMBAIA, MUDA => [tex::MUDA_CARVALHO, tex::MUDA_ABETO, tex::MUDA_BETULA, tex::MUDA_SELVA, tex::MUDA_ACACIA, tex::MUDA_CARVALHO_ESCURO][(m & 7).min(5)], TRIGO => tex::TRIGO_0 + (m & 7) as u16, ARADA if face == 1 && m >= 7 => tex::TERRA_ARADA_MOLHADA,
            FLOR => [tex::PAPOULA, tex::ORQUIDEA, tex::ALLIUM, tex::HOUSTONIA, tex::TULIPA_VERMELHA, tex::TULIPA, tex::TULIPA_BRANCA, tex::TULIPA_ROSA, tex::MARGARIDA, tex::CENTAUREA, tex::LIRIO_VALE][m.min(10)],
            ALTA => [tex::GIRASSOL, tex::LILAS, tex::CAPIM_ALTO, tex::SAMAMBAIA_ALTA, tex::ROSEIRA, tex::PEONIA][(m & 7).min(5)] + (m >> 3) as u16, TERRA if m == 1 => tex::TERRA_GROSSA, TERRA if m == 2 && face > 0 => if face == 1 { tex::PODZOL_TOPO } else { tex::PODZOL_LADO }, VIDRO_COR => VIDROS[m],
            ARENITO if m > 0 && face > 1 => if m == 1 { tex::ARENITO_TALHADO } else { tex::ARENITO_LISO }, QUARTZO if m == 1 && face > 1 => tex::QUARTZO_TALHADO, QUARTZO if m == 2 && face > 1 => tex::QUARTZO_PILAR, PRISMARINHO => [tex::PRISMARINHO, tex::PRISMARINHO_TIJOLOS, tex::PRISMARINHO_ESCURO][m.min(2)],
            LAJE_DUPLA if m == 8 => tex::LAJE_TOPO, LAJE | LAJE_DUPLA => match m & 7 { 6 => self.blocos[112].tex[face], 1 => tex::ARENITO, 3 => tex::PEDREGULHO, 4 => tex::TIJOLOS, 5 => tex::TIJOLOS_PEDRA, 7 => tex::QUARTZO, _ => if face < 2 { tex::LAJE_TOPO } else { tex::LAJE_LADO } },
            FORNALHA if face == m => tex::FORNALHA_FRENTE, FORNALHA_ACESA if face == m => tex::FORNALHA_ACESA, BAU | 146 if face == m => tex::BAU_FRENTE,
            i @ (ABOBORA | ABOBORA_ACESA) if face == [3, 4, 2, 5][m & 3] => if i == ABOBORA { tex::ABOBORA_CARA } else { tex::ABOBORA_ACESA },
            _ => b.tex[face],
        }
    }
    /// Fecho do baú: só desenho, não bate nem mira.
    pub fn trava(&self, e: Estado) -> Option<([u8; 3], [u8; 3])> { matches!(id(e), BAU | 146).then(|| match meta(e) { 2 => ([7, 7, 0], [9, 11, 1]), 4 => ([0, 7, 7], [1, 11, 9]), 5 => ([15, 7, 7], [16, 11, 9]), _ => ([7, 7, 15], [9, 11, 16]) }) }
}
