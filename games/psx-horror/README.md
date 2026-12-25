# Sala Vermelha — teste de cena PSX horror (Godot 4.4, Compatibility)

Cena única e jogável para testar o estilo "PS1 moderno": render interno 427x240 com escala por viewport,
vértices "grudando" na grade, textura com warp afim e filtro nearest, dithering + quantização de cor,
aberração cromática, scanlines, grão, vinheta, névoa e timestamp VHS — com luz dinâmica por pixel.

**Objetivo:** achar 3 fusíveis, destrancar a porta e sair. O visitante só se mexe quando você NÃO está olhando;
a lanterna o faz recuar. Se ele te alcançar, jump scare.

## Rodar
1. Godot 4.4+ (https://godotengine.org) -> Import -> escolha `project.godot` -> F5.
2. Controles: WASD andar, mouse olhar (clique para capturar), F lanterna, setas também giram a câmera, R reinicia.
3. Toque: metade esquerda = joystick, metade direita = arrastar para olhar, botão circular = lanterna.

## Estrutura
- `main.tscn` + `scripts/main.gd`: monta sala, props, árvore (MultiMesh de luzes), lâmpada, fusíveis, porta, loop do jogo
- `scripts/player.gd`, `scripts/stalker.gd`, `scripts/hud.gd`, `scripts/horror_audio.gd` (áudio procedural), `scripts/psx_tex.gd` (texturas 64x64 procedurais)
- `shaders/psx.gdshader` (spatial) e `shaders/post.gdshader` (pós-processamento)

## Testes por linha de comando
```
godot --headless --path . --quit-after 60 -- --autotest=logic        # fusíveis -> porta -> vitória
xvfb-run -a godot --path . --rendering-driver opengl3 --write-movie out/f.png --fixed-fps 30 --quit-after 210 -- --autotest=shots
```
`preview.mp4` foi gerado com o segundo comando (câmera automática, não é gameplay humano).

## Criatura (Blender)

`assets/visitante.glb` é o modelo do stalker: 564 vértices / 1024 triângulos, esqueleto de 15 ossos com skin automático,
animações `walk` (24 quadros) e `idle` (48 quadros). Gerado por `tools/make_visitante.py` (Blender 5.3 como módulo Python):

    python -m venv bv && bv/bin/pip install bpy==5.3.1
    bv/bin/python tools/make_visitante.py assets/visitante.glb [pasta_de_previews]

No Godot o `stalker.gd` troca os materiais do Blender pelo shader PSX e amostra a animação em 12 fps (passo a passo).

## Ferramentas de pipeline

- `third_party/prisma-render` (Mdx2025/prisma-render): renderizador C++ em CPU. `make build/studio` e depois `./prisma render modelo.glb --out out.png`.
- `gltfpack` (meshoptimizer): `cmake -S third_party/meshoptimizer -B build -DMESHOPT_BUILD_GLTFPACK=ON && cmake --build build --target gltfpack`.
- `@gltf-transform/cli` (npm global): `gltf-transform inspect assets/visitante.glb`.
