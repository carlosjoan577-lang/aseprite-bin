# Registro de assets e licenças

Todos os assets desta versão são **placeholders** originais, sem origem externa.

| Arquivo | Descrição | Origem / licença | Estado |
|---|---|---|---|
| `assets/textures/placeholder_grid.png` | Grade 64x64 (1 tile = 1 m, UV triplanar de mundo), serve para ler a escala | Gerada por `tools/gen_placeholder_texture.py` (obra própria, uso livre no projeto) | placeholder |
| `icon.svg` | Ícone provisório | Obra própria | placeholder |
| `scenes/world/test_area.tscn` | Geometria de teste (caixas, rampas, postes), gerada por `tools/gen_test_area.py` | Obra própria | placeholder |
| `docs/design/04_DIRECAO_ARTISTICA/referencias/direcao_artistica_geral.png` | Prancha conceitual fornecida com o pacote | Fornecida pelo responsável do projeto; **referência de direção, não asset de jogo** | referência |

Regra da bíblia visual: arte conceitual não vira textura final. Antes de qualquer conjunto importante de modelos, criar as folhas de referência específicas (ambiente, personagem, criatura, kit modular, props, UI, iluminação).

## V001.2 (todos placeholders, obra própria)
| Arquivo | Descrição |
|---|---|
| `scenes/world/farm.tscn` | Mundo greybox gerado por `tools/gen_farm.py`: caixas com textura de grade, cilindros/cones de 6 lados para árvores |
| `resources/items/{wood_log,stone,scrap_metal}.tres` | Definições mínimas de item (ID e nome) |
| Textos de `Inspectable` (bilhete, caixa de correio, placa) | Texto provisório de teste, **não é narrativa oficial** |

## V001.3 (placeholders, obra própria)
| Arquivo | Descrição |
|---|---|
| `resources/items/*.tres` (10 itens), `resources/recipes/*.tres`, `resources/crops/corn.tres` | Dados de jogo gerados por `tools/gen_data.py`; nomes, descrições e números são provisórios |
| Meshes de itens, canteiros e milho | Primitivas (cilindro, caixa, cone), sem arte |

## V001.4 (placeholders, obra própria)
| Arquivo | Descrição |
|---|---|
| `scenes/building/*.tscn` (5 peças) | Geradas por `tools/gen_build.py`: caixas, cilindros e esferas com a textura de grade; sem arte final |
| `resources/build/*.tres` | Definições de peça e catálogo (custos e tamanhos provisórios) |
| `resources/items/fuel_can.tres` | Galão de combustível |

## V001.5 (placeholders, obra própria)
| Arquivo | Descrição |
|---|---|
| `scenes/creatures/errante.tscn` | Silhueta provisória do Errante: caixas escuras, braços longos, barra de olhos cuja cor mostra o estado. Gerada por `tools/gen_creature.py` |
| `resources/creatures/errante.tres` | Parâmetros da criatura (valores provisórios) |
Arte final das criaturas depende da folha de criatura da bíblia visual (ainda não produzida).
