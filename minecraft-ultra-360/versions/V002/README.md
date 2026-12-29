# V002 — plataforma e controle

Continua a V001. O jogo agora é escrito em Rust (`jogo/`) e usa os primeiros trechos do [Horizon](https://github.com/horizon-rust/horizon): botões, zonas mortas, câmera, vibração e o relógio de 20 ticks por segundo.

| Tela (START troca) | O que faz |
| --- | --- |
| Controle | Mostra os quatro controles, os botões e a ação de cada um no jogo; os gatilhos vibram |
| Movimento | Boneco visto de cima, com as velocidades do Minecraft |
| Ajustes | Sensibilidade, inversão, zonas mortas, vibração e agachar; salva sozinho |
| Testes | Testes da V001 mais o do relógio |

- **Controles:** desligar o controle em uso pausa; qualquer botão em outro assume.
- **Dados salvos:** `ultra360_a.sav` e `ultra360_b.sav`, ao lado do XEX. Cada gravação vai para a vaga mais velha e é relida; uma queda de energia no meio não perde a anterior.
- **Ajustes:** mesmos nomes e limites do `horizon-controller.txt`.

## Montar e testar

```sh
./montar.sh                                         # out/ultra360_v002.xex
HORIZON=/caminho/do/horizon tests/jogo.sh           # jogo em x86 e PowerPC; confere os trechos copiados
tests/umr.sh; tests/plataforma.sh
tests/xenia.sh /caminho/xenia_canary pasta 70
```

Além do que a V001 pede: Rust 1.100 com o alvo `powerpc-unknown-linux-gnu`.

## Resultados

XEX SHA-256 `6bdab5383243efdfcf9e4ca845c3f2eea7bdde20e9839caa6b950673dffe7bd4`; duas montagens deram o mesmo arquivo.

| Teste | Resultado |
| --- | --- |
| Jogo em x86 e em PowerPC emulado | 34 passaram em cada, 0 falharam; 16 são testes do próprio Horizon |
| Trechos do Horizon iguais ao original | PASSOU |
| Runtime de mods | 120 verificações, 0 falhas |
| Xenia: telas, botões, vibração pedida, gravação, 60 quadros/s, 20 ticks/s, saída | PASSOU (`results/xenia/`) |
| Console | **NÃO TESTADO** |

## Limites

- No Xenia só existe um controle, e ele não vibra: a troca entre controles foi testada só no PC, e a vibração só até o pedido ao sistema.
- Queda de energia simulada no PC, não no console.
- `mod_runtime` e o Horizon não mudaram desde a V001, então as regressões WebAssembly e Horizon Core não foram refeitas.
