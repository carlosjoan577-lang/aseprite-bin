# Fazenda Apocalíptica

Sobrevivência, horror sobrenatural, agricultura, construção e exploração em primeira pessoa (Godot 4.4.1, GDScript).
Estado atual: **V001.3 — Sobrevivência** (veja `docs/STATUS.md`). Visão completa em `docs/design/`.

## Executar

Requisito: **Godot 4.4.1-stable** (build oficial; ver `docs/ENVIRONMENT.md`). Outras versões 4.x não foram testadas.

```bash
godot --path games/fazenda-apocaliptica            # jogar (ou abrir project.godot no editor e F5)
godot --headless --path games/fazenda-apocaliptica --import      # importar assets (primeira vez / CI)
godot --headless --path games/fazenda-apocaliptica -s res://tests/run_tests.gd   # testes (exit 0 = ok)
```

Controles: WASD mover, mouse olhar, Shift correr (só para frente), Espaço pular, E interagir, Tab inventário, Esc pausa/configurações, F3 debug.
Gamepad: analógico esquerdo move, direito olha, A pula, L3 corre, Start pausa.

## Estrutura

```
scenes/{bootstrap,player,world,ui}   scripts/{core,player,interaction,inventory,farming,ui}
resources/{items,recipes,crops,characters}   assets/textures   tests/{unit,integration,visual}   tools/   docs/
```
Pastas das demais camadas da arquitetura (`inventory`, `farming`, `building`, ...) serão criadas junto com seus marcos.
