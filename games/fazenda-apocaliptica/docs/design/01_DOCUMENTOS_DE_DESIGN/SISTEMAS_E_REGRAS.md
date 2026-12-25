# SISTEMAS E REGRAS — ESPECIFICAÇÃO FUNCIONAL

Este documento define comportamento esperado em nível de design. Valores numéricos finais devem ser balanceados em protótipos e armazenados em recursos/configurações, não espalhados pelo código.

## 1. Jogador
- Primeira pessoa, movimento com aceleração/desaceleração controladas.
- Colisão estável com terreno e estruturas.
- Interação por foco/raycast ou mecanismo equivalente.
- Feedback de alcance, alvo, ação possível e motivo de bloqueio.
- Saúde e resistência com recuperação e consequências equilibradas.
- Controles remapeáveis quando viável; sensibilidade configurável.
- Animações de mãos/equipamento podem ser adicionadas conforme escopo.

## 2. Interação
Contrato comum para objetos interativos: verificar elegibilidade, obter texto/ícone de ação e executar ação. A interação deve validar distância, estado, requisito e autoridade de rede quando multiplayer existir. Não duplicar lógica em cada objeto.

## 3. Inventário e itens
Cada item deve possuir ID estável, nome localizado, descrição, categoria, ícone, peso opcional, tamanho de pilha, dados específicos e regras de uso. Inventário precisa suportar adicionar, remover, dividir, combinar, mover e validar espaço/capacidade. Itens de missão/essenciais não devem desaparecer por erro de UI.

## 4. Coleta e fabricação
Recursos aparecem em fontes coerentes com a região. Coleta deve ter feedback, tempo/ação, requisitos e estado persistente quando necessário. Receitas são dados configuráveis com entradas, saídas, estação de trabalho opcional e requisitos.

## 5. Agricultura
Fluxo: preparar solo → plantar → fornecer água/cuidados → crescimento → colheita. Cada cultura possui fases, duração, condições ideais, tolerâncias e resultado. O crescimento é calculado por tempo simulado e condições acumuladas, não por frame. Persistir fase, progresso, umidade, nutrientes, saúde e último instante simulado. Evitar que sair do jogo cause crescimento absurdo ou duplicação.

## 6. Animais
Planejar necessidades, alimentação, água, abrigo, saúde, rotina e produção. Começar com um animal de teste apenas quando a agricultura básica estiver validada. Evitar simular cada animal com IA cara a longa distância; usar simulação simplificada fora de relevância.

## 7. Construção
Fluxo: selecionar peça → posicionar prévia → validar terreno/colisão/regras → verificar materiais → confirmar → instanciar → persistir. Exibir claramente por que uma colocação é inválida. Suportar rotação, encaixe e remoção conforme tipo. No multiplayer, host/servidor valida e replica a operação.

## 8. Energia
Separar simulação lógica da apresentação. Nós conceituais: fonte, cabo/conexão, armazenamento, interruptor, consumidor e proteção/falha. Calcular produção, consumo, reserva e estados em intervalos controlados. Prevenir ciclos ou redes inválidas. A iluminação visual deve refletir estado lógico; lâmpada sem energia não pode continuar funcional por engano.

## 9. Luz e ameaça
Luz pode revelar caminhos, ajudar navegação e influenciar criaturas. Cada criatura deve definir como percebe luz, som, visão e obstáculos. O jogador precisa conseguir observar consequências e aprender contrajogo. Não fazer regras invisíveis arbitrárias.

## 10. Sobrevivência
Recursos e necessidades devem criar decisões, não punição constante. O jogador deve receber feedback claro sobre estados críticos e formas razoáveis de resposta. A dificuldade deve ser equilibrada e ajustável por dados.

## 11. Criaturas
Estados possíveis: patrulha, investigação, busca, perseguição, recuo, retorno e inatividade, conforme criatura. Usar percepção por distância, linha de visão, som, iluminação e contexto. IA deve ter limites, telegráficos e custo de atualização controlado. Começar com uma criatura protótipo.

## 12. Defesa e combate
O combate é uma ferramenta de sobrevivência, não o pilar dominante. Ferramentas e equipamentos devem ter função, custo, manutenção, ruído e risco. Manter especificações no nível de mecânicas ficcionais e balanceamento. Não usar detalhes de armas reais como referência de implementação.

## 13. Veículos
Cada veículo define lugares, velocidade, aceleração, carga, combustível, durabilidade, condição e interações. Física deve ser estável e simplificada conforme plataforma. Prototipar um veículo antes de criar a frota.

## 14. Economia
Itens podem ser vendidos, comprados ou trocados. Comerciantes têm inventário, disponibilidade e regras de reposição. Preços devem ser configuráveis e balanceados com produção e escassez. Servidor valida transações no multiplayer.

## 15. Clima e estações
Clima é estado do mundo com transições e efeitos de gameplay. Sincronizar em multiplayer. Separar dados climáticos, simulação e efeitos visuais. Não manter muitos efeitos caros simultâneos em dispositivos fracos.

## 16. Progressão e narrativa
Progressão deve abrir possibilidades por descoberta, preparação, construção, acesso a regiões e compreensão do fenômeno. Usar narrativa ambiental, registros, objetos e eventos. Evitar transformar todo o conteúdo em longas caixas de diálogo. A estrutura narrativa detalhada deve ser escrita antes de implementar história final.

## 17. Salvamento
Salvar IDs estáveis e estado necessário, com versão de formato, validação, backups e recuperação. Separar dados do mundo, jogadores, estruturas, agricultura, economia e configurações. Testar migração entre versões e gravação interrompida.

## 18. Multiplayer
Autoridade de host/servidor para inventário crítico, construção, transações, estado de criaturas e persistência. Sincronizar apenas o necessário. Tratar desconexões, reconexões, latência, conflito de gravação e migração de sessão conforme escopo.

## 19. Interface
HUD discreta e legível; menus com linguagem analógica/vintage; inventário, crafting, construção, energia, agricultura, mapa, configurações e multiplayer. Não imitar interfaces de marcas existentes. UI deve escalar para resoluções e toque.

## 20. Áudio
Camadas: ambiente rural, clima, máquinas, casa/instalações, criaturas e fenômenos. Prioridade e distância sonora devem contribuir para orientação e tensão. Não usar volume alto ou sustos como única ferramenta de horror.
