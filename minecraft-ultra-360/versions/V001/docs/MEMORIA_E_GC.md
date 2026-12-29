# Memória e futuro coletor de lixo

## O que já existe

- **Teto fixo.** O heap Java nunca passa do valor pedido em `UmrConfig` (32 MiB nesta versão). Ao encher, o programa Java recebe `OutOfMemoryError`; o jogo não perde memória.
- **Blocos de 64 KiB**, cada um com células de um só tamanho. Todo endereço dentro de um bloco leva ao começo do objeto, o que permite reconhecer ponteiros na pilha.
- **Marcas fora do objeto.** O cabeçalho de cada objeto tem 4 bytes.
- **Mapa de referências** por classe e lista de variáveis estáticas por módulo, gerados pelo `jaot`.
- **Fase de marcação** (`umr_rastreia`): percorre estáticas, pilha e objetos e conta os vivos. O XEX a executa no teste "Memória e marcação".

## O que falta

Varredura e reaproveitamento das células livres. **Nada é liberado na V001.** A interface de teste para de repetir os testes antes de encher o heap.

## Regras que o código gerado já segue

| Regra | Para quê |
| --- | --- |
| Toda escrita de referência passa por `MRT_SETREF` | Coletor incremental, em pequenas fatias por quadro |
| Laços e alocações passam por `MRT_PONTO` | Lugar seguro para o coletor entrar |
| Objetos não mudam de endereço | A pilha é lida de forma conservadora |

Os dois ganchos ficam vazios por padrão e são ligados com `-DUMR_GC_INCREMENTAL=1`. Os testes passam nos dois modos, então ligá-los depois não exige mudar o conversor.

A leitura conservadora tem um custo conhecido: um valor velho na pilha pode manter vivo um objeto já solto. Isso apareceu no primeiro teste no Xenia, e o teste agora limpa a pilha antes de contar.
