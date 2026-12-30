# V003 — renderizador 3D

A GPU do Xbox 360 agora desenha tudo: cena 3D, texturas, luz, névoa, água e a interface. A CPU só monta as listas.

![Cena de teste](results/xenia/cena.png)

- **Shaders próprios:** `platform/xbox360/shaders.xsh`, montados por `tools/xenos_asm.py`. Nenhum código ou ferramenta da Microsoft.
- **`platform/xbox360/gpu.c`:** comandos, texturas em blocos com níveis menores, faces de quatro cantos sem lista de índices, cópia da EDRAM para a tela.
- **Vértice do mundo:** 16 bytes, com luz do bloco e do céu separadas. Mudar a hora do dia não refaz malhas.
- **`jogo/src/mat4.rs`, `gui.rs`, `cena.rs`:** câmera, interface e cena de teste, testadas no PC.
- **Se a GPU parar:** o jogo espera 2 s, registra e mostra a mensagem pelo controlador de vídeo.

A tela Movimento virou a cena 3D: o analógico direito olha, o esquerdo anda. O resto segue a V002.

## Montar e testar

```sh
./montar.sh                                         # out/ultra360_v003.xex
HORIZON=/caminho/do/horizon tests/jogo.sh
tests/umr.sh; tests/plataforma.sh
tests/xenia.sh /caminho/xenia_canary pasta 70
```

## Resultados

| Teste | Resultado |
| --- | --- |
| Jogo em x86 e em PowerPC emulado | 40 passaram em cada, 0 falharam |
| Runtime de mods e plataforma | PASSOU |
| Xenia: cena, botões, gravação, 20 ticks/s, saída | PASSOU (`results/xenia/`) |
| Console | **NÃO TESTADO** |

## Limites

- **Desempenho não medido:** aqui o Xenia desenha sem placa de vídeo (cerca de 16 quadros/s). O número do console só sai no console.
- **Partida da GPU:** os valores iniciais vêm da libxenon, que roda em consoles, mas a combinação com o kernel ainda não foi vista em um.
