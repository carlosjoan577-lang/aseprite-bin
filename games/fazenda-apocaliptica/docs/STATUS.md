# STATUS — Fazenda Apocalíptica

**Marco atual:** V001.1 — Fundação. **Estado:** implementada e validada nos testes automatizados (headless) e no render por software; validação manual com hardware real pendente.
**Próximo passo exato:** aguardar aprovação do relatório da V001.1 e então iniciar V001.2 (mundo e interação), começando pelo contrato de interação (raycast + ação contextual) e a solução de degraus (D-009).

## Objetivo da V001.1
Projeto Godot executável, jogador em primeira pessoa andando em cena de teste com colisões, documentação de execução e viabilidade de plataformas.

## Concluído (e como foi verificado)
| Item | Verificação |
|---|---|
| Projeto abre/importa na 4.4.1 | `--import` sem erros ou warnings, após apagar `.godot/` |
| Cena inicial carrega, jogador aparece | teste `test_main_scene_boots_with_player_and_camera`; `godot --headless --quit-after 180` sai com 0 sem mensagens de erro |
| Movimento, corrida, diagonal, desaceleração, pulo | 6 testes de integração com ações reais de input |
| Colisão: chão, parede, rampa 25° escalável, ladeira 55° não escalável, plataforma 0,9 m | testes de integração |
| Câmera: limite de pitch, yaw, inverter Y | testes de integração; tour gráfico com `InputEventMouseMotion` |
| Respawn ao cair; input desativado bloqueia movimento | testes de integração |
| Settings: limites, NaN/INF, tipos errados, ida e volta em disco, arquivo corrompido/ausente/versão futura | 6 testes de unidade |
| Render gráfico (cena, sombras, HUD, menu de pausa) | 330 quadros do tour sob Xvfb + llvmpipe, inspecionados visualmente |

Resultado total: `RESULT tests=22 checks=94 failed=0`, exit code 0. A linha `ERROR: ConfigFile parse error ... user://test_settings.cfg` na saída é **esperada**: vem do teste que grava de propósito um arquivo corrompido.

## Comandos de teste
```bash
godot --headless --path games/fazenda-apocaliptica --import
godot --headless --path games/fazenda-apocaliptica -s res://tests/run_tests.gd ; echo $?
xvfb-run -a godot --path games/fazenda-apocaliptica --rendering-driver opengl3 --resolution 1280x720 --write-movie out/f.png --fixed-fps 30 --quit-after 330 -s res://tests/visual/tour.gd
```

## Arquivos principais
`project.godot`, `scenes/bootstrap/main.tscn`, `scenes/player/player.tscn`, `scenes/world/test_area.tscn` (gerada por `tools/gen_test_area.py`), `scenes/ui/{hud,pause_menu}.tscn`, `scripts/core/{main,settings,input_setup}.gd`, `scripts/player/{player,player_config}.gd`, `scripts/ui/{hud,pause_menu}.gd`, `resources/characters/player_default.tres`, `tests/**`, `docs/**`.

## Problemas conhecidos / não verificado
1. Sem GPU: nenhuma medida de desempenho. Forward+/Mobile (Vulkan) não testados.
2. Entrada real não testada: sensação do mouse, captura de ponteiro, gamepad físico e foco de janela em desktop real.
3. Só Linux. Windows e macOS não testados.
4. Android: SDK e templates ausentes, nenhum export tentado. Xbox 360: sem caminho técnico (ver `PLATFORMS.md`).
5. Sem degraus automáticos (D-009) e sem interpolação de física (D-008): possível jitter da câmera em monitores de taxa alta.
6. Todos os assets são placeholders; a direção de arte (PS1 modernizado) ainda não foi aplicada além de iluminação e céu de entardecer. Nenhuma folha de referência específica foi criada.
7. Corpo/braços do jogador em primeira pessoa não existem (somente câmera e cápsula de colisão).
8. Textos em pt-BR fixos, sem tabela de tradução (D-010).
9. Contradições do pacote de design registradas em D-011 (nenhuma bloqueia a V001.1).

## Pendente fora da V001.1 (preservado no roadmap)
Tudo de V001.2 em diante; nenhum sistema futuro foi implementado nem simulado com interface falsa.
