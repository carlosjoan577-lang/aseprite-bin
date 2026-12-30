# Minecraft Ultra 360

Projeto de um jogo no estilo Minecraft para Xbox 360, com base no [Horizon](https://github.com/horizon-rust/horizon) e um sistema próprio para mods Java e mods do Horizon.

**Estado: a V009T3 e a V013 rodaram num Xbox 360 a 60 quadros por segundo; a V018 rodou nele a 39–40, com queda a 19 com o terreno distante. A versão atual é a V019, testada só no PC e no Xenia; o console ainda não a viu.** Já dá para minerar, fabricar, sobreviver, construir no criativo e enfrentar criaturas, com redstone e som; faltam os mods.

- [V001](versions/V001/README.md): fundação
- [V002](versions/V002/README.md): plataforma, controle e primeiros trechos do Horizon
- [V003](versions/V003/README.md): renderizador 3D pela GPU
- [V006](versions/V006/README.md): mundo e blocos (junta V004 e V005)
- [V007](versions/V007/README.md): folhas e sombra como no Java
- [V008](versions/V008/README.md): itens, inventário, fabricação, sobrevivência e barra do Java
- [V009](versions/V009/README.md): criaturas, TNT, pele do jogador e o menu com a aba de mods
- [V009T3](versions/V009T3/README.md): primeira que rodou no console
- [V010](versions/V010/README.md): mundo novo, inventário criativo e correções
- [V011](versions/V011/README.md): redstone, som, itens que faltavam e correções
- [V016](versions/V016/README.md): subsolo atual, terreno distante corrigido e predefinições de gráficos
- [V017](versions/V017/README.md): vida, combate, clima, orbes, sono e fornalhas como no Java
- [V018](versions/V018/README.md): escudo, encantamentos, oceanos, botes, chat e comandos
- [V019](versions/V019/README.md): shaders (E-LITE), trabalho em outras linhas e corte por morros
- [Auditoria](docs/AUDIT_PHASE_0.md)
- [Comparação das bases](docs/BASELINE_COMPARISON.md)
- [Proposta de arquitetura](ARCHITECTURE_PROPOSAL.md)
- [Diário de trabalho](docs/WORK_LOG.md)
- [Como o Minecraft Java 26.4.1 funciona](docs/MECANICAS.md): todas as mecânicas, com os números
- [O que a réplica já tem e o que falta](docs/ANALISE_FIDELIDADE.md)
- [Avisos de terceiros](THIRD_PARTY_NOTICES.md)

## Conversor de mods

`mod_runtime/` é o protótipo aprovado na Fase 0 e fica congelado. A versão em uso está na pasta `umr/` da versão mais nova.

```sh
cd mod_runtime
python3 -m jaot saida.c mod.jar --report relatorio.json   # converte e diz o que falta
tests/rodar.sh                                            # Java real x PowerPC emulado
tests/wasm/rodar.sh mod.wasm                              # V8 x PowerPC emulado
```

Códigos de saída do `jaot`: 0, tudo convertido; 2, há métodos sem suporte (listados no relatório).

Precisa de Python 3.11+, JDK 21, `gcc-powerpc-linux-gnu` e `qemu-user`; o teste WebAssembly usa também `wabt` 1.0.34 e Node 22.
