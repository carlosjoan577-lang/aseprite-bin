# Minecraft Ultra 360

Projeto de um jogo no estilo Minecraft para Xbox 360, com base no [Horizon](https://github.com/horizon-rust/horizon) e um sistema próprio para mods Java e mods do Horizon.

**Estado: Fase 0 concluída. Ainda não existe jogo nem XEX deste projeto.**

- [Auditoria](docs/AUDIT_PHASE_0.md)
- [Comparação das bases](docs/BASELINE_COMPARISON.md)
- [Proposta de arquitetura](ARCHITECTURE_PROPOSAL.md)
- [Diário de trabalho](docs/WORK_LOG.md)
- [Avisos de terceiros](THIRD_PARTY_NOTICES.md)

## Conversor de mods

```sh
cd mod_runtime
python3 -m jaot saida.c mod.jar --report relatorio.json   # converte e diz o que falta
tests/rodar.sh                                            # Java real x PowerPC emulado
tests/wasm/rodar.sh mod.wasm                              # V8 x PowerPC emulado
```

Códigos de saída do `jaot`: 0, tudo convertido; 2, há métodos sem suporte (listados no relatório).

Precisa de Python 3.11+, JDK 21, `gcc-powerpc-linux-gnu` e `qemu-user`; o teste WebAssembly usa também `wabt` 1.0.34 e Node 22.
