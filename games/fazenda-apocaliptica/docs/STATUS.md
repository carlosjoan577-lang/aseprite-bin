# STATUS — Fazenda Apocalíptica

**Marco atual:** V005 — Energia (versão 0.5.0). **Estado:** implementada; validada nos testes automatizados (headless) e no render por software; validação manual com GPU, mouse/teclado/gamepad reais e dispositivos reais pendente.
Todas as versões anteriores seguem validadas (suíte completa roda a cada versão).

## Concluído em V005
### Adicionado
- Bateria (`Battery`): carrega com o excedente (eficiência 85%), descarrega no déficit, soma sua potência à oferta antes de contar sobrecarga, LED indica a carga. A energia armazenada vive no `PowerGrid` (fonte única), com `step(dt)` que avisa quando esvazia/enche.
- Disjuntor (`CircuitBreaker`): desarma sozinho quando a rede sobrecarrega e fica aberto até o jogador rearmar (E); liga/desliga manual.
- Refletor (60 W, raio repelente de 14 m para criaturas, mais luz); `Lamp.light_radius` entra na regra de luz das criaturas.
- Painel de energia (`PowerPanel` + `PowerPanelMenu` + `PowerReport`): oferta, demanda, geradores (combustível, integridade), baterias (carga e fluxo), disjuntores.
- Falha de gerador: abaixo de 50% de integridade a potência cai (até 25%); a rede recalcula ao receber dano.
- 4 novas peças (bateria, disjuntor, refletor, painel); `PowerGrid` ganhou `component`, `set_battery`, `step` e fluxo por nó; carga da bateria salva e validada.
- Testes: 5 unitários de rede com bateria e 8 de integração (carga, descarga até esvaziar, desarme e rearme, relatório e painel, gerador avariado, refletor, persistência).

Resultado da suíte completa: `tests=182 checks=1401 failed=0`

Para abrir esta versão ou uma anterior: `tools/version.sh checkout VXXX` (ver `docs/VERSIONS.md`).
