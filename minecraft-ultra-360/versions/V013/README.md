> **V013 em andamento.** Pronto: voo no criativo, leitura e desenho dos mobs novos (ainda fora do jogo) e a correção das skins (`docs/V013_SKINS.md`). O texto abaixo ainda descreve a base V012.

# V013 — menus, skins, água, partículas e blocos da 26.4.1
XEX: `out/ultra360_v013.xex`, SHA-256 `5694537c811b45204ca0727dd5b5bc68ff1eb28ab38932831803971aedeb61aa`. Ao lado dele vão `ultra360_texturas.bin` (formato UTX5; os da V011 não servem), `ultra360_menus.bin`, `ultra360_sons.bin`, `ultra360_musica_00.bin` a `_11.bin` e a pasta `Skins`. Tudo fora o XEX é opcional: sem os menus não há abertura e a interface é a comum; sem os sons o jogo roda mudo.

A V011 rodou no Xbox 360 (relato e fotos do dono do projeto, sem registro).

## Relatado no Xbox 360 com a V011 e o que mudou
| Problema na V011 | V013 |
|---|---|
| Partículas eram quadrados lisos | Desenhos, tamanhos e movimentos do Java: fumaça, chama, corações, crítico, explosão, gotas, folhas e pedaços do próprio bloco |
| Água e lava estranhas ao escorrer | Altura por canto, direção da corrente e lados como no Java |
| Sem neblina debaixo da água, vazio branco | Neblina com a cor do bioma, que clareia aos poucos; o fundo da tela segue a mesma cor |
| Superfície da água diferente | Transparente, com o fundo à vista e a cor passando de um bioma ao outro |
| Carvalho na savana | Está certo: nos dados da 26.4.1 a savana tem 80% de acácias e o resto de carvalhos |

## Novo
- Abertura com as telas enviadas (Microsoft, ESRB, Mojang e Xbox), logotipo e botões novos. As telas ficam em `ultra360_menus.bin`; a lista está em `tools/pacote_menus.py`.
- Página de skins: abas "Skins da galeria" e "Skins de DLC", rosto e nome de cada arquivo, boneco sobre o cenário do menu e nome do perfil do Xbox.
- Skins em PNG ou BMP (64x64, 64x32, 128 e 256) e em pacotes PCK. A busca passa por HD, pendrives e memórias, até 6 pastas de profundidade e 4 ms por quadro, só nos menus. A escolhida fica guardada em `ultra360_skin.bin`.
- Corpo no formato atual: braço e perna esquerdos próprios, segunda camada e braços finos.
- 116 blocos da 26.4.1: mangue, choupo, bambu, resina, cinábrio, enxofre, calcita polida, corais, luzes de sapo, flores e os cortes deles, com receitas para a maioria.
- Rachaduras do bloco escurecem a textura, como no Java, em vez de cobri-la de cinza.

## Limitações
- Os blocos novos não aparecem no mundo gerado: só no criativo e por receita.
- PNG entrelaçado não é lido. JPG não serve para skin, porque não guarda transparência.
- A leitura de pacotes PCK foi testada com arquivos montados aqui; nenhum pacote de skins oficial estava disponível.
- O nome do perfil e a busca em pendrive e HD só podem ser confirmados no console: o Xenia usado não tinha perfil.
- Vidro e gelo atrás da água não aparecem vistos de fora.
- A mesma semente não dá o mapa do Minecraft. Sem aldeias, Nether, mods ou carrinhos.

## Estado
HOST_TESTED, POWERPC_BUILD_TESTED, XENIA_TESTED (ver `results/`). **Console: NÃO TESTADO.**
