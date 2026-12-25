# Ambiente de desenvolvimento (inspecionado em 2026-12-25)

| Item | Valor |
|---|---|
| Sistema | Linux 6.18 x86_64 (VM em nuvem, sessão efêmera do Claude Code) |
| CPU / RAM | 4 vCPU / 16 GB |
| Disco | ~53 GB livres |
| GPU | **nenhuma**. OpenGL por software: `Mesa 25.2.8 llvmpipe (LLVM 20.1.2)`, via Xvfb |
| Godot | **4.4.1.stable.official.49a5bc7b6** (Linux x86_64). SHA-256 do binário: `54215149d52efb1d653a3dec39d0993587bdf5daa2c56e787b5ee88417fb1339`. O zip foi baixado nesta sessão e seu SHA-512 confere com o `SHA512-SUMS.txt` oficial de `godotengine/godot-builds` (release 4.4.1-stable) |
| Execução | headless (dummy renderer): sim. Gráfica: sim, só com `--rendering-driver opengl3` sob `xvfb-run` (renderização por software) |
| Renderer do projeto | `gl_compatibility` (ver D-002) |
| Python / ffmpeg / Java | Python 3.13, ffmpeg presente, OpenJDK presente (Android SDK **não** instalado) |
| Android SDK / export templates | não instalados; export Android **não verificado** |

## Limitações que afetam a validação
- Sem GPU: não há medida de desempenho real; FPS sob llvmpipe não representa nenhuma máquina de jogador.
- Sem mouse/teclado/gamepad físicos: entrada validada via ações de input (`Input.action_press`) e eventos sintéticos (`InputEventMouseMotion`). Sensação de mouse e captura de ponteiro em desktop real não foram testadas.
- Vulkan (Forward+/Mobile) não testado.
- Apenas Linux. Windows/macOS não testados.
- O binário do Godot não faz parte do repositório; cada máquina instala a 4.4.1 oficial.

## Como reproduzir o ambiente
1. Baixar `Godot_v4.4.1-stable_linux.x86_64.zip` das releases oficiais (godotengine/godot-builds) e conferir o SHA-512.
2. `godot --headless --path games/fazenda-apocaliptica --import`.
3. Testes: `godot --headless --path games/fazenda-apocaliptica -s res://tests/run_tests.gd`.
4. Frames gráficos: `xvfb-run -a godot --path . --rendering-driver opengl3 --resolution 1280x720 --write-movie out/f.png --fixed-fps 30 --quit-after 330 -s res://tests/visual/tour.gd`.
