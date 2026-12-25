# STATUS — Fazenda Apocalíptica

**Marco atual:** V001.6 — Persistência (versão 0.1.6), que fecha a V001 (demo interna). **Estado:** implementada; validada nos testes automatizados (headless) e em vídeo gravado pelo robô; validação manual com GPU/mouse/gamepad reais pendente.
V001.1 a V001.4 permanecem validadas (todos os seus testes seguem passando).
**Próximo passo exato:** aguardar aprovação do relatório da V001.6 e iniciar a V002 (qualidade do ciclo, conforme `ROADMAP.md`): polir o ciclo jogável da V001, balanceamento, feedback, e validação manual em máquina com GPU e entrada real (pendente desde a V001.1).

## Concluído na V001.6 (e como foi verificado)
| Item | Verificação |
|---|---|
| Arquivo de save: ida e volta de tipos e acentos, sem temporário sobrando, nomes de slot (8 inválidos, 4 válidos), 8 formas de corrupção recusadas (lixo, vazio, truncado, não-objeto, magic, versão futura, payload adulterado, checksum adulterado), fallback para `.bak`, `latest_slot` | `test_save_file.gd` (5 testes) |
| Estado completo pelo disco: o estado depois do load é idêntico (JSON canônico) ao de antes do save, com itens, vitais, canteiro plantado, porta aberta, gerador ligado, lâmpada acesa, noite e criatura | `full_roundtrip_through_the_disk` |
| Coletável pego volta ao carregar um save anterior | `collected_pickup_comes_back...` |
| 28 saves inválidos (item inexistente ou com `../`, pilha gigante, fração, saúde negativa/enorme, NaN, posição distante, tempo negativo/infinito, ids desconhecidos, parte inexistente, cabo para o nada, criatura imortal, 20 criaturas, seção ausente ou de tipo errado) são recusados e o mundo fica idêntico | `bad_saves_are_rejected...` |
| API do jogo: slot inválido, nada para carregar, save corrompido usa o backup, sem backup dá erro e não muda nada, não salva morto | `main_save_load_api_errors` |
| Autosave no amanhecer, válido | `autosave_at_dawn` |
| Fluxo do título: Continuar desabilitado sem saves, Novo jogo, voltar ao título, Continuar mostra o save e carrega a posição | `title_flow_continue_and_back` |
| Estabilidade: 25 loads seguidos (estado idêntico, nós estáveis) e 5 dias simulados (uma noite por noite, no máximo 3 criaturas, nenhuma sobra ao meio-dia, nós estáveis) | 2 testes |
| Vídeo: título, configurações, novo jogo, coleta, F5, mudanças, F9 restaura (hora, vida, itens), pausa com Salvar/Carregar, voltar ao título, Continuar | quadros inspecionados |

Resultado total (duas execuções seguidas): `RESULT tests=132 checks=923 failed=0`, exit code 0.

## Problemas conhecidos / não verificado (V001.6)
1. Um slot manual e um automático; sem tela de escolha de slot. Sem migração de versão de save (só a versão 1 existe; versão futura é recusada).
2. A IA da criatura não salva o estado fino (volta patrulhando). Portas trancadas e estruturas destruídas não existem ainda, então não há o que salvar delas.
3. Salvar é instantâneo em 1 arquivo; não medi o tempo com mundo grande (o mundo atual é pequeno).
4. Sem GPU e sem entrada real: validação manual segue pendente.

