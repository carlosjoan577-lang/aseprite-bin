# STATUS — Fazenda Apocalíptica

**Marco atual:** V006 — Regiões (versão 0.6.0). **Estado:** implementada; validada nos testes automatizados (headless) e no render por software; validação manual com GPU, mouse/teclado/gamepad reais e dispositivos reais pendente.
Todas as versões anteriores seguem validadas (suíte completa roda a cada versão).

## Concluído em V006
### Adicionado
- Mapa ampliado com 3 regiões novas em cenas próprias (`scenes/regions/`): Vila Abandonada (leste, casas, igreja, praça), Depósito Industrial (oeste, armazém, silo, contêineres) e Pântano (norte, barraco, cais, árvores mortas). Cada uma tem 9 a 16 itens, bilhetes de história e 3 pontos de interesse.
- `RegionManager`: carrega e descarrega regiões por distância (histerese 130/170 m), detecta a região atual, descobre pontos de interesse a 18 m e lembra os itens pegos mesmo com a região descarregada. Estado salvo no save (`regions`), validado contra ids malformados e `..`.
- `RegionDef`/`RegionBook` (dados) e `resources/world/regions.tres`.
- HUD de navegação (`NavHud`): bússola com pontos descobertos, faixa com o nome da região ao entrar, aviso de descoberta e mapa em tela cheia (M) que mostra regiões só depois de visitadas.
- `Compass` (matemática pura), ação `map` (M / Back), dica de tutorial do mapa.
- Gerador `tools/gen_regions.py` e `tools/worldkit.py` (blocos reutilizáveis para gerar cenas).
- Testes: 8 de integração (dados, streaming, entrada/descoberta, persistência dos itens, saves inválidos, mapa, faixa).

Resultado da suíte completa: `tests=190 checks=1534 failed=0`

Para abrir esta versão ou uma anterior: `tools/version.sh checkout VXXX` (ver `docs/VERSIONS.md`).
