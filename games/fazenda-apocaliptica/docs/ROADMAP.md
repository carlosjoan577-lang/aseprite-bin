# Roadmap vivo

O plano original completo está preservado em `docs/design/03_ROADMAP_COMPLETO/ROADMAP_VERSOES.md` (nenhum marco removido ou reordenado). Esta tabela só registra o estado.
Estados: Planejado · Especificado · Em desenvolvimento · Implementado, não validado · Validado · Adiado/cancelado.

| Marco | Escopo (resumo) | Estado |
|---|---|---|
| P000 | Preparação: ambiente, docs, convenções | **Validado** (parte da V001.1: `ENVIRONMENT.md`, `DECISIONS.md`, `PLATFORMS.md`) |
| V001.1 | Fundação: projeto, jogador 1ª pessoa, câmera, colisão, cena de teste | **Validado nos testes automatizados e no render por software**; validação manual com GPU/mouse/gamepad reais pendente |
| V001.2 | Mundo e interação: terreno pequeno, casa, celeiro, floresta, estrada, coleta, portas | **Implementada e validada nos testes automatizados e no render por software**; validação manual pendente |
| V001.3 | Sobrevivência: inventário, saúde, resistência, alimento, uma cultura, crafting | **Implementada e validada nos testes automatizados e no render por software**; validação manual pendente |
| V001.4 | Construção e energia: colocação, gerador, cabos, lâmpadas | **Implementada e validada nos testes automatizados e no render por software**; validação manual pendente |
| V001.5 | Horror: dia/noite, uma criatura, percepção, evento noturno, defesa | **Implementada e validada nos testes automatizados e no render por software**; validação manual pendente |
| V001.6 | Persistência: save/load, estabilidade, demo interna | **Implementada e validada nos testes automatizados e no render por software**; validação manual pendente. Fecha a V001 (demo interna) |
| V002 | Qualidade do ciclo (áudio, arte, tema, dicas, dificuldade) | **Implementada e validada em testes automatizados** |
| V003 | Agricultura aprofundada (4 culturas, nutrientes, água, murcha, baú, calendário) | **Implementada e validada em testes automatizados** |
| V004 | Construção aprofundada (7 peças, encaixe, durabilidade, reparo, bancada) | **Implementada e validada em testes automatizados** |
| V005 | Energia aprofundada (bateria, disjuntor, painel, refletor, falhas) | **Implementada e validada em testes automatizados** |
| V006–V010 | Regiões, clima, estações, animais, horror ampliado | Planejado |
| V011–V015 | Exploração/narrativa, economia, veículo, máquinas, progressão | Planejado |
| V016–V019 | Multiplayer: rede, coop hospedado, persistência, servidor dedicado | Planejado |
| V020–V024 | Conteúdo, criaturas/eventos, UI/acessibilidade, áudio/animação, balanceamento | Planejado |
| V025–V027 | Perfil PC, Android, pesquisa Xbox 360 e legados | Planejado (pesquisa inicial em `PLATFORMS.md`) |
| V028–V030 | Alpha, beta, candidato a lançamento | Planejado |
| V031+ | Pós-lançamento | Planejado |

## Sistemas já preparados pela fundação (sem implementar sistemas futuros)
Camadas Presentation/Gameplay/Services da arquitetura (cenas pequenas, dados em Resources, `Settings` como único autoload, input mapeável), spawn por Marker3D, limite de queda. IDs estáveis, persistência e eventos ficam para seus marcos.