## Concluído na V001.5 (e como foi verificado)
| Item | Verificação |
|---|---|
| Relógio e fases puros (hora, dia, fronteiras, hora negativa/maior que 24, luz monotônica no amanhecer/entardecer, formato) | `test_day_clock.gd` (5 testes) |
| Percepção pura: cone de visão, alcance, atrás, audição ignora altura | `test_day_clock.gd` (2 testes) |
| Ciclo no mundo: fases e sinais disparam uma vez e em ordem, dia incrementa no amanhecer, sol fica fraco à noite, segue o `GameClock`, ignora delta negativo/NaN, relógio no HUD | `test_night.gd` (3 testes) |
| Evento noturno: contagem por noite (1,1,2,2,3, teto 3), aviso ao entardecer, criatura ao anoitecer, recuo e remoção ao amanhecer, criaturas se afastam quando o jogador apaga | 3 testes |
| Criatura: patrulha em ordem e na velocidade configurada; vê à frente mas não atrás; parede bloqueia a visão; presença a 2 m de costas; ouve ruído só dentro do raio; desiste quando preso atrás de parede | 6 testes |
| Ataque telegrafado: aviso antes do golpe, intervalo igual ao configurado, dano igual ao configurado, sair do alcance durante a preparação evita o dano | `attack_is_telegraphed_and_dodgeable` |
| Luz como contra-jogo: com lâmpada acesa a criatura nunca chega perto e o jogador não leva dano; com a lâmpada apagada ela chega e machuca | 2 testes |
| Clava: acerta, atordoa e interrompe o ataque; fraca, foge; terceiro golpe derrota e remove o corpo; custa fôlego, tem recarga, recusa sem fôlego, faz barulho que atrai outra criatura, não funciona no modo construção, ação `attack` por evento real | 3 testes |
| Vídeos: noite (lâmpadas, criatura se aproximando, preparação do golpe, dano, luta, vitória, madrugada) e dia (coleta, canteiro, construção, gerador, anoitecer) | quadros inspecionados |

Resultado total (duas execuções seguidas): `RESULT tests=119 checks=745 failed=0`, exit code 0.

## Comandos de teste
```bash
godot --headless --path games/fazenda-apocaliptica --import
godot --headless --path games/fazenda-apocaliptica -s res://tests/run_tests.gd ; echo $?
# vídeo (robô): segmentos day | night
xvfb-run -a godot --path games/fazenda-apocaliptica --rendering-driver opengl3 --resolution 960x540 --write-movie out/m.avi --fixed-fps 30 --quit-after 3000 -s res://tests/visual/playthrough.gd -- night
(cd games/fazenda-apocaliptica/tools && python3 gen_data.py .. && python3 gen_build.py .. && python3 gen_creature.py .. && python3 gen_farm.py ../scenes/world/farm.tscn)
```

## Problemas conhecidos / não verificado
1. Sem GPU: nenhum desempenho medido. Entrada real (mouse, teclado, gamepad) não testada; no vídeo o robô usa ações sintéticas e `look()`. A IA da criatura foi exercitada em 1 a 3 criaturas, não em carga.
2. Sem navmesh: a criatura segue em linha reta com deslizamento e desiste se travar; edifícios grandes a prendem (D-027). Não abre portas; a casa é, por enquanto, abrigo total (a decidir se isso é desejado).
3. Balanceamento provisório e não testado por humano: dano 18, 60 de vida, 3 golpes, luz de 8 m, noite de 9 h de jogo = 9 min reais. Uma lâmpada acesa deixa a noite fácil demais; falta custo (combustível já queima, ver D-023) e pressão (V004/V005).
4. O ataque da criatura acerta pelo alcance, sem animação de golpe; a clava é uma caixa na frente da câmera; a criatura é uma silhueta de caixas (arte pendente, bíblia visual §6).
5. Sem som algum (a criatura e a clava só têm "ruído lógico" para a IA).
6. A morte do jogador ainda é provisória (acordar na entrada com metade da vida, criaturas recuam).
7. Pendências anteriores seguem abertas (inventário sem gamepad, sombra escura do celeiro, terreno plano, sem realce de interagível, estruturas/rede ainda sem gravar em disco).
8. Android sem SDK; Xbox 360 sem caminho técnico (`PLATFORMS.md`).

## Pendente fora da V001.5 (preservado no roadmap)
V001.6 em diante. Nenhum sistema futuro foi simulado.
