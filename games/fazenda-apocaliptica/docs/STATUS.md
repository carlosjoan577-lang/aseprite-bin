# STATUS — Fazenda Apocalíptica

**Marco atual:** V001.3 — Sobrevivência (versão 0.1.3). **Estado:** implementada; validada nos testes automatizados (headless) e no render por software; validação manual com GPU/mouse/gamepad reais pendente.
V001.1 e V001.2 permanecem validadas (todos os seus testes continuam passando).
**Próximo passo exato:** aguardar aprovação do relatório da V001.3 e iniciar V001.4 (construção e energia): colocação simples com validação, gerador, combustível, cabos/rede mínima e lâmpadas. As Tábuas e a Sucata já existem como materiais.

## Concluído na V001.3 (e como foi verificado)
| Item | Verificação |
|---|---|
| Inventário: adicionar com sobra, remover tudo-ou-nada, mover/juntar/trocar, dividir, snapshot, argumentos inválidos | 8 testes de unidade |
| Fabricação atômica: sucesso, ingredientes faltando, saídas que não cabem (reverte), bancada exigida, receitas reais coerentes | 3 testes de unidade |
| Vitais: fome por tempo simulado (tick grande = muitos pequenos), fome zerada machuca com valor exato, regeneração condicionada, sinais de estado uma vez só, morte uma vez e reviver, fôlego (drenar, esgotar, travar, recuperar), custo de pulo, consumir com limite | 10 testes de unidade |
| Canteiro: dados válidos, crescimento só com umidade, ticks picados = tick grande, sem crescimento sem planta, deltas inválidos, ida e volta de estado e rejeição de dados ruins | 5 testes de unidade |
| Jogo real: inventário/vitais no jogador, mundo contém tudo para o ciclo, fome e comer pela API do jogador, sprint cai para caminhada ao esgotar, pulo exige fôlego | 5 testes de integração |
| Horta completa pelo raio da câmera: enxada, semente, regador, crescimento, rega de novo, colheita (3 milhos + 1 semente), canteiro pronto para replantar | `garden_loop_end_to_end_through_the_interactor` |
| Inventário cheio bloqueia coleta e colheita sem perder nada; coleta parcial deixa o resto no mundo | 2 testes |
| Menu de inventário pelos botões reais: Tab abre e pausa, dividir, mover, usar (recusa com fome cheia), fabricar, Esc fecha só o inventário | `inventory_menu_move_split_use_and_craft` |
| Morte: volta ao início com 50% de saúde e fome, mantendo o inventário | `death_respawns_with_half_vitals_and_keeps_inventory` |
| Render: barras de vitais, avisos, canteiro nas 3 fases, "Crescendo (fase 1 de 3)", "Colher Milho", menu de inventário com seleção e detalhes | 200 quadros sob Xvfb+llvmpipe inspecionados |

Resultado total: `RESULT tests=71 checks=405 failed=0`, exit code 0.

## Comandos de teste
```bash
godot --headless --path games/fazenda-apocaliptica --import
godot --headless --path games/fazenda-apocaliptica -s res://tests/run_tests.gd ; echo $?
xvfb-run -a godot --path games/fazenda-apocaliptica --rendering-driver opengl3 --resolution 1280x720 --write-movie out/f.png --fixed-fps 30 --quit-after 200 -s res://tests/visual/tour_survival.gd
(cd games/fazenda-apocaliptica/tools && python3 gen_data.py .. && python3 gen_farm.py ../scenes/world/farm.tscn)   # regenera dados e mundo
```

## Problemas conhecidos / não verificado
1. Sem GPU: nenhuma medida de desempenho. Entrada real (mouse, teclado, gamepad) e navegação do menu por gamepad/teclado não testadas (a UI foi acionada pelos sinais dos botões).
2. Todos os números de balanceamento são provisórios: fome (~42 min simulados de 100 a 0), fôlego, crescimento do milho (135 s de umidade, 2 regas), dano por fome. `GameClock.time_scale` é 1, ou seja, uma partida inteira de fome ainda é lenta de testar à mão.
3. Regador sempre cheio e sem poço; sem nutrientes, sem murchar, sem estações (V003). Só uma cultura.
4. Peso existe nos dados mas não limita a carga. Não há soltar item no mundo nem descarte. O inventário pausa o jogo.
5. Receitas sem bancada (V001.4 traz as estações). Morte é provisória (D-018).
6. Sem registro id→item (necessário no save da V001.6). Textos de itens e do jogo são provisórios. Menu sem navegação por gamepad e sem ícones de item.
7. Mundo e arte continuam placeholder; milho é um cone. Problemas anteriores (sombra escura do celeiro, sem realce de interagível, avanço de ~12 cm ao subir degrau, terreno plano) seguem abertos.
8. Android sem SDK; Xbox 360 sem caminho técnico (`PLATFORMS.md`).

## Pendente fora da V001.3 (preservado no roadmap)
Tudo de V001.4 em diante; nenhum sistema futuro foi simulado.
