# ROADMAP COMPLETO — VERSÕES E MARCOS

Este roadmap é uma sequência inicial de produção, não uma promessa de datas. A ordem pode ser ajustada com justificativa, mas nenhum marco pode ser declarado concluído sem testes. Versões posteriores serão refinadas conforme protótipos revelarem necessidades.

## Fase 0 — Pré-produção
**P000 — Preparação**
- Inspecionar ambiente, versão Godot, hardware e ferramentas.
- Criar repositório/backup e documentação.
- Fixar convenções, IDs, estrutura e pipeline.
- Registrar limitações reais de plataforma.

## Fase 1 — Protótipo fundamental V001
**V001.1 — Fundação**
- Projeto abre; estrutura; cena principal; jogador em primeira pessoa; câmera; colisão; controles; área de teste.
**V001.2 — Mundo e interação**
- Terreno pequeno; casa; celeiro; floresta; estrada; objetos; coleta; portas e interações.
**V001.3 — Sobrevivência**
- Inventário; itens; saúde; resistência; alimento; uma cultura; crafting básico.
**V001.4 — Construção e energia**
- Colocação simples; validação; gerador; combustível; cabos/rede mínima; lâmpadas.
**V001.5 — Horror**
- Ciclo dia/noite; uma criatura; percepção simples; evento noturno; defesa básica.
**V001.6 — Persistência**
- Save/load de estado essencial; testes de estabilidade; demo interna; correções.

**Saída da fase:** pequeno ciclo jogável validado, não jogo completo.

## Fase 2 — Vertical slice V002–V005
**V002 — Qualidade do ciclo principal**
- Melhorar movimentação, interação, inventário, feedback e tutorial contextual.
- Ajustar ritmo de dia/noite e sobrevivência.
- Eliminar bugs críticos do protótipo.
**V003 — Agricultura aprofundada**
- Mais culturas, solo, água, nutrientes, ferramentas e armazenamento.
- Dados configuráveis, calendário e persistência robusta.
**V004 — Construção aprofundada**
- Peças modulares, encaixes, rotação, remoção, reparo e validação.
- Persistência e desempenho com várias estruturas.
**V005 — Energia e instalações**
- Baterias, interruptores, circuitos, consumo, falhas e painel de energia.
- Regras de luz e leitura visual consistentes.

## Fase 3 — Mundo e sobrevivência V006–V010
**V006 — Regiões**
- Expandir mapa em regiões; pontos de interesse; streaming inicial; navegação.
**V007 — Clima**
- Chuva, vento, neblina e tempestades; efeitos de gameplay e visuais.
**V008 — Estações**
- Primavera, verão, outono e inverno; efeitos em cultivo, recursos e ambiente.
**V009 — Animais**
- Cuidado, abrigo, alimentação, água e produção; simulação econômica.
**V010 — Horror ampliado**
- Refinar primeira criatura; introduzir famílias adicionais gradualmente.
- Sinais ambientais, áudio, estados de IA e eventos anômalos.

## Fase 4 — Conteúdo e sistemas avançados V011–V015
**V011 — Exploração e narrativa ambiental**
- Vila abandonada, zona industrial, pântanos e território anômalo.
- Descobertas, registros, pontos de interesse e narrativa ambiental.
**V012 — Economia**
- Comerciantes, escambo, dinheiro, produção, preços e reposição.
**V013 — Veículo inicial**
- Um veículo simples com condução, combustível, carga e manutenção.
**V014 — Máquinas agrícolas**
- Ferramentas/implementos e máquinas adicionais, conforme utilidade e performance.
**V015 — Progressão**
- Desbloqueios, marcos de propriedade, descobertas e equilíbrio de longo prazo.

## Fase 5 — Multiplayer V016–V019
**V016 — Fundamentos de rede**
- Sessão, conexão, registro de jogadores, autoridade e sincronização mínima.
**V017 — Cooperação hospedada**
- Mundo hospedado por jogador; inventário individual; estruturas e recursos compartilhados conforme regras.
**V018 — Persistência multiplayer**
- Salvar/carregar mundo compartilhado; reconexão; integridade e recuperação.
**V019 — Servidor dedicado**
- Processo dedicado, configuração, logs, administração, backups e testes de carga.
- Tela dividida/local co-op somente se aprovada após prova de desempenho separada.

## Fase 6 — Conteúdo completo e polimento V020–V024
**V020 — Conteúdo de mundo**
- Completar regiões prioritárias, pontos de interesse, recursos e atividades.
**V021 — Criaturas e eventos**
- Variedade de ameaças e eventos; balanceamento e contrajogo.
**V022 — Interface e acessibilidade**
- Menus, HUD, inventário, construção, mapa, configurações, remapeamento e legibilidade.
**V023 — Áudio, animação e efeitos**
- Mixagem, ambientes, feedback, animações, efeitos climáticos e sobrenaturais.
**V024 — Balanceamento**
- Ritmo, economia, agricultura, sobrevivência, dificuldade, progressão e coop.

## Fase 7 — Plataformas e otimização V025–V027
**V025 — Perfil PC**
- Opções gráficas, resoluções, controles, desempenho e estabilidade.
**V026 — Android**
- Interface tátil, controles, memória, renderização, qualidade escalável, aquecimento e testes em aparelhos reais.
**V027 — Pesquisa de plataforma legada**
- Estudo técnico de Xbox 360 e outras plataformas específicas.
- Só iniciar port se existir runtime/backend legal, viável, documentado e testável. Godot 4 não tem exportação oficial convencional para Xbox 360.

## Fase 8 — Alpha, beta e lançamento V028–V030
**V028 — Alpha**
- Feature freeze; corrigir bloqueadores; validar ciclo completo e multiplayer planejado.
**V029 — Beta**
- Testes ampliados; compatibilidade; balanceamento; desempenho; acessibilidade; recuperação de saves.
**V030 — Candidato a lançamento**
- Correções finais; documentação; créditos/licenças; builds verificadas; plano de suporte e backup.

## Pós-lançamento — V031+
- Correções e estabilidade.
- Conteúdo adicional conforme capacidade.
- Novas regiões, atividades e eventos somente com planejamento e testes.
- Não prometer conteúdo futuro sem escopo e viabilidade.

## Regras para todas as versões
1. Cada versão tem objetivo, critérios de aceitação e lista de exclusões.
2. Registrar mudanças e problemas conhecidos.
3. Criar backup antes de mudanças estruturais.
4. Rodar testes automatizados e manuais possíveis.
5. Não avançar com bugs críticos no ciclo principal.
6. Diferenciar planejado, em desenvolvimento, implementado e validado.
7. Nunca inventar resultados de testes.
8. Atualizar este roadmap quando houver decisão aprovada; preservar histórico.
