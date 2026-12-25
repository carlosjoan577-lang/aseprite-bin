# STATUS — Fazenda Apocalíptica

**Marco atual:** V003 — Agricultura (versão 0.3.0). **Estado:** implementada; validada nos testes automatizados (headless) e no render por software; validação manual com GPU, mouse/teclado/gamepad reais e dispositivos reais pendente.
Todas as versões anteriores seguem validadas (suíte completa roda a cada versão).

## Concluído em V003
### Adicionado
- 4 culturas em dados (`CropBook`): milho, batata, tomate e trigo, com tempos, consumo de água, uso de nutrientes e prazo de murcha. Canteiros escolhem a cultura pela semente carregada.
- Nutrientes do solo (0..1): ritmo de crescimento de 0,5x a 1,15x, colheita gasta, pousio regenera, adubo (fabricado de milho) restaura +0,5; prompt "Adubar solo" quando o solo está fraco.
- Água: regador com 6 cargas (`Player.water`, barra "Água" no HUD), poço (`WaterSource`) enche; regador vazio bloqueia a rega.
- Murcha: seca prolongada mata a planta; a enxada limpa; planta madura não murcha; regar zera o contador.
- Baú de armazenamento (`StorageChest` + `StorageMenu`): transferência de pilhas, pausa o jogo, persistente. Um baú no celeiro.
- Calendário (`Calendar`): dia da semana, semana/mês/ano; HUD mostra o dia da semana.
- Novos itens e receitas: batata assada, pão, salada, adubo; sementes e adubo espalhados; jardim com 9 canteiros.
- Save: água, baús, estado v2 do canteiro (cultura, nutrientes, seca), compatível com v1; dicas novas (poço, solo).
### Alterado
- `FarmPlot` ganhou o estado `WITHERED`; o canteiro não tem mais cultura fixa na cena. HUD passa a ligar-se ao jogador do próprio `Main`.

Resultado da suíte completa: `tests=157 checks=1160 failed=0`

Para abrir esta versão ou uma anterior: `tools/version.sh checkout VXXX` (ver `docs/VERSIONS.md`).
