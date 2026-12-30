# V001 — fundação

Primeiro XEX próprio do Minecraft Ultra 360. Ele abre, mostra uma interface de teste, lê o controle e roda programas Java convertidos dentro da Ultra Mod Runtime (UMR). **Ainda não é um jogo**: não há mundo, blocos, som nem mods.

XEX: `out/ultra360_v001.xex` (hash em `out/SHA256SUMS`)

## Testar no console

1. Copie `ultra360_v001.xex` para uma pasta do HD ou pendrive e abra pelo Aurora. É preciso console destravado (RGH/JTAG), porque o XEX não tem assinatura da Microsoft.
2. O esperado é a tela "Minecraft Ultra 360" com as linhas em verde e "TUDO CERTO".
3. O analógico esquerdo ou o direcional move o ponto, A repete os testes e BACK + START sai.
4. Se algo falhar, uma foto da tela basta. As etapas 1/3, 2/3 e 3/3 dizem até onde ele chegou. Se a pasta aceitar escrita, fica também um `ultra360_v001.log`.

"AVISO" em "Registro em arquivo" só quer dizer que a pasta não aceita escrita.

## Pastas

| Pasta | Conteúdo |
| --- | --- |
| `umr/` | Runtime de mods e conversor `jaot`. Não conhece o jogo nem o Xbox. |
| `platform/xbox360/` | Entrada, chamadas ao kernel, vídeo e script de link |
| `app/` | Interface de teste, que junta as duas partes |
| `programs/` | Programas Java convertidos para dentro do XEX |
| `tools/` | Montador de XEX e gerador da fonte |
| `tests/`, `results/` | Testes e resultados, separados em PC, Xenia e regressão |
| `docs/` | [Resultados](docs/RESULTADOS.md), [memória e coletor](docs/MEMORIA_E_GC.md), [limitações](docs/LIMITACOES.md) |

## Montar e testar

```sh
./montar.sh                          # gera out/ultra360_v001.xex
python3 tools/xex.py confere out/ultra360_v001.xex
tests/umr.sh                         # Java real x UMR, em x86 e PowerPC emulado
tests/plataforma.sh                  # matemática e ordem dos pontos da tela
JAVA_TXT=java.txt tests/xenia.sh /caminho/xenia_canary pasta_de_saida 60
RESISTENCIA=1 tests/xenia.sh /caminho/xenia_canary pasta_de_saida 300
```

`java.txt` sai de `montar.sh PASTA`. Precisa de Python 3.11+ com Pillow, JDK 21, `gcc-powerpc-linux-gnu` 13, `qemu-user` e a fonte DejaVu Sans Mono; o teste no Xenia usa ainda `xvfb`, `xdotool` e ImageMagick. Nenhum SDK da Microsoft é usado.
