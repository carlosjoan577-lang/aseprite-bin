# Fazenda Apocalíptica

Sobrevivência, horror sobrenatural, agricultura, construção e exploração em primeira pessoa (Godot 4.4.1, GDScript).
Estado atual: **V001.5 — Horror (ciclo dia/noite, criatura, defesa)** (veja `docs/STATUS.md`). Visão completa em `docs/design/`.

## Executar

Requisito: **Godot 4.4.1-stable** (build oficial; ver `docs/ENVIRONMENT.md`). Outras versões 4.x não foram testadas.

```bash
godot --path games/fazenda-apocaliptica            # jogar (ou abrir project.godot no editor e F5)
godot --headless --path games/fazenda-apocaliptica --import      # importar assets (primeira vez / CI)
godot --headless --path games/fazenda-apocaliptica -s res://tests/run_tests.gd   # testes (exit 0 = ok)
```

Controles: WASD mover, mouse olhar, Shift correr (só para frente), Espaço pular, E interagir, Tab inventário, B construir (F/Q ou roda trocam a ferramenta, R gira, botão esquerdo confirma, direito cancela), botão esquerdo ataca com a clava fora do modo construção, Esc pausa/configurações, F3 debug.
Gamepad: analógico esquerdo move, direito olha, A pula, L3 corre, Start pausa.

## Estrutura

```
scenes/{bootstrap,player,world,building,creatures,ui}   scripts/{core,player,interaction,inventory,farming,building,energy,ui}
resources/{items,recipes,crops,build,creatures,characters}   assets/textures   tests/{unit,integration,visual}   tools/   docs/
```
Pastas das demais camadas da arquitetura (`inventory`, `farming`, `building`, ...) serão criadas junto com seus marcos.
