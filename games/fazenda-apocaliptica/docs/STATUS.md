# STATUS — Fazenda Apocalíptica

**Marco atual:** V001.4 — Construção e energia (versão 0.1.4). **Estado:** implementada; validada nos testes automatizados (headless) e no render por software; validação manual com GPU/mouse/gamepad reais pendente.
V001.1 a V001.3 permanecem validadas (todos os seus testes continuam passando).
**Próximo passo exato:** aguardar aprovação do relatório da V001.4 e iniciar V001.5 (horror): ciclo dia/noite, uma criatura, percepção simples (luz/som/visão), evento noturno e defesa básica. A rede elétrica e a luz já existem para dar peso à noite.

## Concluído na V001.4 (e como foi verificado)
| Item | Verificação |
|---|---|
| Rede elétrica pura: alimentação, sem cabo, fonte parada, consumidor desligado, interruptor aberto/fechado, sobrecarga e recuperação, duas fontes, redes independentes, regras de cabo (próprio ponto, duplicado, laço, limite de cabos, ponto inexistente), remoção, determinismo | 10 testes de unidade |
| Catálogo de peças coerente (cena, tamanho, custo, raiz `PlacedStructure`) | `catalog_is_consistent` |
| Colocação: consome materiais, ids únicos, motivos exatos (faltam materiais, longe demais, fora da área, sobreposição, em cima do jogador, posição inválida), falha não custa nada, rotação muda a pegada | 3 testes |
| Remoção com reembolso, recusa quando o reembolso não cabe, remover duas vezes | 2 testes |
| Cadeia gerador -> interruptor -> lâmpada: sem combustível não liga, interruptor corta, gerador parado apaga (sem luz "fantasma") | `power_chain_generator_switch_lamp_with_fuel` |
| Combustível: queima exata (taxa x tempo com 25 W), tick enorme esvazia o tanque, gerador para e a lâmpada apaga | `fuel_burn_is_exact_and_dry_generator_blacks_out` |
| Sobrecarga (125 W em 100 W) apaga todas; remover uma lâmpada restaura | `overload_blacks_out_and_removing_a_lamp_restores` |
| Cabos: custo, reembolso ao desligar, laço recusado, comprimento máximo, sem material; remover dispositivo derruba e reembolsa os cabos | 2 testes |
| Interações do gerador/interruptor (ligar, abastecer 2 galões, tanque cheio recusa e mantém o galão) | `interaction_handles_toggle_refuel_and_switch` |
| Salvar/restaurar: estado do gerador, cabos e luz voltam; peça desconhecida, ciclo, versão e posição não finita são recusados sem tocar no mundo | `save_and_restore_roundtrip_and_rejection` |
| Modo construção por input real: B, prévia válida, R, clique esquerdo coloca, segundo clique empilha, F/Q com volta ao início, clique direito sai | `build_mode_by_real_input_preview_and_confirm` |
| Ferramentas Cabo e Remover pelo raio da câmera | `cable_and_remove_tools_through_the_controller` |
| Render: prévia verde, gerador, cabos até as lâmpadas, chão iluminado quando a rede liga, mensagens do HUD | 140 quadros sob Xvfb+llvmpipe inspecionados |

Resultado total (duas execuções seguidas): `RESULT tests=95 checks=615 failed=0`, exit code 0.

## Comandos de teste
```bash
godot --headless --path games/fazenda-apocaliptica --import
godot --headless --path games/fazenda-apocaliptica -s res://tests/run_tests.gd ; echo $?
xvfb-run -a godot --path games/fazenda-apocaliptica --rendering-driver opengl3 --resolution 1280x720 --write-movie out/f.png --fixed-fps 30 --quit-after 140 -s res://tests/visual/tour_build.gd
(cd games/fazenda-apocaliptica/tools && python3 gen_data.py .. && python3 gen_build.py .. && python3 gen_farm.py ../scenes/world/farm.tscn)   # regenera dados, peças e mundo
```

## Problemas conhecidos / não verificado
1. Sem GPU: nenhum desempenho medido (luzes dinâmicas sem sombra nas lâmpadas; o limite de luzes por objeto do Compatibility não foi estressado). Entrada real (mouse, teclado, gamepad) não testada; a prévia e os cliques foram acionados por ações sintéticas.
2. Construção só no chão plano ou topo de peças (normal >= 0,9); sem encaixe magnético entre peças, sem paredes em ângulo, sem porta/janela como peça, sem reparo ou durabilidade (V004).
3. Rede: sobrecarga desarma sem reset manual (volta ao tirar carga); sem bateria, sem painel de energia, só uma fonte de combustível (V005). Cabos são retas sem queda e podem atravessar objetos.
4. Itens de construção (tábuas, sucata) têm quantidades de mapa provisórias; custos e números de energia são placeholders de balanceamento.
5. Sem som, sem animação, sem arte: geradores e lâmpadas são primitivas; o gerador ligado fica vermelho vivo só para leitura.
6. Estruturas e rede ainda não são gravadas em disco (só `serialize/restore` em memória, V001.6). Pendências anteriores (inventário sem navegação por gamepad, sombra escura do celeiro, terreno plano, sem realce de interagível) seguem abertas.
7. Android sem SDK; Xbox 360 sem caminho técnico (`PLATFORMS.md`).

## Pendente fora da V001.4 (preservado no roadmap)
Tudo de V001.5 em diante; nenhum sistema futuro foi simulado.
