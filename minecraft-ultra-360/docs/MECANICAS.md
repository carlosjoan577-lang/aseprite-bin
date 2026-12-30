# Minecraft Java 26.4.1: como tudo funciona

Referência das mecânicas do jogo para a réplica do **Minecraft Ultra 360**: do óbvio ao escondido, com os números. Estado da pesquisa: 30/12/2026.

**Como ler**

- **Escondida:** marca o que o jogo não explica em lugar nenhum. O capítulo 14.10 junta todas num índice.
- **Tique** é 1/20 de segundo. "De vida" conta meio coração: 20 de vida são 10 corações.
- Nomes de blocos, itens e criaturas são os oficiais em português. Nomes entre `crases` são os internos, usados em comandos e arquivos.
- `⌊x⌋` arredonda para baixo e `⌈x⌉` para cima. "Sorteio de 0 a 7" inclui os dois.
- Vale para o **Java**. O que só existe na Bedrock ficou de fora.

**De onde veio**

1. **Dados oficiais da 26.4.1**, pelo espelho [mcasset.cloud](https://mcasset.cloud/26.4.1): biomas, estruturas, saques, trocas, encantamentos, progressos, dimensões, linha do tempo do dia, sons, nomes em português.
2. **Código do Minecraft Horizon** (Rust, LGPL-3.0-or-later), que reescreve a lógica do Java 26.4 classe por classe. Serviu para conferir contas e ordem das coisas.
3. **[Minecraft Wiki](https://minecraft.wiki)** (texto sob CC BY-NC-SA): cerca de 980 páginas consultadas, só pelos fatos. As frases daqui são próprias.

Quando as três discordam, valem os dados; depois o código; por último a Wiki.

**Limites.** Nada aqui foi medido rodando o jogo oficial. O que a réplica já tem e o que falta está em `docs/ANALISE_FIDELIDADE.md`. Textos, imagens, sons e arquivos da Mojang não acompanham este documento.

## Índice

- [1. Tempo e simulação](#1-tempo-e-simulação)
  - [1.1 Tique: a batida do jogo](#11-tique-a-batida-do-jogo)
  - [1.2 Tiques aleatórios](#12-tiques-aleatórios)
  - [1.3 Tiques agendados](#13-tiques-agendados)
  - [1.4 Chunks e carga do mundo](#14-chunks-e-carga-do-mundo)
  - [1.5 O dia](#15-o-dia)
  - [1.6 A Lua](#16-a-lua)
  - [1.7 Sol, estrelas e nuvens](#17-sol-estrelas-e-nuvens)
  - [1.8 Clima](#18-clima)
  - [1.9 Raios](#19-raios)
  - [1.10 Luz](#110-luz)
  - [1.11 Neblina](#111-neblina)
- [2. O mundo e as dimensões](#2-o-mundo-e-as-dimensões)
  - [2.1 Medidas](#21-medidas)
  - [2.2 Nascimento do mundo](#22-nascimento-do-mundo)
  - [2.3 Regras do jogo](#23-regras-do-jogo)
- [3. Dificuldade e modos](#3-dificuldade-e-modos)
  - [3.1 As quatro dificuldades](#31-as-quatro-dificuldades)
  - [3.2 Dificuldade regional](#32-dificuldade-regional)
  - [3.3 Modos](#33-modos)
- [4. O jogador](#4-o-jogador)
  - [4.1 Corpo e medidas](#41-corpo-e-medidas)
  - [4.2 Movimento no chão](#42-movimento-no-chão)
  - [4.3 Pulo, queda e gravidade](#43-pulo-queda-e-gravidade)
  - [4.4 Água, escadas e voo](#44-água-escadas-e-voo)
  - [4.5 Ar](#45-ar)
  - [4.6 Quebrar blocos](#46-quebrar-blocos)
  - [4.7 Dormir](#47-dormir)
  - [4.8 Morrer e renascer](#48-morrer-e-renascer)
  - [4.9 Inventário](#49-inventário)
  - [4.10 Experiência](#410-experiência)
  - [4.11 Atributos](#411-atributos)
- [5. Fome, vida e dano](#5-fome-vida-e-dano)
  - [5.1 Fome, saturação e exaustão](#51-fome-saturação-e-exaustão)
  - [5.2 Comidas](#52-comidas)
  - [5.3 Vida e invulnerabilidade](#53-vida-e-invulnerabilidade)
  - [5.4 Armadura](#54-armadura)
  - [5.5 Tipos de dano](#55-tipos-de-dano)
  - [5.6 O que amortece queda](#56-o-que-amortece-queda)
- [6. Combate](#6-combate)
  - [6.1 Golpe corpo a corpo](#61-golpe-corpo-a-corpo)
  - [6.2 Golpes especiais](#62-golpes-especiais)
  - [6.3 Empurrão](#63-empurrão)
  - [6.4 Escudo](#64-escudo)
  - [6.5 Arco, besta e projéteis](#65-arco-besta-e-projéteis)
- [7. Efeitos, poções e encantamentos](#7-efeitos-poções-e-encantamentos)
  - [7.1 Regras gerais dos efeitos](#71-regras-gerais-dos-efeitos)
  - [7.2 Os 41 efeitos](#72-os-41-efeitos)
  - [7.3 Quem é imune](#73-quem-é-imune)
  - [7.4 Fermentar poções](#74-fermentar-poções)
  - [7.5 Como cada forma age](#75-como-cada-forma-age)
  - [7.6 Mesa de Encantamentos](#76-mesa-de-encantamentos)
  - [7.7 Bigorna](#77-bigorna)
  - [7.8 Rebolo e mesa de criação](#78-rebolo-e-mesa-de-criação)
  - [7.9 Os 43 encantamentos](#79-os-43-encantamentos)
- [8. Blocos e o que eles fazem sozinhos](#8-blocos-e-o-que-eles-fazem-sozinhos)
  - [8.1 Tipos de tique que movem os blocos](#81-tipos-de-tique-que-movem-os-blocos)
  - [8.2 Dureza e resistência a explosão](#82-dureza-e-resistência-a-explosão)
  - [8.3 Água](#83-água)
  - [8.4 Lava](#84-lava)
  - [8.5 Bloco alagado, bolhas e esponja](#85-bloco-alagado-bolhas-e-esponja)
  - [8.6 Fogo](#86-fogo)
  - [8.7 Blocos que caem](#87-blocos-que-caem)
  - [8.8 Gelo e neve](#88-gelo-e-neve)
  - [8.9 Blocos que mudam o movimento](#89-blocos-que-mudam-o-movimento)
  - [8.10 Plantações](#810-plantações)
  - [8.11 Farinha de osso](#811-farinha-de-osso)
  - [8.12 Árvores e folhas](#812-árvores-e-folhas)
  - [8.13 Chão que se espalha](#813-chão-que-se-espalha)
  - [8.14 Cobre, ametista, espeleotema e enxofre](#814-cobre-ametista-espeleotema-e-enxofre)
  - [8.15 Sculk](#815-sculk)
  - [8.16 Portais](#816-portais)
  - [8.17 Explosões](#817-explosões)
  - [8.18 Estações de trabalho](#818-estações-de-trabalho)
  - [8.19 Guardar coisas](#819-guardar-coisas)
  - [8.20 Blocos vivos](#820-blocos-vivos)
- [9. Redstone](#9-redstone)
  - [9.1 As ideias que sustentam tudo](#91-as-ideias-que-sustentam-tudo)
  - [9.2 Quem gera sinal](#92-quem-gera-sinal)
  - [9.3 Quem leva o sinal](#93-quem-leva-o-sinal)
  - [9.4 Detector de Luz Solar](#94-detector-de-luz-solar)
  - [9.5 Quem obedece](#95-quem-obedece)
  - [9.6 Pistão](#96-pistão)
  - [9.7 Ejetor e Liberador](#97-ejetor-e-liberador)
  - [9.8 Bancada Automática e Funil](#98-bancada-automática-e-funil)
  - [9.9 Trilha sonora: Bloco Musical](#99-trilha-sonora-bloco-musical)
  - [9.10 Vibrações (o que o sculk escuta)](#910-vibrações-o-que-o-sculk-escuta)
  - [9.11 Segredos que o jogo não conta](#911-segredos-que-o-jogo-não-conta)
- [10. Transporte e montarias](#10-transporte-e-montarias)
  - [10.1 Tabela de velocidades](#101-tabela-de-velocidades)
  - [10.2 Bote](#102-bote)
  - [10.3 Trilhos e carrinhos](#103-trilhos-e-carrinhos)
  - [10.4 Élitros](#104-élitros)
  - [10.5 Cavalo, burro, mula](#105-cavalo-burro-mula)
  - [10.6 Outras montarias](#106-outras-montarias)
  - [10.7 Laço](#107-laço)
  - [10.8 Teleporte](#108-teleporte)
  - [10.9 Bolha, corrente e queda](#109-bolha-corrente-e-queda)
- [11. Itens](#11-itens)
  - [11.1 Desgaste e conserto](#111-desgaste-e-conserto)
  - [11.2 Materiais, Fortuna e Toque Suave](#112-materiais-fortuna-e-toque-suave)
  - [11.3 Fabricar](#113-fabricar)
  - [11.4 Fundir](#114-fundir)
  - [11.5 Compostagem](#115-compostagem)
  - [11.6 Pesca](#116-pesca)
  - [11.7 Mapas](#117-mapas)
  - [11.8 Bússolas, relógio, luneta e chifre](#118-bússolas-relógio-luneta-e-chifre)
  - [11.9 Trouxa](#119-trouxa)
  - [11.10 Arqueologia e vasos](#1110-arqueologia-e-vasos)
  - [11.11 Itens que dão efeito](#1111-itens-que-dão-efeito)
  - [11.12 Fogos de artifício](#1112-fogos-de-artifício)
  - [11.13 Tintas e estandartes](#1113-tintas-e-estandartes)
  - [11.14 Enfeites de armadura](#1114-enfeites-de-armadura)
  - [11.15 Discos](#1115-discos)
  - [11.16 Texto: livros, placas e etiquetas](#1116-texto-livros-placas-e-etiquetas)
  - [11.17 Decoração](#1117-decoração)
  - [11.18 Itens de uso único ou especial](#1118-itens-de-uso-único-ou-especial)
  - [11.19 Itens que só existem no Criativo ou por comando](#1119-itens-que-só-existem-no-criativo-ou-por-comando)
- [12. Criaturas: regras que valem para todas](#12-criaturas-regras-que-valem-para-todas)
  - [12.1 Os três jeitos de nascer](#121-os-três-jeitos-de-nascer)
  - [12.2 Limites por categoria](#122-limites-por-categoria)
  - [12.3 Como o jogo escolhe o lugar](#123-como-o-jogo-escolhe-o-lugar)
  - [12.4 Luz](#124-luz)
  - [12.5 Regras de cada espécie](#125-regras-de-cada-espécie)
  - [12.6 Os que têm relógio próprio](#126-os-que-têm-relógio-próprio)
  - [12.7 Quando somem](#127-quando-somem)
  - [12.8 Equipamento com que nascem](#128-equipamento-com-que-nascem)
  - [12.9 Líderes, reforços e montarias combinadas](#129-líderes-reforços-e-montarias-combinadas)
  - [12.10 Domar, reproduzir, crescer, curar](#1210-domar-reproduzir-crescer-curar)
  - [12.11 Transformações](#1211-transformações)
  - [12.12 Quem foge, quem briga, quem caça](#1212-quem-foge-quem-briga-quem-caça)
  - [12.13 Quem nasce em cada bioma](#1213-quem-nasce-em-cada-bioma)
  - [12.14 Tabela de todas as criaturas](#1214-tabela-de-todas-as-criaturas)
  - [12.15 O que cada criatura faz](#1215-o-que-cada-criatura-faz)
  - [12.16 Vila: o que é, rotina e profissões](#1216-vila-o-que-é-rotina-e-profissões)
  - [12.17 Trocas: como funcionam](#1217-trocas-como-funcionam)
  - [12.18 Todas as trocas](#1218-todas-as-trocas)
  - [12.19 Filhos, medo e defesa da vila](#1219-filhos-medo-e-defesa-da-vila)
  - [12.20 Patrulha e invasão](#1220-patrulha-e-invasão)
  - [12.21 Mercador ambulante](#1221-mercador-ambulante)
  - [12.22 Escambo com piglin](#1222-escambo-com-piglin)
  - [12.23 Gerador de criaturas](#1223-gerador-de-criaturas)
  - [12.24 Gerador do desafio, cofre e desafio sombrio](#1224-gerador-do-desafio-cofre-e-desafio-sombrio)
- [13. O mundo gerado](#13-o-mundo-gerado)
  - [13.1 Semente e etapas](#131-semente-e-etapas)
  - [13.2 Como o jogo escolhe o bioma](#132-como-o-jogo-escolhe-o-bioma)
  - [13.3 Tabela dos biomas](#133-tabela-dos-biomas)
  - [13.4 O terreno](#134-o-terreno)
  - [13.5 Cavernas, ravinas e água subterrânea](#135-cavernas-ravinas-e-água-subterrânea)
  - [13.6 Minérios](#136-minérios)
  - [13.7 Enfeites do terreno](#137-enfeites-do-terreno)
  - [13.8 Árvores](#138-árvores)
  - [13.9 Nether](#139-nether)
  - [13.10 End](#1310-end)
  - [13.11 Tipos de mundo](#1311-tipos-de-mundo)
  - [13.12 Onde as estruturas aparecem](#1312-onde-as-estruturas-aparecem)
  - [13.13 Cada estrutura](#1313-cada-estrutura)
  - [13.14 O que sai em cada baú](#1314-o-que-sai-em-cada-baú)
- [14. Segredos, brincadeiras e casos raros](#14-segredos-brincadeiras-e-casos-raros)
  - [14.1 Datas do calendário real](#141-datas-do-calendário-real)
  - [14.2 Nomes que mudam a criatura](#142-nomes-que-mudam-a-criatura)
  - [14.3 Criaturas que só existem por comando ou acaso](#143-criaturas-que-só-existem-por-comando-ou-acaso)
  - [14.4 Gestos e brincadeiras das criaturas](#144-gestos-e-brincadeiras-das-criaturas)
  - [14.5 Desenhos escondidos](#145-desenhos-escondidos)
  - [14.6 Tela inicial, idiomas e arquivos](#146-tela-inicial-idiomas-e-arquivos)
  - [14.7 O End por dentro](#147-o-end-por-dentro)
  - [14.8 Modo de Depuração](#148-modo-de-depuração)
  - [14.9 Longe do centro do mundo](#149-longe-do-centro-do-mundo)
  - [14.10 Índice das mecânicas escondidas](#1410-índice-das-mecânicas-escondidas)
- [15. Tela, câmera, som e menus](#15-tela-câmera-som-e-menus)
  - [15.1 Barra de itens e textos](#151-barra-de-itens-e-textos)
  - [15.2 Vida, fome, ar e armadura](#152-vida-fome-ar-e-armadura)
  - [15.3 Barra do meio](#153-barra-do-meio)
  - [15.4 Mira, efeitos e chefes](#154-mira-efeitos-e-chefes)
  - [15.5 Câmera e campo de visão](#155-câmera-e-campo-de-visão)
  - [15.6 O que cobre a tela inteira](#156-o-que-cobre-a-tela-inteira)
  - [15.7 Sons e ambiente](#157-sons-e-ambiente)
  - [15.8 Música](#158-música)
  - [15.9 Legendas e narração](#159-legendas-e-narração)
  - [15.10 Partículas](#1510-partículas)
  - [15.11 Telas](#1511-telas)
  - [15.12 Controles de fábrica](#1512-controles-de-fábrica)
  - [15.13 Tela de depuração (F3)](#1513-tela-de-depuração-f3)
  - [15.14 Livro de receitas, Criativo e descrições](#1514-livro-de-receitas-criativo-e-descrições)
  - [15.15 Progressos](#1515-progressos)
  - [15.16 Estatísticas](#1516-estatísticas)
  - [15.17 Aparência do jogador](#1517-aparência-do-jogador)
- [16. Chat](#16-chat)
  - [16.1 O básico](#161-o-básico)
  - [16.2 Como aparece](#162-como-aparece)
  - [16.3 Teclas](#163-teclas)
  - [16.4 Formatos das mensagens](#164-formatos-das-mensagens)
  - [16.5 Mensagens de morte](#165-mensagens-de-morte)
  - [16.6 Cores e estilos](#166-cores-e-estilos)
  - [16.7 Texto rico](#167-texto-rico)
  - [16.8 Opções do chat](#168-opções-do-chat)
  - [16.9 No servidor](#169-no-servidor)
- [17. Comandos do Java](#17-comandos-do-java)
  - [17.1 Quem pode usar](#171-quem-pode-usar)
  - [17.2 Como se escreve](#172-como-se-escreve)
  - [17.3 Posição e giro](#173-posição-e-giro)
  - [17.4 Seletores](#174-seletores)
  - [17.5 Itens, blocos e dados](#175-itens-blocos-e-dados)
  - [17.6 Do dia a dia](#176-do-dia-a-dia)
  - [17.7 Mundo e blocos](#177-mundo-e-blocos)
  - [17.8 Entidades](#178-entidades)
  - [17.9 Itens, saque, receitas e progressos](#179-itens-saque-receitas-e-progressos)
  - [17.10 Tela, som e texto](#1710-tela-som-e-texto)
  - [17.11 `/execute`](#1711-execute)
  - [17.12 Placar, times e gatilhos](#1712-placar-times-e-gatilhos)
  - [17.13 Dados, funções e pacotes](#1713-dados-funções-e-pacotes)
  - [17.14 Servidor e rede](#1714-servidor-e-rede)
  - [17.15 Medição e teste](#1715-medição-e-teste)
  - [17.16 Bloco de comando](#1716-bloco-de-comando)
  - [17.17 Detalhes que quase ninguém percebe](#1717-detalhes-que-quase-ninguém-percebe)
- [Apêndice. Tudo o que existe na 26.4.1](#apêndice-tudo-o-que-existe-na-2641)
  - [A.1 Blocos](#a1-blocos)
  - [A.2 Itens que não são blocos](#a2-itens-que-não-são-blocos)

## 1. Tempo e simulação

### 1.1 Tique: a batida do jogo

- O jogo inteiro anda em passos de 1/20 de segundo (0,05 s), chamados aqui de **tiques**. São 20 por segundo, 1.200 por minuto real e 24.000 por dia de jogo.
- Se um tique leva mais de 50 ms para ser calculado, o mundo fica mais lento: tudo o que é contado em tiques demora mais no relógio real. Se o atraso passa de 2 s, o jogo desiste de recuperar e zera a dívida.
- Um "tique de redstone" vale 2 tiques. É só um apelido da comunidade; o motor não conhece essa unidade.
- O jogo salva sozinho a cada 6.000 tiques (5 minutos).
- No Java de um jogador só, abrir o menu de pausa para o mundo inteiro. Abrir baú ou inventário não para.

**Ordem dentro de um tique (Java).** A ordem importa para redstone, queda de areia e criaturas:

1. Funções de pacotes de dados marcadas para rodar por tique.
2. A cada 20 tiques, a hora é reenviada ao jogador.
3. Para cada dimensão, nesta ordem (Superfície, Nether, End, extras):
   1. borda do mundo;
   2. ciclo do clima;
   3. hora do dia;
   4. verificação de quem está dormindo;
   5. comandos agendados;
   6. tiques agendados de blocos;
   7. tiques agendados de líquidos;
   8. invasões de vila;
   9. nível de carga dos chunks;
   10. para cada chunk, em ordem sorteada: nascimento de criaturas, gelo e neve, tiques aleatórios;
   11. envio das mudanças de blocos;
   12. pontos de interesse (camas, sinos, estações de trabalho, portais);
   13. descarga de chunks;
   14. eventos de bloco (pistão, bloco musical, sino, baú);
   15. luta do dragão;
   16. entidades: primeiro se confere se a criatura some, depois ela anda, depois seus passageiros;
   17. entidades de bloco (fornalha, funil, gerador, baú);
   18. vibrações e eventos de jogo.
4. Ações dos jogadores que chegaram pela rede.

### 1.2 Tiques aleatórios

- Cada seção de 16×16×16 blocos sorteia **3 posições por tique** (regra `random_tick_speed`, padrão 3). A mesma posição pode sair mais de uma vez. O ar também é sorteado.
- Em média, um bloco recebe um tique aleatório a cada 68,27 s (1.365,33 tiques). A mediana é 47,30 s. Há 1,38% de chance de vir em menos de 1 s e 1,23% de demorar mais de 5 minutos.
- Reagem ao tique aleatório: plantações, mudas, cana, cacto (e flor de cacto), bambu, alga, trepadeiras (comum, das cavernas, do Nether), cacau, bagas doces, fungo do Nether, flor-do-coro, propágulo de mangue, cogumelos (espalham ou caem), grama e micélio (espalham ou viram terra), nicélio (vira netherrack), folhas (caem), terra arada (molha ou seca), gelo, gelo fosco (do Passos Gelados) e neve (derretem), lava (põe fogo perto), minério de redstone aceso (apaga), portal do Nether (solta piglin-zumbificado), ovo de tartaruga, drusa de ametista (solta cristais), cobre sem cera (oxida), espeleotema pontiagudo, espeleotema de enxofre e pingente de gelo (crescem e enchem caldeirão), barro sobre espeleotema (vira argila), ghast seco (hidrata ou resseca), olhoquídea (abre e fecha), fogueira (fumaça).
- **O fogo não usa tique aleatório.** Ele agenda o próprio tique a cada 30 a 40 tiques.
- Ovos de sapo, ovo de farejador e a morte de coral também não dependem de `random_tick_speed`.

### 1.3 Tiques agendados

- Um bloco pode pedir para ser chamado daqui a N tiques: repetidor, comparador, tocha de redstone, botão, observador, água, lava, areia que vai cair, folhas, andaime.
- Limite: 65.536 tiques agendados executados por tique. O que passar disso fica para o próximo.
- A ordem é: prioridade menor primeiro; empate se resolve por quem pediu antes. Blocos vêm antes de líquidos.

| Quem pede | Situação | Prioridade |
|---|---|---|
| Repetidor | à frente dele há repetidor ou comparador que não aponta de volta para ele, e ele vai desligar (ou ligou por pulso curto) | −3 |
| Repetidor | vai desligar, caso comum | −2 |
| Repetidor | vai ligar, caso comum | −1 |
| Comparador | à frente dele há repetidor ou comparador que não aponta de volta para ele | −1 |
| Todo o resto | — | 0 |

### 1.4 Chunks e carga do mundo

- Um chunk tem 16×16 blocos e vai do fundo ao teto da dimensão. É dividido em seções de 16 de altura.
- Cada chunk carregado tem um nível de carga. Quanto menor, mais coisas funcionam:

| Nível | Nome | O que funciona |
|---|---|---|
| 31 ou menos | entidades | tudo |
| 32 | blocos ("chunk preguiçoso") | redstone, líquidos e tiques agendados andam; criaturas ficam congeladas; não nasce nada; não há tique aleatório |
| 33 | borda | nada anda, mas blocos e entidades podem ser lidos e mudados |
| 34 a 44 | geração | só o gerador do mundo trabalha |

- A carga se espalha: cada chunk vizinho recebe o nível da fonte mais 1.
- **Quem segura chunks carregados:** jogador (distância de renderização, nível 31), distância de simulação, `/forceload`, **portal** (qualquer entidade que atravesse um portal carrega a chegada por 15 s, nível 30), **pérola de Ender** em voo (2 s, renovados enquanto ela existir), dragão (nível 24 no centro do End enquanto alguém vê a barra dele).
- O chunk do nascimento do mundo **não** fica mais carregado para sempre.
- Entidades andam num quadrado de lado `2 × simulação + 1` chunks em volta do jogador (máximo 63). Blocos e líquidos andam uma faixa de um chunk além disso.
- Mesmo carregado, um chunk só recebe nascimento de criaturas e raios se houver jogador a até 128 blocos do centro dele.
- Uma dimensão sem jogador, sem chunk forçado, sem portal ativo e sem pérola para de processar entidades depois de **300 tiques** (15 s).
- Passagem entre chunks: água, lava e fogo atravessam só um bloco para dentro de um chunk parado e esperam. Criatura que entra num chunk preguiçoso congela e volta a andar quando ele acorda. TNT em chunk ativo quebra blocos do chunk parado.

### 1.5 O dia

Um dia dura **24.000 tiques = 20 minutos reais**. O tempo do jogo corre 72 vezes mais rápido que o real: 1 hora de jogo = 1.000 tiques = 50 s.

| Trecho | Tiques | Hora do jogo | Duração real |
|---|---|---|---|
| Dia | 0 a 12.000 | 06:00 a 18:00 | 10 min |
| Pôr do sol | 12.000 a 13.000 | 18:00 a 19:00 | 50 s |
| Noite | 13.000 a 23.000 | 19:00 a 05:00 | 8 min 20 s |
| Nascer do sol | 23.000 a 24.000 | 05:00 a 06:00 | 50 s |

O mundo novo começa no tique 0. O dia 0 é o primeiro. `/time set day` põe 1.000; `noon` 6.000; `night` 13.000; `midnight` 18.000.

**Relógio completo do dia (céu limpo, salvo quando dito):**

| Tique | Hora | O que acontece |
|---|---|---|
| 0 | 06:00 | começa o dia; quem dormiu acorda aqui |
| 10 | 06:00 | aldeões levantam e ficam à toa |
| 362 | 06:21 | acaba a janela em que o gato dá presente |
| 1.000 | 07:00 | `/time set day` |
| 2.000 | 08:00 | aldeões começam a trabalhar |
| 3.000 | 09:00 | filhotes de aldeão começam a brincar |
| 5.723 | 11:43 | o item relógio mostra meio-dia exato |
| 6.000 | 12:00 | Sol a pino; filhotes de aldeão param de brincar |
| 9.000 | 15:00 | aldeões largam o trabalho e se reúnem no sino |
| 10.000 | 16:00 | filhotes brincam de novo |
| 11.000 | 17:00 | aldeões ficam à toa |
| 11.834 | 17:50 | a Lua aparece no horizonte |
| 12.000 | 18:00 | aldeões vão dormir; começa o pôr do sol |
| 12.002 | 18:00 | com chuva: já dá para dormir |
| 12.031 | 18:01 | a luz do céu cai de 15 para 14 |
| 12.523 | 18:31 | sem chuva: já dá para dormir |
| 12.542 | 18:32 | mortos-vivos param de queimar; abelhas entram na colmeia |
| 12.600 | 18:36 | coração de rangente acorda; olhoquídeas começam a abrir; arbusto de vaga-lumes faz som |
| 12.610 | 18:36 | o item relógio mostra o anoitecer |
| 12.955 | 18:57 | com chuva: primeiro tique em que monstros nascem ao ar livre |
| 13.179 | 19:10 | sem chuva: primeiro tique em que monstros nascem ao ar livre |
| 13.670 | 19:40 | luz do céu chega ao mínimo, 4 |
| 13.702 | 19:42 | o Sol some no horizonte |
| 17.843 | 23:50 | o item relógio mostra meia-noite |
| 18.000 | 00:00 | Lua a pino; o jogo sorteia se haverá cerco de zumbis à vila |
| 21.062 a 21.905 | 03:03 a 03:54 | ovos de tartaruga racham com chance de 100% por tique aleatório (fora disso, 0,2%) |
| 22.300 | 04:18 | o Sol aparece no horizonte |
| 22.331 | 04:19 | a luz do céu começa a subir |
| 22.821 | 04:49 | sem chuva: último tique em que monstros nascem ao ar livre |
| 23.045 | 05:02 | com chuva: último tique em que monstros nascem ao ar livre |
| 23.401 | 05:24 | olhoquídeas começam a fechar; o rangente dorme; vaga-lumes calam |
| 23.460 | 05:27 | mortos-vivos voltam a queimar; abelhas saem |
| 23.477 | 05:28 | sem chuva: último tique em que dá para dormir |
| 23.667 | 05:40 | começa a janela em que o gato dá presente (chance 70%) |
| 23.970 | 05:58 | luz do céu volta a 15 |
| 23.998 | 05:59 | com chuva: último tique em que dá para dormir |

- O dia continua correndo com o jogador no Nether ou no End.
- Sol, Lua e estrelas giram juntos, sempre na mesma posição entre si, de leste para oeste, num círculo perfeitamente vertical (o Sol passa exatamente a pino).
- **Escondida:** o céu não gira em velocidade constante. Perto do meio-dia e da meia-noite ele anda mais rápido; no nascer e no pôr, mais devagar. Fórmula clássica, com `x = fração de (tique − 6000) / 24000`: ângulo = `240° × x + 60° × (1 − cos(π x))`. Os dados da 26.x descrevem a mesma curva como Bézier (0,362; 0,241; 0,638; 0,759) de 360° a 0° partindo do tique 6.000.
- **Escondida:** desde a 26.1 o tempo é guardado em **relógios de mundo**. A Superfície tem o seu e o End tem outro, que comanda os clarões. O Nether não tem relógio próprio. A regra `advance_time` congela o avanço.

**Curva da luz do céu e das cores (dados da 26.4.1, mudança em linha reta entre as marcas).** Serve para reproduzir o anoitecer exato:

| O que muda | Marcas (tique = valor) |
|---|---|
| Luz do céu para as regras | 133 = 15; 11.867 = 15; 13.670 = 4; 22.330 = 4 |
| Brilho visual da luz do céu | 730 = 100%; 11.270 = 100%; 13.140 = 24%; 22.860 = 24% |
| Tom da luz do céu | 730 = branco; 11.270 = branco; 13.140 = `#7A7AFF`; 22.860 = `#7A7AFF` |
| Cor do céu (multiplica a do bioma) | 133 e 11.867 = branco; 13.670 e 22.330 = preto |
| Cor da neblina (multiplica) | 133 e 11.867 = branco; 13.670 e 22.330 = `#0F0F16` |
| Cor das nuvens (multiplica) | 133 e 11.867 = branco; 13.670 e 22.330 = `#191926` |
| Brilho das estrelas | 92 = 0,037; 627 a 11.373 = 0; 11.732 = 0,016; 11.959 = 0,044; 12.399 = 0,143; 12.729 = 0,258; 13.228 a 22.772 = 0,5; 23.032 = 0,364; 23.356 = 0,225; 23.758 = 0,101 |
| Clarão do nascer e do pôr (cor `#AARRGGBB`) | 71 = `5FEFA333`; 310 = `29F5BA33`; 565 = `06FBD433`; 730 a 11.270 = `00FFE533`; 11.397 = `04FCD833`; 11.522 = `0FF9CB33`; 11.690 = `29F5BA33`; 11.929 = `5FEFA333`; 12.243 = `B1E78733`; 12.358 = `CCE47E33`; 12.512 = `E9E07233`; 12.613 = `F6DD6B33`; 12.732 = `FEDA6333`; 12.841 = `FED75C33`; 13.035 = `ECD25133`; 13.252 = `C1CC4733`; 13.775 = `36BE3733`; 13.888 = `1FBB3533`; 14.039 = `09B73333`; 14.192 a 21.807 = invisível; 21.961 = `09B73333`; 22.112 = `1FBB3533`; 22.225 = `36BE3733`; 22.748 = `C1CC4733`; 22.965 = `ECD25133`; 23.159 = `FED75C33`; 23.272 = `FEDA6333`; 23.488 = `E9E07233`; 23.642 = `CCE47E33`; 23.757 = `B1E78733` |

**A conta da luz do céu.** Entre as marcas, a luz L desce ou sobe em linha reta (11 pontos em 1.803 tiques). A chuva a mistura com 4: `L × 0,6875 + 1,25`. A tempestade mistura mais: `L × 0,47266 + 2,10938`. As regras usam `15 − ⌊15 − L⌋`. Os horários da tabela acima saem dessa conta; medições antigas da comunidade dão uns 10 tiques de diferença.

### 1.6 A Lua

A Lua tem **8 fases**, uma por noite. A fase troca no fim do nascer do sol. O ciclo inteiro dura 192.000 tiques: 8 dias de jogo, 2 h 40 min reais. `fase = dia mod 8`, e o mundo novo começa em Lua cheia.

| Dia mod 8 | Fase | Brilho | Chance extra de slime no pântano |
|---|---|---|---|
| 0 | cheia | 100% | 0,5 |
| 1 | minguante gibosa | 75% | 0,375 |
| 2 | quarto minguante | 50% | 0,25 |
| 3 | minguante | 25% | 0,125 |
| 4 | nova | 0% | 0 |
| 5 | crescente | 25% | 0,125 |
| 6 | quarto crescente | 50% | 0,25 |
| 7 | crescente gibosa | 75% | 0,375 |

O que a fase muda:

- **Slimes no pântano:** muitos na cheia, nenhum na nova. Slimes das cavernas não ligam para a Lua.
- **Dificuldade regional:** Lua mais cheia deixa zumbis e esqueletos com mais armas, armaduras e encantamentos (seção 3.2). Só pesa depois do terceiro dia.
- **Gato preto:** só pode nascer em noite de Lua cheia, com 1/11 de chance.
- A fase vale mesmo de dia, com chuva ou em outra dimensão: não é preciso ver a Lua.
- A Lua some do céu com chuva. O desenho das fases crescentes é mais arredondado que o das minguantes, o que ajuda a saber para que lado o ciclo vai.
- Grama e mudas não crescem só com luar. Plantações crescem.

### 1.7 Sol, estrelas e nuvens

- O Sol nasce no leste e se põe no oeste. Nuvens **sempre** vão para oeste: servem de bússola.
- "Luz do Sol" para queimar morto-vivo pede luz de céu 15 no bloco e luz interna do céu de pelo menos 12.
- **Escondida:** vidro acima da criatura não protege do Sol, e com chuva ele faz o contrário do esperado: o zumbi embaixo do vidro não se molha e queima na chuva de dia.
- Nuvens ficam em Y = 192,33, têm 4 blocos de altura e atravessam blocos. São feitas de quadrados de 12×12 blocos. No modo bonito são translúcidas e têm volume; no rápido são planas e opacas. São as mesmas para todos no servidor, porque dependem da hora do mundo. Não aparecem com distância de renderização de 3 chunks ou menos.
- **Escondida:** a textura das nuvens tem um rosto de creeper formado pelos buracos.
- O céu fica transparente perto do horizonte (some por completo a 7° de altura), e a cor da neblina aparece ali.
- **Escondida:** Sol e Lua são visíveis ao mesmo tempo de quem está muito alto, a cerca de 1,4 vez a distância de renderização acima do chão.

### 1.8 Clima

O clima do Java são **duas chaves com cronômetros separados**: chuva e trovão. Tempestade só existe quando as duas estão ligadas.

| Chave | Fica ligada | Fica desligada |
|---|---|---|
| Chuva | 12.000 a 24.000 tiques (10 a 20 min) | 12.000 a 180.000 (10 min a 2 h 30) |
| Trovão | 3.600 a 15.600 tiques (3 a 13 min) | 12.000 a 180.000 (10 min a 2 h 30) |

- Os sorteios são uniformes. Tempestade ocupa 1,44% do tempo, cerca de uma a cada 9 horas reais.
- O mundo novo começa com céu limpo.
- **Escondida:** `/weather clear` trava os dois cronômetros em 1 tique. Quando o prazo acaba, chuva e trovão ligam juntos e cai uma tempestade.
- Dormir limpa o céu, mas não zera os cronômetros.
- Chuva, neve e "céu fechado sem nada caindo" são o mesmo clima: o que cai depende da **temperatura no bloco**.

**Chuva ou neve.** Nos biomas sem chuva (deserto, savanas, terras áridas e todos os do Nether e do End) nada cai. Nos outros, neva onde a temperatura fica abaixo de 0,15. A temperatura cai com a altura, então há uma linha de neve:

| Bioma | Neva a partir de |
|---|---|
| Nevados e cavernas de gelo | qualquer altura |
| Colinas das ventanias (e as de cascalho), floresta das ventanias, costa rochosa | Y 120 ± 8 |
| Taiga, taiga de abetos antigos | Y 160 ± 8 |
| Taiga de pinheiros antigos | Y 200 ± 8 |
| Oceano congelado | manchas: qualquer altura ou Y 120 ± 8 |
| Oceano congelado profundo | manchas: Y 120 ± 8 ou 356 ± 8 |
| Os demais com chuva | Y 356 ± 8 (acima do teto de construção) |

O "± 8" é um ruído por coluna: a linha de neve é irregular.

**Efeitos da chuva:**

- A luz do céu cai 3: ao meio-dia fica 12. O luar não muda (4).
- Apaga fogo, flecha em chamas e criatura pegando fogo. Não apaga fogueira, nem fogo sobre netherrack ou bloco de magma. Não esfria lava nem esvazia caldeirão de lava.
- Molha a terra arada e enche caldeirões devagar.
- Peixe morde mais rápido se a boia estiver a céu aberto.
- Fere enderman, golem de neve, blaze e marchador em 1 de vida a cada meio segundo. Enderman se teleporta até achar lugar seco.
- Lobo parado se sacode para secar. Abelhas voltam para a colmeia. Aldeões seguem a rotina (no Java não se escondem da chuva comum).
- Tridente com Correnteza funciona fora d'água. Conduto dá efeito a quem está só molhado de chuva dentro do alcance. Axolote e golfinho não secam.
- Som de gota só a até 16 blocos. As gotas caem em linha reta.
- Partículas de chuva não nascem em Y −64 ou abaixo.
- Chuva passa por: botões, mudas, flores, tapetes, tochas, trilhos de pó de redstone, repetidor, comparador, alavanca, escada de mão, andaime, teia, neve, portais, plantações, vaso de flor, luz e vazio de estrutura. **Não** passa por: barreira, placa, estandarte, porta, alçapão, cerca, portão, placa de pressão, vidraça, barras de ferro, veio de sculk, coral morto.

**Neve caindo:**

- A cada tique, cada chunk tem 1 chance em 16 de escolher uma coluna. Nela: água sob céu aberto em bioma frio congela; se neva, ganha uma camada de neve; caldeirão ganha neve em pó; se chove, caldeirão ganha água.
- Água só congela com luz de bloco abaixo de 10, se for fonte e se tiver ao menos um lado que não seja água.
- Só se acumula 1 camada. A regra `max_snow_accumulation_height` muda isso até 8.
- Neve caindo não apaga fogo e não fere enderman.

**Tempestade:**

- Para a tela e para a luz mostrada, o céu fica em 10 ao meio-dia. Para o **nascimento de monstros** ela conta como noite: nascem a qualquer hora onde a luz de bloco for 0.
- Dá para dormir a qualquer hora do dia.
- Aldeões, pandas preocupados e outros reagem ao trovão.

### 1.9 Raios

- A cada tique, cada chunk ativo tem **1 em 100.000** de tentar um raio. Com cerca de 200 chunks, dá uns 2,4 raios por minuto.
- O jogo sorteia uma coluna do chunk e pega o bloco mais alto. Se houver **para-raios** em 128 blocos, ele leva. Senão, se houver criatura viva a céu aberto numa coluna 3×3 em volta, o raio vai para uma delas, sorteada.
- Só cai onde há chuva caindo de verdade: nunca em bioma nevado nem em deserto.
- Atinge tudo num volume de 6×12×6. Dano 5 e fogo. Às vezes acerta duas vezes, e pode queimar o próprio item que a criatura derrubou.
- Põe fogo no bloco atingido. No Padrão e no Difícil espalha fogo em volta (até 2 blocos). Esse fogo acende TNT e **até portal do Nether**.
- O céu inteiro pisca. O trovão é ouvido por todos na dimensão, a até 160 mil blocos.

| Atingido | Vira |
|---|---|
| Creeper | creeper carregado (explosão dobrada) |
| Porco | piglin-zumbificado (no Pacífico só toma dano) |
| Aldeão (raio a até 4 blocos) | bruxa (no Pacífico só toma dano) |
| Mooshroom vermelha | marrom, e a marrom vira vermelha |
| Tartaruga | morre na hora e solta uma **tigela** |
| Golem de cobre | perde um estágio de oxidação |
| Cobre em volta do para-raios | desoxida |

- **Escondida: armadilha de esqueletos.** O raio natural pode trazer um cavalo esqueleto sozinho. A chance é a dificuldade regional em porcentagem (0,75 a 1,5% no Fácil; 1,5 a 4% no Padrão; 2,25 a 6,75% no Difícil). Quem chega a 10 blocos dispara a armadilha: quatro cavaleiros esqueletos com arco e capacete encantados. Se ninguém chega, o cavalo some em 15 minutos.

### 1.10 Luz

Existem dois números de luz por bloco, de 0 a 15: **luz de bloco** (tochas, lava) e **luz do céu**. A luz que as regras usam sai do maior dos dois, com o céu descontado pela hora e pelo clima.

- A luz de bloco perde 1 por bloco andado, contando em passos pelos eixos: o desenho no chão é um losango.
- A luz do céu 15 **desce sem perder nada** por blocos transparentes. Para os lados e para cima perde 1 por bloco.
- Blocos que filtram: água (e tudo que está alagado), coluna de bolhas, gelo, gelo fosco (do Passos Gelados), teia, folhas, bloco de slime, bloco de mel, gerador de criaturas, lava, sinalizador, passagem do End, planta-do-coro, flor-do-coro, caixa de shulker. Eles tiram 1 da luz do céu ao atravessar.
- Vidro fosco bloqueia a luz por completo, mas é transparente aos olhos.
- Blocos com luz direcional (deixam passar só por alguns lados): lajes, escadas, camadas de neve, terra arada, caminho de terra, pistão estendido, detector de luz solar, mesa de encantamentos, atril, cortador de pedra, moldura do portal do End.
- Luz do céu ao meio-dia: 15 com céu limpo, 12 com chuva, 10 com trovão. À meia-noite: 4, sempre.

**Quanto cada bloco ilumina:**

| Luz | Blocos |
|---|---|
| 15 | sinalizador, conduto ativo, lampião, lampião de cobre, fogo, fogueira, lava, caldeirão de lava, pedra-luminosa, abóbora de Halloween, lanterna marinha, os três anfibrilhos, cogubrilho, lâmpada de redstone acesa, lâmpada de cobre acesa, portal do End, passagem do End, âncora com 4 cargas, 4 pepinos-do-mar na água |
| 14 | tocha, tocha de cobre, vara do End, trepadeira-das-cavernas com bagas |
| 13 | fornalha, alto-forno e defumador acesos |
| 12 | cofre ativo, 4 velas, 3 pepinos-do-mar, lâmpada de cobre exposta |
| 11 | portal do Nether, âncora com 3 cargas |
| 10 | obsidiana chorona; tocha, lampião, fogueira e fogo das almas |
| 9 | minério de redstone aceso, 3 velas, 2 pepinos-do-mar |
| 8 | gerador do desafio ativo, lâmpada de cobre desgastada |
| 7 | mesa de encantamentos, baú de Ender, líquen brilhante, tocha de redstone, âncora com 2 cargas |
| 6 | catalisador de sculk, cofre parado, 2 velas, 1 pepino-do-mar |
| 5 | agregado de ametista |
| 4 | cristal de ametista grande, lâmpada de cobre oxidada, gerador do desafio esperando, cristal de gelo |
| 3 | bloco de magma, 1 vela, bolo com vela, âncora com 1 carga |
| 2 | cristal de ametista médio, arbusto de vaga-lumes |
| 1 | cristal de ametista pequeno, suporte de poções, cogumelo marrom, ovo do dragão, moldura do portal do End, sensor de sculk (comum e calibrado) |
| 0 a 15 | bloco de luz (invisível, só por comando) |

**O que a luz decide:**

| Coisa | Regra |
|---|---|
| Monstros na Superfície | luz de bloco **0** e luz total sorteada entre 0 e 7 |
| Animais | luz 9 ou mais |
| Morcego | luz 3 ou menos (mais no fim de outubro) |
| Trigo, cenoura, batata, beterraba, caules, bambu | crescem com 9 ou mais; abaixo de 8 a plantação cai |
| Mudas | 9 ou mais, no bloco de cima |
| Grama e micélio | espalham com 9 ou mais; morrem com menos de 4 cobertos por bloco opaco |
| Cogumelo | se espalha com 12 ou menos; na 26.4 pode ficar com qualquer luz |
| Neve e gelo | só a luz de **bloco** derrete (neve com 12 ou mais, gelo com 11 ou mais) |
| Aranha | fica neutra em luz 12 ou mais |
| Mortos-vivos | queimam com céu 15 aberto de dia |

**Como a luz aparece na tela:**

- Cada face de bloco tem um escurecimento fixo pela direção. Normal: cima 100%, baixo 50%, leste e oeste 60%, norte e sul 80%. No Nether: cima e baixo 90%, leste e oeste 60%, norte e sul 80%. Mudas e tochas usam sempre o valor de "cima".
- Criaturas usam duas luzes direcionais: vetores (0,2; 1; −0,7) e (−0,2; 1; 0,7); no Nether o segundo é (−0,2; −1; 0,7). Brilho = `min(1; 0,6 × (luz1 + luz2) + 0,4)`.
- Luz suave mistura os 4 blocos em volta de cada canto e escurece cantos ocupados. Quadros, molduras e superfície da água ficam de fora.
- A luz de bloco tem tom `#FFD88C`. O fundo mínimo é `#0A0A0A` na Superfície, `#302821` no Nether e `#3F473F` no End. Com visão noturna, `#999999`.

### 1.11 Neblina

| Situação | Alcance e cor |
|---|---|
| Ar na Superfície | começa em 92% da distância de renderização; cor `#C0D8FF` na maioria dos biomas |
| Jardim pálido | `#817770` |
| Cavernas de enxofre | `#8CB831` |
| Cavernas de gelo | `#14559B` |
| Floresta salpicada | `#CCD8E2` |
| End | `#181318` |
| Nether | começa a 10 blocos e fecha a 96. Descampado `#330808`, carmesim `#330303`, distorcida `#1A051A`, vale das almas `#1B4745`, deltas `#685F70` |
| Dentro d'água | fecha a 96 blocos (pântanos menos). Ao mergulhar é bem fechada e abre aos poucos: 60% em 5 s, tudo em 30 s |
| Dentro da lava | 1 bloco, cor `#991A00`; com Resistência ao Fogo, 3 blocos |
| Dentro da neve em pó | 2 blocos, cor `#9FBBC8` |
| Cegueira | 5 blocos, preta |
| Escuridão | 15 blocos, preta, pulsando |
| Luta com o dragão | metade da distância de renderização, no máximo 96 blocos |
| Wither por perto | céu e neblina escurecem e ficam avermelhados |

- **Escondida:** perto do fundo do mundo a neblina vai a preto. Nos últimos 32 blocos acima do mínimo (do Y −32 ao −64) o brilho dela é multiplicado por `((Y − mínimo) / 32)²`. Não vale em mundo plano.
- Ao olhar para o Sol na hora do nascer ou do pôr, a neblina fica alaranjada.
- Chuva fecha a neblina, e o efeito enfraquece embaixo de um teto.
- Estrelas, Sol, Lua, nuvens, raio, borda do mundo e o brilho do creeper carregado não são cobertos pela neblina.

## 2. O mundo e as dimensões

### 2.1 Medidas

| | Superfície | Nether | End |
|---|---|---|---|
| Fundo e teto de construção | −64 a 320 | 0 a 256 | 0 a 256 |
| Altura gerada | até 256 | até 128 (teto de rocha matriz) | ilhas soltas |
| Nível do mar | água em 62 | lava em 31 | — |
| Escala | 1 | 1 bloco = 8 da Superfície | 1 |
| Céu | sim | não | textura própria |
| Tempo | dia e noite | parado | relógio próprio, só para os clarões |
| Clima | sim | não | não |
| Monstros nascem com | luz de bloco 0, luz total ≤ sorteio 0 a 7 | luz de bloco até 15, luz total ≤ 7 | luz de bloco 0, total ≤ 15 |
| Cama | dorme | explode | explode |
| Âncora de renascimento | explode | funciona | explode |
| Água de balde | sim | evapora | sim |
| Lava | lenta, 4 blocos | rápida, 8 blocos | lenta, 4 blocos |
| Piglins viram zumbi | sim | não | sim |
| Invasão de vila | sim | não | sim |

- **Alturas úteis da Superfície:** rocha matriz completa no −64 e parcial até −60; ardosiabissal abaixo de 0, misturada de 1 a 7; bolsões de ar viram lava de −55 para baixo; cidade ancestral no −51; slimes de caverna abaixo de 40; slimes de pântano de 51 a 69; espectros só atacam quem está acima do nível do mar.
- **Vazio:** dano começa 64 blocos abaixo do fundo (Y −128 na Superfície; −64 no Nether e no End). São 4 de vida a cada meio segundo, ignorando armadura, encantamento, Resistência e modo Criativo. Totem não salva. Itens e outras entidades sem vida somem ali.
- **Teto do Nether:** acima da rocha matriz (Y 128 em diante) dá para andar e construir até 256. Nada nasce sobre rocha matriz, mas cogumelos podem aparecer lá.
- O mundo tem 30 milhões de blocos para cada lado. A **borda** fica em ±29.999.984: parede listrada azul (`#20A0FF`), verde se cresce (`#40FF80`), vermelha se encolhe (`#FF3030`). Quem fica mais de 5 blocos fora dela toma dano crescente. Pérola de Ender e fruta-do-coro atravessam. Aranhas escalam a borda.

### 2.2 Nascimento do mundo

- A semente é um número de 64 bits. Texto vira número pelo mesmo cálculo do `hashCode` do Java (32 bits). Campo vazio sorteia.
- O ponto inicial é procurado em círculos de 0, 512, 1.024, 1.536 e 2.048 blocos do centro, evitando mar, rio e clima extremo; depois refina em 16 círculos de 32 blocos; depois procura chão firme em até 5 chunks.
- Cada jogador novo nasce num ponto sorteado a até 10 blocos dali (regra `respawn_radius`), no bloco sólido mais alto.
- **Baú bônus** (opção ao criar o mundo) aparece perto do nascimento, cercado de tochas.
- Tipos de mundo: padrão, superplano, biomas vastos, amplificado, bioma único e **modo de depuração**, que só aparece segurando Alt e mostra todos os estados de bloco em grade no Y 70, sobre barreiras no Y 60. Detalhes e predefinições do superplano em 13.11.

### 2.3 Regras do jogo

Todas as regras da 26.x e o valor de fábrica:

| Regra | Padrão | O que faz |
|---|---|---|
| `advance_time` | ligada | dia, noite e fases da Lua andam |
| `advance_weather` | ligada | clima muda sozinho |
| `random_tick_speed` | 3 | tiques aleatórios por seção; 0 para tudo |
| `spread_vines` | ligada | trepadeira comum se espalha |
| `max_snow_accumulation_height` | 1 | camadas de neve que se acumulam (0 a 8) |
| `water_source_conversion` | ligada | água forma fonte infinita |
| `lava_source_conversion` | desligada | lava forma fonte infinita |
| `fire_spread_radius_around_player` | 128 | fogo só se espalha perto de jogador; 0 nunca; −1 sempre |
| `block_drops` | ligada | blocos soltam itens |
| `entity_drops` | ligada | bote, carrinho, quadro soltam item |
| `mob_drops` | ligada | criaturas soltam itens e experiência |
| `block_explosion_drop_decay` | ligada | explosão de bloco (cama) perde parte dos itens |
| `mob_explosion_drop_decay` | ligada | explosão de criatura perde parte dos itens |
| `tnt_explosion_drop_decay` | **desligada** | TNT solta **tudo** o que quebra |
| `projectiles_can_break_blocks` | ligada | projétil quebra flor-do-coro, espeleotema, vaso |
| `tnt_explodes` | ligada | TNT explode |
| `mob_griefing` | ligada | criaturas mudam blocos e pegam itens |
| `forgive_dead_players` | ligada | bicho neutro perdoa quando o alvo morre |
| `universal_anger` | desligada | bicho neutro bravo ataca qualquer jogador |
| `max_entity_cramming` | 24 | aperto máximo antes de tomar 6 de dano por meio segundo |
| `raids` | ligada | invasões |
| `fall_damage`, `fire_damage`, `drowning_damage`, `freeze_damage` | ligadas | cada dano do jogador |
| `natural_health_regeneration` | ligada | cura pela fome |
| `keep_inventory` | desligada | não perde itens nem experiência ao morrer |
| `immediate_respawn` | desligada | renasce sem tela de morte |
| `players_sleeping_percentage` | 100 | porcentagem que precisa dormir |
| `respawn_radius` | 10 | raio do nascimento |
| `players_nether_portal_default_delay` | 80 | tiques dentro do portal |
| `players_nether_portal_creative_delay` | 0 | idem no Criativo |
| `allow_entering_nether_using_portals` | ligada | portal leva ao Nether |
| `ender_pearls_vanish_on_death` | ligada | pérola em voo some se o dono morre |
| `locator_bar` | ligada | barra localizadora de jogadores |
| `limited_crafting` | desligada | só faz receita já aprendida |
| `pvp` | ligada | jogador fere jogador |
| `spectators_generate_chunks` | ligada | espectador gera mundo |
| `spawn_mobs` | ligada | nascimento natural de tudo |
| `spawn_monsters` | ligada | nascimento de monstros |
| `spawn_patrols` | ligada | patrulhas |
| `spawn_phantoms` | ligada | espectros |
| `spawn_wandering_traders` | ligada | mercador ambulante |
| `spawn_wardens` | ligada | sentinela |
| `spawner_blocks_work` | ligada | geradores funcionam |
| `global_sound_events` | ligada | sons de wither, dragão e portal ouvidos por todos |
| `max_minecart_speed` | 8 | só com o experimento de carrinhos |
| `command_blocks_work`, `command_block_output`, `send_command_feedback`, `log_admin_commands`, `show_advancement_messages`, `show_death_messages`, `reduced_debug_info`, `elytra_movement_check`, `player_movement_check`, `max_block_modifications` (32.768), `max_command_forks` (65.536), `max_command_sequence_length` (65.536) | — | comandos, mensagens e servidor |

Detalhes que escapam:

- Com `keep_inventory`, a Maldição do Desaparecimento não age, mas efeitos de poção ainda somem.
- Com `block_drops` desligada, o baú solta o conteúdo e não a si mesmo; a caixa de shulker perde tudo; bloco infestado não solta traça.
- Com `mob_griefing` desligada, zumbi não quebra porta, aldeão não planta nem pega comida, creeper não abre buraco, enderman não pega bloco, ovelha come a grama mas não a desgasta, e golem de neve não deixa trilha. Abelha, vórtice, sapo e tartaruga ignoram essa regra.

## 3. Dificuldade e modos

### 3.1 As quatro dificuldades

| | Pacífica | Fácil | Padrão (`normal` nos comandos) | Difícil |
|---|---|---|---|---|
| Dano de criatura | 0 | `min(D; D/2 + 1)` | D | 1,5 × D |
| Fome | não cai e enche sozinha | cai | cai | cai |
| Fome zerada fere até | — | 10 de vida | 1 de vida | **mata** |
| Vida volta | rápido, sozinha | pela fome | pela fome | pela fome |
| Zumbi quebra porta | — | não | não | sim |
| Zumbi chama reforço | — | não | não | sim |
| Aldeão morto por zumbi vira zumbi | — | nunca | 50% | sempre |
| Zumbi já nasce com arma | — | 1% | 1% | 5% |
| Aranha com efeito | — | não | não | até 10% |
| Recarga do esqueleto | — | 3 s | 3 s | 2 s |
| Desvio da flecha do esqueleto | — | 10 | 6 | 2 |
| Veneno da aranha-das-cavernas | — | não | 7 s | 15 s |
| Veneno da abelha | — | não | 10 s | 18 s |
| Efeito Wither da caveira | — | não | 10 s | 40 s |
| Raio espalha fogo | — | não | sim | sim |
| Ondas da invasão | sem invasão | 3 | 5 | 7 |
| Espectros por vez | — | 1 a 2 | 1 a 3 | 1 a 4 |
| Queda aceita ao perseguir | — | 33% da vida + 8 | 33% + 4 | 33% |
| Piglin zumbi no portal, por tique aleatório | — | 1/2000 | 2/2000 | 3/2000 |

- No Pacífico ainda nascem naturalmente: jaguatirica, piglin, shulker, náutilo-zumbi (só em ruínas do mar) e cavalo-zumbi. O dragão existe e empurra. TNT não fere o jogador, mas joga longe. O ejetor não consegue montar o Wither.
- Escondida: criatura que ataca **outra criatura** usa sempre o dano do Padrão.

### 3.2 Dificuldade regional

É um número por chunk que sobe com o tempo. Ele decide armadura, encantamento, tamanho de slime e várias chances. O jogo mostra os dois valores na tela de depuração, e em nenhum outro lugar.

```
se Pacífico: 0
fatorDia   = 0 até o 3º dia; 0,25 depois do 63º dia; senão (tiques totais − 72.000) / 5.760.000
fatorChunk = tempo que jogadores passaram perto do chunk / 3.600.000 tiques (teto 1, que são 50 h)
se Fácil ou Padrão: fatorChunk × 0,75
fatorChunk += min(brilho da Lua × 0,25 ; fatorDia)
se Fácil: fatorChunk × 0,5
RD = 0,75 + fatorDia + fatorChunk
Padrão: RD × 2     Difícil: RD × 3
```

- Faixas: Fácil 0,75 a 1,5; Padrão 1,5 a 4,0; Difícil 2,25 a 6,75.
- **Regional ajustada (CRD):** 0 se RD < 2; 1 se RD > 4; senão `(RD − 2) / 2`. No Fácil é sempre 0; no Difícil é no mínimo 0,125.

| Efeito | Conta |
|---|---|
| Criatura nasce com alguma armadura | 15% × CRD |
| Tem 2, 3 ou 4 peças | Fácil e Padrão 75%, 56%, 42%; Difícil 90%, 81%, 73% |
| Arma na mão vem encantada | 25% × CRD |
| Cada peça de armadura vem encantada | 50% × CRD |
| Nível do encantamento | 5 + sorteio(0 a 17) × CRD |
| Zumbi ou esqueleto pega item do chão | 55% × CRD |
| Zumbi líder (mais vida, mais reforços, quebra porta) | 5% × CRD |
| Zumbi capaz de quebrar porta | 10% × CRD |
| Zumbi enxerga mais longe | se `sorteio(0 a 1,5) × CRD > 1` |
| Aranha com efeito (Difícil) | 10% × CRD |
| Slime grande, médio, pequeno | (33 × (1 + CRD)/2 + 16,5)%; 34%; o resto |
| Raio traz cavalo armadilha | RD% |
| Zumbi em chamas põe fogo em quem bate | 30% × RD, por 2 × RD segundos |
| Fome do cascoso | 7 × RD segundos |
| Espectro nasce | se RD > sorteio(0 a 3) |
| Tamanho da patrulha | RD + 1, para cima |
| Cegueira do ilusionista | se RD > 2 |

### 3.3 Modos

| | Sobrevivência | Criativo | Aventura | Espectador |
|---|---|---|---|---|
| Alcance em blocos | 4,5 | 5 | 4,5 | — |
| Alcance em entidades | 3 | 5 | 3 | clique entra na visão dela |
| Quebrar | com tempo | na hora, menos com espada, tridente, maça e lança | só com item autorizado | não |
| Colocar | sim | sim, sem gastar | só com item autorizado | não |
| Dano | sim | não (vazio e `/kill` sim) | sim | não (vazio sim) |
| Voar | não | dois pulos rápidos | não | sempre, atravessa tudo |

**Criativo, detalhes:**

- Segurando o botão, quebra um bloco a cada 6 tiques; clicando rápido, sem limite.
- Bloco quebrado não solta item, mas o baú solta o conteúdo, e a caixa de shulker e a colmeia com algo dentro caem inteiras. O que quebra "por tabela" (tocha apoiada, explosão) solta normalmente.
- Ferramenta não gasta. Moldura, vaso e suporte de armadura recebem uma cópia. Balde vazio apaga líquido sem encher.
- Item pego com inventário cheio some.
- Voo: 11 blocos/s, 22 correndo; subir e descer a 7,49 blocos/s. Agachar desce, pular sobe, tocar no chão desliga. Entrar em bote ou montar desliga; carrinho e cama não.
- "Pegar bloco" (botão do meio) copia o bloco mirado; com Ctrl copia também o conteúdo. Em criatura, dá o ovo dela.
- Criaturas ignoram o jogador, menos zumbis chamados como reforço, que vêm e não ferem.
- Abas: blocos de construção, coloridos, naturais, funcionais, redstone, barras salvas, busca, ferramentas, combate, comida e bebida, ingredientes, ovos, utilidades de operador (escondida nas opções) e inventário. Shift no botão de apagar limpa tudo.

**Aventura, detalhes:** permite baús, portas, botões, alavancas, trocas, montar, pescar, comer bolo, tocar sino, jogar itens, colocar **nenúfar e ovos de sapo** (falha conhecida), encher caldeirão. Não permite ajustar repetidor e comparador, farinha de osso, tirar casca, caminho, arar, raspar cobre, pintar placa.

**Espectador, detalhes:** não carrega monstros, não segura o nível de nascimento, vê invisíveis como cabeças translúcidas, muda a velocidade com a roda do mouse (até 43,6 blocos/s; 87,1 correndo). Dentro da visão de uma criatura, três têm filtro de imagem: creeper (verde e pixelado), aranha (várias visões borradas) e enderman (cores invertidas). Desde a 26.3 atravessa portais.

**Hardcore (na tela, "Modo Intenso"):** preso no Difícil, uma vida só, corações com desenho próprio. Ao morrer, vira espectador ou volta ao menu.

## 4. O jogador

### 4.1 Corpo e medidas

| Postura | Altura | Largura | Olhos |
|---|---|---|---|
| Em pé | 1,8 | 0,6 | 1,62 |
| Agachado | 1,5 | 0,6 | 1,27 (desce 0,35) |
| Rastejando, nadando ou planando | 0,6 | 0,6 | 0,4 |
| Dormindo | 0,2 | 0,2 | — |

- 20 de vida (10 corações), 20 de fome, saturação inicial 5, ar 300.
- Alcance no modo Sobrevivência: 4,5 blocos para blocos e 3 para entidades. No Criativo: 5 e 5 (a lança mantém o dela).
- Sobe degraus de até 0,6 bloco sem pular.
- Entidades sobrepostas se empurram só na horizontal; por isso dá para empilhar várias no mesmo bloco soltando-as de cima.
- **Escondida:** a postura agachada é forçada quando o vão tem menos de 1,8 bloco, e a rastejante quando tem menos de 1,5. Fechar um alçapão em cima do jogador, ser empurrado por um pistão, sair da água num túnel de um bloco, cair com pérola de Ender num vão baixo, uma árvore crescer em cima dele ou um bote pousar na cabeça fazem rastejar em vez de sufocar.

### 4.2 Movimento no chão

O movimento é aceleração contra atrito, por tique: soma a aceleração na direção pedida, move, e multiplica a velocidade pelo atrito do bloco (0,6 × 0,91 = 0,546 no chão comum; 0,91 no ar).

| Ação | Blocos por segundo |
|---|---|
| Andar | 4,317 |
| Correr | 5,612 (+30%) |
| Correr e pular | 7,127 |
| Correr e pular sob teto de 2 blocos | 9,732 |
| O mesmo sobre gelo | 16 |
| Agachar | 1,295 (30%); na diagonal 1,83 |
| Andar com Velocidade I / II | 5,181 / 6,044 |
| Correr com Velocidade I / II | 6,735 / 7,857 |
| Nadar correndo | 3,918; com Passos Profundos III 5,305 |
| Andar dentro d'água | 1,96; na superfície 2,20 |
| Voar no Criativo | 11; correndo 22; subir e descer 7,49 |
| Voar no Espectador, no máximo da roda do mouse | 43,6; correndo 87,1 |
| Subir escada de mão, trepadeira, andaime | 2,35; descer 3,0 |

- Correr liga com dois toques para a frente ou com a tecla. Não corre com fome 6 ou menos nem com Cegueira. Para ao bater de frente num bloco com ângulo maior que 8°, ao atacar, ao parar de andar.
- **Escondida:** andar na diagonal agachado é mais rápido (1,83 contra 1,295), porque a força para a frente e para o lado só é normalizada acima de 1.
- **Escondida:** correr pulando gasta menos fome por bloco que só correr, porque o gasto de correr só conta com o pé no chão.
- Atrito dos blocos: comum 0,6; bloco de slime 0,8; gelo, gelo compactado, gelo fosco e gelo quebradiço 0,98; gelo azul 0,989. Tijolos de gelo compactado e de neve não escorregam (0,6).

Velocidade a pé conforme o que está embaixo ou em volta (blocos/s):

| Situação | Andando |
|---|---|
| Bloco comum | 4,317 |
| Gelo azul / gelo comum e compactado | 4,376 / 4,157 |
| Bloco de slime | 3,040 |
| Bloco de mel e areia das almas (fator 0,4) | 2,508 |
| Arbusto de bagas doces | 1,568 |
| Teia de aranha | 0,490 |
| Água / lava | 1,960 / 0,784 |
| Neve em pó com congelamento completo | 0,882 |

**Agachar faz mais do que parece:**

- Não deixa cair de bordas mais altas que a altura de degrau (0,6). Se o bloco de baixo for destruído, cai do mesmo jeito.
- Criaturas hostis só notam a 80% da distância normal.
- Não faz som de passo; sensores de sculk e a sentinela não ouvem (mas o sensor sente quem pisa nele).
- O nome sobre a cabeça some atrás de blocos e a mais de 32 blocos; some também da barra localizadora dos outros.
- Em escada de mão ou trepadeira, fica parado; em andaime, desce.
- Usar com a mão ocupada prefere o item da mão ao bloco mirado (pôr funil em baú, por exemplo).
- Não quica no bloco de slime, não acende minério de redstone, não se queima no bloco de magma.
- Afunda mais rápido na água e na lava.
- Continua pisoteando a plantação se cair nela, e pula a mesma altura.

### 4.3 Pulo, queda e gravidade

- Gravidade: a cada tique a velocidade vertical perde 0,08 e depois é multiplicada por 0,98. Velocidade final 3,92 blocos por tique (78,4 blocos/s). Quem cai do teto (320) até a rocha matriz leva uns 8 segundos e bate a 3,71 por tique.
- O pulo começa com 0,42 bloco por tique: sobe 1,2522 bloco. Supersalto soma 0,1 por nível: I sobe 1,836 e II sobe 2,517.
- Correndo, o pulo ganha um empurrão extra de 0,2 na direção do olhar e atravessa 4 blocos; saindo de um corredor de 2 de altura, 5; em gelo com teto, um pouco mais de 9.
- Entre dois pulos seguidos com a tecla presa há 10 tiques de espera no mesmo lugar.
- Sobre mel, o pulo cai para 3/16 de bloco. Dentro de teia ou de bagas doces não se pula.
- Cercas, portões e muros têm 1,5 de altura para a colisão. **Escondida:** um tapete em cima da cerca deixa o jogador passar e as criaturas não.
- Segurar pular ao cair no bloco de slime pula no instante do toque, sem dano.

### 4.4 Água, escadas e voo

- Encostado na água, com a tecla de pular, sobe; perto da borda, o jogo tenta tirar o jogador para o bloco.
- Nadar é correr com a cabeça dentro d'água: corpo de 0,6, passa em vãos de um bloco. Bater em bloco não interrompe, atacar sim. Descer rápido: olhar para baixo, nadar e agachar; subir rápido: olhar para cima, nadar e pular.
- Correnteza empurra o jogador: 1,81 bloco/s a favor e 0,39 contra.
- Coluna de bolhas: areia das almas sobe a 14 blocos/s, bloco de magma desce a 6, e as duas renovam o ar.
- Voo do Criativo: dois toques no pulo. Tocar o chão desliga. Segurar pular e agachar juntos deixa parado na altura. O campo de visão abre 10%. Quem dorme ou monta voando volta a voar ao sair.
- Élitros: abrem com pular no ar; planar a 0° dá 30 blocos/s; mergulhar a 90°, até 78,4; com fogos de artifício, 33,5. Bater na parede dá dano pela velocidade perdida. Detalhes no capítulo 10.

### 4.5 Ar

- 300 tiques (15 s) de fôlego, dez bolhas. Abaixo de −20 começa a afogar: 2 de dano por segundo.
- Fora d'água, volta 4 de ar por tique: uma bolha a cada 4 tiques.
- Respiração: chance de não gastar ar em cada tique = nível ÷ (nível + 1). Casco de tartaruga dá 10 segundos a mais.
- O estalo das bolhas fica mais agudo conforme o ar acaba.
- **Escondida:** porta, andaime, placa, escada de mão ou qualquer bloco sem água inteiro serve de bolsão de ar.

### 4.6 Quebrar blocos

Tempo base = dureza × 1,5 segundo se a ferramenta colhe o bloco, ou × 5 se não colhe.

Conta por tique: dano = velocidade ÷ dureza ÷ (30 se colhe, 100 se não colhe). Quando a soma chega a 1, o bloco quebra.

| Material | Velocidade |
|---|---|
| Mão | 1 |
| Madeira | 2 |
| Pedra | 4 |
| Cobre | 5 |
| Ferro | 6 |
| Diamante | 8 |
| Netherita | 9 |
| Ouro | 12 |
| Tesoura | 15 em folhas e teia, 5 em lã, 2 no resto dela |
| Espada | 1,5; teia 15; bambu quebra na hora |

Modificadores, na ordem:

1. Eficiência soma nível² + 1 (só se a ferramenta é a certa).
2. Pressa ou Proteção do Mar (o maior): × (1 + 0,2 × nível).
3. Exaustão: × 0,3 por nível (0,3; 0,09; 0,0027; 0,00081).
4. Cabeça na água sem Afinidade Aquática: ÷ 5.
5. Pés fora do chão: ÷ 5. **Escondida:** boiando na água as duas valem juntas, 25 vezes mais lento.

- Se o dano de um tique passa de 1, o bloco quebra na hora e não há espera. Senão, há 6 tiques de intervalo até começar o próximo.
- Exemplo clássico: diamante com Eficiência V e Pressa II quebra pedra na hora (34 × 1,4 = 47,6, maior que 1,5 × 30).
- Trocar o alvo ou soltar o botão zera o progresso. As rachaduras têm 10 estágios.
- No Criativo tudo quebra na hora, menos com espada, lança, tridente, maça ou graveto de depuração na mão.
- Quebrar gasta 0,005 de exaustão e 1 de durabilidade (2 se a ferramenta for espada, tridente ou maça).

### 4.7 Dormir

- A cama funciona quando a luz do céu interna é 11 ou menos: do tique 12.523 ao 23.477 com tempo limpo, de 12.002 a 23.998 com chuva e a qualquer hora na tempestade, mesmo em bioma sem chuva.
- Precisa estar a até 3 blocos na horizontal e 2 na vertical, sem monstro num raio de 8 blocos na horizontal e 5 na vertical, e sem obstáculo em cima da cama. No Criativo os monstros não impedem.
- Impedem o sono quase todos os hostis. **Escondida:** slime, cubo de magma, hoglin, ghast, dragão, cavalo-esqueleto, cavalo-zumbi, camelo-cascoso e náutilo-zumbi não impedem; piglin-zumbificado só quando está bravo; enderman impede sempre.
- Adormece em 100 tiques; aí o tempo pula para o amanhecer e a chuva acaba. Plantas, fornalhas e filhotes não avançam.
- Em rede, a regra `players_sleeping_percentage` define quantos precisam dormir.
- Levar dano acorda; veneno, fogo ou fome não deixam dormir.
- Clicar na cama já marca o ponto de renascimento, mesmo de dia.
- Fora da Superfície a cama explode com força 5 e faz fogo: a morte sai como "A programação intencional do jogo" (16.5).
- Cama de palha: uma noite só, não marca renascimento, não explode em outra dimensão (só se desfaz), aldeões a ignoram, não quica e não amortece queda.
- **Escondida:** cair e clicar na cama antes de bater no chão adia o dano da queda até acordar.
- **Escondida:** deitado, nem lava nem água causam dano.
- **Escondida:** três noites sem dormir (72.000 tiques) chamam os espectros; dormir ou morrer zera a conta.
- **Escondida:** gato domado perto da cama pode dar presente ao acordar (capítulo 12).

### 4.8 Morrer e renascer

- Ao morrer, solta todos os itens (menos os de Maldição do Desaparecimento) e 7 × nível de experiência, até 100. Os itens duram 5 minutos com o chunk carregado.
- A tela fica avermelhada, a câmera tomba e aparece a mensagem com a causa e a pontuação. No Modo Intenso só resta assistir.
- `keep_inventory` mantém itens e experiência. `immediate_respawn` pula a tela.
- O renascimento na cama tenta primeiro os dois lados da cabeceira (o lado para onde o jogador olhava ao marcar), depois dá a volta nos 10 blocos vizinhos, e por fim em cima da cama. Se tudo estiver tampado, o ponto é perdido e volta ao nascimento do mundo.
- Âncora de renascimento: serve só no Nether, aceita 4 cargas de pedra-luminosa, brilha 3, 7, 11 e 15, gasta uma carga por renascimento. Fora do Nether explode com força 5. Um ejetor também carrega.
- Nascimento do mundo: ver 2.2. O jogador nasce num bloco sólido ao acaso perto do ponto (regra `respawn_radius`, 10). No modo Aventura, exatamente no ponto.
- **Escondida:** a bússola de retomada aponta o lugar da última morte, na mesma dimensão.
- **Escondida:** o Totem da Imortalidade na mão segura a morte: vida 1, tira todos os efeitos, Regeneração II por 45 s, Resistência ao Fogo por 40 s e Absorção II por 5 s. Não salva do vazio. Criaturas que seguram um totem também se salvam.

### 4.9 Inventário

- 27 espaços, 9 da barra, 4 de armadura, 1 da mão secundária e uma grade de fabricação 2×2.
- Pilha de 64 para a maioria; 16 para pérolas de Ender, ovos, bolas de neve, placas, estandartes, baldes vazios, frascos de mel, suportes de armadura e almofadas; 1 para ferramentas, armaduras, poções, camas, baldes cheios e discos.
- Clique esquerdo pega a pilha, direito pega metade (a maior); direito com pilha na mão põe um por vez; arrastar divide igualmente; arrastar com o direito põe um em cada; clique duplo junta tudo daquele item; Shift manda para o outro lado; Shift com clique duplo manda todos do mesmo tipo; número troca com a barra; F troca com a mão secundária; Q solta um; Ctrl+Q solta a pilha.
- Trouxa: guarda até uma pilha somada (cada item pesa 1/64, 1/16 ou inteiro conforme a pilha dele).
- Item caído: some em 6.000 tiques (5 min) com o chunk carregado, junta-se a iguais num raio de meio bloco, só pode ser pego depois de 10 tiques (40 se foi jogado por alguém), flutua na água e queima no fogo e na lava — menos os de netherita. Estrela do Nether não é destruída por explosão.
- **Escondida:** o monte caído mostra o tamanho pela quantidade de cópias desenhadas: 1 item, uma; 2 a 16, duas; 17 a 32, três; 33 a 48, quatro; 49 ou mais, cinco. Sobe, desce e gira sem parar, e deixa de ser desenhado a uns 16 blocos.
- Livro de receitas mostra tudo o que já foi desbloqueado; a regra `limited_crafting` exige o desbloqueio.

### 4.10 Experiência

Pontos para subir do nível N ao seguinte:

- 0 a 15: 2N + 7
- 16 a 30: 5N − 38
- 31 em diante: 9N − 158

Total: 352 no nível 16, 1.395 no 30, 5.345 no 50.

- Orbes valem 1, 3, 7, 17, 37, 73, 149, 307, 617, 1.237 ou 2.477; o jogo usa sempre as maiores que couberem e são 11 desenhos.
- São puxadas a partir de 7,25 blocos e entram uma a cada 2 tiques. Somem em 5 minutos. Fogo, lava, cacto e explosão as destroem; elas acionam placas de pressão e fios de armadilha.
- Criatura só solta experiência se morrer até 5 segundos (100 tiques) depois de um golpe de jogador ou de lobo domado.
- Remendo usa a orbe antes da barra: 1 ponto conserta 2 de durabilidade.

| Origem | Pontos |
|---|---|
| Animais e criaturas passivas | 1–3 |
| Maioria dos hostis | 5, mais 1–3 por peça de equipamento que tinha ao nascer |
| Blaze, guardião, guardião-mestre, invocador, vórtice | 10 |
| Filhotes de zumbi | 12 |
| Devastador e piglin bárbaro | 20 |
| Coração de rangente natural | 20–24 |
| Wither | 50 |
| Dragão de Ender | 12.000 na primeira vez, 500 depois |
| Gerador de criaturas | 15–43 |
| Carvão / redstone / lápis e quartzo / diamante e esmeralda / ouro do Nether | 0–2 / 1–5 / 2–5 / 3–7 / 0–1 |
| Sculk / sensor, emissor e catalisador | 1 / 5 |
| Reproduzir animais | 1–7 |
| Pescar | 1–6 |
| Trocar com aldeão | 3–6 (8–11 quando a troca sobe o nível dele) |
| Frasco d'Encantamento | 3–11 |
| Fundir (por item) | detritos 2; ouro e cacto 1; ferro e cobre 0,7; comida 0,35; tronco 0,15; pedra, areia, ferramentas 0,1 |
| Rebolo | devolve parte do custo do encantamento |

- **Escondida:** a experiência da fornalha fica guardada nela; sai toda ao tirar um item pela tela ou quebrar o bloco, mesmo que um funil tenha tirado os outros.
- Conquistas de desafio dão de 40 a 1.000 pontos.

### 4.11 Atributos

Todo ser vivo tem estes números; itens, encantamentos e efeitos somam ou multiplicam. Ordem: primeiro as somas, depois a multiplicação sobre a base (somadas entre si), por fim as multiplicações totais (uma de cada vez).

| Atributo | Padrão | Limites | Para que serve |
|---|---|---|---|
| `max_health` | 20 | 1–1.024 | vida máxima |
| `max_absorption` | 0 | 0–2.048 | corações dourados |
| `armor` | 0 | 0–30 | armadura |
| `armor_toughness` | 0 | 0–20 | dureza da armadura |
| `attack_damage` | 2 (jogador 1) | 0–2.048 | dano corpo a corpo |
| `attack_speed` | 4 | 0–1.024 | golpes cheios por segundo |
| `attack_knockback` | 0 | 0–5 | empurrão extra |
| `knockback_resistance` | 0 | −2 a 1 | resistência ao empurrão |
| `explosion_knockback_resistance` | 0 | 0–1 | idem, em explosões |
| `movement_speed` | 0,7 (jogador 0,1) | 0–1.024 | velocidade |
| `movement_efficiency` | 0 | 0–1 | ignora areia das almas e mel |
| `water_movement_efficiency` | 0 | 0–1 | Passos Profundos |
| `sneaking_speed` | 0,3 | 0–1 | fração ao agachar ou rastejar |
| `flying_speed` | 0,4 | 0–1.024 | criaturas voadoras |
| `jump_strength` | 0,42 | 0–32 | impulso do pulo |
| `gravity` | 0,08 | −1 a 1 | gravidade por tique |
| `step_height` | 0,6 | 0–10 | degrau sem pular |
| `safe_fall_distance` | 3 | −1.024 a 1.024 | queda sem dano |
| `fall_damage_multiplier` | 1 | 0–100 | dano de queda |
| `block_interaction_range` | 4,5 | 0–64 | alcance de blocos |
| `entity_interaction_range` | 3 | 0–64 | alcance de entidades |
| `block_break_speed` | 1 | 0–1.024 | velocidade de quebra |
| `mining_efficiency` | 0 | 0–1.024 | Eficiência |
| `submerged_mining_speed` | 0,2 | 0–20 | Afinidade Aquática |
| `sweeping_damage_ratio` | 0 | 0–1 | golpe em área |
| `oxygen_bonus` | 0 | 0–1.024 | Respiração |
| `burning_time` | 1 | 0–1.024 | tempo em chamas |
| `luck` | 0 | −1.024 a 1.024 | sorte no saque |
| `scale` | 1 | 0,0625–16 | tamanho |
| `follow_range` | 32 (criaturas 16) | 0–2.048 | distância em que persegue |
| `tempt_range` | 10 | 0–2.048 | distância em que a comida atrai |
| `spawn_reinforcements` | 0 | 0–1 | reforço dos zumbis |
| `camera_distance` | 4 | 0–32 | câmera em terceira pessoa (8 no ghast, 16 no dragão) |
| `air_drag_modifier` | 1 | 0–2.048 | resistência do ar |
| `friction_modifier` | 1 | 0–2.048 | atrito no chão |
| `bounciness` | 0 | 0–1 | quanto quica ao cair |
| `name_tag_distance` | 64 | 0–512 | até onde se lê o nome |
| `below_name_distance` | 10 | 0–512 | placar embaixo do nome |
| `waypoint_transmit_range` / `waypoint_receive_range` | 0 (jogador 60 milhões) | 0–60 milhões | barra localizadora |

## 5. Fome, vida e dano

### 5.1 Fome, saturação e exaustão

Três números escondidos trabalham atrás da barra de fome:

- **Fome** (0 a 20): o que aparece na tela.
- **Saturação** (0 até o valor atual da fome): reserva invisível, gasta antes da fome. Quando zera, a barra começa a tremer.
- **Exaustão** (0 a 4): cada ação soma um pouco; ao chegar a 4, desconta 4 e tira 1 de saturação (ou 1 de fome se não houver saturação).

| Ação | Exaustão |
|---|---|
| Correr | 0,1 por bloco |
| Nadar | 0,01 por bloco |
| Pular / pular correndo | 0,05 / 0,2 |
| Quebrar bloco | 0,005 |
| Atacar uma entidade | 0,1 |
| Levar dano que a armadura reduz | 0,1 |
| Efeito Fome | 0,005 × nível por tique |
| Regenerar 1 de vida | 6 |
| Investida da lança com Estocada | 4 × nível |
| Andar e agachar | 0 |

O que a fome faz:

| Situação | Efeito |
|---|---|
| Fome 20 com saturação | cura 1 de vida a cada 10 tiques, gastando até 1,5 de saturação por ponto |
| Fome 18 ou mais | cura 1 de vida a cada 80 tiques, custo 6 de exaustão |
| Fome 6 ou menos | não corre |
| Fome 0 | perde 1 de vida a cada 80 tiques: para em 10 no Fácil, em 1 no Padrão, mata no Difícil |
| Dificuldade Pacífica | a fome não cai e a vida volta 1 a cada 20 tiques |

- **Escondida:** a saturação nunca passa da fome. Comer algo forte com a barra baixa desperdiça a reserva; compensa comer com a barra quase cheia.
- O dano de fome ignora armadura, encantamentos e Resistência.

### 5.2 Comidas

Comer leva 32 tiques (1,6 s); algas secas, 16; frasco de mel, 40. Só dá para comer com a barra cheia: fruta-do-coro, maçãs douradas, frasco de mel, ensopado suspeito, leite e poções. O bolo é um bloco de 7 fatias.

| Comida | Fome | Saturação | Extra |
|---|---|---|---|
| Ensopado de coelho | 10 | 12 | |
| Bife, costeleta assada | 8 | 12,8 | |
| Torta de abóbora | 8 | 4,8 | |
| Cenoura dourada | 6 | 14,4 | |
| Carneiro e salmão assados | 6 | 9,6 | |
| Frango assado, ensopado de cogumelos, sopa de beterraba, ensopado suspeito | 6 | 7,2 | suspeito: efeito da flor |
| Frasco de mel | 6 | 1,2 | tira Veneno |
| Pão, batata assada, bacalhau assado, coelho assado | 5 | 6 | |
| Maçã dourada | 4 | 9,6 | Regeneração II 5 s, Absorção I 2 min |
| Maçã dourada encantada | 4 | 9,6 | Regeneração II 20 s, Absorção IV 2 min, Resistência I e Resistência ao Fogo 5 min |
| Maçã | 4 | 2,4 | |
| Fruta-do-coro | 4 | 2,4 | teleporta |
| Carne podre | 4 | 0,8 | 80%: Fome 30 s |
| Cenoura | 3 | 3,6 | |
| Bife, costeleta e coelho crus | 3 | 1,8 | |
| Olho de aranha | 2 | 3,2 | Veneno 5 s |
| Frango cru | 2 | 1,2 | 30%: Fome 30 s |
| Carneiro cru, fatia de melancia, batata venenosa | 2 | 1,2 | batata: 60%, Veneno 5 s |
| Peixes crus, biscoito, bagas doces, bagas brilhantes, fatia de bolo | 2 | 0,4 | |
| Beterraba | 1 | 1,2 | |
| Batata, algas secas | 1 | 0,6 | |
| Peixe tropical | 1 | 0,2 | |
| Baiacu | 1 | 0,2 | Veneno II 1 min, Fome III e Náusea 15 s |

Flor do ensopado suspeito e o efeito dela (**escondida:** o item não diz qual flor foi usada):

| Flor | Efeito |
|---|---|
| Flor-de-Alho | Resistência ao Fogo 3 s |
| Pequena-Azul, olhoquídea aberta | Cegueira 11 s |
| Orquídea-Azul, dente-de-leão, dente-de-leão dourado | Saturação 0,35 s (enche muito) |
| Olhoquídea fechada | Náusea 7 s |
| Centáurea | Supersalto 5 s |
| Lírio-do-vale | Veneno 11 s |
| Margarida | Regeneração 7 s |
| Papoula, plantocha | Visão Noturna 5 s |
| Tulipas | Fraqueza 7 s |
| Rosa do Wither | Decomposição 7 s |

- **Escondida:** dar uma flor a uma Mooshroom marrom e ordenhá-la com tigela faz o ensopado suspeito daquela flor.
- Fruta-do-coro: tenta 16 vezes um ponto ao acaso até 8 blocos em cada eixo, exige chão sólido, zera a queda e tem 1 s de espera. Funciona como fuga de queda.
- Balde de leite tira todos os efeitos; mel tira só o Veneno.

### 5.3 Vida e invulnerabilidade

- Depois de um dano, a vítima fica 10 tiques protegida. **Escondida:** se nesse tempo vier um golpe mais forte, passa só a diferença; golpes iguais ou menores são ignorados e nem gastam a arma.
- O coração branco mostra o que acabou de ser perdido; a tela inclina para o lado de quem bateu. Sem agressor, repete o último lado.
- O dano de origem viva muda com a dificuldade (tabela em 3.1).
- Ordem das reduções: escudo → armadura → Resistência → encantamentos de proteção → Absorção → vida.

### 5.4 Armadura

Redução = mínimo entre 20 e o maior de (armadura ÷ 5) e (armadura − 4 × dano ÷ (dureza + 8)), tudo dividido por 25. Ou seja: 4% por ponto, caindo conforme o golpe é mais forte, nunca abaixo de um quinto, no máximo 80%.

| Conjunto | Armadura (capacete, peitoral, calças, botas) | Dureza | Durabilidade (mesma ordem) | Encantabilidade |
|---|---|---|---|---|
| Couro | 1, 3, 2, 1 = 7 | 0 | 55, 80, 75, 65 | 15 |
| Cobre | 2, 4, 3, 1 = 10 | 0 | 121, 176, 165, 143 | 8 |
| Ouro | 2, 5, 3, 1 = 11 | 0 | 77, 112, 105, 91 | 25 |
| Malha | 2, 5, 4, 1 = 12 | 0 | 165, 240, 225, 195 | 12 |
| Ferro | 2, 6, 5, 2 = 15 | 0 | 165, 240, 225, 195 | 9 |
| Diamante | 3, 8, 6, 3 = 20 | 2 por peça | 363, 528, 495, 429 | 10 |
| Netherita | 3, 8, 6, 3 = 20 | 3 por peça | 407, 592, 555, 481 | 15 |
| Casco de Tartaruga | 2 | 0 | 275 | 9 |

- Netherita dá 10% de resistência a empurrão por peça.
- Cada golpe que a armadura reduz gasta de cada peça 1 de durabilidade por 4 de dano (no mínimo 1). A de netherita não gasta com fogo e lava.
- Proteções somam pontos (Proteção 1 por nível; contra Fogo, Explosões e Projéteis 2 por nível; Peso-Pena 3 por nível) até 20; cada ponto corta 4% do que passou da armadura.
- **Escondida:** duas peças com Proteção contra Explosões IV dão 100% de resistência ao empurrão de explosões.
- **Escondida:** qualquer peça de couro impede o congelamento; botas de couro andam sobre neve em pó; qualquer peça de ouro acalma piglins comuns; capacete de abóbora esculpida engana o enderman (o rangente não); cabeça de esqueleto, creeper ou zumbi faz o mesmo tipo notar você só na metade da distância; cabeça de piglin toca com redstone.
- **Escondida:** capacete corta 25% do dano de bloco que cai na cabeça (bigorna, espeleotema), mas gasta o dobro.
- Criatura com armadura não gasta a dela, exceto capacete de morto-vivo no sol.
- Ejetor veste quem estiver na frente.

### 5.5 Tipos de dano

São 51 tipos oficiais. O que cada um ignora:

| Tipo de dano | Armadura | Escudo | Proteção | Resistência |
|---|---|---|---|---|
| Golpe de criatura ou jogador, flecha, tridente, projétil, bola de fogo, explosão, espinhos, ferrão | reduz | bloqueia | reduz | reduz |
| Lava, fogo, bloco de magma, fogueira, cacto, arbusto de bagas, raio, bigorna, espeleotema que cai | reduz | ignora | reduz | reduz |
| Em chamas, sufocamento, aperto, afogamento, queda, pérola de Ender, estalagmite, congelamento, bater voando, magia, decomposição, bafo do dragão, borda do mundo | ignora | ignora | reduz | reduz |
| Estrondo sônico da sentinela | ignora | ignora | ignora | reduz |
| Fome | ignora | ignora | não atua | não atua |
| Vazio e `/kill` | ignora | ignora | ignora | ignora |

Valores:

| Fonte | Dano |
|---|---|
| Queda | blocos caídos − 3, arredondado para baixo |
| Estalagmite | 2 × queda − 1, arredondado para baixo |
| Afogar | 2 por segundo |
| Fogo / fogo das almas | 1 / 2 a cada 10 tiques |
| Em chamas | 1 por segundo |
| Lava | 4 a cada 10 tiques, e mais 15 s em chamas |
| Bloco de magma | 1 a cada 10 tiques |
| Fogueira / das almas | 1 / 2 a cada 10 tiques |
| Cacto, bagas doces, sufocar | 1 a cada 10 tiques (sufocar: a cada tique, freado pela invulnerabilidade) |
| Congelar | 1 a cada 40 tiques após 140; efeito Congelamento 1,5; 5× em blaze, cubo de magma e marchador |
| Raio | 5 |
| Pérola de Ender | 5 |
| Mais de 24 criaturas no mesmo bloco | 6, com 25% de chance por tique |
| Vazio | 4 a cada 10 tiques, a partir de 64 blocos abaixo do fundo (Y −128 na Superfície, −64 no Nether e no End); nem totem nem modo Criativo salvam |
| Bigorna caindo | 2 por bloco depois do primeiro, até 40 |
| Espeleotema caindo | 6 por bloco depois do primeiro, até 40 |
| Fogos com estrela | (5 + 2 por estrela) no centro, caindo com a distância até o raio de 5 |
| Borda do mundo | 0,2 por bloco depois de 5 blocos além dela |

### 5.6 O que amortece queda

| Bloco ou situação | Efeito |
|---|---|
| Água, teia, neve em pó, bagas doces, escada de mão, trepadeira, andaime agachado | zera |
| Bloco de slime | zera e quica (agachado, não quica) |
| Fardo de feno, bloco de mel | sobra 20% |
| Cama e políporo | conta metade da altura; a cama devolve 75% da velocidade |
| Lava | corta a distância pela metade a cada tique |
| Pérola de Ender, fruta-do-coro, carga de vento, montar em algo, golpe esmagador da maça | zera a contagem |
| Élitros descendo devagar (menos de 0,5 por tique) | volta a contagem para 1 |
| Queda Lenta | nunca machuca |
| Supersalto | 1 bloco a mais por nível |
| Lombo de cavalo e camelo | aguenta 6 blocos e leva metade |

- Imunes a queda: blaze, vórtice, dragão, ghast, ghast feliz, cubo de magma, espectro, shulker, obsessor, Wither, sereno, morcego, abelha, gato, galinha, golem de cobre, golem de ferro, golem de neve, jaguatirica e papagaio. Cabra leva 10 a menos, sapo 5 a menos, raposa só depois de 5 blocos.
- Bote: não acumula queda na água; ao bater no chão de muito alto quebra.

## 6. Combate

### 6.1 Golpe corpo a corpo

Conta do dano, nesta ordem:

1. Base: 1 + arma + 3 por nível de Força − 4 por nível de Fraqueza.
2. Recarga: base × (0,2 + 0,8 × p²), encantamento × p, onde p = (tiques desde o último golpe + 0,5) ÷ (20 ÷ velocidade), de 0 a 1.
3. Crítico: base × 1,5.
4. Soma o encantamento e, na maça, o bônus da queda.

| Arma | Dano (madeira, ouro, pedra, cobre, ferro, diamante, netherita) | Velocidade |
|---|---|---|
| Espada | 4, 4, 5, 5, 6, 7, 8 | 1,6 |
| Machado | 7, 7, 9, 9, 9, 9, 10 | 0,8; 1; 0,8; 0,8; 0,9; 1; 1 |
| Picareta | 2, 2, 3, 3, 4, 5, 6 | 1,2 |
| Pá | 2,5; 2,5; 3,5; 3,5; 4,5; 5,5; 6,5 | 1 |
| Enxada | 1 em todas | 1; 1; 2; 2; 3; 4; 4 |
| Lança | 1, 1, 2, 2, 3, 4, 5 | 1,54; 1,05; 1,33; 1,18; 1,05; 0,95; 0,87 |
| Tridente | 9 | 1,1 |
| Maça | 6 | 0,6 |
| Mão ou outro item | 1 | 4 |

- Trocar de item na barra zera a recarga. Pressa aumenta a velocidade 10% por nível; Exaustão tira 10%.
- O golpe gasta 1 de durabilidade na espada, tridente, lança e maça, e 2 nas ferramentas usadas como arma.
- Bater no ar também zera a recarga.

### 6.2 Golpes especiais

Pedem recarga acima de 84,8%, exceto os da maça e a quebra de escudo.

- **Crítico (150%):** caindo, fora da água, sem escada, sem montaria, sem correr, sem Cegueira, Queda Lenta ou Levitação. O dragão é imune.
- **Empurrão de corrida:** correndo, soma um nível de empurrão e para a corrida. Tem prioridade sobre o crítico. **Escondida:** se continuar segurando a tecla de correr, os golpes seguintes podem ser críticos.
- **Golpe em área (espada):** parado ou andando, no chão. Atinge quem estiver a 1 bloco na horizontal e 0,25 na vertical do alvo, até 3 blocos de você: 1 de dano, ou 1 + a fração do Alcance (50%, 67%, 75%).
- **Quebra de escudo (machado, sentinela):** desliga todos os escudos do alvo por 5 segundos.
- **Esmagamento (maça):** caindo 1,5 bloco ou mais: +4 por bloco nos 3 primeiros, +2 nos 5 seguintes, +1 depois; Densidade soma 0,5 por nível por bloco. Empurra tudo em 2,5 blocos e zera a queda. Não tem teto. Não funciona com élitros abertos nem com Queda Lenta. **Escondida:** descer com élitros e fechá-los antes de bater conta a altura toda.
- **Lança:** alcance de 2 a 4,5 blocos, atravessa vários alvos, folhagens e teias, não dá crítico. A estocada só sai com a recarga cheia. A investida (segurar usar) causa ⌊multiplicador × velocidade relativa em blocos/s⌋, com pelo menos 4,6 blocos/s para ferir e 5,1 para empurrar.

| Lança | Multiplicador | Preparo | Duração | Derruba da montaria a partir de |
|---|---|---|---|---|
| Madeira | 0,7 | 0,75 s | 15 s | 14 blocos/s |
| Ouro | 0,7 | 0,7 s | 13,75 s | 13 |
| Pedra | 0,82 | 0,7 s | 13,75 s | 13 |
| Cobre | 0,82 | 0,65 s | 12,5 s | 12 |
| Ferro | 0,95 | 0,6 s | 11,25 s | 11 |
| Diamante | 1,075 | 0,5 s | 10 s | 10 |
| Netherita | 1,2 | 0,4 s | 8,75 s | 9 |

A investida tem três fases: firme (fere, empurra e derruba), cansada (fere e empurra), baixa (só fere).

### 6.3 Empurrão

- Força base 0,4 na horizontal; quem está no chão sobe até 0,4 por tique; quem está no ar não sobe mais.
- A velocidade anterior da vítima cai pela metade antes de somar o empurrão.
- Multiplica por (1 − resistência a empurrão). Quem está em bote, carrinho ou montaria não é empurrado.
- Golpe que causa 0 de dano (por Fraqueza) não empurra. Neve e ovo empurram criaturas mesmo sem dano; a bola de neve empurra também jogadores.
- **Escondida:** o golpe de corrida é o único que move suporte de armaduras e bote.

### 6.4 Escudo

- Leva 5 tiques para valer. Cobre meio círculo na horizontal para onde você olha; a inclinação da cabeça não importa.
- Bloqueia 100% de golpes, flechas, tridentes, bolas de fogo, explosões e ferrões. Não bloqueia: flecha com Perfuração, raio, poções, presas do invocador, estrondo sônico, queda, magia do guardião.
- Golpe de 3 ou mais gasta 1 + o dano (arredondado para baixo) da durabilidade, que é 336.
- Anda na velocidade de agachado enquanto defende.
- Flecha bloqueada ricocheteia e pode acertar outro.
- Bloquear o devastador pode atordoá-lo por 2 segundos, e depois ele ruge.
- **Escondida:** quem perde o escudo para um machado fica 10 tiques imune a empurrão.
- **Escondida:** com o escudo na outra mão e agachado, a enxada, a pá e o machado agem no bloco em vez de levantar o escudo.

### 6.5 Arco, besta e projéteis

- Flecha: dano = ⌈2 × velocidade⌉; crítica soma um inteiro ao acaso de 0 até metade do dano + 1. Arco cheio 6 a 11, besta 7 a 11 (o erro de mira muda um pouco a velocidade).
- Força do arco com t segundos puxando: (t² + 2t) ÷ 3, no máximo 1; velocidade = 3 × força. Abaixo de 0,1 não atira.
- Arco: 1 s para o tiro crítico. Força N soma 0,5 × N + 0,5 ao multiplicador 2.
- Besta: 1,25 s (menos 0,25 s por nível de Carga Rápida), velocidade 3,15; atira também fogos de artifício (5 + 2 por estrela; sem estrela, nenhum dano) e gasta 3 com eles. Vão em linha reta a 32 blocos por segundo e estouram no que tocarem. Alcance: 32 a 50 blocos com 1 pólvora, 48 a 66 com 2, 64 a 82 com 3.
- Flecha perde 1% de velocidade por tique no ar e 40% na água, e 0,05 de gravidade.
- Erro de mira: 1 para o jogador; esqueletos 10 no Fácil, 6 no Padrão, 2 no Difícil; ejetor 6.
- Movimento do atirador se soma ao projétil.
- Flecha presa dura 1 minuto; a de criatura ou de Infinidade não volta para o inventário.
- Flecha acende dinamite, fogueira e vela se estiver em chamas; quebra vaso decorado e flor-do-coro; aperta botão e placa de madeira e fio de armadilha.
- Flecha espectral faz brilhar por 10 s. Flecha com efeito dura 1/8 do tempo da poção.
- Tridente arremessado: 8 de dano, segura 0,5 s, não freia na água. Um só alvo por arremesso.
- **Escondida:** ordem da munição: mão secundária, item na mão, barra da esquerda para a direita, depois a mochila.
- **Escondida:** flecha atravessando lava pega fogo.
- Imunes a flecha: enderman (menos montado), vórtice (devolve), Wither com metade da vida, shulker fechado, sereno com item, dragão pousado.

| Projétil | Velocidade | Gravidade | Arrasto | Efeito |
|---|---|---|---|---|
| Flecha | 3 | 0,05 | 0,99 | acima |
| Tridente | 2,5 | 0,05 | 0,99 (também na água) | 8 |
| Bola de neve, ovo, pérola de Ender | 1,5 | 0,03 | 0,99 | neve: 3 em blaze; ovo: 1/8 de nascer pintinho (1/32 de quatro) |
| Poção arremessável | 0,5 | 0,05 | 0,99 | raio 4 |
| Frasco d'Encantamento | 0,7 | 0,07 | 0,99 | 3–11 de experiência |
| Projétil de Vento | 1,5 | 0 | 1 | 1 de dano no impacto, empurra, explosão que não quebra bloco |
| Bola de gelo | 1,5 | 0,03 | 0,99 | ⌈1,3 × velocidade por tique⌉, em geral 2 ou 3 |

Cadência e dano das criaturas de longe:

| Criatura | Fácil / Normal / Difícil | Intervalo |
|---|---|---|
| Esqueleto | 2–4 / 3–5 / 4–8 | 3 s; 2 s no Difícil |
| Errante | 3–5 + Lentidão 30 s | igual |
| Pantanoso | 2–4 / 3–5 / 4–8 + Veneno 4 s | 4,5 s; 3,5 s |
| Ressecado | flecha de Fraqueza | 4,5 s; 3,5 s |
| Saqueador | 2–3 / 3–5 / 5–7 | 3 s |
| Piglin | 2–5 / 2–5 / 3–5 | 2 s |
| Afogado (tridente) | 5 / 8 / 12 | 1,5 s |
| Gélido (bola de gelo) | conforme a velocidade, congela | 3,5 / 1,5 / 1 s |
| Blaze | 5 + 5 s em chamas | três bolas a cada 0,3 s, depois 5 s |
| Ghast | impacto 4 / 6 / 9; explosão até 9 / 17 / 25 | 3 s |
| Guardião / Mestre | 4 / 6 / 9 e 5 / 8 / 12 | carga 4 s / 3 s |
| Shulker | 3 / 4 / 6 + Levitação 10 s | 1 a 5,5 s |
| Bruxa | poções | 3 s |
| Sentinela | 6 / 10 / 15 | 5 s |
| Vórtice | 1 / 1 / 1,5 + vento | — |
| Crânio do Wither | 5 / 8 / 12 + Decomposição II | — |
| Lhama | 1 / 1 / 1,5 | 2 s |

## 7. Efeitos, poções e encantamentos

### 7.1 Regras gerais dos efeitos

- São 41 efeitos. Cada um tem nível de 1 a 256 (o jogo guarda de 0 a 255) e duração em tiques.
- Efeito novo mais forte cobre o mais fraco. **Escondida:** o mais fraco continua contando por baixo e volta quando o forte acaba, se ainda tiver tempo.
- Efeito de mesmo nível só troca a duração se a nova for maior. Beber poção mais fraca não rebaixa a que está ativa.
- Efeitos de Sinalizador e Conduto são "de ambiente": partículas mais transparentes e borda azul no ícone.
- No canto superior direito, os positivos ficam na fileira de cima; os negativos e neutros, na de baixo. O ícone pisca nos últimos 10 s.
- Balde de Leite tira todos. Totem da Imortalidade tira todos antes de dar os dele. Garrafa de Mel tira só Veneno.
- Dano de efeito é mágico: ignora armadura, mas os encantamentos de proteção reduzem.
- **Escondida:** as partículas de quem tem vários efeitos se alternam, uma cor por efeito; já a cor da poção é a média das cores.

### 7.2 Os 41 efeitos

| Efeito | O que faz por nível | De onde vem |
|---|---|---|
| Velocidade | +20% de velocidade | poção, sinalizador |
| Lentidão | −15% de velocidade | poção, flecha do Errante, Ruína dos Artrópodes |
| Pressa | +20% de mineração, +10% de velocidade de ataque | sinalizador |
| Exaustão | mineração cai para 30%, 9%, 2,7% e 0,81% (nível I a IV), −10% de velocidade de ataque | Guardião-Mestre (nível III por 5 min) |
| Força | +3 de dano corpo a corpo | poção, sinalizador |
| Fraqueza | −4 de dano corpo a corpo; golpe que chega a 0 nem empurra | poção, flecha do Ressecado |
| Vida Instantânea | cura 2 × 2^nível (4, 8, 16…); fere mortos-vivos com 3 × 2^nível | poção |
| Dano Instantâneo | fere 3 × 2^nível (6, 12…); cura mortos-vivos | poção |
| Supersalto | +0,1 bloco por tique no pulo (1,83 bloco no I, 2,51 no II); desconta 1 bloco de queda | poção, sinalizador |
| Náusea | a tela ondula | baiacu, gás do Enxofre Potente |
| Regeneração | 1 de vida a cada 50 ÷ 2^(nível − 1) tiques (50, 25, 12, 6, 3, 1) | poção, sinalizador, Maçã Dourada, totem |
| Resistência | −20% do dano; no V é imunidade, menos vazio, fome e `/kill` | sinalizador, Mestre-Tartaruga |
| Resistência ao Fogo | imune a fogo, lava, magma; dentro da lava enxerga-se melhor | poção, totem, Maçã Dourada Encantada |
| Respiração Aquática | o ar não acaba | poção, Casco de Tartaruga (10 s) |
| Invisibilidade | some o corpo; não some armadura, item na mão, flechas espetadas, sela, olhos de aranha e de Enderman | poção |
| Cegueira | névoa preta a poucos blocos; proíbe correr e golpe crítico | ensopado, Ilusionista |
| Escuridão | névoa a uns 14 blocos, pulsando a cada poucos segundos | Emissor de Sculk (13 s, 40 blocos), Sentinela (13 s, 20 blocos, a cada 6 s) |
| Visão Noturna | tudo claro; pisca quando faltam 10 s | poção |
| Fome | +0,005 de exaustão por tique | Carne Podre, frango cru, Cascoso |
| Saturação | +1 de fome e +2 de saturação por tique | ensopado de dente-de-leão ou Orquídea-Azul |
| Veneno | 1 de dano a cada 25 ÷ 2^(nível − 1) tiques (25, 12, 6, 3, 1); para em 1 de vida | aranha-das-cavernas, abelha, Pantanoso, poção |
| Decomposição | 1 de dano a cada 40 ÷ 2^(nível − 1) tiques (40, 20, 10, 5, 2, 1); mata; corações pretos | Wither, Esqueleto-Wither, Rosa do Wither |
| Vida Extra | +4 de vida máxima, que chega vazia | só por comando |
| Absorção | +4 de vida amarela, que não se recupera | Maçã Dourada, totem |
| Brilho | contorno visto através das paredes, na cor do time | Flecha Espectral (10 s), sino em ilagres e bruxas (3 s, 32 blocos) |
| Levitação | sobe 0,9 bloco/s por nível | projétil do Shulker (10 s) |
| Queda Lenta | cai no máximo a 9,8 blocos/s, sem dano; impede crítico e pancada da maça; planar dura o dobro | poção |
| Sorte / Má Sorte | ±1 no atributo de sorte; só a pesca usa | poção só no Criativo |
| Proteção do Mar | respirar, ver e minerar debaixo d’água (como Pressa) | Conduto |
| Dádiva Marinha | nada a 9,8 blocos/s | golfinho por perto enquanto se nada correndo |
| Respiração do Náutilo | congela a barra de ar | montar um Náutilo |
| Congelamento | igual a estar em Neve em Pó: 140 tiques para gelar, depois 1,5 de dano a cada 40 (7,5 em Blaze, Cubo de Magma e Marchador); qualquer peça de couro ou estar em chamas anula | poção, gélido |
| Mau Presságio | vira Presságio de Invasão na vila ou de Desafio na câmara | Frasco Sombrio (100 min) |
| Presságio de Invasão | 30 s depois começa a invasão | entrar na vila com Mau Presságio |
| Presságio de Desafio | 15 min por nível; geradores de desafio ficam sombrios | ver um gerador com Mau Presságio |
| Herói da Vila | 30% de desconto, +6,25% por nível; aldeões jogam presentes | vencer invasão (40 min) |
| Infestação | 10% de chance de soltar 1 a 2 traças ao levar dano | poção |
| Pegajosidade | ao morrer, nascem 2 slimes médios | poção |
| Tecelagem | anda na teia a 50% em vez de 25%; ao morrer, espalha 2 a 3 teias em 3×3×3 | poção |
| Ventania | ao morrer, solta uma rajada como a do Projétil de Vento | poção |

**Escondida:** Invisibilidade corta a distância em que as criaturas percebem a pessoa para 7% sem armadura e 17,5% por peça usada (70% com as quatro). Multiplica com agachar (80%) e com a cabeça da própria criatura (50%), que engana esqueleto, creeper, zumbi e piglin.

### 7.3 Quem é imune

- Mortos-vivos: Veneno, Regeneração e Congelamento. Cura fere e Dano cura.
- Wither: tudo, menos Vida e Dano Instantâneos. Esqueleto-Wither: Decomposição. Ressecado: Fraqueza.
- Aranhas e Náutilo: Veneno. Slime: Pegajosidade. Traça: Infestação. Urso-polar e Golem de Neve: Congelamento.
- Dragão de Ender: todos os efeitos.
- Aranhas e Obsessor já andam livres na teia. Shulker não sai do lugar com Levitação.

### 7.4 Fermentar poções

- Suporte de Poções: 3 frascos, 1 ingrediente, 1 combustível. Cada rodada leva 400 tiques (20 s). Um Pó de Blaze rende 20 rodadas.
- Não há receita dentro do jogo. **Escondida:** funil por cima põe ingrediente; pelo lado, frascos e pó; por baixo, tira os frascos, mesmo no meio do processo entre uma etapa e outra.
- Tirar o ingrediente antes do fim cancela a rodada sem gastar nada além do combustível.
- Emite luz 1. Quebrar solta tudo.

| Passo | Ingrediente | Resultado |
|---|---|---|
| Base | Fungo do Nether + Frasco de Água | Poção Estranha (base de quase todas) |
| Sem uso | Pó de Pedra-Luminosa ou outro ingrediente + Água | Poção Espessa / Comum |
| Mais tempo | Pó de Redstone | × 8/3 (3:00 → 8:00; 1:30 → 4:00; 0:45 → 1:30) |
| Mais força | Pó de Pedra-Luminosa | nível II, metade do tempo |
| Corromper | Olho de Aranha Fermentado | troca o efeito |
| Arremessável | Pólvora | explode em área |
| Prolongada | Bafo do Dragão (na arremessável) | nuvem no chão |

Força e tempo se excluem: uma poção recebe só um dos dois.

| Poção | Ingrediente na Poção Estranha | Tempo | Longa | Forte |
|---|---|---|---|---|
| Agilidade | Açúcar | 3:00 | 8:00 | II, 1:30 |
| Salto | Pé de Coelho | 3:00 | 8:00 | II, 1:30 |
| Força | Pó de Blaze | 3:00 | 8:00 | II, 1:30 |
| Cura | Fatia de Melancia Reluzente | na hora | — | II |
| Regeneração | Lágrima de Ghast | 0:45 | 1:30 | II, 0:22 |
| Veneno | Olho de Aranha | 0:45 | 1:30 | II, 0:21 |
| Resistência ao Fogo | Creme de Magma | 3:00 | 8:00 | — |
| Respiração Aquática | Baiacu | 3:00 | 8:00 | — |
| Visão Noturna | Cenoura Dourada | 3:00 | 8:00 | — |
| Queda Lenta | Membrana de Espectro | 1:30 | 4:00 | — |
| Mestre-Tartaruga | Casco de Tartaruga | 0:20 (Lentidão IV + Resistência III) | 0:40 | Lentidão VI + Resistência IV, 0:20 |
| Ventania | Vara de Vórtice | 3:00 | — | — |
| Tecelagem | Teia de Aranha | 3:00 | — | — |
| Pegajosidade | Bloco de Slime | 3:00 | — | — |
| Infestação | Pedra | 3:00 | — | — |
| Congelamento | Bola de Gelo | 0:45 | 1:30 | — |
| Fraqueza | Olho de Aranha Fermentado (direto na água) | 1:30 | 4:00 | — |
| Invisibilidade | Visão Noturna corrompida | 3:00 | 8:00 | — |
| Lentidão | Agilidade ou Salto corrompidos | 1:30 | 4:00 | IV, 0:20 |
| Dano | Cura ou Veneno corrompidos | na hora | — | II |

### 7.5 Como cada forma age

- **Beber:** 32 tiques; devolve o frasco.
- **Arremessável:** atinge quem está a até 4 blocos. No alvo direto o efeito é cheio; dali até 4 blocos cai em linha reta (no Dano e na Cura cai a força, nos outros cai a duração; menos de 1 s não vale). A Pólvora não reduz o tempo.
- **Prolongada:** nuvem de raio 3 que encolhe até sumir em 30 s; começa a agir depois de 1 s; cada criatura atingida tira 0,5 do raio; a mesma criatura só leva de novo após 1 s. Vale ¼ da duração, ou metade da força no Dano e na Cura.
- **Flecha com Efeito:** 8 flechas em volta de uma Poção Prolongada. Dura ⅛ do tempo. **Escondida:** parada no chão por 30 s, vira flecha comum.
- **Caldeirão:** no Java só aceita água, lava e neve em pó. Poção dentro do caldeirão é da edição Bedrock.
- **Frasco de Água arremessável:** apaga fogo e criatura em chamas, apaga fogueira e vela, dá 1 de dano a Enderman, Blaze e Marchador, reidrata Axolote.
- **Frasco de Água na terra:** Terra, Terra Infértil e Terra Enraizada viram Barro; Ejetor também faz.

### 7.6 Mesa de Encantamentos

- Custa 1, 2 ou 3 níveis e a mesma quantia de Lápis-Lazúli, conforme a linha; o número verde é só o nível **exigido**.
- Até 15 estantes contam. Precisam estar a exatamente 2 blocos num eixo, na altura da mesa ou uma acima, com ar (ou neve fina, grama) entre as duas. Tapete ou tocha no meio bloqueiam.
- Nível exigido, com `e` estantes: base = 1 a 8 + ⌊e ÷ 2⌋ + 0 a `e`.
  - Linha de cima: base ÷ 3, no mínimo 1.
  - Linha do meio: base × 2 ÷ 3 + 1.
  - Linha de baixo: o maior entre base e 2 × `e` (com 15 estantes, sempre 30).
- **Escondida: como o jogo escolhe.** Poder = nível + 1 + dois sorteios de 0 a ⌊encantabilidade ÷ 4⌋; depois multiplica por 0,85 a 1,15 (soma de dois sorteios). Entram na lista os encantamentos cuja faixa contém esse poder, sorteados pelo peso. Em seguida há chance de (poder + 1) ÷ 50 de ganhar mais um, com o poder caindo pela metade a cada volta. Livro com mais de um encantamento perde um ao acaso.
- Encantabilidade: ouro 25 (armadura) e 22 (ferramenta); couro, madeira, netherita e maça 15; ferro 14 (ferramenta) e 9 (armadura); cobre 13 e 8; cota de malha 12; diamante 10; Casco de Tartaruga 9; pedra 5; livro, arco, besta, tridente e vara 1.
- **Escondida:** as três ofertas saem de uma semente guardada na pessoa. Ela só muda quando se encanta algo; trocar o item, a mesa ou recarregar não muda. Encantar um livro barato "gira" as ofertas.
- As letras são palavras sem relação com o encantamento, no Alfabeto Galáctico Padrão. O livro abre e olha para quem chega a 3 blocos. A mesa emite luz 7.

### 7.7 Bigorna

- Funções: renomear (1 nível), consertar com material (25% da durabilidade por unidade, 1 nível cada), juntar dois itens iguais (soma as durabilidades + 12%, 2 níveis) e aplicar livro.
- Juntar: níveis iguais sobem 1 (até o máximo); níveis diferentes ficam com o maior. Cada encantamento incompatível custa 1 nível e se perde.
- Custo do encantamento = nível final × peso de bigorna: 1, 2, 4 ou 8 conforme a raridade; com livro, metade (mínimo 1).
- **Escondida:** cada passagem dobra a taxa do item: 0, 1, 3, 7, 15, 31 níveis. Renomear não aumenta. Acima de 39 níveis aparece "Muito caro!", menos no Criativo; só renomear nunca passa de 39.
- 12% de chance por uso de rachar: normal → lascada → danificada → some.
- Caindo, fere 2 por bloco depois do primeiro, até 40, e tem 5% de chance de rachar por bloco caído. Capacete corta ¼ desse dano e se gasta o dobro. Em cima de tocha ou laje, quebra e cai como item.
- Nome dado aparece em itálico, na tela do contêiner e na mensagem de morte.

### 7.8 Rebolo e mesa de criação

- Rebolo tira todos os encantamentos, menos maldições, zera a taxa da bigorna e devolve experiência: de 50% a 100% da soma dos custos mínimos.
- Dois itens iguais no Rebolo: soma as durabilidades + 5%. Na grade de criação é a mesma conta, e ali o nome também se perde.
- Rebolo não precisa de apoio e pode ser preso no chão, na parede e no teto.

### 7.9 Os 43 encantamentos

Peso maior = mais comum na mesa (10 comum, 5 incomum, 2 raro, 1 muito raro). O custo é o poder mínimo para aquele nível aparecer.

| Encantamento | Níveis | Peso | Custo de nível na mesa (mín. do I ao máx.) | O que faz |
|---|---|---|---|---|
| **Armadura** | | | | |
| Proteção | I a IV | 10 | I: 1, II: 12, III: 23, IV: 34 | reduz 4% do dano comum por nível (teto somado: 80%) |
| Proteção contra Fogo | I a IV | 5 | I: 10, II: 18, III: 26, IV: 34 | 8% por nível contra fogo; encurta o tempo em chamas em 15% por nível |
| Proteção contra Explosões | I a IV | 2 | I: 5, II: 13, III: 21, IV: 29 | 8% por nível contra explosões; corta 15% do empurrão da explosão por nível |
| Proteção contra Projéteis | I a IV | 5 | I: 3, II: 9, III: 15, IV: 21 | 8% por nível contra projéteis |
| Espinhos | I a III | 1 | I: 10, II: 30, III: 50 | 15% por nível, por peça, de devolver 1 a 5 de dano; gasta 2 de durabilidade a mais quando age |
| **Capacete** | | | | |
| Respiração | I a III | 2 | I: 10, II: 20, III: 30 | +15 s de ar por nível (chance de nível ÷ (nível + 1) de não gastar ar a cada tique) |
| Afinidade Aquática | só I | 2 | I: 1 | minera debaixo d’água na velocidade normal |
| **Calça** | | | | |
| Passos Furtivos | I a III | 1 | tesouro (fora da mesa) | +15% da velocidade normal por nível ao agachar e rastejar (III = 75%) |
| **Bota** | | | | |
| Peso-Pena | I a IV | 5 | I: 5, II: 11, III: 17, IV: 23 | 12% por nível contra queda e dano da pérola |
| Passos Profundos | I a III | 2 | I: 10, II: 20, III: 30 | tira ⅓ da lentidão da água por nível; no III anda-se na água como em terra |
| Passos Gelados | I a II | 2 | tesouro (fora da mesa) | congela água-fonte num raio de 2 + nível e anula dano de magma e fogueira |
| Velocidade das Almas | I a III | 1 | tesouro (fora da mesa) | velocidade × (1,3 + 0,105 por nível) sobre Areia e Terra das Almas; 4% por bloco de gastar 1 de durabilidade |
| **Espada, machado, lança** | | | | |
| Afiação | I a V | 10 | I: 1, II: 12, III: 23, IV: 34, V: 45 | +0,5 × nível + 0,5 de dano |
| Julgamento | I a V | 5 | I: 5, II: 13, III: 21, IV: 29, V: 37 | +2,5 por nível contra mortos-vivos |
| Ruína dos Artrópodes | I a V | 5 | I: 5, II: 13, III: 21, IV: 29, V: 37 | +2,5 por nível contra artrópodes e Lentidão IV por 1 a 1,5 s (+0,5 s por nível) |
| Repulsão | I a II | 5 | I: 5, II: 25 | +1 passo de empurrão por nível |
| Aspecto Flamejante | I a II | 2 | I: 10, II: 30 | 4 s de fogo por nível; acende velas, fogueiras e TNT; carne sai assada |
| Saque | I a III | 2 | I: 15, II: 24, III: 33 | +1 item máximo nos saques comuns e +1 ponto percentual nos raros por nível |
| Alcance | I a III | 2 | I: 5, II: 14, III: 23 | golpe varrido causa 50%, 67% ou 75% do dano da espada |
| Estocada | I a III | 5 | I: 5, II: 13, III: 21 | a estocada da lança empurra a pessoa 0,458 bloco por tique por nível; custa 1 de fome por nível e 1 de durabilidade; exige 7 de fome ou mais |
| **Maça** | | | | |
| Densidade | I a V | 5 | I: 5, II: 13, III: 21, IV: 29, V: 37 | +0,5 de dano por bloco de queda, por nível, na pancada da maça |
| Ruptura | I a IV | 2 | I: 15, II: 24, III: 33, IV: 42 | −15% da eficácia da armadura do alvo por nível |
| Rajada de Vento | I a III | 2 | tesouro (fora da mesa) | a pancada da maça relança a pessoa para cima (força 1,2 / 1,75 / 2,2) |
| **Arco** | | | | |
| Força | I a V | 10 | I: 1, II: 11, III: 21, IV: 31, V: 41 | +25% × (nível + 1) de dano da flecha |
| Impacto | I a II | 2 | I: 12, II: 32 | +1 passo de empurrão da flecha por nível |
| Chama | só I | 2 | I: 20 | flecha em chamas: 5 s de fogo no alvo |
| Infinidade | só I | 1 | I: 20 | não gasta flecha comum (basta ter uma) |
| **Besta** | | | | |
| Multidisparo | só I | 2 | I: 20 | 3 projéteis em leque de 10°, gastando 1; só o do meio pode ser recolhido; 3 de durabilidade |
| Perfuração | I a IV | 10 | I: 1, II: 11, III: 21, IV: 31 | a flecha atravessa nível + 1 criaturas e ignora escudo |
| Carga Rápida | I a III | 5 | I: 12, II: 32, III: 52 | −0,25 s de recarga por nível (1,25 s → 0,5 s no III) |
| **Tridente** | | | | |
| Lealdade | I a III | 5 | I: 12, II: 19, III: 26 | o tridente volta, mais rápido a cada nível |
| Empalamento | I a V | 2 | I: 1, II: 9, III: 17, IV: 25, V: 33 | +2,5 por nível contra criaturas aquáticas (não vale contra Afogado) |
| Correnteza | I a III | 2 | I: 17, II: 24, III: 31 | lança a pessoa junto com o tridente, só na água ou na chuva: 6 × nível + 3 blocos (4 × nível + 3 submerso) |
| Condutividade | só I | 1 | I: 25 | chama um raio no alvo a céu aberto durante trovoada; também no para-raios |
| **Ferramenta** | | | | |
| Eficiência | I a V | 10 | I: 1, II: 11, III: 21, IV: 31, V: 41 | soma nível² + 1 à velocidade de mineração |
| Toque Suave | só I | 1 | I: 15 | o bloco cai inteiro |
| Fortuna | I a III | 2 | I: 15, II: 24, III: 33 | multiplica o que cai (ver capítulo 11) |
| **Vara de pesca** | | | | |
| Sorte do Mar | I a III | 2 | I: 15, II: 24, III: 33 | +1 de sorte na pesca por nível |
| Isca | I a III | 2 | I: 15, II: 24, III: 33 | −5 s de espera por nível |
| **Qualquer item com durabilidade** | | | | |
| Inquebrável | I a III | 5 | I: 5, II: 13, III: 21 | ferramenta: 1 ÷ (nível + 1) de chance de gastar; armadura: 60% + 40% ÷ (nível + 1) |
| Remendo | só I | 2 | tesouro (fora da mesa) | cada ponto de experiência recolhido devolve 2 de durabilidade |
| **Maldições** | | | | |
| Maldição do Ligamento | só I | 1 | tesouro (fora da mesa) | a peça não sai do corpo até quebrar, a pessoa morrer ou estar no Criativo |
| Maldição do Desaparecimento | só I | 1 | tesouro (fora da mesa) | o item some quando a pessoa morre |

**Grupos que não se misturam:**

- Proteção, Proteção contra Fogo, Explosões e Projéteis.
- Afiação, Julgamento, Ruína dos Artrópodes, Empalamento, Densidade e Ruptura.
- Fortuna e Toque Suave.
- Infinidade e Remendo.
- Multidisparo e Perfuração.
- Correnteza com Lealdade ou Condutividade.
- Passos Profundos e Passos Gelados.

**De onde vêm os sete de tesouro:** Passos Gelados, Remendo e as duas maldições aparecem em baús, pesca e trocas; Velocidade das Almas, só no Bastião e na barganha com Piglin; Passos Furtivos, só na Cidade Ancestral; Rajada de Vento, só no cofre sombrio.

**Detalhes escondidos:**

- Passos Gelados: o Gelo Fosco tem 4 estágios. A cada 1 a 2 s, se a luz passar de 11 − estágio, avança com chance de ⅓ (sempre, se tiver menos de 4 vizinhos iguais) e no fim vira água. Por isso dura mais à noite. Também anula o dano do Cubo de Enxofre quente.
- Infinidade: flechas disparadas não podem ser recolhidas; Flecha com Efeito e Espectral são gastas.
- Remendo: conserta um item sorteado entre os danificados na mão, na outra mão e na armadura.
- Saque conta o que está na mão principal no instante da morte, mesmo que a flecha tenha saído antes.
- Tridente com Lealdade jogado no vazio volta. Se a pessoa muda de dimensão, ele espera na antiga sem sumir.
- Condutividade transforma: porco em Piglin-Zumbificado, aldeão em Bruxa, creeper em Creeper carregado, Coguvaca vermelha em marrom.
- Vários itens com Espinhos somam chance, mas a invulnerabilidade deixa só o maior dano valer.
- Item com Aspecto Flamejante acende vela, fogueira e TNT ao ser usado no bloco. Inquebrável também vale para o capacete que protege o morto-vivo do Sol.

## 8. Blocos e o que eles fazem sozinhos

### 8.1 Tipos de tique que movem os blocos

- **Tique aleatório:** a cada tique, cada seção de 16×16×16 sorteia 3 blocos (regra `random_tick_speed`). Em média um bloco é sorteado a cada 1.365 tiques (68 s). Comanda plantas, grama, cobre, ametista, gelo, folhas.
- **Tique marcado:** o bloco agenda a própria volta. Comanda fogo, líquidos, redstone, areia, andaime.
- **Aviso de vizinho:** mudou o bloco ao lado, ele reage na hora. Derruba tocha, abre porta, solta areia.
- **Escondida:** os três sistemas são separados. Aumentar `random_tick_speed` acelera trigo e grama, mas não o fogo, a água nem os ovos de sapo.

### 8.2 Dureza e resistência a explosão

A dureza entra na conta de minerar (capítulo 4); a resistência, na das explosões (8.17).

| Dureza | Blocos |
|---|---|
| infinita | Rocha matriz, Barreira, Moldura do Portal do End, portais, blocos de comando |
| 55 | Ardosiabissal Reforçada |
| 50 | Obsidiana, Obsidiana Chorona, Bloco de Netherita, Âncora de Renascimento, Gerador do Desafio, Cofre |
| 30 | Detritos Ancestrais |
| 22,5 | Baú de Ender |
| 10 | Núcleo Pesado, Coração de Rangente |
| 5 | Bigorna, Sino, Gerador de Criaturas, Mesa de Encantamentos, porta e grade de ferro, blocos de ferro, diamante, esmeralda, carvão e redstone |
| 4,5 | minérios de ardosiabissal |
| 4 | Teia de Aranha |
| 3,5 | Fornalha, Ejetor, Liberador, Cortador de Pedras, Magnetita, lampiões, tijolos de ardosiabissal |
| 3 | Ardosiabissal, minérios comuns, Pedra do End, cobre, ouro, lápis, Funil, Observador, Sinalizador, Conduto, Ovo do Dragão |
| 2,8 | Gelo Azul |
| 2,5 | Baú, Barril, bancadas, Tear, Atril |
| 2 | troncos, tábuas, pedregulho, tijolos, Fogueira, Caldeirão, Caixa de Shulker, Rebolo |
| 1,8 / 1,5 | concreto / pedra, granito, diorito, tufo, estante, pistão, Bancada Automática, ametista |
| 1,25 a 1,4 | terracota, basalto, terracota vitrificada |
| 0,8 a 1 | arenito, quartzo, lã, Bloco Musical, abóbora, melancia, placas, bambu |
| 0,5 a 0,7 | terra, areia, cascalho, argila, gelo, trilhos, esponja, Fardo de Feno, Bloco de Magma, Areia das Almas |
| 0,2 a 0,4 | Netherrack, vidro, Pedra-Luminosa, folhas, cama, cacto, escada de mão, sculk, neve |
| 0 (um toque) | plantas, flores, tocha, redstone, TNT, Bloco de Slime, Bloco de Mel, Vaso Decorado, fogo |

| Resistência | Blocos |
|---|---|
| 3.600.000 | Rocha matriz, Moldura do Portal do End, blocos de comando |
| 1.200 | obsidianas, Bigorna, Mesa de Encantamentos, netherita, Detritos Ancestrais, Âncora, Núcleo Pesado, Ardosiabissal Reforçada |
| 600 | Baú de Ender |
| 100 | água, lava, bloco alagado |
| 50 | Gerador do Desafio, Cofre |
| 9 | Pedra do End, Ovo do Dragão |
| 6 | pedra, ardosiabissal, pedregulho, tijolos, metais |
| 3 a 5 | madeira, minérios, Gerador de Criaturas, Funil |
| menos de 1 | terra, areia, vidro, folhas, plantas |

### 8.3 Água

- Corre 1 bloco a cada 5 tiques, 7 blocos para os lados no plano, para baixo sem limite. Cai antes de se espalhar.
- **Escondida: a água procura buraco.** Em cada passo ela olha até 4 blocos à frente em cada direção. Se acha uma queda, vai só para o lado do caminho mais curto; se não acha, vai para todos. A lava faz o mesmo, mas olha só 2 blocos (4 no Nether).
- **Fonte infinita:** água corrente com 2 ou mais fontes vizinhas na horizontal vira fonte, se embaixo houver bloco sólido ou outra fonte. Regra `water_source_conversion`.
- Leva embora plantas, tochas, neve, redstone, teia, tapete, cabeça, vaso, Vara do End. Eles caem como item.
- Empurra criaturas, itens e TNT aceso. Não empurra bote parado em corrente fraca do mesmo modo: ver capítulo 10.
- Não existe no Nether: o balde esvazia com chiado e fumaça.
- Congela sob céu aberto em bioma frio (capítulo 2). Ao lado de Gelo Azul vira Gelo Quebradiço.
- Cada bloco de água tira 1 da luz do céu. A cor vem do bioma; a névoa também.

### 8.4 Lava

- Fora do Nether: 1 bloco a cada 30 tiques, 3 blocos para os lados. No Nether: a cada 10 tiques, 7 blocos.
- Não cria fonte nova (regra `lava_source_conversion`, desligada). O único jeito renovável é o gotejamento do espeleotema.
- **Escondida:** quando uma poça corrente sobe de nível, em 3 de cada 4 vezes ela espera 4 vezes mais. É por isso que lava parece "engasgar".
- 4 de dano a cada meio segundo; quem sai continua pegando fogo por 15 s. Destrói itens, menos os de netherita.
- Queda dentro de lava corta pela metade a distância a cada tique lá dentro.

| Encontro | Resultado |
|---|---|
| lava-fonte com água ao lado ou acima | Obsidiana |
| lava corrente com água ao lado ou acima | Pedregulho |
| lava caindo em cima de água | Pedra |
| lava sobre Terra das Almas, ao lado de Gelo Azul | Basalto |

- **Incêndio por lava:** em cada tique aleatório ela sorteia de 0 a 2 passos para cima. Em cada passo anda até 1 bloco para o lado e, se achar ar encostado em algo que queima, põe fogo. Se o sorteio dá 0, tenta 3 vezes no próprio nível. Por isso casa de madeira queima a até 2 blocos acima da lava.
- Bolhas e brasas são enfeite: não queimam nada.

### 8.5 Bloco alagado, bolhas e esponja

- Escada, laje, cerca, baú, folha, alçapão, Vela e muitos outros guardam uma fonte de água no mesmo espaço. Alagado não queima, não congela e resiste a explosão.
- A água sai só pelas faces abertas: escada alagada não vaza pelas costas.
- Pistão que empurra bloco alagado tira a água. **Escondida:** pistão grudento com pulso curto que "cospe" o bloco mantém a água.
- **Coluna de Bolhas:** Areia das Almas embaixo de água-fonte sobe tudo; Bloco de Magma puxa para baixo. Vai até o topo das fontes; para em água corrente ou bloco alagado. Dentro dela o ar volta. Bote em cima da que desce treme, expulsa quem está dentro e afunda.
- **Esponja:** suga até 64 blocos de água a até 6 passos (contando andando, não em linha reta; a Wiki fala em 118, o código para em 64) e vira Esponja Úmida. Seca na fornalha (e, com balde no combustível, devolve água) ou na hora ao ser posta no Nether.

### 8.6 Fogo

- O fogo se atualiza a cada 30 a 39 tiques. Tem idade de 0 a 15; a cada volta soma 0 ou 1.
- Só se espalha com jogador a até 128 blocos (regra `fire_spread_radius_around_player`; 0 desliga e o fogo fica eterno).
- **Consome** o bloco encostado: sorteio de 300 nos lados e 250 em cima e embaixo contra a "chance de queimar" do bloco. Se queima, o lugar vira fogo com chance de 5 em (idade + 10), senão vira ar.
- **Salta** para ar perto de coisa inflamável: 1 bloco para os lados, 1 para baixo e até 4 para cima. Chance = (facilidade + 40 + 7 × dificuldade) ÷ (idade + 30), em 100. Cada bloco acima do primeiro piora em mais 100.
- **Escondida:** em biomas úmidos (selva, pântano, manguezal) o salto cai pela metade, e o bloco encostado queima mais rápido.
- Chuva no fogo ou nos 4 vizinhos apaga com 20% + 3% por idade em cada volta, e impede o salto.
- Sem nada para queimar por perto, some depois da idade 3. Aos 15, apaga com ¼ de chance por volta.
- **Fogo eterno:** sobre Netherrack e Bloco de Magma em todo lugar; sobre Rocha matriz no End. Chuva não apaga esse.
- **Fogo das almas:** sobre Areia e Terra das Almas. Azul, luz 10, dano 2 em vez de 1, não se espalha. Piglins fogem dele.
- Queima fácil: TNT, plantas, folhas, lã, tábuas, estantes, feno, tapete. Tronco pega pouco fogo, mas alimenta por mais tempo. Madeira do Nether não queima.
- Quem encosta pega fogo depois de 1 s seguido (o jogador começa com 20 tiques de folga) e queima por 8 s depois de sair.
- Carne de criatura que morre em chamas cai assada.

### 8.7 Blocos que caem

- Areia, Areia Vermelha, Cascalho, cimento (pó de concreto), Bigorna, Ovo do Dragão, areia e cascalho suspeitos, Andaime sem apoio, ponta de estalactite solta.
- Esperam 2 tiques (Ovo do Dragão 5) e viram entidade: gravidade 0,04 por tique, arrasto 0,98.
- Pousam se o lugar aceitar bloco; em cima de tocha, laje, botão ou Terra Arada, viram item. Depois de 600 tiques no ar também viram item.
- Bloco caindo atravessa portais, sofre explosão, sobe em bolhas, prende em teia e é jogado por Bloco de Slime em movimento. Água e lava não o empurram nem seguram.
- Quem fica com o bloco na cabeça sufoca: 1 a cada meio segundo.
- Cimento que toca água em qualquer lado vira concreto na hora, mesmo no ar se cair dentro dela.
- Bigorna: 2 de dano por bloco caído (menos o primeiro), até 40. Estalactite: 6 por bloco, até 40.
- Areia e Cascalho Suspeitos quebram ao cair e perdem o que guardam.
- **Escondida:** o pó que pinga embaixo de areia sem apoio avisa que ela está suspensa.

### 8.8 Gelo e neve

| Gelo | Derrete | Escorrega | Quebrado sem Toque Suave |
|---|---|---|---|
| Gelo | luz de bloco 12 ou mais (o Sol não derrete) | 0,98 | vira água, se houver bloco embaixo |
| Gelo Compactado | nunca | 0,98 | some |
| Gelo Azul | nunca | 0,989 | some |
| Gelo Fosco | sozinho, ver 7.9 | 0,98 | água |
| Gelo Quebradiço | nunca; racha pisado | 0,98 | some |

- **Gelo Quebradiço:** quebra depois de 3,6 s pisado, em 3 estágios de 1,2 s. Quem sai conserva a rachadura. Ao quebrar, avança um estágio nos vizinhos do mesmo tipo: a queda se espalha em cadeia. Gélido e Errante não racham; item, bote e carrinho também não.
- No Nether o gelo quebra sem dar água.
- **Neve:** 1 a 8 camadas de 2 pixels. Some com luz de bloco 12 ou mais. Precisa de bloco cheio embaixo; não fica sobre gelo comum. De 2 a 7 camadas impedem nascimento de monstros. Pá tira bola de neve por camada.
- Plantas baixas podem ficar **dentro da neve** e só se alcançam tirando as camadas.
- **Neve em Pó:** afunda quem não usa bota de couro; congela depois de 7 s; zera a queda. Coelho, raposa, traça, Endermite, Errante e Gélido andam por cima. Some em contato com água.
- **Pingente de Gelo:** cresce embaixo de Gelo Compactado, com 1,14% de chance por tique aleatório, até 5 de comprimento. Com luz 5 ou mais, Bloco de Magma a até 2 blocos abaixo, ou no Nether, a parte de baixo se solta e cai machucando.

### 8.9 Blocos que mudam o movimento

| Bloco | O que faz |
|---|---|
| Teia de Aranha | 25% da velocidade na horizontal, 5% na vertical; zera a queda; item para no lugar |
| Areia das Almas | 40% da velocidade e afunda 2 pixels; Velocidade das Almas inverte |
| Bloco de Mel | 40% da velocidade, pulo de 3/16 de bloco, −80% de dano de queda; encostado na lateral desliza devagar |
| Bloco de Slime | sem dano de queda e quica (até 57,6 blocos); agachado, não quica |
| Cama | −50% de dano de queda e quica 75% |
| Fardo de Feno | −80% de dano de queda |
| Políporo | quica 75%; dano de queda cai pela metade |
| Arbusto de Bagas Doces | 80% da velocidade; andar dentro fere 1 |
| Bloco de Magma | fere 1 a cada meio segundo quem está de pé; agachado, não |
| Cacto | fere 1 a cada meio segundo; destrói item que encosta |
| Rosa-do-Wither | Decomposição enquanto encosta |
| Plantaforma Grande | aguenta 10 tiques, inclina, mais 10 e cai; volta em 100. Redstone trava de pé. Projétil derruba na hora |

- **Escondida:** tapete, laje baixa e camadas finas não anulam gelo, mel, areia das almas nem magma: o jogo olha meio bloco abaixo do pé.
- **Andaime:** pular sobe, agachar desce. Estende até 6 blocos de um apoio; o sétimo cai. Quebrar a base derruba todos. Usar Andaime num já posto continua a fila na direção do olhar.

### 8.10 Plantações

Toda planta de Terra Arada precisa de luz 9 ou mais no próprio bloco (Planta-Jarro, 8) e faz um sorteio por tique aleatório:

> chance = 1 ÷ (⌊25 ÷ pontos⌋ + 1)

- Começa com 1 ponto. Terra Arada embaixo soma 1 seca ou 3 úmida. Cada um dos 8 blocos em volta soma ¼ disso.
- **Escondida:** se a mesma planta está nos dois eixos ao redor ou numa diagonal, os pontos caem pela metade. Fileiras alternadas crescem mais rápido.
- No melhor caso, 10 pontos: 1 em 3 (33%) por sorteio. No pior, 1 em 26.

| Planta | Estágios | Detalhe | Colheita |
|---|---|---|---|
| Trigo | 8 | fórmula acima | 1 trigo e 1 a 4 sementes |
| Cenoura, Batata | 8 | fórmula acima | 2 a 5; batata tem 2% de vir venenosa |
| Beterraba | 4 | passa antes por 2 em 3 | 1 beterraba e 1 a 4 sementes |
| Caule de melancia e abóbora | 8, depois frutifica | com o caule pronto, cada acerto sorteia 1 dos 4 lados; precisa de ar e de terra embaixo | 3 a 7 fatias; 1 abóbora |
| Plantocha | 2 + flor | passa antes por 2 em 3 | 1 flor |
| Planta-Jarro | 5 | cresce para 2 blocos no 4º estágio | 1 planta |
| Fungo do Nether | 4 | 10% por tique; só Areia das Almas; qualquer dimensão e luz | 2 a 4 |
| Cacau | 3 | 20% por tique; na lateral de tronco de selva | 3 |
| Cana-de-Açúcar | até 3 de altura | cresce 1 bloco a cada 16 tiques aleatórios; precisa de água ou Gelo Fosco encostado | 1 por bloco |
| Cacto | até 3 | igual à cana; quebra se algo sólido encostar do lado. Na metade do caminho, 10% de nascer Flor-de-Cacto (25% com 3 de altura) | 1 por bloco |
| Bambu | 12 a 16 | ⅓ por tique, luz 9 em cima | 1 por bloco |
| Alga | até 26 | 14% por tique; cada muda começa com idade ao acaso de 0 a 24 e para na 25 | 1 por bloco |
| Trepadeiras-Choronas e Retorcidas | até 26 | 10% por tique; para baixo e para cima | 33% de cair |
| Trepadeiras-das-Cavernas | até 26 | 10% por tique; cada bloco novo tem 11% de vir com bagas (luz 14) | 1 baga |
| Bagas Doces | 4 | 20% por tique, luz 9 em cima | 1 a 2 no 3º, 2 a 3 no 4º |
| Flor-do-Coro | ver abaixo | só em Pedra do End | 1 |
| Cogumelo | — | 1 em 25 por tique; espalha se houver menos de 5 iguais em 9×9×3; precisa de luz menor que 13, ou estar em Micélio, Podzol ou Nicélio | 1 |

- **Terra Arada:** umedece com água a até 4 blocos na horizontal, no mesmo nível ou 1 acima, ou com chuva. Tem 7 níveis; sem água seca 1 por tique aleatório. Seca e sem planta, volta a ser terra.
- Pular em cima estraga: chance = altura da queda − 0,5. Vale para quem ocupa mais de 0,512 bloco cúbico; coelho e galinha quase não estragam. Queda Lenta impede.
- Bloco sólido em cima também desfaz a Terra Arada. Portão de cerca e pistão em movimento, não.
- **Flor-do-Coro:** sobe se tiver pouco caule embaixo; senão abre de 1 a 4 galhos para os lados, cada um 1 mais velho. Para na idade 5, quando fica roxa e pode ser colhida. Só cai com quebra direta ou projétil.

### 8.11 Farinha de osso

| Alvo | Efeito |
|---|---|
| trigo, cenoura, batata, caules | +2 a 5 estágios |
| beterraba | 75% de +1 |
| Plantocha, Planta-Jarro, cacau, bagas, propágulo | +1 |
| muda e Azaleia | 45% de avançar |
| cogumelo | 40% de virar cogumelo gigante |
| fungo do Nether sobre Nicélio próprio | 40% de virar fungo gigante |
| Bambu | +1 ou 2 blocos |
| Alga, Trepadeiras-Retorcidas e Choronas, Musgo Pálido Suspenso | cresce na ponta |
| Trepadeiras-das-Cavernas | nascem bagas, não cresce |
| Bloco de Grama | 128 tentativas em volta: grama, e flores do bioma |
| Bloco de Musgo, Musgo Pálido | converte pedra e terra em volta em musgo, com plantas por cima |
| Netherrack ao lado de Nicélio | vira Nicélio (sorteia se houver os dois) |
| Nicélio | nascem raízes, brotos e fungos |
| Terra Enraizada | Raízes Suspensas embaixo |
| flor alta | solta uma cópia |
| Pétalas Rosas, Flores-Selvagens | +1 no mesmo bloco, até 4; depois solta uma |
| grama, samambaia, Erva-Marinha | vira a versão alta |
| Líquen Brilhante | espalha para um lado |
| Arbusto, Arbusto-Vaga-Lume | nasce outro ao lado |
| Pepino-do-Mar em coral vivo | multiplica |
| fundo do mar | ervas; em oceano quente, também corais |
| Políporo pequeno | vira grande |
| Plantaforma | a pequena vira grande; a grande sobe 1 |
| Cana, cacto, Fungo do Nether, trepadeira comum, Flor-do-Coro | **não funciona** |

### 8.12 Árvores e folhas

- A muda tem 2 estágios. Cada tique aleatório tem 1 em 7 de avançar, com luz 9 ou mais em cima. No segundo avanço tenta virar árvore; se faltar espaço, espera.
- 2×2 obrigatório: carvalho escuro e carvalho pálido. 2×2 opcional para gigante: abeto e selva.
- Carvalho sem espaço livre ao redor do topo, mas com o centro livre, cresce na forma galhada.
- **Escondida:** carvalho, bétula e cerejeira com flor a até 2 blocos no mesmo nível têm 5% de nascer com Colmeia e 2 a 3 abelhas.
- Abeto gigante transforma o chão em volta em Podzol.
- Azaleia só cresce com farinha de osso e deixa Terra Enraizada embaixo. Propágulo de Mangue cresce até dentro d’água.
- **Folhas:** contam de 1 a 7 a distância até o tronco. Na 7 somem com tique aleatório. Folha posta por jogador nunca some.
- Saque da folha: 5% muda (2,5% na selva), 2% gravetos, 0,5% maçã em carvalho e carvalho escuro. Tesoura e Toque Suave pegam a folha.
- **Escondida:** folha manda aviso de mudança em 1 tique quando o tronco some; observadores leem isso.
- Trepadeira comum cresce com 25% por tique, para os lados, baixo e cima, se houver menos de 5 em 9×9×3 (regra `spread_vines`).

### 8.13 Chão que se espalha

- **Grama e Micélio:** com luz 9 ou mais em cima, cada tique aleatório tenta 4 blocos: até 1 para os lados, 1 para cima e 3 para baixo. O alvo precisa ser terra com luz passando. Morre se o que está em cima tampa a luz toda ou se há água-fonte em cima.
- **Nicélio** coberto por bloco opaco volta a Netherrack.
- Pá em Grama, Terra, Podzol, Micélio ou Terra Enraizada: Caminho de Terra (15/16 de altura). Bloco sólido em cima desfaz.
- Enxada: Terra Arada; em Terra Infértil vira Terra; em Terra Enraizada solta as Raízes Suspensas.
- Frasco de Água: vira Barro. Barro em cima de bloco com Espeleotema embaixo seca e vira Argila.
- **Sculk** e **musgo:** 8.15 e 8.11.

### 8.14 Cobre, ametista, espeleotema e enxofre

- **Cobre** passa por 4 estágios: normal, exposto, desgastado, oxidado.
  - Cada tique aleatório tem 5,69% de "tentar". Na tentativa ele olha os cobres sem cera a até 4 passos.
  - Se houver algum menos oxidado, desiste. Senão, chance = ((mais oxidados + 1) ÷ (mais oxidados + iguais + 1))², × 0,75 se ainda for o estágio normal.
  - **Escondida:** por isso cobre isolado oxida mais rápido que parede inteira. Chuva não muda nada. A primeira tentativa chega em uns 20 min, em média.
  - Favo de Mel encera e trava. Machado tira primeiro a cera, depois um estágio por vez. Raio limpa o bloco atingido e, por 3 a 5 caminhos ao acaso, vizinhos.
  - Baú de cobre aberto por alguém não oxida.
- **Drusa de Ametista:** 1 em 5 por tique aleatório escolhe 1 das 6 faces e faz crescer: pequeno, médio, grande, agregado. A drusa não pode ser pega nem com Toque Suave; pistão a destrói. Agregado solta 4 fragmentos (2 se quebrado sem picareta).
- **Espeleotema Pontiagudo:**
  - Goteja água ou lava se houver o líquido 2 blocos acima da base. Enche caldeirão a até 10 blocos abaixo: 17,6% por tique aleatório com água, 5,9% com lava.
  - Cresce com 1,14% por tique, se em cima houver Bloco de Espeleotema com água-fonte acima dele; metade das vezes cresce a ponta, metade a estalagmite de baixo. Até 7.
  - Estalagmite: dano de queda = 2 × altura − 1. Tridente quebra a ponta.
- **Espeleotema de Enxofre:** igual, sem gotejar, até 2.
- **Enxofre Potente:** embaixo de 1 a 4 blocos de água-fonte solta gás que dá Náusea por 4 s.
  - Com lava embaixo: gêiser sem parar. Com Bloco de Magma: dorme 10 × (altura − 1) + 15 a 30 s e jorra (altura − 1) + 1 a 2 s.
  - Jato de 5 blocos por bloco de água. **Escondida:** o ritmo de cada bloco sai da posição dele no mundo.

### 8.15 Sculk

- **Catalisador:** quando algo morre a até 8 blocos, a experiência que cairia vira "carga" e espalha sculk a partir do ponto da morte. Só o Catalisador mais próximo age. Mortes assim não soltam experiência.
- Cada ponto converte 1 bloco de pedra, terra, areia, netherrack, Pedra do End e outros. Onde não converte, cria Veio. A carga tem 9% de criar Sensor e 1% de criar Emissor, longe do Catalisador.
- Quebrar sculk com ferramenta sem Toque Suave: 1 de experiência; Sensor, Emissor e Catalisador, 5.
- **Sensor:** ouve a até 8 blocos. O sinal viaja 1 bloco por tique, liga por 30 e descansa 10. Lã no caminho corta. Agachado não faz barulho ao andar. Emite redstone de 1 a 15 conforme a distância; comparador lê a frequência (tabela no capítulo 9).
- **Emissor:** grita quando um jogador pisa ou quando um Sensor a até 8 blocos ouve algo causado por jogador. Só os que nasceram com o mundo chamam a Sentinela.
  - Cada grito soma 1 de aviso, com 10 s de espera por jogador. O aviso cai 1 a cada 10 min sem novo grito.
  - No 4º, tenta 20 lugares em 11×13×11 para a Sentinela sair do chão, se não houver outra a até 24 blocos.
  - Dá Escuridão por 12 s a quem está a até 40 blocos. Na Pacífica só grita.

### 8.16 Portais

**Portal do Nether**

- Moldura de Obsidiana de 4×5 a 23×23, em pé; os cantos não são necessários. Fogo dentro acende, de qualquer origem. Não acende no End.
- Atravessar: 80 tiques parado dentro; 1 no Criativo. Criaturas passam na hora e esperam 300 tiques para passar de novo. Quem monta passa na hora.
- **Conta:** 1 bloco no Nether = 8 na Superfície, só em X e Z.
- **Escondida: como acha o par.** Converte a posição e procura portais a até 128 blocos na Superfície ou 16 no Nether. Escolhe o mais próximo em linha reta, contando a altura. Sem nenhum, cria outro a até 16 blocos, no lugar mais próximo com chão de 3×4 e 4 de ar; depois tenta 1×4; por fim força uma plataforma entre Y 70 e 10 abaixo do teto.
- **Escondida:** quem entra sai na mesma posição relativa da moldura: canto esquerdo sai no canto esquerdo.
- Na Superfície, cada tique aleatório num bloco do portal tem (dificuldade) em 2.000 de soltar um Piglin-Zumbificado.
- Passar por um portal mantém 3×3 chunks vivos do outro lado por 15 s. É a base dos carregadores de chunk.
- Obsidiana quebrada, água ou explosão apagam o portal inteiro.

**Portal do End**

- 12 molduras viradas para dentro com Olho de Ender. Cada uma nasce com 10% de já ter o olho. Passa na hora.
- Chegada: plataforma de Obsidiana 5×5 em X 100, Y 48, Z 0, refeita a cada chegada, limpando o que houver nos 3 blocos acima. A saída do End leva ao ponto de renascimento e mostra o poema na primeira vez.

**Passagem do End**

- 20 em volta da ilha central, num círculo de 96 blocos em Y 75. Cada morte do dragão abre uma, em ordem sorteada.
- Leva para fora na mesma direção: o jogo mira 1.024 blocos do centro e ajusta de 16 em 16 até achar a borda de uma ilha; a saída cria a passagem de volta. Pérola lançada também atravessa e leva quem a lançou.
- Feixe magenta por 10 s ao nascer; roxo por 2 s a cada uso e a cada 2.400 tiques.

### 8.17 Explosões

- **Blocos:** 1.352 raios saem do centro até a borda de uma grade 16×16×16. Cada um começa com força × (0,7 a 1,3), perde 0,225 por passo de 0,3 bloco e mais (resistência + 0,3) × 0,3 ao cruzar bloco. Onde sobra força, o bloco entra na lista.
- **Dano:** impacto = (1 − distância ÷ (2 × força)) × exposição; dano = 7 × força × (impacto² + impacto) + 1. Fácil: metade + 1. Difícil: × 1,5. Pacífica: zero.
- **Exposição:** parte do corpo que o centro "enxerga", medida em pontos de uma grade. Atrás de parede, quase nada passa; mas sempre sobra 1.
- **Empurrão:** (1 − distância ÷ (2 × força)) × exposição, na direção do centro para o corpo.
- **O que cai:** com TNT, tudo. Nas outras, 1 ÷ força de chance por bloco. Ovo do Dragão, Sinalizador, Conduto, cabeça, Caixa de Shulker e Vaso sempre caem.

| Fonte | Força | Fogo | Quebra bloco |
|---|---|---|---|
| Bola de fogo do Ghast, crânio do Wither | 1 | sim / não | sim |
| Creeper | 3 | não | sim |
| TNT, Cubo de Enxofre com TNT | 4 | não | sim |
| Carrinho com TNT | 4 a 11,5 conforme a velocidade | não | sim |
| Cama e Âncora na dimensão errada | 5 | sim | sim |
| Creeper carregado, Cristal do End | 6 | não | sim |
| Wither ao nascer | 7 | não | sim |

- **TNT:** 80 tiques; aceso por outra explosão, 10 a 30. Salta 0,2 para cima ao acender. A redstone, fogo, projétil em chamas, Pederneira e Bola de Fogo acendem.
- Dentro d’água a explosão não quebra blocos, mas fere.
- **Escondida:** só o maior dano de explosão do tique conta: dez TNT juntas não somam dano, só empurrão. É a base dos canhões de TNT.

### 8.18 Estações de trabalho

- **Fornalha:** 200 tiques por item. Alto-Forno (minério e metal) e Defumador (comida): 100, e o combustível dura metade do tempo. Guarda a experiência até alguém tirar o item; quebrar também solta. Aberta ou não, luz 13 acesa. Funil: cima põe item, lado põe combustível, baixo tira.
  - **Escondida:** sem combustível no meio do item, o progresso volta de 2 em 2 tiques.
- **Fogueira:** 4 alimentos de uma vez, 600 tiques, sem combustível. Fumaça sobe 10 blocos, 24 com Fardo de Feno embaixo. Luz 15 (almas: 10, dano 2). Acalma Colmeia a até 5 blocos acima. Pá, água e projétil de água apagam. Nasce acesa.
- **Caldeirão:** 3 níveis. Chuva enche com 5% por sorteio de precipitação; neve, 10% (vira Neve em Pó). Lava dentro: luz 15 e sinal 3. Tira tinta de armadura de couro, estandarte e Caixa de Shulker, gastando 1 nível. Apaga quem está em chamas e gasta 1 nível.
- **Composteira:** 7 camadas; depois de cheia, 20 tiques e dá 1 farinha de osso. A primeira camada sempre pega. Chances no capítulo 11.
- **Cortador de Pedras:** 1 bloco por 1 escada, sem desperdício; 1 Bloco de Cobre vira 4 cortados. É mais barato que a bancada.
- **Bancada de Ferraria:** Molde de Netherita + peça de diamante + 1 lingote, guardando encantamento, nome e gasto. Moldes de enfeite aplicam 1 de 18 desenhos em 11 materiais, sem mudar força.
- **Bancada de Cartografia:** papel amplia o mapa (4 vezes, até 1:16), mapa em branco copia, vidraça trava.
- **Tear:** até 6 desenhos no estandarte, 1 corante cada; dez desenhos pedem molde próprio, que não se gasta.
- **Atril:** livro aberto para todos; virar página emite pulso de 2 tiques; comparador lê a página.
- **Bancada de Arco e Flecha:** não faz nada além de dar profissão ao aldeão.
- **Sinalizador:** pirâmide de 9, 34, 83 ou 164 blocos de ferro, ouro, esmeralda, diamante ou netherita, misturados à vontade, com céu livre em cima (Rocha matriz não atrapalha).
  - Alcance 20, 30, 40 e 50 blocos para os lados e para baixo; para cima, até o teto do mundo.
  - A cada 80 tiques dá o efeito por 9 + 2 × nível segundos: 11, 13, 15, 17.
  - Nível 1: Velocidade ou Pressa. 2: Resistência ou Supersalto. 3: Força. 4: Regeneração ou nível II do primeiro.
  - Vidro colorido tinge o feixe; dois vidros misturam as cores.
- **Conduto:** centro de 3×3×3 de água, com moldura de 16 a 42 blocos de prismarinho ou Lanterna do Mar. Alcance de 16 blocos a cada 7 da moldura: 32 a 96. Completo, fere 4 a cada 2 s um monstro molhado a até 8 blocos.
- **Sino:** tocado, manda aldeões para casa; se houver um ilagre a até 32 blocos, todos a até 48 brilham por 3 s. Só toca batendo no lado certo.
- **Âncora de Renascimento:** 4 cargas de Pedra-Luminosa; luz 3, 7, 11, 15; cada renascimento gasta 1.
- **Magnetita:** prende uma bússola; se quebrar, o ponteiro enlouquece.

### 8.19 Guardar coisas

| Bloco | Espaços | Particularidade |
|---|---|---|
| Baú | 27; duplo 54 | não abre com bloco opaco em cima, nem com gato sentado nele |
| Baú de Cobre | 27 / 54 | oxida; o Golem de Cobre tira itens dele |
| Barril | 27 | abre sempre; vira para qualquer lado |
| Baú de Ender | 27 por jogador | mesmo conteúdo em todos; quebrado sem Toque Suave dá 8 obsidianas |
| Caixa de Shulker | 27 | guarda o conteúdo ao quebrar; empurra quem está em cima ao abrir; não aceita outra dentro |
| Vaso Decorado | 1 | só funil tira; projétil quebra; quebrado com ferramenta vira tijolos e óstracos |
| Estante Cinzelada | 6 livros | clica-se no espaço exato; comparador lê o último mexido |
| Prateleira | 3 | troca com a mão; com redstone, troca 3, 6 ou 9 da barra de uma vez (até 3 lado a lado) |
| Funil 5, Ejetor 9, Liberador 9, Bancada Automática 9 | | capítulo 9 |

- Abrir baú, barril ou Caixa de Shulker irrita Piglins que estejam vendo.
- **Escondida:** entre 24 e 26 de dezembro os baús aparecem embrulhados de presente.

### 8.20 Blocos vivos

- **Ovo de Tartaruga:** racha 2 vezes e abre na terceira. Entre 21.062 e 21.904 todo tique aleatório avança; no resto do dia, 1 em 500. Só em areia. Pisar tem 1 em 100 por tique de quebrar; cair em cima, 1 em 3. Zumbis vêm quebrar.
- **Ovo de Farejador:** 20 min, ou 10 sobre musgo; não depende de tique aleatório.
- **Ovos de Sapo:** 3 a 10 min; saem 2 a 5 girinos.
- **Ghast Seco:** com água dentro, 4 estágios de 5.000 tiques cada (mais a espera do sorteio); vira Ghastinho em uns 20 min. Sem água, volta atrás.
- **Ovo do Dragão:** tocado, some e aparece a até 15 blocos na horizontal e 7 na vertical. Pega-se com pistão ou deixando cair em tocha.
- **Coração de Rangente:** entre troncos de carvalho pálido, acorda de 12.600 a 23.400 e cria um Rangente a até 16 blocos na horizontal e 8 na vertical. Bater no Rangente faz nascer Resina nos troncos, no máximo a cada 5 s. Quebrar o Coração mata o Rangente.
- **Colmeia:** até 3 abelhas; cada volta com pólen soma 1 de mel (1% de somar 2); com 5, dá 3 Favos (tesoura) ou 1 Garrafa de Mel. Fogueira embaixo evita a raiva; Ejetor também.
- **Olhoquídea:** abre à noite e fecha de dia, avisando as vizinhas em cadeia. Aberta, dá Veneno a abelha.
- **Girassol:** **escondida:** a flor olha sempre para o **leste**, em qualquer lugar do mundo. Serve de bússola. Com farinha de osso, solta uma cópia.
- **Flor-de-Esporos:** só fica pendurada no teto. Solta dois tipos de partícula verde: uma cai reta por até 70 blocos, a outra flutua numa área de 21×12×21 abaixo dela.
- **Nenúfar:** só fica sobre água (ou bloco alagado). Dá para andar em cima; bote que esbarra nele o quebra.
- **Arbusto-Vaga-Lume:** solta vaga-lumes quando a luz ali é 13 ou menos. Luz própria 2.

## 9. Redstone

### 9.1 As ideias que sustentam tudo

- **Força do sinal:** de 0 a 15. Quase todo mecanismo só pergunta "tem sinal?". Quem usa o número: pó, comparador, sensor calibrado.
- **Tique de redstone:** jeito dos jogadores chamarem 2 tiques de jogo (0,1 s). O jogo conta tudo em tiques normais.
- **Bloco condutor:** bloco cheio e opaco (pedra, terra, madeira). Recebe sinal e passa adiante. **Não condutor:** vidro, folha, laje, escada, Pedra-Luminosa, Bloco de Redstone, Observador, pistão.
- **Força forte:** bloco alimentado por repetidor, comparador, tocha embaixo dele, botão, alavanca, placa. Acende o pó encostado.
- **Força fraca:** bloco alimentado só por pó. Aciona mecanismo, repetidor e comparador ao lado, mas **não** acende outro pó.
- **Aviso:** o circuito só reage quando alguém avisa que mudou. Pó, tocha, repetidor e comparador avisam blocos a até 2 de distância; lâmpada, porta e funil não avisam ninguém.

### 9.2 Quem gera sinal

| Peça | Força | Duração | Detalhe |
|---|---|---|---|
| Bloco de Redstone | 15 | sempre | não alimenta bloco vizinho, só peças; pistão move |
| Tocha de Redstone | 15 | enquanto o bloco de apoio está sem força | demora 2 tiques; alimenta forte o bloco de cima |
| Alavanca | 15 | liga e desliga | Projétil de Vento também vira |
| Botão de pedra | 15 | 20 tiques | |
| Botão de madeira | 15 | 30 tiques | flecha ou tridente cravado segura ligado |
| Placa de madeira | 15 | mínimo 20 tiques | qualquer entidade, até item |
| Placa de pedra | 15 | mínimo 20 tiques | só jogador e criatura |
| Placa leve (ouro) | 1 por entidade | múltiplos de 10 | 15 entidades dão 15 |
| Placa pesada (ferro) | 1 a cada 10 entidades | múltiplos de 10 | 1 a 10 dão 1; 141 dão 15 |
| Fio com Ganchos | 15 | múltiplos de 10 | 1 a 40 fios entre dois ganchos; cortar com tesoura não dispara |
| Baú com Armadilha | 1 por jogador olhando | enquanto aberto | até 15 |
| Trilho Detector | 15 | múltiplos de 20 | comparador lê o carrinho com baú ou funil |
| Observador | 15 | 2 tiques, 2 depois da mudança | vê o bloco à frente do rosto |
| Detector de Luz Solar | 0 a 15 | acompanha o Sol | 9.4 |
| Alvo | 1 a 15 | 20 com flecha ou tridente, 8 com o resto | mais perto do centro, mais forte |
| Para-Raios | 15 | 8 tiques | quando o raio cai nele |
| Atril | 15 | 2 tiques | ao virar página |
| Jukebox | 15 | enquanto toca | comparador lê o disco |
| Sensor de Sculk | 1 a 15 | 30 tiques, depois 10 de descanso | conforme a distância |
| Sensor Calibrado | 1 a 15 | 10 tiques, 10 de descanso | alcance 16, filtro de frequência |

- **Escondida: a tocha queima.** Se for forçada a apagar mais de 8 vezes em 60 tiques, solta fumaça e trava. Volta sozinha em 160 tiques ou com um aviso de vizinho.
- **Escondida:** entidade muito rápida atravessa a placa sem acionar. Morcego nunca aciona placa nem Fio; item e flecha acionam.
- **Escondida:** quebrar o Fio sem tesoura dispara os ganchos por 10 tiques: ladrão com pressa é pego.

### 9.3 Quem leva o sinal

**Pó (Cabo) de Redstone**

- Perde 1 por bloco: 15 blocos no máximo.
- Sobe e desce 1 bloco na diagonal. Bloco condutor em cima do pó de baixo corta a ligação.
- **Escondida:** por laje de cima, vidro ou outro bloco não condutor o sinal sobe, mas não desce.
- Alimenta fraco o bloco embaixo dele e o que ele aponta. Pó sozinho faz uma cruz; tocar com a mão vira ponto, que só alimenta o de baixo.
- A cor vai do vermelho escuro (0) ao vivo (15), e solta partículas da mesma cor.

**Repetidor**

- Recebe qualquer força e devolve 15, com 2, 4, 6 ou 8 tiques de atraso.
- Só anda num sentido.
- Estica pulso curto para o tamanho do próprio atraso e engole apagões menores que ele.
- **Escondida: trava.** Outro repetidor ou comparador ligado de lado congela o estado, ligado ou não. Aparece uma barra de rocha matriz em cima.

**Comparador**

- Atraso de 2 tiques. Dois modos, trocados com a mão:
  - **Comparar** (tocha da frente apagada): sai o sinal de trás, se nenhum lado for maior.
  - **Subtrair** (tocha acesa): sai trás − maior lado, mínimo 0.
- Só aceita dos lados pó, repetidor, comparador, observador e Bloco de Redstone.
- Lê o bloco atrás dele, inclusive através de um bloco condutor (se esse bloco não estiver com força 15).

**O que o comparador lê**

| Bloco | Valor |
|---|---|
| qualquer recipiente | ⌊1 + 14 × (média de ocupação dos espaços)⌋; vazio 0 |
| Bolo | 2 por fatia, até 14 |
| Caldeirão | 1 a 3 pelo nível; lava 3 |
| Composteira | 0 a 8 |
| Colmeia | 0 a 5 |
| Moldura do Portal do End | 15 com olho |
| Moldura de Item (atrás do bloco) | 1 a 8 pela rotação |
| Jukebox | 1 a 15 pelo disco |
| Atril | ⌊1 + 14 × (página − 1) ÷ (total − 1)⌋ |
| Estante Cinzelada | 1 a 6, último espaço mexido |
| Prateleira | soma: 1, 2, 4 |
| Bancada Automática | 1 por espaço ocupado ou trancado |
| Âncora de Renascimento | 0, 3, 7, 11, 15 |
| Lâmpada de Cobre | 15 acesa |
| Sensor de Sculk | frequência do que ouviu |
| Coração de Rangente | 15 − ⌊distância do Rangente ÷ 32 × 15⌋ |
| Estátua de Golem de Cobre | 1 a 4 pela pose |
| Bloco de Comando | quantos acertos teve o último comando |

- Itens que empilham 16 pesam 4 vezes mais; os que não empilham, 64. É assim que se faz filtro de itens.
- **Escondida:** baú que não pode abrir (bloco em cima ou gato sentado) lê 0. Caixa de Shulker sempre lê.

**Discos no comparador:** 13 (1), cat (2), blocks (3), chirp (4), far (5), mall (6), mellohi e Flurry (7), stal e Bounce (8), strad e Lava Chicken (9), ward e Tears (10), 11 e Creator da caixinha (11), wait e Creator (12), Pigstep e Precipice (13), otherside e Relic (14), 5 (15).

### 9.4 Detector de Luz Solar

- Conta: luz do céu ali × cosseno do ângulo do Sol, com o ângulo puxado 20% para o meio-dia. Tocado com a mão, inverte: 15 − luz do céu.
- Atualiza a cada 20 tiques. No Nether e no End o normal dá sempre 0.

| Força | Tempo limpo | Chuva | Tempestade |
|---|---|---|---|
| liga (1) | 22.331 | 22.331 | 22.331 |
| 8 | 167 | 883 | 1.736 |
| 12 | 1.866 | 4.109 (máximo) | não chega |
| 15 | 4.295 a 7.705 | nunca | nunca |
| desliga (0) | 13.670 | 13.670 | 13.670 |

### 9.5 Quem obedece

| Mecanismo | O que faz com sinal |
|---|---|
| Porta, Alçapão, Portão | abre com sinal, fecha sem. Os de ferro só obedecem à redstone |
| Lâmpada de Redstone | luz 15; acende na hora, apaga depois de 4 tiques |
| Lâmpada de Cobre | cada pulso troca aceso e apagado. Luz 15, 12, 8 ou 4 conforme a oxidação |
| Pistão | 9.6 |
| Ejetor, Liberador | 9.7 |
| Bancada Automática | 9.8 |
| Funil | sinal **desliga** |
| Bloco Musical | toca uma nota por pulso |
| TNT | acende |
| Sino | toca uma vez por pulso |
| Trilho Elétrico, Trilho Ativador | capítulo 10 |
| Plantaforma | não cai enquanto houver sinal |
| Cabeça de Dragão, de Piglin | mexe a boca, mexe as orelhas |
| Prateleira | troca itens com a barra inteira |
| Bloco de Comando, de Estrutura | executa |

- Porta aberta à mão e depois alimentada: continua aberta e fecha quando o sinal acaba.

### 9.6 Pistão

- Estende em 2 tiques e volta em 2. Começa no mesmo tique se avisado por peça de redstone; no seguinte se avisado por jogador ou entidade.
- Empurra até 12 blocos. O grudento puxa 1 de volta.
- Empurra jogador, criatura e item. Quem não tem para onde ir fica dentro do bloco e sufoca.
- **Não move:** obsidianas, rocha matriz, portais, Ardosiabissal Reforçada, Âncora, Magnetita, Mesa de Encantamentos, Baú de Ender, Sinalizador, Conduto, Jukebox, Rebolo, Coração de Rangente, sculk com função, Enxofre Potente, geradores, pistão estendido, **e tudo que guarda coisas** (baú, funil, fornalha, ejetor, colmeia, atril, placa, estandarte).
- **Quebra ao empurrar:** plantas, tochas, pó, repetidor, botão, cama, porta, abóbora, melancia, folhas, teia, bolo, cabeça, Caixa de Shulker (com o conteúdo), Vaso, Drusa, gelo quebradiço, água e lava.
- **Só empurra, não puxa:** terracota vitrificada. Slime e mel também não grudam nela.
- **Bloco de Slime e de Mel** levam junto os vizinhos encostados, e cada vizinho conta no limite de 12. Slime e Mel não grudam um no outro. Slime joga a entidade; Mel a carrega por cima.
- **Escondida: conectividade falsa.** Pistão, Ejetor e Liberador ligam também com qualquer coisa que ligaria o espaço **acima** deles, mesmo sendo ar. Porém só percebem quando recebem um aviso. Assim nasce o "detector de atualização".
- **Escondida: pulso curto.** Pistão grudento com pulso de 1 tique empurra o bloco e o larga; no pulso seguinte, puxa de volta.
- **Escondida: pulso zero.** Ligar e desligar no mesmo tique teleporta o bloco na hora. É a base das portas rápidas.
- **Escondida: inversão suave.** Tocha presa num pistão apaga quando ele recebe sinal, mesmo travado.
- Máquinas voadoras: observador + pistões + slime. Observador movido por pistão também dispara.

### 9.7 Ejetor e Liberador

- Disparam 4 tiques depois do sinal, um item por pulso, de um espaço cheio sorteado. Vazio, só faz um clique mais agudo.
- **Liberador:** solta o item, ou o coloca no recipiente à frente.
- **Ejetor** usa o item, se houver uso:

| Item | O que faz |
|---|---|
| flecha, ovo, bola de neve, Frasco d'Encantamento | atira (força 1,1, desvio 6) |
| poção arremessável ou prolongada | atira mais longe (1,375) e mais certeiro (3) |
| Bola de Fogo, Carga de Vento, fogo de artifício | atira reto |
| armadura, élitros, escudo, cabeça, abóbora esculpida | veste em quem estiver na frente |
| cabeça de Esqueleto-Wither, abóbora | também completa o Wither ou o golem |
| balde cheio / vazio | derrama / recolhe |
| Pederneira | acende fogo, fogueira, TNT |
| TNT | solta já aceso |
| Farinha de Osso | aduba |
| Tesoura | tosquia, tira favo, solta laço |
| Frasco | enche de água ou mel; Frasco de Água faz Barro |
| Favo | encera cobre |
| Pincel | escova Tatu |
| Pedra-Luminosa | carrega a Âncora |
| bote, carrinho, Suporte de Armaduras, Ovo Gerador | põe no mundo |
| sela, arreio, armadura de montaria, tapete, baú | veste na montaria mansa |
| Caixa de Shulker | coloca |
| qualquer bloco comum, com Cubo de Enxofre na frente | o cubo engole |
| o resto | solta como item |

### 9.8 Bancada Automática e Funil

**Bancada Automática**

- 9 espaços, cada um pode ser trancado com um clique. A cada pulso, espera 4 tiques e cria **um** resultado, jogado para fora ou no recipiente à frente.
- Item que entra vai ao primeiro espaço livre e não trancado; se todos têm algo, ao menor monte igual.
- Não sofre conectividade falsa. Funil embaixo puxa ingrediente, não resultado.

**Funil**

- 5 espaços. A cada 8 tiques empurra 1 item e puxa 1 item: 2,5 por segundo. Empurra antes de puxar.
- Suga item solto em cima, monte inteiro de uma vez, checando todo tique.
- **Escondida:** item que chega num funil vazio deixa espera de 7 tiques, não 8. Em coluna vertical, monte cheio desce no dobro da velocidade.
- Bloco cheio em cima impede de sugar item, menos Colmeia. Trocar o ar por Composteira em cima alivia o jogo.
- Fornalha: em cima vai o que assar, do lado combustível, embaixo sai pronto. Suporte de Poções: em cima ingrediente, do lado Pó de Blaze e frascos, embaixo tira sempre, pronto ou não.
- Baú de Ender não conversa com funil. Funil que toca Jukebox tocando fica travado.

### 9.9 Trilha sonora: Bloco Musical

- 25 notas, de Fá♯ a Fá♯ duas oitavas acima. Tocar com a mão sobe um semitom; bater toca sem mudar. Precisa de ar em cima, ou de uma cabeça. Ouve-se a 48 blocos.
- O bloco embaixo escolhe o som:

| Embaixo | Instrumento | Embaixo | Instrumento |
|---|---|---|---|
| madeira | baixo | Areia das Almas | sino de vaca |
| areia, cascalho | caixa | abóbora | didjeridu |
| vidro | chimbal | Bloco de Esmeralda | sintetizador |
| pedra | bumbo | Fardo de Feno | banjo |
| Bloco de Ouro | sino | Pedra-Luminosa | piano elétrico |
| argila | flauta | Bloco de Osso | xilofone |
| Gelo Compactado | carrilhão | Bloco de Ferro | vibrafone |
| lã | violão | cobre | trompete (4 sons, pela oxidação) |
| qualquer outro | harpa | cabeça **em cima** | voz da criatura |

### 9.10 Vibrações (o que o sculk escuta)

| Frequência | Causa |
|---|---|
| 1 | passo, nado, bater asas |
| 2 | cair no chão, projétil batendo, espirro de água, quicar |
| 3 | atirar, usar escudo ou luneta, tocar chifre |
| 4 | voar com élitros, sacudir, tirar armadura, enrolar |
| 5 | vestir armadura, desmontar |
| 6 | montar, tosquiar, mexer com criatura |
| 7 | levar dano |
| 8 | comer, beber |
| 9 | fechar baú, porta; desligar alavanca; pistão recolher |
| 10 | abrir baú, porta; ligar; pistão estender; pavio aceso; nota musical |
| 11 | bloco mudar de estado, sino |
| 12 | quebrar bloco, encher balde ou frasco |
| 13 | pôr bloco, derramar líquido |
| 14 | pôr entidade, raio, teleporte |
| 15 | morte, explosão |

- O Sensor Calibrado com sinal N no lado de ametista só responde à frequência N.
- **Bloco de Ametista** encostado repete a vibração para outro sensor: faz redstone sem fio.
- Não ouve: quem anda agachado, passos em lã, lã sendo posta ou quebrada, itens caindo em lã. Lã no caminho corta o som.
- A Sentinela escuta as mesmas coisas a até 16 blocos.

### 9.11 Segredos que o jogo não conta

- Alvo é o único bloco condutor que puxa o pó para si: serve para dobrar o cabo.
- Tocha embaixo de bloco + pó em cima = elevador de sinal: 1 bloco a cada 2 tiques.
- Comparador ligado em si mesmo faz relógio e sinal que some devagar.
- Folhas mudam de estado em 1 tique quando o tronco some: observador lê isso como fio por dentro de árvore.
- O Andaime, a parede e a cerca mudam de forma na hora: também são fios para observador.
- O sinal não existe em chunk que não simula: circuito cortado pela borda da simulação fica congelado no meio.

## 10. Transporte e montarias

### 10.1 Tabela de velocidades

| Jeito | Blocos por segundo |
|---|---|
| Agachado / andando / correndo | 1,3 / 4,317 / 5,612 |
| Correndo e pulando | 7,1 (9,7 em corredor de 2 de altura; 16 com gelo no chão) |
| Porco (com cenoura na vara) | 2,42 (média 4,19 com impulso) |
| Marchador na terra / na lava / com impulso | 1,78 / 4,24 / 7,34 de média, 9,12 no pico |
| Camelo andando / correndo | 3,8 / 8,0 |
| Cavalo | 4,86 a 14,57 (média 9,49) |
| Burro e mula | 7,56 (a mula herda do cavalo) |
| Cavalo-Esqueleto / Cavalo-Zumbi | 8,43 / 10,75 |
| Náutilo / Náutilo-Zumbi | 6,5 / 7,15 |
| Ghast Feliz | 3,6 |
| Bote na água / gelo / gelo azul / terra | 8 / 40 / 72,7 / 2 |
| Carrinho de Mina | 8 por eixo (11,3 na diagonal) |
| Carrinho com Fornalha | 4 |
| Élitros sem fogo de artifício | 7,2 no mínimo; 67 em mergulho |
| Élitros com fogo de artifício | 33,5 |
| Voo no Criativo / correndo | 10,9 / 21,8 |

### 10.2 Bote

- Dois lugares; a versão com baú leva 1 e guarda 27 espaços. Bambu faz jangada, que funciona igual.
- Aperta-se para frente e a força é constante; o atrito é que decide a velocidade. Atrito 0,9 na água, 0,98 no gelo, 0,989 no Gelo Azul, 0,6 no chão.
- Gelo só de baixo já serve: trilha de gelo de 1 bloco é a forma mais rápida de andar por terra.
- **Anula o dano de queda** de todos a bordo.
- **Escondida: prisão.** Criatura que encosta entra sozinha e não sai mais. Quem está em bote não some e não conta no limite de criaturas. Monstro continua atacando sentado.
- Afunda em cascata, bolha que desce ou debaixo d’água; quem está dentro é jogado fora.
- Não tem vida: cada ponto de dano soma 10, some 1 por tique, e com mais de 40 ele quebra. Um golpe de 5 basta.
- Pode ser puxado por laço, e o Ghast Feliz carrega um pendurado.

### 10.3 Trilhos e carrinhos

- Trilho comum faz curva; os outros três, só reta e rampa. Numa junção em T, redstone vira a curva.
- **Trilho Elétrico ligado** acelera 0,06 por tique até 8 blocos por segundo e arranca o carrinho parado se houver um bloco cheio atrás. **Desligado, freia** em menos de 1 bloco, mesmo em rampa.
- O sinal passa por até 8 trilhos elétricos de cada lado (o mesmo no Ativador).
- Trilho pode ficar dentro d’água. Carrinho sem trilho desliza e para em 1 ou 2 blocos.
- Quem cai num trilho dentro do carrinho não leva dano.
- Descer: o jogo procura chão seguro em 8 posições, primeiro à direita, depois à esquerda.

| Carrinho | O que faz |
|---|---|
| comum | leva 1; criatura que encosta entra |
| com Baú | 27 espaços; mais cheio, para mais cedo |
| com Funil | suga itens 1 por tique (8 vezes o funil comum), até através de 1 bloco; Trilho Ativador ligado desliga |
| com Fornalha | carvão dá 3 min cada; empurra os outros |
| com TNT | Trilho Ativador acende (80 tiques); explode na hora ao cair mais de 3 blocos ou bater rápido; quanto mais rápido, mais forte |

- **Trilho Ativador** ligado também derruba quem está no carrinho comum.
- **Escondida:** vários carrinhos empilhados no mesmo trilho viram um trem que não perde velocidade em linha reta.

### 10.4 Élitros

- Só abre no ar, apertando pular. Gasta 1 ponto por segundo: 432 pontos, 7 min 12 s. Não quebra: para em 1.
- Melhor planeio olhando reto no horizonte: 10 blocos para frente a cada 1 de altura. Olhar 12 a 15° para cima cai mais devagar (1,5 por segundo). Acima de 30° perde sustentação.
- **Escondida:** mergulhar e puxar para cima devolve altura; é assim que se voa sem foguete.
- Fogo de artifício empurra a 33,5 por 10 × (2 + duração) tiques: 1,5, 2 ou 2,5 s. Com estrela, machuca quem usa.
- Bater numa parede fere: 10 × (velocidade perdida) − 3. Teto não machuca. Pousar com mais de 50° conta como queda.
- Conserta com Membrana de Espectro ou Remendo. Com Queda Lenta quase não perde altura.
- Tridente com Correnteza na chuva também dá impulso no ar.
- Laços presos ao jogador soltam ao usar foguete.

### 10.5 Cavalo, burro, mula

- **Domar:** montar de mão vazia. O temperamento vai de 0 a 100. O cavalo sorteia um número; se o temperamento passa dele, está manso; se não, derruba e soma 5. Comida soma mais:

| Comida | Vida | Cresce o filhote | Temperamento |
|---|---|---|---|
| Açúcar | 1 | 30 s | +3 |
| Trigo | 2 | 20 s | +3 |
| Maçã, cenoura | 3 | 1 min | +3 |
| Cenoura Dourada | 4 | 1 min | +5, entra no modo do amor |
| Maçã Dourada | 10 | 4 min | +10, entra no modo do amor |
| Fardo de Feno | 20 | 3 min | não muda |

- Cada cavalo nasce com 3 números próprios: vida (15 a 30), velocidade e pulo (de 1,15 a 5,92 blocos). Filhote sai da média dos pais mais um sorteio de até 15% da faixa: dá para melhorar por seleção.
- Sela para controlar. Segurar o pulo enche a barra; soltar no topo pula mais alto.
- Sobe 1 bloco sozinho. Cai 7 blocos sem dano, depois metade do dano. Não entra em vão de 1 bloco.
- Armadura: couro 3, cobre 4, ferro 5, ouro 7, diamante 11, netherita 19. Aceita encantamento.
- Recupera 1 de vida ao acaso, em média a cada 45 s.
- Burro e mula levam baú de 15 espaços e não usam armadura. Cavalo com burro dá mula, que é estéril.
- **Escondida:** cavalo recém-nascido cabe em bote; adulto não.

### 10.6 Outras montarias

| Montaria | Como se controla | Particularidade |
|---|---|---|
| Porco | sela + Vara com Cenoura | impulso de 7 a 35 s, gasta 7 de durabilidade |
| Marchador | sela + Vara com Fungo Distorcido | anda na lava; fora dela treme e fica lento; água fere |
| Camelo | sela, já nasce manso | 2 lugares, sobe 1,5 bloco, arranque de até 12 blocos a cada 2,75 s; no alto, zumbi não alcança |
| Camelo-Cascoso | sela, depois de matar o cavaleiro | não queima no sol |
| Lhama | não se dirige | carrega 3 a 15 espaços conforme a força; 10 em caravana atrás de uma no laço |
| Cavalo-Esqueleto | com ou sem sela, já manso após derrotar o cavaleiro | anda no fundo da água, não se afoga |
| Cavalo-Zumbi | sela, manso após derrotar o cavaleiro | queima no sol |
| Náutilo | sela, manso com baiacu (⅓ de chance) | respira-se nele; arranque de 12 blocos a cada 2 s; salta 6 fora d’água |
| Ghast Feliz | arreio | 4 lugares, voa; vira chão firme quando alguém fica de pé em cima |

- **Portal:** quem monta atravessa o portal do Nether na hora.
- **Escondida:** montado, a barra de fome some, mas a fome continua valendo; correr na montaria não gasta comida.

### 10.7 Laço

- Prende quase todo animal, golem de ferro, bote. Não prende monstro, aldeão nem mercador.
- Estica até 12 blocos (16 no Ghast Feliz) e arrebenta além disso. Preso em cerca, a criatura fica a até 5 blocos.
- Agachado, liga criatura a criatura. Tesoura e projétil cortam.
- **Escondida:** se a ponta fica mais de 7 blocos acima do chão, a criatura fica pendurada; subindo, a queda não acumula.

### 10.8 Teleporte

- **Pérola de Ender:** 5 de dano, espera de 1 s, alcance de uns 51 blocos no plano, mirando a 40° (64 pulando para a frente, 90 correndo e pulando) e 27 para cima. Apaga a queda acumulada. 5% de soltar um Endermite. Mantém carregado o chunk por onde passa enquanto o dono estiver online; por isso uma pérola presa em bolhas serve de teleporte guardado.
- **Fruta do Coro:** leva a até 8 blocos em cada eixo, 16 tentativas, só em lugar com chão. Espera de 1 s. Apaga a queda.
- **Passagem do End e portais:** 8.16.

### 10.9 Bolha, corrente e queda

- Coluna de Areia das Almas sobe ligeira; de magma desce a 6 blocos por segundo.
- Carga de Vento no próprio pé lança uns 7 blocos para cima e só conta queda abaixo do ponto do estouro.
- Queda livre tem limite de 78,4 blocos por segundo.

## 11. Itens

Pilhas, cliques e o tempo que um item fica no chão estão em 4.9. Comidas estão em 5.2, armas em 6, poções e encantamentos no capítulo 7.

### 11.1 Desgaste e conserto

- A barra vai do verde ao vermelho e só aparece depois do primeiro uso. **Escondida:** F3 + H mostra o número exato na descrição do item.
- Inquebrável dá, a cada uso, 1 chance em (nível + 1) de gastar. Em armadura a conta é outra: 60% + 40% ÷ (nível + 1).
- Élitros e o tridente com Correnteza nunca somem: param em 1 e ficam quebrados até o conserto.
- Armadura de cavalo e de náutilo não se gasta.

| Item | Usos |
|---|---|
| Ferramenta de ouro | 32 |
| Ferramenta de madeira | 59 |
| Ferramenta de pedra | 131 |
| Ferramenta de cobre | 190 |
| Ferramenta de ferro | 250 |
| Ferramenta de diamante | 1.561 |
| Ferramenta de netherita | 2.031 |
| Vara com Cenoura | 25 |
| Pederneira, vara de pesca, pincel, armadura para lobo | 64 |
| Vara com Fungo Distorcido | 100 |
| Tesoura | 238 |
| Tridente | 250 |
| Escudo | 336 |
| Arco | 384 |
| Élitros | 432 |
| Besta | 465 |
| Maça | 500 |

Quanto cada ação gasta:

| Ação | Gasto |
|---|---|
| Quebrar bloco com a ferramenta (se ele não quebra na hora) | 1 |
| Quebrar bloco com espada, maça ou tridente | 2 |
| Bater com espada, lança, maça, tridente ou enxada | 1 |
| Bater com machado, picareta ou pá | 2 |
| Bater com tesoura, arco, besta, pederneira ou vara | 0 |
| Arar, fazer caminho, descascar tronco, raspar cobre | 1 |
| Tosquiar, colher favo, podar ponta de trepadeira | 1 |
| Atirar com arco | 1 |
| Atirar com besta | 1; 3 com fogo de artifício; triplica com Multidisparo |
| Estocada da lança | 1 |
| Pescar um item | 1 |
| Recolher a linha presa num bloco | 2 |
| Puxar um item caído | 3 |
| Puxar uma criatura | 5 |
| Acelerar o porco | 7 |
| Acelerar o marchador | 1 |
| Planar | 1 por segundo |
| Varrer areia suspeita | 1 por bloco |
| Escovar um tatu | 16 |

Três jeitos de consertar:

| Onde | O que faz | O que se perde |
|---|---|---|
| Grade ou rebolo | junta dois iguais: soma + 5% do máximo | encantamentos, menos maldições |
| Bigorna com outro igual | soma + 12% e une os encantamentos | experiência |
| Bigorna com o material | 25% do máximo por unidade | experiência |

Remendo (capítulo 7) conserta 2 usos por ponto de experiência. O material da bigorna é o da peça; élitros usam Membrana de Espectro, a maça usa Vara de Vórtice, o casco usa Escama de Tartaruga, a armadura para lobo usa Escama de Tatu (com a mão, no próprio lobo) e o escudo usa tábuas.

### 11.2 Materiais, Fortuna e Toque Suave

| Material | Nível | O que colhe a mais | Velocidade | Encantabilidade |
|---|---|---|---|---|
| Madeira | 0 | pedra, carvão, quartzo, ouro do Nether | 2 | 15 |
| Ouro | 0 | o mesmo da madeira | 12 | 22 |
| Pedra | 1 | ferro, cobre, lápis-lazúli | 4 | 5 |
| Cobre | 1 | o mesmo da pedra | 5 | 13 |
| Ferro | 2 | ouro, redstone, diamante, esmeralda | 6 | 14 |
| Diamante | 3 | obsidiana, Detritos Ancestrais, Bloco de Netherita, Âncora | 8 | 10 |
| Netherita | 4 | o mesmo do diamante; não queima e boia na lava | 9 | 15 |

**Fortuna** funciona de quatro jeitos diferentes:

- **Minérios que multiplicam** (carvão, diamante, esmeralda, ferro, cobre, ouro, ouro do Nether, quartzo, lápis-lazúli e Agregado de Ametista): peso 2 para nenhum bônus e peso 1 para cada multiplicador de 2 até nível + 1. Média de 1,33, 1,75 e 2,2 vezes.
- **Um a mais no máximo por nível** (redstone, pedra-luminosa, lanterna marinha, melancia, Fungo do Nether, bagas doces, Coração de Rangente): sempre com sorteio igual entre o mínimo e o máximo. Tetos: pedra-luminosa 4, lanterna marinha 5, melancia 9.
- **Uma tentativa a mais por nível** (cenoura, batata, sementes de trigo e de beterraba): três tentativas de 57,1% (4 em 7), mais uma por nível, somadas ao mínimo (2 cenouras ou batatas, 1 semente).
- **Chance maior**, sem aumentar a quantidade:

| Sorteio | Sem | I | II | III |
|---|---|---|---|---|
| Pederneira no cascalho | 10% | 14,3% | 25% | 100% |
| Muda nas folhas | 5% | 6,25% | 8,33% | 10% |
| Muda nas folhas da selva | 2,5% | 2,78% | 3,13% | 4,17% |
| 1 ou 2 gravetos nas folhas | 2% | 2,22% | 2,5% | 3,33% |
| Maçã no carvalho e carvalho escuro | 0,5% | 0,56% | 0,63% | 0,83% |
| 2 a 5 pepitas na Pedra-Negra Dourada | 10% | 14,3% | 25% | 100% |
| Trepadeira-choronas e retorcidas | 33% | 55% | 77% | 100% |

**Toque Suave** faz o bloco sair inteiro:

- Vale para grama, pedra, ardósia, minérios, vidro, gelos, folhas, corais, sculk, estantes, melancia, pedra-luminosa, Baú de Ender, fogueira, ovo de tartaruga, brotos e Agregado de Ametista, e Colmeia **com as abelhas dentro**.
- **Escondida:** bloco infestado vira o bloco normal e nenhuma traça sai.
- Nunca saem: Gerador de Criaturas, Gerador do Desafio, cofre, Drusa de Ametista, Ardosiabissal Reforçada, areia e cascalho suspeitos, terra arada, caminho de terra, bolo, Neve em Pó (só com balde).
- Não combina com Fortuna. Se um comando puser os dois, vale o Toque Suave.

### 11.3 Fabricar

- Grade de 2×2 no inventário e de 3×3 na Bancada de Trabalho. Fechar a tela devolve o que ficou nela.
- São 1.815 receitas nos arquivos oficiais; 382 delas são do Cortador de Pedras.
- **Com forma:** pode ser montada em qualquer canto da grade e espelhada na horizontal, nunca na vertical. **Sem forma:** qualquer ordem.
- Shift no resultado fabrica tudo o que der de uma vez. Balde de leite e frasco de mel devolvem o recipiente.
- Fabricar não faz som.
- Toda tela de bloco fecha sozinha se alguém quebrar o bloco ou se você se afastar.

Receitas que dependem do conteúdo, não só do tipo:

| Receita | Como funciona |
|---|---|
| Juntar dois gastos | 11.1 |
| Copiar mapa | 1 mapa + até 8 em branco |
| Copiar livro | 1 escrito + até 8 Livro e Pena; o original fica na grade |
| Copiar estandarte | 1 pintado + 1 liso da mesma cor de fundo; o pintado fica |
| Enfeitar escudo | escudo liso + estandarte; não dá para tirar nem trocar |
| Tingir couro | peça + qualquer número de corantes de uma vez; as cores se misturam |
| Flecha com efeito | 8 flechas + 1 poção prolongada = 8, com ⅛ da duração |
| Vaso Decorado | 4 óstracos ou tijolos em cruz; cada um vira uma face |
| Ensopado suspeito | tigela + 2 cogumelos quaisquer + 1 flor |
| Fogo de artifício e estrela | 11.12 |

**Livro de receitas.** Fica à esquerda da grade e da fornalha. Cada receita é liberada quando você pega um ingrediente dela; algumas têm outro gatilho (entrar na água libera os botes; encher 10 espaços libera o baú). Vermelho = falta material. Clicar monta na grade; com Shift monta o máximo. Tem busca, abas e o botão "só o que dá para fazer". Receita não liberada também funciona se você montar na mão, a menos que a regra `limited_crafting` esteja ligada. A Enciclopédia, que só existe por comando, libera as receitas gravadas nela.

### 11.4 Fundir

| Aparelho | Tempo por item | Aceita |
|---|---|---|
| Fornalha | 200 tiques (10 s) | tudo |
| Alto-Forno | 100 | minério, metal bruto, ferramenta e armadura de metal |
| Defumador | 100 | comida |
| Fogueira | 600, quatro de uma vez, sem combustível | comida |

- O Alto-Forno e o Defumador gastam o combustível duas vezes mais rápido: o rendimento por unidade é o mesmo.
- **Escondida:** quando o fogo apaga no meio, o progresso anda para trás ao dobro da velocidade.
- **Escondida:** Esponja Úmida secando com um balde vazio no lugar do combustível enche o balde.
- Ferramenta ou armadura de ferro, ouro, malha e cobre vira uma pepita, não importa quanto estava gasta.

| Combustível | Itens que funde |
|---|---|
| Balde de lava (devolve o balde) | 100 |
| Bloco de Carvão | 80 |
| Bloco de Algas Secas | 20 |
| Vara de Blaze | 12 |
| Carvão, Carvão Vegetal | 8 |
| Bote | 6 |
| Placa suspensa | 4 |
| Tronco, tábua, escada, cerca, portão, alçapão, placa de pressão, bancadas, baú, barril, estantes, composteira, atril, jukebox, bloco musical, detector de luz, raízes de mangue, arco, besta, vara de pesca, estandarte | 1,5 |
| Porta, placa, ferramenta de madeira | 1 |
| Laje de madeira | 0,75 |
| Graveto, botão, tigela, muda, lã, arbusto morto, azaleia, gramas secas, serrapilheira | 0,5 |
| Tapete | 0,335 |
| Laje de lã, almofada, bambu, andaime | 0,25 |

- Madeira do Nether não queima, nem como combustível nem no mundo.
- Experiência por item: Detritos Ancestrais 2; ouro, diamante, esmeralda e cacto 1; ferro, cobre e redstone 0,7; comida 0,35; argila em bloco 0,35; tijolo 0,3; lápis-lazúli e quartzo 0,2; carvão vegetal e esponja 0,15; o resto 0,1. A fração vira sorteio.

### 11.5 Compostagem

A composteira tem 7 níveis. O primeiro item com ela vazia sempre sobe; depois vale a chance. Cheia, espera 1 s e entrega uma Farinha de Osso.

| Chance | Itens | Média para encher |
|---|---|---|
| 30% | sementes, mudas, folhas, algas, erva-marinha, grama baixa, gramas secas, bagas, raízes suspensas, serrapilheira, pétalas, flores-selvagens, tapete de musgo, arbusto-vaga-lume, plantaforma pequena | 21 |
| 50% | cacto, cana, trepadeiras, grama alta, líquen, fatia de melancia, Bloco de Algas Secas, folhas de azaleia florida, brotos do Nether | 13 |
| 65% | maçã, trigo, cenoura, batata, beterraba, cacau, cogumelos, flores, samambaia, nenúfar, abóbora, melancia, Bloco de Musgo, fungos e raízes do Nether, pepino-do-mar, plantaforma grande, políporo, cogubrilho, cama de palha | 10,2 |
| 85% | pão, biscoito, batata assada, fardo de feno, blocos de cogumelo, azaleia florida, planta-jarro, plantocha | 8,1 |
| 100% | bolo, torta de abóbora | 7 |

- O Dente-de-Leão Dourado, bambu, carne, peixe e ovo não entram.
- Funil por cima enche e por baixo tira. Aldeão agricultor também usa.

### 11.6 Pesca

- Depois que a boia cai na água, a espera é de 100 a 600 tiques (5 a 30 s). Cada nível de Isca tira 100 tiques.
- Sem céu aberto em cima, metade dos tiques não conta. Com chuva caindo nela, um quarto dos tiques conta em dobro.
- Depois vem um rastro de bolhas por 1 a 4 s e a boia afunda. A janela para puxar é de 20 a 40 tiques (1 a 2 s).
- Rende de 1 a 6 de experiência. Recolher sem nada não gasta a vara.
- A boia some a mais de 32 blocos ou quando a vara sai da mão. Ela também gruda em criatura e em item, e puxa para você.
- **Escondida:** puxar a linha olhando para uma cama usa a cama e deixa a boia lá.

| Grupo | Sem | Sorte do Mar I | II | III |
|---|---|---|---|---|
| Peixe | 85% | 84,85% | 84,69% | 84,54% |
| Tesouro | 5% | 7,07% | 9,18% | 11,34% |
| Lixo | 10% | o resto | o resto | 4,12% |

- **Peixe:** bacalhau 60%, salmão 25%, baiacu 13%, peixe tropical 2%.
- **Tesouro** (chance igual): arco encantado no nível 30, vara encantada no nível 30, livro encantado no nível 30, Etiqueta, Sela, Concha de Náutilo.
- **Lixo:** nenúfar 17; tigela, couro, botas de couro gastas, osso, Frasco de Água, gancho de armadilha e carne podre 10 cada; graveto e linha 5; vara gasta 2; 10 bolsas de tinta 1. Na selva entra bambu, 10.
- **Escondida:** tesouro só sai em **água aberta**: uma área de 5×5 em volta da boia, com 2 camadas de água embaixo e 2 de ar em cima. Cada camada precisa ser toda de ar ou nenúfar, ou toda de água parada. O jogo confere isso a cada tique. Tanque pequeno nunca dá tesouro.

### 11.7 Mapas

- O mapa tem 128×128 pontos e cinco escalas: 1:1 (128 blocos de lado), 1:2, 1:4, 1:8 e 1:16 (2.048 blocos).
- **Escondida:** o mapa não centra em você. O mundo é dividido numa grade fixa e o mapa mostra o quadrado em que foi aberto.
- Só desenha enquanto está na mão (de qualquer lado), num raio de 128 blocos; 64 no Nether.
- Na mão secundária, ou com a outra mão ocupada, aparece pequeno.
- Cada ponto pega a cor do bloco mais comum. Mais claro que o vizinho do norte = mais alto; mais escuro = mais baixo. Água escurece com a profundidade.
- No Nether só aparece um padrão vermelho e cinza, e a sua seta gira sem parar.
- Fora do mapa sua seta vira um marcador na borda; some a mais de 256 blocos na escala 1:1, e o dobro a cada escala.
- Outros jogadores só aparecem se tiverem uma cópia do mesmo mapa. **Escondida:** quem usa abóbora esculpida não aparece.
- **Estandarte como marcador:** use o mapa no estandarte. O ícone tem a cor dele e o nome dado na bigorna. Some quando você passa perto depois de ele ser quebrado.
- **Na moldura:** o mapa ocupa o bloco inteiro e ganha um ponto verde no lugar da moldura. Várias molduras formam um painel sem emenda.
- **Bancada de Cartografia:** papel amplia (e apaga o desenho), mapa em branco copia, vidraça trava. Travado não muda nunca mais.

**Mapas de exploração.** Já vêm com o destino marcado e o terreno em laranja listrado. Não ampliam, mas copiam. Vêm do cartógrafo (vilas, templo da selva, pântano, monumento, mansão, câmaras do desafio), de baús (tesouro enterrado) e dos acampamentos abandonados. Procuram num raio de 50 chunks (baú) ou 100 (troca); se nada aparecer, o item não sai. O tesouro enterrado marca o ponto exato com um X vermelho; o baú fica no bloco 9 e 9 do chunk.

### 11.8 Bússolas, relógio, luneta e chifre

- **Bússola:** aponta para o ponto de nascimento do mundo, não para a sua cama. Fora da Superfície gira ao acaso.
- **Bússola Magnetizada:** use na Magnetita. Funciona em qualquer dimensão, só na mesma da pedra. Pedra quebrada, ela gira e precisa ser ligada de novo. **Escondida:** se a pedra foi quebrada e recolocada enquanto a bússola estava num baú, a ligação continua.
- **Bússola de Retomada:** aponta para onde você morreu pela última vez, na mesma dimensão.
- **Relógio:** mostra a posição do Sol e da Lua, inclusive debaixo da terra. Gira ao acaso no Nether e no End.
- **Luneta:** divide o campo de visão por 10 e deixa você andando devagar. **Escondida:** olhar com ela para um papagaio, um ghast e o dragão dá uma conquista cada.
- **Chifre de Cabra:** 8 toques diferentes, 4 deles só de cabras gritadoras. Ouvido a 256 blocos. Espera de 7 s, que vale para todos os chifres de uma vez.

### 11.9 Trouxa

- Cabe o equivalente a uma pilha: item que empilha 64 pesa 1/64, o que empilha 16 pesa 1/16, o que não empilha enche sozinho.
- Trouxa dentro de trouxa pesa 1/16 mais o que tem dentro. Caixa de Shulker não entra.
- Botão esquerdo com o item guarda, botão direito tira o último, e a roda do mouse escolhe qual sai.
- Usada na mão, joga para a frente o item guardado por último; segurar o botão continua até esvaziar.
- 16 cores, mais a natural.

### 11.10 Arqueologia e vasos

- Use o Pincel em Areia Suspeita ou Cascalho Suspeito por 96 tiques (4,8 s). Se parar, o bloco volta aos poucos.
- Quebrar, empurrar com pistão ou deixar cair destrói o achado. **Escondida:** se ele cair por mais de 30 s, vira item.

| Lugar | O que sai |
|---|---|
| Pirâmide do deserto | óstracos de Arco, Picareta, Joia e Caveira, diamante, dinamite, pólvora, esmeralda: 12,5% cada |
| Poço do deserto | óstracos de Figura e Poção 25% cada; tijolo, esmeralda, graveto, ensopado suspeito 12,5% cada |
| Ruína oceânica fria | óstracos de Espada, Mapa, Lamentador e Baú, machado de ferro 6,7% cada; esmeralda, trigo, enxada de madeira, carvão, pepita de ouro 13,3% cada |
| Ruína oceânica quente | óstracos de Pesca, Árvore e Farejador, **Ovo de Farejador**, machado de ferro 6,7% cada; o resto igual à fria |
| Ruínas em trilha, comum | 14 itens a 4,4% (esmeralda, trigo, argila, tijolo, corantes, velas) e 17 a 2,2% (vidraças, placas suspensas, sementes, linha, laço) |
| Ruínas em trilha, raro | óstracos de Fogo, Creeper, Amigo, Coração, Coração Partido, Lobo e Trigo, enfeites de Navegador, Levante, Moldador e Hospedeiro, disco Relic: 8,3% cada |

- São 23 óstracos. Fluxo, Vórtice e Machado só saem dos vasos das Câmaras do Desafio.
- **Vaso Decorado:** guarda uma pilha de um item só; use para pôr, funil para tirar. Quebrado com a mão ou com Toque Suave sai inteiro; com ferramenta ou projétil, desmancha nas quatro peças.

### 11.11 Itens que dão efeito

- Ensopado suspeito: efeito conforme a flor (tabela em 5.2). O item não mostra qual, exceto no Criativo.
- **Frasco Sombrio:** Mau Presságio de I a V por 100 min (capítulo 12). Não devolve o frasco.
- **Totem da Imortalidade:** em qualquer das mãos, impede a morte. Fica com 1 de vida, tira todos os efeitos e dá Regeneração II por 45 s, Resistência ao Fogo por 40 s e Absorção II por 5 s. Não salva do vazio nem do `/kill`. **Escondida:** criaturas que o seguram também são salvas, inclusive a raposa com ele na boca.
- Leite, mel, maçãs e fruta-do-coro: 5.2.

### 11.12 Fogos de artifício

- Foguete = 1 papel + 1 a 3 pólvoras + até 7 estrelas; rende 3. A quantidade de pólvora é a duração.
- Dura 10 × (pólvoras + 1) + sorteio de 0 a 11 tiques. Sobe de 8 a 20 blocos, 18 a 34 ou 32 a 52.
- Com élitros, empurra a cerca de 33,5 blocos por segundo.
- Estrela = pólvora + 1 a 8 corantes + uma forma + efeitos. Estrela pronta + corantes = cor para a qual ela muda ao apagar.

| Ingrediente | Resultado |
|---|---|
| nada | bola pequena |
| Bola de Fogo | bola grande |
| Pepita de Ouro | estrela |
| qualquer cabeça | rosto de creeper |
| pena | estouro |
| Pó de Pedra-Luminosa | cintila |
| Diamante | deixa rastro |

- Com estrela, a explosão fere num raio de 5 blocos: 7 de dano com uma, mais 2 por estrela extra. **Escondida:** quem voa com um foguete estrelado leva o próprio dano.
- O som atrasa conforme a distância.

### 11.13 Tintas e estandartes

Origem das 16 cores:

| Cor | Vem de |
|---|---|
| Branco | farinha de osso, lírio-do-vale |
| Cinza-claro | Pequena-Azul, margarida, tulipa branca, ou preto + 2 brancos |
| Cinza | olhoquídea fechada, ou preto + branco |
| Preto | bolsa de tinta, rosa-do-wither |
| Marrom | cacau |
| Vermelho | papoula, tulipa vermelha, roseira, beterraba |
| Laranja | tulipa laranja, plantocha, olhoquídea aberta, ou vermelho + amarelo |
| Amarelo | dente-de-leão, girassol, flores-selvagens |
| Verde-limão | pepino-do-mar na fornalha, ou verde + branco |
| Verde | cacto na fornalha |
| Ciano | planta-jarro, ou azul + verde |
| Azul-claro | orquídea-azul, ou azul + branco |
| Azul | lápis-lazúli, centáurea |
| Roxo | azul + vermelho |
| Magenta | flor-de-alho, lilás, ou roxo + rosa |
| Rosa | tulipa rosa, peônia, pétalas rosas, flor-de-cacto, ou vermelho + branco |

- Tingem: lã e seus blocos, tapete, almofada, cama, vela, vidro, terracota, cimento, Caixa de Shulker, trouxa, arreio, estandarte, estrela, armadura de couro, coleira, ovelha viva e texto de placa.
- Terracota e concreto prontos não trocam de cor; lã, tapete e cama trocam.
- **Escondida:** tingir uma ovelha muda a lã que volta a crescer, e o filhote de duas cores mistura as cores dos pais.
- **Estandarte:** 16 cores de fundo, 42 desenhos, até 6 camadas no Tear. 32 desenhos são livres; 10 pedem uma figura, que não se gasta: Creeper, Caveira, Flor, Emblema, Globo, Focinho, Espiral, Vórtice, Muro e Bordadura Dentada. Por comando cabem mais camadas, e aparecem até 16.
- Lavar no caldeirão tira a última camada.
- O Estandarte Ameaçador é o do capitão dos saqueadores: 8 camadas, que não se fazem no Tear.

### 11.14 Enfeites de armadura

Na Bancada de Ferraria: molde + peça + material. Só muda a aparência. O molde se gasta; 7 diamantes + 1 material + o molde rendem 2.

| Enfeite | Onde sai | Chance | Material da cópia |
|---|---|---|---|
| Sentinela | posto de saqueadores | 25% (2 un.) | pedregulho |
| Obsessor | mansão da floresta | 50% | pedregulho |
| Selva | templo da selva | 33,3% (2 un.) | pedregulho musgoso |
| Litoral | naufrágio, qualquer baú | 16,7% (2 un.) | pedregulho |
| Dunas | pirâmide do deserto | 14,3% (2 un.) | arenito |
| Navegador, Levante, Moldador, Hospedeiro | ruínas em trilha | 8,3% cada | terracota |
| das Profundezas | cidade ancestral | 5% | ardosiabissal em pedregulho |
| Silêncio | cidade ancestral | 1,25% | ardosiabissal em pedregulho |
| Marés | Guardião-Mestre | 20% | prismarinho |
| Focinho | bastião | 8,3% | pedra-negra |
| Costelas | fortaleza do Nether | 6,7% | netherrack |
| Olho | fortaleza subterrânea | biblioteca 100%, corredor 10% | Pedra do End |
| Espiral | cidade do End | 6,7% | Bloco de Púrpura |
| Fluxo | cofre sombrio | 22,5% | Vara de Vórtice |
| Parafuso | cofre comum | 6,25% | Bloco de Cobre |
| Melhoria de Netherita | bastião | tesouro 100%, outros 10% | netherrack |

- 18 desenhos × 11 materiais: ametista, cobre, diamante, esmeralda, ouro, ferro, lápis-lazúli, netherita, quartzo, redstone e tijolo de resina.
- **Escondida:** se o material é o mesmo da peça, o desenho sai mais escuro para aparecer.
- **Escondida:** peça de diamante com enfeite continua com ele ao virar netherita.

### 11.15 Discos

| Disco | Duração | Comparador | Onde |
|---|---|---|---|
| 13 | 2:58 | 1 | calabouço, mansão, cidade ancestral, creeper |
| cat | 3:05 | 2 | os mesmos |
| blocks | 5:45 | 3 | creeper |
| chirp | 3:05 | 4 | creeper |
| far | 2:54 | 5 | creeper |
| mall | 3:17 | 6 | creeper |
| mellohi | 1:36 | 7 | creeper |
| stal | 2:30 | 8 | creeper |
| strad | 3:08 | 9 | creeper |
| ward | 4:11 | 10 | creeper |
| 11 | 1:11 | 11 | creeper |
| wait | 3:58 | 12 | creeper |
| Pigstep | 2:29 | 13 | bastião 5,6% |
| otherside | 3:15 | 14 | cidade ancestral 8,3%, calabouço 2,8%, fortaleza 2,5% |
| 5 | 2:58 | 15 | 9 fragmentos da cidade ancestral |
| Relic | 3:38 | 14 | ruínas em trilha 8,3% |
| Precipice | 4:59 | 13 | cofre comum 4,2% |
| Creator | 2:56 | 12 | cofre sombrio 7,5% |
| Creator (Caixa Musical) | 1:13 | 11 | vasos das Câmaras do Desafio 1,4% |
| Tears | 2:55 | 10 | ghast morto pela própria bola de fogo |
| Lava Chicken | 2:14 | 9 | zumbi bebê montado em galinha |
| Bounce | 3:54 | 8 | mina em caverna de enxofre 42% |
| Flurry | 2:34 | 7 | porão do iglu 30% |

- **Escondida:** os 12 primeiros só caem quando um esqueleto (ou errante, pantanoso, ressecado) mata o creeper com flecha.
- Jukebox: use para pôr e tirar, funil também. Ouvida a 64 blocos. Tocando, dá sinal 15; o comparador dá o número do disco. Papagaios e serenos dançam em volta.

### 11.16 Texto: livros, placas e etiquetas

- **Livro e Pena:** até 100 páginas, 1.023 caracteres por página, 14 linhas. Fechar sem o botão Pronto perde o que foi escrito. Assinar exige título de até 15 letras e trava o texto para sempre.
- **Cópias:** original → cópia do original → cópia da cópia. A última não se copia mais.
- **Placa:** 4 linhas em cada lado, 16 direções no chão, 4 na parede. Corante muda a cor, Bolsa de Tinta Brilhante faz brilhar, Bolsa de Tinta comum desfaz, Favo de Mel trava. Água e lava não passam por ela.
- **Placa suspensa:** as mesmas regras, com linhas mais curtas. Pode ir embaixo de bloco (correntes retas) ou, agachado ou sob bloco estreito, com correntes em V e 16 direções. Na parede vem com um suporte sólido e continua no ar se a parede sumir.
- **Etiqueta:** renomeie na bigorna por 1 nível (a pilha inteira custa o mesmo) e use na criatura. Ela deixa de sumir. Não funciona no dragão nem em jogador. Nome com até 50 letras. Nomes com efeito especial estão no capítulo 14.
- **Escondida:** Ctrl com o botão do meio, no Criativo, copia o bloco com tudo dentro (texto, itens).

### 11.17 Decoração

- **Quadro:** 47 comuns e 4 especiais (terra, fogo, água e vento) que só o Criativo ou comando dão. O jogo mede o espaço livre e sorteia entre os maiores que cabem. Tamanhos: 1×1 (8), 1×2 (3), 2×1 (5), 2×2 (12, dos quais os 4 especiais), 3×3 (9), 3×4 (2), 4×2 (5), 4×3 (2), 4×4 (5). **Escondida:** criaturas e jogadores atravessam: dá para esconder porta atrás.
- **Moldura de Item:** qualquer face de bloco. 8 posições de giro (4 para mapa), lidas pelo comparador de 1 a 8. A Brilhante ilumina o conteúdo, mas não o ambiente.
- **Suporte de Armaduras:** clicar com a peça veste, com a mão vazia tira a peça do lugar apontado. 8 direções. Conta como ser vivo: é empurrado, anda com água e pistão. Dois golpes seguidos o quebram. Por comando ganha braços, tamanho pequeno, pose e invisibilidade.
- **Cabeças:** 7 tipos, 16 direções. Vestidas, tomam o lugar do capacete e reduzem à metade a distância em que aquela criatura vê você. Com redstone, a do dragão abre a boca e a do Piglin mexe as orelhas. Em cima do bloco musical, tocam o som da criatura.
  - Creeper carregado que mata zumbi, esqueleto, esqueleto-wither, creeper ou piglin faz cair a cabeça; uma por explosão. A do dragão só existe no navio do End, uma por navio.
- **Vela:** até 4 da mesma cor no bloco, luz 3 por vela. Uma vela em bolo inteiro vira bolo com vela.
- **Bolo:** 7 fatias de 2 de fome, sem tempo de comer. Precisa de chão; não volta ao inventário.
- **Almofada:** 3 lajes de lã. É uma entidade: cabe em qualquer altura de superfície. Sentado nela, portal, empurrão e pistão não movem você.
- **Blocos que deitam:** tronco, madeira, caule, hifas, osso, fardo de feno, basalto, pilares, anfibrilho, Bloco de Bambu e corrente ficam em pé ou deitados conforme a **face clicada**. Ao pôr, não importa para onde você olha.
- **Tronco descascado:** machado em tronco, madeira, caule, hifas ou Bloco de Bambu tira a casca para sempre e gasta 1 de uso. Com escudo na outra mão, só funciona agachado (6.4).
- **Vaso de Flor:** aceita flores de um bloco, mudas, cogumelos, samambaia, cacto, bambu, arbusto morto, azaleias, propágulo, fungos e raízes do Nether. Pode ficar no ar. Use com a mão vazia para tirar a planta.

### 11.18 Itens de uso único ou especial

| Item | O que faz |
|---|---|
| Pérola de Ender | teleporta (10.8) |
| Olho de Ender | voa cerca de 12 blocos na direção da fortaleza subterrânea; sobe se está longe, desce se você está em cima; 20% de chance de quebrar por uso. Só na Superfície |
| Cristal do End | vai sobre obsidiana ou Rocha Matriz com 2 blocos livres; explode com força 6 a qualquer golpe. Quatro na saída do End trazem o dragão de volta |
| Bola de Neve | empurra; 3 de dano só em blaze |
| Ovo | 1 em 8 vira pintinho; 1 em 32 desses vira quatro. A cor do ovo define a galinha |
| Bola de Gelo | dano = 1,3 × velocidade em blocos por tique, arredondado para cima: 2 se você está parado, mais se arremessa correndo ou caindo |
| Projétil de Vento | 1 de dano e empurra tudo num raio de 2,4 blocos; abre porta e alçapão que não sejam de ferro, vira alavanca, aperta botão, apaga vela, toca sino. Solto no próprio pé, faz pular; o dano da queda conta só a partir dali. Espera de 0,5 s |
| Bola de Fogo | acende como a pederneira, mas se gasta; no Ejetor vira projétil |
| Dente-de-Leão Dourado | num filhote, para o crescimento; dado de novo, retoma do começo |
| Cama de Palha | dorme uma vez, não muda onde você renasce, some ao levantar. No Nether e no End só se desmancha |
| Balde | água, lava, neve em pó, leite (vaca, cabra, Mooshroom), peixe, axolote, girino, cubo de enxofre |
| Pincel | 11.10; em tatu, dá uma escama |
| Laço | puxa criatura e bote e prende em cerca (10.7); estica até 12 blocos, 16 com o ghast feliz |

Tempo de espera entre usos: Projétil de Vento 0,5 s; pérola e fruta-do-coro 1 s; escudo quebrado por machado 5 s; chifre 7 s. A espera vale para todas as pilhas daquele item.

### 11.19 Itens que só existem no Criativo ou por comando

| Item | O que faz |
|---|---|
| Ovo Gerador | cria a criatura; em cima de uma igual, cria filhote; em cima de um Gerador de Criaturas, troca o que ele cria; no Ejetor funciona |
| Barreira | parede invisível, inquebrável na Sobrevivência; aparece só com ela na mão |
| Bloco de Luz | luz de 0 a 15 sem bloco visível; clicar aumenta 1 |
| Vazio Estrutural | marca, para o Gerador de Estruturas, "não mexa neste bloco" |
| Gerador de Estruturas | salva e carrega construções de até 48×48×48; modos Salvar, Carregar, Canto e Dados |
| Bloco-Quebra-Cabeça | liga peças de estruturas modulares |
| Bloco de Teste e de Instância de Teste | testes automáticos do jogo |
| Bloco de Comando (3 tipos) e o carrinho com ele | capítulo 17 |
| Graveto de Depuração | muda o estado de qualquer bloco: bater escolhe a propriedade, usar troca o valor |
| Enciclopédia | libera receitas |
| Laje de Carvalho Petrificado | parece madeira, é pedra: não queima |
| Quadros especiais | terra, fogo, água e vento |
| Rocha Matriz, Moldura do Portal do End, Ardosiabissal Reforçada, terra arada, blocos infestados, Gerador do Desafio, cofre | existem no mundo, mas não se pegam na Sobrevivência |

- Precisam de permissão de operador para funcionar: blocos de comando, Gerador de Estruturas, Bloco-Quebra-Cabeça, blocos de teste.
- A aba "Utilidades de Operador" do Criativo só aparece com a opção ligada nos Controles.

## 12. Criaturas: regras que valem para todas

### 12.1 Os três jeitos de nascer

1. **Junto com o chunk.** Quando um chunk é criado, os animais do bioma dele nascem uma única vez, sem contar para o limite. O jogo usa o bioma do canto noroeste na altura máxima e repete o sorteio enquanto passar na chance do bioma (0,1 na maioria; 0,07 em Planície nevada e Picos de gelo; 0,04 em Terras áridas florestadas; 0,03 nas outras Terras áridas).
2. **Pelo ciclo natural**, tique a tique, enquanto há jogador por perto (12.2 a 12.4).
3. **Por um motivo próprio:** estrutura, gerador, Ovo Gerador, reprodução, raio, comando, invasão, patrulha, cerco, falta de sono, bloco infestado, pérola de ender e assim por diante.

Estruturas que já nascem com moradores:

| Estrutura | Quem mora |
|---|---|
| Vila | aldeões, golens de ferro, animais, gatos; se for abandonada, só aldeões zumbis e nenhum golem |
| Bastião | piglins, piglins bárbaros e hoglins |
| Cidade do End | shulkers |
| Iglu com porão | um aldeão e um aldeão zumbi presos |
| Monumento oceânico | três guardiões-mestres |
| Ruínas do oceano | afogados |
| Cabana do pântano | uma bruxa e um gato preto |
| Mansão da floresta | vindicadores, invocadores e serenos presos |
| Posto de saqueadores | saqueadores; às vezes golem de ferro ou serenos em jaulas |

### 12.2 Limites por categoria

O jogo separa as criaturas em categorias, e cada uma tem um teto:

| Categoria | Teto por jogador | Distância em que some na hora | Tenta a cada |
|---|---|---|---|
| Monstros | 70 | 128 blocos | tique |
| Animais | 10 | não somem | 400 tiques (20 s) |
| Morcego | 15 | 128 | tique |
| Axolote | 5 | 128 | tique |
| Lula, golfinho e náutilo | 5 | 128 | tique |
| Lula-brilhante | 5 | 128 | tique |
| Peixes | 20 | 64 | tique |

- O teto do mundo é o número da tabela × chunks carregados por jogadores ÷ 289 (289 = quadrado de 17×17 chunks de um jogador). Além disso, cada jogador tem a sua própria conta: um jogador cheio de monstros em volta não impede os do outro.
- Só contam criaturas que ainda podem sumir. Com nome, montadas, domadas, com item apanhado ou de estrutura não ocupam vaga.
- **Escondida:** o teto é conferido uma vez por chunk, antes do grupo. Se há 69 monstros, um grupo inteiro ainda pode nascer e passar de 70.
- Reprodução, ovos, comandos e geradores ignoram o teto.
- A distância de renderização abaixo de 10 chunks derruba o nascimento de monstros, porque sobra pouco espaço entre a zona proibida (24 blocos) e a zona em que somem (128).

### 12.3 Como o jogo escolhe o lugar

Em cada tique, para cada chunk com jogador a até 128 blocos na horizontal:

1. Sorteia um X e um Z do chunk, e um Y entre o fundo do mundo e um bloco acima do topo da coluna. **Escondida:** por isso um terreno baixo e plano cria mais monstros: há menos alturas para sortear.
2. Se o bloco sorteado é cheio, desiste.
3. Faz até 3 grupos a partir dali. Cada membro anda até 5 blocos em cada eixo, somando os passos: 85% ficam a até 5 blocos do ponto e 99% a até 10.
4. Cada membro passa nas regras gerais, nas regras da espécie e na colisão. Quem falha não nasce, mas o grupo continua.
5. Num mesmo grupo cabem até 4 criaturas. Exceções: 8 para lobo, bacalhau, baiacu e peixe tropical; 6 para cavalo, burro, mula, lhama e camelo; 5 para salmão; 1 para ghast e saqueador.

**Regras gerais**

- Nenhum jogador e nenhum ponto de nascimento do mundo a menos de 24 blocos.
- O corpo inteiro precisa caber sem encostar em nada.
- O chão precisa ter o topo cheio. Areia das almas e barro valem; laje de cima e escada invertida também.
- Nunca nascem em: vidro, rocha matriz, barreira, alçapão, flor-do-coro, andaime, grade de cobre, folhas (menos jaguatirica e papagaio), gelo (menos urso-polar) e blocos que emitem luz 14 ou mais (menos abóbora de Halloween e lâmpada de redstone acesa).
- O espaço do corpo não pode ter bloco cheio, componente de redstone, trilho, líquido, fogo, rosa-do-wither, arbusto de bagas, neve em pó ou cacto. Quem é imune ao perigo pode nascer nele.
- Bloco de magma só serve para quem não pega fogo.

**Truques que saem dessas regras:** laje de baixo, tapete, botão, trilho, vidro e folhas impedem nascimento sem precisar de luz.

### 12.4 Luz

**Monstros na Superfície** precisam passar em três testes seguidos:

1. A luz do céu do bloco tem de ser menor ou igual a um número sorteado de 0 a 31. Ao ar livre (céu 15), metade das tentativas morre aqui.
2. A luz de blocos precisa ser **0**. Uma única tocha com nível 1 já impede.
3. A luz final precisa ser menor ou igual a um número de 0 a 7. A luz final é a maior entre a de bloco e a do céu já descontada a noite; numa trovoada o céu conta no máximo 10, então nascem de dia.

**No Nether** não há teste de luz de bloco: enderman, esqueleto e esqueleto-wither pedem só luz final 7 ou menos. Piglin, piglin-zumbificado, hoglin, blaze, ghast, cubo de magma e marchador nascem com **qualquer** luz, por isso tocha não protege nada lá. **No End** vale luz de bloco 0.

**Animais** precisam de luz 9 ou mais e do chão certo:

| Chão | Quem |
|---|---|
| Bloco de grama | a maioria |
| Grama, neve, bloco de neve, podzol, terra infértil | lobo e raposa |
| Grama, neve, bloco de neve, areia | coelho |
| Grama, pedra, cascalho, neve, bloco de neve, gelo compactado | cabra |
| Areia | camelo e tartaruga (Y até 66) |
| Grama, areia vermelha, terracota das Terras áridas, terra infértil | tatu |
| Grama, barro, raízes de mangue | sapo |
| Grama, folhas, troncos e até o ar | papagaio |
| Gelo (nos oceanos congelados), grama no resto | urso-polar |
| Micélio | mooshroom |
| Argila | axolote (em água, no escuro total) |

### 12.5 Regras de cada espécie

| Criatura | O que ela exige a mais |
|---|---|
| Peixes, lula, golfinho | Y de 50 a 63, com água em cima e embaixo |
| Peixe tropical | também em qualquer altura nas cavernas verdejantes |
| Lula-brilhante | Y até 30, escuro total, água |
| Náutilo | Y de 38 a 58 |
| Afogado | em rio passa 1 tentativa em 15; no resto, 1 em 40 e só com Y abaixo de 58 |
| Guardião | com céu aberto acima só passa 1 em 20 |
| Slime (pântano e manguezal) | Y de 51 a 69; chance = metade do brilho da Lua (lua cheia ½, lua nova zero); luz até um sorteio de 0 a 7 |
| Slime (resto do mundo) | só em **chunks de slime**: 1 em cada 10, decididos pela semente; Y abaixo de 40; passa 1 em 10; não liga para luz |
| Morcego | metade das tentativas, abaixo da superfície do terreno, sobre pedra natural, luz até um sorteio de 0 a 3 |
| Ghast | 1 em 20 |
| Jaguatirica | 2 em 3 |
| Endermite e Traça | nenhum jogador a 5 blocos |
| Cascoso, Camelo-Cascoso e Ressecado | céu aberto |
| Errante e Gélido | céu aberto; neve em pó por cima não conta; livres nas cavernas de gelo |
| Piglin, Hoglin e Piglin-Zumbificado | nunca sobre bloco de fungo do Nether |
| Saqueador | luz de bloco até 8 |
| Marchador | nasce no topo da lava, subindo até achar ar |
| Cubo de Enxofre | nenhuma regra além das gerais, e nasce até no Pacífico |

O **chunk de slime** é calculado com a semente do mundo, a posição do chunk e a constante 987.234.911: mesma semente, mesmos chunks, sempre.

**Zonas de estrutura mandam no bioma.** Dentro da cabana do pântano nascem bruxas e gatos; no monumento, guardiões; na área do posto, saqueadores; na fortaleza do Nether (com tijolos do Nether embaixo), blaze, esqueleto-wither, piglin-zumbificado, esqueleto e cubo de magma. As Profundezas sombrias não têm nascimento natural nenhum.

**Custo de nascimento (escondida).** Na Floresta distorcida e no Vale de areia das almas cada criatura "carrega" o lugar: soma-se carga ÷ distância de todas as criaturas próximas, multiplica-se pela carga da nova, e ela só nasce se ficar abaixo do limite. Floresta distorcida: enderman carga 1, limite 0,12. Vale: esqueleto, ghast, enderman e marchador carga 0,7, limite 0,15. Resultado: elas nascem longe umas das outras e nunca enchem o teto.

### 12.6 Os que têm relógio próprio

| Quem | Quando o jogo tenta | O que precisa |
|---|---|---|
| **Espectros** | a cada 60 a 119 s | noite; jogador no nível do mar ou acima e vendo o céu; dificuldade regional maior que um sorteio de 0 a 3; e um sorteio de 1 até "tiques desde o último sono" que dê 72.000 ou mais (com 4 noites a chance é 25%; com 6, 50%). Nascem 20 a 34 blocos acima da cabeça. Grupo de 1 a 2 no Fácil, 1 a 3 no Padrão, 1 a 4 no Difícil |
| **Patrulha** | a cada 10 a 11 min, de dia | só depois do 5º dia do mundo; passa 1 em 5; escolhe um jogador ao acaso que não esteja perto de vila; nasce de 24 a 47 blocos em cada eixo. Tamanho: dificuldade regional arredondada para cima + 1; o primeiro é o capitão |
| **Gatos** | a cada 60 s | sorteia um ponto de 8 a 31 blocos do jogador; vila com mais de 4 camas ocupadas em 48 blocos e menos de 5 gatos. Em cabana do pântano, um gato preto se não houver nenhum a 16 blocos |
| **Cerco de zumbis** | à meia-noite (tique 18.000) | 1 noite em 10, com jogador dentro de uma vila; detalhes em 12.19 |
| **Mercador ambulante** | uma vez por dia | 25% de chance, que sobe para 50% e 75% a cada dia de falha, e ainda precisa passar em 1 de 10; detalhes em 12.21 |

### 12.7 Quando somem

- Sem jogador a 32 blocos por mais de 30 s, a criatura comum passa a ter 1 chance em 800 por tique de sumir (dura uns 40 s em média).
- A mais de 128 blocos do jogador mais próximo some na hora (peixes, a mais de 64).
- **Escondida:** a conta dos 30 s corre três vezes mais rápido para monstros em lugar claro (luz acima de 12) e para ilagres: 10 s.
- **Nunca somem:** com nome dado por etiqueta, domadas, montadas em alguma coisa, vindas de balde, nascidas com estrutura, com item apanhado do chão ou que ganharam equipamento (por exemplo, de um ejetor). Animais, aldeões e golens também não somem.
- Zumbi com cabeça, armadura ou espada que **nasceu** com ele some normalmente. Só conta o que foi apanhado depois.
- **Escondida:** endermite some em 2 minutos, mesmo que você fique olhando. Galinha com zumbi bebê em cima some como monstro.
- No **Pacífico** o jogo apaga os monstros na hora. Ficam: piglin, shulker, náutilo-zumbi, cavalo-zumbi e cavalo-esqueleto, cubo de enxofre, camelo-cascoso e todos os neutros que são animais. Hoglin e piglin bárbaro não ficam.
- Parada por mais de 5 s sem jogador num raio de 32 blocos, a criatura deixa de passear para economizar processamento. Exceções que nunca param: golem de ferro, golem de cobre, aldeão, axolote, camelo, sapo, cabra, farejador, hoglin, zoglin, piglins, sentinela e vórtice.

### 12.8 Equipamento com que nascem

"Mult" é o multiplicador da dificuldade regional (capítulo 3): 0 no começo do mundo, até 1 num lugar habitado há muito tempo no Difícil.

- **Armadura** (zumbis e esqueletos): 15% × mult. O material sai assim: couro 23,6%, cobre 32,2%, ouro 33,3%, malha 9,7%, ferro 1,1%, diamante 0,04%. As peças entram na ordem capacete, peitoral, calça, botas, e a cada uma há 25% de parar por ali (10% no Difícil). Por isso é comum ver zumbi só de capacete e raro vê-lo completo.
- **Arma do zumbi:** 1% no Fácil e no Padrão, 5% no Difícil. De cada 6: uma espada de ferro, uma lança de ferro, quatro pás de ferro.
- **Encantada:** arma 25% × mult; cada peça de armadura 50% × mult.
- **Pegar itens do chão:** 55% × mult dos zumbis e esqueletos conseguem.
- **Quebrar portas:** 10% × mult dos zumbis, e só no Difícil a porta quebra de verdade (cerca de 10 s batendo).
- **Halloween (31/10):** 25% dos zumbis e esqueletos sem capacete usam abóbora esculpida (uma em dez delas acesa). Ela nunca cai.
- **Queda:** cada peça com que a criatura nasceu tem 8,5% de cair, +1 ponto por nível de Saque, com desgaste ao acaso. O que ela apanhou do chão cai sempre e inteiro. Cada peça que a criatura usa vale mais 1 a 3 de experiência.
- Fixos: esqueletos com arco; esqueleto-wither com espada de pedra; piglin-zumbificado com espada de ouro (5% com lança); piglin com besta 50%, espada 45%, lança 5%, e cada peça de ouro com 10%; bárbaro com machado de ouro; saqueador com besta (1 em 300 com Perfuração I); vindicador com machado de ferro; obsessor com espada de ferro que não cai; bruxa sem nada.
- **Afogado:** 10% nascem armados: 10 em 16 com tridente, 6 em 16 com vara de pescar. 3% trazem uma concha de náutilo na outra mão, que sempre cai.
- **Gélido:** 25% com bola de gelo na mão.
- **Raposa:** 20% com algo na boca: esmeralda 5%, ovo 15%, pé ou pele de coelho 20%, trigo 20%, couro 20%, pena 20%.

**Como escolhem o que apanham.** Arma: primeiro a preferida da espécie, depois a de maior dano, a mais encantada, a menos gasta e a que tem nome. Armadura: mais proteção, mais dureza, mais encantamentos, menos gasta, com nome. Esqueletos nunca trocam arco por outra coisa e não pegam lança. Zumbis não pegam bolsa de tinta brilhante. Itens cosméticos (cabeças, abóbora) só são vestidos se a cabeça estiver livre. O dano da arma soma ao da criatura, e a dificuldade entra depois: Difícil ×1,5; Fácil metade + 1.

### 12.9 Líderes, reforços e montarias combinadas

- **Zumbi líder (escondida):** 5% × mult nascem com 40 a 100 de vida e chamam reforços com muito mais frequência (+50 a 75 pontos). Não há sinal visual nenhum.
- **Reforços:** só no Difícil. Um zumbi ferido pode fazer outro nascer de 7 a 40 blocos dele, no escuro e sem jogador a 7 blocos. A chance base é de 0 a 10%, e cada uso tira 5 pontos dos dois.
- Zumbis nascem com 0 a 5% de resistência a empurrão e enxergam mais longe com o mult (até 1,5 vez a mais).
- **Escondida:** toda criatura nasce com o alcance de visão um pouco sorteado (em geral até 11,5% para mais ou para menos) e 5% nascem canhotas: seguram a arma do outro lado.

| Combinação | Chance | Detalhe |
|---|---|---|
| Zumbi bebê | 5% dos zumbis | o grupo inteiro sai igual |
| Jóquei de galinha | bebê: 5% monta uma galinha livre a 5 blocos; senão, 5% nasce com uma | a galinha segue as ordens do bebê; também com cascoso, afogado, gélido, aldeão zumbi e piglin-zumbificado |
| Jóquei de aranha | 1% das aranhas | esqueleto em cima; é ele quem escolhe o caminho e procura sombra. Em água de 2 blocos de fundo os dois se separam para sempre |
| Aranha com efeito | 10% × mult, só no Difícil | o grupo ganha para sempre Velocidade 40%, Força 20%, Regeneração 20% ou Invisibilidade 20%; na invisível só se veem os olhos |
| Cavaleiro cascoso | 10% dos cascosos naturais | camelo-cascoso com um cascoso de lança de ferro na frente e um ressecado atrás |
| Cavaleiro zumbi | todo cavalo-zumbi natural | zumbi com lança de ferro |
| Afogado montado | 50% dos afogados adultos com tridente, fora de rio | em cima de um náutilo-zumbi |
| Marchador com piglin-zumbificado | 1 em 30 | o marchador vem com sela e o cavaleiro com fungo distorcido no graveto |
| Marchador com filhote | 1 em 10 dos que sobram | |
| Bebê piglin em hoglin bebê | brincadeira | até 3 empilhados |
| Cavaleiros-esqueleto | raio em trovoada | a armadilha está no capítulo 14 |

### 12.10 Domar, reproduzir, crescer, curar

**Domar**

| Criatura | Como | Chance por vez |
|---|---|---|
| Lobo | osso | 1 em 3 |
| Gato | bacalhau ou salmão crus | 1 em 3 |
| Papagaio | sementes de trigo, melancia, abóbora, beterraba, plantocha ou vagem de planta-jarro | 1 em 10 |
| Cavalo, burro, mula, lhama | montar de mão vazia até ele parar de derrubar | o temperamento começa baixo e sobe 5 a cada tentativa; comida acelera |
| Náutilo e náutilo-zumbi | baiacu ou balde de baiacu | 1 em 3 |
| Cavalo-zumbi | montar; cogumelo vermelho ajuda | como o cavalo |
| Jaguatirica (confiança) | bacalhau ou salmão crus, sem se mexer | 1 em 3 |
| Raposa (confiança) | só o filhote de duas raposas que **você** cruzou | sempre |

**Reproduzir.** Dê a comida certa a dois adultos a até 8 blocos um do outro. Eles se encontram, em 2,5 s nasce o filhote e caem 1 a 7 de experiência. Os pais esperam 5 minutos. O filhote cresce em 20 minutos (farejador 40) e cada comida corta 10% do tempo que falta. Um **dente-de-leão dourado** dado ao filhote o impede de crescer para sempre; outro desfaz.

| Criatura | Comida | Particularidade |
|---|---|---|
| Vaca, mooshroom, ovelha, cabra | trigo | ovelha: a cor do filhote mistura as dos pais quando existe tinta que as una; se não, sorteia uma |
| Porco | cenoura, batata, beterraba | |
| Galinha | sementes (trigo, melancia, abóbora, beterraba, plantocha), vagem de planta-jarro | |
| Lobo (domado) | carnes cruas e assadas, peixes, ensopado de coelho | com a vida cheia |
| Gato (domado), jaguatirica | bacalhau ou salmão crus | |
| Cavalo, burro | maçã dourada ou cenoura dourada | cavalo + burro = mula, que não reproduz |
| Lhama | fardo de feno | |
| Coelho | cenoura, cenoura dourada, dente-de-leão | |
| Tartaruga | erva-marinha | volta à praia onde nasceu e bota de 1 a 4 ovos |
| Panda | bambu | exige bambu plantado perto (caixa de 7×3×7) |
| Raposa | bagas doces ou brilhantes | |
| Abelha | qualquer flor | |
| Marchador | fungo distorcido | |
| Hoglin | fungo carmesim | mesmo sendo hostil |
| Sapo | bola de slime | bota ovos na água |
| Camelo | cacto | |
| Farejador | semente de plantocha | solta um ovo |
| Tatu | olho de aranha | |
| Axolote | balde de peixe tropical | 1 em 1.200 filhotes nasce azul |
| Náutilo (domado) | peixes | |

O filhote segue o adulto mais próximo a até 8 blocos e desiste se ele passar de 16. Filhotes fazem o mesmo som, cerca de 50% mais agudo. Filhotes de monstro nunca crescem.

**Curar com comida (pontos de vida)**

| Quem | Quanto |
|---|---|
| Lobo | baiacu e peixe tropical 2; frango, carneiro, bacalhau e salmão crus 4; bife, porco e coelho crus 6; carne podre 8; bacalhau e coelho assados 10; frango, carneiro e salmão assados 12; bife e costeleta de porco assada 16; ensopado de coelho 20 |
| Gato | 2 por peixe |
| Cavalo, burro, mula | açúcar 1; trigo 2; maçã e cenoura 3; cenoura dourada 4; maçã dourada 10; fardo de feno 20 |
| Lhama | trigo 2; fardo 10 |
| Camelo | cacto 2 |
| Camelo-cascoso | pé de coelho 2 |
| Cavalo-zumbi | cogumelo vermelho 3 |
| Golem de ferro | lingote de ferro 25 |
| Ghast feliz | nada; recupera sozinho 1 a cada 30 s, ou 1 por segundo entre Y 187 e 196 (altura das nuvens) ou com chuva ou neve, a céu aberto |

Cavalos, camelos e parentes também recuperam 1 de vida sozinhos, com 1 chance em 900 por tique.

**Filhotes no nascimento natural:** 5% a partir do segundo do grupo; 20% para cavalo e panda; 50% para marchador; raposa e axolote a partir do terceiro; coelho, urso-polar e jaguatirica: do segundo em diante são sempre filhotes; lobo nunca; hoglin 20%; piglin 20%.

### 12.11 Transformações

| De | Para | Como |
|---|---|---|
| Zumbi | Afogado | 30 s com a cabeça na água + 15 s tremendo |
| Cascoso e Gélido | Zumbi | igual; depois pode virar afogado |
| Zumbi e Afogado | Gélido | 7 s dentro de neve em pó + 15 s tremendo |
| Cascoso | Zumbi | também em neve em pó |
| Esqueleto | Errante | 7 s + 15 s em neve em pó |
| Aldeão morto por zumbi | Aldeão Zumbi | 0% no Fácil, 50% no Padrão, 100% no Difícil |
| Aldeão Zumbi | Aldeão | Fraqueza + maçã dourada comum; 3 a 5 min; até 14 barras de ferro ou metades de cama a 4 blocos aceleram (só uns 4%) |
| Aldeão | Bruxa | raio a até 4 blocos |
| Porco | Piglin-Zumbificado | raio |
| Creeper | Creeper carregado | raio |
| Mooshroom vermelha ↔ marrom | | raio |
| Mooshroom | Vaca | tosar com tesoura (solta 5 cogumelos) |
| Piglin e Piglin Bárbaro | Piglin-Zumbificado | 15 s fora do Nether |
| Hoglin | Zoglin | 15 s fora do Nether |
| Girino | Sapo | 20 min |
| Slime, cubo de magma | 2 a 4 menores | ao morrer, se não for do tamanho mínimo |

Quem se transforma volta com a vida cheia e guarda nome, efeitos, laço e equipamento. **Escondida:** qualquer peça de armadura de couro impede as conversões por neve em pó.

### 12.12 Quem foge, quem briga, quem caça

**Fogem de:**

| Quem | De quem | Distância |
|---|---|---|
| Esqueletos | lobo | 6 |
| Creeper | gato e jaguatirica | 6 |
| Espectro | gato (cancela o mergulho) | 16 |
| Aranha e aranha-das-cavernas | tatu que não esteja enrolado | 6 |
| Gato e jaguatirica ariscos | jogador | 7 a 16 |
| Peixes | jogador | 8 |
| Golfinho | guardiões | 8 |
| Ilagres | rangente | 8 |
| Invocador | jogador | 8 |
| Raposa | jogador que não esteja agachado, lobo, urso-polar | 16 / 8 |
| Coelho | jogador, lobo, monstros | 8 / 10 / 4 |
| Hoglin | fungo distorcido, portal do Nether, âncora de renascimento | 7 |
| Piglin | fogo das almas (tocha, lampião, fogueira), piglin-zumbificado, zoglin | 8 |
| Aldeão e mercador | zumbis, ilagres, obsessor, zoglin, devastador | 8 a 15 |
| Lobo selvagem | lhama forte | 24 |

**Quem apanha revida.** Todo golpe, flecha ou explosão com dono transforma o dono em alvo, mesmo que os dois sejam monstros: é a base das fazendas de disco (esqueleto que acerta creeper). Em bando revidam piglins, piglins-zumbificados, lobos, abelhas, golfinhos, zumbis, blazes, traças e obsessores: bater em um chama os outros.
Nunca revidam: axolote, gato, rangente, guardiões, dragão, sapo, raposa, cabra, jaguatirica, espectro, baiacu, golem de neve, ghast e cubos.

**Caçam:**

| Caçador | Presa |
|---|---|
| Lobo | ovelha, coelho, raposa, filhote de tartaruga; esqueletos sempre |
| Raposa | galinha, coelho, peixes, filhote de tartaruga |
| Gato e jaguatirica ariscos | galinha (jaguatirica), coelho (gato), filhote de tartaruga |
| Axolote | peixes, lulas, girinos, afogado, guardiões |
| Urso-polar | raposa |
| Sapo | slime e cubo de magma pequenos |
| Náutilo | baiacu |
| Enderman | endermite |
| Guardião | lulas e axolote |
| Golem de ferro | todo monstro, menos creeper |
| Golem de neve | todo monstro |
| Piglin | hoglin, esqueleto-wither, Wither |
| Wither | quase tudo que não seja morto-vivo |
| Zoglin | tudo, menos creeper e ghast |

**Sentidos.** A maioria enxerga a 16 blocos e precisa de linha de visão; zumbi 35, enderman 64, ghast 64, blaze 48, piglin bárbaro 12, saqueador 32 a 64. Depois de perder o alvo de vista, desiste em 3 s. Agachar corta a distância para 80%; Invisibilidade corta para 7% (mais se houver armadura vestida); a cabeça da própria espécie corta pela metade para zumbi, esqueleto, creeper e piglin. A sentinela é cega e usa som e cheiro.

### 12.13 Quem nasce em cada bioma

O número é o **peso** no sorteio da categoria; entre parênteses, quantas o jogo tenta pôr no grupo. Chance de sair uma criatura = peso dela ÷ soma dos pesos.

**Lista comum de monstros**, usada em quase toda a Superfície: aranha 100 (4), esqueleto 100 (4), creeper 100 (4), slime 100 (4, e só onde a regra do slime deixa), zumbi 95 (4), enderman 10 (1–4), aldeão zumbi 5 (1), bruxa 5 (1).

| Bioma | O que muda na lista de monstros |
|---|---|
| Planície (e de girassóis), savana, planalto de savana, savana das ventanias | zumbi 90; **cavalo-zumbi 5 (1)** |
| Deserto | zumbi 19, aldeão zumbi 1, esqueleto 50; **cascoso 80 (4)**, **ressecado 50 (4)** |
| Pântano e manguezal | esqueleto 70; **pantanoso 30 (4)**; um slime a mais, peso 1 (1) |
| Planície nevada | zumbi 90, cavalo-zumbi 5 (1), esqueleto 20; **errante 80 (4)**, **gélido 10 (4)** |
| Picos de gelo | esqueleto 20; errante 80 (4), gélido 25 (4) |
| Picos pontiagudos e encostas nevadas | errante 95 (4), gélido 10 (4) |
| Picos congelados | errante 95 (4), gélido 25 (4) |
| Oceano congelado (raso e profundo) | errante 95 (4), gélido 25 (4), afogado 5 (1) |
| Rio congelado | errante 95 (4), gélido 25 (4), afogado 1 (1) |
| Cavernas de gelo | esqueleto 90, errante 10 (4), gélido 50 (4), zumbi 50 |
| Rio | **afogado 100 (1)** |
| Demais oceanos | afogado 5 (1) |
| Cavernas de espeleotemas | afogado 95 (4) |
| Cavernas de enxofre | lista própria: **cubo de enxofre 100 (2–4)**, creeper 50 (2), esqueleto 50 (2), zumbi 50 (2), slime 25 (1), aranha-das-cavernas 20 (1), enderman 10 (1), aldeão zumbi 5 (1), bruxa 1 (1) |
| Taiga de pinheiros antigos | zumbi 100, **aldeão zumbi 25** |
| Selva e selva de bambu | jaguatirica 2 (1–3 e 1) |
| Campos de cogumelos, profundezas sombrias, o vazio | nenhum monstro |
| Descampado do Nether | piglin-zumbificado 100 (4), ghast 50 (4), piglin 15 (4), cubo de magma 2 (4), enderman 1 (4) |
| Floresta carmesim | hoglin 9 (3–4), piglin 5 (3–4), piglin-zumbificado 1 (2–4) |
| Floresta distorcida | enderman 1 (4) |
| Vale de areia das almas | ghast 50 (4), esqueleto 20 (5), enderman 1 (4) |
| Deltas de basalto | cubo de magma 100 (2–5), ghast 40 (1) |
| Todos os cinco do End | enderman 10 (4) |

**Lista comum de animais:** ovelha 12 (4), porco 10 (4), galinha 10 (4), vaca 8 (4).

| Bioma | Animais |
|---|---|
| Planície e de girassóis | comum + cavalo 5 (2–6), burro 1 (1–3) |
| Savana, savana das ventanias | comum + tatu 10 (2–3), cavalo 1 (2–6), burro 1 (1) |
| Planalto de savana | o da savana + lhama 8 (4), lobo 8 (4–8) |
| Floresta | comum + lobo 5 (4) |
| Floresta de flores | comum + coelho 4 (2–3) |
| Floresta salpicada | comum + coelho 4 (2–4), raposa 4 (2–4) |
| Florestas de bétulas e floresta escura | comum |
| Taigas (comum, nevada, de pinheiros e de abetos antigos) | comum + lobo 8 (4), raposa 8 (2–4), coelho 4 (2–3) |
| Selva | comum + galinha 10 (4) de novo, papagaio 40 (1–2), panda 1 (1–2) |
| Selva de bambu | igual, com **panda 80 (1–2)** |
| Selva esparsa | comum + galinha 10 (4) de novo, lobo 8 (2–4) |
| Pântano | comum + sapo 10 (2–5) |
| Manguezal | só sapo 10 (2–5) |
| Colinas e floresta das ventanias | comum + lhama 5 (4–6) |
| Terras áridas e erodidas | comum + tatu 6 (1–2) |
| Terras áridas florestadas | comum + tatu 6 (1–2), lobo 2 (4–8) |
| Deserto | coelho 12 (2–3), camelo 1 (1) |
| Planície nevada e picos de gelo | coelho 10 (2–3), urso-polar 1 (1–2) |
| Oceanos congelados | urso-polar 1 (1–2) |
| Bosque | coelho 8 (2–3), raposa 4 (2–4), lobo 1 (1) |
| Encostas nevadas | cabra 5 (1–3), coelho 4 (2–3) |
| Picos congelados e pontiagudos | cabra 5 (1–3) |
| Pradaria | coelho 2 (2–6), ovelha 2 (2–4), burro 1 (1–2) |
| Cerejal | porco 1 (1–2), coelho 2 (2–6), ovelha 2 (2–4) |
| Praia | tartaruga 5 (2–5) |
| Campos de cogumelos | mooshroom 8 (4–8) |
| Todo o Nether | marchador 60 (1–2) |

A chance de um chunk novo já nascer com animais é 10%, menos nas planícies nevadas e picos de gelo (7%), terras áridas florestadas (4%) e terras áridas (3%).

| Água | Lulas, golfinhos e náutilos | Cardumes |
|---|---|---|
| Rio | lula 2 (1–4) | salmão 5 (1–5) |
| Oceano e profundo | náutilo 5 (1), lula 1 (1–4), golfinho 1 (1–2) | bacalhau 10 (3–6) |
| Oceano frio | lula 3 (1–4), náutilo 2 (1) | bacalhau 15 (3–6), salmão 15 (1–5) |
| Oceano congelado | náutilo 2 (1), lula 1 (1–4) | salmão 15 (1–5) |
| Oceano morno | lula 10 (1–2), náutilo 5 (1), golfinho 2 (1–2) | peixe tropical 25 (8), bacalhau 15 (3–6), baiacu 5 (1–3) |
| Oceano morno profundo | lula 8 (1–4), náutilo 5 (1), golfinho 2 (1–2) | peixe tropical 25 (8), bacalhau 8 (3–6), baiacu 5 (1–3) |
| Oceano quente | lula 10 (4), náutilo 5 (1), golfinho 2 (1–2) | peixe tropical 25 (8), baiacu 15 (1–3) |
| Manguezal e cavernas verdejantes | — | peixe tropical 25 (8) |

No escuro das cavernas alagadas nasce lula-brilhante (4–6; 2–4 nas cavernas de gelo) e, só nas cavernas verdejantes, axolote (4–6). Morcego nasce em quase tudo (grupo de 8), menos nas profundezas sombrias.

### 12.14 Tabela de todas as criaturas

Como ler: vida em pontos (2 = um coração). Dano no Padrão; no Fácil é metade + 1 (nunca mais que o do Padrão) e no Difícil 1,5 vez. Velocidade é o atributo, não blocos por segundo. `*` = só se um jogador matou. Quase todo número que varia cresce com Saque (+0 a 1 por nível); as chances raras de 2,5% sobem 1 ponto por nível.

**Passivas**

| Criatura | Altura × largura | Vida | Dano no Padrão | Veloc. | O que cai |
|---|---|---|---|---|---|
| Vaca | 1,4 × 0,9 | 10 | — | 0,2 | couro 0–2, bife 1–3 |
| Porco | 0,9 × 0,9 | 10 | — | 0,25 | costeleta 1–3 |
| Ovelha | 1,3 × 0,9 | 8 | — | 0,23 | 1 lã da cor dela (se não estiver tosada), carneiro 1–2 |
| Galinha | 0,7 × 0,4 | 4 | — | 0,25 | pena 0–2, 1 frango |
| Coelho | 0,5 × 0,4 | 3 | — | 0,3 | pele 0–1, 1 coelho; pé de coelho 10%* |
| Mooshroom | 1,4 × 0,9 | 10 | — | 0,2 | couro 0–2, bife 1–3 |
| Cavalo | 1,6 × 1,3965 | 15–30 | — | 0,1125–0,3375 | couro 0–2 |
| Burro | 1,5 × 1,3965 | 15–30 | — | 0,1125–0,3375 | couro 0–2 |
| Mula | 1,6 × 1,3965 | 15–30 | — | 0,1125–0,3375 | couro 0–2 |
| Cavalo-Esqueleto | 1,6 × 1,3965 | 15 | — | 0,2 | osso 0–2 |
| Cavalo-Zumbi | 1,6 × 1,3965 | 25 | — | — | carne podre 2–3 |
| Camelo | 2,375 × 1,7 | 32 | — | 0,09 | nada |
| Camelo-Cascoso | 2,375 × 1,7 | 32 | — | 0,09 | carne podre 2–3 |
| Gato | 0,7 × 0,6 | 10 | — | 0,3 | linha 0–2 |
| Jaguatirica | 0,7 × 0,6 | 10 | 3 | 0,3 | nada |
| Papagaio | 0,9 × 0,5 | 6 | — | 0,2 | pena 1–2 |
| Morcego | 0,9 × 0,5 | 6 | — | 0,7 | nada |
| Lula | 0,8 × 0,8 | 10 | — | 0,7 | bolsa de tinta 1–3 |
| Lula-Brilhante | 0,8 × 0,8 | 10 | — | 0,7 | tinta brilhante 1–3 |
| Bacalhau | 0,3 × 0,5 | 3 | — | 0,7 | 1 bacalhau; farinha de osso 5% |
| Salmão | 0,2 / 0,4 / 0,6 | 3 | — | 0,7 | 1 salmão; farinha de osso 5% |
| Peixe Tropical | 0,4 × 0,5 | 3 | — | 0,7 | 1 peixe tropical; farinha de osso 5% |
| Baiacu | 0,35 / 0,49 / 0,7 | 3 | 2–3 + Veneno | 0,7 | 1 baiacu; farinha de osso 5% |
| Girino | 0,3 × 0,4 | 6 | — | 1 | nada |
| Tartaruga | 0,4 × 1,2 | 30 | — | 0,25 | erva-marinha 0–2; tigela se for raio |
| Sapo | 0,5 × 0,5 | 10 | 10 (só em cubos) | 1 | nada |
| Axolote | 0,42 × 0,75 | 14 | 2 | 1 | nada |
| Tatu | 0,65 × 0,7 | 12 | — | 0,14 | nada (escama a cada 5–10 min viva) |
| Farejador | 1,75 × 1,9 | 14 | — | 0,1 | nada |
| Sereno | 0,6 × 0,35 | 20 | — | 0,1 | o que estiver carregando |
| Marchador | 1,7 × 0,9 | 20 | — | 0,175 | linha 2–5 |
| Ghast Feliz | 4 × 4 | 20 | — | 0,05 | nada |
| Aldeão | 1,95 × 0,6 | 20 | — | 0,5 | nada |
| Mercador Ambulante | 1,95 × 0,6 | 20 | — | 0,7 | poção ou leite que estiver bebendo |
| Golem de Neve | 1,9 × 0,7 | 4 | 3 em blaze | 0,2 | bola de neve 0–15 |
| Golem de Cobre | 0,98 × 0,49 | 12 | — | 0,2 | lingote de cobre 1–3 |
| Cubo de Enxofre | 0,98 × 0,98 | 8 / 4 | — | — | o bloco engolido |

**Neutras**

| Criatura | Altura × largura | Vida | Dano no Padrão | Veloc. | O que cai |
|---|---|---|---|---|---|
| Lobo | 0,85 × 0,6 | 8 (domado 40) | 4 | 0,3 | nada |
| Abelha | 0,5 × 0,55 | 10 | 2 + Veneno 10 s | 0,3 | nada |
| Raposa | 0,7 × 0,6 | 10 | 2 | 0,3 | o que tiver na boca |
| Cabra | 1,3 × 0,9 | 10 | 2 (filhote 1) | 0,2 | chifre, ao bater em bloco duro |
| Lhama | 1,87 × 0,9 | 15–30 | 1 | 0,175 | couro 0–2 |
| Panda | 1,25 × 1,3 | 20 (fraco 10) | 6 (agressivo) ou 2 | 0,15 | 1 bambu |
| Urso-Polar | 1,4 × 1,4 | 30 | 6 | 0,25 | bacalhau 0–2 (75%) ou salmão 0–2 |
| Golfinho | 0,6 × 0,9 | 10 | 3 | 1,2 | bacalhau 0–1 |
| Golem de Ferro | 2,7 × 1,4 | 100 | 7,5–21,5 | 0,25 | lingote de ferro 3–5, papoula 0–2 |
| Náutilo | 0,95 × 0,875 | 15 | 3 | 1 | concha de náutilo 5%* |
| Náutilo-Zumbi | 0,95 × 0,875 | 15 | 3 | 1,1 | carne podre 0–3* |
| Enderman | 2,9 × 0,6 | 40 | 7 | 0,3 | pérola de ender 0–1 (mais o bloco nas mãos) |
| Aranha | 0,9 × 1,4 | 16 | 2 | 0,3 | linha 0–2; olho 1 em 3* |
| Aranha-das-Cavernas | 0,5 × 0,7 | 12 | 2 + Veneno 7 s | 0,3 | linha 0–2; olho 1 em 3* |
| Piglin | 1,95 × 0,6 | 16 | espada 8, besta 3–5, mão 5 | 0,35 | só equipamento e inventário |
| Piglin-Zumbificado | 1,95 × 0,6 | 20 | 8 com espada | 0,23 | carne podre 0–1, pepita 0–1; lingote de ouro 2,5%* |

**Hostis**

| Criatura | Altura × largura | Vida | Dano no Padrão | Veloc. | O que cai |
|---|---|---|---|---|---|
| Zumbi | 1,95 × 0,6 | 20 | 3 | 0,23 | carne podre 0–2; ferro, cenoura ou batata 2,5%* |
| Aldeão Zumbi | 1,95 × 0,6 | 20 | 3 | 0,23 | igual ao zumbi |
| Cascoso | 1,95 × 0,6 | 20 | 3 + Fome | 0,23 | carne podre 0–2; 2,5%* como o zumbi |
| Afogado | 1,95 × 0,6 | 20 | 3; tridente 8 | 0,23 | carne podre 0–2; lingote de cobre 11%* |
| Gélido | 1,95 × 0,6 | 24 | 3 + Congelamento 3 s | 0,21 | carne podre 0–2, bola de gelo 0–3 |
| Esqueleto | 1,99 × 0,6 | 20 | flecha 3–5 | 0,25 | flecha 0–2, osso 0–2 |
| Errante | 1,99 × 0,6 | 20 | flecha 3–5 + Lentidão 30 s | 0,25 | flecha 0–2, osso 0–2; flecha de Lentidão 0–1* |
| Pantanoso | 1,99 × 0,6 | 16 | flecha 3–5 + Veneno 4 s | 0,25 | flecha 0–2, osso 0–2; flecha de Veneno 0–1*; 2 cogumelos com tesoura |
| Ressecado | 1,99 × 0,6 | 16 | flecha 3–5 + Fraqueza 30 s | 0,25 | flecha 0–2, osso 0–2; flecha de Fraqueza 0–1* |
| Esqueleto-Wither | 2,4 × 0,7 | 20 | 8 + Decomposição 10 s | 0,25 | carvão (1 em 3), osso 0–2; crânio 2,5%* |
| Creeper | 1,7 × 0,6 | 20 | explosão até 43 (carregado 85) | 0,25 | pólvora 0–2; disco se morto por esqueleto |
| Bruxa | 1,95 × 0,6 | 26 | poções | 0,25 | redstone 4–8 e 1 a 3 sorteios de pó de pedra-luminosa, açúcar, olho, frasco, pólvora ou graveto, 0–2 cada |
| Slime | 2,08 / 1,04 / 0,52 de lado | 16 / 4 / 1 | 4 / 2 / 0 | 0,3 | bola de slime 0–2 (só o pequeno) |
| Cubo de Magma | 2,08 / 1,04 / 0,52 de lado | 16 / 4 / 1 | 6 / 4 / 3 | 0,2 | creme de magma 1 em 4 (menos o pequeno) |
| Traça | 0,3 × 0,4 | 8 | 1 | 0,25 | nada |
| Endermite | 0,3 × 0,4 | 8 | 2 | 0,25 | nada |
| Espectro | 0,5 × 0,9 | 20 | 2 | 0,7 | membrana 0–1* |
| Guardião | 0,85 × 0,85 | 30 | laser 6 | 0,5 | fragmento de prismarinho 0–2; bacalhau 40%, cristais 40%; peixe 2,5%* |
| Guardião-Mestre | 1,9975 × 1,9975 | 80 | laser 8 | 0,3 | como o guardião; 1 esponja úmida*; molde de ferraria da Maré 20% |
| Blaze | 1,8 × 0,6 | 20 | bola 5, contato 6 | 0,23 | vara 0–1* |
| Ghast | 4 × 4 | 10 | bola 6 + explosão | 0,7 | lágrima 0–1, pólvora 0–2 |
| Hoglin | 1,4 × 1,3965 | 40 | 3–8 | 0,3 | costeleta 2–4, couro 0–1 |
| Zoglin | 1,4 × 1,3965 | 40 | 3–8 | 0,3 | carne podre 1–3 |
| Piglin Bárbaro | 1,95 × 0,6 | 50 | 13 | 0,35 | só o machado |
| Shulker | 1 / 1,2 / 2 | 30 | 4 + Levitação 10 s | — | casco 50% (+6,25 por Saque) |
| Vórtice | 1,77 × 0,6 | 30 | 1 + empurrão | 0,63 | vara de vórtice 1–2* |
| Rangente | 2,7 × 0,9 | 1 | 3 | 0,4 | nada |
| Saqueador | 1,95 × 0,6 | 24 | 3–5 | 0,35 | capitão: 1 frasco sombrio e o estandarte |
| Vindicador | 1,95 × 0,6 | 24 | 13 | 0,35 | esmeralda 0–1* |
| Invocador | 1,95 × 0,6 | 24 | presas 6 | 0,5 | 1 totem da imortalidade; esmeralda 0–1* |
| Obsessor | 0,8 × 0,4 | 14 | 9 | 0,7 | nada |
| Devastador | 2,2 × 1,95 | 100 | 12, rugido 6 | 0,3 | 1 sela |
| Sentinela | 2,9 × 0,9 | 500 | 30; estrondo 10 | 0,3 | 1 catalisador de sculk |
| Wither | 3,5 × 0,9 | 300 | crânio 8, explosão inicial até 69 | 0,6 | 1 estrela do Nether |
| Dragão de Ender | 8 × 16 | 200 | cabeça 10, asas 5, bafo 3/s | 0,7 | ovo na primeira vez; experiência |

Também existem no código, sem nascer sozinhos: **Gigante** (zumbi de 12 blocos de altura, 100 de vida, 50 de dano), **Ilusionista** (some e cria quatro cópias, atira com arco e cega), **Coelho Assassino** (8 de dano, 8 de armadura, persegue jogador e lobo) e **Manequim** (boneco com skin de jogador, por comando).

### 12.15 O que cada criatura faz

**Animais de fazenda**

- **Vaca, porco e galinha** têm três variantes por clima (temperado, quente, frio). O filhote herda a de um dos pais, meio a meio. Todos correm uns 5 s quando apanham e seguem quem segura a comida deles a até 6 blocos, até a distância passar de 10.
- **Vaca e mooshroom:** balde vazio vira leite, sem limite. Mooshroom com tigela dá ensopado de cogumelo; a marrom, depois de comer uma flor pequena, dá um ensopado suspeito com o efeito da flor.
- **Ovelha:** nasce com cor sorteada pelo clima. No temperado: branca 81,8%, preta, cinza e cinza-clara 5% cada, marrom 3%, rosa 0,164%. No quente a comum é marrom; no frio, preta. Tosar dá 1 a 3 lãs. **A lã só volta quando ela come grama**: 1 chance em 1.000 por tique para o adulto, 1 em 50 para o filhote, que ainda cresce 1 minuto por mordida. O bloco de grama vira terra. Tingir a ovelha muda a cor para sempre e passa para os filhotes.
- **Galinha:** bota um ovo a cada 5 a 10 minutos, plana e não leva queda. Ovo arremessado: 1 em 8 choca um filhote, e 1 em 32 desses choca quatro. Galinha montada por zumbi bebê não bota.
- **Coelho:** anda pulando, sobe 2 blocos, come cenoura plantada (tira 1 estágio). A cor vem do bioma: neve 80% branco e 20% preto e branco; deserto dourado; no resto marrom 50%, sal e pimenta 40%, preto 10%.
- **Cabra:** aguenta 10 blocos de queda a mais, salta até 10 de altura a cada 30 a 60 s. Dá uma marrada em qualquer coisa parada a 4 a 16 blocos a cada 30 s a 5 min, com 9 blocos de empurrão. Se erra e bate em tronco, pedra, minério de carvão, cobre, ferro ou esmeralda, ou gelo compactado, perde um chifre (tem dois). 2% são **gritadoras**: dão marrada a cada 5 a 15 s e soltam outros quatro toques de chifre.

**Animais de estimação**

- **Lobo:** 9 pelagens, cada uma de um bioma. Selvagem é neutro e chama os outros numa caixa de 33×21×33. Domado: segue o dono a mais de 10 blocos, teleporta a mais de 12 (16 em luta), senta com um toque, ataca o que o dono atacar ou o que atacar o dono (menos creeper, ghast e outros lobos do dono). A altura do rabo mostra a vida. Aceita armadura de tatu, que absorve 64 pontos de dano e conserta com escama.
- **Gato:** 11 pelagens. Espanta creeper e espectro. Senta em baú (que não abre mais), cama e fornalha acesa. Se dormir com o dono, 70% das manhãs traz um presente: pé de coelho, pele de coelho, linha, carne podre, pena, frango cru ou membrana de espectro.
- **Papagaio:** cinco cores. Senta no ombro (um em cada), sai com queda, dano, água ou élitros. **Biscoito o mata.** Imita o som do monstro mais próximo a até 20 blocos: é um alarme. Dança perto de Jukebox.
- **Raposa:** noturna. Dorme de dia à sombra, bota um salto de até 4 blocos que passa por cima de cerca, carrega um item na boca, come o que tem na boca depois de 30 s e colhe bagas. Se segura um totem, ele funciona nela. Só confia em você se nasceu de uma cruza sua.
- **Abelha:** três por colmeia, longe dela no máximo 22 blocos. Leva 20 s numa flor, fertiliza até 10 plantas no caminho e passa 2 minutos dentro. Cada visita soma 1 de mel (1% soma 2). Cheia no nível 5: tesoura dá 3 favos, frasco dá mel. Fogueira embaixo (até 5 blocos) evita a raiva. Pica uma vez, perde o ferrão e morre em cerca de 1 min. Não sai à noite nem com chuva.
- **Axolote:** finge de morto (1 em 3) por 10 s para curar. Matar a presa dele com ele junto dá Regeneração e tira Exaustão. Fora da água seca em 5 min, a não ser que chova.
- **Sereno:** recebe um item da sua mão e cata iguais num raio de 32 blocos, entrega a você (segue a até 64) ou a um **bloco musical** tocado há menos de 30 s a até 16 blocos. Dança com Jukebox; se nessa hora ganhar um fragmento de ametista, duplica (espera de 5 min).
- **Panda:** personalidade vem de dois genes. Os nomes: normal, preguiçoso (deita e anda devagar), preocupado (treme na trovoada, foge), brincalhão (cambalhota), agressivo (revida até o fim), fraco (metade da vida, espirra mais) e marrom. Fraco e marrom só aparecem se os dois genes forem iguais; mutação 1 em 32. O espirro do filhote (1 em 6.000 por tique; fraco 1 em 500) assusta os adultos e às vezes solta uma bola de slime.
- **Urso-polar:** manso até você chegar perto do filhote; aí todos num raio de 20 atacam. Não reproduz.
- **Tatu:** enrola quando vê morto-vivo, ou jogador correndo, montado ou que bateu nele, a 7 blocos. Enrolado leva (dano − 1) ÷ 2. Pincel tira uma escama (gasta 16 de uso).
- **Farejador:** cheira e cava uma semente de plantocha ou vagem de planta-jarro a cada 8 min, só em terra, grama, barro, musgo e parecidos, e lembra os 20 últimos lugares. Vem do ovo achado em areia suspeita de ruína morna; o ovo choca em 20 min, ou em 10 sobre musgo.
- **Sapo:** come slime pequeno (solta bola) e cubo de magma pequeno (solta **anfibrilho**: temperado ocre, quente perolado, frio verdejante). Bota ovos na água; eclodem em 2 a 5 girinos em 3 a 10 min. A cor do sapo vem do bioma **onde o girino cresceu**.
- **Tartaruga:** guarda a praia onde nasceu e volta para botar ovos, que só racham à noite e levam 4 a 5 noites. Zumbis pisam neles de propósito a até 24 blocos. O filhote solta 1 escama ao crescer.
- **Golem de cobre:** nasce de abóbora esculpida sobre bloco de cobre (o bloco vira baú de cobre). Pega até 16 de um item do baú de cobre e guarda em baú de madeira que já tenha aquele item ou esteja vazio; procura em 65×17×65. Depois de 10 baús sem sucesso, passeia 7 s e esquece quais abriu. Oxida a cada 7 h a 7 h 40 min **mesmo fora de área carregada** e, no fim, vira estátua (que dá sinal de redstone pela pose). Favo encera; machado raspa e acorda.
- **Golem de neve:** dois blocos de neve + abóbora. Joga uma bola por segundo a até 10 blocos; derrete em bioma quente (temperatura acima de 1), no Nether, na chuva e na água. Deixa rastro de neve por onde anda, em qualquer bioma. Tesoura tira a abóbora.
- **Golem de ferro:** 4 blocos de ferro em T + abóbora. O que você montou nunca ataca você. O da vila ataca quem tem reputação de −100 ou menos com um aldeão próximo. Joga para cima, trinca a cada 25% de vida perdido, afunda na água e anda no fundo, 100% de resistência a empurrão (menos Projétil de Vento). De vez em quando oferece uma papoula a um aldeão bebê ou golem de cobre.

**Água**

- **Cardumes:** bacalhau até 9, salmão e tropical até 7. Salmão sobe cachoeira de 4 a 5 blocos. Peixe tropical tem 22 tipos comuns (90%) e 3.072 combinações raras de forma, desenho e duas cores.
- **Baiacu:** incha a 2 blocos de jogador ou criatura não aquática e envenena no toque.
- **Lula** solta tinta e foge ao apanhar. **Lula-brilhante** fica apagada por 5 s ao apanhar; ela parece iluminada, mas não dá luz.
- **Golfinho:** dá Dádiva Marinha a quem nada perto (9 blocos). Alimentado com peixe cru, guia até naufrágio ou ruína. Empurra itens soltos na água. Precisa de ar (4 min) e de água (seca em 2 min).
- **Guardião:** carrega um laser por 4 s em alvo a até 15 blocos com linha de visão e descansa 3 s. Quem bate nele de perto leva 2 de dano dos espinhos. Vive fora da água, pulando no lugar.
- **Guardião-mestre:** a cada minuto dá Exaustão III por 5 min a todos num raio de 50 blocos, com um fantasma na tela. Existem só três por monumento e não voltam a nascer.

**Mortos-vivos**

- Todos curam com Dano e se ferem com Cura; ignoram Veneno, Regeneração e afogamento; o Wither não os ataca. A maioria queima ao Sol (12.542 a 23.460 é seguro para eles). Capacete protege e gasta aos poucos. Queimando, põem fogo em quem batem: 30% × dificuldade regional.
- **Zumbi:** 35 blocos de visão, chama os outros do bando quando apanha (67×21×67). Procura aldeões **através de paredes**. Bate portas de madeira. Com lança, investe, recua e investe de novo.
- **Cascoso:** o golpe de mão vazia dá Fome por 7 s × dificuldade regional. Não queima.
- **Afogado:** de dia só ataca quem está na água. Com tridente atira de longe (8 de dano). O tridente cai 8,5% das vezes, com desgaste ao acaso.
- **Gélido:** anda sobre neve em pó, congela 3 s por golpe, joga bola de gelo a 16 blocos.
- **Esqueleto:** atira a até 15 blocos a cada 3 s (2 s no Difícil), anda de lado, recua se você chega perto. Foge de lobo. Errante, Pantanoso e Ressecado mudam o efeito da flecha; os dois últimos são mais lentos (4,5 s; 3,5 s no Difícil). Se levar outra flecha com efeito na mão secundária, usa aquela e não gasta.
- **Esqueleto-wither:** só na fortaleza do Nether. Decomposição por 10 s. Imune a fogo.
- **Espectro:** gira de 24 a 35 blocos acima, mergulha a cada 10 a 20 s. Membrana conserta élitros. **Escondida:** o tamanho dele pode ir de 0 a 64 por comando; cada passo aumenta 15% o corpo, e o dano passa a 6 + tamanho.
- **Piglin-zumbificado:** neutro; bater em um chama todos em volta e a raiva passa entre eles.

**Clássicos**

- **Creeper:** enxerga 16 blocos, para e acende a menos de 3, explode em 1,5 s, desiste se você passar de 7 ou sair da vista. Queda também adianta o pavio. Isqueiro e bola de fogo acendem. Se tinha efeito de poção, deixa uma nuvem dele. **Carregado** por raio: explosão dobrada; quem morre na explosão solta a **cabeça** (zumbi, esqueleto, esqueleto-wither, creeper, piglin), uma por explosão.
- **Morto por flecha de esqueleto**, o creeper solta um de 12 discos (13, cat, blocks, chirp, far, mall, mellohi, stal, strad, ward, 11, wait).
- **Aranha:** só é hostil com luz 11 ou menos (ou depois de provocada). Sobe parede, passa em teia, cabe em 1 bloco de altura. **Aranha-das-cavernas:** passa em meio bloco e envenena.
- **Enderman:** olhe para a cabeça dele por 5 tiques a até 64 blocos e ele ataca; abóbora esculpida na cabeça libera olhar. Enquanto é encarado de perto, fica parado. Pega e põe blocos naturais. Água e chuva ferem. **Nenhum projétil acerta**: ele se teleporta antes. Bote e carrinho o prendem.
- **Bruxa:** escolhe a poção: Lentidão a 8 blocos ou mais; Veneno se você tem 8 de vida ou mais; Fraqueza 25% das vezes a menos de 3; senão Dano. Bebe para respirar, resistir a fogo, se curar e correr. Só leva 15% do dano mágico.
- **Slime e cubo de magma:** andam pulando e se dividem em 2 a 4. O slime pequeno não fere. O cubo de magma nada em lava e leva dano de neve em pó.
- **Traça:** ferida e viva, acorda as que estão em blocos infestados perto. Entra em pedra e a infesta. **Endermite:** 5% das pérolas arremessadas.
- **Shulker:** camufla-se de bloco, com 20 de armadura fechado. O projétil persegue e dá Levitação 10 s. **Escondida:** se um projétil de shulker acerta outro shulker aberto, ele se teleporta e pode deixar uma cópia — é o único jeito de multiplicá-los. A chance cai com o número de shulkers a 8 blocos.
- **Vórtice:** salta até 15 blocos, atira Projéteis de Vento que não ferem muito mas empurram, apertam botões e abrem alçapões. Desvia flechas e quase todo projétil.
- **Rangente:** nasce do **coração de rangente** entre troncos de carvalho pálido, à noite, no Jardim pálido. Só anda quando ninguém olha. É invulnerável: bata nele e uma trilha leva ao coração, que é o alvo. Bater nele gera resina nos troncos. Some de dia.
- **Cubo de enxofre:** passivo. Engole um bloco e muda de comportamento em 13 jeitos conforme o material (quica, gruda, escorrega, esfria, explode com TNT). Tesoura devolve o bloco. O pequeno cresce com bola de slime.

**Nether**

- **Piglin:** neutro com qualquer peça de ouro vestida. Fica bravo se você abrir baú, barril ou caixa, ou quebrar ouro, a 16 blocos com visão. Pega ouro do chão e troca (12.22). Caça hoglin e às vezes dança depois. Foge de fogo das almas e de zumbificados. Filhote nunca ataca.
- **Piglin bárbaro:** só em bastião, sempre hostil, ignora ouro e distrações.
- **Hoglin:** joga você para cima mesmo com escudo. Foge de fungo distorcido, portal e âncora. **Zoglin** ataca quase tudo que se mexe.
- **Blaze:** pega fogo 3 s, atira 3 bolas, descansa 5 s. Bola de neve tira 3.
- **Ghast:** 64 blocos de visão, tiro a cada 3 s. A bola de fogo pode ser **rebatida** com um golpe ou flecha; morta por ela mesma, solta o disco Tears.
- **Ghast feliz:** um ghast seco dentro da água vira filhote em 20 min, e o filhote cresce em mais 20. Com arreio leva 4 pessoas e serve de plataforma: enquanto alguém pisa nele, fica parado. Neve e nuvem aceleram a cura.
- **Marchador:** anda na lava; fora dela treme de frio e fica lento. Sela + fungo distorcido no graveto.

**Chefes e gigantes**

- **Sentinela:** aparece com 4 avisos de emissor de sculk. Cega: ouve vibrações a 15 blocos e cheira a 6 (20 na vertical). A raiva vai de 0 a 150: vibração +35, projétil +10, golpe +100; em 80 ruge e ataca; cai 1 por segundo. Golpe de 30 desliga escudo. Se você fica longe ou alto demais, usa o estrondo sônico (10 de dano, atravessa parede e armadura, 15 blocos na horizontal e 20 na vertical). Escuridão a quem está a 20. Enterra-se após 60 s sem notar ninguém.
- **Wither:** T de 4 areias ou terras das almas + 3 crânios. 11 s crescendo, com explosão de força 7 no fim. Três cabeças com alvos próprios; o crânio azul voa devagar e quebra quase tudo. Com metade da vida ganha couraça contra projéteis e desce. Regenera 1 por segundo e 5 por morte. Matar qualquer criatura planta uma rosa-do-wither.
- **Dragão de Ender:** 10 cristais o curam 1 a cada meio segundo; quebrar o cristal que cura tira 10 dele. Só a cabeça leva dano cheio (o resto leva ¼ + até 1). Voa, investe, pousa no portal e sopra (bafo coletável em frasco). Pousado é imune a flecha. Atravessa blocos e destrói quase todos, menos os do End, obsidiana, rocha matriz e barras de ferro. A morte dura 10 s, dá 12.000 de experiência na primeira vez e abre o portal, o ovo e um portal para as ilhas externas (até 20 no total, um por morte). **Reviver:** 4 cristais do End, um em cada lado do portal.

**Ilagres e companhia**

- **Saqueador:** besta a até 8 blocos, 3 s entre tiros. **Vindicador:** machado, corre, abre e quebra portas em invasão. **Invocador:** presas em linha (16) ou em dois círculos (5 e 8) se você está a 3 blocos, 6 de dano que ignora armadura; 3 obsessores se há menos de 8 por perto. Fora de combate transforma ovelha azul em vermelha (a palavra é "wololo"). **Obsessor:** atravessa parede, morre sozinho depois de 30 a 119 s.
- **Devastador:** quebra folhas e plantações, 75% de resistência a empurrão. Escudo o atordoa metade das vezes por 2 s; ao voltar, ruge (6 de dano e 5 blocos de empurrão).
- Todos os ilagres fogem do rangente a 8 blocos e o sino os revela por 3 s (32 blocos).

### 12.16 Vila: o que é, rotina e profissões

**O que conta como vila.** O jogo divide o mundo em cubos de 16×16×16. Um cubo com pelo menos uma cama, sino ou bancada de profissão **reivindicada por um aldeão** é centro de vila. Os 3×3×3 cubos em volta são "dentro da vila" (vale para invasão e cerco); 5×5×5 vale para gatos e impede patrulha. Casas, muros e portas não contam nada.

**Rotina oficial** (tique do dia da Superfície, em qualquer dimensão):

| Hora | Adulto | Filhote |
|---|---|---|
| 10 | acorda e passeia | acorda e passeia |
| 2.000 | trabalha (o desempregado e o palerma passeiam) | |
| 3.000 | | brinca (pega-pega, pula na cama) |
| 6.000 | | passeia |
| 9.000 | reúne-se no sino e fofoca | |
| 10.000 | | brinca |
| 11.000 | passeia, volta para casa | |
| 12.000 | dorme | dorme |

- A chuva comum não muda a rotina deles. Em invasão ou pânico, correm para casa (ou para a cama de outro) e se escondem.
- Abrem portas de madeira e as fecham atrás de si. Não abrem alçapão, portão nem porta de ferro. Porta de cobre eles abrem.
- **Escondida:** aldeão dorme em qualquer dimensão, até onde a sua cama explodiria.

**Profissões.** Um aldeão desempregado procura uma bancada livre a até 48 blocos, reserva-a por 60 s e assume a profissão ao chegar a 2 blocos dela.

| Profissão | Bancada |
|---|---|
| Agricultor | composteira |
| Pescador | barril |
| Pastor | tear |
| Flecheiro | bancada de arco e flecha |
| Bibliotecário | atril |
| Cartógrafo | bancada de cartografia |
| Clérigo | suporte de poções |
| Armeiro | alto-forno |
| Ferreiro de armas | rebolo |
| Ferramenteiro | bancada de ferraria |
| Açougueiro | defumador |
| Coureiro | caldeirão (vazio ou cheio) |
| Pedreiro | cortador de pedras |

- Enquanto você não trocar com ele, quebrar a bancada o desemprega: é assim que se sorteiam trocas novas. **Depois da primeira troca a profissão fica para sempre.**
- **Palerma** (roupa verde) nunca trabalha nem troca. Filhote também não.
- São 7 roupas, uma por bioma onde ele nasceu, e o emblema do cinto mostra o nível: pedra, ferro, ouro, esmeralda, diamante.
- O agricultor colhe, replanta, faz pão, enche a composteira e usa farinha de osso. Todos recolhem comida e sementes num raio de 4 blocos e dividem com quem tem fome. Nada disso ocorre com a regra `mob_griefing` desligada.

### 12.17 Trocas: como funcionam

- Nível sobe com o uso: 0, 10, 70, 150 e 250 pontos de experiência do aldeão. Cada nível abre 2 ofertas, até 10. O mestre bibliotecário é a exceção: pede 3 e só existem 2.
- Ao subir de nível, ele ganha Regeneração por 10 s e a tela brilha.
- Cada oferta tem um número de usos. Esgotou, aparece um X até ele **trabalhar na bancada**: repõe no máximo 2 vezes por dia.
- Você ganha 3 a 6 de experiência por troca, 5 a mais quando ele sobe de nível.
- Livro encantado: custa 2 + sorteio (0 a 4 + 10 × nível do encantamento) + 3 × nível, o dobro se for "de tesouro" (Remendo, Passos Gelados), no máximo 64, mais um livro. Equipamento encantado vem com nível 5 a 19 e custa o preço base + esse nível.

**Preço (só o primeiro item muda):**

1. **Procura.** Começa em −2 × usos. A cada reposição soma 2 × o que foi comprado e tira o que sobrou. Se passa de zero, o preço sobe: base × procura × multiplicador.
2. **Reputação.** Desconto = reputação × multiplicador. O multiplicador é 0,05 para materiais e 0,2 para equipamento, livro, mapa e sino.
3. **Herói da Vila.** Desconto de 30% + 6,25% por nível acima do I, e nunca menos de 1 esmeralda.

O preço final fica entre 1 e o tamanho da pilha.

**Reputação (escondida).** Cada aldeão guarda uma lista do que sabe sobre você e a conta aos outros quando se encontram:

| Motivo | Ganha | Máximo | Perde a cada 20 min | Peso no total |
|---|---|---|---|---|
| Trocar | 4 | 25 | 2 | ×1 |
| Curar um aldeão zumbi (grande) | 20 | 20 | nunca | ×5 |
| Curar (pequeno, também para os vizinhos) | 25 | 25 | 1 | ×1 |
| Bater em aldeão | 25 | 200 | 20 | ×−1 |
| Matar aldeão (visto a 16 blocos) | 25 | 100 | 10 | ×−5 |

- Reputação de −100 ou menos: o golem de ferro da vila passa a atacar você.
- Ao contar a fofoca, o valor chega menor (20 pontos a menos na troca e no ataque, 100 na cura grande: ela não se espalha).
- Curar o mesmo aldeão de novo não soma mais desconto.

### 12.18 Todas as trocas

"Encantado" = nível 5 a 19 sorteado. "Vezes" = usos até precisar repor. Cada aldeão sorteia 2 ofertas da lista de cada nível.

**Agricultor**

| Nível | Você dá | Você recebe | Vezes | XP do aldeão |
|---|---|---|---|---|
| 1 | 20× Trigo | Esmeralda | 16 | 2 |
| 1 | 26× Batata | Esmeralda | 16 | 2 |
| 1 | 22× Cenoura | Esmeralda | 16 | 2 |
| 1 | 15× Beterraba | Esmeralda | 16 | 2 |
| 1 | Esmeralda | 6× Pão | 16 | 1 |
| 2 | 6× Abóbora | Esmeralda | 12 | 10 |
| 2 | Esmeralda | 4× Torta de Abóbora | 12 | 5 |
| 2 | Esmeralda | 4× Maçã | 16 | 5 |
| 3 | 3× Esmeralda | 18× Biscoito | 12 | 10 |
| 3 | 4× Melancia | Esmeralda | 12 | 20 |
| 4 | Esmeralda | Bolo | 12 | 15 |
| 4 | Esmeralda | Ensopado Suspeito | 12 | 15 |
| 5 | 3× Esmeralda | 3× Cenoura Dourada | 12 | 30 |
| 5 | 4× Esmeralda | 3× Fatia de Melancia Reluzente | 12 | 30 |

**Pescador**

| Nível | Você dá | Você recebe | Vezes | XP do aldeão |
|---|---|---|---|---|
| 1 | 20× Linha | Esmeralda | 16 | 2 |
| 1 | 10× Carvão | Esmeralda | 16 | 2 |
| 1 | 6× Bacalhau Cru + Esmeralda | 6× Bacalhau Assado | 16 | 1 |
| 1 | 3× Esmeralda | Balde com Bacalhau | 16 | 1 |
| 2 | 15× Bacalhau Cru | Esmeralda | 16 | 10 |
| 2 | 6× Salmão Cru + Esmeralda | 6× Salmão Assado | 16 | 5 |
| 2 | 2× Esmeralda | Fogueira | 12 | 5 |
| 3 | 13× Salmão Cru | Esmeralda | 16 | 20 |
| 3 | 3 + nível do encantamento × Esmeralda | Vara de Pesca (encantado) | 3 | 10 |
| 4 | 6× Peixe Tropical | Esmeralda | 12 | 30 |
| 5 | 4× Baiacu | Esmeralda | 12 | 30 |
| 5 | Bote do tipo do bioma dele | Esmeralda | 12 | 30 |

**Pastor**

| Nível | Você dá | Você recebe | Vezes | XP do aldeão |
|---|---|---|---|---|
| 1 | 18× Lã (branca, marrom, cinza, preta) | Esmeralda | 16 | 2 |
| 1 | 2× Esmeralda | Tesoura | 12 | 1 |
| 2 | 12× Corante (branco, cinza, preto, azul-claro, verde-limão) | Esmeralda | 16 | 10 |
| 2 | Esmeralda | Lã (16 cores) | 16 | 5 |
| 2 | Esmeralda | 4× Tapete (16 cores) | 16 | 5 |
| 3 | 12× Corante (amarelo, cinza-claro, laranja, vermelho, rosa) | Esmeralda | 16 | 20 |
| 3 | 3× Esmeralda | Cama (16 cores) | 12 | 10 |
| 4 | 12× Corante (marrom, roxo, azul, verde, magenta, ciano) | Esmeralda | 16 | 30 |
| 4 | 3× Esmeralda | Estandarte (16 cores) | 12 | 15 |
| 5 | 2× Esmeralda | 3× Quadro | 12 | 30 |

**Flecheiro**

| Nível | Você dá | Você recebe | Vezes | XP do aldeão |
|---|---|---|---|---|
| 1 | 32× Graveto | Esmeralda | 16 | 2 |
| 1 | Esmeralda | 16× Flecha | 12 | 1 |
| 1 | 10× Cascalho + Esmeralda | 10× Sílex | 12 | 1 |
| 2 | 26× Sílex | Esmeralda | 12 | 10 |
| 2 | 2× Esmeralda | Arco | 12 | 5 |
| 3 | 14× Linha | Esmeralda | 16 | 20 |
| 3 | 3× Esmeralda | Besta | 12 | 10 |
| 4 | 24× Pena | Esmeralda | 16 | 30 |
| 4 | 2 + nível do encantamento × Esmeralda | Arco (encantado) | 3 | 15 |
| 5 | 8× Gancho de Armadilha | Esmeralda | 12 | 30 |
| 5 | 3 + nível do encantamento × Esmeralda | Besta (encantado) | 3 | 15 |
| 5 | 2× Esmeralda + 5× Flecha | 5× Flecha com Efeito (efeito ao acaso) | 12 | 30 |

**Bibliotecário**

| Nível | Você dá | Você recebe | Vezes | XP do aldeão |
|---|---|---|---|---|
| 1 | 24× Papel | Esmeralda | 16 | 2 |
| 1 | 5 a 64× Esmeralda + Livro | Livro Encantado (encantamento ao acaso) | 12 | 1 |
| 1 | 9× Esmeralda | Estante | 12 | 1 |
| 2 | 4× Livro | Esmeralda | 12 | 10 |
| 2 | 5 a 64× Esmeralda + Livro | Livro Encantado (encantamento ao acaso) | 12 | 5 |
| 2 | Esmeralda | Lampião | 12 | 5 |
| 3 | 5× Bolsa de Tinta | Esmeralda | 12 | 20 |
| 3 | 5 a 64× Esmeralda + Livro | Livro Encantado (encantamento ao acaso) | 12 | 10 |
| 3 | Esmeralda | 4× Vidro | 12 | 10 |
| 4 | 2× Livro e Pena | Esmeralda | 12 | 30 |
| 4 | 5 a 64× Esmeralda + Livro | Livro Encantado (encantamento ao acaso) | 12 | 15 |
| 4 | 5× Esmeralda | Relógio | 12 | 15 |
| 4 | 4× Esmeralda | Bússola | 12 | 15 |
| 5 | 3× Esmeralda | Vela (amarela ou vermelha) | 12 | 30 |

**Cartógrafo**

| Nível | Você dá | Você recebe | Vezes | XP do aldeão |
|---|---|---|---|---|
| 1 | 24× Papel | Esmeralda | 12 | 2 |
| 1 | 7× Esmeralda | Mapa em Branco | 12 | 1 |
| 2 | 11× Vidraça | Esmeralda | 12 | 10 |
| 2 | 8× Esmeralda + Bússola | Mapa de vila (planície, taiga, neve, savana, deserto), cabana do pântano ou pirâmide da selva, sempre de um bioma que não é o dele | 12 | 5 |
| 3 | Bússola | Esmeralda | 12 | 20 |
| 3 | 13× Esmeralda + Bússola | Mapa de Monumento do Oceano | 12 | 10 |
| 3 | 12× Esmeralda + Bússola | Mapa de Câmara do Desafio Subterrânea | 12 | 10 |
| 4 | 7× Esmeralda | Moldura de Item | 12 | 15 |
| 4 | 2× Esmeralda | Estandarte (cor conforme o bioma do aldeão) | 12 | 15 |
| 5 | 8× Esmeralda | Figura para Estandarte | 12 | 30 |
| 5 | 14× Esmeralda + Bússola | Mapa de Mansão da Floresta | 12 | 30 |

**Clérigo**

| Nível | Você dá | Você recebe | Vezes | XP do aldeão |
|---|---|---|---|---|
| 1 | 32× Carne Podre | Esmeralda | 16 | 2 |
| 1 | Esmeralda | 2× Pó de Redstone | 12 | 1 |
| 2 | 3× Lingote de Ouro | Esmeralda | 12 | 10 |
| 2 | Esmeralda | Lápis-Lazúli | 12 | 5 |
| 3 | 2× Pé de Coelho | Esmeralda | 12 | 20 |
| 3 | 4× Esmeralda | Pedra-Luminosa | 12 | 10 |
| 4 | 4× Escama de Tartaruga | Esmeralda | 12 | 30 |
| 4 | 9× Frasco de Vidro | Esmeralda | 12 | 30 |
| 4 | 5× Esmeralda | Pérola de Ender | 12 | 15 |
| 5 | 22× Fungo do Nether | Esmeralda | 12 | 30 |
| 5 | 3× Esmeralda | Frasco d'Encantamento | 12 | 30 |

**Armeiro**

| Nível | Você dá | Você recebe | Vezes | XP do aldeão |
|---|---|---|---|---|
| 1 | 15× Carvão | Esmeralda | 16 | 2 |
| 1 | 7× Esmeralda | Calças de Ferro | 12 | 1 |
| 1 | 4× Esmeralda | Botas de Ferro | 12 | 1 |
| 1 | 5× Esmeralda | Capacete de Ferro | 12 | 1 |
| 1 | 9× Esmeralda | Peitoral de Ferro | 12 | 1 |
| 2 | 4× Lingote de Ferro | Esmeralda | 12 | 10 |
| 2 | 36× Esmeralda | Sino | 12 | 5 |
| 2 | Esmeralda | Botas de Cota de Malha | 12 | 5 |
| 2 | 3× Esmeralda | Calças de Cota de Malha | 12 | 5 |
| 3 | Balde de Lava | Esmeralda | 12 | 20 |
| 3 | Esmeralda | Capacete de Cota de Malha | 12 | 10 |
| 3 | 4× Esmeralda | Peitoral de Cota de Malha | 12 | 10 |
| 3 | 5× Esmeralda | Escudo | 12 | 10 |
| 3 | Diamante | Esmeralda | 12 | 20 |
| 4 | 14 + nível do encantamento × Esmeralda | Calças de Diamante (encantado) | 3 | 15 |
| 4 | 8 + nível do encantamento × Esmeralda | Botas de Diamante (encantado) | 3 | 15 |
| 5 | 8 + nível do encantamento × Esmeralda | Capacete de Diamante (encantado) | 3 | 30 |
| 5 | 16 + nível do encantamento × Esmeralda | Peitoral de Diamante (encantado) | 3 | 30 |

**Ferreiro de armas**

| Nível | Você dá | Você recebe | Vezes | XP do aldeão |
|---|---|---|---|---|
| 1 | 15× Carvão | Esmeralda | 16 | 2 |
| 1 | 3× Esmeralda | Machado de Ferro | 12 | 1 |
| 1 | 2 + nível do encantamento × Esmeralda | Espada de Ferro (encantado) | 3 | 1 |
| 2 | 4× Lingote de Ferro | Esmeralda | 12 | 10 |
| 2 | 36× Esmeralda | Sino | 12 | 5 |
| 3 | 24× Sílex | Esmeralda | 12 | 20 |
| 4 | 12 + nível do encantamento × Esmeralda | Machado de Diamante (encantado) | 3 | 15 |
| 4 | Diamante | Esmeralda | 12 | 30 |
| 5 | 8 + nível do encantamento × Esmeralda | Espada de Diamante (encantado) | 3 | 30 |

**Ferramenteiro**

| Nível | Você dá | Você recebe | Vezes | XP do aldeão |
|---|---|---|---|---|
| 1 | 15× Carvão | Esmeralda | 16 | 2 |
| 1 | Esmeralda | Machado de Pedra | 12 | 1 |
| 1 | Esmeralda | Pá de Pedra | 12 | 1 |
| 1 | Esmeralda | Picareta de Pedra | 12 | 1 |
| 1 | Esmeralda | Enxada de Pedra | 12 | 1 |
| 2 | 4× Lingote de Ferro | Esmeralda | 12 | 10 |
| 2 | 36× Esmeralda | Sino | 12 | 5 |
| 3 | 30× Sílex | Esmeralda | 12 | 20 |
| 3 | 1 + nível do encantamento × Esmeralda | Machado de Ferro (encantado) | 3 | 10 |
| 3 | 2 + nível do encantamento × Esmeralda | Pá de Ferro (encantado) | 3 | 10 |
| 3 | 3 + nível do encantamento × Esmeralda | Picareta de Ferro (encantado) | 3 | 10 |
| 3 | 4× Esmeralda | Enxada de Diamante | 3 | 10 |
| 4 | 12 + nível do encantamento × Esmeralda | Machado de Diamante (encantado) | 3 | 15 |
| 4 | 5 + nível do encantamento × Esmeralda | Pá de Diamante (encantado) | 3 | 15 |
| 4 | Diamante | Esmeralda | 12 | 30 |
| 5 | 13 + nível do encantamento × Esmeralda | Picareta de Diamante (encantado) | 3 | 30 |

**Açougueiro**

| Nível | Você dá | Você recebe | Vezes | XP do aldeão |
|---|---|---|---|---|
| 1 | 14× Frango Cru | Esmeralda | 16 | 2 |
| 1 | 7× Costeleta de Porco Crua | Esmeralda | 16 | 2 |
| 1 | 4× Coelho Cru | Esmeralda | 16 | 2 |
| 1 | Esmeralda | Ensopado de Coelho | 12 | 1 |
| 2 | 15× Carvão | Esmeralda | 16 | 2 |
| 2 | Esmeralda | 5× Costeleta de Porco Assada | 16 | 5 |
| 2 | Esmeralda | 8× Frango Assado | 16 | 5 |
| 3 | 7× Carne de Carneiro Crua | Esmeralda | 16 | 20 |
| 3 | 10× Bife Cru | Esmeralda | 16 | 20 |
| 4 | 10× Bloco de Algas Secas | Esmeralda | 12 | 30 |
| 5 | 10× Bagas Doces | Esmeralda | 12 | 30 |

**Coureiro**

| Nível | Você dá | Você recebe | Vezes | XP do aldeão |
|---|---|---|---|---|
| 1 | 6× Couro | Esmeralda | 16 | 2 |
| 1 | 3× Esmeralda | Calças de Couro (tingido ao acaso) | 12 | 1 |
| 1 | 7× Esmeralda | Túnica de Couro (tingido ao acaso) | 12 | 1 |
| 2 | 26× Sílex | Esmeralda | 12 | 10 |
| 2 | 5× Esmeralda | Capuz de Couro (tingido ao acaso) | 12 | 5 |
| 2 | 4× Esmeralda | Botas de Couro (tingido ao acaso) | 12 | 5 |
| 3 | 9× Pele de Coelho | Esmeralda | 12 | 20 |
| 3 | 7× Esmeralda | Túnica de Couro (tingido ao acaso) | 12 | 1 |
| 4 | 4× Escama de Tartaruga | Esmeralda | 12 | 30 |
| 4 | 6× Esmeralda | Armadura de Couro para Cavalo (tingido ao acaso) | 12 | 15 |
| 5 | 6× Esmeralda | Sela | 12 | 30 |
| 5 | 5× Esmeralda | Capuz de Couro (tingido ao acaso) | 12 | 5 |

**Pedreiro**

| Nível | Você dá | Você recebe | Vezes | XP do aldeão |
|---|---|---|---|---|
| 1 | 10× Bola de Argila | Esmeralda | 16 | 2 |
| 1 | Esmeralda | 10× Tijolo | 16 | 1 |
| 2 | 20× Pedra | Esmeralda | 16 | 10 |
| 2 | Esmeralda | 4× Tijolos de Pedra Cinzelados | 16 | 5 |
| 3 | 16× Granito | Esmeralda | 16 | 20 |
| 3 | 16× Andesito | Esmeralda | 16 | 20 |
| 3 | 16× Diorito | Esmeralda | 16 | 20 |
| 3 | Esmeralda | 4× Bloco de Espeleotema | 16 | 10 |
| 3 | Esmeralda | 4× Andesito Polido | 16 | 10 |
| 3 | Esmeralda | 4× Diorito Polido | 16 | 10 |
| 3 | Esmeralda | 4× Granito Polido | 16 | 10 |
| 4 | 12× Quartzo do Nether | Esmeralda | 12 | 30 |
| 4 | Esmeralda | Terracota (16 cores) | 12 | 15 |
| 4 | Esmeralda | Terracota Vidrada (16 cores) | 12 | 15 |
| 5 | Esmeralda | Pilar de Quartzo | 12 | 30 |
| 5 | Esmeralda | Bloco de Quartzo | 12 | 30 |

### 12.19 Filhos, medo e defesa da vila

- **Filhos:** dois adultos com 12 pontos de comida cada (pão vale 4; cenoura, batata e beterraba, 1), uma cama livre com 2 blocos de ar em cima a até 48 blocos. Corações; nasce o filhote, que cresce em 20 min. Espera de 5 min. Se a cama some, saem partículas de tempestade e nada nasce.
- A roupa do filhote: metade das vezes a do bioma; se não, a de um dos pais.
- **Sino:** manda todos se esconderem e, com ilagre a até 32 blocos, faz brilhar por 3 s os que estão a até 48.
- **Fogem de:** zumbi, cascoso, afogado, aldeão zumbi e obsessor a 8 blocos; vindicador e zoglin a 10; invocador, ilusionista e devastador a 12; saqueador a 15.
- **Golem de ferro da vila:** nasce quando 5 aldeões fofocam juntos, ou 3 entram em pânico, a até 10 blocos, desde que cada um tenha dormido no último dia e não tenha visto um golem nos últimos 30 s. São 10 tentativas a até 8 blocos em cada eixo, procurando chão até 6 acima ou abaixo.
- **Cerco de zumbis (escondida):** à meia-noite, 1 chance em 10. Se houver um jogador dentro de uma vila (menos em campos de cogumelos), o jogo escolhe um ponto a 32 blocos e solta **20 zumbis**, um a cada 3 tiques, num quadrado de 16×16, ignorando a distância mínima do jogador. Só exige escuro no lugar.
- **Vila abandonada (vila zumbi):** 2% das vilas já nascem sem portas nem tochas, com teias e aldeões zumbis que não somem.

### 12.20 Patrulha e invasão

- **Patrulha:** regra de nascimento em 12.6. Anda em linha reta entre pontos distantes, ataca quem chegar a 10 blocos. Matar o capitão dá um **Frasco Sombrio** (Mau Presságio I a V) e o estandarte ameaçador.
- **Mau Presságio:** beber o frasco dá o efeito por 1 h 40 min. Entrar numa vila o troca por **Presságio de Invasão** de 30 s; leite nesses 30 s cancela tudo. Entrar na área de um gerador do desafio o troca por **Presságio de Desafio** (12.24).
- **Invasão:** o centro é a média das camas, sinos e bancadas a até 64 blocos. A barra vermelha enche em 15 s e aparece para quem está a até 96. Uma corneta soa na direção de onde a onda vem.
- São 3 ondas no Fácil, 5 no Padrão, 7 no Difícil. Mau Presságio II ou mais acrescenta **uma onda extra** e aumenta a chance de armas encantadas (10% no nível II até 75% no V). Sorteada, a besta do saqueador ganha Carga Rápida I depois da onda 3 e II depois da onda 5; o machado do vindicador, Afiação I, e II depois da 5.
- Quem passa de 112 blocos do centro ou fica 2 min sem agir sai da conta. A invasão dura no máximo 40 min. O sino mostra os que faltam.
- **Vitória:** Herói da Vila por 40 min no nível do Mau Presságio: descontos e presentes jogados por aldeões. **Derrota:** todos os aldeões mortos ou sem camas; os ilagres comemoram e cantam por 30 s.
- Só não acontece no Nether.

Quantos vêm em cada onda (mín.–máx.; "+" = onda extra):

**Fácil**

| | 1 | 2 | 3 | + |
|---|---|---|---|---|
| Saqueador | 4–5 | 3–4 | 3–4 | 3–4 |
| Vindicador | | 2–3 | 0–1 | 0–1 |
| Devastador | | | 1 | 1 |

**Padrão**

| | 1 | 2 | 3 | 4 | 5 | + |
|---|---|---|---|---|---|---|
| Saqueador | 4–5 | 3–4 | 3–4 | 4–5 | 4–5 | 4–5 |
| Vindicador | 0–1 | 2–3 | 0–1 | 1–2 | 4–5 | 4–5 |
| Bruxa | | | 0–1 | 3 | 0–1 | 0–1 |
| Invocador | | | | | 1 | 1 |
| Devastador | | | 1 | | | 0–1 |
| Devastador com saqueador | | | | | 1 | 1 |

**Difícil**

| | 1 | 2 | 3 | 4 | 5 | 6 | 7 | + |
|---|---|---|---|---|---|---|---|---|
| Saqueador | 4–6 | 3–5 | 3–5 | 4–6 | 4–6 | 4–6 | 2–4 | 2–4 |
| Vindicador | 0–2 | 2–4 | 0–2 | 1–3 | 4–6 | 2–4 | 5–7 | 5–7 |
| Bruxa | | | 0–1 | 3 | 0–1 | 0–1 | 1–2 | 1–2 |
| Invocador | | | | | 1 | 1 | 2 | 2 |
| Devastador | | | 1 | | | | | |
| Devastador com saqueador | | | | | 1 | | | 0–1 |
| Devastador com vindicador | | | | | | | 1 | 1 |
| Devastador com invocador | | | | | | | 1 | 1 |

Bruxas em invasão curam os ilagres em vez de atacar. Se o capitão da onda morre, outro ilagre pega o estandarte do chão e assume.

**Presentes do Herói da Vila:** agricultor pão, torta ou biscoito; pescador bacalhau ou salmão cru; pastor lã de uma das 16 cores; flecheiro flecha comum ou com efeito; bibliotecário livro; cartógrafo mapa em branco ou papel; clérigo redstone ou lápis-lazúli; armeiro peça de malha; ferreiro de armas machado de pedra, ouro ou ferro; ferramenteiro ferramenta de pedra; açougueiro carne assada; coureiro couro; pedreiro argila; desempregado sementes de trigo; filhote papoula.

### 12.21 Mercador ambulante

- Chega com **2 lhamas de mercador** no laço, a até 48 blocos de um jogador, de preferência junto ao sino da vila. Regra de tempo em 12.6. Fica 40 min (48.000 tiques) e some com as lhamas, mesmo que você esteja olhando.
- Ao anoitecer bebe **Invisibilidade**; ao amanhecer, leite. Matá-lo não irrita golem nem dá reputação ruim.
- 9 ofertas, sem reposição:

- **Compra de você (2 de 6):** Frasco de Água por Esmeralda; Balde de Água por 2× Esmeralda; Balde de Leite por 2× Esmeralda; Olho de Aranha Fermentado por 3× Esmeralda; 4× Batata Assada por Esmeralda; Fardo de Feno por Esmeralda.
- **Especiais (2 de 16):** Gelo Compactado por Esmeralda; Gelo Azul por 6× Esmeralda; 4× Pólvora por Esmeralda; 3× Podzol por 3× Esmeralda; 8× Tronco de Acácia por Esmeralda; 8× Tronco de Bétula por Esmeralda; 8× Tronco de Carvalho Escuro por Esmeralda; 8× Tronco da Selva por Esmeralda; 8× Tronco de Carvalho por Esmeralda; 8× Tronco de Abeto por Esmeralda; 8× Tronco de Cerejeira por Esmeralda; 8× Tronco de Mangue por Esmeralda; 8× Tronco de Carvalho Pálido por Esmeralda; 8× Tronco de Álamo por Esmeralda; Picareta de Ferro (encantado) por 1 + nível do encantamento × Esmeralda; Poção de Invisibilidade (longa) por 5× Esmeralda.
- **Comuns (5 de 80):** 3× Corante (16 cores) por Esmeralda; Balde com Peixe Tropical por 3× Esmeralda; Balde com Baiacu por 3× Esmeralda; Pepino-do-Mar por 2× Esmeralda; Bola de Slime por 4× Esmeralda; Pedra-Luminosa por 2× Esmeralda; Concha de Náutilo por 5× Esmeralda; Samambaia por Esmeralda; Cana-de-Açúcar por Esmeralda; Abóbora por Esmeralda; Alga por 3× Esmeralda; Cacto por 3× Esmeralda; Dente-de-Leão por Esmeralda; Papoula por Esmeralda; Orquídea-Azul por Esmeralda; Flor-de-Alho por Esmeralda; Pequena-Azul por Esmeralda; Tulipa (4 cores) por Esmeralda; Margarida por Esmeralda; Centáurea por Esmeralda; Lírio-do-Vale por Esmeralda; Olhoquídea Aberta por Esmeralda; Sementes de Trigo por Esmeralda; Sementes de Beterraba por Esmeralda; Sementes de Abóbora por Esmeralda; Sementes de Melancia por Esmeralda; Muda de Acácia por 5× Esmeralda; Muda de Bétula por 5× Esmeralda; Muda de Carvalho Escuro por 5× Esmeralda; Muda da Selva por 5× Esmeralda; Muda de Carvalho por 5× Esmeralda; Muda de Abeto por 5× Esmeralda; Muda de Cerejeira por 5× Esmeralda; Muda de Carvalho Pálido por 5× Esmeralda; Propágulo de Mangue por 5× Esmeralda; Muda de Álamo por 5× Esmeralda; Bloco de Coral-de-Cérebro por 3× Esmeralda; Bloco de Coral-de-Bolha por 3× Esmeralda; Bloco de Coral-de-Fogo por 3× Esmeralda; Bloco de Coral-de-Chifre por 3× Esmeralda; Bloco de Coral-de-Tubo por 3× Esmeralda; 3× Trepadeiras por Esmeralda; 3× Musgo Pálido Suspenso por Esmeralda; 3× Cogumelo (marrom ou vermelho) por Esmeralda; 5× Nenúfar por Esmeralda; 2× Plantaforma Pequena por Esmeralda; 8× Areia por Esmeralda; 4× Areia Vermelha por Esmeralda; 2× Espeleotema Pontiagudo por Esmeralda; 2× Espeleotema de Enxofre por Esmeralda; 2× Pingente de Gelo por Esmeralda; 2× Terra Enraizada por Esmeralda; 2× Bloco de Musgo por Esmeralda; 2× Bloco de Musgo Pálido por Esmeralda; Flores-Selvagens por Esmeralda; Grama Seca Alta por Esmeralda; Arbusto-Vaga-Lume por 3× Esmeralda; Dente-de-Leão Dourado por 2× Esmeralda; Etiqueta por Esmeralda; 3× Políporo por Esmeralda; Cristal de Gelo por 2× Esmeralda.

### 12.22 Escambo com piglin

Jogue ou dê um **lingote de ouro** a um piglin adulto. Ele examina por 6 s e joga um item. Filhote guarda o ouro e não devolve nada; bárbaro ignora. Bater nele no meio perde o lingote.

| Item | Chance | Quantidade |
|---|---|---|
| Cascalho, pedra-negra | 8,53% cada | 8–16 |
| Flecha espectral | 8,53% | 6–12 |
| Couro | 8,53% | 2–4 |
| Areia das almas, tijolo do Nether | 8,53% cada | 2–8 |
| Obsidiana chorona | 8,53% | 1–3 |
| Obsidiana, bola de fogo | 8,53% cada | 1 |
| Quartzo do Nether | 4,26% | 5–12 |
| Linha | 4,26% | 3–9 |
| Pérola de ender | 2,13% | 2–4 |
| Pepita de ferro | 2,13% | 10–36 |
| Ghast seco | 2,13% | 1 |
| Frasco de água | 2,13% | 1 |
| Poção e poção arremessável de Resistência ao Fogo | 1,71% cada | 1 |
| Botas de ferro com Velocidade das Almas | 1,71% | 1 |
| Livro com Velocidade das Almas | 1,07% | 1 |

### 12.23 Gerador de criaturas

- Liga com um jogador (não Espectador) a menos de 16 blocos do centro. A miniatura gira cada vez mais rápido até a hora.
- Tenta 4 criaturas numa área de 9×3×9, mais perto do bloco do que longe, e espera de 10 a 40 s (200 a 799 tiques). Se nenhuma couber, tenta de novo a cada tique.
- **Para quando há 6 da mesma espécie** nessa área: por isso se empurra a criatura para longe com água.
- Não exige chão sólido, mas exige o espaço do corpo e a luz da espécie. Uma tocha basta para os de luz 0; os de blaze e traça só param com luz de bloco 12.
- No Pacífico gira, mas não faz nascer monstro. Não sai do lugar com Toque Suave nem com pistão. Dá 15 a 43 de experiência. Ovo Gerador usado nele muda a espécie.
- Onde existem: calabouço, mina abandonada (aranha-das-cavernas), fortaleza (traça), bastião (cubo de magma), fortaleza do Nether (blaze), mansão da floresta (aranha).

### 12.24 Gerador do desafio, cofre e desafio sombrio

**Gerador do desafio** (só nas Câmaras do Desafio)

- Acorda quando alguém em Sobrevivência ou Aventura chega a 14 blocos **e é visto por ele** (invisibilidade não ajuda). Luz do ambiente não importa.
- Colocado à mão: 6 criaturas ao todo, 2 por vez, uma a cada 2 s. Cada jogador a mais: +2 no total e +1 por vez. Nas câmaras: uma a cada 1 s, 3 por vez, +0,5 por jogador a mais; os "lentos" (à distância), 4 por vez a cada 8 s, +2 por jogador; vórtice, 2 ao todo e 1 por vez, +1 e +0,5; zumbi bebê, 2 por vez.
- Nascem num raio de 4 blocos, em lugar que o gerador enxergue, e nunca somem sozinhas. Fugir mais de 47 blocos conta como derrotada.
- Vencido, espera 2 s e **cospe um prêmio por jogador** (um a cada 1,5 s): metade das vezes uma chave do desafio para todos; se não, pão, frango assado, batata assada, poção de Regeneração ou de Agilidade. Depois descansa 30 min, que correm mesmo descarregado.
- Brilha 4 esperando e 8 ativo. Não se move com pistão e não se obtém.

**Cofre.** Acende a 3 blocos (luz 12; apagado 6). Uma chave do desafio o abre, **uma vez por jogador**, para sempre. Lembra 128 jogadores: o 129º apaga o mais antigo da lista. Solta uma pilha por segundo. O prêmio tem três sorteios: 80% de um item raro, 1 a 3 comuns, 25% de um único (maçã dourada, molde do Parafuso, tridente, disco Precipice, figura Vórtice para estandarte). Tabela completa no capítulo 13.

**Desafio sombrio.**

- Ao ser visto por um gerador do desafio com Mau Presságio, você ganha **Presságio de Desafio** por 15 min × nível, e todo gerador que o vir fica **sombrio**: some com as criaturas atuais, zera a contagem e pula o descanso.
- Criaturas vêm com armadura (malha 4 em 7, ferro 2 em 7, diamante 1 em 7, todas com Proteção IV, Proteção contra Fogo IV e contra Projéteis IV, que nunca caem) e espada ou arco melhores. As que não usam equipamento vêm em **dobro** (12 em vez de 6, 4 por vez), e o vórtice, 4 em vez de 2.
- A cada 8 s um projétil aparece 2 a 6 blocos acima de um jogador ou criatura e cai em 3 a 6 s: poção prolongada (Ventania, Pegajosidade, Tecelagem, Infestação, Força, Velocidade ou Queda Lenta), flecha, flecha de Veneno, flecha de Lentidão IV, bola de fogo pequena ou Projétil de Vento. O par de cada gerador é fixo pelo lugar.
- Prêmio melhor, com **chave sombria do desafio** (30%), que abre os **cofres sombrios**: de lá saem o núcleo pesado (7,5%, metade da receita da maça), maçã dourada encantada, molde do Fluxo e o disco Creator.

## 13. O mundo gerado

### 13.1 Semente e etapas

- A **semente** é um número de 64 bits. A mesma semente, na mesma versão e com o mesmo tipo de mundo, dá o mesmo terreno, os mesmos biomas e as mesmas estruturas.
- **Escondida:** dois mundos com a mesma semente podem ter detalhes diferentes. Uma árvore na beirada de um chunk pode invadir o vizinho, e quem foi gerado primeiro ganha. A ordem depende do caminho que o jogador fez.
- Tudo nasce de ruído de Perlin somado em várias "oitavas" (camadas de tamanho diferente).
- Cada chunk passa por estas etapas, nesta ordem:

| Etapa | O que faz |
|---|---|
| Inícios de estrutura | decide se uma estrutura começa neste chunk e monta o desenho das peças |
| Referências | cada chunk anota as estruturas dos vizinhos que podem entrar nele |
| Biomas | calcula o bioma em células de 4×4×4 blocos |
| Terreno | rocha, ar, cavernas de ruído, água e lava, camadas de superfície e escavadores (cavernas antigas e ravinas) |
| Enfeites | peças de estrutura, minérios, árvores, plantas, nascentes, neve |
| Luz | luz do céu e dos blocos |
| Criaturas | 1 em cada 10 chunks tenta criar um grupo de animais |

- Dentro de "Enfeites" há 11 passos: ilhas pequenas do End → lagos de lava → geodos e icebergs → estruturas subterrâneas, calabouços e fósseis → estruturas de superfície, poços do deserto e gelo azul → (passo das fortalezas, sem uso) → minérios e discos de areia, cascalho e argila → pedra infestada e tudo o que é minério do Nether → nascentes de água e lava → vegetação → neve e gelo do topo.
- Um enfeite só pode escrever no próprio chunk e nos 8 vizinhos (área de 3×3).

### 13.2 Como o jogo escolhe o bioma

Seis ruídos dão seis números para cada ponto do mundo. O bioma é o da faixa em que eles caem.

| Número | Faixas |
|---|---|
| **Temperatura** | T0 de −1 a −0,45; T1 até −0,15; T2 até 0,2; T3 até 0,55; T4 até 1 |
| **Umidade** | H0 de −1 a −0,35; H1 até −0,1; H2 até 0,1; H3 até 0,3; H4 até 1 |
| **Continente** (distância do mar) | campos de cogumelos de −1,2 a −1,05; oceano profundo até −0,455; oceano até −0,19; costa até −0,11; perto do mar até 0,03; meio até 0,3; interior até 1 |
| **Erosão** (quanto mais, mais plano) | E0 de −1 a −0,78; E1 até −0,375; E2 até −0,2225; E3 até 0,05; E4 até 0,45; E5 até 0,55; E6 até 1 |
| **Estranheza** (W) | acima de 0 escolhe a variante do bioma. Dela sai "picos e vales": `PV = 1 − abs(3 × abs(W) − 2)` |
| **Profundidade** (D) | 0 na superfície, mais 1/128 por bloco para baixo |

Faixas de PV: vales de −1 a −0,85; baixo até −0,2; médio até 0,2; alto até 0,7; picos até 1. Rio nasce nos vales.

**Mar.**

| | T0 | T1 | T2 | T3 | T4 |
|---|---|---|---|---|---|
| Oceano | congelado | frio | comum | morno | quente |
| Oceano profundo | congelado | frio | comum | morno | quente (não tem versão profunda) |

Nos campos de cogumelos a temperatura não importa.

**Terra firme, biomas do meio** (os mais comuns). Onde há dois, o primeiro é com W negativo e o segundo com W positivo:

| Umidade | T0 | T1 | T2 | T3 | T4 |
|---|---|---|---|---|---|
| H0 | planície nevada / picos de gelo | planície / floresta salpicada | floresta de flores / planície de girassóis | savana | deserto |
| H1 | planície nevada | planície | planície | savana | deserto |
| H2 | planície nevada / taiga nevada | floresta | floresta | floresta / planície | deserto |
| H3 | taiga nevada | taiga | bétulas / bétulas antigas | selva / selva esparsa | deserto |
| H4 | taiga | taiga de abetos antigos / de pinheiros antigos | floresta escura | selva / selva de bambu | deserto |

**Planaltos:**

| Umidade | T0 | T1 | T2 | T3 | T4 |
|---|---|---|---|---|---|
| H0 | planície nevada / picos de gelo | pradaria / cerejal | pradaria / cerejal | planalto de savana | terras áridas / erodidas |
| H1 | planície nevada | pradaria | pradaria / cerejal | planalto de savana | terras áridas / erodidas |
| H2 | planície nevada | floresta / pradaria | pradaria / floresta | floresta | terras áridas |
| H3 | taiga nevada | taiga / pradaria | pradaria / bétulas | floresta | terras áridas florestadas |
| H4 | taiga nevada | taiga de abetos / de pinheiros antigos | **jardim pálido** | selva | terras áridas florestadas |

**Encostas e picos** (erosão muito baixa):

| | T0 a T2 | T3 | T4 |
|---|---|---|---|
| Encosta seca (H0, H1) | encostas nevadas | planalto de savana | terras áridas |
| Encosta úmida (H2 a H4) | bosque | floresta (selva em H4) | terras áridas |
| Picos | pontiagudos / congelados | rochosos | terras áridas |

**Onde entra cada caso:**

- Erosão E0 e E1: montanha. Do vale ao pico vão rio → meio → encosta → pico, quanto mais longe do mar.
- E2 e E3: planalto no interior alto, biomas do meio no resto.
- E4: quase só biomas do meio, com praia na beira do mar.
- **E5: terreno quebrado.** De T0 a T2 viram colinas das ventanias (em T0 e T1 com umidade H0 ou H1, as de cascalho) e, com umidade H3 ou H4, floresta das ventanias. Com W positivo, T2 a T4 e umidade abaixo de H4, vira savana das ventanias, com paredões e ilhas soltas.
- **E6: planície baixa.** É onde nascem pântano (T1 e T2) e manguezal (T3 e T4), nos vales e partes médias longe da costa.
- Costa: rochosa com erosão E0 a E2; praia de E3 em diante (nevada em T0; em T4 vira deserto).

**Biomas de caverna** (só abaixo do chão):

| Bioma | Condição |
|---|---|
| Cavernas de espeleotemas | D de 0,2 a 0,9 e continente de 0,8 a 1 (bem no interior) |
| Cavernas verdejantes | D de 0,2 a 0,9 e umidade de 0,7 a 1 |
| Cavernas de enxofre | D de 0,2 a 0,9, W de −1,1 a −0,85, continente de −0,19 a 0,55, erosão de 0,45 a 1 |
| Cavernas de gelo | D de 0,2 a 0,9, temperatura de −1 a −0,8, umidade de −1 a 0,7, continente de −1,05 a −0,19 (embaixo do mar gelado), W de 0,5 a 1,1 |
| Profundezas sombrias | D em volta de 1,1 e erosão de −1 a −0,375 (embaixo de montanha, nunca de mar) |

### 13.3 Tabela dos biomas

A temperatura decide se chove ou neva (1.8). O asterisco marca os oceanos congelados, em que ela varia em manchas. Onde a coluna de cor está vazia, vale a regra geral logo abaixo da tabela.

| Bioma | Temp. | Umid. | Cai | Céu | Água | Neblina | Grama, folhas |
|---|---|---|---|---|---|---|---|
| Planície nevada | 0 | 0,5 | neve | #7fa1ff | #3f76e4 |  |  |
| Picos de gelo | 0 | 0,5 | neve | #7fa1ff | #3f76e4 |  |  |
| Taiga nevada | -0,5 | 0,4 | neve | #839eff | #3d57d6 |  |  |
| Praia nevada | 0,05 | 0,3 | neve | #7fa1ff | #3d57d6 |  |  |
| Bosque | -0,2 | 0,8 | neve | #81a0ff | #3f76e4 |  |  |
| Encostas nevadas | -0,3 | 0,9 | neve | #829fff | #3f76e4 |  |  |
| Picos pontiagudos | -0,7 | 0,9 | neve | #859dff | #3f76e4 |  |  |
| Picos congelados | -0,7 | 0,9 | neve | #859dff | #3f76e4 |  |  |
| Rio congelado | 0 | 0,5 | neve | #7fa1ff | #3938c9 |  |  |
| Oceano congelado | 0 * | 0,5 | neve | #7fa1ff | #3938c9 |  |  |
| Oceano congelado profundo | 0,5 * | 0,5 | chuva | #7ba4ff | #3938c9 |  |  |
| Taiga | 0,25 | 0,8 | chuva | #7da3ff | #3f76e4 |  |  |
| Taiga de pinheiros antigos | 0,3 | 0,8 | chuva | #7ca3ff | #3f76e4 |  |  |
| Taiga de abetos antigos | 0,25 | 0,8 | chuva | #7da3ff | #3f76e4 |  |  |
| Colinas das ventanias | 0,2 | 0,3 | chuva | #7da2ff | #3f76e4 |  |  |
| Colinas de cascalho das ventanias | 0,2 | 0,3 | chuva | #7da2ff | #3f76e4 |  |  |
| Floresta das ventanias | 0,2 | 0,3 | chuva | #7da2ff | #3f76e4 |  |  |
| Costa rochosa | 0,2 | 0,3 | chuva | #7da2ff | #3f76e4 |  |  |
| Oceano frio | 0,5 | 0,5 | chuva | #7ba4ff | #3d57d6 |  |  |
| Oceano frio profundo | 0,5 | 0,5 | chuva | #7ba4ff | #3d57d6 |  |  |
| Floresta salpicada | 0,6 | 0,6 | chuva | #7ca3ff | #375154 | #ccd8e2 | grama #df6827, folhas #e68e30, folhas secas #8c3a04 |
| Planície | 0,8 | 0,4 | chuva | #78a7ff | #3f76e4 |  |  |
| Planície de girassóis | 0,8 | 0,4 | chuva | #78a7ff | #3f76e4 |  |  |
| Floresta | 0,7 | 0,8 | chuva | #79a6ff | #3f76e4 |  |  |
| Floresta de flores | 0,7 | 0,8 | chuva | #79a6ff | #3f76e4 |  |  |
| Floresta de bétulas | 0,6 | 0,6 | chuva | #7aa5ff | #3f76e4 |  |  |
| Floresta de bétulas antigas | 0,6 | 0,6 | chuva | #7aa5ff | #3f76e4 |  |  |
| Floresta escura | 0,7 | 0,8 | chuva | #79a6ff | #3f76e4 |  | grama: regra própria (floresta escura), folhas secas #7b5334 |
| Jardim pálido | 0,7 | 0,8 | chuva | #b9b9b9 | #76889d | #817770 | grama #778272, folhas #878d76, folhas secas #a0a69c |
| Cerejal | 0,5 | 0,8 | chuva | #7ba4ff | #5db7ef | na água #5db7ef | grama #b6db61, folhas #b6db61 |
| Pradaria | 0,5 | 0,8 | chuva | #7ba4ff | #0e4ecf |  |  |
| Picos rochosos | 1 | 0,3 | chuva | #76a8ff | #3f76e4 |  |  |
| Pântano | 0,8 | 0,9 | chuva | #78a7ff | #617b64 | na água #232317 | grama: regra própria (pântano), folhas #6a7039, folhas secas #7b5334 |
| Manguezal | 0,8 | 0,9 | chuva | #78a7ff | #3a7a6a | #c0d8ff | grama: regra própria (pântano), folhas #8db127, folhas secas #7b5334 |
| Rio | 0,5 | 0,5 | chuva | #7ba4ff | #3f76e4 |  |  |
| Praia | 0,8 | 0,4 | chuva | #78a7ff | #3f76e4 |  |  |
| Oceano | 0,5 | 0,5 | chuva | #7ba4ff | #3f76e4 |  |  |
| Oceano profundo | 0,5 | 0,5 | chuva | #7ba4ff | #3f76e4 |  |  |
| Campos de cogumelos | 0,9 | 1 | chuva | #77a8ff | #3f76e4 |  |  |
| Selva | 0,95 | 0,9 | chuva | #77a8ff | #3f76e4 |  |  |
| Selva esparsa | 0,95 | 0,8 | chuva | #77a8ff | #3f76e4 |  |  |
| Selva de bambu | 0,95 | 0,9 | chuva | #77a8ff | #3f76e4 |  |  |
| Savana | 2 | 0 | nada | #6eb1ff | #3f76e4 |  |  |
| Planalto de savana | 2 | 0 | nada | #6eb1ff | #3f76e4 |  |  |
| Savana das ventanias | 2 | 0 | nada | #6eb1ff | #3f76e4 |  |  |
| Deserto | 2 | 0 | nada | #6eb1ff | #3f76e4 |  |  |
| Terras áridas | 2 | 0 | nada | #6eb1ff | #3f76e4 |  | grama #90814d, folhas #9e814d |
| Terras áridas erodidas | 2 | 0 | nada | #6eb1ff | #3f76e4 |  | grama #90814d, folhas #9e814d |
| Terras áridas florestadas | 2 | 0 | nada | #6eb1ff | #3f76e4 |  | grama #90814d, folhas #9e814d |
| Oceano quente | 0,5 | 0,5 | chuva | #7ba4ff | #43d5ee | na água #041f33 |  |
| Oceano morno | 0,5 | 0,5 | chuva | #7ba4ff | #45adf2 | na água #041633 |  |
| Oceano morno profundo | 0,5 | 0,5 | chuva | #7ba4ff | #45adf2 | na água #041633 |  |
| Cavernas verdejantes | 0,5 | 0,5 | chuva | #7ba4ff | #3f76e4 |  |  |
| Cavernas de espeleotemas | 0,8 | 0,4 | chuva | #78a7ff | #3f76e4 |  |  |
| Profundezas sombrias | 0,8 | 0,4 | chuva | #78a7ff | #3f76e4 |  |  |
| Cavernas de enxofre | 0,8 | 0,4 | chuva | #78a7ff | #34bf89 | #8cb831 | grama #aba64f |
| Cavernas de gelo | 0 | 0 | neve | #7fa1ff | #14559b | #14559b |  |
| Descampado do Nether | 2 | 0 | nada |  | #3f76e4 | #330808 |  |
| Vale de areia das almas | 2 | 0 | nada |  | #3f76e4 | #1b4745 |  |
| Floresta carmesim | 2 | 0 | nada |  | #3f76e4 | #330303 |  |
| Floresta distorcida | 2 | 0 | nada |  | #3f76e4 | #1a051a |  |
| Deltas de basalto | 2 | 0 | nada |  | #3f76e4 | #685f70 |  |
| O End | 0,5 | 0,5 | nada | #000000 | #3f76e4 | #181318 |  |
| Terras altas do End | 0,5 | 0,5 | nada | #000000 | #3f76e4 | #181318 |  |
| Interior do End | 0,5 | 0,5 | nada | #000000 | #3f76e4 | #181318 |  |
| Zona estéril do End | 0,5 | 0,5 | nada | #000000 | #3f76e4 | #181318 |  |
| Ilhas pequenas do End | 0,5 | 0,5 | nada | #000000 | #3f76e4 | #181318 |  |
| O vazio | 0,5 | 0,5 | nada | #7ba4ff | #3f76e4 |  |  |

- **Cor da grama e das folhas:** sai de duas imagens de 256×256, uma para grama e outra para folhas. A posição é `x = (1 − temperatura) × 255` e `y = (1 − umidade × temperatura) × 255`, com temperatura e umidade limitadas entre 0 e 1. Folhas secas do chão têm uma terceira imagem.
- Abeto (`#619961`) e bétula (`#80A755`) têm cor fixa em qualquer bioma.
- Pântano e manguezal usam duas cores de grama em manchas de ruído: `#4C763C` e `#6A7039`. Na floresta escura a cor comum é misturada com `#28340A` e dá `#507A32`.
- **Cor do céu:** `T = temperatura ÷ 3`, limitado entre −1 e 1; matiz `0,6222 − 0,05 × T`, saturação `0,5 + 0,1 × T`, brilho 1. Por isso o céu do deserto é mais azul que o da neve.
- **Transição entre biomas:** grama, folhas e água usam a média das cores num quadrado em volta do bloco. O lado vem da opção "Transição de biomas". Céu e neblina usam uma média suave de 5×5×5 em volta da câmera.
- **Escondida:** o jardim pálido não tem música nenhuma, com volume zerado. As cavernas de gelo usam a música das cavernas de enxofre.
- O fogo se apaga mais rápido em biomas úmidos: pântano, manguezal, selva, selva de bambu, campos de cogumelos, encostas nevadas, picos pontiagudos e congelados.

### 13.4 O terreno

- **Densidade:** para cada bloco o jogo calcula um número. Acima de 0 é rocha, abaixo é ar. Continente, erosão e PV empurram esse número para cima ou para baixo conforme a altura; o ruído 3D cria saliências, arcos e ilhas soltas.
- **Rocha:** rocha matriz completa em −64 e aos pedaços até −60; ardosiabissal até 0 e misturada até 7; pedra acima.
- **Superfície:** cerca de 5 blocos, com espessura variável. Regra geral: grama em cima, terra embaixo. Em água rasa é terra; em água funda, cascalho sobre pedra.

| Bioma | Chão |
|---|---|
| Deserto, praia, oceano quente | areia, com arenito embaixo (mais fundo no deserto) |
| Picos de gelo | bloco de neve |
| Campos de cogumelos | micélio |
| Manguezal | barro |
| Cavernas de espeleotemas | pedra |
| Terras áridas florestadas (acima do 97), floresta salpicada | terra infértil e grama em manchas |
| Taigas antigas | terra infértil, podzol e grama em manchas |
| Picos rochosos | faixas de calcita e pedra |
| Costa rochosa | faixas de cascalho e pedra |
| Bosque, encostas nevadas | bloco de neve com manchas de **neve em pó** |
| Picos congelados | neve, faixas de gelo compactado e manchas de gelo |
| Colinas das ventanias | pedra com manchas de grama; as de cascalho trocam por cascalho |
| Savana das ventanias | faixas de pedra e manchas de terra infértil |
| Pântano, manguezal | no nível da água, buracos de 1 bloco cheios de água |

- Nos picos e nas encostas nevadas os paredões virados para o norte e para o leste ficam de pedra (gelo compactado nos picos congelados).
- **Terras áridas:** 1 camada de areia vermelha e terracota laranja embaixo. Acima do Y 74 entram as faixas coloridas: 192 camadas sorteadas pela semente em vermelho, laranja, amarelo, marrom, branco e cinza-claro, que sobem e descem até 7 blocos conforme o lugar. Só nas erodidas nascem as torres finas, algumas com mais de 100 blocos.
- **Buracos de erosão:** onde a espessura da superfície dá 0, a rocha fica exposta.
- **Picos** podem chegar ao Y 256, onde são cortados retos.

### 13.5 Cavernas, ravinas e água subterrânea

| Tipo | Como é |
|---|---|
| Queijo | salões enormes, com pilares de pedra |
| Espaguete | túneis longos e largos |
| Macarrão | túneis finos, de 1 a 5 blocos |
| Caverna antiga (escavador) | 15% por chunk, começa entre Y −56 e 180; mais 7% entre −56 e 47. Túneis de 85 a 112 blocos com ramos; 1 em 4 começa numa sala redonda |
| Ravina (escavador) | 1% por chunk, começa entre Y 10 e 67 |

- As cavernas de ruído existem de −59 até 256 e saem à superfície. Os escavadores não cortam areia vermelha nem bloco de neve.
- **Aquíferos:** cada região subterrânea tem o próprio nível de líquido.
  - Do Y −55 para baixo todo ar vira **lava**, sempre.
  - Acima disso, um ruído decide: seca, alagada até o nível do mar, ou com nível próprio. Embaixo de rio e mar é quase sempre alagada.
  - Os níveis próprios ficam em volta de −20, 20, 60 e 100. Viram lava em vez de água só quando o nível está em −10 ou menos.
  - Entre dois líquidos diferentes nasce uma parede de pedra. Às vezes ela falha, e daí surgem as cachoeiras.
  - **Escondida:** as profundezas sombrias nunca têm água nem lava acima do −55.

### 13.6 Minérios

Tentativas por chunk. "Triangular" quer dizer que o meio da faixa é o mais provável; "igual" que toda altura vale o mesmo. "Exposto" é a chance de o bloco ser descartado se encostar no ar (por isso alguns minérios quase não aparecem em caverna).

| Minério | Tentativas | Altura | Veio até | Exposto |
|---|---|---|---|---|
| Carvão | 30 | igual, 136 ao topo | 17 | 0% |
| | 20 | triangular, 0 a 192 (pico 96) | 17 | 50% |
| Ferro | 90 | triangular, 80 a 384 (pico 232) | 9 | 0% |
| | 10 | triangular, −24 a 56 (pico 16) | 9 | 0% |
| | 10 | igual, fundo a 72 | 4 | 0% |
| Cobre | 16 (nas cavernas de espeleotemas, veio de 20) | triangular, −16 a 112 (pico 48) | 10 | 0% |
| Ouro | 4 | triangular, −64 a 32 (pico −16) | 9 | 50% |
| | 0 a 1 | igual, −64 a −48 | 9 | 50% |
| Ouro nas terras áridas | mais 50 | igual, 32 a 256 | 9 | 0% |
| Redstone | 4 | igual, fundo a 15 | 8 | 0% |
| | 8 | triangular, cresce até o fundo a partir de −32 | 8 | 0% |
| Diamante | 7 | triangular, cresce até o fundo a partir de 16 | 4 | 50% |
| | 2 | igual, −64 a −4 | 8 | 50% |
| | 1 em 9 chunks | triangular, a partir de 16 | 12 | 70% |
| | 4 | triangular, a partir de 16 | 8 | 100% |
| Lápis-lazúli | 2 | triangular, −32 a 32 (pico 0) | 7 | 0% |
| | 4 | igual, fundo a 64 | 7 | 100% |
| Esmeralda (só em biomas de montanha) | 100 | triangular, −16 a 480 (pico 232) | 3 | 0% |

- **Biomas de esmeralda:** cerejal, bosque, pradaria, encostas nevadas, picos (pontiagudos, congelados e rochosos), colinas, colinas de cascalho e floresta das ventanias. São os mesmos da **pedra infestada** (14 tentativas, fundo a 63).
- **Melhores camadas segundo a Wiki:** carvão 45, cobre 43, lápis −2, ferro 14 (e bem mais nas montanhas), ouro −18, redstone e diamante −59, esmeralda 85.
- **Outras rochas:** terra 7 tentativas (0 a 160) e cascalho 14 (qualquer altura), manchas de até 33; granito, diorito e andesito 2 (0 a 60) e 1 em 6 (64 a 128), até 64; tufo 2 (fundo a 0), até 64; argila 46, só nas cavernas verdejantes.
- **Escondida, filões gigantes:** redes enormes que cortam o terreno. As de **cobre** ficam entre Y 0 e 50, com granito em volta; as de **ferro**, entre −60 e −8, com tufo. De 10% a 30% do filão é minério, e 2% desse minério vem como bloco de cobre ou ferro bruto.
- **Cavernas de gelo:** cada veio primeiro põe uma bola de pedra e depois o minério dentro, para ele não aparecer solto no gelo.

**No Nether** (altura contada do fundo ao teto):

| Bloco | Tentativas | Altura | Veio |
|---|---|---|---|
| Quartzo | 16 (32 nos deltas) | 10 a 117 | 14 |
| Ouro do Nether | 10 (20 nos deltas) | 10 a 117 | 10 |
| Detritos Ancestrais | 1 | triangular 8 a 24 (pico 16) | 3 |
| | 1 | 8 a 119 | 2 |
| Bloco de magma | 4 | 27 a 36 | 33 |
| Areia das almas (só no vale) | 12 | 0 a 31 | 12 |
| Pedra-negra; cascalho | 2 de cada | 5 a 31; 5 a 41 | 33 |

**Detritos Ancestrais** nunca nascem encostados no ar.

### 13.7 Enfeites do terreno

| Enfeite | Frequência |
|---|---|
| **Geodo de ametista** | 1 em 24 chunks, Y −58 a 30. Basalto liso, calcita e ametista; 8,3% são drusas; 95% nascem rachados |
| **Calabouço** | 10 tentativas acima do 0 e 4 abaixo |
| **Fóssil** | 1 em 64 chunks acima do 0 e 1 em 64 abaixo do −8, só em deserto, pântano e manguezal. 10% dos ossos faltam; outros 10% viram carvão (em cima) ou **diamante** (embaixo) |
| **Lago de lava** | 1 em 200 chunks na superfície; 1 em 9 embaixo da terra |
| **Nascentes** | 25 tentativas de água (até Y 192) e 20 de lava (mais no fundo). Nenhuma nas profundezas sombrias |
| **Poço do deserto** | 1 em 1.000 chunks de deserto. Tem 2 areias suspeitas embaixo da água |
| **Iceberg** | 1 em 16 chunks de oceano congelado; o de gelo azul, 1 em 200 |
| **Espigão de gelo** | 3 por chunk nos picos de gelo. Baixo e gordo, uns 15 blocos; alto e fino, mais de 50 |
| **Pedra musgosa** | 2 por chunk nas taigas antigas |
| **Recife de coral** | oceano quente, em manchas de ruído, com três formas: árvore, garra e cogumelo |
| **Pepino-do-mar** | 1 em 16 chunks |
| **Abóboras** | 1 em 300 chunks |
| **Melancias** | 1 em 6 na selva; 1 em 64 na selva esparsa |
| **Cana-de-açúcar** | 1 em 6; pântano 1 em 3; terras áridas 1 em 5; deserto sempre tenta |
| **Bagas doces** | 1 em 32 na taiga; 1 em 384 na versão rara |
| **Árvore de azaleia** | nasce na superfície **acima de uma caverna verdejante**: é a pista de onde cavar |
| **Fonte de enxofre** | 1 a 2 tentativas por chunk nas cavernas de enxofre; pelo mesmo caminho da azaleia, sobe do teto da caverna até a superfície |
| **Cogumelo gigante** | de 5 a 7 blocos; 1 em 12 sai com quase o dobro |

### 13.8 Árvores

Tentativas por chunk. Quase toda contagem tem 10% de chance de ganhar 1 a mais.

| Bioma | Árvores | O que sai |
|---|---|---|
| Planície | 0; em 1 de cada 20 chunks, 1 | ⅓ carvalho grande |
| Pradaria | 1 em 100 chunks | carvalho grande ou bétula alta, **sempre com colmeia** |
| Floresta | 10 | 20% bétula, 10% carvalho grande, resto carvalho |
| Floresta de flores | 6 | 20% bétula, 10% carvalho grande |
| Floresta de bétulas | 10 | bétula; na antiga, metade são altas |
| Floresta escura | 16 | ⅔ carvalho escuro, 5% cogumelo vermelho e 2,5% marrom gigantes, bétula e carvalho |
| Jardim pálido | 16 | carvalho pálido; 10% têm **Coração de Rangente** |
| Floresta salpicada | 6 | álamo laranja 35%, vermelho 30%, amarelo 13%; tronco caído 18%; abeto 4% |
| Cerejal | 10 | cerejeira |
| Taiga e bosque | 10 | ⅓ pinheiro (copa só no topo), resto abeto |
| Taiga de abetos antigos | 10 | ⅓ abeto gigante |
| Taiga de pinheiros antigos | 10 | 31% pinheiro gigante, 2,6% abeto gigante |
| Floresta das ventanias | 3 | ⅔ abeto |
| Selva | 50 | 10% carvalho grande, metade arbusto, ⅓ do resto selva gigante |
| Selva esparsa | 2 | igual, sem gigantes |
| Selva de bambu | 30 | mais o bambu |
| Savana | 1 (das ventanias, 2) | 80% acácia |
| Pântano | 2 | carvalho com trepadeiras |
| Manguezal | 25 | 85% mangue alto |
| Terras áridas florestadas | 5 | carvalho |
| Rio e oceano | 0, às vezes 1 | carvalho |

- **Tronco caído:** 1,25% das árvores comuns. O toco tem 75% de chance de vir com trepadeiras. Bétula e abeto caídos podem ter cogumelos em cima; o álamo caído pode ter políporos.
- **Colmeias naturais:** 5% nos carvalhos da planície e nas cerejeiras, 2% na floresta de flores, 1% nos mangues, 0,2% nas florestas comuns e 100% na pradaria.

### 13.9 Nether

- Dois pares de alturas fazem um chão e um teto grossos com vão no meio. O mar de lava fica no Y 31. Rocha matriz de 0 a 4 e de 123 a 127, inteira só na primeira e na última camada.
- Biomas por temperatura, umidade e um deslocamento próprio, sem altura: descampado, vale de areia das almas, floresta carmesim, floresta distorcida e deltas de basalto.
- Cavernas de escavador em 20% dos chunks, entre 0 e 126, cheias de lava abaixo do 31.
- **Enfeites:** pedra-luminosa pendurada no teto (10 tentativas mais 0 a 9), 8 fontes de lava abertas e 16 fechadas dentro da rocha, fogo em manchas, colunas de basalto, 40 deltas por camada nos deltas de basalto, fungos gigantes nas duas florestas.
- **Fóssil do Nether:** estrutura do vale das almas, de 5 a 27 blocos de osso. 1 em 3 tem um **Ghast Seco** ao lado.

### 13.10 End

- **Ilha central:** pedra do End, com o portal de saída no meio e 10 torres de obsidiana em círculo. Vai até 1.024 blocos do centro só vazio em volta.
- **Ilhas de fora:** começam a uns 1.000 blocos. A erosão escolhe entre terras altas, interior, zona estéril e ilhas pequenas. As ilhas soltas saem em 1 a cada 14 chunks, entre Y 55 e 70.
- **Plantas-do-coro:** de 0 a 4 por chunk nas terras altas.
- **Portal de travessia solto:** 1 em 700 chunks nas terras altas. Leva de volta ao ponto de chegada do End.
- A plataforma de chegada é de obsidiana, em X 100, Y 49, Z 0.

### 13.11 Tipos de mundo

| Tipo | O que muda |
|---|---|
| Padrão | tudo o que está neste capítulo |
| Superplano | camadas escolhidas à mão; nove predefinições |
| Biomas vastos | zonas de clima cerca de 4 vezes maiores; montanhas e rios do mesmo tamanho |
| Amplificado | relevo esticado, com picos que podem bater no 320 |
| Bioma único | um bioma só na Superfície (o jogo aceita até bioma do Nether, com resultado estranho) |
| Depuração | aparece segurando Alt: todos os estados de bloco em grade |

**Predefinições do superplano**, de baixo para cima:

| Nome | Camadas | Estruturas |
|---|---|---|
| Plano clássico | rocha matriz 1, terra 2, grama 1 | vilas |
| Sonho dos mineiros | rocha matriz 1, pedra 230, terra 5, grama 1 (colinas das ventanias) | minas, fortalezas |
| Mundo aquático | rocha matriz 1, ardosiabissal 64, pedra 5, terra 5, cascalho 5, água 90 | ruínas, naufrágios, monumentos |
| Superfície | rocha matriz 1, pedra 59, terra 3, grama 1 | vilas, minas, postos, portais, fortalezas; lagos |
| Reino nevado | rocha matriz 1, pedra 59, terra 3, grama 1, neve 1 | vilas, iglus |
| Poço sem fundo | pedregulho 2, terra 3, grama 1 | vilas |
| Deserto | rocha matriz 1, pedra 3, arenito 52, areia 8 | vilas, pirâmides, minas, fortalezas |
| Pronto para Redstone | rocha matriz 1, pedra 3, arenito 116 | nenhuma |
| O vazio | ar | só a plataforma do nascimento |

- **Escondida:** o código de texto do superplano guarda só camadas e bioma. As estruturas da predefinição se perdem ao copiar o código.

### 13.12 Onde as estruturas aparecem

O mundo é dividido em quadrados. Cada quadrado sorteia **um** ponto; se o bioma dali não serve, não nasce nada. "Distância" é o lado do quadrado e "mínimo" o espaço garantido entre duas, tudo em chunks (16 blocos).

| Estrutura | Distância | Mínimo | Onde |
|---|---|---|---|
| Vila | 34 | 8 | planície, pradaria, deserto, savana, planície nevada, taiga |
| Posto de saqueadores | 32 | 8 | biomas de vila e de montanha. Só 20% dos sorteios valem, e nunca a menos de 10 chunks de uma vila |
| Pirâmide do deserto | 32 | 8 | deserto |
| Templo da selva | 32 | 8 | selva, selva de bambu |
| Cabana do pântano | 32 | 8 | pântano (manguezal não) |
| Iglu | 32 | 8 | planície, taiga e encostas nevadas |
| Mansão da floresta | 80 | 20 | floresta escura, jardim pálido |
| Acampamento abandonado | 37 | 8 | 18 biomas de floresta, taiga, savana, pântano, cerejal, pradaria e afins |
| Portal em ruínas | 40 | 15 | qualquer bioma da Superfície (menos profundezas sombrias) e do Nether |
| Naufrágio | 24 | 4 | oceanos; raro em praia |
| Ruína oceânica | 20 | 8 | oceanos: fria (pedra) ou quente (arenito) |
| Monumento oceânico | 32 | 5 | oceano profundo num raio de 16 blocos e água num raio de 29 |
| Tesouro enterrado | cada chunk de praia tem 1% | — | praia, praia nevada |
| Mina abandonada | cada chunk tem 0,4% | — | toda a Superfície menos profundezas sombrias; nas terras áridas é de carvalho escuro e chega à superfície |
| Cidade ancestral | 24 | 8 | profundezas sombrias, chão no Y −51 |
| Câmaras do Desafio | 34 | 12 | embaixo da terra, começo entre Y −40 e −20; não começa nas profundezas sombrias |
| Ruínas em trilha | 34 | 8 | taigas, bétulas antigas, selva |
| Fortaleza do Nether ou Bastião | 27 | 4 | um sorteio só: 40% fortaleza, 60% bastião. Nos deltas de basalto o bastião vira fortaleza |
| Fóssil do Nether | 2 | 1 | vale de areia das almas |
| Cidade do End | 20 | 11 | terras altas e interior do End |

- **Fortaleza subterrânea:** são exatamente **128**, em 8 anéis em volta do centro do mundo:

| Anel | Quantas | Distância do centro (blocos) |
|---|---|---|
| 1 | 3 | 1.280 a 2.816 |
| 2 | 6 | 4.352 a 5.888 |
| 3 | 10 | 7.424 a 8.960 |
| 4 | 15 | 10.496 a 12.032 |
| 5 | 21 | 13.568 a 15.104 |
| 6 | 28 | 16.640 a 18.176 |
| 7 | 36 | 19.712 a 21.248 |
| 8 | 9 | 22.784 a 24.320 |

- As de um mesmo anel ficam em ângulos iguais: as 3 primeiras formam um triângulo. O jogo empurra cada uma para o bioma de terra mais próximo.
- **Escondida:** no anel 8 caberiam 10 e uma nunca nasce, por isso sobra um vão no círculo.
- Calabouço, geodo, fóssil da Superfície e poço do deserto **não são estruturas**: aparecem mesmo com "Gerar estruturas" desligado e o `/locate` não os encontra.
- As criaturas que vêm com a estrutura nascem na hora em que ela é colocada e, em geral, não somem.

### 13.13 Cada estrutura

- **Vila:** um ponto de encontro com sino no centro, casas, oficinas, plantações, currais e postes de luz ligados por caminhos. 5 estilos: planície, deserto, savana, nevada e taiga. **2% nascem abandonadas:** aldeões viram aldeões zumbis, sem portas, tochas ou lampiões, com teias e vidro marrom. Plantações sorteadas por estilo:

| | Trigo | Cenoura | Batata | Beterraba | Melancia | Abóbora |
|---|---|---|---|---|---|---|
| Planície | 50,4% | 30% | 14% | 5,6% | — | — |
| Deserto | 72% | — | — | 20% | 8% | — |
| Savana | 90% | — | — | — | 10% | — |
| Nevada | 18% | 10% | 72% | — | — | — |
| Taiga | 56% | — | 14% | — | — | 30% |

- **Posto de saqueadores:** torre com baú no alto, sempre, e até 15 anexos (tendas, alvos, pilhas de tronco, jaulas). 85% têm ao menos um golem de ferro preso e 50% têm jaula com até 3 serenos. Saqueadores continuam nascendo numa área de 72×54×72 para sempre.
- **Pirâmide do deserto:** sob o bloco azul do centro há um poço com 4 baús. No fundo, uma placa de pressão de pedra liga 9 blocos de TNT. **Escondida:** atrás, à esquerda ou à direita, há uma sala enterrada de 5×5 com 6 a 8 areias suspeitas.
- **Templo da selva:** 3 andares. Armadilha com 2 fios e 2 ejetores de flecha. **Escondida:** o quebra-cabeça das 3 alavancas abre o segundo baú. Ordem: puxe a mais longe da escada, puxe a mais perto, volte a mais perto, volte a mais longe.
- **Cabana do pântano:** 1 bruxa e 1 gato preto que não somem. Bruxas continuam nascendo na área de 7×7×9. Caldeirão vazio e um cogumelo vermelho no vaso.
- **Iglu:** cama, fornalha, bancada. **Escondida:** metade tem um alçapão sob o tapete que leva a um porão com um aldeão e um aldeão zumbi presos, uma poção arremessável de Fraqueza e uma maçã dourada no baú: é a lição de como curar aldeão.
- **Mansão da floresta:** 3 andares sorteados. Vindicadores no térreo; do segundo em diante também invocadores (que dão Totem da Imortalidade). Serenos presos em celas. Quem morre ali não volta. **Escondida:** há salas sem porta nenhuma, um baú com 8 flores-de-alho, outro com 28 mudas de carvalho escuro, 2 pérolas de Ender na sala do portal falso e um machado de ferro com Eficiência I.
- **Acampamento abandonado:** barraca de lã branca, fogueira apagada, camas de palha e almofadas. São 10 barracas e 49 arredores por bioma, 8.820 combinações. **Escondida:** às vezes há um baú de cobre oxidado enterrado, com mapa para outra estrutura.
- **Portal em ruínas:** 5% são gigantes. Parte da obsidiana vem como obsidiana chorona. Pode nascer soterrado, na água ou no alto. Em lugar frio não tem lava; na água, a lava vira magma.
- **Naufrágio:** de pé, de lado ou virado, inteiro ou só um pedaço, até 3 baús (mantimentos na proa; mapa e tesouro na popa). O mapa aponta para um tesouro enterrado.
- **Tesouro enterrado:** um baú só, sempre no bloco 9, 9 do chunk. **Escondida:** com F3 dá para cavar na conta certa. É a única fonte de Coração do Mar.
- **Ruína oceânica:** 70% uma casa pequena; 30% uma grande, e 90% dessas com 4 a 8 pequenas em volta. Afogados que não somem. Areia suspeita das quentes é a única fonte de **ovo de farejador**.
- **Monumento oceânico:** labirinto de prismarinho com 3 guardiões-mestres: um no topo e um em cada ala. No miolo, 8 blocos de ouro dentro de prismarinho escuro. Algumas têm sala com cerca de 30 esponjas úmidas no teto. De monstro só nascem guardiões, de 2 a 4 por vez; axolotes e lulas-brilhantes não nascem ali.
- **Mina abandonada:** corredores de 3×3 com trilhos, teias, geradores de aranha-das-cavernas e carrinhos com baú. Sobre vãos vira ponte pendurada em correntes.
- **Fortaleza subterrânea:** escada em espiral, cruzamento de 5 saídas e até 50 salas num raio de 112 blocos. Sempre tem a sala do portal; se o sorteio não a fizer, o jogo recomeça a fortaleza. Paredes: 45% comuns, 30% musgosas, 20% rachadas e 5% infestadas de traças.
- **Cidade ancestral:** cerca de 220 blocos de lado e 20 de altura, com lã no chão para abafar passos. Nenhuma criatura nasce lá dentro além da sentinela. **Escondida:** embaixo do centro há salas secretas de redstone. Uma porta de pistão abre com vibração perto do bloco de ardosiabissal cinzelada; numa das três variantes só abre com quem come ou bebe.
- **Câmaras do Desafio:** entrada, átrio, dois corredores em L e câmaras com geradores do desafio e cofres (12.24). Uma sala secreta de cruzamento tem cama e um vaso com 3 linhas. A sala do fim sempre tem cofre sombrio. Blocos de cobre vêm encerados.
- **Ruínas em trilha:** só a ponta da torre aparece. Cada estrada tem 2 cascalhos suspeitos comuns; cada casa, 6 comuns e 3 raros. Só ali se acham quatro enfeites de armadura e o disco Relic.
- **Fortaleza do Nether:** pontes abertas e corredores fechados. Até 2 geradores de blaze. Tem lista própria de criaturas: blaze, piglin-zumbificado, esqueleto-wither, esqueleto e cubo de magma. **Escondida:** rende mais num vale das almas ou floresta distorcida, porque lá fora quase nada nasce para ocupar o limite.
- **Bastião em ruínas:** 4 tipos: ponte, estábulo de hoglin, moradias e sala do tesouro. Piglins, piglins bárbaros e hoglins dali não somem e não voltam.
- **Cidade do End:** torres de púrpura com shulkers. Cada lado de cada torre tem 50% de chance de ponte, e cada ponte 12,5% de ter o **navio**, no máximo um por cidade. No navio há os **Élitros** (numa moldura), uma cabeça de dragão, 2 baús e 2 Poções de Cura II.

### 13.14 O que sai em cada baú

Cada linha é um sorteio separado. A porcentagem é a chance de cada tentativa; o que falta para 100% é "nada". Número na frente é a quantidade; sem número é 1. "Encantado no nível 30" vale como mesa de encantamentos nesse nível.

#### Superfície

**Baú bônus do nascimento**

- 1 sorteio: 75% Machado de Madeira; 25% Machado de Pedra
- 1 sorteio: 75% Picareta de Madeira; 25% Picareta de Pedra
- 3 sorteios: 45,5% 1 a 2 Maçã; 27,3% cada 1 a 2 Pão, 1 a 2 Salmão Cru
- 4 sorteios: 24,4% cada 1 a 12 Graveto, 1 a 12 Tábuas de Carvalho; 7,3% cada 1 a 3 Tronco de Carvalho, 1 a 3 Tronco de Abeto, 1 a 3 Tronco de Bétula, 1 a 3 Tronco da Selva, 1 a 3 Tronco de Acácia, 1 a 3 Tronco de Carvalho Escuro, 1 a 3 Tronco de Mangue

**Pirâmide do deserto (4 baús)**

- 2 a 4 sorteios: 10,1% cada 4 a 6 Osso, 1 a 3 Olho de Aranha, 3 a 7 Carne Podre; 8,1% cada 1 a 5 Couro, Livro (encantado ao acaso), Maçã Dourada; 6,1% cada 1 a 5 Lingote de Ferro, 2 a 7 Lingote de Ouro, 1 a 3 Esmeralda, Armadura de Cobre para Cavalo, Armadura de Ferro para Cavalo; 4% Armadura de Ouro para Cavalo; 2% cada 1 a 3 Diamante, Armadura de Diamante para Cavalo; 0,81% Maçã Dourada Encantada
- 4 sorteios: 20% cada 1 a 8 Osso, 1 a 8 Pólvora, 1 a 8 Carne Podre, 1 a 8 Linha, 1 a 8 Areia
- 1 sorteio: 14,3% 2 Enfeite de Dunas

**Templo da selva (2 baús)**

- 2 a 6 sorteios: 22,5% 4 a 6 Osso; 18% 3 a 7 Carne Podre; 16,9% cada 2 a 7 Lingote de Ouro, 1 a 3 Bambu; 11,2% 1 a 5 Lingote de Ferro; 3,4% cada 1 a 3 Diamante, 1 a 5 Couro; 2,2% 1 a 3 Esmeralda; 1,1% cada Armadura de Cobre para Cavalo, Armadura de Ferro para Cavalo, Armadura de Ouro para Cavalo, Armadura de Diamante para Cavalo, Livro (encantado no nível 30)
- 1 sorteio: 33,3% 2 Enfeite da Selva

**Templo da selva, ejetores da armadilha**

- 1 a 2 vezes: 2 a 7 Flecha

**Iglu, porão**

- 2 a 8 sorteios: 23,8% cada 1 a 3 Maçã, 1 a 4 Carvão; 15,9% cada 1 a 3 Pepita de Ouro, Carne Podre, 2 a 3 Trigo; 3,2% Machado de Pedra; 1,6% Esmeralda
- sempre: Maçã Dourada
- disco Flurry — só 30%

**Posto de saqueadores**

- 0 a 1 vezes: Besta
- 2 a 3 sorteios: 41,2% 3 a 5 Trigo; 29,4% cada 2 a 5 Batata, 3 a 5 Cenoura
- 1 a 3 vezes: 2 a 3 Tronco de Carvalho Escuro
- 2 a 3 sorteios: 31,8% Frasco d'Encantamento; 18,2% cada 1 a 6 Linha, 2 a 7 Flecha; 13,6% cada 1 a 3 Gancho de Armadilha, 1 a 3 Lingote de Ferro; 4,5% Livro (encantado ao acaso)
- 0 a 1 vezes: Chifre de Cabra
- 1 sorteio: 25% 2 Enfeite de Sentinela

**Mansão da floresta**

- 1 a 3 sorteios: 18,7% Laço; 14% cada Maçã Dourada, disco 13, disco cat, Enxada de Diamante; 9,3% cada Peitoral de Cota de Malha, Livro (encantado ao acaso); 4,7% Peitoral de Diamante; 1,9% Maçã Dourada Encantada
- 1 a 4 sorteios: 28,6% 2 a 4 Agregado de Resina; 11,4% cada Pão, 1 a 4 Trigo; 8,6% cada 1 a 4 Pó de Redstone, 1 a 4 Carvão; 5,7% cada 1 a 4 Lingote de Ferro, Balde, 2 a 4 Sementes de Melancia, 2 a 4 Sementes de Abóbora, 2 a 4 Sementes de Beterraba; 2,9% 1 a 4 Lingote de Ouro
- 3 sorteios: 25% cada 1 a 8 Osso, 1 a 8 Pólvora, 1 a 8 Carne Podre, 1 a 8 Linha
- 1 sorteio: 50% Enfeite de Obsessor

**Portal em ruínas**

- 4 a 8 sorteios: 10,1% cada 1 a 2 Obsidiana, 1 a 4 Sílex, 9 a 18 Pepita de Ferro, Pederneira, Bola de Fogo; 3,8% cada Maçã Dourada, 4 a 24 Pepita de Ouro, Espada de Ouro (encantado ao acaso), Machado de Ouro (encantado ao acaso), Enxada de Ouro (encantado ao acaso), Pá de Ouro (encantado ao acaso), Picareta de Ouro (encantado ao acaso), Botas de Ouro (encantado ao acaso), Peitoral de Ouro (encantado ao acaso), Capacete de Ouro (encantado ao acaso), Calças de Ouro (encantado ao acaso); 1,3% cada 4 a 12 Fatia de Melancia Reluzente, Armadura de Ouro para Cavalo, Placa de Pressão de Pesagem Leve, 4 a 12 Cenoura Dourada, Relógio, 2 a 8 Lingote de Ouro; 0,25% cada Sino, Maçã Dourada Encantada, 1 a 2 Bloco de Ouro
- 1 sorteio: 66,7% 1 a 2 Magnetita

**Acampamento abandonado, baú comum**

- 4 a 6 sorteios: 6,2% cada 4 Flecha, Mapa em Branco, 2 a 4 Osso, Teia de Aranha, Bússola, 1 a 2 Mapa em Branco, 2 a 4 Pólvora, Vara de Pesca, Pederneira, 1 a 4 Frasco de Vidro, 1 a 3 Laço, 1 a 4 Couro, Trouxa, 1 a 4 Pele de Coelho, Sela, 1 a 3 Vela Branca
- 2 sorteios: 10% cada Arco, Balde, Machado de Cobre, Botas de Cobre, Peitoral de Cobre, Calças de Cobre, Lança de Cobre, Espada de Cobre, Luneta, Tesoura
- 1 sorteio: 12,5% cada Mapa de Acampamento da Selva de Bambu, Mapa de Acampamento do Cerejal, Mapa de Acampamento da Floresta de Bétulas, Mapa de Acampamento da Floresta Salpicada, Mapa de Acampamento da Floresta de Flores, Mapa de Acampamento do Jardim Pálido, Mapa de Acampamento do Pântano, Mapa de Acampamento da Floresta das Ventanias

**Acampamento abandonado, baú escondido**

- 2 sorteios: 20% cada Diamante, Poção de Cura, Poção de Salto, Poção de Visão Noturna, Poção de Agilidade
- 4 a 6 sorteios: 25% cada Mapa em Branco, 1 a 2 Lingote de Cobre, 1 a 2 Lingote de Ouro, Lingote de Ferro
- 0 a 1 sorteios: 25% cada Machado de Ferro, Botas de Ferro, Calças de Ferro, Lança de Ferro
- 1 sorteio: 14,3% cada Mapa de Cidade Ancestral Subterrânea, Mapa de Câmara do Desafio Subterrânea, Mapa de Mina Abandonada Subterrânea, Mapa de Pirâmide do Deserto, Mapa de Pirâmide da Selva, Mapa de Ruínas Oceânicas Quentes, Mapa de Mansão da Floresta

**Acampamento abandonado, barril**

- 4 a 8 sorteios: 7,1% cada 1 a 3 Flecha, 2 a 4 Osso, 1 a 2 Tigela, 1 a 3 Pão, 2 a 4 Carvão, Teia de Aranha, 1 a 3 Frasco de Vidro, 1 a 3 Couro, 1 a 4 Pele de Coelho, 1 a 2 Linha, 1 a 4 Trigo, 1 a 3 Vela Branca, 1 a 2 Almofada Branca, 2 a 4 Cama de Palha
- 1 sorteio: 33,3% cada Trouxa, Machado de Madeira, Vara de Pesca

#### Mar

**Tesouro enterrado**

- sempre: Coração do Mar
- 5 a 8 sorteios: 57,1% 1 a 4 Lingote de Ferro; 28,6% 1 a 4 Lingote de Ouro; 14,3% 1 a 2 TNT
- 1 a 3 sorteios: 33,3% cada 4 a 8 Esmeralda, 1 a 2 Diamante, 1 a 5 Cristais de Prismarinho
- 0 a 1 sorteios: 33,3% cada Túnica de Couro, Espada de Ferro, Lança de Ferro
- 2 sorteios: 50% cada 2 a 4 Bacalhau Assado, 2 a 4 Salmão Assado
- 0 a 2 vezes: Poção de Respiração Aquática
- 1 sorteio: 10,8% Armadura de Cobre para Náutilo; 5,4% Armadura de Ferro para Náutilo; 2,7% Armadura de Ouro para Náutilo; 1,1% Armadura de Diamante para Náutilo

**Naufrágio, baú do mapa**

- sempre: Mapa de Tesouro Enterrado
- 3 sorteios: 52,6% 1 a 10 Papel; 26,3% 1 a 5 Pena; 13,2% 1 a 5 Livro; 2,6% cada Bússola, Mapa em Branco, Relógio
- 1 sorteio: 16,7% 2 Enfeite do Litoral
- 1 sorteio: 10,8% Armadura de Cobre para Náutilo; 5,4% Armadura de Ferro para Náutilo; 2,7% Armadura de Ouro para Náutilo; 1,1% Armadura de Diamante para Náutilo

**Naufrágio, baú de mantimentos**

- 3 a 10 sorteios: 11,9% Ensopado Suspeito; 9,5% 1 a 12 Papel; 8,3% cada 2 a 6 Batata, 1 a 4 Bloco de Musgo, 2 a 6 Batata Venenosa, 4 a 8 Cenoura, 8 a 21 Trigo; 7,1% 2 a 8 Carvão; 6% 5 a 24 Carne Podre; 3,6% cada 1 a 5 Pólvora, Capuz de Couro (encantado ao acaso), Túnica de Couro (encantado ao acaso), Calças de Couro (encantado ao acaso), Botas de Couro (encantado ao acaso); 2,4% cada 1 a 3 Abóbora, 1 a 3 Bambu; 1,2% 1 a 2 TNT
- 1 sorteio: 16,7% 2 Enfeite do Litoral
- 1 sorteio: 10,8% Armadura de Cobre para Náutilo; 5,4% Armadura de Ferro para Náutilo; 2,7% Armadura de Ouro para Náutilo; 1,1% Armadura de Diamante para Náutilo

**Naufrágio, baú do tesouro**

- 3 a 6 sorteios: 60% 1 a 5 Lingote de Ferro; 26,7% 1 a 5 Esmeralda; 6,7% 1 a 5 Lingote de Ouro; 3,3% cada Diamante, Frasco d'Encantamento
- 2 a 5 sorteios: 62,5% 1 a 10 Pepita de Ferro; 25% 1 a 10 Lápis-Lazúli; 12,5% 1 a 10 Pepita de Ouro
- 1 sorteio: 16,7% 2 Enfeite do Litoral
- 1 sorteio: 10,8% Armadura de Cobre para Náutilo; 5,4% Armadura de Ferro para Náutilo; 2,7% Armadura de Ouro para Náutilo; 1,1% Armadura de Diamante para Náutilo

**Ruína oceânica pequena**

- 2 a 8 sorteios: 33,3% cada 1 a 4 Carvão, 2 a 3 Trigo; 16,7% Carne Podre; 6,7% cada Machado de Pedra, Lança de Pedra; 3,3% Esmeralda
- 1 sorteio: 41,7% cada Vara de Pesca (encantado ao acaso), Mapa de Tesouro Enterrado; 8,3% cada Túnica de Couro, Capacete de Ouro
- 1 sorteio: 10,8% Armadura de Cobre para Náutilo; 5,4% Armadura de Ferro para Náutilo; 2,7% Armadura de Ouro para Náutilo; 1,1% Armadura de Diamante para Náutilo

**Ruína oceânica grande**

- 2 a 8 sorteios: 30,3% cada 1 a 4 Carvão, 1 a 3 Pepita de Ouro, 2 a 3 Trigo; 6,1% Lança de Pedra; 3% Esmeralda
- 1 sorteio: 43,5% Mapa de Tesouro Enterrado; 21,7% cada Livro (encantado ao acaso), Vara de Pesca (encantado ao acaso); 4,3% cada Maçã Dourada, Túnica de Couro, Capacete de Ouro
- 1 sorteio: 10,8% Armadura de Cobre para Náutilo; 5,4% Armadura de Ferro para Náutilo; 2,7% Armadura de Ouro para Náutilo; 1,1% Armadura de Diamante para Náutilo

#### Subterrâneo

**Calabouço**

- 1 a 3 sorteios: 13,9% cada 1 a 5 Couro, Etiqueta; 10,4% cada Maçã Dourada, disco 13, disco cat, Armadura de Cobre para Cavalo, Armadura de Ferro para Cavalo; 6,9% cada Armadura de Ouro para Cavalo, Livro (encantado ao acaso); 3,5% Armadura de Diamante para Cavalo; 1,4% cada Maçã Dourada Encantada, disco otherside
- 1 a 4 sorteios: 16% cada Pão, 1 a 4 Trigo; 12% cada 1 a 4 Pó de Redstone, 1 a 4 Carvão; 8% cada 1 a 4 Lingote de Ferro, Balde, 2 a 4 Sementes de Melancia, 2 a 4 Sementes de Abóbora, 2 a 4 Sementes de Beterraba; 4% 1 a 4 Lingote de Ouro
- 3 sorteios: 25% cada 1 a 8 Osso, 1 a 8 Pólvora, 1 a 8 Carne Podre, 1 a 8 Linha

**Mina abandonada (carrinhos com baú)**

- 1 sorteio: 42,3% Etiqueta; 28,2% Maçã Dourada; 14,1% Livro (encantado ao acaso); 7% Picareta de Ferro; 1,4% Maçã Dourada Encantada
- 2 a 4 sorteios: 15,3% cada 1 a 3 Pão, 3 a 6 Bagas Brilhantes; 10,2% cada 1 a 5 Lingote de Ferro, 3 a 8 Carvão, 2 a 4 Sementes de Melancia, 2 a 4 Sementes de Abóbora, 2 a 4 Sementes de Beterraba; 5,1% cada 1 a 3 Lingote de Ouro, 4 a 9 Pó de Redstone, 4 a 9 Lápis-Lazúli; 3,1% 1 a 2 Diamante
- 3 sorteios: 33,3% 4 a 8 Trilho; 25% 1 a 16 Tocha; 16,7% disco Bounce (nos biomas Cavernas de enxofre); 8,3% cada 1 a 4 Trilho Elétrico, 1 a 4 Trilho Detector, 1 a 4 Trilho Ativador

**Fortaleza subterrânea, corredor do altar**

- 2 a 3 sorteios: 14,9% cada 1 a 3 Pão, 1 a 3 Maçã; 9,9% cada Pérola de Ender, 1 a 5 Lingote de Ferro; 5% cada 1 a 3 Lingote de Ouro, 4 a 9 Pó de Redstone, Picareta de Ferro, Espada de Ferro, Peitoral de Ferro, Capacete de Ferro, Calças de Ferro, Botas de Ferro; 3% 1 a 3 Diamante; 1% cada Maçã Dourada, 1 a 5 Couro, Armadura de Cobre para Cavalo, Armadura de Ferro para Cavalo, Armadura de Ouro para Cavalo, Armadura de Diamante para Cavalo, disco otherside, Livro (encantado no nível 30)
- 1 sorteio: 10% Enfeite de Olho

**Fortaleza subterrânea, sala do depósito**

- 1 a 4 sorteios: 24,2% cada 1 a 3 Pão, 1 a 3 Maçã; 16,1% cada 1 a 5 Lingote de Ferro, 3 a 8 Carvão; 8,1% cada 1 a 3 Lingote de Ouro, 4 a 9 Pó de Redstone; 1,6% cada Picareta de Ferro, Livro (encantado no nível 30)

**Fortaleza subterrânea, biblioteca**

- 2 a 10 sorteios: 38,5% cada 1 a 3 Livro, 2 a 7 Papel; 19,2% Livro (encantado no nível 30); 1,9% cada Mapa em Branco, Bússola
- sempre: Enfeite de Olho

**Cidade ancestral**

- 5 a 10 sorteios: 8% 6 a 15 Carvão; 5,7% cada 1 a 3 Poção de Regeneração II, Livro (encantado ao acaso), 3 a 10 Livro, 1 a 15 Osso, 1 a 15 Tocha das Almas; 4,6% cada 1 a 3 Fragmento de Eco, 1 a 3 Fragmento de Disco; 3,4% cada Livro (Passos Furtivos), 4 a 10 Sculk, 1 a 3 Sensor de Sculk, 1 a 4 Vela, 1 a 15 Fragmento de Ametista, 1 a 3 Frasco d'Encantamento, 1 a 15 Bagas Brilhantes, Calças de Ferro (encantado no nível 20 a 39), Folhelho das Almas Cinzelado; 2,3% cada Bússola, 1 a 2 Catalisador de Sculk, Enxada de Diamante (gasto, encantado no nível 30 a 50), Laço, Armadura de Diamante para Cavalo, 1 a 5 Couro, disco 13, disco cat, Calças de Diamante (encantado no nível 30 a 50); 1,1% cada 1 a 2 Maçã Dourada Encantada, disco otherside
- 1 sorteio: 5% Enfeite das Profundezas; 1,2% Enfeite de Silêncio

**Cidade ancestral, geladeira**

- 4 a 10 sorteios: 44,4% 2 a 6 Bola de Neve; 22,2% 2 a 6 Gelo Compactado; 11,1% cada 2 a 6 Ensopado Suspeito, 1 a 10 Cenoura Dourada, 1 a 10 Batata Assada

#### Câmaras do Desafio

**Entrada**

- 2 a 3 sorteios: 27,8% cada Machado de Madeira, 2 a 8 Favo de Mel, 5 a 10 Flecha; 13,9% 2 a 5 Graveto; 2,8% Chave do Desafio

**Corredor**

- 1 a 3 sorteios: 15,8% 8 a 20 Tufo; 10,5% cada Machado de Pedra (gasto), Picareta de Pedra (gasto), 1 a 2 Pérola de Ender, 1 a 4 Placa Suspensa de Bambu, 3 a 6 Tábuas de Bambu, 2 a 10 Andaime, 3 a 6 Tocha; 5,3% cada Machado de Ferro (gasto, encantado ao acaso), 2 a 8 Favo de Mel

**Cruzamento**

- 1 a 3 sorteios: 23,3% cada 1 a 4 Bolo, 8 a 20 Fragmento de Ametista, 1 a 2 Bloco de Ferro; 11,6% 1 a 2 Diamante; 5,8% cada 1 a 3 Bloco de Esmeralda, Machado de Diamante (gasto), Picareta de Diamante (gasto); 1,2% Bloco de Diamante

**Cruzamento, barril**

- 1 a 3 sorteios: 30,3% cada 5 a 15 Tábuas de Bambu, 6 a 10 Batata Assada; 12,1% cada Machado de Ouro (gasto), Picareta de Ouro (gasto); 3% cada Machado de Diamante (gasto, encantado ao acaso), Picareta de Diamante (gasto), 1 a 3 Diamante, Bússola (gasto), 1 a 2 Balde

**Suprimentos**

- 3 a 5 sorteios: 11,1% cada 4 a 14 Flecha, 2 a 4 Batata Assada, 2 a 10 Bagas Brilhantes, Picareta de Pedra (gasto); 5,6% cada 4 a 8 Flecha de Veneno, 4 a 8 Flecha de Lentidão, 3 a 6 Tábuas de Acácia, 2 a 5 Bloco de Musgo, 2 a 5 Farinha de Osso, 5 a 10 Tufo, 3 a 6 Tocha, 2 Poção de Regeneração, 2 Poção de Força, Balde de Leite

**Cofre, comuns**

- 1 sorteio: 16% cada 2 a 8 Flecha, 2 a 8 Flecha de Veneno, 2 a 4 Esmeralda; 12% cada 1 a 3 Projétil de Vento, 1 a 4 Lingote de Ferro, 1 a 2 Frasco de Mel; 8% Frasco Sombrio (nível I a II); 4% cada 4 a 12 Projétil de Vento, 1 a 2 Diamante

**Cofre, raros**

- 1 sorteio: 13% cada 2 a 4 Esmeralda, Escudo (gasto), Arco (encantado no nível 5 a 15); 8,7% cada Besta (encantado no nível 5 a 20), Machado de Ferro (encantado no nível 0 a 10), Peitoral de Ferro (encantado no nível 0 a 10), 1 a 2 Cenoura Dourada, Livro (Afiação ou Ruína dos Artrópodes ou Eficiência ou Fortuna ou Toque Suave ou Peso-Pena), Livro (Correnteza ou Lealdade ou Condutividade ou Empalamento ou Remendo); 4,3% cada Peitoral de Diamante (encantado no nível 5 a 15), Machado de Diamante (encantado no nível 5 a 15)

**Cofre, únicos**

- 1 sorteio: 33,3% Maçã Dourada; 25% Enfeite de Parafuso; 16,7% cada Figura para Estandarte de Vórtice, disco Precipice; 8,3% Tridente

**Cofre sombrio, comuns**

- 1 sorteio: 33,3% 4 a 10 Esmeralda; 26,7% 8 a 12 Projétil de Vento; 20% 4 a 12 Flecha de Lentidão IV; 13,3% 2 a 3 Diamante; 6,7% Frasco Sombrio (nível III a V)

**Cofre sombrio, raros**

- 1 sorteio: 17,2% Bloco de Esmeralda; 13,8% cada Bloco de Ferro, Besta (encantado no nível 5 a 20); 10,3% cada Maçã Dourada, Machado de Diamante (encantado no nível 10 a 20), Peitoral de Diamante (encantado no nível 10 a 20); 6,9% cada Livro (Repulsão ou Impacto ou Julgamento ou Saque ou Multidisparo), Livro (Ruptura ou Densidade), Livro (Rajada de Vento 1); 3,4% Bloco de Diamante

**Cofre sombrio, únicos**

- 1 sorteio: 30% cada Maçã Dourada Encantada, Enfeite de Fluxo; 20% Figura para Estandarte de Espiral; 10% cada disco Creator, Núcleo Pesado

**Vasos**

- 1 sorteio: 35,6% 1 a 3 Esmeralda; 28,5% cada 2 a 8 Flecha, 1 a 2 Lingote de Ferro; 2,8% Chave do Desafio; 1,4% cada disco Creator (Caixa Musical), 1 a 2 Diamante, Bloco de Esmeralda; 0,28% Bloco de Diamante

**Ejetores da câmara**

- 1 sorteio: 20,7% cada 4 a 8 Bola de Neve, 4 a 8 Bola de Fogo; 13,8% cada Balde de Água, 4 a 8 Flecha; 6,9% 4 a 8 Ovo; 3,4% cada 2 a 5 Poção Arremessável de Lentidão, 2 a 5 Poção Arremessável de Veneno, 2 a 5 Poção Arremessável de Fraqueza, 2 a 5 Poção Prolongada de Lentidão, 2 a 5 Poção Prolongada de Veneno, 2 a 5 Poção Prolongada de Fraqueza, 2 a 5 Poção Prolongada de Cura

**Ejetores do corredor**

- sempre: 4 a 8 Flecha

**Ejetores de água**

- sempre: Balde de Água

#### Vilas

**Casa da planície**

- 3 a 8 sorteios: 23,3% cada 1 a 7 Batata, 1 a 4 Pão, 1 a 5 Maçã; 11,6% 1 a 2 Muda de Carvalho; 4,7% cada Dente-de-Leão, 1 a 4 Esmeralda; 2,3% cada 1 a 3 Pepita de Ouro, Papoula, Livro, Pena
- 1 sorteio: 33,3% Trouxa

**Casa do deserto**

- 3 a 8 sorteios: 27,8% cada 1 a 4 Cacto, 1 a 7 Trigo, 1 a 4 Pão; 5,6% 1 a 3 Arbusto Morto; 2,8% cada Bola de Argila, Corante Verde, Livro, 1 a 3 Esmeralda
- 1 sorteio: 33,3% Trouxa

**Casa da savana**

- 3 a 8 sorteios: 21,7% cada 1 a 4 Pão, 1 a 5 Sementes de Trigo, 1 a 2 Muda de Acácia; 10,9% cada Grama Baixa, Grama Alta; 4,3% 1 a 4 Esmeralda; 2,2% cada 1 a 3 Pepita de Ouro, Sela, 1 a 2 Tocha, Balde
- 1 sorteio: 33,3% Trouxa

**Casa nevada**

- 3 a 8 sorteios: 18,9% cada 1 a 7 Batata, 1 a 4 Pão, 1 a 5 Sementes de Beterraba, 1 a 7 Bola de Neve; 9,4% 1 a 4 Carvão; 7,5% Bloco de Neve; 1,9% cada Gelo Azul, Sopa de Beterraba, Fornalha, 1 a 4 Esmeralda
- 1 sorteio: 33,3% Trouxa

**Casa da taiga**

- 3 a 8 sorteios: 18,5% cada 1 a 7 Batata, 1 a 4 Pão, 1 a 5 Tronco de Abeto; 9,3% cada 1 a 7 Bagas Doces, 1 a 5 Sementes de Abóbora, 1 a 5 Muda de Abeto; 3,7% cada Samambaia, Samambaia Grande, 1 a 4 Esmeralda; 1,9% cada 1 a 5 Pepita de Ferro, Torta de Abóbora, Placa de Abeto
- 1 sorteio: 33,3% Trouxa

**Ferreiro de armas**

- 3 a 8 sorteios: 14% cada 1 a 3 Pão, 1 a 3 Maçã; 9,3% 1 a 5 Lingote de Ferro; 6,5% Lança de Cobre; 4,7% cada 1 a 3 Lingote de Ouro, Picareta de Ferro, Espada de Ferro, Lança de Ferro, Peitoral de Ferro, Capacete de Ferro, Calças de Ferro, Botas de Ferro, 3 a 7 Obsidiana, 3 a 7 Muda de Carvalho; 2,8% cada 1 a 3 Diamante, Sela; 0,93% cada Armadura de Cobre para Cavalo, Armadura de Ferro para Cavalo, Armadura de Ouro para Cavalo, Armadura de Diamante para Cavalo
- 1 sorteio: 33,3% Trouxa

**Ferramenteiro**

- 3 a 8 sorteios: 37,7% 1 a 3 Graveto; 28,3% 1 a 3 Pão; 9,4% cada 1 a 5 Lingote de Ferro, Picareta de Ferro, Pá de Ferro; 1,9% cada 1 a 3 Diamante, 1 a 3 Lingote de Ouro, 1 a 3 Carvão

**Armeiro**

- 1 a 5 sorteios: 50% 1 a 4 Pão; 25% 1 a 3 Lingote de Ferro; 12,5% cada Capacete de Ferro, Esmeralda

**Cartógrafo**

- 1 a 5 sorteios: 30% cada 1 a 5 Papel, 1 a 4 Pão; 20% 1 a 3 Mapa em Branco; 10% cada Bússola, 1 a 2 Graveto
- 1 sorteio: 33,3% Trouxa

**Pedreiro**

- 1 a 5 sorteios: 30,8% 1 a 4 Pão; 15,4% cada Pedra, Tijolos de Pedra; 7,7% cada 1 a 3 Bola de Argila, Vaso de Flor, Corante Amarelo, Pedra Lisa, Esmeralda

**Pastor**

- 1 a 5 sorteios: 26,1% cada 1 a 8 Lã Branca, 1 a 6 Trigo; 13% 1 a 3 Lã Preta; 8,7% cada 1 a 3 Lã Cinza, 1 a 3 Lã Marrom, 1 a 3 Lã Cinza-Clara; 4,3% cada Esmeralda, Tesoura

**Açougueiro**

- 1 a 5 sorteios: 21,4% cada 1 a 3 Costeleta de Porco Crua, 1 a 3 Trigo, 1 a 3 Bife Cru, 1 a 3 Carne de Carneiro Crua; 10,7% 1 a 3 Carvão; 3,6% Esmeralda

**Flecheiro**

- 1 a 5 sorteios: 26,1% cada 1 a 3 Pena, 1 a 3 Sílex, 1 a 3 Graveto; 8,7% cada 1 a 3 Flecha, 1 a 3 Ovo; 4,3% Esmeralda

**Pescador**

- 1 a 5 sorteios: 27,3% 1 a 3 Sementes de Trigo; 18,2% cada 1 a 3 Bacalhau Cru, 1 a 3 Carvão; 9,1% cada Esmeralda, 1 a 3 Salmão Cru, 1 a 3 Balde de Água, 1 a 3 Barril

**Coureiro**

- 1 a 5 sorteios: 31,2% 1 a 4 Pão; 12,5% cada Túnica de Couro, Botas de Couro, Capuz de Couro, Calças de Couro; 6,2% cada 1 a 3 Couro, Sela, 1 a 4 Esmeralda
- 1 sorteio: 33,3% Trouxa

**Templo**

- 3 a 8 sorteios: 36,8% cada 1 a 4 Pão, 1 a 4 Carne Podre; 10,5% 1 a 4 Pó de Redstone; 5,3% cada 1 a 4 Lápis-Lazúli, 1 a 4 Lingote de Ouro, 1 a 4 Esmeralda

#### Nether e End

**Fortaleza do Nether**

- 2 a 4 sorteios: 19,2% 1 a 3 Lingote de Ouro; 12,8% Sela; 10,3% Armadura de Ouro para Cavalo; 6,4% cada 1 a 3 Diamante, 1 a 5 Lingote de Ferro, Espada de Ouro, Peitoral de Ouro, Pederneira, 3 a 7 Fungo do Nether, Armadura de Cobre para Cavalo, Armadura de Ferro para Cavalo; 3,8% Armadura de Diamante para Cavalo; 2,6% 2 a 4 Obsidiana
- 1 sorteio: 6,7% Enfeite de Costelas

**Bastião, tesouro**

- 3 sorteios: 13,4% Lingote de Netherita; 8,9% Detritos Ancestrais; 7,1% Fragmentos de Netherita; 5,4% cada Espada de Diamante (gasto, encantado ao acaso), Lança de Diamante (gasto, encantado ao acaso), Peitoral de Diamante (gasto, encantado ao acaso), Capacete de Diamante (gasto, encantado ao acaso), Calças de Diamante (gasto, encantado ao acaso), Botas de Diamante (gasto, encantado ao acaso), Espada de Diamante, Lança de Diamante; 4,5% cada Peitoral de Diamante, Capacete de Diamante, Botas de Diamante, Calças de Diamante, 2 a 6 Diamante; 3,6% 2 Detritos Ancestrais; 1,8% Maçã Dourada Encantada
- 3 a 4 sorteios: 11,1% cada 12 a 25 Flecha Espectral, 2 a 5 Bloco de Ouro, 2 a 5 Bloco de Ferro, 3 a 9 Lingote de Ouro, 3 a 9 Lingote de Ferro, 3 a 5 Obsidiana Chorona, 8 a 23 Quartzo do Nether, 5 a 15 Pedra-Negra Dourada, 3 a 8 Creme de Magma
- 1 sorteio: 8,3% Enfeite de Focinho
- sempre: Melhoria de Netherita

**Bastião, ponte**

- sempre: Magnetita
- 1 a 2 sorteios: 7,7% cada Besta (gasto, encantado ao acaso), 10 a 28 Flecha Espectral, 8 a 12 Pedra-Negra Dourada, 3 a 8 Obsidiana Chorona, Bloco de Ouro, 4 a 9 Lingote de Ouro, 4 a 9 Lingote de Ferro, Espada de Ouro, Peitoral de Ouro (encantado ao acaso), Capacete de Ouro (encantado ao acaso), Calças de Ouro (encantado ao acaso), Botas de Ouro (encantado ao acaso), Machado de Ouro (encantado ao acaso)
- 2 a 4 sorteios: 20% cada 1 a 6 Linha, 1 a 3 Couro, 5 a 17 Flecha, 2 a 6 Pepita de Ferro, 2 a 6 Pepita de Ouro
- 1 sorteio: 8,3% Enfeite de Focinho
- 1 sorteio: 10% Melhoria de Netherita

**Bastião, estábulo**

- 1 sorteio: 16% 2 a 4 Bloco de Ouro; 15% Pá de Diamante (gasto, encantado ao acaso); 12% cada Picareta de Diamante (gasto, encantado ao acaso), Detritos Ancestrais, Sela; 10% cada 8 a 17 Cenoura Dourada, Maçã Dourada; 8% Fragmentos de Netherita; 5% 2 Detritos Ancestrais
- 3 a 4 sorteios: 7,1% cada Machado de Ouro (encantado ao acaso), 1 a 5 Obsidiana Chorona, 3 a 6 Pedra-Luminosa, 2 a 5 Pedra-Negra Dourada, 2 a 7 Areia das Almas, 2 a 7 Nicélio Carmesim, 2 a 8 Pepita de Ouro, 1 a 3 Couro, 5 a 17 Flecha, 3 a 8 Linha, 2 a 5 Costeleta de Porco Crua, 2 a 5 Costeleta de Porco Assada, 2 a 7 Fungo Carmesim, 2 a 7 Raízes Carmesim
- 1 sorteio: 8,3% Enfeite de Focinho
- 1 sorteio: 10% Melhoria de Netherita

**Bastião, os outros**

- 1 sorteio: 13,5% cada Detritos Ancestrais, 6 a 17 Cenoura Dourada; 11,2% cada 10 a 22 Flecha Espectral, Livro (Velocidade das Almas); 10,1% cada Figura para Estandarte de Focinho, Maçã Dourada; 6,7% cada Picareta de Diamante (encantado ao acaso), Pá de Diamante, Besta (gasto, encantado ao acaso); 5,6% disco Pigstep; 4,5% Fragmentos de Netherita
- 2 sorteios: 10% cada Espada de Ferro (gasto, encantado ao acaso), Bloco de Ferro, Bloco de Ouro, 1 a 6 Lingote de Ouro, 1 a 6 Lingote de Ferro, 1 a 5 Obsidiana Chorona; 5% cada Botas de Ouro (Velocidade das Almas), Machado de Ouro (encantado ao acaso), Besta, Espada de Ouro, Peitoral de Ouro, Capacete de Ouro, Calças de Ouro, Botas de Ouro
- 3 a 4 sorteios: 15,4% cada 1 a 5 Pedra-Negra Dourada, 2 a 6 Creme de Magma, 5 a 17 Flecha; 7,7% cada 2 a 10 Corrente de Ferro, 3 a 6 Bloco de Ossos, 2 a 8 Pepita de Ferro, 4 a 6 Obsidiana, 2 a 8 Pepita de Ouro, 4 a 6 Linha, Costeleta de Porco Assada
- 1 sorteio: 8,3% Enfeite de Focinho
- 1 sorteio: 10% Melhoria de Netherita

**Cidade do End**

- 2 a 6 sorteios: 16,9% 2 a 7 Lingote de Ouro; 11,2% 4 a 8 Lingote de Ferro; 5,6% cada 2 a 7 Diamante, 1 a 10 Sementes de Beterraba; 3,4% cada Sela, Espada de Diamante (encantado no nível 20 a 39), Lança de Diamante (encantado no nível 20 a 39), Botas de Diamante (encantado no nível 20 a 39), Peitoral de Diamante (encantado no nível 20 a 39), Calças de Diamante (encantado no nível 20 a 39), Capacete de Diamante (encantado no nível 20 a 39), Picareta de Diamante (encantado no nível 20 a 39), Pá de Diamante (encantado no nível 20 a 39), Espada de Ferro (encantado no nível 20 a 39), Botas de Ferro (encantado no nível 20 a 39), Peitoral de Ferro (encantado no nível 20 a 39), Calças de Ferro (encantado no nível 20 a 39), Capacete de Ferro (encantado no nível 20 a 39), Picareta de Ferro (encantado no nível 20 a 39), Pá de Ferro (encantado no nível 20 a 39); 2,2% 2 a 6 Esmeralda; 1,1% cada Armadura de Cobre para Cavalo, Armadura de Ferro para Cavalo, Armadura de Ouro para Cavalo, Armadura de Diamante para Cavalo
- 1 sorteio: 6,7% Enfeite de Espiral

## 14. Segredos, brincadeiras e casos raros

Aqui ficam os segredos que não pertencem a um assunto só. As mecânicas escondidas de cada assunto estão nos capítulos, com a marca **Escondida**; o índice delas é a seção 14.10.

### 14.1 Datas do calendário real

O jogo lê a data do aparelho, não a do mundo.

| Data | O que muda |
|---|---|
| 31 de outubro | 22,5% das criaturas da lista usam Abóbora Esculpida e 2,5% usam Abóbora de Halloween. Lista: zumbi, aldeão zumbi, cascoso, gélido, afogado, piglin-zumbificado, esqueleto, errante, pantanoso, ressecado e esqueleto-wither. A abóbora nunca cai |
| 31 de outubro | a frase amarela da abertura é sempre "OOoooOOOoooo! Spooky!" |
| 24 a 26 de dezembro | baú, baú grande, baú com armadilha e carrinho com baú viram caixa de presente. O bote com baú não muda |
| 24 de dezembro | a frase da abertura é sempre "Merry X-mas!" |
| 1º de janeiro | a frase da abertura é sempre "Happy new year!" |

### 14.2 Nomes que mudam a criatura

O nome vem de Etiqueta (escrita na bigorna), de Ovo Gerador renomeado ou de comando. Maiúscula e minúscula contam.

| Nome | Em quem | Efeito |
|---|---|---|
| `Dinnerbone` ou `Grumm` | qualquer criatura, menos dragão, lula e lula-brilhante | é desenhada de cabeça para baixo. Só o desenho muda: caixa de colisão e comportamento ficam iguais |
| `jeb_` | ovelha | a lã passa por todas as cores em ciclo. Ao tosquiar sai a cor verdadeira |
| `Toast` | coelho | pelagem preta e branca especial. O Coelho Assassino com esse nome continua atacando |
| `Johnny` | Vindicador | ataca toda criatura por perto, menos ilagres e ghasts, inclusive o Devastador que ele monta |

- Jogador com o nome de usuário `Dinnerbone` ou `Grumm` também aparece de cabeça para baixo. Ele pode desligar isso na opção "Capa".
- Jogador com o nome de usuário `deadmau5` tem orelhas redondas, e o nome dele fica 10 pixels mais alto.
- O nome da criatura aparece quando a mira está nela a até 3 blocos (5 no Criativo).
- Etiqueta aplicada não sai mais, a não ser por comando. Etiqueta sem nome não faz nada.
- Criatura com nome não some por distância. Exceções: monstro no modo Pacífico e mercador ambulante no fim do prazo.
- Renomear o Wither muda o texto da barra de vida dele. Suporte de Armaduras guarda o nome, mas não mostra.
- A morte de criatura com nome é escrita no registro do jogo, com a frase de morte, sem ir para o chat.

### 14.3 Criaturas que só existem por comando ou acaso

- **Coelho Assassino:** pelo branco e olhos vermelhos deitados na horizontal. Só por comando (`/summon rabbit ~ ~ ~ {RabbitType:99}`). Vê o jogador a 16 blocos, chega saltando rápido e tira 8 de vida no Padrão. Sem jogador, caça lobos, inclusive os domados. No Pacífico ele não some. Pode procriar, e o filhote pode sair assassino.
- **Ilusionista:** fica invisível, mostra quatro cópias falsas de si, cega o alvo e atira com arco. As cópias trocam de lugar quando ele apanha e uma vez por minuto. Só por comando.
- **Gigante:** zumbi de 12 blocos, sem nenhuma inteligência. Só por comando.
- **Armadilha do cavaleiro-esqueleto:**
  - O raio de uma trovoada pode deixar um Cavalo-Esqueleto parado no lugar (chance em 1.9).
  - Quando um jogador chega a 10 blocos, cai um raio que não machuca e o cavalo vira **quatro** cavaleiros: um no próprio cavalo e três em cavalos novos ao lado.
  - Todos usam capacete de ferro e arco encantados. O nível do encantamento vai de 5 a 22 conforme a dificuldade regional, e é sempre 5 no Fácil.
  - Os esqueletos montados não somem por distância. Eles e os cavalos novos nascem com o contador de invulnerabilidade (5.3) em 3 s.
  - Mortos os cavaleiros, os cavalos já vêm domados. Eles respiram embaixo d'água e aguentam cair 6 blocos sem dano.
  - Funciona mesmo que a tempestade já tenha acabado.

### 14.4 Gestos e brincadeiras das criaturas

- O Golem de Ferro, de vez em quando, para e estende uma papoula a um aldeão ou a um Golem de Cobre. No Java só o de cobre aceita: a flor fica presa no para-raios da cabeça dele.
- O Invocador fora de combate que vê uma ovelha azul a até 16 blocos a transforma em vermelha e fala "wololo".
- A mesa de encantamentos escreve palavras no alfabeto galáctico. São palavras sorteadas: não dizem qual é o encantamento.
- O Papagaio imita o som de monstros a até 20 blocos: serve de alarme.
- O Papagaio que come biscoito morre envenenado na hora.
- A bandeira do capitão, o para-raios e outros itens vestidos na cabeça por comando têm posição própria: a vara do End e a luneta viram chifre; o para-raios, um respirador de mergulho; o peixe, um fone com microfone; o portão, um par de óculos; o osso fica na boca; o laço vira monóculo; a pena fica de pé atrás; o Políporo vira bico de pato.

### 14.5 Desenhos escondidos

| Bloco cinzelado | O que está desenhado |
|---|---|
| Arenito | creeper |
| Arenito vermelho | wither |
| Tijolos do Nether | esqueleto-wither |
| Pedra-negra polida | focinho de piglin |
| Tijolos de resina | rangente |
| Tufo | rajada de vento |
| Gelo compactado | floco de neve |
| Cinábrio | aranha-das-cavernas |
| Enxofre | cubo de enxofre |
| Ardosiabissal | rosto abstrato |
| Folhelho das almas | criatura que ainda não existe no jogo |

- A figura de estandarte feita com maçã dourada encantada é o logotipo antigo do estúdio.
- As nuvens têm um rosto de creeper formado pelos buracos (1.7).
- Quadros com referência a outros jogos: três são fases de Counter-Strike 1.6, um é a tela do primeiro Donkey Kong, e "Mortal Coil" lembra um personagem de Grim Fandango.
- A opção de campo visual no máximo se chama "Quake Pro". A conquista de voar com o tridente se chama "Do a Barrel Roll!", frase de Star Fox 64.

### 14.6 Tela inicial, idiomas e arquivos

- Uma em cada **10.000** aberturas mostra "Minceraft" no lugar de "Minecraft".
- A frase amarela sai de uma lista de texto, cresce e encolhe 2 vezes por segundo e não é traduzida. Uma das frases da lista diz que nunca vai aparecer, e o jogo de fato a pula.
- O ícone da aba Mundos muda em cerca de 1% das vezes. Em 1 de cada 9.600, vira uma referência à imagem `pack.png`, famosa porque a comunidade passou anos procurando a semente dela.
- A miniatura padrão de mundo, em cerca de 1% das vezes, mostra um burro ou duas galinhas.
- Idiomas de brincadeira: Pirata, LOLCAT, inglês de Shakespeare, inglês sem palavras latinas e inglês de ponta-cabeça. Há ainda klingon, quenya, lojban, toki pona e esperanto.
- Digitar `excitedze` na busca do livro de receitas muda o jogo para Pirata.
- Bloco de comando com o texto `Searge` (sem barra) responde `#itzlipofutzli`.
- Relatório de travamento e resultado de `/debug` começam com uma piada sorteada.

### 14.7 O End por dentro

- **Céu:** uma única textura repetida 16 vezes em cada face, escurecida com a cor `#282828`. Não há Sol, Lua, clima nem relógio visível.
- **Clarões:** a cada 30 s há um clarão roxo que dura de 5 a 19 s, num ponto sorteado do céu, com um ronco grave vindo daquele lado. O chão também fica roxo. A opção "Ocultar relâmpagos" tira a cor do chão; o clarão no céu e o som continuam. A neblina do dragão esconde o clarão.
- **Poema do fim:** aparece na primeira vez que a pessoa atravessa o portal de saída depois do dragão, e dura 7 min 38 s com os créditos.
  - São duas vozes, uma azul-esverdeada e uma verde, com trechos embaralhados de propósito e o nome do jogador no meio.
  - Espaço acelera; um Ctrl acelera mais; os dois Ctrl, mais ainda. Seta para cima volta o texto. Esc pula tudo.
  - A música é "Alpha". No fim, a pessoa volta ao ponto de renascimento.
  - Nas vezes seguintes o portal leva direto para casa. Um dado do jogador (`seenCredits`) guarda isso.

### 14.8 Modo de Depuração

- Aparece segurando **Alt** ao clicar no botão Tipo de Mundo.
- Começa no modo Espectador. Dificuldade, baú bônus, estruturas e pacotes ficam travados.
- Mostra **todos os estados de todos os blocos** numa grade, no Y 70, com um bloco de espaço entre eles. O lado da grade é a raiz quadrada do total, arredondada para cima: 37.840 estados dão 195 × 195.
- Nada pode ser construído nem quebrado: o bloco volta sozinho.
- No quadrante negativo ficam todas as entidades, com os filhotes no Y 76.
- Para a réplica, é o melhor teste de textura e forma: basta comparar as duas grades lado a lado.

### 14.9 Longe do centro do mundo

| Onde | O que quebra |
|---|---|
| distâncias grandes dentro do limite | a linha da neve fica em degraus; alguns sons perdem a posição exata |
| Y acima de 2.048 ou abaixo de −2.048 | a iluminação para: jogador e criaturas ficam pretos |
| Y acima de 8.388.608 | entidades deixam de tomar dano |
| X ou Z ±29.999.984 | borda do mundo (2.1) |
| X ou Z ±33.554.432, só com o jogo modificado | o terreno deixa de ser desenhado |
| X ou Z ±2.147.483.647, só com o jogo modificado | limite final do número |

- A geração quebrada das versões antigas ("Far Lands") não existe mais. Uma propriedade de depuração da 26.3 tenta trazê-la de volta, mas o terreno só se desfaz perto de ±2,8 milhões.

### 14.10 Índice das mecânicas escondidas

O número é a seção onde a mecânica está explicada. O capítulo 14 inteiro também é feito delas.

| Assunto | Mecânicas |
|---|---|
| Tempo e céu | o céu não gira em velocidade constante; relógios separados na Superfície e no End (1.5); vidro não protege o morto-vivo do Sol; rosto de creeper nas nuvens; Sol e Lua vistos juntos do alto (1.7); `/weather clear` acaba em tempestade (1.8); cavalo-armadilha (1.9); neblina preta no fundo do mundo (1.11) |
| Dificuldade | criatura contra criatura usa sempre o dano do Padrão (3.1); dificuldade regional que sobe com a presença do jogador (3.2) |
| Jogador | rastejar com alçapão (4.1); diagonal agachada mais rápida; correr pulando gasta menos fome (4.2); tapete na cerca (4.3); bolsões de ar (4.5); cavar boiando é 25 vezes mais lento (4.6); monstros que não impedem o sono; cama que adia a queda e protege de lava e água; presente do gato; espectros após três noites (4.7); bússola de retomada; Totem da Imortalidade (4.8); tamanho do monte caído (4.9); experiência guardada na fornalha (4.10) |
| Fome e vida | saturação presa à fome (5.1); ensopado suspeito que não diz a flor; Mooshroom marrom com flor (5.2); golpe mais forte passa só a diferença (5.3); armadura que tira o empurrão de explosão; couro contra congelamento; capacete contra bloco que cai (5.4) |
| Combate | crítico durante a corrida; queda acumulada dos élitros (6.2); golpe de corrida move bote e suporte (6.3); machado contra escudo; ferramenta com escudo na outra mão (6.4); ordem da munição; flecha na lava pega fogo (6.5) |
| Encantar e fermentar | efeito fraco continua contando por baixo; partículas que se alternam (7.1); invisibilidade conforme as peças de armadura (7.2); funil no Suporte de Poções (7.4); flecha com efeito que vira comum (7.5); como o jogo escolhe o encantamento; semente das ofertas guardada na pessoa (7.6); taxa da bigorna dobra a cada uso (7.7) |
| Blocos | três sistemas de tique separados (8.1); água procura buraco (8.3); lava engasga ao subir (8.4); pistão que mantém a água (8.5); fogo em bioma úmido (8.6); pó embaixo da areia suspensa (8.7); tapete não anula o chão (8.9); plantação em fileiras alternadas (8.10); árvore que nasce com colmeia; folha que avisa o observador (8.12); cobre isolado oxida mais rápido; ritmo próprio de cada gêiser (8.14); como o portal acha o par; posição na moldura (8.16); só o maior dano de explosão conta (8.17); fornalha sem combustível volta atrás (8.18); girassol aponta o leste (8.20) |
| Redstone | tocha que queima; placa que não sente entidade rápida; fio cortado sem tesoura (9.2); sinal que sobe e não desce; trava do repetidor; baú bloqueado lê zero (9.3); conectividade falsa, pulso curto, pulso zero e inversão suave (9.6); funil vazio espera 7 tiques (9.8) |
| Transporte | bote como prisão (10.2); trem de carrinhos (10.3); planar em mergulho e subida (10.4); potro cabe em bote (10.5); fome escondida na montaria (10.6); criatura pendurada no laço (10.7) |
| Itens | número exato de uso (11.1); bloco infestado com Toque Suave (11.2); esponja com balde na fornalha; progresso que anda para trás (11.4); água aberta na pesca; vara e cama (11.6); grade fixa dos mapas; abóbora esconde do mapa (11.7); bússola que mantém a ligação; conquistas da luneta (11.8); bloco suspeito em queda (11.10); criaturas salvas pelo totem (11.11); foguete fere quem voa (11.12); cor do filhote de ovelha (11.13); enfeite no mesmo material; diamante enfeitado vira netherita (11.14); discos vindos do creeper (11.15); copiar bloco com o conteúdo (11.16); quadro como porta (11.17) |
| Criaturas | teto conferido uma vez por chunk (12.2); terreno baixo rende mais monstros (12.3); custo de nascimento no Nether (12.5); sumiço três vezes mais rápido no claro; prazo da endermite (12.7); zumbi líder sem sinal nenhum; 5% canhotas e visão sorteada (12.9); luz, raio e couro nas transformações (12.11); espectro de tamanho 64; shulker que se multiplica (12.15); aldeão dorme em qualquer dimensão (12.16); fofoca dos aldeões (12.17); cerco da meia-noite (12.19) |
| Mundo | mesma semente com detalhes diferentes (13.1); jardim pálido sem música (13.3); profundezas sem água nem lava (13.5); filões gigantes de ferro e cobre (13.6); código do superplano perde as estruturas (13.11); uma fortaleza que nunca nasce (13.12); salas secretas do templo, da pirâmide da selva, do iglu, da mansão e da cidade ancestral; tesouro enterrado na conta certa (13.13) |
| Tela e som | coxas que tremem conforme a fome (15.2); sumir da barra localizadora (15.3); câmera que não entra na parede (15.5); humor da caverna, que enche no escuro até tocar um som assustador (15.7); Shift + clique duplo (15.12); contador de sono nas estatísticas (15.16) |
| Chat | conversar deitado; tudo vai para o registro do jogo (16.1); o link da morte na cama; frase para mensagem grande demais (16.5) |
| Comandos | inteiro vira meio do bloco (17.3); seletor que procura em todas as dimensões (17.4); ordem do `/execute`; parar uma função no meio (17.11); resposta secreta do bloco de comando (17.16); contar, ler e montar com comandos (17.17) |

## 15. Tela, câmera, som e menus

As medidas abaixo são em **pixels de interface**: a tela é dividida pela escala da interface (15.11). Num monitor de 1280×720 com escala 3, a tela tem 427×240 pixels de interface.

### 15.1 Barra de itens e textos

- **Barra de itens:** 182×22, centrada, colada embaixo. Cada espaço ocupa 20 de largura. O quadro do item escolhido tem 24×23 e fica 1 pixel acima e à esquerda do espaço.
- **Outra mão:** quadro de 29×24 do lado oposto ao braço principal, a 29 pixels da barra. Só aparece com um item nela.
- Item que acabou de chegar "salta": estica na vertical, encolhe na horizontal e volta em 5 tiques.
- **Quantidade:** número branco com sombra, no canto de baixo à direita, só quando há mais de 1.
- **Durabilidade:** barra de 13 pixels, só em item gasto. Vai do verde ao vermelho.
- **Recarga** (pérola, escudo, chifre): véu branco com metade da opacidade que desce sobre o item.
- **Nome do item:** aparece ao trocar de item, por 2 s, e apaga nos últimos 10 tiques. Fica 59 pixels acima da borda de baixo (45 no Criativo). Usa a cor da raridade; em itálico, se o item foi renomeado.
- **Mensagem acima da barra** (cama ocupada, disco tocando, placa "monte para subir"): 3 s, some no último segundo, a 68 pixels da borda. A do disco muda de cor como arco-íris.
- **Título e subtítulo** (`/title`): letras 4 e 2 vezes maiores, no meio da tela. Entram em 10 tiques, ficam 70 e somem em 20.

### 15.2 Vida, fome, ar e armadura

Cada ícone tem 9×9 e fica a 8 do vizinho. A linha de base é 39 pixels acima da borda.

**Corações**

- Um coração vale 2 de vida. Dez por linha. Com mais linhas, a distância entre elas encolhe: `10 − (linhas − 2)`, nunca menos que 3 pixels.
- **Tremem** quando vida mais absorção somam 4 ou menos: cada coração desce 0 ou 1 pixel, sorteado a cada tique.
- **Onda da Regeneração:** um coração por vez sobe 2 pixels, da esquerda para a direita, em ciclo de `vida máxima + 5` tiques.
- **Piscam** ao mudar a vida: 20 tiques depois de apanhar, 10 depois de curar, alternando a cada 3 tiques com borda branca. Enquanto isso o valor antigo aparece por baixo, durante 1 s.
- Desenhos próprios: veneno (amarelo-esverdeado), Decomposição (preto), congelado (azul-claro), Absorção (dourado, linha extra) e o coração com rosto do modo Intenso.

**Fome**

- Dez coxas da direita para a esquerda; cada uma vale 2.
- **Escondida:** quando a saturação acaba, as coxas tremem 1 pixel para cima ou para baixo. O tremor vem a cada `fome × 3 + 1` tiques: quanto menos fome sobra, mais rápido treme. É o único aviso que o jogo dá da saturação.
- Com o efeito Fome, ficam esverdeadas.

**Ar**

- Dez bolhas acima da fome, só com a cabeça na água ou enquanto o ar não encheu.
- A bolha que estoura mostra um desenho próprio e faz um estalo, que fica mais alto e agudo nas últimas. Sem ar nenhum, os contornos vazios tremem.

**Armadura e montaria**

- Dez peitorais acima dos corações, só com 1 ponto ou mais. Cada um vale 2 pontos.
- Montado num animal com vida, os corações dele tomam o lugar da fome (até 30). O ar sobe uma linha.

### 15.3 Barra do meio

Um único espaço, logo acima dos itens, mostra uma destas três:

1. **Pulo ou arrancada da montaria**, enquanto se está nela. Fica escura no tempo de espera do camelo e do náutilo.
2. **Barra localizadora**, no multijogador.
3. **Experiência**, com o número do nível em verde no meio.

A de experiência volta por 5 s (100 tiques) quando a pessoa ganha pontos ou fecha a bigorna ou a mesa de encantamentos.

**Barra localizadora**

- Cobre 120° em volta do centro da câmera. Cada jogador é um ponto na posição horizontal dele, com uma seta se ele está muito acima ou abaixo.
- A cor vem do código do jogador, do time ou de `/waypoint`.
- O ícone encolhe com a distância: quadrado até 179 blocos, círculo até 230, quadrado pequeno até 281, círculo pequeno além disso.
- **Escondida:** agachar, usar cabeça de criatura ou abóbora esculpida, ou estar invisível tira a pessoa da barra. Espectador só aparece para espectador.
- Desliga na regra `locator_bar`.

### 15.4 Mira, efeitos e chefes

- **Mira:** cruz de 15×15 que inverte a cor do fundo. Some em terceira pessoa.
- **Indicador de ataque** (opção): na mira, uma barrinha de 16 pixels que enche; na barra de itens, uma espada que enche. Com o golpe pronto e uma criatura ao alcance, a mira mostra um sinal de cheio, só para armas com recarga acima de 5 tiques.
- **Efeitos:** quadros de 24×24 no alto à direita, a cada 25 pixels. Os bons na primeira linha; os ruins, 26 pixels abaixo. Nos últimos 10 s o desenho pisca, cada vez mais rápido. Os vindos de sinalizador e conduto têm borda azul. O tempo restante só aparece no inventário.
- **Barra de chefe:** 182×5, a primeira a 12 pixels do topo, uma a cada 19, até ocupar um terço da altura. Usada por Wither, dragão, invasão e `/bossbar`. A do Wither escurece o céu; a do dragão põe neblina e troca a música.
- **Placar lateral:** até 15 linhas, à direita, no meio da altura.
- **Lista de jogadores:** segurando Tab, com a qualidade da conexão em barras.
- **Contorno do bloco mirado:** linha preta com 40% de opacidade no formato exato do bloco. Existe a opção de contorno forte.
- **Aviso de gravação:** texto no canto de baixo à direita enquanto o mundo é salvo.

### 15.5 Câmera e campo de visão

**Campo de visão.** O número da opção (30 a 110, padrão 70) é o ângulo **vertical**. O jogo multiplica por um fator:

| Situação | Fator |
|---|---|
| Voando (Criativo) | × 1,1 |
| Velocidade | × `(velocidade ÷ velocidade de andar + 1) ÷ 2`. Correndo dá 1,15; cada nível de Velocidade soma 0,1; Lentidão diminui |
| Puxando o arco | × `1 − 0,15 × carga²`, com a carga de 0 a 1 em 20 tiques |
| Luneta | × 0,1, em primeira pessoa |
| Olhos na água ou na lava | × 0,857 (60 ÷ 70) |
| Morto | encolhe até 7% em 20 tiques |

- **A mudança é suave.** A cada tique o fator anda **metade** do caminho até o alvo, e o desenho interpola entre um tique e outro. Fica sempre entre 0,1 e 1,5, e o ângulo final não passa de 135°.
- A opção "Efeitos do campo visual" reduz tudo isso, até desligar. A mão tem campo próprio, de 70°.

**Altura dos olhos.** Agachar, levantar, nadar e deitar mudam a altura do mesmo jeito: metade do caminho por tique.

**Balanço ao andar.** Com `p` = distância andada e `b` = velocidade no chão, limitada a 0,1 e alcançada em passos de 40% por tique:

| Movimento | Fórmula |
|---|---|
| para os lados | `sen(p·π) × b × 0,5` |
| para baixo | `−\|cos(p·π) × b\|` |
| inclinação | `sen(p·π) × b × 3°` |
| cabeça para a frente | `\|cos(p·π − 0,2) × b\| × 5°` |

No ar, nadando ou morto, `b` vai a zero.

**Pancada.** A tela inclina até 14° para longe de quem bateu, durante 10 tiques, na curva `sen(t⁴ × π)`. Ao morrer, tomba até 3,6°. A opção "Balanço de dano" regula.

**Terceira pessoa.** F5 alterna: primeira pessoa → costas → frente.

- Câmera a 4 blocos dos olhos, vezes o tamanho da pessoa; 8 no Ghast Feliz. O atributo `camera_distance` muda.
- **Escondida:** o jogo lança 8 raios dos cantos de um cubo em volta dos olhos e fica com o mais curto. É isso que impede a câmera de entrar na parede.
- Deitado na cama, a câmera vira para os pés da cama e sobe 0,15.

**Câmera de cinema.** Tecla sem configuração de fábrica: a visão passa a girar com inércia.

### 15.6 O que cobre a tela inteira

| Situação | O que aparece |
|---|---|
| Lugar escuro | **vinheta**: bordas escurecem conforme a luz nos olhos. Muda 1% por tique, então leva alguns segundos |
| Perto da borda do mundo | a vinheta fica vermelha, mais forte quanto mais perto |
| Abóbora esculpida na cabeça | máscara com os furos dos olhos, só em primeira pessoa |
| Neve em pó | gelo nas bordas, na proporção do congelamento |
| Dentro do Portal do Nether | a textura do portal cobre a tela: opacidade `0,2 + 0,8 × carga⁴`, com a imagem torcendo |
| Náusea | a imagem gira e estica; com a distorção desligada, fica um véu verde |
| Em chamas | fogo na parte de baixo, dos dois lados |
| Cabeça dentro de bloco | a textura do bloco, escurecida |
| Olhos na água | textura azul que acompanha o giro da cabeça |
| Luneta | círculo com fundo preto que abre em instantes |
| Dormindo | azul-escuro que sobe em 100 tiques e some em 10 |
| Totem usado | o totem gira na frente da câmera por 2 s, com partículas verdes e amarelas |
| Guardião-Mestre lança Exaustão | o fantasma dele atravessa a tela, com um rugido |
| Escuridão (Sentinela) | a neblina e a luz pulsam |
| Espectador dentro de creeper, aranha ou enderman | verde, visão múltipla ou cores invertidas. F4 desliga |

### 15.7 Sons e ambiente

- Tocam até **255 sons ao mesmo tempo**: 247 comuns e 8 reservados aos assustadores.
- Um som comum é ouvido a **16 blocos**. Volume acima de 1 aumenta o alcance na mesma proporção, não a altura: o trovão chega a quase todo o mapa carregado.
- Três sons tocam para todos em qualquer distância: abrir o portal do End, morte do dragão e Wither pronto. A regra `global_sound_events` desliga.
- Quase todo som varia o tom a cada vez, para não cansar.
- A opção de áudio posicional imita som em volta da cabeça, para fone.
- O volume tem 11 controles: mestre, música, jukebox e bloco musical, tempo, blocos, criaturas hostis, criaturas inofensivas, jogadores, ambiente, narração e interface.

**Humor da caverna (escondida).** O jogo guarda uma porcentagem que mede o medo do lugar:

- A cada tique sorteia um bloco num cubo de 17×17×17 em volta dos olhos.
- Se o bloco recebe luz do céu, a conta cai `nível ÷ 1000`. Se só tem luz de bloco, cai `(nível − 1) ÷ 6000`; com luz 0, **sobe 1 ÷ 6000**.
- Em 100% toca um dos 23 sons de caverna, atrás ou ao lado da pessoa, e volta a zero.
- No escuro total isso leva **5 minutos**. Não é gravado ao sair do mundo. F3 mostra o valor como "Mood".

**Som contínuo de cada lugar**

- Cada bioma do Nether tem um ruído de fundo próprio, sons soltos em 1,11% dos tiques e o seu próprio som de humor.
- Embaixo d'água há um ruído contínuo e sons soltos em três raridades por tique: 1%, 0,1% e 0,01%.
- Areia sussurra quando há areia também a 8 blocos em 3 das 4 direções, com o céu aberto por cima. Folhas secas, arbustos mortos, vaga-lumes, musgo pendurado e o coração de rangente têm sons próprios (13.7).
- Chuva muda de som quando a pessoa está coberta. Portal do Nether, fogo, lava, sinalizador e conduto fazem barulho sozinhos.

### 15.8 Música

| Onde | O que toca | Intervalo |
|---|---|---|
| Menus | faixas do menu; começa de 1 a 30 s depois | 1 a 30 s |
| Superfície | faixas do bioma; sem lista própria, a geral | 10 a 20 min |
| Criativo | acrescenta seis faixas à lista geral | 10 a 20 min |
| Cabeça na água, em oceano ou rio | três faixas | 10 a 20 min |
| Nether | faixa do bioma tem peso 6 ou 7 contra 4 comuns. A floresta distorcida é muda | 10 a 20 min |
| End | "The End", 15 min de duração | 5 a 20 min |
| Dragão vivo | "Boss", na hora, repetindo | 0 |
| Créditos | "Alpha" | 0 |

- O jogo pergunta "que música combina agora?" a cada tique, mas só troca a faixa que já toca no menu, no End, na luta e nos créditos. Atravessar biomas não corta a música: só muda a próxima.
- A escolha é: tela aberta → luta com o dragão → água → Criativo → bioma → dimensão.
- **Jardim pálido:** o volume vai a zero aos poucos; ao sair, volta.
- Jukebox por perto (64 blocos) abaixa a música de fundo.
- A opção de frequência tem três graus: normal, 10 min no máximo, ou 5 s entre faixas.
- A pausa não interrompe a música. Um aviso opcional mostra o nome da faixa.
- Biomas com lista própria: florestas, floresta de flores, taiga antiga, selvas, bambu, pântano e manguezal, deserto, terras áridas, cerejal, pradaria, bosque, encostas nevadas, picos (três tipos), cavernas verdejantes, cavernas de espeleotemas, cavernas de enxofre e de gelo, profundezas sombrias.

### 15.9 Legendas e narração

- Opção que mostra cada som por escrito, embaixo à direita: "Passos", "Porta range", "Creeper sibila".
- Uma seta aponta o lado de onde veio; sem seta, o som está à frente. Repetido, o texto se renova em vez de duplicar, e aponta para o mais recente.
- Fica 3 s, apagando aos poucos. A tecla F1 esconde, menos com o inventário aberto.
- **Narração:** Ctrl + B alterna entre desligada, tudo, só chat e só sistema.

### 15.10 Partículas

- São figuras planas sempre viradas para a câmera. Batem em blocos sólidos e ignoram criaturas.
- Só existem a até **32 blocos** do jogador. Exceções: fumaça de fogueira e fogos de artifício.
- A opção tem três graus: todas, reduzidas (sorteia parte delas) e mínimas (corta as que não importam).
- Muitas são cinza no arquivo e pintadas na hora: efeito, poção, nota musical, pó de redstone, folha de bioma.
- Chuva e neve não são partículas: são faixas desenhadas em volta do jogador, a até 10 blocos, em qualquer altura acima do fundo do mundo.

### 15.11 Telas

**Abertura.** Tela vermelha do estúdio (preta, se escolhido) → tela de acessibilidade, só na primeira vez → título com panorama: um cubo de seis fotos girando devagar, atrás de um leve desfoque.

**Criar mundo.** Três abas:

| Aba | O que tem |
|---|---|
| Jogo | nome, modo (Sobrevivência, Intenso, Criativo), dificuldade, permitir trapaças |
| Mundo | tipo de mundo, semente, gerar estruturas, baú bônus |
| Mais | regras do jogo, experimentos, pacotes de dados |

- Modo Intenso trava a dificuldade no Difícil. Criativo liga trapaças sozinho.
- Semente em texto vira número; em branco, sorteia (13.1).

**Carregando o mundo.** Um quadro com um ponto por chunk em volta do nascimento; a cor mostra a etapa de cada um (13.1).

**Pausa.** Voltar ao jogo, Progressos, Estatísticas, Opções, Opções do Mundo, Salvar e voltar. No modo de um jogador o mundo **para**; no multijogador, não. Abrir em LAN fica nas Opções do Mundo.

**Morte.** Fundo vermelho, frase da morte, pontuação e dois botões que só funcionam depois de **1 s**. No Intenso, o primeiro vira "assistir ao mundo". Sair pede confirmação.

**Opções que mudam o que se vê**

| Opção | Valores | Rápida / Detalhada / Fabulosa |
|---|---|---|
| Distância de renderização | 2 a 32 chunks | 8 / 16 / 32 |
| Distância de simulação | 5 a 32 chunks | 6 / 12 / 12 |
| Distância das entidades | 50% a 500%; em 100%, até 160 blocos, conforme o tamanho da criatura | 75 / 100 / 125% |
| Transição de biomas | sem, até 15×15 | 3×3 / 5×5 / 5×5 |
| Iluminação suave | sim ou não | não / sim / sim |
| Nuvens | não, planas, com volume; alcance até 128 chunks | planas / volume / volume |
| Folhas transparentes | sim ou não | não / sim / sim |
| Sombras de entidades | sim ou não | não / sim / sim |
| Raio da chuva | em blocos | 5 / 10 / 10 |
| Mipmap | 0 a 4 | 2 / 4 / 4 |
| Transparência melhorada | sim ou não | não / não / sim |
| Transição de chunks novos | 0,75 s, aparecem aos poucos | igual |
| Brilho | 0 a 100, padrão 50 | igual |

- **Escala da interface:** o maior valor permitido é `min(largura ÷ 320, altura ÷ 240)`, arredondado para baixo. "Automática" usa esse máximo.
- **Sem mexer no jogo por 1 minuto**, o limite cai para 30 quadros por segundo; por 10 minutos, para 10. Minimizado, 10.
- Acessibilidade: tirar clarões, reduzir distorção, reduzir o pulso da Escuridão, contraste alto, fundo do texto, velocidade e força do brilho dos encantados, duração dos avisos.

**Avisos no canto** (receita nova, progresso, música, pacote): entram e saem em 0,6 s, com som, e ficam 5 s.

### 15.12 Controles de fábrica

| Tecla | Ação | Tecla | Ação |
|---|---|---|---|
| W A S D | andar | E | inventário |
| Espaço | pular; duas vezes no Criativo, voar | Q | jogar 1 item; Ctrl + Q, o monte |
| Shift | agachar | F | trocar as mãos |
| Ctrl | correr; ou W duas vezes em 7 tiques | 1 a 9 e roda | escolher o item |
| Botão esquerdo | bater, quebrar | Botão direito | usar, pôr |
| Botão do meio | pegar o bloco mirado; com Ctrl, com o conteúdo | T ou / | chat, comando |
| L | progressos | Tab | lista de jogadores |
| F1 | esconder a interface | F2 | foto da tela |
| F3 | depuração | F5 | trocar a câmera |
| F11 | tela cheia | G | ações rápidas do mundo |
| C + número, X + número | guardar e carregar barra no Criativo | P | esconder mensagens de alguém |
| R | repetir a última receita ou troca | O | amigos |

**No inventário**

- Esquerdo pega tudo; direito pega metade. Com itens na mão, direito põe um.
- Arrastar com o esquerdo divide por igual; com o direito, um em cada espaço.
- Clicar duas vezes junta todos os iguais num monte.
- Shift + clique manda para o outro lado, ou veste.
- Número troca com aquele espaço da barra; F, com a outra mão; Q joga fora.
- **Escondida:** Shift + clique duplo, segurando um item, manda **todos** os iguais de uma vez.

### 15.13 Tela de depuração (F3)

Mostra versão, quadros por segundo, posição, bloco, chunk, direção, luz, bioma, dificuldade regional, humor da caverna, entidades, memória, bloco e fluido mirados com estados e etiquetas. Cada linha pode ficar desligada, na tela de depuração ou sempre visível (F3 + F6). A regra `reduced_debug_info` esconde posição e alvo.

| F3 + | Faz |
|---|---|
| A | recarrega os chunks |
| B | caixas de colisão |
| C | copia a posição como comando; segurado 10 s, trava o jogo de propósito |
| D | limpa o chat |
| G | bordas dos chunks |
| H | códigos e durabilidade nas descrições |
| I | copia o bloco ou a criatura mirada como comando |
| L | grava 10 s de medição de desempenho |
| N | alterna para Espectador e volta |
| P | pausar ou não ao trocar de janela |
| S | grava as texturas montadas |
| T | recarrega os pacotes de recursos |
| V | versão completa |
| X | transparência melhorada |
| 1, 2, 3, 4 | gráficos de tempo, de quadros, de rede e de luz |
| F4 | troca de modo de jogo |
| Esc | pausa sem menu |

### 15.14 Livro de receitas, Criativo e descrições

- **Livro de receitas:** no inventário, na bancada e nas três fornalhas. Abas por assunto, busca e o filtro "Fabricáveis". Clicar monta a receita na grade; Shift monta a maior quantidade; direito mostra as variações. Vermelho = falta material. Receita só aparece depois de descoberta, em geral ao pegar um ingrediente.
- **Inventário do Criativo:** abas Blocos de construção, coloridos, naturais, funcionais, de Redstone, Ferramentas e utilidades, Combate, Alimentos e bebidas, Ingredientes, Ovos geradores e Blocos de operador (opção à parte), mais Buscar itens, Barras rápidas salvas e Inventário de Sobrevivência.
  - A busca aceita `#` para etiquetas e tem os livros encantados de todos os níveis; a aba Ingredientes só tem os do nível máximo.
  - Item jogado sobre a lista some. Botão do meio pega um monte.
- **Descrição do item**, nesta ordem: nome na cor da raridade, dados próprios (disco, mapa, poção, foguete, padrões), conteúdo da caixa de Shulker (5 primeiros), enfeite, encantamentos, atributos, inquebrável e, com F3 + H, durabilidade e código.
- **Brilho dos encantados:** textura roxa que corre em diagonal, somada à cor. Também aparece em maçã dourada encantada, estrela do Nether, cristal do End, frasco de experiência, bússola de magnetita, livro escrito, livro encantado e graveto de depuração, sem encantamento nenhum.

### 15.15 Progressos

- São **127**, em cinco abas. A aba só aparece com o primeiro progresso dela.
- Cada um mostra até dois passos à frente. Nove são ocultos: só aparecem depois de feitos.
- Três formas: progresso (quadrado), objetivo (arredondado) e desafio (pontudo, roxo, com música).
- Todos avisam no canto da tela e no chat (`show_advancement_messages`), menos os cinco que abrem as abas.
- Desafios dão experiência na hora.

**Minecraft** (16)

| Progresso | O que precisa | Prêmio |
|---|---|---|
| Minecraft | ter uma Bancada de Trabalho | — |
| Idade da Pedra | ter pedregulho, pedra-negra ou pedregulho de ardosiabissal | — |
| Salto de qualidade | ter uma Picareta de Pedra | — |
| Idade do Ferro | ter um Lingote de Ferro | — |
| Quem com ferro fere... | ter uma peça de armadura de ferro | — |
| Temperatura máxima | ter um Balde de Lava | — |
| Ferrou! | ter uma Picareta de Ferro | — |
| Hoje não, valeu | barrar qualquer projétil com o escudo | — |
| Entrando numa fria | ter Obsidiana | — |
| Diamantes! | ter um Diamante | — |
| O buraco é mais embaixo | entrar no Nether | — |
| Cubra-me de Diamantes | ter uma peça de armadura de diamante | — |
| Aprendiz de feiticeiro | encantar algo na mesa | — |
| Zumbiólogo | curar um aldeão zumbi; vale para quem deu a maçã | objetivo |
| O olho que o fim vê | entrar numa fortaleza | — |
| É o fim? | entrar no End | — |

**Nether** (23)

| Progresso | O que precisa | Prêmio |
|---|---|---|
| Nether | entrar no Nether | — |
| Recepção calorosa | matar um ghast com a bola de fogo dele | desafio, 50 XP |
| Anos dourados | entrar num bastião | — |
| Adeus, diamantes! | ter Detritos Ancestrais | — |
| Bolha subespacial | viajar pelo Nether entre dois pontos da Superfície a 7.000 blocos ou mais em linha reta | desafio, 100 XP |
| Uma terrível fortaleza | entrar numa fortaleza do Nether | — |
| Quem tá cortando cebola? | ter Obsidiana Chorona | — |
| Meu precioso! | dar ouro a um piglin adulto, na mão ou jogado no chão | — |
| Um bote com pernas | guiar um marchador com o fungo no graveto | — |
| Falsa aliança | matar um ghast estando na Superfície | desafio, 100 XP |
| Achado não é roubado | abrir um baú original de bastião, ainda fechado | — |
| Duro de matar | ter as quatro peças de netherita | desafio, 100 XP |
| Cortem-lhe a cabeça! | ter um Crânio de Esqueleto-Wither | — |
| Brincando com fogo | ter uma Vara de Blaze | — |
| Quase sete vidas | dar as 4 cargas a uma âncora | — |
| Lava, doce lava | andar 50 blocos em linha reta de marchador sobre lava parada, na Superfície | — |
| Destinos escaldantes | pisar nos 5 biomas do Nether | desafio, 500 XP |
| O poderoso chefão | estar a até uns 50 blocos quando o Wither nasce | — |
| Aprendiz de químico | tirar um frasco do Suporte de Poções; frasco de água também vale | — |
| Haja luz | estar perto de um sinalizador quando ele liga | — |
| Mistura explosiva | estar com 18 efeitos de poção ao mesmo tempo | desafio, 100 XP |
| E houve luz! | estar perto de um sinalizador ligando com a pirâmide de 4 andares | objetivo |
| A que ponto chegamos? | estar com 35 efeitos ao mesmo tempo, venham de onde vierem; oculto | desafio, 1.000 XP |

**O End** (9)

| Progresso | O que precisa | Prêmio |
|---|---|---|
| O End | entrar no End | — |
| Liberte o End | dar o golpe final no dragão | — |
| A nova geração | ter o Ovo do Dragão | objetivo |
| O começo do fim | atravessar uma passagem do End | — |
| A volta dos que não foram | estar a até 192 blocos do centro quando o dragão é refeito com cristais | objetivo |
| Aceita uma pastilha? | ter Bafo do Dragão | objetivo |
| A cidade no fim do jogo | entrar numa cidade do End | — |
| Ao infinito e além! | ter Élitros | objetivo |
| A vista é ótima daqui de cima | subir ou descer 50 blocos com o efeito Levitação | desafio, 50 XP |

**Aventura** (48)

| Progresso | O que precisa | Prêmio |
|---|---|---|
| Aventura | matar uma criatura ou morrer para uma | — |
| Cardiologista | pôr o coração entre dois troncos de carvalho pálido, no mesmo eixo | — |
| Exílio voluntário | matar um capitão de estandarte ameaçador; oculto | — |
| Um caminho com volta | ligar uma bússola a uma magnetita | — |
| É um pássaro? | olhar um papagaio pela luneta | — |
| Caçador de monstros | matar um dos 42 monstros da lista | — |
| Saber é poder | encostar um comparador numa Estante Cinzelada | — |
| Negócio fechado! | pegar o item de uma troca | — |
| A última moda | enfeitar qualquer peça | — |
| Situação melada | escorregar na lateral de um Bloco de Mel | — |
| Primeiro disparo | atirar com uma besta | — |
| Filtro de linha | estar a 30 blocos de um raio que não causou fogo, com um aldeão ileso perto dele | — |
| Estrela cadente | cair do Y 319 até o −59 ou menos e viver; não pular antes | — |
| Seu lugar é no museu | escovar um bloco suspeito e ter um óstraco | — |
| Um lugar silencioso | agachar a até 8 blocos de um sensor de sculk ou 16 da Sentinela | — |
| Bons sonhos | deitar numa cama, mesmo sem dormir | — |
| Herói da vila | matar ao menos um invasor e vencer a invasão; oculto | desafio, 100 XP |
| É um balão? | olhar um ghast pela luneta | — |
| Jogada de mestre | acertar uma criatura com o tridente lançado | — |
| Contágio | matar algo que dê experiência perto de um catalisador | desafio |
| Boa mira | acertar uma criatura com flecha | — |
| Sem piedade | matar os 42 monstros da lista, um de cada | desafio, 100 XP |
| Tudo que vai, volta | matar um gélido com uma bola de gelo | — |
| À beira da morte | ser salvo pelo totem | objetivo |
| Espetinho misto | acertar 5 criaturas numa investida de lança; suporte de armaduras conta | objetivo |
| O guarda-costas | montar um Golem de Ferro | objetivo |
| Preços nas alturas | trocar de pé acima do Y 318 | — |
| Roupa nova | usar os 8 moldes raros: Espiral, Focinho, Costelas, Profundezas, Silêncio, Obsessor, Maré e Navegador | desafio, 150 XP |
| Dois coelhos com uma flechada só | matar 2 espectros com uma flecha de besta com Perfuração | desafio, 65 XP |
| Ladrão que rouba ladrão | matar um saqueador com besta | — |
| Tiro certeiro | matar 5 tipos de criatura com um tiro de besta; oculto | desafio, 85 XP |
| Restauração cuidadosa | fabricar um vaso com 4 óstracos | — |
| Hora de aventura | pisar nos 57 biomas da Superfície | desafio, 500 XP |
| Valsa das flores | tocar um disco numa pradaria | — |
| Leve como a lebre | andar na neve em pó com botas de couro | — |
| É um avião? | olhar o dragão pela luneta | — |
| Choque do trovão | acertar um aldeão com raio de tridente | — |
| Duelo de atiradores | matar um esqueleto com projétil a 50 blocos ou mais | desafio, 50 XP |
| Na mosca! | acertar o centro do alvo a 30 blocos ou mais | desafio, 50 XP |
| Serviu a carapaça? | escovar um tatu | — |
| Minecraft: Jogos Vorazes | entrar numa câmara do desafio | — |
| Revolução industrial | estar perto de uma Bancada Automática fazendo outra | — |
| O iluminado | raspar com machado uma lâmpada de cobre oxidada e acesa | — |
| Voar, voar, subir, subir... | subir 7 blocos ou mais com o próprio projétil de vento | — |
| A sete chaves | abrir um cofre | — |
| Caixa-forte | abrir um cofre sombrio | objetivo |
| A vida é um sopro | matar um vórtice com o projétil dele devolvido | desafio, 40 XP |
| Golpe baixo | tirar 100 de vida num golpe de maça | desafio, 50 XP |

**Pecuária** (31)

| Progresso | O que precisa | Prêmio |
|---|---|---|
| Pecuária | comer ou beber algo, menos bolo | — |
| Beba água! | pôr um Ghast Seco na água | — |
| Você é mel convidado | tirar mel com frasco sem irritar as abelhas | — |
| O amor está no ar | cruzar dois animais | — |
| Amigo, estou aqui | receber um item entregue por um sereno; oculto | — |
| Cabra à vista! | entrar num bote com uma cabra | — |
| Amigos para sempre | domar um animal | — |
| Brilhe e admire! | usar tinta brilhante numa placa | — |
| O mar está pra peixe | recolher a linha com um peixe preso | — |
| Reabelhitação total | quebrar com Toque Suave um ninho com 3 abelhas; colmeia fabricada não vale | — |
| Coaxa d'água | pôr um girino no balde | — |
| Eita... | fazer um cubo de enxofre engolir TNT | — |
| Cheirim bão | ter um Ovo de Farejador; oculto | — |
| Elas crescem tão rápido... | plantar trigo, beterraba, abóbora, melancia, fungo do Nether, Plantocha ou Planta-Jarro | — |
| Bota cera | encerar um bloco de cobre | — |
| De dois em dois | cruzar os 26 animais da lista; mula conta por cavalo com burro, lhama de mercador não conta | desafio, 100 XP |
| Parabéns pra você | fazer o sereno, com um bolo dado por você, soltar outro bolo num bloco musical; oculto | — |
| Um gatálogo completo | domar os 11 tipos de gato | desafio, 50 XP |
| Pesca tática | pegar um peixe com balde | — |
| Os três mosqueteiros | laçar os 3 tipos de sapo; não precisa ser junto | — |
| Aromas | dar sementes a um farejador filhote; oculto | — |
| Uma dieta equilibrada | comer as 40 comidas da lista | desafio, 100 XP |
| Dedicação exclusiva | ter uma Enxada de Netherita | desafio, 100 XP |
| Tira cera | tirar a cera de um bloco de cobre | — |
| Fofos e furiosos | pôr um axolote no balde | — |
| União tricolor! | ter os três anfibrilhos juntos | desafio |
| Paleobotânico | plantar Plantocha ou Planta-Jarro; oculto | — |
| A união faz a força! | ganhar Regeneração de um axolote por matar o alvo dele a menos de 20 blocos | — |
| Novinho em folha | consertar por inteiro a armadura vestida no lobo | — |
| Jogue-me aos lobos | domar os 9 tipos de lobo | desafio, 50 XP |
| Em pele de lobo | tirar a armadura do lobo com tesoura | — |

### 15.16 Estatísticas

- Três abas: Gerais, Itens e Criaturas. São guardadas por mundo e por jogador.
- **Itens:** minerados, quebrados, fabricados, usados, pegos e jogados fora, por item.
- **Criaturas:** quantas matou e quantas vezes morreu para cada uma.
- **Gerais (78):** distâncias por meio (andar, agachar, correr, nadar, andar na água e sob ela, cair, escalar, voar, élitros, bote, carrinho, cavalo, porco, marchador, Ghast Feliz, náutilo), dano causado, tomado, absorvido, resistido e bloqueado, pulos, mortes, criaturas e jogadores mortos, tempo jogado, tempo agachado, tempo desde a última morte e desde o último sono, peixes, trocas, encantamentos, invasões, cada estação e recipiente usados.
- Unidades por dentro: distância em centímetros, dano em décimos, tempo em tiques.
- **Escondida:** o tempo desde o último sono é o que chama os espectros (4.7).

### 15.17 Aparência do jogador

- Nove aparências de fábrica. Braço de 4 pixels: Steve, Ari, Kai, Sunny e Zuri. Braço de 3 pixels: Alex, Efe, Makena e Noor. Sem conta conectada, o código do jogador escolhe uma.
- Imagem de 64×64: cabeça 8×8×8, corpo 8×12×4, braços 4 ou 3×12×4, pernas 4×12×4. Altura total 32 pixels, desenhada a 0,9375 do tamanho.
- Segunda camada (chapéu, casaco, mangas, calças) 0,5 pixel maior no corpo e 1 na cabeça. Cada peça liga e desliga nas opções. Só ela aceita transparência.
- Capa: balança com a velocidade, a queda e o giro. Com élitros, a capa vira a estampa deles.

## 16. Chat

### 16.1 O básico

- **T** abre o chat vazio; **/** abre com a barra já escrita, para comando. Enter envia, Esc fecha.
- Com o chat aberto a pessoa não anda nem ataca, mas o mundo **continua**, até no modo de um jogador. O corpo segue exposto.
- Uma mensagem tem no máximo **256 letras**. O jogo tira os espaços das pontas e troca vários seguidos por um só. Mensagem vazia não é enviada.
- Texto que começa com `/` é comando e não aparece para os outros. O resto vai para todos os jogadores do servidor, em qualquer dimensão e distância.
- O chat também recebe avisos do jogo: entradas, saídas, mortes, progressos, respostas de comando, foto tirada.
- **Escondida:** dá para conversar da cama. Ao enviar, a pessoa não levanta: a caixa só é esvaziada.
- **Escondida:** tudo o que passa no chat vai para o registro do jogo (`logs/latest.log`), com hora.

### 16.2 Como aparece

| Medida | Fechado | Aberto |
|---|---|---|
| Largura | 320 | 320 |
| Altura | 90, ou 10 linhas | 180, ou 20 linhas |
| Fica na tela | 10 s | enquanto aberto |

- Embaixo à esquerda, a 40 pixels de interface da borda. Linhas de 9 de altura, sobre fundo preto a 50%.
- Fechado, cada linha dura 200 tiques: inteira por 9 s e apagando no último segundo, de forma quadrática.
- Linha maior que a largura quebra em várias. As continuações ganham um pequeno recuo.
- O jogo guarda as últimas **100 mensagens**, e as últimas 100 coisas que a pessoa escreveu. Os últimos **50 comandos** ficam num arquivo (`command_history.txt`) e voltam na próxima vez que o jogo abrir.
- Subiu para ler mensagens antigas? As novas não puxam a tela para baixo: a barra lateral muda de cor para avisar.
- **Faixa colorida à esquerda** da linha: cinza = mensagem do servidor; cinza-escura = alterada pelo servidor; vermelha = inválida; sem faixa = conferida. O texto da explicação aparece ao passar o cursor.

### 16.3 Teclas

| Tecla | O que faz |
|---|---|
| Seta para cima e para baixo | percorre o que a pessoa já enviou; com a lista de sugestões aberta, percorre a lista |
| Tab | completa o comando, o argumento ou o nome do jogador; de novo, passa para a próxima sugestão |
| Shift + Tab | sugestão anterior |
| Roda do mouse | rola 7 linhas; com Shift, 1 |
| Page Up e Page Down | rola uma página |
| Ctrl + A, C, X, V | selecionar tudo, copiar, recortar, colar |
| Ctrl + setas | pula palavra por palavra; com Shift, seleciona |
| Duplo clique | seleciona a palavra |
| F3 + D | limpa o chat, inclusive o que a pessoa já digitou |

- Clicar no **nome** de alguém escreve `/tell nome `. Shift + clique põe o nome no texto.
- Passar o cursor sobre nome de item, criatura ou progresso mostra a descrição.
- Endereço de site vira link; ao clicar, o jogo avisa e pede confirmação.

**Rascunho.** Se o chat fecha com texto por enviar, o texto fica guardado e volta em cinza e itálico. Digitar continua a frase; apagar uma vez limpa tudo. Por padrão vale mesmo fechando com Esc.

### 16.4 Formatos das mensagens

| Situação | Formato |
|---|---|
| Fala comum | `<Nome> texto` |
| `/me texto` | `* Nome texto` |
| `/say texto` | `[Nome] texto` |
| `/msg`, `/tell`, `/w` | "Nome sussurrou para você: texto", em cinza e itálico; quem enviou vê "Você sussurrou para Nome: texto" |
| `/teammsg`, `/tm` | `[Equipe] <Nome> texto`; para quem enviou, com uma seta antes |
| Comando de outro operador | `[Nome: resultado]`, em cinza e itálico |
| Entrou, saiu | "Nome entrou no jogo", em amarelo |
| Progresso | "Nome alcançou o progresso [X]"; "atingiu o objetivo"; "concluiu o desafio" |
| Erro de comando | em vermelho, com o trecho errado sublinhado e `← [AQUI]` no fim |

- O nome usa a cor, o prefixo e o sufixo do time (17.12).
- Em `/me`, `/say`, `/msg` e `/teammsg`, um seletor (`@a`, `@e[...]`) vira a lista de nomes, se quem escreve tem permissão de nível 2.

### 16.5 Mensagens de morte

- Vão para todos quando um jogador morre, e só para o dono quando morre um lobo, gato, papagaio ou náutilo domado.
- A regra `show_death_messages` desliga. Time pode limitar quem lê (17.12).
- Aldeão e criatura com nome próprio que morrem só vão para o registro do jogo.

A frase tem até três versões: causa sozinha; causa **mais quem bateu antes** ("enquanto tentava fugir de X", se X acertou nos últimos 5 s); e **com o item**, só se o item tem nome próprio.

| Causa | Frase |
|---|---|
| Mãos, espada | X matou Y; X matou Y com [item] |
| Flecha | X atingiu Y |
| Tridente | X empalou Y |
| Maça em queda | X esmagou Y |
| Lança | X perfurou Y |
| Objeto lançado | X agrediu Y |
| Espinhos | Y morreu tentando ferir X |
| Queda curta (até 5 blocos) | Y se espatifou no chão |
| Queda maior | Y caiu de um lugar alto; de uma escada; de umas trepadeiras; de um andaime; enquanto escalava |
| Queda depois de empurrado | Y recebeu uma sentença de morte de X; ou X finalizou Y em queda |
| Bater voando | Y experimentou a energia cinética |
| Estalagmite, estalactite | empalou Y; atingiu Y |
| Bigorna, bloco caindo | esmagou Y |
| Fogo em cima, em chamas | Y ardeu em chamas; Y queimou até à morte |
| Lava, bloco de magma | Y tentou nadar na lava; Y descobriu que o chão era lava |
| Cubo de enxofre quente | Y morreu porque nem só o chão era lava |
| Afogado, fora d'água | Y se afogou; Y morreu de desidratação |
| Congelado, fome | Y congelou até à morte; Y morreu de fome |
| Sufocado, apertado | Y se sufocou numa parede; uma horda esmagou Y |
| Cacto, bagas, abelha | espetou, espetou, ferroou Y até à morte |
| Explosão, fogos | Y explodiu; Y se foi com um estouro |
| Raio | Um raio atingiu Y |
| Magia, Decomposição | Y morreu com magia; Y entrou em decomposição |
| Crânio do Wither, bola de fogo | X atingiu Y com um crânio; com uma Bola de Fogo |
| Bafo do Dragão | Y assou no Bafo do Dragão |
| Sentinela | Um ataque sônico obliterou Y |
| Vazio | Y caiu para fora do mundo; com alguém: Y não quis viver no mesmo mundo que X |
| Fora da borda | Y saiu dos confins desse mundo |
| Cama no Nether, âncora fora dele | [A programação intencional do jogo] matou Y |
| `/kill` e sem causa | Y morreu |

- **Escondida:** "A programação intencional do jogo" é um link para o relato de defeito MCPE-28723, sobre a cama que explode.
- **Escondida:** existe uma frase para mensagem grande demais, com pedido de desculpas e a versão curta.

### 16.6 Cores e estilos

O jogo tem 16 cores com nome e 5 estilos. Nos arquivos do jogo usa-se o sinal `§` com uma letra; no chat, digitar `§` não é permitido.

| Código | Nome | Cor | Código | Nome | Cor |
|---|---|---|---|---|---|
| §0 | black | #000000 | §8 | dark_gray | #555555 |
| §1 | dark_blue | #0000AA | §9 | blue | #5555FF |
| §2 | dark_green | #00AA00 | §a | green | #55FF55 |
| §3 | dark_aqua | #00AAAA | §b | aqua | #55FFFF |
| §4 | dark_red | #AA0000 | §c | red | #FF5555 |
| §5 | dark_purple | #AA00AA | §d | light_purple | #FF55FF |
| §6 | gold | #FFAA00 | §e | yellow | #FFFF55 |
| §7 | gray | #AAAAAA | §f | white | #FFFFFF |

- Estilos: `§k` letras embaralhadas, `§l` negrito, `§m` riscado, `§n` sublinhado, `§o` itálico, `§r` volta ao normal.
- Uma cor depois de um estilo **cancela** o estilo. Por isso a cor vem antes.
- A sombra da letra é a mesma cor com um quarto do brilho, 1 pixel à direita e abaixo.

### 16.7 Texto rico

É o formato que `/tellraw`, `/title`, placas, livros e nomes usam. Um texto é uma frase entre aspas, uma lista, ou um objeto como `{text:"Oi", color:"gold", bold:true}`.

**Tipos de conteúdo**

| Tipo | Mostra |
|---|---|
| `text` | o texto escrito |
| `translate` | frase do arquivo de idioma de quem lê, com espaços para preencher (`with`) e texto reserva (`fallback`) |
| `score` | pontos de alguém num placar |
| `selector` | nomes do que o seletor encontrar, separados por vírgula cinza |
| `keybind` | a tecla que quem lê configurou para uma ação |
| `nbt` | um dado de bloco, criatura ou armazém |
| `object` | uma figura de 8×8: textura de bloco ou rosto de jogador |

**Aparência:** `color` (nome ou `#RRGGBB`), `shadow_color`, `font`, `bold`, `italic`, `underlined`, `strikethrough`, `obfuscated`. Itens dentro de `extra` herdam tudo do pai.

**Ao clicar** (`click_event`)

| Ação | Faz |
|---|---|
| `open_url` | abre o site, com aviso |
| `run_command` | executa como se a pessoa digitasse. O jogo pede confirmação se o comando exige permissão ou tem erro, e recusa os que falam no nome da pessoa |
| `suggest_command` | escreve no chat sem enviar |
| `copy_to_clipboard` | copia |
| `change_page` | muda a página do livro |
| `show_dialog` | abre uma janela (17.13) |
| `custom` | avisa o servidor; sem efeito no jogo puro |
| `open_file` | abre um arquivo; só o próprio jogo pode usar, como na foto da tela |

**Ao passar o cursor** (`hover_event`): `show_text`, `show_item`, `show_entity`. E `insertion` é o texto que Shift + clique põe na caixa.

Os tipos `score`, `selector` e `nbt` são calculados pelo servidor **na hora do envio**: não mudam depois.

### 16.8 Opções do chat

| Opção | Valores | De fábrica |
|---|---|---|
| Chat | Visível, só comandos, oculto | visível |
| Cores, links, perguntar ao abrir links | sim ou não | sim |
| Opacidade do texto e do fundo | 10 a 100%; 0 a 100% | 100% e 50% |
| Tamanho do texto | 0 a 100% | 100% |
| Espaçamento entre linhas | 0 a 100% | 0 |
| Atraso | 0 a 6 s por mensagem | nenhum |
| Largura | 40 a 320 | 320 |
| Altura aberta e fechada | 20 a 180 | 180 e 90 |
| Sugerir comandos | sim ou não; em "não", só com Tab | sim |
| Salvar mensagens não enviadas | sim ou não | sim |
| Só mostrar mensagens verificadas | sim ou não | não |
| Narrador | não, tudo, chat, sistema | não |

- Com atraso, as mensagens entram em fila. Uma linha embaixo mostra quantas faltam; clicar solta a próxima.
- "Oculto" esconde também as respostas de comando e impede de enviar qualquer coisa.

### 16.9 No servidor

- **Expulsão por excesso:** cada mensagem ou comando soma 1 s (20 tiques) numa conta que desce 1 por tique. Passou de **10 s**, a pessoa cai com "spam". Operador não conta. Ajusta-se em `chat-spam-threshold-seconds` e `command-spam-threshold-seconds`.
- **Assinatura:** cada mensagem leva a assinatura da conta e a referência das anteriores. É isso que permite conferir se o servidor mudou o texto e denunciar uma conversa. Servidor pode recusar quem não assina (`enforce-secure-profile`).
- **Apagar:** o servidor pode retirar uma mensagem. No lugar fica "Essa mensagem de chat foi apagada pelo servidor", nunca antes de 3 s na tela.
- **Filtro:** palavras barradas pelo servidor viram `#` cinza-escuro.
- **Tela de outros jogadores (P):** esconder as mensagens de alguém, ou denunciar.
- Tempo parado conta como ausente: com `player-idle-timeout`, o servidor expulsa. Escrever no chat zera a conta.

## 17. Comandos do Java

São os comandos da versão 26.4.1. Nas sintaxes, `<assim>` é um valor a preencher, `[assim]` é opcional e `a|b` é "um ou outro". Os nomes ficam em inglês porque é assim que o jogo os lê.

### 17.1 Quem pode usar

| Nível | Quem é | O que libera |
|---|---|---|
| 0 | qualquer jogador | `/help`, `/list`, `/me`, `/msg`, `/teammsg`, `/trigger`, `/random` sem sequência; `/seed` e `/version` no modo de um jogador |
| 1 | moderador | mexer dentro da proteção do nascimento |
| 2 | mestre do jogo | quase todos os comandos de mundo, blocos de comando, seletores, F3 + F4 |
| 3 | administrador | `/ban`, `/kick`, `/op`, `/whitelist`, `/tick`, `/debug`, `/transfer` |
| 4 | dono | `/stop`, `/save-all`, `/publish`, `/perf`, `/jfr` |

- No modo de um jogador, "Permitir trapaças" dá nível 4 ao dono do mundo. Sem isso, nível 0. A opção pode ser mudada depois, nas Opções do Mundo.
- Bloco de comando e função rodam com nível **2**, seja quem for que os acione. Por isso não usam `/op`, `/ban`, `/tick`, `/stop` e parecidos.
- No servidor, `op-permission-level` define o nível de quem recebe `/op` (de fábrica, 4) e `function-permission-level` o das funções (de fábrica, 2).

### 17.2 Como se escreve

- No chat, a barra `/` é obrigatória. No bloco de comando é opcional. No console do servidor e em função, não vai.
- **Enquanto digita:** cada argumento ganha uma cor, a lista de sugestões aparece acima, e o que falta fica em cinza. O que está errado fica vermelho, com a explicação.
- Tab completa. Num argumento de posição, sugere a do bloco mirado.
- O texto errado volta no chat com `← [AQUI]` no ponto do erro; clicar nele reabre o comando para corrigir.
- Espaço separa argumentos. Texto com espaço vai entre aspas. Maiúsculas importam.
- Nome sem prefixo ganha `minecraft:`. Assim, `stone` é `minecraft:stone`.
- **O que todo comando devolve:** sucesso (0 ou 1), resultado (número inteiro, com significado próprio) e contagem de sucessos, que o bloco de comando mostra ao comparador.
- Resposta dos comandos: a regra `send_command_feedback` esconde. Os outros operadores veem em cinza.

### 17.3 Posição e giro

| Escrita | Significado |
|---|---|
| `10 64 -20` | posição exata |
| `~ ~1 ~-3` | a partir de onde o comando roda |
| `^ ^ ^5` | a partir da **visão**: esquerda, cima, frente |

- `~` se mistura com número exato; `^` não se mistura com nada.
- **Escondida:** em comando que aceita decimais, X e Z inteiros são levados ao **meio do bloco**: `/tp 0 64 0` vai para 0,5 64 0,5. Escrever `0.0` evita isso. Y nunca muda.
- Giro é `<horizontal> <vertical>`. Horizontal: 0 sul, 90 oeste, 180 norte, −90 leste. Vertical: −90 para cima, 90 para baixo.
- Limites: X e Z até ±30.000.000; Y até ±20.000.000. Blocos só dentro da altura da dimensão.
- **Tempo:** `t` tique, `s` segundo (20 tiques), `d` dia (24.000). Aceita decimal: `0.5d` = 12.000.
- **Faixa:** `5` exato, `5..` a partir de, `..5` até, `1..5` entre.

### 17.4 Seletores

| Seletor | Escolhe |
|---|---|
| `@s` | quem executa |
| `@p` | o jogador mais próximo |
| `@n` | a entidade viva mais próxima |
| `@r` | um jogador ao acaso |
| `@a` | todos os jogadores, vivos ou mortos |
| `@e` | todas as entidades vivas carregadas, com jogadores |

Entre colchetes vão os filtros, separados por vírgula. Todos precisam valer.

| Filtro | Exemplo | O que testa |
|---|---|---|
| `x`, `y`, `z` | `x=0,y=64,z=0` | muda o ponto de partida |
| `distance` | `distance=..10` | distância até os pés |
| `dx`, `dy`, `dz` | `dx=4,dy=2,dz=4` | caixa a partir do ponto; vale encostar na caixa. Faltando um lado, conta 0 |
| `type` | `type=cow`, `type=!player`, `type=#skeletons` | espécie ou etiqueta |
| `name` | `name="João"` | nome |
| `tag` | `tag=chefe`, `tag=` (sem nenhuma), `tag=!` (com alguma) | etiqueta de comando |
| `team` | `team=azul`, `team=` | time |
| `scores` | `scores={pontos=5..}` | pontos |
| `level` | `level=10..` | nível de experiência |
| `gamemode` | `gamemode=!creative` | modo |
| `x_rotation`, `y_rotation` | `x_rotation=-90..0` | para onde olha |
| `advancements` | `advancements={story/smelt_iron=true}` | progresso |
| `nbt` | `nbt={OnGround:true}` | dados internos; é o mais lento |
| `predicate` | `predicate=meu:teste` | condição de um pacote |
| `limit`, `sort` | `limit=3,sort=nearest` | quantos e em que ordem: `nearest`, `furthest`, `random`, `arbitrary` |

- `!` nega. Só `type`, `name`, `team`, `gamemode`, `tag`, `nbt` e `predicate` aceitam.
- **Escondida:** usar posição, distância ou caixa limita a busca à dimensão de onde o comando roda. Sem elas, `@e` procura em **todas**.

### 17.5 Itens, blocos e dados

**Item:** `diamond_sword[enchantments={sharpness:5},unbreakable={}]`. O que vai entre colchetes são **componentes**: trocam só aquele dado e o resto fica de fábrica. `!componente` tira um que o item já tem.

- São 90 componentes de uso geral (nome, descrição, raridade, dano, monte máximo de 1 a 99, comida, consumo, equipamento, ferramenta, arma, alcance, bloqueio, recarga, foguete, poção, livro, conteúdo, mapa, som, enfeite, tinta) e 30 que guardam a variante de cada criatura.
- Quase tudo o que diferencia um item do outro é componente. Dá para fazer uma pedra comestível, um graveto que serve de escudo ou um monte de 99 espadas.

**Item para procurar** (`/clear`, `execute if items`): aceita também `*`, `#etiqueta`, `componente~{...}` para faixa, `|` para "ou", `,` para "e" e `!` para "não". Exemplo: `*[damage~{durability:{min:3}}]`.

**Bloco:** `chest[facing=north]{Items:[...]}`. Colchetes = estados; chaves = conteúdo. Estado não informado fica de fábrica ao pôr e é ignorado ao testar. `#etiqueta` só para testar.

**Dados (SNBT):** `{nome:"texto", vida:20.0f, lista:[1,2,3]}`

| Tipo | Escrita | Tipo | Escrita |
|---|---|---|---|
| byte | `1b`; `true` = 1b | float | `1.5f` |
| short | `10s` | double | `1.5` ou `1.5d` |
| int | `10` | texto | `"a"` ou `'a'` |
| long | `10L` | lista; vetor | `[...]`; `[B;...]`, `[I;...]`, `[L;...]` |

- Aceita `0x1F`, `0b101`, `1_000` e `1e3`; letras especiais como `\n` e `\u2604`; e as funções `bool()` e `uuid()`.
- **Caminho:** `Inventory[0].id`, `Inventory[-1]` (último), `lista[]` (todos), `Inventory[{id:"minecraft:stone"}]` (os que combinam).

**Espaços de inventário**

| Nome | Onde |
|---|---|
| `hotbar.0` a `8`, `inventory.0` a `26` | jogador |
| `weapon.mainhand`, `weapon.offhand` | mãos |
| `armor.head`, `chest`, `legs`, `feet`, `body` | armadura; `body` é a de bicho |
| `container.0` a `53` | baús e outros |
| `enderchest.0` a `26` | Baú de Ender |
| `saddle`, `horse.0` a `14`, `horse.chest` | montarias |
| `mob.inventory.0` a `7` | aldeão, saqueador, piglin, sereno |
| `player.cursor`, `player.crafting.0` a `3` | cursor e grade do jogador |
| `contents` | moldura e outros de um só espaço |

O asterisco pega todos: `container.*`.

### 17.6 Do dia a dia

| Comando | O que faz |
|---|---|
| `/gamemode <modo> [alvo]` | `survival`, `creative`, `adventure`, `spectator` |
| `/defaultgamemode <modo>` | modo de quem entra pela primeira vez |
| `/difficulty [peaceful\|easy\|normal\|hard]` | muda ou mostra a dificuldade; não muda no Intenso |
| `/gamerule <regra> [valor]` | mostra ou muda uma regra (2.3) |
| `/time set <tempo>` | `day` = 1.000, `noon` = 6.000, `night` = 13.000, `midnight` = 18.000, ou um número |
| `/time add <tempo>` | adianta |
| `/time query gametime\|time\|<linha do tempo>` | mostra |
| `/time pause\|resume\|rate <n>` | para, retoma ou muda a velocidade do dia |
| `/time of <relógio> ...` | o mesmo para outro relógio. Há dois: `overworld` e `the_end`. O Nether não tem |
| `/weather clear\|rain\|thunder [tempo]` | sem tempo, sorteia: limpo 10 a 150 min, chuva 10 a 20 min, tempestade 3 a 13 min |
| `/tp`, `/teleport` | `[quem] <posição ou entidade> [giro]`, ou `facing <posição>`, ou `facing entity <alvo> [eyes\|feet]`. Aceita área ainda não gerada |
| `/give <quem> <item> [n]` | até 100 montes. O que não cabe cai no chão, e só o dono pega |
| `/clear [quem] [item] [máx]` | tira itens; com máximo 0, só **conta** |
| `/kill [quem]` | mata qualquer coisa, inclusive no Criativo e itens no chão. Sem alvo, quem digitou. O dragão morre sem animação |
| `/effect give <quem> <efeito> [s\|infinite] [nível−1] [esconder]` | 30 s se não informar; até 1.000.000 s e nível 256 |
| `/effect clear [quem] [efeito]` | tira |
| `/enchant <quem> <encantamento> [nível]` | no item da mão; respeita nível máximo, tipo de item e conflitos |
| `/xp add\|set\|query <quem> <n> [points\|levels]` | `/experience` é igual. `add` em pontos também soma na pontuação |
| `/spawnpoint [quem] [posição] [giro]` | ponto de volta de um jogador, em qualquer dimensão |
| `/setworldspawn [posição] [giro]` | nascimento do mundo |
| `/seed` | mostra a semente; clicar copia |
| `/locate structure\|biome\|poi <nome>` | acha o mais próximo; clicar prepara o `/tp` |
| `/help [comando]` | lista só o que a pessoa pode usar |
| `/list [uuids]` | jogadores conectados |
| `/me`, `/say`, `/msg` (`/tell`, `/w`), `/teammsg` (`/tm`) | conversa (16.4) |

**Alcance do `/locate`:** estrutura, 100 vezes o espaçamento dela para cada lado; bioma, 6.400 blocos, em passos de 32 na horizontal e 64 na vertical, então bioma estreito pode escapar; ponto de interesse, 256 blocos. A altura da estrutura não é informada.

### 17.7 Mundo e blocos

| Comando | O que faz |
|---|---|
| `/setblock <pos> <bloco> [modo]` | `replace` (padrão), `keep` só no ar, `destroy` quebra soltando item, `strict` põe sem avisar os vizinhos |
| `/fill <de> <até> <bloco> [modo]` | os mesmos, mais `outline` só a casca e `hollow` casca com ar dentro. `replace <filtro>` troca só um tipo |
| `/clone <de> <até> <destino> [...]` | copia. `masked` pula o ar; `filtered <bloco>` só um tipo; `move` apaga a origem; `force` aceita sobrepor. `from` e `to` mudam a dimensão |
| `/fillbiome <de> <até> <bioma> [replace <filtro>]` | troca o bioma, não os blocos |
| `/place feature\|structure\|jigsaw\|template` | gera árvore, estrutura, montagem de peças ou modelo gravado; o modelo aceita giro, espelho, integridade e semente |
| `/forceload add\|remove\|query` | mantém chunks sempre ligados; 256 por vez |
| `/worldborder set\|add <tamanho> [s]` | muda o tamanho, na hora ou aos poucos |
| `/worldborder center\|damage\|warning\|get` | centro; dano 0,2 por bloco por segundo depois de 5 blocos de folga; aviso a 5 blocos ou 15 s |
| `/tick rate <n>` | velocidade do jogo, de 1 a 10.000 tiques por segundo (normal 20) |
| `/tick freeze\|unfreeze\|step\|sprint\|query` | congela tudo menos jogadores, avança passo a passo, ou corre o mais rápido possível |
| `/random value\|roll <faixa> [sequência]` | sorteia; `roll` mostra a todos |
| `/random reset` | reinicia uma sequência de sorteio do mundo |

- `/fill`, `/clone` e `/fillbiome` mexem em até **32.768 blocos** por vez (`max_block_modifications`). A área precisa estar carregada.
- A borda vai de 1 a 59.999.968 blocos e vale por dimensão.
- `/tick` não funciona em bloco de comando.

### 17.8 Entidades

| Comando | O que faz |
|---|---|
| `/summon <entidade> [pos] [dados]` | cria. Não vale para jogador nem anzol; monstro não nasce no Pacífico |
| `/ride <quem> mount <em quem>`, `dismount` | monta qualquer coisa em qualquer coisa, menos em jogador, marcador, anzol, nó de laço e raio |
| `/rotate <quem> <giro>` ou `facing` | vira sem mover |
| `/damage <quem> <n> [tipo] [at\|by\|from]` | dano de qualquer tipo, com as regras de armadura e proteção dele |
| `/attribute <quem> <atributo> get\|base\|modifier` | lê, troca o valor base ou põe modificador: `add_value`, `add_multiplied_base`, `add_multiplied_total` |
| `/tag <quem> add\|remove\|list` | etiqueta livre; até 1.024 por entidade |
| `/spreadplayers <centro> <distância> <alcance> [under <y>] <juntar times> <quem>` | espalha ao acaso no ponto mais alto, evitando lava, água e fogo |
| `/spectate <alvo> [quem]` | olha pelos olhos de alguém; só no Espectador |
| `/swing [quem] [mão] [animação] [tempo]` | faz o braço bater: `whack`, `stab` ou `none`; 6 tiques |

### 17.9 Itens, saque, receitas e progressos

| Comando | O que faz |
|---|---|
| `/item replace <onde> <espaço> with <item> [n]` | põe direto num espaço de bloco ou entidade |
| `/item replace ... from ...` | copia de outro espaço |
| `/item override ...`, `/item fill ...` | vários espaços de uma vez; `fill` repete até encher |
| `/item modify <onde> <espaço> <modificador>` | aplica uma transformação |
| `/loot <destino> <origem>` | sorteia uma tabela de saque |
| `/recipe give\|take <quem> <receita ou *>` | ensina ou faz esquecer |
| `/advancement grant\|revoke <quem> ...` | `everything`, `only`, `from` (ele e os seguintes), `until` (ele e os anteriores), `through` (os dois lados) |

- **Destino do saque:** `give`, `insert` (num baú), `spawn` (no chão), `replace`. **Origem:** `loot <tabela>`, `fish` (como pesca), `kill` (como morte), `mine` (como quebra, com uma ferramenta).

### 17.10 Tela, som e texto

| Comando | O que faz |
|---|---|
| `/title <quem> title\|subtitle\|actionbar <texto>` | texto grande, linha de baixo, ou acima da barra |
| `/title <quem> times <entra> <fica> <sai>` | padrão 10, 70 e 20 tiques |
| `/title <quem> clear\|reset` | tira; volta ao padrão |
| `/tellraw <quem> <texto rico>` | mensagem com cor e clique (16.7) |
| `/bossbar add\|remove\|set\|get\|list` | barra no alto. Cor: `blue`, `green`, `pink`, `purple`, `red`, `white`, `yellow`. Estilo: `progress`, `notched_6`, `10`, `12`, `20`. Mais nome, valor, máximo, jogadores e visível |
| `/playsound <som> [canal] [quem] [pos] [volume] [tom] [mínimo]` | alcance = 16 × volume; `mínimo` faz ouvir fora do alcance |
| `/stopsound <quem> [canal] [som]` | corta |
| `/particle <tipo> [pos] [espalhar] [velocidade] [n] [force\|normal] [quem]` | 32 blocos; 512 com `force`. Com `n` = 0, "espalhar" vira direção |
| `/posteffect add\|remove\|clear\|list <quem> [efeito]` | filtro de tela: `blur`, `creeper`, `entity_outline`, `invert`, `spider` |
| `/waypoint list`, `/waypoint modify <quem> color\|style` | ponto na barra localizadora |
| `/dialog show\|clear <quem> [janela]` | abre uma janela própria (17.13) |

### 17.11 `/execute`

Roda outro comando mudando **quem**, **onde**, **para onde olha**, **em que dimensão**, ou só **se** algo for verdade. As partes se encadeiam da esquerda para a direita e podem se repetir.

**Mudam o contexto**

| Parte | Muda |
|---|---|
| `as <quem>` | quem executa; não muda a posição |
| `at <quem>` | posição, giro e dimensão; não muda quem |
| `positioned <pos>`, `as <quem>`, `over <mapa de altura>` | só a posição |
| `rotated <giro>`, `as <quem>` | só o giro |
| `facing <pos>`, `entity <quem> <eyes\|feet>` | vira para lá |
| `align <xyz>` | arredonda para o canto do bloco |
| `anchored eyes\|feet` | se `^` conta dos olhos ou dos pés |
| `in <dimensão>` | dimensão; `~` é dividido ou multiplicado por 8 no Nether |
| `on <relação>` | passa para quem tem relação: `attacker` (últimos 5 s), `controller`, `leasher`, `origin`, `owner`, `passengers`, `target`, `vehicle` |
| `summon <entidade>` | cria e passa a ser ela |

**Condições** — `if` ou `unless`:

`block`, `blocks` (compara duas áreas, até 32.768), `biome`, `dimension`, `loaded`, `entity`, `score`, `items`, `slots`, `data`, `predicate`, `function`, `stopwatch`.

**Guardar o resultado** — `store result` ou `store success` em: `score`, `block`, `entity`, `storage`, `bossbar`.

**Fim** — `run <comando>`. Uma condição também pode ser a última parte.

- **Ordem importa:** `as @e at @s run tp ^ ^ ^1` faz cada um andar 1 bloco. `at @s as @e run tp ^ ^ ^1` leva todos para a frente de quem digitou.
- Se `as` ou `at` acha vários, o comando **se divide**: roda uma vez para cada. São no máximo 65.536 por tique (`max_command_forks`).
- **Escondida:** o Java resolve uma parte por vez para todos os ramos e só então executa. O resultado do `run` de um ramo não muda a escolha dos outros. Para que cada ramo termine antes do próximo, o que vem depois precisa ir numa função (`run function`).
- **Escondida:** `execute if ... run return` numa função é o jeito de fazer "se for assim, pare aqui".

### 17.12 Placar, times e gatilhos

**Placar.** Um objetivo guarda um número inteiro (até ±2,1 bilhões) por nome.

| Comando | O que faz |
|---|---|
| `/scoreboard objectives add <nome> <critério> [título]` | cria; também `remove`, `list`, `modify` |
| `/scoreboard objectives setdisplay <lugar> [nome]` | mostra: `list` (Tab), `sidebar`, `sidebar.team.<cor>`, `below_name` |
| `/scoreboard players set\|add\|remove\|get\|reset\|list` | mexe nos pontos |
| `/scoreboard players operation <a> <obj> <op> <b> <obj>` | conta entre dois: `=`, `+=`, `-=`, `*=`, `/=`, `%=`, `<` (menor), `>` (maior), `><` (troca) |
| `/scoreboard players display name\|numberformat` | troca o nome ou o jeito de mostrar o número |
| `/scoreboard players enable <quem> <gatilho>` | libera um `/trigger` |

- **Critérios automáticos:** `deathCount`, `playerKillCount`, `totalKillCount`, `health`, `food`, `air`, `armor`, `xp`, `level`, `teamkill.<cor>`, `killedByTeam.<cor>` e **qualquer estatística**, como `minecraft.mined:minecraft.stone`. `health`, `food`, `air`, `armor`, `xp` e `level` são só de leitura. `dummy` só muda por comando.
- O nome pode ser de alguém que não existe. Começando com `#`, ele nunca aparece na tela: é o jeito de guardar variáveis.
- `/trigger <objetivo> [add|set <n>]` é o único comando de placar para jogador comum. Trava depois de usado, até liberarem de novo.
- `below_name` aparece a até 10 blocos e some agachado.

**Times.** `/team add|remove|empty|join|leave|list|modify`. Cada entidade fica num time só.

| Opção | Valores |
|---|---|
| `color`, `prefix`, `suffix`, `displayName` | aparência do nome; a cor também vale para o contorno do Brilho |
| `friendlyFire` | se um fere o outro (padrão sim) |
| `seeFriendlyInvisibles` | se vê os invisíveis do time (padrão sim) |
| `nametagVisibility`, `deathMessageVisibility` | `always`, `never`, `hideForOtherTeams`, `hideForOwnTeam` |
| `collisionRule` | `always`, `never`, `pushOtherTeams`, `pushOwnTeam` |

Criaturas do mesmo time não se atacam de propósito.

### 17.13 Dados, funções e pacotes

| Comando | O que faz |
|---|---|
| `/data get <onde> [caminho] [escala]` | lê; de lista ou texto devolve o tamanho |
| `/data merge <onde> <dados>` | junta |
| `/data modify <onde> <caminho> set\|append\|prepend\|insert <i>\|merge <origem>` | altera. Origem: `value`, `from` (copia), `string` (pedaço de texto), `compute` (conta) |
| `/data remove <onde> <caminho>` | apaga |
| `/compute <contexto> integer\|float <fórmula>` | faz uma conta: constante, sorteio, soma, placar, atributo |
| `/function <nome> [argumentos]` | roda um arquivo de comandos |
| `/schedule function <nome> <tempo> [append\|replace]`, `clear` | agenda. Roda como servidor, no nascimento do mundo |
| `/return <n>`, `fail`, `run <comando>` | encerra a função com um valor |
| `/stopwatch create\|query\|restart\|remove <nome>` | cronômetro em tempo **real**, com milésimos; não para com a pausa |
| `/datapack list\|enable\|disable\|create` | pacotes de dados e a ordem deles |
| `/reload` | relê pacotes: receitas, saques, progressos, funções |

- `<onde>` é `block <pos>`, `entity <uma>` ou `storage <nome>` (um armazém livre, guardado com o mundo). **Dados de jogador podem ser lidos, nunca alterados.**
- **Função** é um arquivo `.mcfunction`, um comando por linha, sem barra. `#` começa comentário e `\` no fim continua na linha de baixo. Tudo roda no mesmo tique, até 65.536 comandos (`max_command_sequence_length`).
- Linha começada por `$` é **macro**: `$(nome)` é trocado pelo argumento.
- Etiqueta `#minecraft:load` roda ao carregar o mundo, antes de os jogadores entrarem; `#minecraft:tick`, no começo de todo tique.
- Ordem no tique: progressos, encantamentos, `tick`, agendadas, e então blocos de comando e jogadores.
- Um erro numa linha impede a função **inteira** de carregar.

**Janelas (`/dialog`).** Cinco tipos: aviso, confirmação, várias ações, links do servidor e lista de janelas. Corpo com texto e itens; campos de texto, liga e desliga, escolha e régua de número; botões que rodam comando, abrem link ou outra janela. Em pacote, uma janela pode entrar no menu de pausa ou na tecla G.

### 17.14 Servidor e rede

| Comando | O que faz |
|---|---|
| `/op`, `/deop <quem>` | dá e tira operador |
| `/kick <quem> [motivo]` | expulsa; não vale para o dono do mundo |
| `/ban`, `/ban-ip`, `/pardon`, `/pardon-ip`, `/banlist` | proíbe a conta ou o endereço, desfaz, lista. Vale mais que a lista de permitidos |
| `/whitelist on\|off\|add\|remove\|list\|reload` | só entra quem está na lista; operador sempre entra |
| `/setidletimeout <min>` | expulsa quem fica parado; 0 desliga |
| `/save-all [flush]`, `/save-off`, `/save-on` | grava agora; para e volta a gravação automática |
| `/stop` | grava e fecha o servidor |
| `/transfer <endereço> [porta] [quem]` | manda o jogador para outro servidor; porta 25565 |
| `/publish [trapaças] [porta]`, `/unpublish` | abre e fecha o mundo para a rede local |
| `/fetchprofile name\|id\|entity` | busca a aparência de uma conta e oferece a cabeça dela |
| `/version` | versão, protocolo e formato dos pacotes |

### 17.15 Medição e teste

| Comando | O que faz |
|---|---|
| `/debug start\|stop`, `/debug function <nome>` | mede o tempo de cada parte do tique; grava cada passo de uma função |
| `/perf start\|stop` | 10 s de medição completa num ZIP; só no servidor |
| `/jfr start\|stop` | gravação do Java |
| `/test run\|create\|locate\|reset\|clear\|verify...` | roda testes automáticos com blocos de teste; estrutura de até 48 de lado |

**Só com opções internas ligadas ao abrir o jogo:** `/raid`, `/warden_spawn_tracker`, `/debugpath`, `/debugmobspawning`, `/spawn_armor_trims`, `/serverpack`, `/debugconfig`, `/chase` e `/environmentattribute`.

### 17.16 Bloco de comando

| Tipo | Cor | Quando roda |
|---|---|---|
| Impulso | laranja | uma vez a cada sinal |
| Em cadeia | verde-água | quando o bloco que aponta para ele roda |
| Repetição | roxo | todo tique, enquanto ligado |

- Só operador no Criativo põe, abre e quebra. Resistência igual à da rocha matriz; pistão não move.
- **Condicional:** só roda se o bloco **atrás** dele teve sucesso. O desenho muda.
- **Sempre ativo:** dispensa redstone. É o padrão do tipo em cadeia; os outros começam em "Requer Redstone".
- Impulso e repetição têm 1 tique de atraso. A cadeia inteira roda no mesmo tique, e cada bloco só uma vez.
- Texto de até **32.500 letras**. Mostra a última resposta, se "Mostrar saída" estiver ligado.
- Um comparador atrás dele lê a contagem de sucessos do último comando, de 0 a 15.
- **Nome:** renomeado na bigorna, é esse o nome que aparece em `/say`. De fábrica é `@`.
- Carrinho com Bloco de Comando roda a cada 4 tiques sobre trilho ativador ligado.
- No servidor, a regra `command_blocks_work` desliga todos.
- **Escondida:** escrever só `Searge` no bloco e ligar responde `#itzlipofutzli`.

### 17.17 Detalhes que quase ninguém percebe

- **Escondida:** `/clear @s <item> 0` conta os itens sem tirar nada. Com `store result`, vira contador de moedas.
- **Escondida:** `/effect give` com nível menor e tempo maior não substitui: fica **guardado por baixo** e reaparece quando o forte acaba.
- **Escondida:** `/data get` multiplica por uma escala. É assim que se lê decimal, já que o resultado é sempre inteiro.
- **Escondida:** em `/fill ... hollow` o interior vira ar; em `outline` fica como estava.
- **Escondida:** `/forceload` mantém plantas crescendo e redstone ligada, mas criatura nenhuma nasce ali, não cai raio e o fogo não se espalha sem jogador por perto.
- **Escondida:** `/summon` aceita combinações que o jogo nunca faz: criatura montada em criatura (`Passengers`), armadura em qualquer uma (`equipment`), tamanho por atributo (`scale`, de 0,0625 a 16).
- **Escondida:** `/kill @e` leva junto quadros, suportes de armaduras, carrinhos e itens no chão. O costume é `@e[type=!player]`.
- **Escondida:** `/tick sprint` serve para adiantar plantações e fornos: o tempo do jogo corre de verdade.
- **Escondida:** `/stopwatch` conta tempo real: comparado com o tempo do jogo, revela quanto o jogo está atrasando.

## Apêndice. Tudo o que existe na 26.4.1

Lista tirada dos arquivos oficiais, com os nomes do jogo em português. São **1.313 blocos** (1.156 também existem como item) e **530 itens** que não são blocos. Variantes de cor, madeira, cobre e forma estão juntas. Serve de lista de conferência para a réplica.

### A.1 Blocos

**Em cada madeira** (carvalho, abeto, bétula, selva, acácia, carvalho escuro, mangue, cerejeira, carvalho pálido, álamo, bambu, carmesim, distorcido): Botão, Porta, Cerca, Portão, Placa Suspensa, Folhas, Tronco, Tábuas, Placa de Pressão, Muda, Prateleira, Placa, Laje, Escadas, Alçapão, Madeira, Tronco Descascado, Madeira Descascada.

Folhas, mudas, troncos e madeira não existem nas do Nether nem no bambu, que têm caule, hifas e Bloco de Bambu no lugar; a muda do mangue é o propágulo.

**Em cada uma das 16 cores**: Estandarte, Cama, Vela, Tapete, Concreto, Cimento, Laje de Concreto, Escadas de Concreto, Terracota Vidrada, Caixa de Shulker, Vidro, Vidraça, Terracota, Lã, Laje de Lã, Escadas de Lã.

**Em 8 versões de cobre** (4 estágios, com e sem cera): Cobre Cinzelado, Barras de Cobre, Bloco de Cobre, Lâmpada de Cobre, Corrente de Cobre, Baú de Cobre, Porta de Cobre, Estátua de Golem de Cobre, Grade de Cobre, Lampião de Cobre, Alçapão de Cobre, Cobre Lapidado, Laje de Cobre Lapidado, Escadas de Cobre Lapidado, Para-Raios.

**Uso e trabalho** (36): Bigorna, Barril, Sinalizador, Colmeia, Colmeia Artificial, Sino, Alto-Forno, Estante, Suporte de Poções, Fogueira, Bancada de Cartografia, Caldeirão, Baú, Bigorna Rachada, Estante Cinzelada, Composteira, Bancada de Trabalho, Bigorna Danificada, Mesa de Encantamentos, Baú de Ender, Bancada de Arco e Flecha, Fornalha, Rebolo, Jukebox, Escada, Atril, Magnetita, Tear, Âncora de Renascimento, Andaime, Caixa de Shulker, Bancada de Ferraria, Defumador, Fogueira das Almas, Cortador de Pedras, Cama de Palha.

**Madeira: outros** (20): Folhas de Azaleia, Bloco de Bambu, Mosaico de Bambu (laje, escadas), Hifas Carmesim, Caule Carmesim, Folhas de Azaleia Florida, Propágulo de Mangue, Raízes de Mangue, Raízes Barrentas de Mangue, Folhas de Álamo Laranjas, Laje de Carvalho Petrificado, Folhas de Álamo Vermelhas, Bloco de Bambu Descascado, Hifas Carmesim Descascadas, Caule Carmesim Descascado, Hifas Distorcidas Descascadas, Caule Distorcido Descascado, Hifas Distorcidas, Caule Distorcido, Folhas de Álamo Amarelas.

**Minério e metal** (41): Bloco de Ametista, Agregado de Ametista, Detritos Ancestrais, Drusa de Ametista, Bloco de Carvão, Minério de Carvão, Minério de Cobre, Minério de Carvão de Ardosiabissal, Minério de Cobre de Ardosiabissal, Minério de Diamante de Ardosiabissal, Minério de Esmeralda de Ardosiabissal, Minério de Ouro de Ardosiabissal, Minério de Ferro de Ardosiabissal, Minério de Lápis-Lazúli de Ardosiabissal, Minério de Redstone de Ardosiabissal, Bloco de Diamante, Minério de Diamante, Bloco de Esmeralda, Minério de Esmeralda, Pedra-Negra Dourada, Bloco de Ouro, Minério de Ouro, Barras de Ferro, Bloco de Ferro, Corrente de Ferro, Porta de Ferro, Minério de Ferro, Alçapão de Ferro, Bloco de Lápis-Lazúli, Minério de Lápis-Lazúli, Cristal de Ametista Grande, Cristal de Ametista Médio, Minério de Ouro do Nether, Minério de Quartzo do Nether, Bloco de Netherita, Bloco de Cobre Bruto, Bloco de Ouro Bruto, Bloco de Ferro Bruto, Bloco de Redstone, Minério de Redstone, Cristal de Ametista Pequeno.

**Pedra, tijolo e corte** (93): Andesito (laje, escadas, muro), Basalto, Pedra-Negra (laje, escadas, muro), Tijolos (laje, escadas, muro), Calcita (laje, escadas, muro), Pilar de Calcita, Cinábrio Cinzelado, Ardosiabissal Cinzelada, Tijolos do Nether Cinzelados, Gelo Compactado Cinzelado, Pedra-Negra Polida Cinzelada, Bloco de Quartzo Cinzelado, Arenito Vermelho Cinzelado, Tijolos de Resina Cinzelados, Arenito Cinzelado, Folhelho das Almas Cinzelado, Tijolos de Pedra Cinzelados, Enxofre Cinzelado, Tufo Cinzelado, Tijolos de Tufo Cinzelados, Cinábrio (laje, escadas, muro), Tijolos de Cinábrio (laje, escadas, muro), Pedregulho de Ardosiabissal (laje, escadas, muro), Pedregulho (laje, escadas, muro), Tijolos de Ardosiabissal Rachados, Ladrilhos de Ardosiabissal Rachados, Tijolos do Nether Rachados, Tijolos de Pedra-Negra Polida Rachados, Tijolos de Pedra Rachados, Arenito Vermelho Lapidado (laje), Arenito Lapidado (laje), Prismarinho Escuro (laje, escadas), Ardosiabissal, Tijolos de Ardosiabissal (laje, escadas, muro), Ladrilhos de Ardosiabissal (laje, escadas, muro), Diorito (laje, escadas, muro), Tijolos de Pedra do End (laje, escadas, muro), Granito (laje, escadas, muro), Tijolos de Pedra Cinzelados Infestados, Pedregulho Infestado, Tijolos de Pedra Rachados Infestados, Ardosiabissal Infestada, Tijolos de Pedra Musgosos Infestados, Pedra Infestada, Tijolos de Pedra Infestados, Pedregulho Musgoso (laje, escadas, muro), Tijolos de Pedra Musgosos (laje, escadas, muro), Tijolos de Barro (laje, escadas, muro), Cerca de Tijolos do Nether, Tijolos do Nether (laje, escadas, muro), Tijolos de Gelo Compactado (laje, escadas, muro), Barro Compactado, Andesito Polido (laje, escadas), Basalto Polido, Pedra-Negra Polida (laje, escadas, muro), Tijolos de Pedra-Negra Polida (laje, escadas, muro), Botão de Pedra-Negra Polida, Placa de Pressão de Pedra-Negra Polida, Calcita Polida (laje, escadas, muro), Tijolos de Calcita Polida (laje, escadas, muro), Cinábrio Polido (laje, escadas, muro), Ardosiabissal Polida (laje, escadas, muro), Diorito Polido (laje, escadas), Granito Polido (laje, escadas), Enxofre Polido (laje, escadas, muro), Tufo Polido (laje, escadas, muro), Prismarinho (laje, escadas, muro), Tijolos de Prismarinho (laje, escadas), Bloco de Purpur (laje, escadas), Pilar de Purpur, Bloco de Quartzo (laje, escadas), Tijolos de Quartzo, Pilar de Quartzo, Tijolos Vermelhos do Nether (laje, escadas, muro), Arenito Vermelho (laje, escadas, muro), Ardosiabissal Reforçada, Tijolos de Resina (laje, escadas, muro), Arenito (laje, escadas, muro), Basalto Liso, Bloco de Quartzo Liso (laje, escadas), Arenito Vermelho Liso (laje, escadas), Arenito Liso (laje, escadas), Pedra Lisa (laje), Tijolos de Neve (laje, escadas, muro), Pedra (laje, escadas), Tijolos de Pedra (laje, escadas, muro), Botão de Pedra, Placa de Pressão de Pedra, Enxofre (laje, escadas, muro), Tijolos de Enxofre (laje, escadas, muro), Terracota, Tufo (laje, escadas, muro), Tijolos de Tufo (laje, escadas, muro).

**Terreno** (46): Rocha Matriz, Gelo Azul, Bloco de Ossos, Gelo Quebradiço, Argila, Terra Infértil, Teia de Aranha, Nicélio Carmesim, Obsidiana Chorona, Terra, Caminho de Terra, Bloco de Espeleotema, Pedra do End, Terra Arada, Pedra-Luminosa, Bloco de Grama, Cascalho, Gelo, Cristal de Gelo, Pingente de Gelo, Bloco de Magma, Bloco de Musgo, Tapete de Musgo, Barro, Micélio, Netherrack, Obsidiana, Gelo Compactado, Bloco de Musgo Pálido, Tapete de Musgo Pálido, Podzol, Espeleotema Pontiagudo, Enxofre Potente, Areia Vermelha, Terra Enraizada, Areia, Sculk, Veio de Sculk, Neve, Bloco de Neve, Areia das Almas, Terra das Almas, Espeleotema de Enxofre, Cascalho Suspeito, Areia Suspeita, Nicélio Distorcido.

**Plantas, flores e cogumelos** (76): Flor-de-Alho, Azaleia, Pequena-Azul, Bambu, Plantaforma Grande, Orquídea-Azul, Cogumelo Marrom, Bloco de Cogumelo Marrom, Arbusto, Cacto, Flor-de-Cacto, Abóbora Esculpida, Flor-do-Coro, Planta-do-Coro, Olhoquídea Fechada, Centáurea, Fungo Carmesim, Raízes Carmesim, Dente-de-Leão, Arbusto Morto, Samambaia, Arbusto-Vaga-Lume, Azaleia Florida, Líquen Brilhante, Dente-de-Leão Dourado, Raízes Suspensas, Fardo de Feno, Samambaia Grande, Serrapilheira, Lilás, Lírio-do-Vale, Nenúfar, Melancia, Caule de Cogumelo, Brotos do Nether, Fungo do Nether, Bloco de Fungos do Nether, Anfibrilho Ocre, Olhoquídea Aberta, Tulipa Laranja, Margarida, Musgo Pálido Suspenso, Anfibrilho Perolado, Peônia, Pétalas Rosas, Tulipa Rosa, Planta-Jarro, Papoula, Abóbora, Cogumelo Vermelho, Bloco de Cogumelo Vermelho, Arbusto Vermelho, Tulipa Vermelha, Roseira, Políporo, Grama Seca Baixa, Grama Baixa, Cogubrilho, Plantaforma Pequena, Flor-de-Esporos, Cana-de-Açúcar, Girassol, Grama Seca Alta, Grama Alta, Plantocha, Trepadeiras-Retorcidas, Anfibrilho Verdejante, Trepadeiras, Fungo Distorcido, Raízes Distorcidas, Bloco de Fungos Distorcidos, Trepadeiras-Choronas, Plantio de Trigo, Tulipa Branca, Flores-Selvagens, Rosa-do-Wither.

**Mar** (40): Coral-de-Cérebro, Bloco de Coral-de-Cérebro, Gorgônia-de-Cérebro, Coral-de-Bolha, Bloco de Coral-de-Bolha, Gorgônia-de-Bolha, Conduto, Coral-de-Cérebro Morto, Bloco de Coral-de-Cérebro Morto, Gorgônia-de-Cérebro Morta, Coral-de-Bolha Morto, Bloco de Coral-de-Bolha Morto, Gorgônia-de-Bolha Morta, Coral-de-Fogo Morto, Bloco de Coral-de-Fogo Morto, Gorgônia-de-Fogo Morta, Coral-de-Chifre Morto, Bloco de Coral-de-Chifre Morto, Gorgônia-de-Chifre Morta, Coral-de-Tubo Morto, Bloco de Coral-de-Tubo Morto, Gorgônia-de-Tubo Morta, Bloco de Algas Secas, Coral-de-Fogo, Bloco de Coral-de-Fogo, Gorgônia-de-Fogo, Ovos de Sapo, Coral-de-Chifre, Bloco de Coral-de-Chifre, Gorgônia-de-Chifre, Alga, Lanterna Marinha, Pepino-do-Mar, Erva-Marinha, Esponja, Coral-de-Tubo, Bloco de Coral-de-Tubo, Gorgônia-de-Tubo, Ovo de Tartaruga, Esponja Úmida.

**Redstone e máquinas** (31): Trilho Ativador, Sensor de Sculk Calibrado, Comparador de Redstone, Bancada Automática, Detector de Luz Solar, Trilho Detector, Ejetor, Liberador, Placa de Pressão de Pesagem Pesada, Bloco de Mel, Bloco de Favo de Mel, Funil, Alavanca, Placa de Pressão de Pesagem Leve, Bloco Musical, Observador, Pistão, Trilho Elétrico, Trilho, Lâmpada de Redstone, Tocha de Redstone, Repetidor de Redstone, Catalisador de Sculk, Sensor de Sculk, Emissor de Sculk, Bloco de Slime, Pistão Grudento, Alvo, TNT, Baú com Armadilha, Gancho de Armadilha.

**Luz e enfeite** (25): Bolo, Vela, Tocha de Cobre, Cabeça de Creeper, Vaso Decorado, Cabeça do Dragão, Vara do End, Vaso de Flor, Vidro, Vidraça, Moldura de Item Brilhante, Moldura de Item, Abóbora de Halloween, Lampião, Cabeça de Piglin, Cabeça de Jogador, Bloco de Resina, Agregado de Resina, Crânio de Esqueleto, Lampião das Almas, Tocha das Almas, Vidro Fosco, Tocha, Crânio de Esqueleto-Wither, Cabeça de Zumbi.

**Especiais** (9): Coração de Rangente, Ovo do Dragão, Ghast Seco, Moldura do Portal do End, Núcleo Pesado, Ovo de Farejador, Gerador de Criaturas, Gerador do Desafio, Cofre.

**Só para operador** (10): Barreira, Bloco de Comando em Cadeia, Bloco de Comando, Bloco-Quebra-Cabeça, Luz, Bloco de Comando em Repetição, Gerador de Estruturas, Vazio Estrutural, Bloco de Teste, Bloco de Instância de Teste.

**Blocos que não são itens** (157): 13 placas suspensas de parede, 13 placas de parede, 17 bolos com vela, 16 estandartes de parede, 10 gorgônias de parede, 4 tochas de parede, 7 cabeças de parede, 39 plantas em Vaso de Flor; e Caule de Melancia Unido, Caule de Abóbora Unido, Muda de Bambu, Beterrabas, Caule de Plantaforma Grande, Coluna de Bolhas, Cenouras, Ar de Caverna, Trepadeiras-das-Cavernas, Planta de Trepadeiras-das-Cavernas, Cacau, Passagem do End, Portal do End, Fogo, Gelo Fosco, Talo de Alga, Lava, Caldeirão de Lava, Caule de Melancia, Pistão em Movimento, Portal do Nether, Cabeça de Pistão, Plantio de Planta-Jarro, Batatas, Neve em Pó, Caldeirão de Neve em Pó, Caule de Abóbora, Cabo de Redstone, Fogo das Almas, Arbusto de Bagas Doces, Erva-Marinha Alta, Plantio de Plantocha, Fio de Armadilha, Planta de Trepadeiras-Retorcidas, Ar do Vazio, Água, Caldeirão de Água, Planta de Trepadeiras-Choronas.

### A.2 Itens que não são blocos

**Ferramentas e armas em 7 materiais** (madeira, pedra, cobre, ferro, ouro, diamante, netherita; 42): machado, picareta, pá, enxada, espada e lança.

**Armaduras** (29): capacete, peitoral, calças e botas de couro, cobre, cota de malha, ferro, ouro, diamante e netherita, mais o Casco de Tartaruga. **De bicho** (12): Armadura de Cobre para Cavalo, Armadura de Cobre para Náutilo, Armadura de Diamante para Cavalo, Armadura de Diamante para Náutilo, Armadura de Ouro para Cavalo, Armadura de Ouro para Náutilo, Armadura de Ferro para Cavalo, Armadura de Ferro para Náutilo, Armadura de Couro para Cavalo, Armadura de Netherita para Cavalo, Armadura de Netherita para Náutilo, Armadura para Lobo.

**De mão** (46): Suporte de Armaduras, Ovo Azul, Arco, Ovo Marrom, Pincel, Trouxa, Vara com Cenoura, Relógio, Bússola, Besta, Graveto de Depuração, Ovo, Élitros, Livro Encantado, Cristal do End, Olho de Ender, Pérola de Ender, Bola de Fogo, Fogo de Artifício, Estrela de Fogo de Artifício, Vara de Pesca, Pederneira, Chifre de Cabra, Bola de Gelo, Enciclopédia, Laço, Maça, Etiqueta, Chave Sombria do Desafio, Quadro, Bússola de Retomada, Sela, Tesoura, Escudo, Bola de Neve, Luneta, Totem da Imortalidade, Chave do Desafio, Tridente, Vara com Fungo Distorcido, Projétil de Vento, Livro e Pena, Livro Escrito, Flecha, Flecha Espectral, Flecha com Efeito.

**Comida** (40): Maçã, Batata Assada, Bife Cru, Beterraba, Sopa de Beterraba, Pão, Cenoura, Frango Cru, Fruta-do-Coro, Bacalhau Cru, Bife, Frango Assado, Bacalhau Assado, Carne de Carneiro Assada, Costeleta de Porco Assada, Coelho Assado, Salmão Assado, Biscoito, Algas Secas, Maçã Dourada Encantada, Bagas Brilhantes, Maçã Dourada, Cenoura Dourada, Frasco de Mel, Fatia de Melancia, Ensopado de Cogumelos, Carne de Carneiro Crua, Batata Venenosa, Costeleta de Porco Crua, Batata, Baiacu, Torta de Abóbora, Coelho Cru, Ensopado de Coelho, Carne Podre, Salmão Cru, Olho de Aranha, Ensopado Suspeito, Bagas Doces, Peixe Tropical. Também se comem bolo, poções e leite.

**Sementes** (7): Sementes de Beterraba, Grãos de Cacau, Sementes de Melancia, Vagem de Planta-Jarro, Sementes de Abóbora, Sementes de Plantocha, Sementes de Trigo. **Frascos** (6): Frasco d'Encantamento, Frasco de Vidro, Poção Prolongada, Frasco Sombrio, Poção, Poção Arremessável.

**Baldes** (12): Balde com Axolote, Balde, Balde com Bacalhau, Balde de Lava, Balde de Leite, Balde de Neve em Pó, Balde com Baiacu, Balde com Salmão, Balde com Cubo de Enxofre, Balde com Girino, Balde com Peixe Tropical, Balde de Água.

**Transporte** (28): Bote de Acácia, Bote de Acácia com Baú, Jangada de Bambu com Baú, Jangada de Bambu, Bote de Bétula, Bote de Bétula com Baú, Bote de Cerejeira, Bote de Cerejeira com Baú, Bote de Carvalho Escuro, Bote de Carvalho Escuro com Baú, Bote da Selva, Bote da Selva com Baú, Bote de Mangue, Bote de Mangue com Baú, Bote de Carvalho, Bote de Carvalho com Baú, Bote de Carvalho Pálido, Bote de Carvalho Pálido com Baú, Bote de Álamo, Bote de Álamo com Baú, Bote de Abeto, Bote de Abeto com Baú; Carrinho de Mina com Baú, Carrinho de Mina com Bloco de Comando, Carrinho de Mina com Fornalha, Carrinho de Mina com Funil, Carrinho de Mina, Carrinho de Mina com TNT.

**Em cada uma das 16 cores**: corante, trouxa, almofada e arreio.

**Mapas** (18): Mapa de Acampamento Abandonado, Mapa de Cidade Ancestral Subterrânea, Mapa de Mina Abandonada Subterrânea, Mapa de Tesouro Enterrado, Mapa de Câmara do Desafio Subterrânea, Mapa de Pirâmide do Deserto, Mapa de Vila do Deserto, Mapa, Mapa de Pirâmide da Selva, Mapa em Branco, Mapa de Monumento do Oceano, Mapa de Vila da Planície, Mapa de Vila da Savana, Mapa de Vila Nevada, Mapa de Cabana do Pântano, Mapa de Vila da Taiga, Mapa de Ruínas Oceânicas Quentes, Mapa de Mansão da Floresta.

**Colecionáveis:** 23 discos (11.15), 23 óstracos (11.10), 19 Moldes de Ferraria (11.14) e 10 Figuras para Estandarte (11.13).

**Ingredientes** (62): Fragmento de Ametista, Escama de Tatu, Pó de Blaze, Vara de Blaze, Osso, Farinha de Osso, Livro, Tigela, Vara de Vórtice, Tijolo, Carvão Vegetal, Bola de Argila, Carvão, Lingote de Cobre, Pepita de Cobre, Diamante, Fragmento de Disco, Bafo do Dragão, Fragmento de Eco, Esmeralda, Pena, Olho de Aranha Fermentado, Sílex, Lágrima de Ghast, Fatia de Melancia Reluzente, Bolsa de Tinta Brilhante, Pó de Pedra-Luminosa, Lingote de Ouro, Pepita de Ouro, Pólvora, Coração do Mar, Favo de Mel, Bolsa de Tinta, Lingote de Ferro, Pepita de Ferro, Lápis-Lazúli, Couro, Creme de Magma, Concha de Náutilo, Tijolo do Nether, Estrela do Nether, Lingote de Netherita, Fragmentos de Netherita, Papel, Membrana de Espectro, Fruta-do-Coro Cozida, Cristais de Prismarinho, Fragmento de Prismarinho, Quartzo do Nether, Pé de Coelho, Pele de Coelho, Cobre Bruto, Ouro Bruto, Ferro Bruto, Pó de Redstone, Tijolo de Resina, Casco de Shulker, Bola de Slime, Graveto, Linha, Açúcar, Escama de Tartaruga.

**Ovos Geradores** (89), um por criatura: Abelha, Afogado, Aldeão, Aldeão Zumbi, Aranha, Aranha-das-Cavernas, Axolote, Bacalhau, Baiacu, Blaze, Bruxa, Burro, Cabra, Camelo, Camelo-Cascoso, Cascoso, Cavalo, Cavalo-Esqueleto, Cavalo-Zumbi, Coelho, Creeper, Cubo de Enxofre, Cubo de Magma, Devastador, Dragão de Ender, Enderman, Endermite, Errante, Espectro, Esqueleto, Esqueleto-Wither, Farejador, Galinha, Gato, Ghast, Ghast Feliz, Girino, Golem de Cobre, Golem de Ferro, Golem de Neve, Golfinho, Guardião, Guardião-Mestre, Gélido, Hoglin, Invocador, Jaguatirica, Lhama, Lhama de Mercador, Lobo, Lula, Lula-Brilhante, Marchador, Mercador Ambulante, Mooshroom, Morcego, Mula, Náutilo, Náutilo-Zumbi, Obsessor, Ovelha, Panda, Pantanoso, Papagaio, Peixe Tropical, Piglin, Piglin Bárbaro, Piglin-Zumbificado, Porco, Rangente, Raposa, Ressecado, Salmão, Sapo, Saqueador, Sentinela, Sereno, Shulker, Slime, Tartaruga, Tatu, Traça, Urso-Polar, Vaca, Vindicador, Vórtice, Wither, Zoglin, Zumbi.
