# STATUS — Fazenda Apocalíptica

**Marco atual:** V001.2 — Mundo e interação (versão 0.1.2). **Estado:** implementada; validada nos testes automatizados (headless) e no render por software; validação manual com GPU/mouse/gamepad reais pendente.
**V001.1** permanece validada (os 22 testes originais continuam passando).
**Próximo passo exato:** aguardar aprovação do relatório da V001.2 e iniciar V001.3 (sobrevivência básica): inventário real (substitui `Player.carried`), saúde, resistência, alimento, uma cultura e crafting simples.

## Concluído na V001.2 (e como foi verificado)
| Item | Verificação |
|---|---|
| Contrato de interação (distância, estado, ator nulo) | testes `contract_rejects_missing_actor_and_distance`, `focus_prompt_and_open_by_action` |
| Foco por raio, prompt, perda de foco ao olhar para longe ou com input desligado | `focus_clears_when_looking_away_and_input_disabled` |
| Porta: abre pela ação real, bloqueia fechada, permite passar aberta, não fecha em cima do jogador, trancada recusa e destranca | 4 testes |
| Portão duplo do celeiro, folhas independentes | `barn_double_doors_open_independently` |
| Coleta: item vai ao bolso, nó some, sem coleta dupla, ator sem `receive_item` recusado, pilha de 2 | 3 testes |
| Inspecionáveis devolvem texto | `inspectable_returns_text` |
| IDs únicos para todos os interagíveis, marcadores e floresta presentes | `farm_world_structure_and_unique_ids` |
| Degraus: escada de 6 degraus de 0,18 m é subida; 0,9 m continua bloqueando; `step_height=0` desliga | 3 testes de movimento |
| Render: caminhada pela alameda, prompt "Abrir porta", porta aberta, interior, celeiro, "Coletar Lenha", aviso "Coletado: Lenha", floresta | 430 quadros sob Xvfb+llvmpipe inspecionados |

Resultado total: `RESULT tests=37 checks=202 failed=0`, exit code 0. A linha `ConfigFile parse error` na saída é esperada (teste de arquivo corrompido).

## Comandos de teste
```bash
godot --headless --path games/fazenda-apocaliptica --import
godot --headless --path games/fazenda-apocaliptica -s res://tests/run_tests.gd ; echo $?
xvfb-run -a godot --path games/fazenda-apocaliptica --rendering-driver opengl3 --resolution 1280x720 --write-movie out/f.png --fixed-fps 30 --quit-after 430 -s res://tests/visual/tour_farm.gd
(cd games/fazenda-apocaliptica/tools && python3 gen_farm.py ../scenes/world/farm.tscn)   # regenera o mundo
```

## Problemas conhecidos / não verificado
1. Sem GPU: nenhuma medida de desempenho; ≈330 nós de árvore/colisão individuais e 600+ nós no mundo ainda não foram medidos em hardware real. Forward+/Mobile não testados.
2. Entrada real (mouse, gamepad, foco de janela) não testada. A interação foi testada com `InputEventAction` sintético, não com o teclado físico.
3. Só Linux. Android sem SDK; Xbox 360 sem caminho técnico (`PLATFORMS.md`).
4. Arte: tudo placeholder (grade + cores), sem folhas de referência. Iluminação do entardecer deixa o lado sombreado do celeiro muito escuro (coletável de lenha mal visível na sombra). Realce de objeto interagível ainda não existe, só o texto do prompt.
5. Subir degrau avança até ~12 cm de uma vez e a câmera não é suavizada (D-013).
6. Terreno plano (D-015); sem cerca, campo de cultivo, poço ou veículo ainda.
7. Textos de `Inspectable` são provisórios e não são a narrativa do jogo.
8. `Player.carried` é um dicionário temporário até o inventário da V001.3.

## Pendente fora da V001.2 (preservado no roadmap)
Tudo de V001.3 em diante; nenhum sistema futuro foi simulado.
