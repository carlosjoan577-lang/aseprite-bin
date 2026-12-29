# Limitações da V001

**Console real: NÃO TESTADO.** Correção de 29/12/2026: a confirmação registrada antes estava errada; Ele esclareceu que não tinha testado a V001. O XEX tem o defeito de importação descrito na V009T. Riscos:

- **GPU.** O XEX não leva o microcódigo que os jogos feitos com o SDK entregam a `VdInitializeEngines`, porque ele é da Microsoft. O Xenia não precisa dele; o console pode precisar. Antes de ligar a fila da GPU, o programa escreve direto na tela, para a etapa em que parar ficar visível.
- **Cabeçalho do XEX.** Os resumos SHA-1 estão certos, mas a assinatura RSA está zerada. Só abre em console destravado.
- **Memória da tela.** O Xenia não reproduz os efeitos do cache do processador. A tela e a fila da GPU ficam em memória "write-combine", fora do cache, com `sync` antes de avisar a GPU; isso não foi confirmado em hardware.
- **Tempo.** Os milissegundos medidos no Xenia não valem para o console.

**Runtime**

- Sem liberação de memória (ver `MEMORIA_E_GC.md`), threads Java, reflexão nem texto de número com vírgula.
- Só uma pequena parte da biblioteca do Java existe: o que os programas de teste usam.
- Mods Forge ainda não ligam. O FNaF Universe converte inteiro, mas pede 311 funções do jogo que não existem ainda.
- Os mods WebAssembly do Horizon foram testados em PowerPC emulado, não dentro do XEX.

**Plataforma**

- Desenho feito pelo processador, sem 3D nem shaders. Sem som.
- Só o controle 1, sem vibração.
- O caminho de tela direta, usado se a fila da GPU falhar, não foi exercitado: no Xenia a fila sempre ligou.
