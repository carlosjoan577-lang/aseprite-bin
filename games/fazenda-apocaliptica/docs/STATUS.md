# STATUS — Fazenda Apocalíptica

**Marco atual:** V004 — Construção (versão 0.4.0). **Estado:** implementada; validada nos testes automatizados (headless) e no render por software; validação manual com GPU, mouse/teclado/gamepad reais e dispositivos reais pendente.
Todas as versões anteriores seguem validadas (suíte completa roda a cada versão).

## Concluído em V004
### Adicionado
- 7 novas peças em dados: parede com porta, parede com janela, telhado, escada, cerca, baú construído (conteúdo salvo com a estrutura) e bancada; geometria composta com colisão fiel (a porta e a janela realmente têm abertura; a escada é subida pelo jogador).
- Encaixe: pisos e telhados alinham à célula 2x2 do vizinho; paredes, portas, janelas e cercas encaixam nas bordas dos pisos (`BuildSnap`, lógica pura testada sem física).
- Durabilidade por peça, ferramenta Reparar (tábua cura 40%, kit de reparo cura tudo), destruição ao chegar a zero, vida salva e validada no save.
- Criaturas atacam a construção que bloqueia o caminho até o jogador (dano 1,5x), então paredes importam.
- Bancada: estação de fabricação `workbench`; receita Kit de reparo só nela. O menu de inventário reconhece a estação por proximidade.
- Seleção de ferramenta por id (`select_named`); dica contextual de reparo.
- Teste de escala: 300 estruturas criadas, atualizadas e serializadas dentro de limites de tempo.
### Alterado
- O executor de testes agora detecta e remove mundos vazados entre testes (um teste que aborta por erro de script contaminava o seguinte). Isso revelou um teste da V002 que nunca executava suas verificações (corrigido).

Resultado da suíte completa: `tests=169 checks=1286 failed=0`

Para abrir esta versão ou uma anterior: `tools/version.sh checkout VXXX` (ver `docs/VERSIONS.md`).
