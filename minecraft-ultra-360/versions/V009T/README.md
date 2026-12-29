# V009T — teste de abertura no console

A V009 inteira, com o mesmo jogo, mudando só o que o console usa para abrir o arquivo.

XEX: `out/ultra360_v009t.xex`, SHA-256 `92598f157f1d99e2a552b01ceb9aa24fd383b9b9032e4fd373468698a7637b28`.

## O que aconteceu
Em 29/12/2026 a V009 não abriu no Xbox 360: o sistema mostrou "não foi possível iniciar o jogo" e voltou ao painel.

## Defeito achado
Cada biblioteca do sistema tem um identificador fixo na tabela de importações. `tools/xex.py` o calculava pelo nome, o que está errado. O kernel recusa o XEX quando ele não bate (C0000225, segundo o xenon-forge); o Xenia não confere. O defeito está em todas as versões, da V001 à V009.

| Biblioteca | Antes | Certo |
| --- | --- | --- |
| xam.xex | 2D2193AC | FCA15C76 |
| xboxkrnl.exe | CEC8EE70 | 45DC17E0 |

Os valores certos vieram de um XEX feito com o SDK oficial e são iguais aos do código aberto xenon-forge.

## Mudanças
- `tools/xex.py`: identificadores fixos; `confere` reprova XEX com identificador errado (a V009 reprova).
- Registro: cada etapa do vídeo tem linha própria e, no primeiro minuto, cada linha vai logo para o disco.

## Estado
XENIA_TESTED (14 de 14) e testes do PC aprovados. **Console: NÃO TESTADO.** Que esse defeito seja a única causa da recusa ainda não foi provado.

Diferenças que continuam em relação a um XEX oficial: assinatura RSA zerada e imagem sem cifra. No vídeo, `VdInitializeEngines` é chamada sem microcódigo próprio; se o console travar ali, a última linha do registro será "video: VdInitializeEngines".
